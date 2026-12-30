// Git blob id of `bytes` (SHA-1 over `blob <size>\0<bytes>`, or SHA-256 for a 64-digit `length`), or null where Web Crypto
// is unavailable (insecure contexts).
async function gitBlobId(bytes, length = 40) {
    const subtle = globalThis.crypto?.subtle;
    if (!subtle) return null;
    const header = new TextEncoder().encode(`blob ${bytes.byteLength}\0`);
    const framed = new Uint8Array(header.byteLength + bytes.byteLength);
    framed.set(header);
    framed.set(bytes, header.byteLength);
    const digest = new Uint8Array(await subtle.digest(length === 64 ? "SHA-256" : "SHA-1", framed));
    return Array.from(digest, (byte) => byte.toString(16).padStart(2, "0")).join("");
}
// The repository bucket whose `<prefix>/` namespace holds `path`, or null for a local file.
function workspaceBucketOf(path, prefixes) {
    return prefixes.find((prefix) => String(path).startsWith(`${prefix}/`)) ?? null;
}
function createWorkspaceStorage(storage = () => window.localStorage, indexedDB = () => window.indexedDB, manager = () => navigator.storage, restoreTimeoutMs = 8000) {
    const legacyKey = "acorn.workspace.v1";
    const fallbackKey = "acorn.v1.workspace.fallback";
    const legacyLimit = 33 * 1024 * 1024;
    // Schema 3: `files` holds one record per workspace path. A local or locally edited file keeps its body there (the
    // overlay); a repository file unchanged since load points at its body in `blobs`, keyed by git blob id and written once
    // whichever bucket references it. `manifests` records each bucket's source, storage mode and upstream entries. A `remote`
    // bucket's unchanged files have no record at all: their bodies stay in memory and are fetched again after a reload.
    const schema = 3;
    const stores = ["state", "files", "manifests", "blobs"];
    let database;
    let pending = Promise.resolve();
    let knownFiles = new Map();
    // Workspace path to blob id, for files stored as pointers.
    let knownPointers = new Map();
    let knownManifests = new Map();
    let knownBlobs = new Set();
    // Paths of unchanged `remote` files, which storage holds no record for.
    let remotePaths = new Set();
    // Paths `keepFetched` wrote that Rust has not adopted yet.
    let keptFetched = new Set();
    // Path to [content, git blob id] for `edited`, so a body is hashed once while it is unchanged.
    let editedHashes = new Map();
    // Verified bodies of `remote` files by blob id, kept in memory only so a restore or another window's revert needs no fetch.
    let upstreamBodies = new Map();
    let knownRevision = null;
    // The schema of the store this window last restored, so the first save after reading schema 2 migrates it.
    let pendingSchema = schema;
    // Contents, path order and metadata of the last workspace saved or restored; updates are applied on top of them.
    let baseline = new Map();
    let baselinePaths = null;
    let baselineMetadata = null;
    let fallbackActive = false;
    let bytes = 0;
    let failed = false;
    let recoveryTimedOut = false;
    // Whether IndexedDB accepts Blobs, found before this window first writes one.
    let blobSupport;
    // What the last successful IndexedDB save changed, so other windows can read only those records.
    let lastChange = null;
    // A legacy localStorage or schema 2 workspace read during restore, saved as schema 3 once the read leaves the queue.
    let pendingMigration = null;
    const noticeLimit = 256 * 1024;
    // Why a save is refused when storage no longer holds the revision this window last read or wrote.
    const conflict = new Error("Workspace changed in another tab.");
    const complete = (transaction) => new Promise((resolve, reject) => {
        transaction.oncomplete = () => resolve();
        transaction.onabort = () => reject(transaction.error);
        transaction.onerror = () => reject(transaction.error);
    });
    const imageContent = async (blob) => {
        const data = new Uint8Array(await blob.arrayBuffer());
        const parts = [];
        for (let offset = 0; offset < data.length; offset += 24576) {
            parts.push(btoa(String.fromCharCode(...data.subarray(offset, offset + 24576))));
        }
        return `data:${blob.type};base64,${parts.join("")}`;
    };
    // The asset registry from effects.js; absent in isolated tests, where content stays as `data:` URLs.
    const assets = () => globalThis.window?.acornAssets ?? null;
    const contentBytes = (content) => assets()?.parse(content)?.size ?? content.length;
    // Only raster images and PDFs hold asset bytes; text that happens to look like a `data:` URL stays text.
    const binaryPath = (path) => /\.(?:png|jpe?g|webp|pdf)$/i.test(String(path ?? ""));
    // WebKit private sessions reject Blobs. A rejected Blob among other writes leaves the transaction, and every later one,
    // waiting forever, so one is tried alone first. The transaction is always aborted, so nothing stays stored.
    const acceptsBlobs = (db) => {
        blobSupport ??= new Promise((resolve) => {
            const transaction = db.transaction("state", "readwrite");
            const trial = transaction.objectStore("state").put({ content: new Blob(["x"]) }, "blob-trial");
            trial.onsuccess = () => { transaction.abort(); resolve(true); };
            trial.onerror = () => resolve(false);
        }).catch(() => false);
        return blobSupport;
    };
    // An asset as stored: a Blob, or its media type and bytes where Blobs are rejected.
    const storable = async (content, db) => (!(content instanceof Blob) || await acceptsBlobs(db) ? content : { type: content.type, data: await content.arrayBuffer() });
    const storedContent = (content) => (content?.data instanceof ArrayBuffer ? new Blob([content.data], { type: content.type }) : content);
    // A stored asset or legacy `data:` URL becomes an asset reference again, keeping the bytes out of the update payload.
    const restoredContent = async (stored) => {
        const file = { ...stored, content: storedContent(stored.content) };
        const registry = assets();
        if (!(file.content instanceof Blob)) return registry && binaryPath(file.path) ? registry.fromDataUrl(file.content) : file.content;
        if (!registry) return imageContent(file.content);
        const adopted = file.reference ? registry.adopt(file.reference, file.content) : null;
        const registered = adopted ?? registry.register(file.content.type, new Uint8Array(await file.content.arrayBuffer()));
        return registry.parse(registered) ? registered : imageContent(file.content);
    };
    const imageRecord = (file) => {
        const blob = assets()?.is(file.content) ? assets().blob(file.content) : null;
        if (blob) return { path: file.path, content: blob, reference: file.content };
        const match = binaryPath(file.path) ? /^data:(image\/(?:png|jpeg|webp));base64,(.*)$/s.exec(file.content) : null;
        if (!match) return file;
        const data = Uint8Array.from(atob(match[2]), (character) => character.charCodeAt(0));
        return { path: file.path, content: new Blob([data], { type: match[1] }) };
    };
    // The stored form of a file (text, or a Blob with its asset reference) with the bytes its git blob id covers.
    const body = async (file) => {
        const record = imageRecord(file);
        const data = record.content instanceof Blob ? new Uint8Array(await record.content.arrayBuffer()) : new TextEncoder().encode(record.content);
        return { record, data };
    };
    const sameSource = (left, right) => ["kind", "host", "project", "path", "revision"].every((key) => left?.[key] === right?.[key]);
    const modeOf = (bucket) => (["remote", "cached", "saved"].includes(bucket?.storage) ? bucket.storage : "saved");
    const validEntry = (entry) => typeof entry?.path === "string" && /^[a-f0-9]{40}(?:[a-f0-9]{24})?$/.test(entry.blob ?? "")
        && Number.isSafeInteger(entry.size) && entry.size >= 0 && typeof entry.mime === "string";
    const bucketsOf = (workspace) => (workspace?.buckets && typeof workspace.buckets === "object" ? workspace.buckets : {});
    // Metadata as stored: bucket manifests live in their own store, not in every saved state record.
    const strip = (metadata) => {
        const buckets = Object.fromEntries(Object.entries(bucketsOf(metadata)).map(([prefix, bucket]) => {
            const { manifest: _omitted, ...rest } = bucket ?? {};
            return [prefix, rest];
        }));
        return metadata?.buckets ? { ...metadata, buckets } : metadata;
    };
    // Each bucket with its stored manifest entries, as the workspace model holds them.
    const attach = (workspace) => {
        const buckets = Object.fromEntries(Object.entries(bucketsOf(workspace)).map(([prefix, bucket]) => {
            const manifest = knownManifests.get(prefix);
            return [prefix, manifest && sameSource(manifest.source, bucket?.source) ? { ...bucket, manifest: manifest.entries } : bucket];
        }));
        return workspace?.buckets ? { ...workspace, buckets } : workspace;
    };
    // Path to blob id for every file of a `remote` bucket in `manifests`.
    const remoteBlobs = (manifests = knownManifests) => new Map([...manifests.values()].filter((manifest) => manifest.mode === "remote")
        .flatMap((manifest) => manifest.entries.map((entry) => [entry.path, entry.blob])));
    const pruneUpstream = () => {
        const wanted = new Set(remoteBlobs().values());
        for (const id of upstreamBodies.keys()) if (!wanted.has(id)) upstreamBodies.delete(id);
    };
    // A restored workspace with the unchanged `remote` files whose bodies this window still holds, and with its manifests.
    const withUpstream = (workspace) => {
        if (!Array.isArray(workspace?.files)) return workspace;
        const present = new Set(workspace.files.map((file) => file.path));
        const added = [];
        for (const [prefix, bucket] of Object.entries(bucketsOf(workspace))) {
            const manifest = knownManifests.get(prefix);
            const usable = manifest?.mode === "remote" && sameSource(manifest.source, bucket?.source);
            for (const entry of usable ? manifest.entries : []) {
                if (!present.has(entry.path) && upstreamBodies.has(entry.blob)) added.push({ path: entry.path, content: upstreamBodies.get(entry.blob) });
            }
        }
        added.forEach((file) => { knownFiles.set(file.path, file.content); remotePaths.add(file.path); });
        const files = [...workspace.files, ...added].sort((left, right) => (left.path < right.path ? -1 : left.path > right.path ? 1 : 0));
        return attach({ ...workspace, files });
    };
    // Unchanged `remote` files after `writes` apply to the paths in `files`.
    const remoteAfter = (files, writes) => {
        const remote = new Set([...remotePaths].filter((path) => files.has(path)));
        writes.forEach((write) => { if (write.upstream) remote.add(write.path); else remote.delete(write.path); });
        return remote;
    };
    const open = () => {
        if (!database) database = new Promise((resolve, reject) => {
            const operation = indexedDB().open("acorn.workspace", schema);
            let blocked = false;
            operation.onupgradeneeded = () => {
                const db = operation.result;
                if (!db.objectStoreNames.contains("state")) db.createObjectStore("state");
                if (!db.objectStoreNames.contains("files")) db.createObjectStore("files", { keyPath: "path" });
                if (!db.objectStoreNames.contains("manifests")) db.createObjectStore("manifests", { keyPath: "bucket" });
                if (!db.objectStoreNames.contains("blobs")) db.createObjectStore("blobs", { keyPath: "id" });
            };
            operation.onblocked = () => { blocked = true; reject(new Error("Workspace storage is blocked by another tab.")); };
            operation.onsuccess = () => {
                if (blocked) { operation.result.close(); return; }
                operation.result.onversionchange = () => operation.result.close();
                resolve(operation.result);
            };
            operation.onerror = () => reject(operation.error);
        }).catch((error) => { database = undefined; throw error; });
        return database;
    };

    const request = (operation) => new Promise((resolve, reject) => {
        operation.onsuccess = () => resolve(operation.result);
        operation.onerror = () => reject(operation.error);
    });
    // Read a file record and, for a pointer, its body, chaining inside the request callbacks so the transaction stays active.
    const readRecord = (transaction, path) => new Promise((resolve, reject) => {
        const read = transaction.objectStore("files").get(path);
        read.onerror = () => reject(read.error);
        read.onsuccess = () => {
            const record = read.result;
            if (!record?.blob) { resolve(record ? { record } : null); return; }
            const stored = transaction.objectStore("blobs").get(record.blob);
            stored.onerror = () => reject(stored.error);
            stored.onsuccess = () => resolve(stored.result ? { record, content: stored.result.content } : null);
        };
    });
    const restoreLocal = (key) => {
        const saved = snapshot(key);
        try { bytes = saved ? storage().getItem(key).length : 0; } catch {}
        if (Array.isArray(saved?.manifests)) knownManifests = new Map(saved.manifests.filter((manifest) => typeof manifest?.bucket === "string").map((manifest) => [manifest.bucket, manifest]));
        return saved?.workspace ?? null;
    };
    const forget = () => {
        knownFiles = new Map();
        knownPointers = new Map();
        knownManifests = new Map();
        knownBlobs = new Set();
        remotePaths = new Set();
        upstreamBodies = new Map();
        knownRevision = null;
    };
    const remember = (workspace) => {
        const files = Array.isArray(workspace?.files) ? workspace.files : [];
        baseline = new Map(files.map((file) => [file.path, file.content]));
        baselinePaths = workspace ? files.map((file) => file.path) : null;
        const { files: _omitted, ...metadata } = workspace ?? {};
        baselineMetadata = workspace ? strip(metadata) : null;
        assets()?.retain(new Set(files.map((file) => file.content).filter((content) => assets().is(content))));
        return workspace;
    };
    // An update omits `workspace` (metadata) or `paths` when they are unchanged, and leaves `validations` out of its metadata
    // when they are unchanged; without a baseline for what it omits it is incomplete.
    const resolveChanges = (update) => {
        const changed = new Map((Array.isArray(update?.changed) ? update.changed : []).map((file) => [file.path, file.content]));
        const paths = Array.isArray(update?.paths) ? update.paths : baselinePaths;
        const given = update?.workspace;
        const kept = baselineMetadata?.validations;
        const metadata = !given ? baselineMetadata : "validations" in given ? given : kept ? { ...given, validations: kept } : null;
        const files = (paths ?? []).map((path) => ({ path, content: changed.has(path) ? changed.get(path) : baseline.get(path) }));
        const manifests = update?.manifests && typeof update.manifests === "object" ? update.manifests : null;
        return paths && metadata && files.every((file) => typeof file.content === "string") ? { ...metadata, files, manifests } : null;
    };
    const enqueue = (resolve) => {
        const work = pending.then(async () => {
            let saved = false;
            const resolved = recoveryTimedOut ? undefined : resolve();
            // Rust sends a bucket's manifest beside the files only when it changed; it is never part of saved metadata.
            const { manifests: given = null, ...workspace } = resolved ?? {};
            if (recoveryTimedOut) failed = true;
            else if (resolved === null) saved = null;
            else if (Array.isArray(workspace?.files)) {
                try {
                    if (fallbackActive) await saveFallback(workspace, given);
                    else {
                        let db;
                        try { if (indexedDB()) db = await open(); } catch {}
                        if (db) await saveIndexed(workspace, db, given);
                        else await saveFallback(workspace, given);
                    }
                    failed = false;
                    saved = true;
                    remember(workspace);
                } catch (error) {
                    failed = true;
                    if (error === conflict) saved = "conflict";
                }
            }
            return saved;
        });
        pending = work.then(() => {});
        return work;
    };
    // Run `task` after every queued save and before any later one, so reads never interleave with this window's writes.
    const serialized = (task) => {
        const work = pending.then(task);
        pending = work.then(() => {}, () => {});
        return work;
    };
    const save = (workspace) => enqueue(() => workspace).then((saved) => saved === true);
    const saveChanges = async (update) => {
        const saved = await enqueue(() => resolveChanges(update));
        return saved === null ? "incomplete" : saved === "conflict" ? saved : saved ? "saved" : "failed";
    };
    // The localStorage copy cannot hold Blobs, so asset references are written out as `data:` URLs. It keeps every body
    // except the unchanged files of `remote` buckets, which are fetched again after a reload as from IndexedDB.
    const saveFallback = async (workspace, given) => {
        lastChange = null;
        const files = new Map(workspace.files.map((file) => [file.path, file.content]));
        const { manifests, writes } = await plan(workspace, false, given);
        const remote = remoteAfter(files, writes);
        const { files: _omitted, ...metadata } = workspace;
        const stored = { ...strip(metadata), files: workspace.files.filter((file) => !remote.has(file.path)) };
        const raw = JSON.stringify({ schema: 1, workspace: assets() ? await assets().inline(stored) : stored, manifests: [...manifests.values()] });
        if (raw.length > legacyLimit) throw new Error("Workspace snapshot exceeds the storage limit.");
        storage().setItem(fallbackKey, raw);
        fallbackActive = true;
        bytes = raw.length;
        knownFiles = files;
        knownManifests = manifests;
        remotePaths = remote;
        writes.forEach((write) => { if (write.upstream) upstreamBodies.set(write.upstream, write.content); });
        pruneUpstream();
        try { storage().removeItem(legacyKey); } catch {}
    };
    // Decide every record this save writes before the transaction opens: hashing is asynchronous and would let it commit.
    const plan = async (workspace, rewrite, given) => {
        const buckets = Object.entries(bucketsOf(workspace)).filter(([, bucket]) => bucket?.source && typeof bucket.source === "object");
        const prefixes = buckets.map(([prefix]) => prefix).sort((left, right) => right.length - left.length);
        // A new or refreshed bucket takes the manifest the loader sent, or is described from its files when there is none (a
        // bucket loaded before manifests). Otherwise a bucket keeps its manifest while its pinned source is unchanged.
        const supplied = new Map(buckets.filter(([prefix]) => Array.isArray(given?.[prefix])).map(([prefix]) => [prefix, given[prefix].filter(validEntry)]));
        const kept = new Map(buckets.filter(([prefix, bucket]) => !supplied.has(prefix) && sameSource(knownManifests.get(prefix)?.source, bucket.source)).map(([prefix]) => [prefix, knownManifests.get(prefix)]));
        const described = new Set(buckets.filter(([prefix]) => !kept.has(prefix)).map(([prefix]) => prefix));
        // A bucket moving into or out of `remote` writes every file again: a pointer and body for a kept mode, no record for
        // `remote`. Between `saved` and `cached` only the manifest's mode changes.
        const moved = (prefix, bucket) => kept.has(prefix) && kept.get(prefix).mode !== modeOf(bucket);
        const restaged = new Set(buckets.filter(([prefix, bucket]) => moved(prefix, bucket) && (kept.get(prefix).mode === "remote") !== (modeOf(bucket) === "remote")).map(([prefix]) => prefix));
        const expected = new Map([...supplied.values(), ...[...kept.values()].map((manifest) => manifest.entries)].flat().map((entry) => [entry.path, entry.blob]));
        const records = new Map();
        const ids = new Map();
        for (const file of workspace.files) {
            const prefix = workspaceBucketOf(file.path, prefixes);
            const write = rewrite || knownFiles.get(file.path) !== file.content || (prefix !== null && (described.has(prefix) || restaged.has(prefix)));
            if (write) {
                const { record, data } = prefix === null ? { record: imageRecord(file), data: null } : await body(file);
                const id = data ? await gitBlobId(data, expected.get(file.path)?.length) : null;
                if (id) ids.set(file.path, { id, size: data.byteLength, mime: record.content instanceof Blob ? record.content.type : "text/plain" });
                records.set(file.path, { record, id, content: file.content });
            }
        }
        const hashed = (prefix) => workspace.files.filter((file) => file.path.startsWith(`${prefix}/`) && ids.has(file.path))
            .map((file) => ({ path: file.path, size: ids.get(file.path).size, blob: ids.get(file.path).id, mime: ids.get(file.path).mime }));
        const manifests = new Map(buckets.map(([prefix, bucket]) => {
            const unchanged = kept.has(prefix) && !moved(prefix, bucket);
            const entries = supplied.get(prefix) ?? kept.get(prefix)?.entries ?? hashed(prefix);
            return [prefix, unchanged ? kept.get(prefix) : { bucket: prefix, source: bucket.source, mode: modeOf(bucket), entries }];
        }));
        // Unchanged upstream content becomes a pointer, or no record in a `remote` bucket; an edited file or one without an id
        // stays in the overlay.
        const upstream = new Map([...manifests.values()].flatMap((manifest) => manifest.entries.map((entry) => [entry.path, { blob: entry.blob, mode: manifest.mode }])));
        const writes = [...records].map(([path, { record, id, content }]) => {
            const entry = id ? upstream.get(path) : undefined;
            if (entry?.blob === id && entry.mode === "remote") return { path, upstream: id, content };
            if (entry?.blob === id) return { path, pointer: { path, blob: id, ...(record.reference ? { reference: record.reference } : {}) }, body: record.content, size: ids.get(path).size };
            return { path, overlay: record };
        });
        return { manifests, writes };
    };
    const saveIndexed = async (workspace, db, given) => {
        const files = new Map(workspace.files.map((file) => [file.path, file.content]));
        // A schema 2 store is rewritten whole so repository files move into `blobs`.
        const rewrite = knownRevision !== null && pendingSchema === 2;
        const { manifests, writes: planned } = await plan(workspace, rewrite, given);
        const writes = await Promise.all(planned.map(async (write) => {
            if (write.overlay) return { ...write, overlay: { ...write.overlay, content: await storable(write.overlay.content, db) } };
            return write.pointer ? { ...write, body: await storable(write.body, db) } : write;
        }));
        const remote = remoteAfter(files, writes);
        const nextBytes = workspace.files.filter((file) => !remote.has(file.path)).reduce((total, file) => total + contentBytes(file.content), 0);
        const transaction = db.transaction(stores, "readwrite");
        const done = complete(transaction);
        const state = transaction.objectStore("state");
        let current;
        try { current = await request(state.get("workspace")); }
        catch (error) { await done.catch(() => {}); throw error; }
        const revision = current?.schema === 2 || current?.schema === schema ? current.revision ?? "unversioned" : null;
        if (revision !== knownRevision) {
            transaction.abort();
            await done.catch(() => {});
            throw conflict;
        }
        const nextRevision = globalThis.crypto?.randomUUID?.() ?? `${Date.now()}:${Math.random()}`;
        const removed = [...knownFiles.keys()].filter((path) => !files.has(path));
        const changed = writes.filter((write) => !write.upstream).map((write) => write.path);
        // Files now equal to their `remote` upstream body; other windows take the body from memory.
        const restored = writes.filter((write) => write.upstream).map((write) => write.path);
        const pointers = new Map([...knownPointers].filter(([path]) => files.has(path)));
        writes.forEach((write) => { if (write.pointer) pointers.set(write.path, write.pointer.blob); else pointers.delete(write.path); });
        // A body stays while a pointer or a kept manifest references it; anything else is collected.
        const referenced = new Set([...pointers.values(), ...[...manifests.values()].filter((manifest) => manifest.mode !== "remote").flatMap((manifest) => manifest.entries.map((entry) => entry.blob))]);
        const added = new Set();
        const collected = [...knownBlobs].filter((id) => !referenced.has(id));
        const manifestsChanged = [...manifests.keys()].some((prefix) => manifests.get(prefix) !== knownManifests.get(prefix)) || [...knownManifests.keys()].some((prefix) => !manifests.has(prefix));
        try {
            const fileStore = transaction.objectStore("files");
            const blobStore = transaction.objectStore("blobs");
            const manifestStore = transaction.objectStore("manifests");
            for (const path of removed) fileStore.delete(path);
            for (const write of writes) {
                if (write.overlay) fileStore.put(write.overlay);
                // Only a path that had a record (an edit or a pointer) needs deleting.
                else if (write.upstream) { if (knownFiles.has(write.path) && !remotePaths.has(write.path)) fileStore.delete(write.path); }
                else {
                    fileStore.put(write.pointer);
                    if (!knownBlobs.has(write.pointer.blob) && !added.has(write.pointer.blob)) {
                        blobStore.put({ id: write.pointer.blob, content: write.body, bytes: write.size });
                        added.add(write.pointer.blob);
                    }
                }
            }
            for (const id of collected) blobStore.delete(id);
            for (const prefix of knownManifests.keys()) if (!manifests.has(prefix)) manifestStore.delete(prefix);
            for (const [prefix, manifest] of manifests) if (manifest !== knownManifests.get(prefix)) manifestStore.put(manifest);
            const { files: _omitted, ...metadata } = workspace;
            state.put({ schema, revision: nextRevision, workspace: strip(metadata), bytes: nextBytes }, "workspace");
        } catch (error) {
            transaction.abort();
            await done.catch(() => {});
            throw error;
        }
        await done;
        const grown = [...changed, ...restored].some((path) => !knownFiles.has(path));
        lastChange = { previous: revision, revision: nextRevision, changed, upstream: restored, removed, paths: grown || removed.length ? workspace.files.map((file) => file.path) : null, manifests: manifestsChanged };
        knownFiles = files;
        knownPointers = pointers;
        knownManifests = manifests;
        remotePaths = remote;
        writes.forEach((write) => { if (write.upstream) upstreamBodies.set(write.upstream, write.content); });
        pruneUpstream();
        knownBlobs = new Set([...knownBlobs, ...added].filter((id) => !collected.includes(id)));
        knownRevision = nextRevision;
        pendingSchema = schema;
        bytes = nextBytes;
        try { storage().removeItem(legacyKey); } catch {}
    };
    const snapshot = (key) => {
        try {
            const raw = storage().getItem(key);
            const saved = raw && raw.length <= legacyLimit ? JSON.parse(raw) : null;
            return saved?.schema === 1 && saved.workspace ? saved : null;
        } catch { return null; }
    };
    // Read only the records another window's save wrote; `null` when this window must restore in full instead.
    const applyChanges = async (text) => {
        let notice = null;
        try { notice = JSON.parse(text); } catch {}
        const usable = notice && typeof notice === "object" && !fallbackActive && !recoveryTimedOut && Boolean(indexedDB()) && knownRevision !== null
            && notice.previous === knownRevision && typeof notice.revision === "string" && Array.isArray(notice.changed) && Array.isArray(notice.removed)
            && (notice.paths === null || Array.isArray(notice.paths));
        let saved = null;
        let entries = [];
        let blobIds = [];
        let manifests = null;
        try {
            if (usable) {
                const db = await open();
                const transaction = db.transaction(stores, "readonly");
                const done = complete(transaction);
                const state = request(transaction.objectStore("state").get("workspace"));
                const records = Promise.all(notice.changed.map((path) => readRecord(transaction, path)));
                // Another window may have written or collected bodies; its key list keeps this window's later saves exact.
                const keys = request(transaction.objectStore("blobs").getAllKeys());
                const manifestRecords = notice.manifests ? request(transaction.objectStore("manifests").getAll()) : Promise.resolve(null);
                [saved, entries, blobIds, manifests] = await Promise.all([state, records, keys, manifestRecords, done]);
            }
        } catch { saved = null; }
        const manifestMap = manifests ? new Map(manifests.map((manifest) => [manifest.bucket, manifest])) : knownManifests;
        // A file returned to its `remote` upstream body has no record; its body comes from memory, or a full restore runs.
        const upstreamIds = remoteBlobs(manifestMap);
        const upstream = (usable && Array.isArray(notice.upstream) ? notice.upstream : []).map((path) => ({ path, content: upstreamBodies.get(upstreamIds.get(path)) }));
        const current = usable && saved?.schema === schema && saved.revision === notice.revision && entries.every((entry) => entry)
            && upstream.every((file) => typeof file.content === "string");
        const changed = current ? await Promise.all(entries.map(async ({ record, content }) => ({ path: record.path, content: await restoredContent(record.blob ? { ...record, content } : record) }))) : [];
        if (current) {
            for (const path of notice.removed) { knownFiles.delete(path); knownPointers.delete(path); remotePaths.delete(path); baseline.delete(path); }
            entries.forEach(({ record }) => { remotePaths.delete(record.path); if (record.blob) knownPointers.set(record.path, record.blob); else knownPointers.delete(record.path); });
            upstream.forEach((file) => { knownPointers.delete(file.path); remotePaths.add(file.path); });
            for (const file of [...changed, ...upstream]) { knownFiles.set(file.path, file.content); baseline.set(file.path, file.content); }
            knownManifests = manifestMap;
            knownBlobs = new Set(blobIds);
            knownRevision = saved.revision ?? "unversioned";
            bytes = saved.bytes;
            baselinePaths = notice.paths ?? baselinePaths;
            baselineMetadata = saved.workspace;
            assets()?.retain(new Set([...baseline.values()].filter((content) => assets().is(content))));
        }
        // Manifests are attached only when they changed; the reader keeps its own otherwise.
        const metadata = { ...saved?.workspace, files: [] };
        return current ? { workspace: manifests ? attach(metadata) : metadata, changed: [...changed, ...upstream], removed: notice.removed } : null;
    };
    return {
        get recoveryTimedOut() { return recoveryTimedOut; },
        // Record bodies fetched for `remote` buckets at `paths` as stored, so saving neither hashes nor writes them. Returns
        // the paths adopted: unchanged `remote` files whose verified body `stageUpstream` holds.
        adopt(paths) {
            return serialized(() => {
                const upstream = remoteBlobs();
                const asked = Array.isArray(paths) ? paths : [];
                const adopted = asked.filter((path) => !knownFiles.has(path) && upstreamBodies.has(upstream.get(path)));
                for (const path of adopted) {
                    const content = upstreamBodies.get(upstream.get(path));
                    knownFiles.set(path, content);
                    baseline.set(path, content);
                    remotePaths.add(path);
                }
                // Bodies `keepFetched` already stored are adopted as they are.
                const kept = asked.filter((path) => keptFetched.has(path) && knownFiles.has(path));
                for (const path of kept) {
                    keptFetched.delete(path);
                    baseline.set(path, knownFiles.get(path));
                }
                const all = [...adopted, ...kept];
                if (all.length && baselinePaths) baselinePaths = [...new Set([...baselinePaths, ...all])].sort();
                return all;
            });
        },
        // Write verified bodies ({ path, blob, content }) of a `cached` or `saved` bucket as a fetch delivers them, one
        // transaction per call, so an interrupted fetch keeps what arrived. Only manifest files with no record are written: the
        // body into `blobs` and a pointer into `files`, without a new revision, as the save that follows would write them. A
        // later `adopt` returns these paths, so that save neither hashes nor writes them. Answers the paths written.
        keepFetched(bodies) {
            return serialized(async () => {
                const upstream = new Map([...knownManifests.values()].filter((manifest) => manifest.mode !== "remote").flatMap((manifest) => manifest.entries.map((entry) => [entry.path, entry.blob])));
                const fresh = (Array.isArray(bodies) ? bodies : []).filter((file) => typeof file?.path === "string" && typeof file.content === "string" && upstream.get(file.path) === file.blob && !knownFiles.has(file.path));
                const writable = fresh.length > 0 && !fallbackActive && knownRevision !== null && Boolean(indexedDB());
                let written = [];
                if (writable) {
                    try {
                        const db = await open();
                        const prepared = await Promise.all(fresh.map(async (file) => {
                            const { record, data } = await body(file);
                            return { file, record, data, content: await storable(record.content, db) };
                        }));
                        const transaction = db.transaction(["files", "blobs"], "readwrite");
                        const done = complete(transaction);
                        const added = new Set();
                        for (const { file, record, data, content } of prepared) {
                            transaction.objectStore("files").put({ path: file.path, blob: file.blob, ...(record.reference ? { reference: record.reference } : {}) });
                            if (!knownBlobs.has(file.blob) && !added.has(file.blob)) {
                                transaction.objectStore("blobs").put({ id: file.blob, content, bytes: data.byteLength });
                                added.add(file.blob);
                            }
                        }
                        await done;
                        for (const { file } of prepared) {
                            knownFiles.set(file.path, file.content);
                            knownPointers.set(file.path, file.blob);
                            keptFetched.add(file.path);
                        }
                        knownBlobs = new Set([...knownBlobs, ...added]);
                        bytes += prepared.reduce((total, { data }) => total + data.byteLength, 0);
                        written = prepared.map(({ file }) => file.path);
                    } catch {
                        written = [];
                    }
                }
                return written;
            });
        },
        // Saved paths of repository buckets that differ from their upstream body or have none (edits and local additions),
        // sorted. A body whose id cannot be computed counts as edited, so a refresh never overwrites it unasked.
        edited() {
            return serialized(async () => {
                const prefixes = [...knownManifests.keys()].sort((left, right) => right.length - left.length);
                const upstream = new Map([...knownManifests.values()].flatMap((manifest) => manifest.entries.map((entry) => [entry.path, entry.blob])));
                const hashes = new Map();
                const edited = [];
                for (const [path, content] of knownFiles) {
                    const blob = upstream.get(path);
                    const unchanged = remotePaths.has(path) || (blob !== undefined && knownPointers.get(path) === blob);
                    if (workspaceBucketOf(path, prefixes) !== null && !unchanged) {
                        const memo = editedHashes.get(path);
                        const id = blob === undefined ? null : memo?.[0] === content ? memo[1] : await gitBlobId((await body({ path, content })).data, blob.length);
                        if (blob !== undefined) hashes.set(path, [content, id]);
                        if (id === null || id !== blob) edited.push(path);
                    }
                }
                editedHashes = hashes;
                return edited.sort();
            });
        },
        // Bytes each bucket keeps in storage, keyed by bucket; an unchanged `remote` file keeps none.
        bucketBytes() {
            return serialized(() => {
                const prefixes = [...knownManifests.keys()].sort((left, right) => right.length - left.length);
                const totals = Object.fromEntries(prefixes.map((prefix) => [prefix, 0]));
                for (const [path, content] of knownFiles) {
                    const prefix = remotePaths.has(path) ? null : workspaceBucketOf(path, prefixes);
                    if (prefix !== null) totals[prefix] += contentBytes(content);
                }
                return totals;
            });
        },
        // Keep verified `remote` bodies ({ blob, content }) in memory; a save drops those no `remote` manifest references.
        stageUpstream(bodies) {
            for (const entry of Array.isArray(bodies) ? bodies : []) {
                if (/^[a-f0-9]{40}(?:[a-f0-9]{24})?$/.test(entry?.blob ?? "") && typeof entry.content === "string") upstreamBodies.set(entry.blob, entry.content);
            }
        },
        // The notice other windows receive after a save: JSON naming the revisions and the paths it wrote, or a bare
        // token (a full restore) when the change is unknown or too large to describe.
        changeNotice() {
            const notice = lastChange ? JSON.stringify(lastChange) : "";
            return notice && notice.length <= noticeLimit ? notice : globalThis.crypto?.randomUUID?.() ?? String(Date.now());
        },
        // Apply another window's save. Returns `{ workspace, changed, removed }` with only the changed records when this
        // window holds the notice's previous revision, or `{ full }` with a complete restore otherwise.
        async restoreChanges(text) {
            const applied = await serialized(() => applyChanges(text));
            return applied ?? { full: await this.restore() };
        },
        async status() {
            await pending;
            let usage = null;
            let quota = null;
            let persistent = null;
            try { ({ usage = null, quota = null } = await manager()?.estimate() || {}); } catch {}
            usage = Number.isSafeInteger(usage) && usage >= 0 ? usage : null;
            quota = Number.isSafeInteger(quota) && quota > 0 ? quota : null;
            try { persistent = await manager()?.persisted?.() ?? null; } catch {}
            persistent = typeof persistent === "boolean" ? persistent : null;
            return { bytes, failed, usage, quota, persistent };
        },
        // Ask the browser not to evict this site's data on its own; false when it declines or cannot promise that.
        async protect() {
            try { return await manager()?.persist?.() === true; } catch { return false; }
        },
        // Reads run in the save queue; a legacy or schema 2 workspace found by the read is migrated after it, since saving queues too.
        async restore() {
            const workspace = await serialized(() => this.restoreSnapshot());
            const migration = pendingMigration;
            pendingMigration = null;
            if (migration) await save(migration);
            return remember(workspace);
        },
        async restoreSnapshot() {
            const workspace = await this.readSnapshot();
            const registry = assets();
            return registry && Array.isArray(workspace?.files) ? { ...workspace, files: workspace.files.map((file) => ({ path: file.path, content: binaryPath(file.path) ? registry.fromDataUrl(file.content) : file.content })) } : workspace;
        },
        async readSnapshot() {
            const fallback = restoreLocal(fallbackKey);
            if (fallback) {
                fallbackActive = true;
                knownFiles = new Map((Array.isArray(fallback.files) ? fallback.files : []).map((file) => [file.path, file.content]));
                remotePaths = new Set();
                return withUpstream(fallback);
            }
            const timeoutError = new Error("Workspace recovery timed out.");
            try {
                if (!indexedDB()) return restoreLocal(legacyKey);
                let timer;
                const timeout = new Promise((_, reject) => {
                    timer = setTimeout(() => reject(timeoutError), restoreTimeoutMs);
                });
                let saved, entries, manifests, blobs;
                try {
                    const db = await Promise.race([open(), timeout]);
                    const transaction = db.transaction(stores, "readonly");
                    const done = complete(transaction);
                    const state = request(transaction.objectStore("state").get("workspace"));
                    const files = request(transaction.objectStore("files").getAll());
                    const manifestRecords = request(transaction.objectStore("manifests").getAll());
                    // Collection on every save keeps `blobs` to the bodies the workspace references.
                    const bodies = request(transaction.objectStore("blobs").getAll());
                    [saved, entries, manifests, blobs] = await Promise.race([Promise.all([state, files, manifestRecords, bodies, done]), timeout]);
                }
                finally { clearTimeout(timer); }
                if (recoveryTimedOut) return null;
                if (saved?.schema === 2 || saved?.schema === schema) {
                    const contents = new Map(blobs.map((stored) => [stored.id, stored.content]));
                    // A pointer whose body is missing cannot be shown; it is dropped rather than restored as empty content.
                    const present = entries.filter((file) => !file.blob || contents.has(file.blob));
                    const restored = await Promise.all(present.map(async (file) => ({ path: file.path, content: await restoredContent(file.blob ? { ...file, content: contents.get(file.blob) } : file) })));
                    knownFiles = new Map(restored.map((file) => [file.path, file.content]));
                    knownPointers = new Map(present.filter((file) => file.blob).map((file) => [file.path, file.blob]));
                    knownManifests = new Map(manifests.map((manifest) => [manifest.bucket, manifest]));
                    knownBlobs = new Set(contents.keys());
                    remotePaths = new Set();
                    knownRevision = saved.revision ?? "unversioned";
                    pendingSchema = saved.schema;
                    bytes = saved.bytes;
                    const workspace = withUpstream({ ...saved.workspace, files: restored });
                    if (saved.schema === 2 && restored.length) pendingMigration = workspace;
                    return workspace;
                }
                forget();
                bytes = 0;
                fallbackActive = false;
                const workspace = restoreLocal(legacyKey);
                if (workspace?.files?.length) pendingMigration = workspace;
                return workspace;
            } catch (error) {
                if (error === timeoutError) {
                    recoveryTimedOut = true;
                    failed = true;
                }
                return restoreLocal(legacyKey);
            }
        },
        save,
        saveChanges,
        delete() {
            const work = pending.then(async () => {
                let indexedCleared = true;
                try {
                    if (indexedDB()) {
                        const db = await open();
                        const transaction = db.transaction(stores, "readwrite");
                        const done = complete(transaction);
                        try {
                            stores.forEach((name) => transaction.objectStore(name).clear());
                        } catch (error) {
                            transaction.abort();
                            await done.catch(() => {});
                            throw error;
                        }
                        await done;
                    }
                } catch { indexedCleared = false; }
                try {
                    storage().removeItem(fallbackKey);
                    storage().removeItem(legacyKey);
                    storage().removeItem("acorn.workspace-consent.v1");
                    forget();
                    baseline = new Map();
                    baselinePaths = null;
                    baselineMetadata = null;
                    fallbackActive = false;
                    bytes = 0;
                    failed = false;
                    return indexedCleared;
                } catch { return false; }
            });
            pending = work.then(() => {});
            return work;
        },
    };
}
window.acornWorkspaceStorage = createWorkspaceStorage();
window.dispatchEvent?.(new Event("acorn-workspace-storage-ready"));
