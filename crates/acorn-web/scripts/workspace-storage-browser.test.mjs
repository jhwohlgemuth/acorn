import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";
import { chromium } from "playwright";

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
            const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 2); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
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
        assert.ok(await page.evaluate(() => localStorage.getItem("acorn.workspace.fallback.v1")));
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
            const db = await new Promise((resolve, reject) => { const request = indexedDB.open("acorn.workspace", 2); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const record = await new Promise((resolve, reject) => { const request = db.transaction("files").objectStore("files").get("cover.png"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            const state = await new Promise((resolve, reject) => { const request = db.transaction("state").objectStore("state").get("workspace"); request.onsuccess = () => resolve(request.result); request.onerror = () => reject(request.error); });
            db.close();
            const restored = await createWorkspaceStorage().restore();
            const content = (path) => restored.files.find((file) => file.path === path).content;
            const restoredPdf = new Uint8Array(await assets.blob(content("brief.pdf")).arrayBuffer());
            const fallback = createWorkspaceStorage(() => localStorage, () => undefined);
            await fallback.save({ files: [{ path: "cover.png", content: reference }], validations: {}, selected: null, skipped: 0 });
            const local = JSON.parse(localStorage.getItem("acorn.workspace.fallback.v1")).workspace.files[0].content;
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
