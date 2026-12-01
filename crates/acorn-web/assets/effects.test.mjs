import assert from "node:assert/strict";
import { setTimeout } from "node:timers/promises";
import test from "node:test";

async function effectContext(extra = {}) {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const context = { window: {}, document: { getElementById: () => null, querySelector: () => null }, TextDecoder, btoa, setTimeout, clearTimeout, ...extra };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    return context;
}
function fakeWorker(respond) {
    const worker = { posted: [], terminated: false, terminate() { this.terminated = true; } };
    worker.postMessage = (data) => {
        worker.posted.push(data);
        queueMicrotask(() => worker.onmessage({ data: { id: data.id, ...respond(data) } }));
    };
    return worker;
}
test("a payload that cannot load disables the worker and a trapped run restarts it", async () => {
    const context = await effectContext();
    const broken = fakeWorker(() => ({ stage: "load", failed: "no WASM" }));
    let spawned = 0;
    const unavailable = context.createOperations(() => { spawned += 1; return broken; });
    assert.equal((await unavailable.run("a")).unavailable, "no WASM");
    assert.ok((await unavailable.run("b")).unavailable);
    assert.equal(spawned, 1);
    assert.equal(broken.terminated, true);
    const workers = [fakeWorker(() => ({ stage: "run", failed: "unreachable" })), fakeWorker(() => ({ reply: "ok" }))];
    const restarting = context.createOperations(() => workers.shift());
    assert.match((await restarting.run("a")).error, /stopped unexpectedly/);
    assert.equal((await restarting.run("b")).reply, "ok");
});
test("leaving fullscreen before the fallback timer does not fill the window again", async () => {
    const listeners = {}, timers = [];
    const classes = () => { const names = new Set(); return { contains: (name) => names.has(name), toggle: (name, on) => { if (on) names.add(name); else names.delete(name); } }; };
    const document = {
        documentElement: { classList: classes(), dataset: {} }, fullscreenElement: null, fullscreenEnabled: true,
        addEventListener: (name, listener) => { (listeners[name] ??= []).push(listener); }, dispatchEvent: () => true, getElementById: () => null, querySelector: () => null,
    };
    const change = (element) => { document.fullscreenElement = element; listeners.fullscreenchange.forEach((listener) => listener()); };
    const { window } = await effectContext({ document, Event, setTimeout: (callback) => timers.push(callback), window: { dispatchEvent: () => true } });
    const canvas = { classList: classes(), requestFullscreen: async () => change(canvas) };
    document.exitFullscreen = async () => change(null);
    window.acornFullscreen.toggle(canvas);
    await setTimeout(0);
    assert.equal(window.acornFullscreen.active(canvas), true);
    window.acornFullscreen.toggle(canvas);
    await setTimeout(0);
    timers.forEach((callback) => callback());
    assert.equal(window.acornFullscreen.active(canvas), false, "a late fallback leaves the closed canvas alone");
    const silent = { classList: classes(), requestFullscreen: async () => {} };
    timers.length = 0;
    window.acornFullscreen.toggle(silent);
    await setTimeout(0);
    timers.forEach((callback) => callback());
    assert.equal(silent.classList.contains("is-pseudo-fullscreen"), true, "a request that never takes effect still fills the window");
});
test("a pending drop cannot replace the session after leaving Home", async () => {
    const context = await effectContext();
    const deliveries = [];
    let resolve;
    const file = { name: "late.json", size: 2, arrayBuffer: () => new Promise((done) => { resolve = done; }) };
    context.window.acornWorkspace.connect((batch) => deliveries.push(batch));
    context.window.acornWorkspace.drop({ dataTransfer: { files: [file], items: [] } });
    context.window.acornWorkspace.cancel();
    resolve(new TextEncoder().encode("{}").buffer);
    await setTimeout(0);
    assert.deepEqual(deliveries, ["reading"], "Only the start of the read is reported");
});
test("a tour import finishing after navigation cannot reopen the tour", async () => {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const context = { window: {}, document: { getElementById: () => null, querySelector: () => null }, setTimeout, clearTimeout };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    let resolve;
    let opened = false;
    const tour = context.createTour(() => new Promise((ready) => { resolve = ready; }), { find: () => ({ isConnected: true }), notify: () => assert.fail("cancelled import must be silent") });
    const pending = tour.start();
    tour.cancel();
    resolve({ driver: () => { opened = true; } });
    await pending;
    assert.equal(opened, false);
});
test("chrome applies Grid artwork to the current workspace after navigation", async () => {
    let workspace = { dataset: {} };
    const accentButtons = Array.from({ length: 2 }, () => ({ pressed: "false", setAttribute(name, value) { if (name === "aria-pressed") this.pressed = value; } }));
    const syntaxButtons = ["auto", "nord"].map((choice) => ({ dataset: { syntaxThemeChoice: choice }, pressed: "false", setAttribute(name, value) { if (name === "aria-pressed") this.pressed = value; } }));
    const favicon = {
        dataset: { darkIcon: "/dark.svg", lightIcon: "/light.svg", uswdsIcon: "/uswds.svg" },
        getAttribute: (name) => ({ "data-grid-clu-icon": "/clu.svg", "data-grid-tron-icon": "/tron.svg" })[name],
    };
    const context = await effectContext({
        document: { addEventListener() {}, documentElement: { dataset: {} }, getElementById: (id) => id === "app-favicon" ? favicon : null, querySelector: (selector) => selector === ".workspace" ? workspace : null, querySelectorAll: (selector) => selector === "[data-syntax-theme-choice]" ? syntaxButtons : selector.includes('="clu"') ? accentButtons : [] },
        setTimeout: () => 1,
        window: { addEventListener() {}, matchMedia: () => ({ matches: false, addEventListener() {} }) },
    });
    const previous = workspace;
    workspace = { dataset: {} };
    context.window.acornChrome.theme.chooseAccent("clu");
    assert.equal(workspace.dataset.theme, "grid");
    assert.equal(workspace.dataset.gridAccent, "clu");
    assert.deepEqual(accentButtons.map((button) => button.pressed), ["true", "true"]);
    assert.equal(favicon.href, "/clu.svg");
    assert.equal(previous.dataset.theme, "light");
    context.window.acornChrome.theme.chooseSyntax("nord");
    assert.equal(workspace.dataset.syntaxTheme, "nord");
    assert.deepEqual(syntaxButtons.map((button) => button.pressed), ["false", "true"]);
    context.window.acornChrome.theme.choose("dark");
    assert.equal(workspace.dataset.theme, "dark");
    assert.equal(favicon.href, "/dark.svg");
});
test("chrome follows system changes until an explicit theme choice and resets to system", async () => {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const context = { window: {}, document: { getElementById: () => null, querySelector: () => null }, setTimeout, clearTimeout };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    const states = [];
    const theme = context.createTheme(true, (rendered, mode) => states.push([rendered, mode]));
    theme.sync();
    theme.update(false);
    theme.toggle();
    theme.update(false);
    theme.reset();
    theme.update(true);
    assert.deepEqual(states, [["dark", "system"], ["light", "system"], ["dark", "dark"], ["dark", "dark"], ["light", "system"], ["dark", "system"]]);
});
test("explicit theme tiles remain selected across system changes", async () => {
    const context = await effectContext();
    const states = [];
    const theme = context.createTheme(true, (rendered, mode) => states.push([rendered, mode]));
    theme.choose("light"); theme.update(true); theme.choose("dark"); theme.update(false); theme.choose("system"); theme.choose("invalid");
    assert.deepEqual(states, [["light", "light"], ["light", "light"], ["dark", "dark"], ["dark", "dark"], ["light", "system"]]);
});
test("failed download creation or activation reports the failure and cleans up", async () => {
    const revoked = [];
    const notifications = [];
    const context = await effectContext({
        Blob,
        URL: { createObjectURL() { return "blob:test"; }, revokeObjectURL(url) { revoked.push(url); } },
        document: { getElementById: () => null, querySelector: () => null, createElement: () => ({ click() { throw Error("denied"); } }) },
    });
    context.window.acornChrome = { notifications: { notify: (message, kind) => notifications.push([message, kind]) } };
    context.window.acornDownload("data");
    assert.deepEqual(revoked, ["blob:test"]);
    assert.deepEqual(notifications, [["Download unavailable. Copy the result instead.", "warning"]]);
    context.URL.createObjectURL = () => { throw Error("denied"); };
    context.window.acornDownload("data");
    assert.deepEqual(revoked, ["blob:test"]);
    assert.deepEqual(notifications, [
        ["Download unavailable. Copy the result instead.", "warning"],
        ["Download unavailable. Copy the result instead.", "warning"],
    ]);
});
test("a dropped file without a handle is read from its contents", async () => {
    const context = await effectContext();
    const file = { name: "notes.txt", size: 5, arrayBuffer: async () => new TextEncoder().encode("hello").buffer };
    for (const handle of [async () => null, async () => { throw new Error("no handle"); }]) {
        const delivered = await new Promise((resolve) => {
            context.window.acornWorkspace.connect((message) => { if (message.read) resolve(message.read); });
            context.window.acornWorkspace.drop({ dataTransfer: { files: [file], items: [{ getAsFileSystemHandle: handle, webkitGetAsEntry: () => null }] } });
        });
        assert.deepEqual([...Array.from(delivered.files, ({ path }) => path), delivered.skipped], ["notes.txt", 0]);
    }
});
test("folder drops exhaust directory batches and preserve sorted relative paths", async () => {
    const context = await effectContext();
    const leaf = (name) => ({ name, isFile: true, file: (resolve) => resolve(new Blob(["{}"])) });
    let reads = 0;
    const folder = { name: "root", isDirectory: true, createReader: () => ({ readEntries(resolve) { resolve([[leaf("z.json")], [leaf("a.json")], []][reads++]); } }) };
    const result = await context.readWorkspaceEntries([folder]);
    assert.equal(reads, 3);
    assert.deepEqual(Array.from(result.files, (file) => file.path), ["root/a.json", "root/z.json"]);
});
test("folder handles read again as a folder or wiki load and skip ignored folders", async () => {
    const context = await effectContext({ window: { localStorage: { getItem: () => null } } });
    const file = (name) => ({ kind: "file", name, getFile: async () => new Blob(["{}"]) });
    const folder = (name, children) => ({ kind: "directory", name, async *values() { yield* children; } });
    const root = folder("repo", [file("b.json"), folder("node_modules", [file("x.json")]), folder(".wiki", [file("plan.md")])]);
    const all = await context.readWorkspaceHandles([root], "folder");
    assert.deepEqual(Array.from(all.files, (item) => item.path), ["repo/.wiki/plan.md", "repo/b.json"]);
    const wiki = await context.readWorkspaceHandles([root], "wiki");
    assert.deepEqual(Array.from(wiki.files, (item) => item.path), ["repo/.wiki/plan.md"]);
});
test("folder refresh remembers a new handle only after the workspace accepts it", async () => {
    const stored = new Map([["old", { root: "old", mode: "folder", handle: null }]]);
    const database = {
        close() {},
        transaction() {
            const transaction = {
                objectStore() {
                    return {
                        getAll() { return { result: [...stored.values()] }; },
                        delete(root) { stored.delete(root); },
                        put(record) { stored.set(record.root, record); },
                    };
                },
            };
            queueMicrotask(() => transaction.oncomplete());
            return transaction;
        },
    };
    const handle = { kind: "directory", name: "replacement", async *values() { yield { kind: "file", name: "plan.md", getFile: async () => new Blob(["# Plan"]) }; } };
    const context = await effectContext({ window: {
        indexedDB: { open() { const request = { result: database }; queueMicrotask(() => request.onsuccess()); return request; } },
        localStorage: { getItem: () => null },
        showDirectoryPicker: async () => handle,
    } });
    const input = context.window.acornWorkspace;
    assert.equal((await input.refreshLocal("old")).Ok.root, "replacement");
    assert.deepEqual([...stored.keys()], ["old"]);
    assert.equal((await input.finishLocalRefresh("old", false)).Ok, null);
    assert.deepEqual([...stored.keys()], ["old"]);
    assert.equal((await input.refreshLocal("old")).Ok.root, "replacement");
    assert.equal((await input.finishLocalRefresh("old", true)).Ok, null);
    assert.deepEqual([...stored.keys()], ["replacement"]);
});
test("format-specific downloads preserve bytes and revoke object URLs", async () => {
    const blobs = [];
    const timers = [];
    const revoked = [];
    const link = { click() { this.clicked = true; } };
    const context = await effectContext({ Blob, URL: { createObjectURL(blob) { blobs.push(blob); return "blob:test"; }, revokeObjectURL(url) { revoked.push(url); } }, setTimeout: (callback) => timers.push(callback), document: { getElementById: () => null, querySelector: () => null, createElement: () => link } });
    context.window.acornDownload("+literal <script>\n", "../changes.diff", "text/plain;charset=utf-8");
    assert.equal(link.download, ".._changes.diff");
    assert.equal(link.clicked, true);
    assert.equal(blobs[0].type, "text/plain;charset=utf-8");
    assert.equal(await blobs[0].text(), "+literal <script>\n");
    context.window.acornDownload("<urn:acorn:test> <urn:acorn:predicate> <urn:acorn:target> .", "graph.ttl", "text/turtle;charset=utf-8");
    assert.equal(link.download, "graph.ttl");
    assert.equal(blobs[1].type, "text/turtle;charset=utf-8");
    timers[0]();
    timers[1]();
    assert.deepEqual(revoked, ["blob:test", "blob:test"]);
});
test("workspace files are saved as their own bytes, name and type", async () => {
    const blobs = [];
    const notices = [];
    const names = [];
    const link = { click() { names.push(this.download); } };
    const context = await effectContext({ Blob, atob, URL: { createObjectURL(blob) { blobs.push(blob); return "blob:test"; }, revokeObjectURL() {} }, setTimeout: () => {}, document: { getElementById: () => null, querySelector: () => null, createElement: () => link } });
    context.window.acornChrome = { notifications: { notify: (message, kind) => notices.push([message, kind]) } };
    const save = context.window.acornDownloadFile;
    const saved = async () => new Uint8Array(await blobs.at(-1).arrayBuffer());
    const png = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10, 0]);
    save(context.window.acornAssets.register("image/png", png), "site plan.png", "image/png");
    assert.deepEqual([names.at(-1), blobs.at(-1).type], ["site plan.png", "image/png"]);
    assert.deepEqual(await saved(), png, "a reference is saved as the bytes it stands for");
    const pdf = new TextEncoder().encode("%PDF-1.7");
    save(`data:application/pdf;base64,${Buffer.from(pdf).toString("base64")}`, "brief.pdf", "application/pdf");
    assert.equal(blobs.at(-1).type, "application/pdf");
    assert.deepEqual(await saved(), pdf, "a data URL is decoded");
    const literal = "data:image/png;base64,AAAA";
    save(literal, "rows.csv", "text/csv");
    assert.equal(blobs.at(-1).type, "text/csv;charset=utf-8");
    assert.equal(await blobs.at(-1).text(), literal, "text that looks like a data URL stays text");
    assert.deepEqual(notices, []);
    save(`workspace-asset:image/png;9;${"0".repeat(32)}`, "gone.png", "image/png");
    assert.equal(blobs.length, 3, "a reference without its bytes is never saved");
    assert.deepEqual(notices, [["Could not download gone.png.", "warning"]]);
});
test("Settings section open states persist per section and clear", async () => {
    const context = await effectContext();
    const saved = new Map();
    const storage = () => ({ getItem: (key) => saved.get(key), setItem: (key, value) => saved.set(key, value), removeItem: (key) => saved.delete(key) });
    const memory = context.createSectionMemory(storage);
    const appearance = { dataset: {}, id: "appearance-settings", open: true };
    const data = { dataset: {}, id: "app-data", open: false };
    assert.equal(memory.save(appearance), true);
    assert.equal(memory.save(data), true);
    assert.deepEqual(JSON.parse(saved.get("acorn.v1.state.settings-sections.open")), { "appearance-settings": true, "app-data": false });
    const restoredAppearance = { dataset: {}, id: "appearance-settings", open: false };
    const restoredData = { dataset: {}, id: "app-data", open: true };
    const unknown = { dataset: {}, id: "release-settings", open: true };
    const settled = [];
    const settle = (done) => settled.push(done);
    memory.restore(restoredAppearance, settle);
    memory.restore(restoredData, settle);
    memory.restore(unknown, settle);
    assert.equal(restoredAppearance.open, true);
    assert.equal(restoredAppearance.dataset.restoring, "", "a restored section opens without animating");
    assert.equal(settled.length, 2, "only sections whose state changed wait to settle");
    settled.forEach((done) => done());
    assert.equal("restoring" in restoredAppearance.dataset, false);
    assert.equal("restoring" in unknown.dataset, false);
    assert.equal(restoredData.open, false);
    assert.equal(unknown.open, true);
    saved.set("acorn.v1.state.settings-sections.open", "not json");
    const untouched = { dataset: {}, id: "app-data", open: true };
    memory.restore(untouched, settle);
    assert.equal(untouched.open, true);
    assert.equal(memory.clear(), true);
    assert.equal(saved.has("acorn.v1.state.settings-sections.open"), false);
});
test("Grid accents apply, persist, and reset with the dark theme", async () => {
    const context = await effectContext();
    const saved = new Map();
    const storage = () => ({ getItem: (key) => saved.get(key), setItem: (key, value) => saved.set(key, value), removeItem: (key) => saved.delete(key) });
    const states = [];
    const theme = context.createTheme(false, (rendered, mode, fromUrl, accent) => states.push([rendered, mode, fromUrl, accent]), storage);
    theme.choose("grid");
    theme.chooseAccent("clu");
    theme.update(true);
    assert.equal(saved.get("acorn.v1.appearance.theme"), "grid");
    assert.equal(saved.get("acorn.v1.appearance.grid-accent"), "clu");
    const preview = context.createTheme(false, (rendered, mode, fromUrl, accent) => states.push([rendered, mode, fromUrl, accent]), storage, "grid");
    preview.sync();
    theme.choose("light");
    theme.chooseAccent("rinzler");
    assert.equal(saved.get("acorn.v1.appearance.grid-accent"), "rinzler");
    theme.chooseAccent("neon");
    assert.equal(saved.get("acorn.v1.appearance.grid-accent"), "neon");
    theme.reset();
    assert.deepEqual(states, [["grid", "grid", false, "tron"], ["grid", "grid", false, "clu"], ["grid", "grid", false, "clu"], ["grid", "grid", true, "clu"], ["light", "light", false, "clu"], ["grid", "grid", false, "rinzler"], ["grid", "grid", false, "neon"], ["dark", "system", false, "tron"]]);
    assert.equal(saved.has("acorn.v1.appearance.theme"), false);
    assert.equal(saved.has("acorn.v1.appearance.grid-accent"), false);
});
test("Grid title glitch uses random delays and stops outside Grid", async () => {
    const context = await effectContext();
    const scheduled = new Map();
    const classes = new Set();
    const title = { classList: { add: (name) => classes.add(name), remove: (name) => classes.delete(name) } };
    let enabled = false;
    let nextId = 0;
    const cancel = (id) => scheduled.delete(id);

    const schedule = (callback, delay) => { const id = ++nextId; scheduled.set(id, { callback, delay }); return id; };
    const glitch = context.createGridTitleGlitch({ enabled: () => enabled, find: () => title }, schedule, cancel, () => .5);
    glitch.sync();
    assert.equal(scheduled.size, 0);
    enabled = true;
    glitch.sync();
    glitch.sync();
    assert.deepEqual([...scheduled.values()].map(({ delay }) => delay), [11800]);
    const [timer, { callback }] = [...scheduled][0];
    scheduled.delete(timer);
    callback();
    assert.equal(classes.has("grid-title-glitch"), true);
    assert.deepEqual([...scheduled.values()].map(({ delay }) => delay), [320, 11800]);
    enabled = false;
    glitch.sync();
    assert.equal(classes.has("grid-title-glitch"), false);
    assert.equal(scheduled.size, 0);
});
test("leaving the drawer layout closes an open drawer through its state-owning control", async () => {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const window = new EventTarget();
    const header = { display: "flex" };
    let expanded = false;
    let clicks = 0;
    const toggle = {
        parentElement: header,
        getAttribute: (name) => name === "aria-expanded" ? String(expanded) : null,
        click() { clicks += 1; expanded = !expanded; },
    };
    window.matchMedia = () => Object.assign(new EventTarget(), { matches: false });
    window.getComputedStyle = (element) => { assert.equal(element, header); return element; };
    const context = {
        window, Event,
        document: {
            addEventListener() {},
            documentElement: { dataset: {} },
            getElementById: (id) => id === "nav-toggle" ? toggle : null,
            querySelector: (selector) => selector === ".workspace" ? { dataset: {} } : null,
            querySelectorAll: () => [],
        },
        setTimeout, clearTimeout,
    };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    window.dispatchEvent(new Event("resize"));
    assert.equal(clicks, 0, "resizing a closed drawer must not open it");
    expanded = true;
    window.dispatchEvent(new Event("resize"));
    assert.equal(clicks, 0, "the drawer stays open while its mobile header is visible");
    header.display = "none";
    window.dispatchEvent(new Event("resize"));
    assert.equal(expanded, false, "desktop layout must clear the drawer state that controls main inertness");
    assert.equal(clicks, 1);
    window.dispatchEvent(new Event("resize"));
    header.display = "flex";
    window.dispatchEvent(new Event("resize"));
    assert.equal(clicks, 1, "further resize events must not reopen the drawer");
    expanded = true;
    header.display = "none";
    window.dispatchEvent(new Event("resize"));
    assert.equal(expanded, false, "later mobile-to-desktop transitions also clear the state");
});
test("map origins allow matching LAN and loopback hosts but reject remote development imports", async () => {
    const context = await effectContext();
    for (const page of ["http://127.0.0.1:9000", "http://localhost:9000"]) {
        for (const module of ["http://127.0.0.1:8083/src/main.tsx", "http://localhost:8083/src/main.tsx"]) {
            assert.equal(context.isLocalMapUrl(new URL(module), new URL(page)), true);
        }
    }
    assert.equal(context.isLocalMapUrl(new URL("http://192.168.1.20:8083/src/main.tsx"), new URL("http://192.168.1.20:8080")), true);
    assert.equal(context.isLocalMapUrl(new URL("https://example.org/map.js"), new URL("https://example.org/app")), true);
    for (const [module, page] of [
        ["http://127.0.0.1:8083/map.js", "https://example.org"],
        ["http://192.168.1.21:8083/map.js", "http://192.168.1.20:8080"],
        ["http://192.168.1.20:8084/map.js", "http://192.168.1.20:8080"],
        ["https://example.org/map.js", "http://localhost:9000"],
        ["http://localhost.evil:8083/map.js", "http://localhost:9000"],
        ["ftp://localhost:8083/map.js", "http://localhost:9000"],
    ]) assert.equal(context.isLocalMapUrl(new URL(module), new URL(page)), false);
});
test("native saves use the dialog command without creating browser downloads", async () => {
    const calls = [];
    const notices = [];
    const context = await effectContext({ window: {
        __TAURI__: { core: { invoke: async (name, input) => { calls.push({ name, input }); return true; } } },
        acornChrome: { notifications: { notify: (message) => notices.push(message) } },
    } });
    context.window.acornDownload("metadata bytes", "../unsafe.json");
    await setTimeout(0);
    assert.equal(calls.length, 1);
    assert.equal(calls[0].name, "save_text");
    assert.equal(calls[0].input.content, "metadata bytes");
    assert.equal(calls[0].input.filename.includes("/"), false);
    assert.deepEqual(notices, ["Saved selected file."]);
    context.window.__TAURI__.core.invoke = async () => false;
    context.window.acornDownload("cancelled");
    await setTimeout(0);
    assert.equal(notices.length, 1, "Cancellation has no failure notification");
    context.window.__TAURI__.core.invoke = async () => { throw new Error("disk failure"); };
    context.window.acornDownload("failed");
    await setTimeout(0);
    assert.match(notices[1], /Save unavailable/);
});
test("the desktop dialog saves text files, and the browser saves images and PDFs", async () => {
    const calls = [];
    const names = [];
    const link = { click() { names.push(this.download); } };
    const context = await effectContext({ Blob, URL: { createObjectURL: () => "blob:test", revokeObjectURL() {} }, setTimeout: () => {}, document: { getElementById: () => null, querySelector: () => null, createElement: () => link }, window: { __TAURI__: { core: { invoke: async (name, input) => { calls.push([name, input.content, input.filename]); return true; } } } } });
    context.window.acornDownloadFile("a,b\n", "field rows.csv", "text/csv");
    context.window.acornDownloadFile(context.window.acornAssets.register("image/webp", new Uint8Array([1, 2])), "tile.webp", "image/webp");
    assert.deepEqual(calls, [["save_text", "a,b\n", "field_rows.csv"]]);
    assert.deepEqual(names, ["tile.webp"]);
});
test("a desktop editor popout saves through the window that opened it", async () => {
    const calls = [];
    const native = (owner) => ({ core: { invoke: async (name) => { calls.push(`${owner}:${name}`); return true; } } });
    const popout = await effectContext({ window: { __TAURI__: native("popout"), acornInitialEditorId: "content", opener: { __TAURI__: native("main") } } });
    popout.window.acornDownload("popout bytes");
    const main = await effectContext({ window: { __TAURI__: native("main"), acornInitialEditorId: "", opener: { __TAURI__: native("other") } } });
    main.window.acornDownload("main bytes");
    await setTimeout(0);
    assert.deepEqual(calls, ["main:save_text", "main:save_text"]);
});
test("notifications stack and expire independently", async () => {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const context = { window: {}, document: { getElementById: () => null, querySelector: () => null }, setTimeout, clearTimeout };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    const pending = new Map();
    let nextId = 0;
    const shown = new Map();
    const delays = [];
    const notifications = context.createNotifier((message, tone, id, duration) => { if (message) shown.set(id, { message, tone, duration }); else shown.delete(id); }, (callback, delay) => { const id = ++nextId; delays.push(delay); pending.set(id, callback); return id; }, (id) => pending.delete(id));
    const first = notifications.notify("first", "success");
    const second = notifications.notify("second");
    assert.deepEqual([...shown.values()], [{ message: "first", tone: "success", duration: 6000 }, { message: "second", tone: "info", duration: 6000 }]);
    assert.deepEqual(delays, [6000, 6000]);
    assert.equal(pending.size, 2);
    pending.get(first)();
    assert.deepEqual([...shown.values()], [{ message: "second", tone: "info", duration: 6000 }]);
    notifications.dismiss(second);
    assert.equal(shown.size, 0);
    notifications.notify("third");
    notifications.dismiss();
    assert.equal(shown.size, 0);
    assert.equal(pending.size, 0);
});
test("operations fall back in-thread when no worker can be created", async () => {
    const context = await effectContext();
    assert.deepEqual({ ...await context.window.acornOperations.run("{}") }, { unavailable: "The operation worker is unavailable." });
    let spawned = 0;
    const throwing = context.createOperations(() => { spawned += 1; throw new Error("blocked"); });
    assert.ok((await throwing.run("{}")).unavailable);
    assert.ok((await throwing.run("{}")).unavailable);
    assert.equal(spawned, 1, "an unavailable worker is not retried for every operation");
});
test("operations return worker replies and count only served operations", async () => {
    const context = await effectContext();
    const worker = fakeWorker(({ message }) => ({ reply: message === null ? null : `reply:${message}` }));
    const operations = context.createOperations(() => worker);
    operations.warm();
    const [first, second] = await Promise.all([operations.run("a"), operations.run("b")]);
    assert.equal(first.reply, "reply:a");
    assert.equal(second.reply, "reply:b");
    assert.equal(operations.status.served, 2);
    assert.deepEqual(worker.posted.map(({ message }) => message), [null, "a", "b"]);
});
test("rejected or malformed map URLs deliver the accessible fallback", async () => {
    const errors = [];
    const context = await effectContext({ URL, location: new URL("http://localhost:9000"), console: { error() {} }, document: { baseURI: "http://localhost:9000/", getElementById: () => null, querySelector: () => null } });
    for (const url of ["https://remote.example/map.js", "http://["]) {
        await context.window.acornMap.connect(url, "", (event) => errors.push(event));
    }
    assert.equal(errors.length, 2);
    assert.ok(errors.every((event) => event.type === "error" && /table/.test(event.message)));
});
test("skill exports reject mismatched, corrupt and incomplete bundles", async () => {
    const { createHash } = await import("node:crypto");
    const context = await effectContext();
    const definition = new TextEncoder().encode("Skill definition");
    const archive = new TextEncoder().encode("Archive bytes");
    const hash = (bytes) => createHash("sha256").update(bytes).digest("hex");
    const manifest = { schemaVersion: 1, appVersion: "1.0", compatibility: { cli: "1.0" }, skillRevision: "a".repeat(64), files: { "SKILL.md": hash(definition) }, definition: { file: "SKILL.md", sha256: hash(definition) }, archive: { file: "acorn-skill.zip", sha256: hash(archive) } };
    assert.equal((await context.verifySkill(manifest, definition, archive, "1.0", hash)).definition, "Skill definition");
    await assert.rejects(context.verifySkill(manifest, definition, archive, "2.0", hash), /does not match/);
    await assert.rejects(context.verifySkill(manifest, definition, new Uint8Array([1]), "1.0", hash), /integrity/);
    await assert.rejects(context.verifySkill({ ...manifest, files: {} }, definition, archive, "1.0", hash), /does not match/);
    await assert.rejects(context.verifySkill({ ...manifest, schemaVersion: 2 }, definition, archive, "1.0", hash), /does not match/);
    const planning = { ...manifest, id: "planning", compatibility: { agents: "Agent Skills specification" }, archive: { file: "planning-skill.zip", sha256: hash(archive) } };
    assert.equal((await context.verifySkill(planning, definition, archive, "1.0", hash, "planning")).manifest.id, "planning");
    await assert.rejects(context.verifySkill(planning, definition, archive, "1.0", hash, "praxis"), /does not match/);
    await assert.rejects(context.verifySkill(planning, definition, archive, "1.0", hash, "unknown"), /does not match/);
    const entry = { archive: planning.archive, definition: planning.definition, skillRevision: planning.skillRevision };
    assert.ok(await context.verifySkill(planning, definition, archive, "1.0", hash, "planning", entry));
    await assert.rejects(context.verifySkill(planning, definition, archive, "1.0", hash, "planning", { ...entry, skillRevision: "b".repeat(64) }), /catalog/);
    const catalog = { schemaVersion: 1, appVersion: "1.0", skills: [{ id: "acorn" }, { id: "diagrams" }, { id: "planning" }, { id: "praxis" }] };
    assert.equal(context.verifySkillCatalog(catalog, "1.0"), catalog);
    assert.throws(() => context.verifySkillCatalog(catalog, "2.0"), /catalog/);
    assert.throws(() => context.verifySkillCatalog({ ...catalog, skills: catalog.skills.slice(1) }, "1.0"), /catalog/);
});
test("skill hashing falls back to SHA-256 when crypto.subtle is unavailable", async () => {
    const { createHash, randomBytes } = await import("node:crypto");
    const context = await effectContext();
    const expected = (bytes) => createHash("sha256").update(bytes).digest("hex");
    assert.equal(context.sha256Hex(new ArrayBuffer(0)), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert.equal(context.sha256Hex(new TextEncoder().encode("abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    for (const length of [1, 55, 56, 63, 64, 65, 119, 120, 128, 1000, 300_000]) {
        const bytes = randomBytes(length);
        const buffer = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength);
        assert.equal(context.sha256Hex(buffer), expected(bytes), `ArrayBuffer of ${length} bytes`);
        assert.equal(context.sha256Hex(bytes.subarray(0)), expected(bytes), `Uint8Array view of ${length} bytes`);
    }
});
test("syntax themes persist independently of appearance and reset to automatic", async () => {
    const context = await effectContext();
    const values = new Map();
    const storage = () => ({ getItem: (key) => values.get(key), setItem: (key, value) => values.set(key, value), removeItem: (key) => values.delete(key) });
    const states = [];
    const theme = context.createTheme(false, (rendered, mode, fromUrl, accent, syntax) => states.push([rendered, syntax]), storage);
    theme.chooseSyntax("nord");
    theme.choose("light");
    theme.chooseSyntax("github");
    theme.chooseSyntax("gruvbox");
    theme.chooseSyntax("solarized");
    theme.chooseSyntax("dracula");
    theme.chooseSyntax("material-dark");
    theme.chooseSyntax("night-owl");
    theme.chooseSyntax("vscode");
    theme.chooseSyntax("unknown");
    assert.equal(values.get("acorn.v1.appearance.syntax-theme"), "vscode");
    assert.deepEqual(states, [["light", "nord"], ["light", "nord"], ["light", "github"], ["light", "gruvbox"], ["light", "solarized"], ["light", "dracula"], ["light", "material-dark"], ["light", "night-owl"], ["light", "vscode"]]);
    const restored = context.createTheme(false, (rendered, mode, fromUrl, accent, syntax) => states.push([rendered, syntax]), storage);
    restored.sync();
    assert.deepEqual(states.at(-1), ["light", "vscode"]);
    restored.reset();
    assert.equal(values.has("acorn.v1.appearance.syntax-theme"), false);
    assert.deepEqual(states.at(-1), ["light", "auto"]);
});
test("theme choices persist and resetting clears the saved choice", async () => {
    const context = await effectContext();
    const values = new Map();
    const storage = {
        getItem: (key) => values.get(key) || null,
        setItem: (key, value) => values.set(key, value),
        removeItem: (key) => values.delete(key),
    };
    const states = [];
    const apply = (rendered, mode) => states.push([rendered, mode]);
    const first = context.createTheme(false, apply, () => storage);
    first.sync();
    first.choose("dark");
    assert.equal(values.get("acorn.v1.appearance.theme"), "dark");
    const restored = context.createTheme(false, apply, () => storage);
    restored.sync();
    restored.reset();
    assert.equal(values.has("acorn.v1.appearance.theme"), false);
    context.createTheme(false, apply, () => storage).sync();
    assert.deepEqual(states, [["light", "system"], ["dark", "dark"], ["dark", "dark"], ["light", "system"], ["light", "system"]]);
});
test("tour handles reduced motion, completion, route teardown and missing targets", async () => {
    const { readFile } = await import("node:fs/promises");
    const { runInNewContext } = await import("node:vm");
    const context = { window: {}, document: { getElementById: () => null, querySelector: () => null }, setTimeout, clearTimeout };
    context.window.acornThemes = JSON.parse(await readFile(new URL("generated/themes/registry.json", import.meta.url), "utf8"));
    runInNewContext(await readFile(new URL("effects.js", import.meta.url), "utf8"), context);
    let config;
    let focused = 0;
    let driven = 0;
    let missing = false;
    let sampleLoaded = false;
    let mobile = false;
    let tourTheme = "light";
    let completed = 0;
    let reset = 0;
    const notices = [];
    const trigger = { isConnected: true, focus: () => { focused += 1; } };
    const tour = context.createTour(async () => ({ driver: (options) => {
        config = options;
        return { drive: () => { driven += 1; }, destroy: () => {} };
    } }), { complete: () => { completed += 1; }, find: (selector) => missing && selector === "#local-entry" || sampleLoaded && selector === "#sample-data" ? null : trigger, notify: (message) => notices.push(message), reducedMotion: () => true, mobile: () => mobile, reset: () => { reset += 1; return true; }, theme: () => tourTheme });
    await tour.start();
    assert.equal(config.animate, false);
    assert.equal(config.allowKeyboardControl, true);
    assert.equal(config.closeBtnLabel, "Close tour");
    assert.equal(config.showProgress, true);
    assert.deepEqual(Array.from(config.steps, (step) => step.popover.title), ["Start with an example", "Open your data", "Start a new record", "Load a repository bucket", "Your workspace at a glance", "Explore your portfolio", "Review metadata", "Tidy up metadata", "Find and inspect identifiers", "Compare content", "Convert metadata", "Map research organizations", "See how research connects", "Analyze software", "Manage your workspace", "Your data stays private", "Switch appearance"]);
    config.onDestroyStarted(null, null, { reason: "done" });
    assert.equal(completed, 1);
    assert.equal(focused, 1);
    assert.match(notices.at(-1), /Tour complete/);
    assert.equal(tour.reset(), true);
    assert.equal(reset, 1);
    await tour.start();
    tour.cancel();
    assert.equal(completed, 1, "route teardown must not complete the tour");
    assert.equal(focused, 1, "route teardown must not steal heading focus");
    assert.equal(notices.length, 1);
    sampleLoaded = true;
    mobile = true;
    await tour.start();
    assert.deepEqual(Array.from(config.steps, (step) => step.popover.title), ["Open your data", "Start a new record", "Load a repository bucket", "Explore the workspace", "Switch appearance"]);
    tour.cancel();
    tourTheme = "uswds";
    await tour.start();
    assert.deepEqual(Array.from(config.steps, (step) => step.popover.title), ["Open your data", "Start a new record", "Load a repository bucket", "Explore the workspace"]);
    tour.cancel();
    tourTheme = "grid";
    await tour.start();
    assert.deepEqual(Array.from(config.steps, (step) => step.popover.title), ["Open your data", "Start a new record", "Load a repository bucket", "Explore the workspace"]);
    tour.cancel();
    missing = true;
    await tour.start();
    assert.equal(driven, 5);
    assert.match(notices.at(-1), /unavailable/);
});
test("URL theme overrides a saved choice without changing storage", async () => {
    const context = await effectContext();
    const values = new Map([["acorn.v1.appearance.theme", "dark"]]);
    const storage = {
        getItem: (key) => values.get(key) || null,
        setItem: (key, value) => values.set(key, value),
        removeItem: (key) => values.delete(key),
    };
    const states = [];
    const theme = context.createTheme(true, (rendered, mode, fromUrl) => states.push([rendered, mode, fromUrl]), () => storage, "light");
    theme.sync();
    theme.update(false);
    assert.equal(values.get("acorn.v1.appearance.theme"), "dark");
    theme.choose("dark");
    assert.deepEqual(states, [["light", "light", true], ["light", "light", true], ["dark", "dark", false]]);
    assert.equal(values.get("acorn.v1.appearance.theme"), "dark");
});
test("USWDS persists, ignores system changes, and URL preview stays temporary", async () => {
    const context = await effectContext();
    const saved = new Map();
    const storage = () => ({ getItem: (key) => saved.get(key), setItem: (key, value) => saved.set(key, value), removeItem: (key) => saved.delete(key) });
    const states = [];
    const theme = context.createTheme(true, (rendered, mode, fromUrl) => states.push([rendered, mode, fromUrl]), storage);
    theme.choose("uswds");
    theme.update(false);
    assert.equal(saved.get("acorn.v1.appearance.theme"), "uswds");
    const preview = context.createTheme(true, (rendered, mode, fromUrl) => states.push([rendered, mode, fromUrl]), storage, "dark");
    preview.sync();
    assert.equal(saved.get("acorn.v1.appearance.theme"), "uswds");
    theme.toggle();
    theme.reset();
    assert.deepEqual(states, [["uswds", "uswds", false], ["uswds", "uswds", false], ["dark", "dark", true], ["dark", "dark", false], ["light", "system", false]]);
    assert.equal(saved.has("acorn.v1.appearance.theme"), false);
});
test("WebMCP survives cached navigation and disposes on final unload", async (t) => {
    const globals = ["document", "MutationObserver", "window"].map((name) => [name, Object.getOwnPropertyDescriptor(globalThis, name)]);
    t.after(() => globals.forEach(([name, descriptor]) => {
        if (descriptor) Object.defineProperty(globalThis, name, descriptor);
        else delete globalThis[name];
    }));
    const tools = new Map();
    const modelContext = {
        async registerTool(tool, { signal }) {
            tools.set(tool.name, tool);
            signal.addEventListener("abort", () => tools.delete(tool.name), { once: true });
        },
    };
    const makeStatus = () => {
        const icon = { textContent: "" };
        const reason = { textContent: "initializing" };
        return {
            dataset: { adapter: new URL("../../acorn-wasm/web/webmcp.js", import.meta.url).href },
            querySelector: (selector) => ({ ".webmcp-label": {}, ".webmcp-state": {}, ".webmcp-icon": icon, ".webmcp-reason": reason })[selector],
            get textContent() { return `WebMCP ${icon.textContent}${reason.textContent}`; },
        };
    };
    let status = makeStatus();
    let notifyMutation;
    const names = ["assessFairMetadata", "checkReadability", "compareBigO", "crosswalkMetadata", "diffContent", "discoverPersistentIdentifiers", "exportSchema", "formatMetadata", "inspectPersistentIdentifier", "parseAcreMetadata", "validateMetadataStandard", "validateResearchActivity", "validateWorkspaceSettings"];
    const bindings = names.map((name) => `export function ${name}() { return { valid: true, diagnostics: [] }; }`).join("\n");
    const window = new EventTarget();
    Object.defineProperties(globalThis, {
        document: { configurable: true, value: {
            documentElement: {},
            getElementById: () => status,
            modelContext,
            querySelector: () => ({ src: `data:text/javascript,${encodeURIComponent(bindings)}` }),
        } },
        MutationObserver: { configurable: true, value: class {
            constructor(callback) { notifyMutation = callback; }
            observe() {}
        } },
        window: { configurable: true, value: window },
    });
    await import("./effects.js");
    for (let attempt = 0; attempt < 100 && status.textContent === "WebMCP initializing"; attempt += 1) await setTimeout(5);
    assert.equal(status.textContent, "WebMCP ✔ installed");
    assert.equal(status.dataset.state, "installed");
    assert.equal(tools.size, names.length);
    status = makeStatus();
    notifyMutation();
    assert.equal(status.textContent, "WebMCP ✔ installed", "sidebar remount restores the completed status");
    assert.equal(status.dataset.state, "installed", "sidebar remount restores the checkmark state");
    assert.equal(tools.size, names.length, "sidebar remount does not register duplicate tools");
    for (let visit = 0; visit < 2; visit += 1) {
        window.dispatchEvent(Object.assign(new Event("pagehide"), { persisted: true }));
        window.dispatchEvent(Object.assign(new Event("pageshow"), { persisted: true }));
        assert.equal(tools.size, names.length);
        assert.equal(status.textContent, "WebMCP ✔ installed");
        const validation = tools.get("acorn_validate_research_activity");
        assert.ok(validation, "validation remains registered after restoration");
        assert.equal((await validation.execute({ json: "{}" })).ok, true);
    }
    window.dispatchEvent(Object.assign(new Event("pagehide"), { persisted: false }));
    assert.equal(tools.size, 0, "final unload still unregisters tools after cached visits");
});
test("workspace accepts Format metadata source extensions", async () => {
    const context = await effectContext();
    for (const path of ["CITATION.cff", "record.jsonc", "record.jsonld", "record.rdf", "record.toml", "record.ttl", "record.zonf"]) assert.equal(context.window.acornWorkspace.validPath(path), true, path);
    assert.equal(context.window.acornWorkspace.validPath("record.exe"), false);
    assert.equal(context.window.acornWorkspace.validPath("record.ron"), false);
    for (const path of ["repo/.wiki/samples.jsonl", "repo/.wiki/_assets/load.py", ".wiki/run.sh", ".wiki/page.html", ".wiki/fix.diff", ".wiki/table.csv"]) assert.equal(context.window.acornWorkspace.validPath(path), true, path);
    for (const path of ["repo/scripts/load.py", "page.html", ".wiki/bundle.zip"]) assert.equal(context.window.acornWorkspace.validPath(path), false, path);
});
test("workspace input enforces UTF-8, size, path, duplicate and partial-success boundaries", async () => {
    const context = await effectContext();
    const file = (path, content) => ({ path, file: new Blob([content]) });
    const result = await context.readWorkspaceFiles([
        file("b/valid.json", "{}"), file("a.txt", "hello"), file("a.txt", "duplicate"), file("../escape.json", "{}"),
        file("binary.json", new Uint8Array([0xff])), file("large.txt", "x".repeat(16 * 1024 * 1024 + 1)), file("wrong.exe", "x"),
        { path: "unreadable.txt", file: { size: 1, arrayBuffer: async () => { throw new Error("denied"); } } },
    ]);
    assert.deepEqual(JSON.parse(JSON.stringify(result)), { files: [{ path: "a.txt", content: "hello" }, { path: "b/valid.json", content: "{}" }], skipped: 6 });
    assert.equal(context.validWorkspacePath("a/".repeat(20) + "x.json"), false);
    assert.equal(context.validWorkspacePath("a\\x.json"), false);
    const many = await context.readWorkspaceFiles(Array.from({ length: 10001 }, (_, i) => file(`${i}.json`, "{}")));
    assert.equal(many.files.length, 10000);
    assert.equal(many.skipped, 1);
    const chunk = "x".repeat(16 * 1024 * 1024);
    const total = await context.readWorkspaceFiles(Array.from({ length: 17 }, (_, i) => file(`${i}.txt`, chunk)));
    assert.equal(total.files.length, 16);
    assert.equal(total.skipped, 1);
});
test("a single top-level configuration file also crosses as an ACRE candidate", async () => {
    const context = await effectContext();
    const file = (path, content) => ({ path, file: new Blob([content]) });
    const ron = await context.readWorkspaceFiles([file(".acorn.ron", "(schemaVersion: \"2.0.0\")")]);
    assert.deepEqual(JSON.parse(JSON.stringify(ron)), { files: [], skipped: 1, configuration: { path: ".acorn.ron", content: "(schemaVersion: \"2.0.0\")" } });
    const yaml = await context.readWorkspaceFiles([file("buckets.yaml", "schemaVersion: 2.0.0")]);
    assert.equal(yaml.files.length, 1);
    assert.equal(yaml.configuration.path, "buckets.yaml");
    for (const candidates of [
        [file("project/.acorn.yaml", "x")],
        [file("a.yaml", "x"), file("b.yaml", "x")],
        [file("notes.md", "x")],
        [file("binary.toml", new Uint8Array([0xff]))],
        [file("large.json", "x".repeat(1024 * 1024 + 1))],
    ]) assert.equal((await context.readWorkspaceFiles(candidates)).configuration, undefined, candidates[0].path);
});
test("workspace input retains raster images by their byte signature, even when misnamed", async () => {
    const context = await effectContext({ Blob, atob });
    const png = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10, 0]);
    const jpeg = new Uint8Array([255, 216, 255, 224, 0]);
    const webp = new Uint8Array([82, 73, 70, 70, 4, 0, 0, 0, 87, 69, 66, 80]);
    const result = await context.readWorkspaceFiles([
        { path: "project/index.json", file: new Blob(["{}"]) },
        { path: "project/cover.png", file: new Blob([png]) },
        { path: "project/detail.jpeg", file: new Blob([jpeg]) },
        { path: "project/chart.webp", file: new Blob([webp]) },
        { path: "project/misnamed.jpg", file: new Blob([png]) },
        { path: "project/bad.webp", file: new Blob(["not webp"]) },
    ]);
    assert.equal(result.files.length, 5);
    assert.equal(result.skipped, 1);
    const content = (name) => result.files.find(file => file.path.endsWith(name)).content;
    assert.match(content("cover.png"), /^workspace-asset:image\/png;9;[0-9a-f]{32}$/, "images become references, not data URLs");
    assert.equal(content("misnamed.jpg"), content("cover.png"), "a reference names the sniffed type and identical bytes");
    assert.match(content("detail.jpeg"), /^workspace-asset:image\/jpeg;5;/);
    assert.match(content("chart.webp"), /^workspace-asset:image\/webp;12;/);
    const assets = context.window.acornAssets;
    assert.deepEqual(new Uint8Array(await assets.blob(content("detail.jpeg")).arrayBuffer()), jpeg, "the registry keeps the original bytes");
    assert.equal(await assets.dataUrl(content("chart.webp")), `data:image/webp;base64,${Buffer.from(webp).toString("base64")}`);
    assert.deepEqual(JSON.parse(JSON.stringify(await assets.inline({ image: { data_url: content("cover.png") }, other: ["text", 1] }))), { image: { data_url: `data:image/png;base64,${Buffer.from(png).toString("base64")}` }, other: ["text", 1] });
    assert.equal(assets.fromDataUrl(`data:image/png;base64,${Buffer.from(png).toString("base64")}`), content("cover.png"), "legacy data URLs convert to the same reference");
    assert.equal(assets.fromDataUrl("plain text"), "plain text");
    assert.equal(assets.adopt(content("cover.png"), new Blob([png], { type: "image/png" })), content("cover.png"));
    assert.equal(assets.adopt(content("cover.png"), new Blob(["short"])), null, "a stored Blob must match the reference size");
    const urls = [];
    const revoked = [];
    const local = context.createWorkspaceAssets({ createObjectURL: () => { urls.push(`blob:${urls.length}`); return urls.at(-1); }, revokeObjectURL: (url) => revoked.push(url) });
    const kept = local.register("image/png", png);
    const dropped = local.register("image/jpeg", jpeg);
    assert.equal(local.url(kept), "blob:0");
    assert.equal(local.url(kept), "blob:0", "object URLs are created once");
    local.url(dropped);
    local.retain(new Set([kept, dropped]));
    local.retain(new Set([kept]));
    assert.deepEqual(revoked, ["blob:1"], "assets removed from the saved workspace are released");
    assert.equal(local.url(dropped), "");
    let time = 0;
    const timed = context.createWorkspaceAssets({ createObjectURL: () => "blob:timed", revokeObjectURL: () => {} }, { graceMs: 100, now: () => time });
    const open = timed.register("image/png", png);
    const rejected = timed.register("image/jpeg", jpeg);
    timed.settle(new Set([open]));
    assert.equal(timed.size, 2, "a load's assets survive the grace period while Rust decides whether to keep them");
    time = 101;
    timed.release();
    assert.equal(timed.blob(rejected), null, "assets of a load the workspace never took are released after the grace period");
    assert.ok(timed.blob(open), "assets the open workspace uses stay");
    timed.settle(new Set());
    assert.equal(timed.size, 0, "assets leave once neither the workspace nor storage uses them");
    assert.equal(context.validWorkspacePath("project/cover.jpeg"), true);
});

test("Retro persists independently of system scheme, URL override and syntax preference", async () => {
    const context = await effectContext();
    const saved = new Map([["acorn.v1.appearance.syntax-theme", "nord"]]);
    const storage = () => ({ getItem: (key) => saved.get(key), setItem: (key, value) => saved.set(key, value), removeItem: (key) => saved.delete(key) });
    const states = [];
    const theme = context.createTheme(true, (...value) => states.push(value), storage);
    theme.choose("retro");
    theme.update(false);
    assert.equal(saved.get("acorn.v1.appearance.theme"), "retro");
    assert.equal(states.at(-1)[0], "retro");
    assert.equal(states.at(-1)[4], "nord");
    const reloaded = context.createTheme(true, (...value) => states.push(value), storage);
    reloaded.sync();
    assert.equal(states.at(-1)[0], "retro");
    const overridden = context.createTheme(true, (...value) => states.push(value), storage, "light");
    overridden.sync();
    assert.equal(states.at(-1)[0], "light");
    assert.equal(saved.get("acorn.v1.appearance.theme"), "retro");
    overridden.refresh(true);
    assert.equal(states.at(-1)[0], "retro");
    const retroUrl = context.createTheme(true, (...value) => states.push(value), storage, "retro");
    retroUrl.sync();
    assert.equal(states.at(-1)[2], true);
});
