import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { arch, cpus, platform, release } from "node:os";
import { createServer } from "node:http";
import { extname, resolve, sep } from "node:path";
import { chromium } from "playwright";

const root = resolve("crates/acorn-web/geospatial/dist");
const output = resolve("target/czml-acceptance");
await mkdir(output, { recursive: true });
const scene = JSON.parse(await readFile(new URL("../../../tests/fixtures/schema/czml/acorn/scene.czml", import.meta.url)));
const geometry = scene.map(({ billboard: _billboard, ...packet }) => packet);
const documentPacket = { id: "document", version: "1.0" };
const html = `<!doctype html><html lang="en"><meta charset="utf-8"><title>CZML fixture</title>
<link rel="stylesheet" href="./map.css"><style>html,body,#geospatial-map{margin:0;width:100%;height:100%;position:relative}</style>
<div id="geospatial-map"></div><script type="module">
import {mount} from './map.js';
window.remount=()=>{window.bridge=mount(document.getElementById('geospatial-map'),{version:1,projects:[],markers:[],selected:null,theme:'dark'},event=>window.events.push(event));};
window.events=[];
window.remount();
</script></html>`;
const marker = { id: "https://ror.org/01qz5mb56", name: "Oak Ridge National Laboratory", references: 1, project_ids: ["project"], location: { latitude: 35.93, longitude: -84.31, country: "United States" } };
const projectState = { version: 1, theme: "dark", selected: null, projects: [{ id: "project", title: "Fixture project", activity_count: 1 }], markers: [marker] };
const measurements = [];
const types = { ".css": "text/css", ".js": "text/javascript", ".jpg": "image/jpeg", ".json": "application/json", ".png": "image/png" };
const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, "http://localhost").pathname.replace(/^\/acorn\//, "/");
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
    for (const prefix of ["/", "/acorn/"]) {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        const errors = [], external = [];
        page.on("pageerror", error => errors.push(error.message));
        await page.route("**/*", route => {
            if (route.request().url().startsWith(origin + "/")) void route.continue();
            else { external.push(route.request().url()); void route.abort(); }
        });
        await page.addInitScript(() => {
            const original = HTMLCanvasElement.prototype.getContext;
            HTMLCanvasElement.prototype.getContext = function (kind, ...args) { return /webgl/.test(kind) ? null : original.call(this, kind, ...args); };
        });
        await page.goto(origin + prefix);
        await page.waitForFunction(() => window.events.some(event => event.type === "error"));
        assert.match((await page.evaluate(() => window.events))[0].message, /WebGL 2 is disabled/);
        assert.equal(await page.locator("canvas").count(), 0);
        assert.equal(await page.getByLabel("Load CZML", { exact: true }).count(), 0, "Without WebGL no overlay control is offered");
        await page.evaluate(() => window.bridge.dispose());
        assert.deepEqual(errors, []);
        assert.deepEqual(external, []);
        await page.close();
        console.log(`CZML ${prefix}: WebGL 2 failure reports the table fallback and offers no overlay control.`);
    }
    for (const prefix of ["/", "/acorn/"]) {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        const errors = [], external = [];
        page.on("pageerror", error => errors.push(error.message));
        page.on("response", response => { if (response.status() >= 400) errors.push(`${response.status()} ${response.url()}`); });
        await page.route("**/*", route => {
            if (route.request().url().startsWith(origin + "/")) void route.continue();
            else { external.push(route.request().url()); void route.abort(); }
        });
        await page.goto(origin + prefix);
        await page.getByText("ORNL landmark", { exact: false }).waitFor();
        await page.getByLabel("Load CZML", { exact: true }).click();
        const panel = page.locator(".map-czml-panel");
        const picker = panel.getByLabel("Choose CZML", { exact: true });
        const upload = async (name, content) => picker.setInputFiles({ name, mimeType: "application/json", buffer: Buffer.from(content) });
        await upload("geometry.czml", JSON.stringify(geometry));
        await panel.getByRole("status").filter({ hasText: "geometry.czml · 2 entities" }).waitFor();
        const nested = Array.from({ length: 33 }).reduce(value => ({ child: value }), 0);
        const rejected = [
            ["{", "JSON"],
            [JSON.stringify([]), "1–1,000"],
            [JSON.stringify([documentPacket, { id: "document" }]), "unique"],
            [JSON.stringify([documentPacket, { id: " " }]), "nonempty"],
            [JSON.stringify([{ id: "document", version: "2.0" }]), "CZML 1.0"],
            [JSON.stringify([documentPacket, ...Array.from({ length: 1000 }, (_, i) => ({ id: `p${i}` }))]), "1–1,000"],
            [JSON.stringify([documentPacket, { id: "deep", properties: nested }]), "structure limit"],
            [JSON.stringify([documentPacket, { id: "many", properties: Array.from({ length: 100001 }, () => 0) }]), "structure limit"],
            [JSON.stringify(scene), "external resources"],
            [JSON.stringify([documentPacket, { id: "uri", description: " https://example.invalid/image.png" }]), "URI values"],
            [JSON.stringify([documentPacket, { id: "uri", properties: { nested: { URL: "relative.png" } } }]), "external resources"],
            [" ".repeat(2 * 1024 * 1024 + 1), "at most 2 MiB"],
        ];
        for (const [content, message] of rejected) {
            await upload("rejected.czml", content);
            await panel.getByRole("alert").filter({ hasText: message }).waitFor();
            assert.equal(await panel.getByRole("status").filter({ hasText: "geometry.czml · 2 entities" }).count(), 1);
        }
        const maximum = [documentPacket, ...Array.from({ length: 999 }, (_, i) => ({ id: `p${i}` }))];
        await upload("maximum.czml", JSON.stringify(maximum));
        await panel.getByRole("status").filter({ hasText: "maximum.czml · 999 entities" }).waitFor();
        assert.equal(await panel.getByLabel("Timeline", { exact: true }).count(), 0, "Static replacement removes playback controls");
        await page.evaluate(geometry => {
            const dataTransfer = new DataTransfer();
            dataTransfer.items.add(new File([JSON.stringify(geometry)], "dropped.czml", { type: "application/json" }));
            document.getElementById("geospatial-map").dispatchEvent(new DragEvent("drop", { bubbles: true, dataTransfer }));
        }, geometry);
        await panel.getByRole("status").filter({ hasText: "dropped.czml · 2 entities" }).waitFor();
        await panel.getByRole("button", { name: "Play", exact: true }).click();
        await panel.getByRole("button", { name: "Pause", exact: true }).waitFor();
        for (const dispose of [false, true]) {
            await page.evaluate(() => {
                const original = File.prototype.text;
                File.prototype.text = function () {
                    const delayed = this.name === "delayed.czml";
                    if (delayed) File.prototype.text = original;
                    return delayed ? new Promise(resolve => { window.finishRead = () => original.call(this).then(resolve); }) : original.call(this);
                };
            });
            await upload("delayed.czml", JSON.stringify(geometry));
            await panel.getByText("Loading overlay…", { exact: true }).waitFor();
            if (dispose) {
                await page.evaluate(() => window.bridge.dispose());
                assert.equal(await page.locator("canvas").count(), 0);
            } else await panel.getByRole("button", { name: "Clear overlay", exact: true }).click();
            await page.evaluate(async () => {
                await window.finishRead();
                await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
            });
            if (dispose) {
                await page.evaluate(() => window.remount());
                await page.getByText("ORNL landmark", { exact: false }).waitFor();
                await page.getByLabel("Load CZML", { exact: true }).click();
            }
            assert.equal(await panel.getByRole("status").count(), 0, "Late load must not resurrect a cleared or disposed overlay");
            assert.equal(await panel.getByRole("alert").count(), 0);
            assert.equal(await panel.getByLabel("Timeline", { exact: true }).count(), 0);
        }
        await upload("restored.czml", JSON.stringify(geometry));
        await panel.getByRole("status").filter({ hasText: "restored.czml · 2 entities" }).waitFor();
        const restored = panel.getByRole("status").filter({ hasText: "restored.czml · 2 entities" });
        await page.evaluate(state => window.bridge.update(state), projectState);
        await page.getByLabel("Map marker legend", { exact: true }).waitFor();
        await page.evaluate(state => window.bridge.update({ ...state, selected: state.markers[0].id }), projectState);
        assert.equal(await restored.count(), 1, "Project marker updates keep the overlay");
        await panel.getByRole("button", { name: "Clear overlay", exact: true }).click();
        assert.equal(await page.getByLabel("Map marker legend", { exact: true }).count(), 1, "Clearing the overlay keeps project markers");
        const cdp = await page.context().newCDPSession(page);
        const heap = async () => { await cdp.send("HeapProfiler.collectGarbage"); return (await cdp.send("Runtime.getHeapUsage")).usedSize; };
        const timed = async action => { const start = performance.now(); await action(); return Math.round(performance.now() - start); };
        // Animation-frame polling keeps Playwright's locator retry intervals out of the timings.
        const status = text => page.waitForFunction(text => [...document.querySelectorAll(".map-czml-panel [role=status]")].some(node => text === null ? true : node.textContent.includes(text)) === (text !== null), text, { polling: "raf" });
        const baselineHeap = await heap();
        const maximumLoadMs = await timed(async () => {
            await upload("maximum.czml", JSON.stringify(maximum));
            await status("maximum.czml · 999 entities");
        });
        const overlayHeap = await heap();
        const animatedLoadMs = await timed(async () => {
            await upload("animated.czml", JSON.stringify(geometry));
            await status("animated.czml · 2 entities");
        });
        const playMs = await timed(async () => {
            await panel.getByRole("button", { name: "Play", exact: true }).click();
            await page.waitForFunction(() => [...document.querySelectorAll(".map-czml-panel button")].some(node => node.textContent === "Pause"), null, { polling: "raf" });
        });
        // Clicked in the page: Playwright's click actionability checks would otherwise dominate this short action.
        const clearMs = await page.evaluate(() => new Promise(resolve => {
            const start = performance.now();
            [...document.querySelectorAll(".map-czml-panel button")].find(node => node.textContent === "Clear overlay").click();
            const poll = () => document.querySelector(".map-czml-panel [role=status]") ? requestAnimationFrame(poll) : resolve(Math.round(performance.now() - start));
            poll();
        }));
        const clearedHeap = await heap();
        await page.screenshot({ path: resolve(output, `cleared${prefix === "/" ? "-root" : "-acorn"}.png`) });
        await page.evaluate(() => window.bridge.dispose());
        assert.equal(await page.locator("canvas").count(), 0);
        const disposedHeap = await heap();
        assert.deepEqual(await page.evaluate(() => window.events), []);
        measurements.push({ prefix, maximumLoadMs, animatedLoadMs, playMs, clearMs, heapBytes: { baseline: baselineHeap, maximumOverlay: overlayHeap, cleared: clearedHeap, disposed: disposedHeap } });
        assert.deepEqual(errors, []);
        assert.deepEqual(external, []);
        await page.close();
        console.log(`CZML ${prefix}: 12 rejected replacements, maximum packet count, drop, static/animated replacement, pending Clear/disposal, remount and project-marker coexistence passed without external requests.`);
    }
    const result = {
        browser: browser.version(), host: { platform: platform(), release: release(), architecture: arch(), cpu: cpus()[0]?.model }, runs: measurements,
        limitations: "Single headless Chromium run per base path; timings run from the picker or button action until an animation-frame poll observes the resulting status, so they include Playwright's action round trip. JavaScript heap after explicit GC excludes GPU and browser-process memory.",
    };
    await writeFile(resolve(output, "measurements.json"), JSON.stringify(result, null, 2) + "\n");
    console.log(JSON.stringify(result, null, 2));
} finally {
    await browser.close();
    await new Promise(resolve => { server.close(resolve); server.closeAllConnections(); });
}
