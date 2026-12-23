import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { arch, cpus, platform, release } from "node:os";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

// MAP_BUDGET_GPU=1 runs Chromium on the hardware GPU through ANGLE, the reference mode of the map budget; headless
// software WebGL adds a canvas readback to each commit that real browsers do not have.
const gpu = process.env.MAP_BUDGET_GPU === "1";
const root = resolve("crates/acorn-web/geospatial/dist");
const output = resolve("target/abw-map-budget");
await mkdir(output, { recursive: true });
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Map budget fixture</title>
<link rel="stylesheet" href="./map.css"><style>html,body,#geospatial-map{margin:0;width:100%;height:100%;position:relative}</style>
<div id="geospatial-map"></div><script type="module">
import {mount} from './map.js';
window.events=[];
window.longTasks=[];
new PerformanceObserver(list=>{for(const entry of list.getEntries()){window.longTasks.push(entry.duration);window.lastLongTask=entry.startTime+entry.duration;}}).observe({type:'longtask'});
window.bridge=mount(document.getElementById('geospatial-map'),{version:1,projects:[],markers:[],selected:null,theme:'dark'},event=>window.events.push(event));
</script></html>`;
// GLB requests that reached the server (browser cache hits do not), for the drone runs.
const served = [];
const types = { ".css": "text/css", ".glb": "model/gltf-binary", ".js": "text/javascript", ".jpg": "image/jpeg", ".json": "application/json", ".png": "image/png", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    // Drone runs also load the page under /acorn/, as the Pages build is served.
    const pathname = new URL(request.url, "http://localhost").pathname.replace(/^\/acorn\//, "/");
    if (pathname === "/") response.writeHead(200, { "Content-Type": "text/html" }).end(html);
    else {
        const file = resolve(root, `.${pathname}`);
        const bytes = file.startsWith(root + sep) ? await readFile(file).catch(() => null) : null;
        if (bytes && pathname.endsWith(".glb") && !pathname.endsWith("/ornl-marker.glb")) served.push({ path: pathname.slice(pathname.indexOf("Assets/Models/") + 14), bytes: bytes.length });
        response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(file)] || "application/octet-stream" }).end(bytes);
    }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ args: gpu ? ["--use-angle=d3d11", "--ignore-gpu-blocklist", "--enable-gpu"] : [] });
try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    const errors = [], external = [];
    page.on("pageerror", error => errors.push(error.message));
    page.on("response", response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
    await page.route("**/*", route => {
        if (route.request().url().startsWith(origin + "/")) void route.continue();
        else { external.push(route.request().url()); void route.abort(); }
    });
    await page.goto(origin);
    await page.locator(".cesium-sceneModePicker-buttonColumbusView").waitFor();
    await page.getByText("ORNL landmark", { exact: false }).waitFor();
    const cdp = await page.context().newCDPSession(page);
    const heap = async () => { await cdp.send("HeapProfiler.collectGarbage"); return (await cdp.send("Runtime.getHeapUsage")).usedSize; };
    const baselineHeap = await heap();
    const state = {
        version: 1, theme: "dark", selected: null,
        projects: Array.from({ length: 500 }, (_, index) => ({ id: `project-${index}`, title: `Fixture project ${index}`, activity_count: 1 })),
        markers: Array.from({ length: 1000 }, (_, index) => ({
            id: `https://ror.org/0${index.toString(36).padStart(8, "0")}`, name: `Fixture location ${index}`, references: 2,
            project_ids: [`project-${index % 500}`, `project-${(index + 1) % 500}`],
            location: { latitude: (index % 160) - 80, longitude: (index * 137 % 360) - 180, country: "Fixture" },
        })),
    };
    const update = async value => page.evaluate(async value => {
        const start = performance.now();
        window.bridge.update(value);
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        return performance.now() - start;
    }, value);
    const fullUpdateMs = await update(state);
    await page.getByLabel("Map marker legend", { exact: true }).waitFor();
    await page.screenshot({ path: resolve(output, "maximum.png") });
    const maximumHeap = await heap();
    const selectionMs = [];
    for (const marker of state.markers.slice(0, 5)) selectionMs.push(await update({ ...state, selected: marker.id }));
    assert.equal(await page.evaluate(state => {
        try { window.bridge.update({ ...state, markers: [...state.markers, state.markers[0]] }); return false; }
        catch { return true; }
    }, state), true, "Over-limit replacement must be refused");
    const emptyUpdateMs = await update({ ...state, projects: [], markers: [], selected: null });
    assert.equal(await page.getByLabel("Map marker legend", { exact: true }).count(), 0);
    const restoredUpdateMs = await update(state);
    await page.getByLabel("Map marker legend", { exact: true }).waitFor();
    const disposedMs = await page.evaluate(async () => {
        const start = performance.now();
        window.bridge.dispose();
        await new Promise(resolve => requestAnimationFrame(resolve));
        return performance.now() - start;
    });
    assert.equal(await page.locator("canvas").count(), 0);
    const disposedHeap = await heap();
    assert.deepEqual(await page.evaluate(() => window.events), []);
    assert.deepEqual(errors, []);
    assert.deepEqual(external, []);
    const result = {
        browser: browser.version(), chromiumGpu: gpu ? "hardware (ANGLE D3D11)" : "software (headless default)", host: { platform: platform(), release: release(), architecture: arch(), cpu: cpus()[0]?.model },
        projects: 500, markers: 1000, serializedBytes: Buffer.byteLength(JSON.stringify(state)),
        fullUpdateMs, selectionMs, emptyUpdateMs, restoredUpdateMs, disposedMs,
        heapBytes: { baseline: baselineHeap, maximum: maximumHeap, disposed: disposedHeap },
        limitations: "Single headless Chromium run of map bridge; two animation frames approximate update presentation. JavaScript heap after explicit GC excludes GPU and browser-process memory. No workspace ingestion or release budget threshold is measured.",
    };
    result.drones = {};
    for (const prefix of ["/", "/acorn/"]) result.drones[prefix] = await droneRuns(prefix);
    await writeFile(resolve(output, gpu ? "measurements-gpu.json" : "measurements.json"), JSON.stringify(result, null, 2) + "\n");
    console.log(JSON.stringify(result, null, 2));
} finally {
    await browser.close();
    await new Promise(resolve => { server.close(resolve); server.closeAllConnections(); });
}

/**
 * Drone campaign sites and overlays (DRN-13) on a fresh map: 1,000 sites sharing three models (a quarter drawn as
 * points), every staged model at once, and a 10,000-point GPX overlay. Each step records its update time, the longest
 * main-thread task seen until the step settles, GLB requests and bytes, and the JavaScript heap after GC.
 */
async function droneRuns(prefix) {
    const manifest = JSON.parse(await readFile(resolve(root, "cesium/Assets/Models/runtime.json"), "utf8"));
    const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
    const errors = [], external = [];
    served.length = 0;
    const glbs = served;
    page.on("pageerror", error => errors.push(error.message));
    page.on("response", response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
    await page.route("**/*", route => {
        if (route.request().url().startsWith(origin + "/")) void route.continue();
        else { external.push(route.request().url()); void route.abort(); }
    });
    await page.goto(origin + prefix);
    await page.getByText("ORNL landmark", { exact: false }).waitFor();
    const cdp = await page.context().newCDPSession(page);
    const heap = async () => { await cdp.send("HeapProfiler.collectGarbage"); return (await cdp.send("Runtime.getHeapUsage")).usedSize; };
    const frames = () => page.evaluate(() => new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve))));
    // Run `action`, wait until `settled` holds and then until the main thread has had no long task for a second (model
    // instances keep building after their GLB arrives), and report the time to that point and the longest task.
    const quiet = () => page.evaluate(() => new Promise(resolve => {
        const begun = performance.now();
        const check = () => {
            const last = window.lastLongTask ?? 0;
            if (performance.now() - Math.max(last, begun) >= 1000 || performance.now() - begun > 60000) resolve(Math.max(last, begun));
            else setTimeout(check, 100);
        };
        check();
    }));
    const step = async (action, settled = async () => true) => {
        await page.evaluate(() => { window.longTasks.length = 0; });
        const start = await page.evaluate(() => performance.now());
        await action();
        while (!(await settled())) await page.waitForTimeout(50);
        await frames();
        const end = await quiet();
        const longestTaskMs = await page.evaluate(() => Math.max(0, ...window.longTasks));
        return { ms: Math.round((end - start) * 10) / 10, longestTaskMs: Math.round(longestTaskMs) };
    };
    const update = value => page.evaluate(value => window.bridge.update(value), value);
    const shared = ["drone/dji-matrice-350-rtk", "drone/skydio-x10", "drone/wingtraone-gen-ii"];
    const sites = (count, shift, models) => Array.from({ length: count }, (_, index) => ({
        id: `site:budget/${shift}/${index}.json#0`, title: `Budget site ${index}`, place: `Fixture place ${index}`,
        latitude: 25 + (index % 40) * 0.6 + shift, longitude: -124 + Math.floor(index / 40) * 2.2,
        model: models[index % (models.length + 1)] ? `acorn:${models[index % (models.length + 1)]}` : null,
    }));
    const base = { version: 1, theme: "dark", projects: [], markers: [], selected: null };
    const fetched = ids => ids.every(id => glbs.some(glb => glb.path === manifest.models.find(model => model.id === id).path));
    const out = { baselineHeap: await heap() };
    const many = sites(1000, 0, shared);
    out.sharedLoad = await step(() => update({ ...base, sites: many }), async () => fetched(shared));
    out.sharedGlbRequests = glbs.length;
    out.sharedHeap = await heap();
    await page.screenshot({ path: resolve(output, `drones-${prefix === "/" ? "root" : "acorn"}.png`) });
    out.sharedSelection = [];
    for (const site of many.filter(site => site.model).slice(0, 5)) out.sharedSelection.push(await step(() => update({ ...base, sites: many, selected: site.id })));
    out.sharedReplacement = await step(() => update({ ...base, sites: sites(1000, 0.3, shared) }));
    out.sharedEmpty = await step(() => update({ ...base, sites: [] }));
    out.sharedEmptyHeap = await heap();
    const every = manifest.models.map(model => model.id);
    out.everyLoad = await step(() => update({ ...base, sites: every.map((id, index) => ({ id: `site:every/${index}.json#0`, title: id, latitude: 30 + (index % 6) * 2, longitude: -110 + Math.floor(index / 6) * 4, model: `acorn:${id}` })) }), async () => fetched(every));
    out.everyHeap = await heap();
    out.everyEmpty = await step(() => update({ ...base, sites: [] }));
    out.everyEmptyHeap = await heap();
    const unique = new Map(glbs.map(glb => [glb.path, glb.bytes]));
    out.glbRequests = glbs.length;
    out.glbBytes = [...unique.values()].reduce((total, bytes) => total + bytes, 0);
    out.glbRequestsByModel = Object.fromEntries([...unique.keys()].map(path => [path, glbs.filter(glb => glb.path === path).length]).filter(([, count]) => count > 1));
    assert.equal(unique.size, 35);
    assert.equal(out.glbBytes, manifest.models.reduce((total, model) => total + model.bytes, 0), "fetched GLB bytes match the manifest");
    const points = Array.from({ length: 10000 }, (_, index) => `<trkpt lat="${(-0.1037 + Math.sin(index / 300) * 0.05).toFixed(6)}" lon="${(-77.68 + index * 0.00002).toFixed(6)}"><ele>${1400 + (index % 50)}</ele><time>${new Date(Date.UTC(2026, 5, 1, 14) + index * 1000).toISOString()}</time></trkpt>`);
    const gpx = `<?xml version="1.0" encoding="UTF-8"?><gpx version="1.1" creator="budget" xmlns="http://www.topografix.com/GPX/1/1"><trk><name>Long survey</name><trkseg>${points.join("")}</trkseg></trk></gpx>`;
    await page.getByLabel("Load CZML", { exact: true }).click();
    const panel = page.locator(".map-czml-panel");
    const status = panel.getByRole("status").filter({ hasText: "long.gpx · 1 entities" });
    out.overlayBytes = Buffer.byteLength(gpx);
    out.overlayLoad = await step(() => panel.getByLabel("Choose CZML or GPX", { exact: true }).setInputFiles({ name: "long.gpx", mimeType: "application/gpx+xml", buffer: Buffer.from(gpx) }), async () => (await status.count()) === 1);
    out.overlayHeap = await heap();
    await page.evaluate(() => { window.longTasks.length = 0; });
    await panel.getByRole("button", { name: "Play", exact: true }).click();
    out.overlayPlaybackFps = await page.evaluate(() => new Promise(resolve => { let count = 0; const start = performance.now(); const tick = () => { count++; if (performance.now() - start < 2000) requestAnimationFrame(tick); else resolve(Math.round(count / 2)); }; requestAnimationFrame(tick); }));
    out.overlayPlaybackLongestTaskMs = Math.round(await page.evaluate(() => Math.max(0, ...window.longTasks)));
    await panel.getByRole("button", { name: "Pause", exact: true }).click();
    out.overlayClear = await step(() => panel.getByRole("button", { name: "Clear overlay", exact: true }).click(), async () => (await status.count()) === 0);
    out.overlayClearedHeap = await heap();
    out.disposed = await step(() => page.evaluate(() => window.bridge.dispose()));
    out.disposedHeap = await heap();
    assert.deepEqual(errors, []);
    assert.deepEqual(external, []);
    await page.close();
    return out;
}
