import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { arch, cpus, platform, release } from "node:os";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve("crates/acorn-web/geospatial/dist");
const output = resolve("target/abw-map-budget");
await mkdir(output, { recursive: true });
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>Map budget fixture</title>
<link rel="stylesheet" href="./map.css"><style>html,body,#geospatial-map{margin:0;width:100%;height:100%;position:relative}</style>
<div id="geospatial-map"></div><script type="module">
import {mount} from './map.js';
window.events=[];
window.bridge=mount(document.getElementById('geospatial-map'),{version:1,projects:[],markers:[],selected:null,theme:'dark'},event=>window.events.push(event));
</script></html>`;
const types = { ".css": "text/css", ".glb": "model/gltf-binary", ".js": "text/javascript", ".jpg": "image/jpeg", ".json": "application/json", ".png": "image/png", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, "http://localhost").pathname;
    if (pathname === "/") response.writeHead(200, { "Content-Type": "text/html" }).end(html);
    else {
        const file = resolve(root, `.${pathname}`);
        const bytes = file.startsWith(root + sep) ? await readFile(file).catch(() => null) : null;
        response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(file)] || "application/octet-stream" }).end(bytes);
    }
});
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch();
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
        browser: browser.version(), host: { platform: platform(), release: release(), architecture: arch(), cpu: cpus()[0]?.model },
        projects: 500, markers: 1000, serializedBytes: Buffer.byteLength(JSON.stringify(state)),
        fullUpdateMs, selectionMs, emptyUpdateMs, restoredUpdateMs, disposedMs,
        heapBytes: { baseline: baselineHeap, maximum: maximumHeap, disposed: disposedHeap },
        limitations: "Single headless Chromium run of map bridge; two animation frames approximate update presentation. JavaScript heap after explicit GC excludes GPU and browser-process memory. No workspace ingestion or release budget threshold is measured.",
    };
    await writeFile(resolve(output, "measurements.json"), JSON.stringify(result, null, 2) + "\n");
    console.log(JSON.stringify(result, null, 2));
} finally {
    await browser.close();
    await new Promise(resolve => { server.close(resolve); server.closeAllConnections(); });
}
