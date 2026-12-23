import assert from "node:assert/strict";
import { createServer } from "node:http";
import { mkdir, readFile } from "node:fs/promises";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve("crates/acorn-web/geospatial/dist");
const output = resolve("target/ornl-landmark");
await mkdir(output, { recursive: true });
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>ORNL landmark</title>
<link rel="stylesheet" href="./map.css"><style>html,body,#geospatial-map{margin:0;width:100%;height:100%;position:relative}</style>
<div id="geospatial-map"></div><script type="module">
import {mount} from './map.js';
window.events=[];
window.bridge=mount(document.getElementById('geospatial-map'),{version:1,projects:[],markers:[],selected:null,theme:'dark'},event=>window.events.push(event));
</script></html>`;
const types = { ".css": "text/css", ".glb": "model/gltf-binary", ".js": "text/javascript", ".json": "application/json", ".png": "image/png", ".jpg": "image/jpeg", ".wasm": "application/wasm" };
const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, "http://localhost").pathname.replace(/^\/acorn\//, "/");
    if (pathname === "/") response.writeHead(200, { "Content-Type": "text/html" }).end(html);
    else {
        const file = resolve(root, `.${pathname}`);
        const bytes = file.startsWith(`${root}${sep}`) ? await readFile(file).catch(() => null) : null;
        response.writeHead(bytes ? 200 : 404, { "Content-Type": types[extname(file)] ?? "application/octet-stream" }).end(bytes);
    }
});
await new Promise(ready => server.listen(0, "127.0.0.1", ready));
const origin = `http://127.0.0.1:${server.address().port}`;
let browser;
try {
    browser = await chromium.launch();
    for (const prefix of ["/", "/acorn/"]) {
        const page = await browser.newPage({ viewport: { width: 1200, height: 900 } });
        const failures = [], external = [];
        page.on("pageerror", error => failures.push(error.message));
        page.on("response", response => { if (response.status() >= 400) failures.push(`${response.status()} ${response.url()}`); });
        await page.route("**/*", route => {
            if (route.request().url().startsWith(origin)) void route.continue();
            else { external.push(route.request().url()); void route.abort(); }
        });
        const model = page.waitForResponse(response => response.url() === `${origin}${prefix}cesium/Assets/Models/ornl-marker.glb`);
        const imagery = page.waitForResponse(response => response.url().includes("/NaturalEarthII/") && response.url().endsWith(".jpg"));
        await page.goto(`${origin}${prefix}`);
        assert.equal((await model).status(), 200);
        assert.equal((await imagery).status(), 200);
        assert.equal(await page.locator(".map-layer-widget > summary[aria-label^=\"Map layers\"]").getAttribute("aria-label"), "Map layers: Natural Earth II");
        await page.locator("canvas").waitFor();
        await page.locator(".cesium-sceneModePicker-buttonColumbusView").waitFor();
        await page.getByText("ORNL landmark", { exact: false }).waitFor();
        await page.waitForTimeout(1500);
        await page.screenshot({ path: resolve(output, prefix === "/" ? "root.png" : "subpath.png") });
        assert.deepEqual(await page.evaluate(() => window.events), []);
        await page.evaluate(() => window.bridge.dispose());
        assert.equal(await page.locator("canvas").count(), 0);
        assert.deepEqual(failures, []);
        assert.deepEqual(external, []);
        await page.close();
    }
    console.log("ORNL landmark: root/subpath GLB loading, rendering, attribution, offline requests and disposal passed.");
} finally {
    await browser?.close();
    server.close();
}
