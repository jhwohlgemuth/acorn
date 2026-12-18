function createWorkspaceStorage(storage = () => window.localStorage, indexedDB = () => window.indexedDB, manager = () => navigator.storage, restoreTimeoutMs = 8000) {
    const legacyKey = "acorn.workspace.v1";
    const fallbackKey = "acorn.workspace.fallback.v1";
    const legacyLimit = 33 * 1024 * 1024;
    let database;
    let pending = Promise.resolve();
    let knownFiles = new Map();
    let knownRevision = null;
    // Contents, path order and metadata of the last workspace saved or restored; updates are applied on top of them.
    let baseline = new Map();
    let baselinePaths = null;
    let baselineMetadata = null;
    let fallbackActive = false;
    let bytes = 0;
    let failed = false;
    let recoveryTimedOut = false;
    // What the last successful IndexedDB save changed, so other windows can read only those records.
    let lastChange = null;
    // A legacy localStorage workspace read during restore, saved to IndexedDB once the read leaves the queue.
    let legacyMigration = null;
    const noticeLimit = 256 * 1024;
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
    // A stored Blob or legacy `data:` URL becomes an asset reference again, keeping the bytes out of the update payload.
    const restoredContent = async (file) => {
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
    const open = () => {
        if (!database) database = new Promise((resolve, reject) => {
            const operation = indexedDB().open("acorn.workspace", 2);
            let blocked = false;
            operation.onupgradeneeded = () => {
                const db = operation.result;
                if (!db.objectStoreNames.contains("state")) db.createObjectStore("state");
                if (!db.objectStoreNames.contains("files")) db.createObjectStore("files", { keyPath: "path" });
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
    const restoreLocal = (key) => {
        const workspace = snapshot(key);
        try { bytes = workspace ? storage().getItem(key).length : 0; } catch {}
        return workspace;
    };
    const remember = (workspace) => {
        const files = Array.isArray(workspace?.files) ? workspace.files : [];
        baseline = new Map(files.map((file) => [file.path, file.content]));
        baselinePaths = workspace ? files.map((file) => file.path) : null;
        const { files: _omitted, ...metadata } = workspace ?? {};
        baselineMetadata = workspace ? metadata : null;
        assets()?.retain(new Set(files.map((file) => file.content).filter((content) => assets().is(content))));
        return workspace;
    };
    // An update omits `workspace` (metadata) or `paths` when they are unchanged; without a baseline for them it is incomplete.
    const resolveChanges = (update) => {
        const changed = new Map((Array.isArray(update?.changed) ? update.changed : []).map((file) => [file.path, file.content]));
        const paths = Array.isArray(update?.paths) ? update.paths : baselinePaths;
        const metadata = update?.workspace ?? baselineMetadata;
        const files = (paths ?? []).map((path) => ({ path, content: changed.has(path) ? changed.get(path) : baseline.get(path) }));
        return paths && metadata && files.every((file) => typeof file.content === "string") ? { ...metadata, files } : null;
    };
    const enqueue = (resolve) => {
        const work = pending.then(async () => {
            let saved = false;
            const workspace = recoveryTimedOut ? undefined : resolve();
            if (recoveryTimedOut) failed = true;
            else if (workspace === null) saved = null;
            else if (Array.isArray(workspace?.files)) {
                try {
                    if (fallbackActive) await saveFallback(workspace);
                    else {
                        let db;
                        try { if (indexedDB()) db = await open(); } catch {}
                        if (db) await saveIndexed(workspace, db);
                        else await saveFallback(workspace);
                    }
                    failed = false;
                    saved = true;
                    remember(workspace);
                } catch { failed = true; }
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
        return saved === null ? "incomplete" : saved ? "saved" : "failed";
    };
    // The localStorage copy cannot hold Blobs, so asset references are written out as `data:` URLs.
    const saveFallback = async (workspace) => {
        lastChange = null;
        const raw = JSON.stringify({ schema: 1, workspace: assets() ? await assets().inline(workspace) : workspace });
        if (raw.length > legacyLimit) throw new Error("Workspace snapshot exceeds the storage limit.");
        storage().setItem(fallbackKey, raw);
        fallbackActive = true;
        bytes = raw.length;
        try { storage().removeItem(legacyKey); } catch {}
    };
    const saveIndexed = async (workspace, db) => {
        const files = new Map(workspace.files.map((file) => [file.path, file.content]));
        const nextBytes = workspace.files.reduce((total, file) => total + contentBytes(file.content), 0);
        const transaction = db.transaction(["state", "files"], "readwrite");
        const done = complete(transaction);
        const state = transaction.objectStore("state");
        let current;
        try { current = await request(state.get("workspace")); }
        catch (error) { await done.catch(() => {}); throw error; }
        const revision = current?.schema === 2 ? current.revision ?? "unversioned" : null;
        if (revision !== knownRevision) {
            transaction.abort();
            await done.catch(() => {});
            throw new Error("Workspace changed in another tab.");
        }
        const nextRevision = globalThis.crypto?.randomUUID?.() ?? `${Date.now()}:${Math.random()}`;
        const removed = [...knownFiles.keys()].filter((path) => !files.has(path));
        const changed = workspace.files.filter((file) => knownFiles.get(file.path) !== file.content).map((file) => file.path);
        try {
            const stored = transaction.objectStore("files");
            for (const path of removed) stored.delete(path);
            for (const file of workspace.files) if (knownFiles.get(file.path) !== file.content) stored.put(imageRecord(file));
            const { files: _omitted, ...metadata } = workspace;
            state.put({ schema: 2, revision: nextRevision, workspace: metadata, bytes: nextBytes }, "workspace");
        } catch (error) {
            transaction.abort();
            await done.catch(() => {});
            throw error;
        }
        await done;
        const added = changed.some((path) => !knownFiles.has(path));
        lastChange = { previous: revision, revision: nextRevision, changed, removed, paths: added || removed.length ? workspace.files.map((file) => file.path) : null };
        knownFiles = files;
        knownRevision = nextRevision;
        bytes = nextBytes;
        try { storage().removeItem(legacyKey); } catch {}
    };
    const snapshot = (key) => {
        try {
            const raw = storage().getItem(key);
            const saved = raw && raw.length <= legacyLimit ? JSON.parse(raw) : null;
            return saved?.schema === 1 ? saved.workspace : null;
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
        try {
            if (usable) {
                const db = await open();
                const transaction = db.transaction(["state", "files"], "readonly");
                const done = complete(transaction);
                const files = transaction.objectStore("files");
                const state = request(transaction.objectStore("state").get("workspace"));
                const records = Promise.all(notice.changed.map((path) => request(files.get(path))));
                [saved, entries] = await Promise.all([state, records, done]);
            }
        } catch { saved = null; }
        const current = usable && saved?.schema === 2 && saved.revision === notice.revision && entries.every((entry) => entry);
        const changed = current ? await Promise.all(entries.map(async (file) => ({ path: file.path, content: await restoredContent(file) }))) : [];
        if (current) {
            for (const path of notice.removed) { knownFiles.delete(path); baseline.delete(path); }
            for (const file of changed) { knownFiles.set(file.path, file.content); baseline.set(file.path, file.content); }
            knownRevision = saved.revision ?? "unversioned";
            bytes = saved.bytes;
            baselinePaths = notice.paths ?? baselinePaths;
            baselineMetadata = saved.workspace;
            assets()?.retain(new Set([...baseline.values()].filter((content) => assets().is(content))));
        }
        return current ? { workspace: { ...saved.workspace, files: [] }, changed, removed: notice.removed } : null;
    };
    return {
        get recoveryTimedOut() { return recoveryTimedOut; },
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
            try { ({ usage = null, quota = null } = await manager()?.estimate() || {}); } catch {}
            usage = Number.isSafeInteger(usage) && usage >= 0 ? usage : null;
            quota = Number.isSafeInteger(quota) && quota > 0 ? quota : null;
            return { bytes, failed, usage, quota };
        },
        // Reads run in the save queue; a legacy workspace found by the read is migrated after it, since saving queues too.
        async restore() {
            const workspace = await serialized(() => this.restoreSnapshot());
            const migration = legacyMigration;
            legacyMigration = null;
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
                return fallback;
            }
            const timeoutError = new Error("Workspace recovery timed out.");
            try {
                if (!indexedDB()) return restoreLocal(legacyKey);
                let timer;
                const timeout = new Promise((_, reject) => {
                    timer = setTimeout(() => reject(timeoutError), restoreTimeoutMs);
                });
                let saved, entries;
                try {
                    const db = await Promise.race([open(), timeout]);
                    const transaction = db.transaction(["state", "files"], "readonly");
                    const done = complete(transaction);
                    const state = request(transaction.objectStore("state").get("workspace"));
                    const files = request(transaction.objectStore("files").getAll());
                    [saved, entries] = await Promise.race([Promise.all([state, files, done]), timeout]);
                }
                finally { clearTimeout(timer); }
                if (recoveryTimedOut) return null;
                if (saved?.schema === 2) {
                    const restored = await Promise.all(entries.map(async (file) => ({ path: file.path, content: await restoredContent(file) })));
                    knownFiles = new Map(restored.map((file) => [file.path, file.content]));
                    knownRevision = saved.revision ?? "unversioned";
                    bytes = saved.bytes;
                    return { ...saved.workspace, files: restored };
                }
                knownFiles = new Map();
                knownRevision = null;
                bytes = 0;
                fallbackActive = false;
                const workspace = restoreLocal(legacyKey);
                if (workspace?.files?.length) legacyMigration = workspace;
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
                        const transaction = db.transaction(["state", "files"], "readwrite");
                        const done = complete(transaction);
                        try {
                            transaction.objectStore("state").clear();
                            transaction.objectStore("files").clear();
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
                    knownFiles = new Map();
                    knownRevision = null;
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
