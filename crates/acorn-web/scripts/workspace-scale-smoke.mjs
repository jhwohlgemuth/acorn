// Scale smoke for a 1,000+ file workspace (RWB-01, RWB-15): loads a repository `.wiki` at a fixed commit through a GitHub
// API fixture route in each storage mode (`saved`, `cached`, `remote`), then records medians for load, first save,
// selection, edit save, second-window sync, Planning open and reload restore (until every body is back), plus main-thread
// long tasks, JS heap, WASM memory and repository fetches. After each reload it checks what the browser keeps: `saved` and
// `cached` hold every body; `remote` holds no body for the bucket in IndexedDB `blobs`, only edited paths in `files`, no
// file content in localStorage and nothing from the repository hosts in the Cache API.
//
// Usage: node crates/acorn-web/scripts/workspace-scale-smoke.mjs [public-root] [--commit <rev>] [--runs <n>] [--modes saved,cached,remote] [--profile] [--json <path>]
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { execFileSync, spawnSync } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const options = { commit: "ce76430d", runs: "5", modes: "saved,cached,remote", profile: false, json: "" };
const positional = [];
for (let index = 2; index < process.argv.length; index += 1) {
    const argument = process.argv[index];
    if (argument === "--profile") options.profile = true;
    else if (argument.startsWith("--")) { options[argument.slice(2)] = process.argv[index + 1]; index += 1; }
    else positional.push(argument);
}
const root = resolve(positional[0] || "target/dx/acorn-web/release/web/public");
const runs = Number(options.runs);
// Storage modes by the label the load dialog's "Keep" choice gives them.
const labels = { saved: "Keep a local copy", cached: "Keep fetched files", remote: "Fetch each visit" };
const modes = options.modes.split(",").map(mode => mode.trim()).filter(Boolean);
assert.ok(modes.length > 0 && modes.every(mode => labels[mode]), `--modes names only ${Object.keys(labels).join(", ")}`);
const commit = execFileSync("git", ["rev-parse", `${options.commit}^{commit}`], { encoding: "utf8" }).trim();
const types = { ".css": "text/css", ".html": "text/html", ".js": "text/javascript", ".json": "application/json", ".svg": "image/svg+xml", ".wasm": "application/wasm" };

// Every blob under `.wiki` at the pinned commit, read once through `git cat-file --batch`.
const listing = execFileSync("git", ["ls-tree", "-r", "-l", commit, ".wiki"], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 })
    .split("\n")
    .filter(Boolean)
    .map(line => /^(\d+) (\w+) ([0-9a-f]+)\s+(-|\d+)\t(.*)$/.exec(line))
    .filter(match => match && match[2] === "blob")
    .map(([, mode, , sha, size, path]) => ({ mode, type: "blob", sha, size: Number(size), path }));
const batch = spawnSync("git", ["cat-file", "--batch"], { input: listing.map(entry => entry.sha).join("\n") + "\n", maxBuffer: 1024 * 1024 * 1024 });
const blobs = new Map();
for (let offset = 0, index = 0; index < listing.length; index += 1) {
    const newline = batch.stdout.indexOf(10, offset);
    const [sha, , size] = batch.stdout.subarray(offset, newline).toString().split(" ");
    blobs.set(sha, batch.stdout.subarray(newline + 1, newline + 1 + Number(size)).toString("base64"));
    offset = newline + 1 + Number(size) + 1;
}
const project = "acorn-test/scale";
const apiBase = `https://api.github.com/repos/${project}`;
const rawBase = `https://raw.githubusercontent.com/${project}/${commit}/`;
const paths = new Map(listing.map(entry => [entry.path, entry.sha]));
const server = createServer(async (request, response) => {
    const path = resolve(root, `.${decodeURIComponent(new URL(request.url, "http://localhost").pathname)}`);
    if (path !== root && !path.startsWith(root + sep)) response.writeHead(403).end();
    else {
        const bytes = await readFile(path).catch(() => null);
        response.writeHead(200, { "Content-Type": bytes ? types[extname(path)] || "application/octet-stream" : "text/html" });
        response.end(bytes || await readFile(resolve(root, "index.html")));
    }
});
await new Promise(done => server.listen(0, "127.0.0.1", done));
const origin = `http://127.0.0.1:${server.address().port}`;

// Instrumentation installed before any page script: long tasks, storage calls and the WASM memory.
function instrument() {
    const scale = { tasks: [], calls: [], memory: null };
    window.__scale = scale;
    new PerformanceObserver(list => {
        for (const entry of list.getEntries()) scale.tasks.push({ start: entry.startTime, end: entry.startTime + entry.duration, duration: entry.duration });
    }).observe({ type: "longtask", buffered: true });
    const capture = result => {
        const exports = (result.instance || result).exports;
        for (const value of Object.values(exports || {})) if (value instanceof WebAssembly.Memory) scale.memory = value;
        return result;
    };
    for (const name of ["instantiate", "instantiateStreaming"]) {
        const original = WebAssembly[name];
        WebAssembly[name] = (...args) => original.apply(WebAssembly, args).then(capture);
    }
    const wrap = () => {
        const storage = window.acornWorkspaceStorage;
        for (const name of ["saveChanges", "restore", "restoreChanges"]) {
            const original = storage?.[name];
            if (typeof original !== "function") continue;
            storage[name] = async function (...args) {
                const update = args[0];
                const bytes = name === "saveChanges" && update ? (update.changed || []).reduce((total, file) => total + file.path.length + (typeof file.content === "string" ? file.content.length : 0), 0) + (update.paths || []).reduce((total, path) => total + path.length + 3, 0) + JSON.stringify(update.workspace ?? null).length : 0;
                const call = { name, start: performance.now(), end: null, result: undefined, bytes };
                scale.calls.push(call);
                try { call.result = await original.apply(this, args); return call.result; }
                finally { call.end = performance.now(); }
            };
        }
    };
    if (window.acornWorkspaceStorage) wrap();
    else window.addEventListener("acorn-workspace-storage-ready", wrap, { once: true });
}

const median = values => {
    const sorted = values.filter(Number.isFinite).sort((a, b) => a - b);
    return sorted.length ? sorted[Math.floor((sorted.length - 1) / 2)] : NaN;
};
const now = page => page.evaluate(() => performance.now());
const settled = (page, quiet = 750) => page.evaluate(async quiet => {
    const scale = window.__scale;
    const busy = () => scale.calls.some(call => call.end === null);
    let last = performance.now();
    while (performance.now() - last < quiet) {
        await new Promise(done => setTimeout(done, 50));
        const latest = Math.max(0, ...scale.tasks.map(task => task.end));
        if (busy() || latest > last) last = Math.max(performance.now(), latest);
    }
    return Math.max(0, ...scale.tasks.map(task => task.end), ...scale.calls.map(call => call.end ?? 0));
}, quiet);
const tasksBetween = (page, start, end) => page.evaluate(([start, end]) => window.__scale.tasks.filter(task => task.end > start && task.start < end).map(task => task.duration), [start, end]);
const callsSince = (page, name, start) => page.evaluate(([name, start]) => window.__scale.calls.filter(call => call.name === name && call.start >= start && call.end !== null).map(call => ({ ...call, result: String(call.result) })), [name, start]);
async function measure(page, action, done) {
    const start = await now(page);
    await action();
    await done(start);
    const complete = await now(page);
    const end = Math.max(complete, await settled(page));
    const tasks = await tasksBetween(page, start, end);
    return { ms: complete - start, busyMs: end - start, maxTask: Math.max(0, ...tasks), longTasks: tasks.filter(duration => duration > 100).length };
}
const saved = (page, after) => page.waitForFunction(after => window.__scale.calls.some(call => call.name === "saveChanges" && call.start >= after && call.end !== null && call.result === "saved"), after, { timeout: 120000 });
async function heap(page, session) {
    await session.send("HeapProfiler.collectGarbage");
    const { usedSize } = await session.send("Runtime.getHeapUsage");
    const wasm = await page.evaluate(() => window.__scale.memory?.buffer.byteLength ?? 0);
    return { jsHeapMiB: usedSize / 1048576, wasmMiB: wasm / 1048576 };
}
async function openFolders(page, segments) {
    const tree = page.locator(".loaded-tree");
    if (await tree.getAttribute("open") === null) await tree.locator(":scope > summary").click();
    let scope = tree;
    for (const segment of segments) {
        const folder = scope.locator(":scope .file-tree > li > details.tree-folder").filter({ has: page.locator(`:scope > summary .tree-folder-name:text-is("${segment}")`) }).first();
        if (await folder.getAttribute("open") === null) await folder.locator(":scope > summary").click();
        scope = folder;
    }
    return scope;
}
async function selectFile(page, path) {
    const parts = path.split("/");
    const folder = await openFolders(page, parts.slice(0, -1));
    await folder.locator(":scope > .file-tree > li > .file-leaf").filter({ hasText: parts.at(-1) }).first().click();
}
const categories = profile => {
    const totals = {};
    const byId = new Map(profile.nodes.map(node => [node.id, node]));
    const deltas = profile.timeDeltas;
    profile.samples.forEach((id, index) => {
        const frame = byId.get(id).callFrame;
        const url = frame.url || "";
        const name = frame.functionName;
        const category = url.endsWith(".wasm") || url.startsWith("wasm://") ? "wasm (Rust)"
            : url.includes("workspace-storage") ? "workspace-storage.js"
            : url.includes("window-sync") ? "window-sync.js"
            : name === "(garbage collector)" ? "garbage collection"
            : name === "(idle)" ? "idle"
            : name === "(program)" ? "browser (style, layout, paint, parse)"
            : !url ? "evaluated scripts (js!)"
            : "other JS";
        totals[category] = (totals[category] || 0) + (deltas[index] || 0) / 1000;
    });
    return Object.fromEntries(Object.entries(totals).filter(([name]) => name !== "idle").sort((a, b) => b[1] - a[1]).map(([name, ms]) => [name, Math.round(ms)]));
};
async function profiled(session, enabled, work) {
    if (!enabled) return { result: await work(), profile: null };
    await session.send("Profiler.enable");
    await session.send("Profiler.setSamplingInterval", { interval: 200 });
    await session.send("Profiler.start");
    const result = await work();
    const { profile } = await session.send("Profiler.stop");
    return { result, profile: categories(profile) };
}

// What the browser keeps: IndexedDB `files` (overlay bodies and pointers), `blobs` keys and manifest modes, every
// localStorage value, and Cache API request URLs.
const kept = page => page.evaluate(async () => {
    const db = await new Promise((done, fail) => { const request = indexedDB.open("acorn.workspace", 3); request.onsuccess = () => done(request.result); request.onerror = () => fail(request.error); });
    const read = (name, method) => new Promise((done, fail) => { const request = db.transaction(name).objectStore(name)[method](); request.onsuccess = () => done(request.result); request.onerror = () => fail(request.error); });
    try {
        const [files, blobs, manifests] = await Promise.all([read("files", "getAll"), read("blobs", "getAllKeys"), read("manifests", "getAll")]);
        const local = Object.keys(localStorage).map(key => [key, localStorage.getItem(key) || ""]);
        const cached = [];
        for (const name of await caches.keys()) cached.push(...(await (await caches.open(name)).keys()).map(request => request.url));
        return {
            overlay: files.filter(file => !file.blob).map(file => ({ path: file.path, content: typeof file.content === "string" ? file.content : null })),
            pointers: files.filter(file => file.blob).length,
            blobs: blobs.map(String),
            modes: manifests.map(manifest => manifest.mode),
            local,
            cached,
        };
    } finally { db.close(); }
});
const gitBlob = text => { const bytes = Buffer.from(text, "utf8"); return createHash("sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex"); };
// Up to three 48-character excerpts per text body, to look for in localStorage.
const excerpts = [...blobs.values()]
    .map(base64 => Buffer.from(base64, "base64"))
    .filter(bytes => bytes.length >= 256 && !bytes.subarray(0, 1024).includes(0))
    .flatMap(bytes => { const text = bytes.toString("utf8"); return [0.25, 0.5, 0.75].map(at => text.slice(Math.floor(text.length * at), Math.floor(text.length * at) + 48)); })
    .filter(excerpt => excerpt.trim().length >= 32 && !excerpt.includes("�"));
// The plan's Validation privacy check for `remote`, after a load, an edit and a reload.
function checkRemotePrivacy(state, prefix, marker) {
    const bucketBlobs = new Set(listing.map(entry => entry.sha));
    assert.deepEqual(state.modes, ["remote"], "the bucket is stored as remote");
    assert.deepEqual(state.blobs.filter(blob => bucketBlobs.has(blob)), [], "IndexedDB blobs hold no body for the bucket");
    assert.equal(state.pointers, 0, "IndexedDB files hold no pointer to a kept body");
    const unedited = state.overlay.filter(file => file.content === null || paths.get(file.path.slice(prefix.length + 1)) === gitBlob(file.content));
    assert.deepEqual(unedited.map(file => file.path), [], "IndexedDB files hold only bodies that differ from upstream");
    assert.ok(state.overlay.some(file => file.content.includes(marker)), "IndexedDB files hold the edit");
    const values = state.local.map(([, value]) => value);
    const leaked = excerpts.filter(excerpt => values.some(value => value.includes(excerpt)));
    assert.deepEqual(leaked, [], "localStorage holds no file content");
    assert.ok(!values.some(value => value.includes(marker)), "localStorage holds no edited content");
    assert.deepEqual(state.cached.filter(url => /github(usercontent)?\.com/.test(url)), [], "the Cache API holds nothing from the repository");
}

const browser = await chromium.launch();
const results = [];
const profiles = {};
const supported = listing.length;
let fetches = 0;
try {
    for (const [mode, run] of modes.flatMap(mode => Array.from({ length: runs }, (_, index) => [mode, index + 1]))) {
        const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
        await context.addInitScript(instrument);
        const errors = [];
        await context.route("**/*", async route => {
            const url = route.request().url();
            const headers = { "Access-Control-Allow-Origin": origin, "Access-Control-Allow-Headers": "authorization,accept,content-type", "Access-Control-Allow-Methods": "GET,OPTIONS" };
            if (url.startsWith(origin + "/")) await route.continue();
            else if (url.startsWith(rawBase)) {
                // Tokenless GitHub loads read each body at the commit from raw.githubusercontent.com.
                const sha = paths.get(decodeURIComponent(url.slice(rawBase.length)));
                fetches += 1;
                if (sha && blobs.has(sha)) await route.fulfill({ status: 200, headers: { "Access-Control-Allow-Origin": "*" }, contentType: "application/octet-stream", body: Buffer.from(blobs.get(sha), "base64") });
                else await route.fulfill({ status: 404, headers: { "Access-Control-Allow-Origin": "*" }, body: "" });
            }
            else if (url.startsWith(apiBase)) {
                const path = url.slice(apiBase.length);
                const sha = /\/git\/blobs\/([0-9a-f]+)/.exec(path)?.[1];
                if (sha) fetches += 1;
                const body = path === "" ? { default_branch: "main" }
                    : path.startsWith("/commits/") ? { sha: commit }
                    : path.startsWith("/git/trees/") ? { sha: commit, truncated: false, tree: listing }
                    : sha && blobs.has(sha) ? { sha, encoding: "base64", content: blobs.get(sha) }
                    : null;
                if (route.request().method() === "OPTIONS") await route.fulfill({ status: 204, headers });
                else if (!body) await route.fulfill({ status: 404, headers, contentType: "application/json", body: "{}" });
                else await route.fulfill({ status: 200, headers, contentType: "application/json", body: JSON.stringify(body) });
            } else await route.abort();
        });
        const page = await context.newPage();
        page.setDefaultTimeout(120000);
        page.on("pageerror", error => errors.push(error.message));
        const session = await context.newCDPSession(page);
        await page.goto(origin);
        await page.locator(".remote-entry > summary").click();
        const repository = page.getByRole("combobox", { name: "Repository or URL", exact: true });
        await page.locator(".remote-storage").getByRole("group", { name: "Keep" }).getByRole("button", { name: labels[mode], exact: true }).click();
        await repository.fill(`https://github.com/${project}/tree/${commit}/.wiki`);
        const row = { mode, run };
        const loadStart = await now(page);
        const loadFetches = fetches;
        let status = "";
        row.load = await measure(page, () => page.getByRole("button", { name: "Add / refresh bucket", exact: true }).click(), async () => {
            const notice = page.locator(".notifications .notification-text").filter({ hasText: /files/ });
            await notice.waitFor({ timeout: 300000 });
            status = await notice.innerText();
        });
        row.load.fetches = fetches - loadFetches;
        await settled(page);
        const firstSave = await callsSince(page, "saveChanges", loadStart);
        const firstSaved = firstSave.find(call => call.result === "saved");
        row.firstSave = { ms: firstSaved.end - firstSaved.start, payloadKiB: firstSaved.bytes / 1024 };
        row.heapLoaded = await heap(page, session);
        row.files = Number(/(\d[\d,]*) files/.exec(status)?.[1].replace(/,/g, ""));

        await page.locator('nav a[title="Review"]').click();
        await page.getByRole("heading", { name: "Review", exact: true }).waitFor();
        await page.locator(".code-editor.cm-ready").first().waitFor();
        await openFolders(page, []);
        const prefix = (await page.locator(".loaded-tree .file-tree > li > details.tree-folder > summary .tree-folder-name").first().textContent()).trim();
        const first = `${prefix}/.wiki/index.md`;
        const second = `${prefix}/.wiki/parallel-execution.md`;
        await openFolders(page, [prefix, ".wiki"]);
        const selection = await profiled(session, options.profile && run === 1, () => measure(page, () => selectFile(page, second), async () => {
            await page.waitForFunction(() => document.getElementById("content")?.value.length > 0);
        }));
        row.selection = selection.result;
        row.selection.payloadKiB = ((await callsSince(page, "saveChanges", 0)).at(-1)?.bytes ?? 0) / 1024;
        if (selection.profile) (profiles[mode] ??= {}).selection = selection.profile;
        await selectFile(page, first);
        await page.waitForFunction(() => document.getElementById("content")?.value.startsWith("---") || document.getElementById("content")?.value.startsWith("#"));
        await settled(page);

        const other = await context.newPage();
        other.setDefaultTimeout(120000);
        await other.goto(`${origin}/portfolio`);
        await other.getByRole("heading", { name: "Portfolio", exact: true }).waitFor();
        await settled(other);
        const otherStart = await now(other);

        await page.locator("#content-editor").press("ControlOrMeta+End");
        await page.keyboard.insertText(`\n<!-- scale smoke run ${run} -->`);
        await page.locator("#tool-save:not([disabled])").waitFor();
        let saveEnd = 0;
        let payload = 0;
        const edit = await profiled(session, options.profile && run === 1, () => measure(page, () => page.locator("#tool-save").click(), async start => {
            await saved(page, start);
            const call = (await callsSince(page, "saveChanges", start)).find(call => call.result === "saved");
            saveEnd = call.end;
            payload = call.bytes;
        }));
        edit.result.payloadKiB = payload / 1024;
        row.editSave = edit.result;
        if (edit.profile) (profiles[mode] ??= {}).editSave = edit.profile;
        const pageOrigin = await page.evaluate(() => performance.timeOrigin);
        const otherOrigin = await other.evaluate(() => performance.timeOrigin);
        await other.waitForFunction(start => window.__scale.calls.some(call => (call.name === "restore" || call.name === "restoreChanges") && call.start >= start && call.end !== null), otherStart, { timeout: 120000 });
        const otherEnd = await settled(other, 500);
        const otherTasks = await tasksBetween(other, otherStart, otherEnd);
        row.secondWindow = { ms: otherOrigin + otherEnd - (pageOrigin + saveEnd), maxTask: Math.max(0, ...otherTasks), longTasks: otherTasks.filter(duration => duration > 100).length };
        await other.close();

        const planning = await profiled(session, options.profile && run === 1, () => measure(page, () => page.getByRole("link", { name: "Planning", exact: true }).click(), async () => {
            await page.locator(".planning-plans li").first().waitFor({ state: "attached" });
        }));
        row.planning = planning.result;
        if (planning.profile) (profiles[mode] ??= {}).planning = planning.profile;
        if (process.env.SCALE_DEBUG) console.log(JSON.stringify(await page.evaluate(() => window.__scale.calls.map(({ name, start, end, result, bytes }) => ({ name, start: Math.round(start), ms: Math.round(end - start), result: String(result), kib: Math.round(bytes / 1024) })))));
        const reloadStart = Date.now();
        const reloadFetches = fetches;
        await page.reload();
        await page.locator(".planning-plans li").first().waitFor({ state: "attached" });
        // Restored once every file is back: a `remote` bucket fetches its unchanged bodies after the restore.
        await page.waitForFunction(count => document.querySelector(".sidebar-session")?.title.includes(` · ${count} files.`) && ![...document.querySelectorAll(".startup-recovery-warning")].some(node => node.textContent.includes("Fetching")), row.files, { timeout: 300000 });
        const reloadReady = Date.now();
        const reloadOrigin = await page.evaluate(() => performance.timeOrigin);
        const reloadEnd = await settled(page);
        const reloadTasks = await tasksBetween(page, 0, reloadEnd);
        row.reload = { ms: reloadReady - reloadStart, busyMs: reloadOrigin + reloadEnd - reloadStart, maxTask: Math.max(0, ...reloadTasks), longTasks: reloadTasks.filter(duration => duration > 100).length };
        row.reload.fetches = fetches - reloadFetches;
        row.heapReloaded = await heap(page, session);
        const state = await kept(page);
        row.kept = { pointers: state.pointers, overlay: state.overlay.length, blobs: state.blobs.length, localKiB: state.local.reduce((total, [key, value]) => total + key.length + value.length, 0) / 1024 };
        if (mode === "remote") checkRemotePrivacy(state, prefix, `<!-- scale smoke run ${run} -->`);
        else assert.ok(state.pointers + state.overlay.length >= row.files && state.blobs.length > 0, `a ${mode} bucket keeps every body`);
        assert.equal(row.reload.fetches, mode === "remote" ? row.files - state.overlay.length : 0, `a ${mode} reload fetches only bodies it does not keep`);
        row.errors = errors;
        results.push(row);
        console.log(`run ${run}: ${JSON.stringify(row)}`);
        await context.close();
    }
    const describe = rows => {
        const metric = (key, field = "ms") => median(rows.map(row => row[key]?.[field]));
        return {
            files: median(rows.map(row => row.files)),
            medians: Object.fromEntries(["load", "firstSave", "selection", "editSave", "secondWindow", "planning", "reload"].map(key => [key, {
                ms: Math.round(metric(key)),
                busyMs: Math.round(metric(key, "busyMs")),
                payloadKiB: Math.round(metric(key, "payloadKiB")),
                maxTask: Math.round(metric(key, "maxTask")),
                longTasks: metric(key, "longTasks"),
                fetches: metric(key, "fetches"),
            }])),
            heap: {
                loadedJsMiB: Math.round(median(rows.map(row => row.heapLoaded.jsHeapMiB))),
                loadedWasmMiB: Math.round(median(rows.map(row => row.heapLoaded.wasmMiB))),
                reloadedJsMiB: Math.round(median(rows.map(row => row.heapReloaded.jsHeapMiB))),
                reloadedWasmMiB: Math.round(median(rows.map(row => row.heapReloaded.wasmMiB))),
            },
            kept: Object.fromEntries(["pointers", "overlay", "blobs", "localKiB"].map(key => [key, Math.round(median(rows.map(row => row.kept[key])))])),
        };
    };
    const summary = {
        commit,
        listedBlobs: supported,
        runs,
        modes: Object.fromEntries(modes.map(mode => [mode, describe(results.filter(row => row.mode === mode))])),
        profiles,
    };
    console.log(JSON.stringify(summary, null, 2));
    if (options.json) await writeFile(options.json, JSON.stringify({ summary, results }, null, 2));
    assert.ok(Object.values(summary.modes).every(mode => mode.files >= 1000), "the scale workspace holds at least 1,000 files in every mode");
    assert.deepEqual(results.flatMap(row => row.errors), [], "no page errors");
} finally {
    await browser.close();
    server.close();
}
