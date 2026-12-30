import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { chromium, webkit } from "playwright";

const script = await readFile(new URL("../assets/workspace-storage.js", import.meta.url), "utf8");

test("a stalled IndexedDB restore times out without overwriting saved files", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async () => {
            const oldWorkspace = { files: [{ path: "old.json", content: "{}" }] };
            await window.acornWorkspaceStorage.save(oldWorkspace);
            const getAll = IDBObjectStore.prototype.getAll;
            IDBObjectStore.prototype.getAll = () => ({});
            const stored = createWorkspaceStorage(() => localStorage, () => indexedDB, () => navigator.storage, 20);
            let restored, saved, timedOut, status;
            try {
                restored = await stored.restore();
                saved = await stored.save({ files: [{ path: "new.json", content: "{}" }] });
                timedOut = stored.recoveryTimedOut;
                status = await stored.status();
            } finally { IDBObjectStore.prototype.getAll = getAll; }
            const preserved = await createWorkspaceStorage().restore();
            return { restored, saved, timedOut, status, preserved: preserved.files[0].path };
        });
        assert.equal(result.restored, null);
        assert.equal(result.saved, false);
        assert.equal(result.timedOut, true);
        assert.equal(result.status.failed, true);
        assert.equal(result.preserved, "old.json");
    } finally { await browser.close(); }
});

test("IndexedDB migrates legacy data, stores large text and binary images, preserves failed saves, and deletes data", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.evaluate(() => localStorage.setItem("acorn.workspace.v1", JSON.stringify({ schema: 1, workspace: { files: [{ path: "old.json", content: "{}" }], validations: {}, selected: "old.json", skipped: 0 } })));
        await page.addScriptTag({ content: script });
        assert.deepEqual(await page.evaluate(async () => {
            const workspace = await window.acornWorkspaceStorage.restore();
            return [workspace.files[0].path, localStorage.getItem("acorn.workspace.v1")];
        }), ["old.json", null]);
        const image = "data:image/png;base64,iVBORw0KGgo=";
        const outcome = await page.evaluate(async (image) => {
            const storage = window.acornWorkspaceStorage;
            const big = "x".repeat(6 * 1024 * 1024);
            const workspace = { files: [{ path: "large.txt", content: big }, { path: "cover.png", content: image }], selected: "large.txt", validations: {}, skipped: 0 };
            const saved = await storage.save(workspace);
            const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const binary = await new Promise((resolve, reject) => { const request = db.transaction("files").objectStore("files").get("cover.png"); request.onsuccess = () => resolve(request.result.content instanceof Blob); request.onerror = () => reject(request.error); });
            db.close();
            const restored = await storage.restore();
            const status = await storage.status();
            return { saved, binary, length: restored.files.find(file => file.path === "large.txt").content.length, image: restored.files.find(file => file.path === "cover.png").content, bytes: status.bytes, quota: status.quota, local: localStorage.getItem("acorn.workspace.v1") };
        }, image);
        assert.equal(outcome.saved, true);
        assert.equal(outcome.binary, true);
        assert.equal(outcome.length, 6 * 1024 * 1024);
        assert.equal(outcome.image, image);
        assert.ok(outcome.bytes > 6 * 1024 * 1024);
        assert.ok(outcome.quota > 0);
        assert.equal(outcome.local, null);
        const unchangedFiles = await page.evaluate(async () => {
            const original = IDBObjectStore.prototype.put;
            let writes = 0;
            IDBObjectStore.prototype.put = function (value, ...args) { if (this.name === "files") writes += 1; return original.call(this, value, ...args); };
            const workspace = await window.acornWorkspaceStorage.restore();
            await window.acornWorkspaceStorage.save({ ...workspace, selected: "cover.png" });
            IDBObjectStore.prototype.put = original;
            return writes;
        });
        assert.equal(unchangedFiles, 0, "selection changes do not rewrite file records");
        const failure = await page.evaluate(async () => {
            const original = IDBObjectStore.prototype.put;
            IDBObjectStore.prototype.put = function (value, ...args) { if (value?.path === "new.json") throw new DOMException("Quota exceeded", "QuotaExceededError"); return original.call(this, value, ...args); };
            const saved = await window.acornWorkspaceStorage.save({ files: [{ path: "new.json", content: "{}" }], validations: {}, selected: "new.json", skipped: 0 });
            IDBObjectStore.prototype.put = original;
            const restored = await window.acornWorkspaceStorage.restore();
            return { saved, path: restored.files[0].path, failed: (await window.acornWorkspaceStorage.status()).failed };
        });
        assert.deepEqual(failure, { saved: false, path: "cover.png", failed: true });
        const failedDelete = await page.evaluate(async () => {
            const original = IDBObjectStore.prototype.clear;
            IDBObjectStore.prototype.clear = function (...args) { if (this.name === "files") throw new DOMException("Unavailable", "SecurityError"); return original.call(this, ...args); };
            const deleted = await window.acornWorkspaceStorage.delete();
            IDBObjectStore.prototype.clear = original;
            return { deleted, path: (await window.acornWorkspaceStorage.restore()).files[0].path };
        });
        assert.deepEqual(failedDelete, { deleted: false, path: "cover.png" });
        assert.equal(await page.evaluate(() => window.acornWorkspaceStorage.delete()), true);
        assert.equal(await page.evaluate(() => window.acornWorkspaceStorage.restore()), null);
    } finally { await browser.close(); }
});
test("a stale tab cannot recreate files after another tab deletes the workspace", async () => {
    const browser = await chromium.launch();
    try {
        const context = await browser.newContext();
        await context.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        const first = await context.newPage();
        const second = await context.newPage();
        for (const page of [first, second]) {
            await page.goto("http://127.0.0.1:7899/");
            await page.addScriptTag({ content: script });
        }
        const workspace = { files: [{ path: "record.json", content: "{}" }], selected: "record.json", validations: {}, skipped: 0 };
        assert.equal(await first.evaluate(value => window.acornWorkspaceStorage.save(value), workspace), true);
        assert.equal((await second.evaluate(() => window.acornWorkspaceStorage.restore())).files.length, 1);
        assert.equal(await first.evaluate(() => window.acornWorkspaceStorage.delete()), true);
        assert.equal(await second.evaluate(value => window.acornWorkspaceStorage.save(value), { ...workspace, selected: null }), false);
        assert.equal((await second.evaluate(() => window.acornWorkspaceStorage.status())).failed, true);
        assert.equal(await second.evaluate(() => window.acornWorkspaceStorage.saveChanges({ changed: [{ path: "record.json", content: "[]" }] })), "conflict");
        const fresh = await context.newPage();
        await fresh.goto("http://127.0.0.1:7899/");
        await fresh.addScriptTag({ content: script });
        assert.equal(await fresh.evaluate(() => window.acornWorkspaceStorage.restore()), null);
    } finally { await browser.close(); }
});
test("a local fallback remains authoritative after IndexedDB access recovers", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.evaluate(() => {
            window.originalOpen = IDBFactory.prototype.open;
            IDBFactory.prototype.open = () => { throw new DOMException("Blocked", "SecurityError"); };
        });
        await page.addScriptTag({ content: script });
        const workspace = { files: [{ path: "fallback.json", content: "{}" }], selected: "fallback.json", validations: {}, skipped: 0 };
        assert.equal(await page.evaluate(value => window.acornWorkspaceStorage.save(value), workspace), true);
        assert.ok(await page.evaluate(() => localStorage.getItem("acorn.v1.workspace.fallback")));
        await page.evaluate(() => { IDBFactory.prototype.open = window.originalOpen; });
        await page.addScriptTag({ content: script });
        assert.equal((await page.evaluate(() => window.acornWorkspaceStorage.restore())).files[0].path, "fallback.json");
        assert.equal(await page.evaluate(() => window.acornWorkspaceStorage.delete()), true);
        assert.equal(await page.evaluate(() => window.acornWorkspaceStorage.restore()), null);
    } finally { await browser.close(); }
});

test("another window applies a save from only its changed records and falls back to a full restore on a revision gap", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async () => {
            const image = "data:image/png;base64,iVBORw0KGgo=";
            const writer = createWorkspaceStorage();
            const reader = createWorkspaceStorage();
            const stale = createWorkspaceStorage();
            await writer.restore();
            await writer.save({ files: [{ path: "a.json", content: "{}" }, { path: "b.json", content: "[]" }], selected: "a.json", validations: {}, skipped: 0 });
            await reader.restore();
            await stale.restore();
            await writer.saveChanges({ workspace: { selected: "c.png", validations: {}, skipped: 0 }, paths: ["b.json", "c.png"], changed: [{ path: "b.json", content: "[1]" }, { path: "c.png", content: image }] });
            const notice = JSON.parse(writer.changeNotice());
            const delta = await reader.restoreChanges(writer.changeNotice());
            await writer.saveChanges({ changed: [{ path: "b.json", content: "[2]" }] });
            const second = await reader.restoreChanges(writer.changeNotice());
            const gap = await stale.restoreChanges(writer.changeNotice());
            const unknown = await reader.restoreChanges("token");
            const followUp = await reader.saveChanges({ changed: [{ path: "b.json", content: "[3]" }] });
            return { notice, delta, second, gap, unknown: Object.keys(unknown), followUp, files: (await createWorkspaceStorage().restore()).files };
        });
        assert.deepEqual(result.notice.changed, ["b.json", "c.png"]);
        assert.deepEqual(result.notice.removed, ["a.json"]);
        assert.deepEqual(result.notice.paths, ["b.json", "c.png"]);
        assert.deepEqual(result.delta, { workspace: { selected: "c.png", validations: {}, skipped: 0, files: [] }, changed: [{ path: "b.json", content: "[1]" }, { path: "c.png", content: "data:image/png;base64,iVBORw0KGgo=" }], removed: ["a.json"] });
        assert.deepEqual(result.second.changed, [{ path: "b.json", content: "[2]" }], "a content-only save sends one record");
        assert.deepEqual(result.second.removed, []);
        assert.deepEqual(result.gap.full.files.map(file => file.path), ["b.json", "c.png"], "a window behind by more than one save restores in full");
        assert.deepEqual(result.unknown, ["full"], "an unknown notice restores in full");
        assert.equal(result.followUp, "saved", "the applied change becomes the reader's baseline");
        assert.deepEqual(result.files.map(file => file.content), ["[3]", "data:image/png;base64,iVBORw0KGgo="]);
    } finally { await browser.close(); }
});

test("asset references store their Blob, restore without re-encoding, convert legacy data URLs and inline for the local fallback", async () => {
    const effects = await readFile(new URL("../assets/effects.js", import.meta.url), "utf8");
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.addScriptTag({ content: effects });
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async () => {
            const assets = window.acornAssets;
            const png = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10, 1, 2, 3]);
            const pdf = new TextEncoder().encode("%PDF-1.4 legacy");
            const reference = assets.register("image/png", png);
            const writer = createWorkspaceStorage();
            await writer.restore();
            const legacyPdf = `data:application/pdf;base64,${btoa(String.fromCharCode(...pdf))}`;
            const textDataUrl = `data:image/png;base64,${btoa(String.fromCharCode(...png))}`;
            await writer.save({ files: [{ path: "a.json", content: "{}" }, { path: "cover.png", content: reference }, { path: "brief.pdf", content: legacyPdf }, { path: "notes.txt", content: textDataUrl }], validations: {}, selected: "a.json", skipped: 0 });
            const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const record = await new Promise((resolve, reject) => { const request = db.transaction("files").objectStore("files").get("cover.png"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const state = await new Promise((resolve, reject) => { const request = db.transaction("state").objectStore("state").get("workspace"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            db.close();
            const restored = await createWorkspaceStorage().restore();
            const content = (path) => restored.files.find((file) => file.path === path).content;
            const restoredPdf = new Uint8Array(await assets.blob(content("brief.pdf")).arrayBuffer());
            const fallback = createWorkspaceStorage(() => localStorage, () => undefined);
            await fallback.save({ files: [{ path: "cover.png", content: reference }], validations: {}, selected: null, skipped: 0 });
            const local = JSON.parse(localStorage.getItem("acorn.v1.workspace.fallback")).workspace.files[0].content;
            const relocal = (await createWorkspaceStorage(() => localStorage, () => undefined).restore()).files[0].content;
            return {
                reference,
                blobStored: record.content instanceof Blob,
                recordReference: record.reference,
                bytes: state.bytes,
                cover: content("cover.png"),
                pdf: content("brief.pdf"),
                pdfBytes: Array.from(restoredPdf),
                expectedPdf: Array.from(pdf),
                legacyLength: legacyPdf.length,
                text: content("notes.txt"),
                textDataUrl,
                local,
                relocal,
            };
        });
        assert.equal(result.blobStored, true, "a referenced asset is stored as its Blob");
        assert.equal(result.recordReference, result.reference, "the reference is kept beside the Blob");
        assert.equal(result.text, result.textDataUrl, "a text file that looks like a data URL stays text");
        assert.equal(result.bytes, 2 + 11 + result.legacyLength + result.textDataUrl.length, "stored bytes count an asset's size, not its reference length");
        assert.equal(result.cover, result.reference, "restore adopts the Blob under its saved reference");
        assert.match(result.pdf, /^workspace-asset:application\/pdf;15;[0-9a-f]{32}$/, "a legacy PDF data URL becomes a reference");
        assert.deepEqual(result.pdfBytes, result.expectedPdf);
        assert.match(result.local, /^data:image\/png;base64,/, "the local fallback stores bytes, not a reference");
        assert.equal(result.relocal, result.reference, "restoring the local fallback converts it back to the same reference");
    } finally { await browser.close(); }
});

test("schema 3 migrates schema 2, stores unchanged repository files once by blob id, keeps edits in the overlay and collects unreferenced bodies", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        // A schema 2 store written by the previous release: two buckets sharing one body, plus a local file.
        const source = (project) => ({ kind: "github", host: "api.github.com", project, path: "", revision: "c".repeat(40) });
        const metadata = { buckets: { a: { source: source("o/a"), reference: "", file: false }, b: { source: source("o/b"), reference: "", file: false } }, selected: "a/x.json", validations: {}, skipped: 0 };
        await page.evaluate(async (metadata) => {
            const db = await new Promise((resolve, reject) => {
                const request = indexedDB.open("acorn.workspace", 2);
                request.onupgradeneeded = () => { request.result.createObjectStore("state"); request.result.createObjectStore("files", { keyPath: "path" }); };
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error);
            });
            const transaction = db.transaction(["state", "files"], "readwrite");
            transaction.objectStore("state").put({ schema: 2, revision: "r2", workspace: metadata, bytes: 9 }, "workspace");
            for (const [path, content] of [["a/x.json", "{}"], ["a/y.json", "[1]"], ["b/x.json", "{}"], ["local.json", "{}"]]) transaction.objectStore("files").put({ path, content });
            await new Promise((resolve) => { transaction.oncomplete = resolve; });
            db.close();
        }, metadata);
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async ({ metadata }) => {
            const source = (project) => ({ kind: "github", host: "api.github.com", project, path: "", revision: "c".repeat(40) });
            const id = async (text) => gitBlobId(new TextEncoder().encode(text));
            const read = async () => {
                const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const all = (store) => new Promise((resolve, reject) => { const request = db.transaction(store).objectStore(store).getAll(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const [files, blobs, manifests] = [await all("files"), await all("blobs"), await all("manifests")];
                db.close();
                return { files: Object.fromEntries(files.map((file) => [file.path, file.blob ? { blob: file.blob } : { content: file.content }])), blobs: blobs.map((stored) => stored.id).sort(), manifests: manifests.map((manifest) => [manifest.bucket, manifest.mode, manifest.entries.map((entry) => entry.path)]) };
            };
            const writer = createWorkspaceStorage();
            const restored = await writer.restore();
            const migrated = await read();
            const reader = createWorkspaceStorage();
            await reader.restore();
            await writer.saveChanges({ changed: [{ path: "a/y.json", content: "[2]" }] });
            const editNotice = await reader.restoreChanges(writer.changeNotice());
            const edited = await read();
            const reloaded = (await createWorkspaceStorage().restore()).files;
            await writer.saveChanges({ changed: [{ path: "a/y.json", content: "[1]" }] });
            const reverted = await reader.restoreChanges(writer.changeNotice());
            await writer.saveChanges({ workspace: { ...metadata, buckets: { a: metadata.buckets.a } }, paths: ["a/x.json", "a/y.json", "local.json"], changed: [] });
            const withoutB = await read();
            await writer.saveChanges({ workspace: { ...metadata, buckets: {}, selected: "local.json" }, paths: ["local.json"], changed: [] });
            const local = await read();
            const refreshed = { ...metadata.buckets.a, source: { ...source("o/a"), revision: "d".repeat(40) } };
            await writer.saveChanges({ workspace: { ...metadata, buckets: { a: refreshed } }, paths: ["a/x.json", "local.json"], changed: [{ path: "a/x.json", content: "{\"v\":2}" }] });
            const refreshedState = await read();
            return {
                ids: { empty: await id("{}"), one: await id("[1]"), two: await id('{"v":2}') },
                restored: restored.files.map((file) => [file.path, file.content]),
                migrated, edited, editNotice: editNotice.changed, reloaded: reloaded.map((file) => [file.path, file.content]), reverted: reverted.changed, withoutB, local, refreshedState,
            };
        }, { metadata });
        const { ids } = result;
        assert.deepEqual(result.restored, [["a/x.json", "{}"], ["a/y.json", "[1]"], ["b/x.json", "{}"], ["local.json", "{}"]]);
        assert.deepEqual(result.migrated.files, { "a/x.json": { blob: ids.empty }, "a/y.json": { blob: ids.one }, "b/x.json": { blob: ids.empty }, "local.json": { content: "{}" } }, "repository files become pointers; the local file stays in the overlay");
        assert.deepEqual(result.migrated.blobs, [ids.empty, ids.one].sort(), "a body shared by two buckets is stored once");
        assert.deepEqual(result.migrated.manifests, [["a", "saved", ["a/x.json", "a/y.json"]], ["b", "saved", ["b/x.json"]]]);
        assert.deepEqual(result.edited.files["a/y.json"], { content: "[2]" }, "an edited repository file moves to the overlay");
        assert.deepEqual(result.editNotice, [{ path: "a/y.json", content: "[2]" }], "another window reads an overlay record from the notice");
        assert.deepEqual(result.edited.blobs, [ids.empty, ids.one].sort(), "the upstream body stays while the manifest references it");
        assert.deepEqual(result.reloaded.find(([path]) => path === "a/y.json"), ["a/y.json", "[2]"], "the overlay wins on restore");
        assert.deepEqual(result.reverted, [{ path: "a/y.json", content: "[1]" }], "another window reads a pointer's body from the notice");
        assert.deepEqual(result.withoutB.manifests.map(([bucket]) => bucket), ["a"]);
        assert.deepEqual(result.withoutB.blobs, [ids.empty, ids.one].sort(), "bucket a still references both bodies");
        assert.deepEqual(result.local, { files: { "local.json": { content: "{}" } }, blobs: [], manifests: [] }, "removing every bucket collects its bodies");
        assert.deepEqual(result.refreshedState.files["a/x.json"], { blob: ids.two }, "a bucket at a new revision is described again from its files");
        assert.deepEqual(result.refreshedState.blobs, [ids.two]);
    } finally { await browser.close(); }
});

test("a kept bucket writes fetched bodies as they arrive, keeps them after an interruption and adopts them without a rewrite", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async () => {
            const read = async () => {
                const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const all = (name) => new Promise((resolve, reject) => { const request = db.transaction(name).objectStore(name).getAll(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const state = await new Promise((resolve, reject) => { const request = db.transaction("state").objectStore("state").get("workspace"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const [files, blobs] = await Promise.all([all("files"), all("blobs")]);
                db.close();
                return { files: files.map((file) => `${file.path}:${file.blob ? "pointer" : "overlay"}`).sort(), blobs: blobs.length, revision: state.revision };
            };
            const text = (value) => new TextEncoder().encode(value);
            const upstream = { "bucket-1/a.json": "{\"a\":1}", "bucket-1/b.json": "{\"b\":2}", "bucket-1/c.json": "{\"c\":3}" };
            const entries = await Promise.all(Object.entries(upstream).map(async ([path, content]) => ({ path, size: text(content).byteLength, blob: await gitBlobId(text(content)), mime: "text/plain" })));
            const blob = (path) => entries.find((entry) => entry.path === path).blob;
            const source = { kind: "github", host: "api.github.com", project: "o/r", path: "", revision: "d".repeat(40) };
            const metadata = (storage) => ({ buckets: { "bucket-1": { source, reference: "main", file: false, storage } }, selected: "bucket-1/a.json", validations: {}, skipped: 0 });
            const storage = window.acornWorkspaceStorage;
            // A restored `cached` bucket holds a.json; b.json and c.json are still being fetched.
            await storage.saveChanges({ changed: [{ path: "bucket-1/a.json", content: upstream["bucket-1/a.json"] }], workspace: metadata("cached"), paths: ["bucket-1/a.json"], manifests: { "bucket-1": entries } });
            const before = await read();
            const written = await storage.keepFetched([
                { path: "bucket-1/b.json", blob: blob("bucket-1/b.json"), content: upstream["bucket-1/b.json"] },
                { path: "bucket-1/c.json", blob: blob("bucket-1/a.json"), content: upstream["bucket-1/c.json"] },
                { path: "bucket-1/a.json", blob: blob("bucket-1/a.json"), content: upstream["bucket-1/a.json"] },
            ]);
            const afterKeep = await read();
            // The fetch stops here (a closed tab); the next visit restores what arrived.
            const interrupted = await createWorkspaceStorage().restore();
            const adopted = await storage.adopt(["bucket-1/b.json"]);
            const writes = { files: 0, blobs: 0 };
            const put = IDBObjectStore.prototype.put;
            IDBObjectStore.prototype.put = function (value, ...args) { if (this.name in writes) writes[this.name] += 1; return put.call(this, value, ...args); };
            const saved = await storage.saveChanges({ changed: [], workspace: metadata("cached"), paths: ["bucket-1/a.json", "bucket-1/b.json"] });
            IDBObjectStore.prototype.put = put;
            // A `remote` bucket never writes bodies.
            await storage.saveChanges({ changed: [], workspace: metadata("remote") });
            const remote = await storage.keepFetched([{ path: "bucket-1/c.json", blob: blob("bucket-1/c.json"), content: upstream["bucket-1/c.json"] }]);
            return { before, written, afterKeep, interrupted: interrupted.files.map((file) => file.path).sort(), adopted, saved, writes, remote };
        });
        assert.deepEqual(result.before.files, ["bucket-1/a.json:pointer"]);
        assert.deepEqual(result.written, ["bucket-1/b.json"], "only a manifest file with its own blob id and no record is written");
        assert.deepEqual(result.afterKeep.files, ["bucket-1/a.json:pointer", "bucket-1/b.json:pointer"]);
        assert.equal(result.afterKeep.blobs, 2);
        assert.equal(result.afterKeep.revision, result.before.revision, "a kept batch does not start a new revision");
        assert.deepEqual(result.interrupted, ["bucket-1/a.json", "bucket-1/b.json"]);
        assert.deepEqual(result.adopted, ["bucket-1/b.json"]);
        assert.equal(result.saved, "saved");
        assert.deepEqual(result.writes, { files: 0, blobs: 0 }, "an adopted body is not written again");
        assert.deepEqual(result.remote, []);
    } finally {
        await browser.close();
    }
});
test("a remote bucket stores only its manifest and edits, restores without bodies, adopts fetched bodies and serves reverts from memory", async () => {
    const browser = await chromium.launch();
    try {
        const page = await browser.newPage();
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        await page.goto("http://127.0.0.1:7899/");
        await page.addScriptTag({ content: script });
        const result = await page.evaluate(async () => {
            const read = async () => {
                const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const all = (name) => new Promise((resolve, reject) => { const request = db.transaction(name).objectStore(name).getAll(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const state = await new Promise((resolve, reject) => { const request = db.transaction("state").objectStore("state").get("workspace"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
                const [files, blobs, manifests] = await Promise.all([all("files"), all("blobs"), all("manifests")]);
                db.close();
                return { files: files.map((file) => file.path).sort(), blobs: blobs.length, manifests: manifests.map(({ bucket, mode, entries }) => ({ bucket, mode, entries: entries.length })), bucket: state.workspace.buckets["bucket-1"] };
            };
            const text = (value) => new TextEncoder().encode(value);
            const upstream = { "bucket-1/a.json": "{\"a\":1}", "bucket-1/b.json": "{\"b\":2}", "bucket-1/c.json": "{\"c\":3}" };
            const entries = await Promise.all(Object.entries(upstream).map(async ([path, content]) => ({ path, size: text(content).byteLength, blob: await gitBlobId(text(content)), mime: "text/plain" })));
            const source = { kind: "github", host: "api.github.com", project: "o/r", path: "", revision: "d".repeat(40) };
            const metadata = (storage) => ({ buckets: { "bucket-1": { source, reference: "main", file: false, ...(storage === "saved" ? {} : { storage }) } }, selected: "local.json", validations: {}, skipped: 0 });
            // c.json was edited before the first save, so it differs from its manifest entry.
            const files = [...Object.entries(upstream).map(([path, content]) => ({ path, content: path.endsWith("c.json") ? "{\"c\":4}" : content })), { path: "local.json", content: "{}" }];
            const paths = files.map((file) => file.path);
            const first = window.acornWorkspaceStorage;
            const saved = await first.saveChanges({ changed: files, workspace: metadata("remote"), paths, manifests: { "bucket-1": entries } });
            const loaded = await read();
            const editedFirst = await first.edited();
            // A reload: a new window with no bodies in memory.
            const second = createWorkspaceStorage();
            const restored = await second.restore();
            const restoredPaths = restored.files.map((file) => file.path);
            const manifest = restored.buckets["bucket-1"].manifest.map((entry) => entry.path);
            second.stageUpstream(entries.map((entry) => ({ blob: entry.blob, content: upstream[entry.path] })));
            const adopted = await second.adopt(["bucket-1/a.json", "bucket-1/b.json", "bucket-1/c.json", "local.json"]);
            const writes = { files: 0, blobs: 0 };
            const put = IDBObjectStore.prototype.put;
            IDBObjectStore.prototype.put = function (value, ...args) { if (this.name in writes) writes[this.name] += 1; return put.call(this, value, ...args); };
            const unchanged = await second.saveChanges({ changed: [], workspace: { ...metadata("remote"), selected: "bucket-1/a.json" } });
            IDBObjectStore.prototype.put = put;
            // The first window applies that save, then reverts c.json to its upstream body: its overlay record goes, and the
            // reader takes the body from memory.
            const caughtUp = await first.restoreChanges(second.changeNotice());
            const reverted = await first.saveChanges({ changed: [{ path: "bucket-1/c.json", content: upstream["bucket-1/c.json"] }] });
            const notice = first.changeNotice();
            const afterRevert = await read();
            const editedAfterRevert = await first.edited();
            const applied = await second.restoreChanges(notice);
            const cold = await createWorkspaceStorage().restore();
            // Promotion writes every body; moving between kept modes changes only the manifest; demotion collects bodies again.
            const remoteBytes = await first.bucketBytes();
            const promoted = await first.saveChanges({ changed: [], workspace: metadata("saved") });
            const kept = await read();
            const keptBytes = await first.bucketBytes();
            const editedKept = await first.edited();
            IDBObjectStore.prototype.put = function (value, ...args) { if (this.name in writes) writes[this.name] += 1; return put.call(this, value, ...args); };
            writes.files = 0;
            writes.blobs = 0;
            const cached = await first.saveChanges({ changed: [], workspace: metadata("cached") });
            IDBObjectStore.prototype.put = put;
            const cachedWrites = { ...writes };
            const cachedMode = (await read()).manifests[0].mode;
            const demoted = await first.saveChanges({ changed: [], workspace: metadata("remote") });
            const collected = await read();
            // The localStorage fallback keeps only the manifest and edits for a remote bucket too.
            localStorage.clear();
            const local = createWorkspaceStorage(() => localStorage, () => null);
            const fallbackSaved = await local.saveChanges({ changed: files, workspace: metadata("remote"), paths, manifests: { "bucket-1": entries } });
            const raw = JSON.parse(localStorage.getItem("acorn.v1.workspace.fallback"));
            const fallbackRestored = await createWorkspaceStorage(() => localStorage, () => null).restore();
            return {
                saved, loaded, restoredPaths, manifest, adopted, unchanged, writes, caughtUp: Boolean(caughtUp.full), reverted, afterRevert,
                applied: { full: Boolean(applied.full), changed: applied.changed?.map((file) => [file.path, file.content]) },
                coldPaths: cold.files.map((file) => file.path),
                editedFirst, editedAfterRevert, editedKept, remoteBytes, promoted, kept, keptBytes, cached, cachedWrites, cachedMode, demoted, collected, fallbackSaved,
                fallbackFiles: raw.workspace.files.map((file) => file.path), fallbackManifest: raw.workspace.buckets["bucket-1"].manifest ?? null, fallbackManifests: raw.manifests.map((entry) => [entry.bucket, entry.mode, entry.entries.length]),
                fallbackRestored: [fallbackRestored.files.map((file) => file.path), fallbackRestored.buckets["bucket-1"].manifest.length],
            };
        });
        assert.equal(result.saved, "saved");
        assert.deepEqual(result.loaded.files, ["bucket-1/c.json", "local.json"], "only the edit and the local file have records");
        assert.equal(result.loaded.blobs, 0, "no repository body is written for a remote bucket");
        assert.deepEqual(result.loaded.manifests, [{ bucket: "bucket-1", mode: "remote", entries: 3 }]);
        assert.equal(result.loaded.bucket.manifest, undefined, "saved metadata never carries the manifest");
        assert.equal(result.loaded.bucket.storage, "remote");
        assert.deepEqual(result.restoredPaths, ["bucket-1/c.json", "local.json"], "a reload restores the edits and the manifest alone");
        assert.deepEqual(result.manifest, ["bucket-1/a.json", "bucket-1/b.json", "bucket-1/c.json"]);
        assert.deepEqual(result.adopted, ["bucket-1/a.json", "bucket-1/b.json"], "only unheld remote files are adopted");
        assert.equal(result.unchanged, "saved");
        assert.deepEqual(result.writes, { files: 0, blobs: 0 }, "adopted bodies are neither hashed into records nor written");
        assert.equal(result.caughtUp, false, "a metadata-only save applies as a delta");
        assert.equal(result.reverted, "saved");
        assert.deepEqual(result.afterRevert.files, ["local.json"]);
        assert.equal(result.applied.full, false, "a reader holding the upstream body applies the revert without a full restore");
        assert.deepEqual(result.applied.changed, [["bucket-1/c.json", "{\"c\":3}"]]);
        assert.deepEqual(result.coldPaths, ["local.json"], "a cold window holds no remote body until it fetches");
        assert.equal(result.promoted, "saved");
        assert.deepEqual([result.kept.files, result.kept.blobs, result.kept.manifests[0].mode], [["bucket-1/a.json", "bucket-1/b.json", "bucket-1/c.json", "local.json"], 3, "saved"]);
        assert.deepEqual(result.editedFirst, ["bucket-1/c.json"], "only the edited bucket file is changed locally; local files are not listed");
        assert.deepEqual(result.editedAfterRevert, []);
        assert.deepEqual(result.editedKept, [], "pointers of a kept bucket are not edits");
        assert.deepEqual(result.remoteBytes, { "bucket-1": 0 }, "an unchanged remote bucket keeps nothing");
        assert.deepEqual(result.keptBytes, { "bucket-1": 21 });
        assert.equal(result.cached, "saved");
        assert.deepEqual(result.cachedWrites, { files: 0, blobs: 0 }, "moving between kept modes rewrites no file");
        assert.equal(result.cachedMode, "cached");
        assert.equal(result.demoted, "saved");
        assert.deepEqual([result.collected.files, result.collected.blobs, result.collected.manifests[0].mode], [["local.json"], 0, "remote"]);
        assert.equal(result.fallbackSaved, "saved");
        assert.deepEqual(result.fallbackFiles, ["bucket-1/c.json", "local.json"]);
        assert.equal(result.fallbackManifest, null);
        assert.deepEqual(result.fallbackManifests, [["bucket-1", "remote", 3]]);
        assert.deepEqual(result.fallbackRestored, [["bucket-1/c.json", "local.json"], 3]);
    } finally { await browser.close(); }
});

// WebKit rejects Blobs in private sessions, which is what Playwright opens. Chromium accepts them, so there the test aborts
// any transaction that stores one. `make web-test-engines` runs this test in WebKit.
test("images survive a reload where IndexedDB rejects Blobs", { timeout: 40000 }, async () => {
    const engine = process.env.ACORN_BROWSER_ENGINE === "webkit" ? webkit : chromium;
    const browser = await engine.launch();
    try {
        const page = await browser.newPage();
        page.setDefaultTimeout(20000);
        await page.route("http://127.0.0.1:7899/**", route => route.fulfill({ body: "<!doctype html><title>storage test</title>", contentType: "text/html" }));
        const visit = async () => {
            await page.goto("http://127.0.0.1:7899/");
            if (engine === chromium) await page.evaluate(() => {
                const put = IDBObjectStore.prototype.put;
                IDBObjectStore.prototype.put = function (value, ...args) {
                    const request = put.call(this, value, ...args);
                    if (value?.content instanceof Blob) this.transaction.abort();
                    return request;
                };
            });
            await page.addScriptTag({ content: script });
        };
        await visit();
        const image = "data:image/png;base64,iVBORw0KGgo=";
        const cover = "data:image/png;base64,iVBORw0KGgoB";
        const saved = await page.evaluate(async ({ image, cover }) => {
            const bytes = (content) => Uint8Array.from(atob(content.split(",")[1]), (character) => character.charCodeAt(0));
            const entry = async (path, content) => ({ path, size: bytes(content).byteLength, blob: await gitBlobId(bytes(content)), mime: "image/png" });
            const entries = [await entry("bucket-1/a.png", image), await entry("bucket-1/b.png", cover)];
            const source = { kind: "github", host: "api.github.com", project: "o/r", path: "", revision: "d".repeat(40) };
            const workspace = { buckets: { "bucket-1": { source, reference: "main", file: false, storage: "cached" } }, selected: "notes.md", validations: {}, skipped: 0 };
            const storage = window.acornWorkspaceStorage;
            const changed = [{ path: "notes.md", content: "text" }, { path: "local.png", content: image }, { path: "bucket-1/a.png", content: image }];
            const first = await storage.saveChanges({ changed, workspace, paths: changed.map((file) => file.path), manifests: { "bucket-1": entries } });
            const kept = await storage.keepFetched([{ path: "bucket-1/b.png", blob: entries[1].blob, content: cover }]);
            return { first, kept, failed: (await storage.status()).failed };
        }, { image, cover });
        assert.deepEqual(saved, { first: "saved", kept: ["bucket-1/b.png"], failed: false });
        await visit();
        const { files } = await page.evaluate(() => window.acornWorkspaceStorage.restore());
        assert.deepEqual(Object.fromEntries(files.map((file) => [file.path, file.content])), { "bucket-1/a.png": image, "bucket-1/b.png": cover, "local.png": image, "notes.md": "text" });
        // A fetched image can be the first asset a window writes.
        const alone = await page.evaluate(async (cover) => {
            const storage = window.acornWorkspaceStorage;
            const blob = await gitBlobId(Uint8Array.from(atob(cover.split(",")[1]), (character) => character.charCodeAt(0)));
            await storage.saveChanges({ changed: [], paths: ["notes.md", "local.png", "bucket-1/a.png"] });
            const kept = await storage.keepFetched([{ path: "bucket-1/b.png", blob, content: cover }]);
            const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const state = await new Promise((resolve, reject) => { const request = db.transaction("state").objectStore("state").getAllKeys(); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            db.close();
            return { kept, state };
        }, cover);
        assert.deepEqual(alone, { kept: ["bucket-1/b.png"], state: ["workspace"] }, "the trial Blob is not left in storage");
    } finally { await browser.close(); }
});
