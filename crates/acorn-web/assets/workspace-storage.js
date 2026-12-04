function createWorkspaceStorage(storage = () => window.localStorage, indexedDB = () => window.indexedDB, manager = () => navigator.storage, restoreTimeoutMs = 8000) {
    const legacyKey = "acorn.workspace.v1";
    const fallbackKey = "acorn.workspace.fallback.v1";
    const legacyLimit = 33 * 1024 * 1024;
    let database;
    let pending = Promise.resolve();
    let knownFiles = new Map();
    let knownRevision = null;
    // Contents of the last workspace saved or restored; changed-file updates are applied on top of it.
    let baseline = new Map();
    let fallbackActive = false;
    let bytes = 0;
    let failed = false;
    let recoveryTimedOut = false;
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
    const imageRecord = (file) => {
        const match = /^data:(image\/(?:png|jpeg|webp));base64,(.*)$/s.exec(file.content);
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
        baseline = new Map((Array.isArray(workspace?.files) ? workspace.files : []).map((file) => [file.path, file.content]));
        return workspace;
    };
    const resolveChanges = (update) => {
        const changed = new Map((Array.isArray(update?.changed) ? update.changed : []).map((file) => [file.path, file.content]));
        const paths = Array.isArray(update?.paths) ? update.paths : [];
        const files = paths.map((path) => ({ path, content: changed.has(path) ? changed.get(path) : baseline.get(path) }));
        return files.every((file) => typeof file.content === "string") ? { ...update.workspace, files } : null;
    };
    const enqueue = (resolve) => {
        const work = pending.then(async () => {
            let saved = false;
            const workspace = recoveryTimedOut ? undefined : resolve();
            if (recoveryTimedOut) failed = true;
            else if (workspace === null) saved = null;
            else if (Array.isArray(workspace?.files)) {
                try {
                    if (fallbackActive) saveFallback(workspace);
                    else {
                        let db;
                        try { if (indexedDB()) db = await open(); } catch {}
                        if (db) await saveIndexed(workspace, db);
                        else saveFallback(workspace);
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
    const save = (workspace) => enqueue(() => workspace).then((saved) => saved === true);
    const saveChanges = async (update) => {
        const saved = await enqueue(() => resolveChanges(update));
        return saved === null ? "incomplete" : saved ? "saved" : "failed";
    };
    const saveFallback = (workspace) => {
        const raw = JSON.stringify({ schema: 1, workspace });
        if (raw.length > legacyLimit) throw new Error("Workspace snapshot exceeds the storage limit.");
        storage().setItem(fallbackKey, raw);
        fallbackActive = true;
        bytes = raw.length;
        try { storage().removeItem(legacyKey); } catch {}
    };
    const saveIndexed = async (workspace, db) => {
        const files = new Map(workspace.files.map((file) => [file.path, file.content]));
        const nextBytes = workspace.files.reduce((total, file) => total + file.content.length, 0);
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
        try {
            const stored = transaction.objectStore("files");
            for (const path of knownFiles.keys()) if (!files.has(path)) stored.delete(path);
            for (const file of workspace.files) if (knownFiles.get(file.path) !== file.content) stored.put(imageRecord(file));
            const { files: _omitted, ...metadata } = workspace;
            state.put({ schema: 2, revision: nextRevision, workspace: metadata, bytes: nextBytes }, "workspace");
        } catch (error) {
            transaction.abort();
            await done.catch(() => {});
            throw error;
        }
        await done;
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
    return {
        get recoveryTimedOut() { return recoveryTimedOut; },
        async status() {
            await pending;
            let usage = null;
            let quota = null;
            try { ({ usage = null, quota = null } = await manager()?.estimate() || {}); } catch {}
            usage = Number.isSafeInteger(usage) && usage >= 0 ? usage : null;
            quota = Number.isSafeInteger(quota) && quota > 0 ? quota : null;
            return { bytes, failed, usage, quota };
        },
        async restore() { return remember(await this.restoreSnapshot()); },
        async restoreSnapshot() {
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
                    const restored = await Promise.all(entries.map(async (file) => ({ path: file.path, content: file.content instanceof Blob ? await imageContent(file.content) : file.content })));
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
                if (workspace?.files?.length) await save(workspace);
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
