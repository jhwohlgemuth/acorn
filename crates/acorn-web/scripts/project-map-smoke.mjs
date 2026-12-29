import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { arch, cpus, platform, release } from 'node:os';
import { extname, resolve, sep } from 'node:path';
import { chromium, firefox, webkit } from 'playwright';

const root = resolve(process.argv[2] || 'target/dx/acorn-web/release/web/public');
const base = (process.argv[3] || '/acorn').replace(/\/$/, '');
const engines = (process.argv[4] || 'chromium,firefox,webkit').split(',');
// Headless Chromium renders WebGL in software, and every compositor commit then reads the globe canvas back (77 ms on the
// first frame), which a hardware GPU does not do. PROJECT_MAP_GPU=1 measures Chromium on the hardware GPU through ANGLE.
const gpu = process.env.PROJECT_MAP_GPU === '1';
// PROJECT_MAP_WEBKIT names a WebKit build when Playwright's own revision is not installed.
const webkitPath = process.env.PROJECT_MAP_WEBKIT;
const output = resolve('target/project-map-acceptance');
await mkdir(output, { recursive: true });
const ids = [];
for (const prefix of ['000', '001']) {
    const shard = JSON.parse(await readFile(`crates/acorn-web/assets/geospatial/ror-shards/${prefix}.json`));
    ids.push(...Object.keys(shard));
}
const selectedIds = ids.slice(0, 1201);
assert.equal(selectedIds.length, 1201);
// `0zz` has no shard, so this checksum-valid ROR stays unresolved; the server adds a coordinate-free record to the ORNL shard.
const unresolved = '0zzzzzz02';
const locationless = 'https://ror.org/01qzzzz63';
const types = { '.css': 'text/css', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.glb': 'model/gltf-binary' };
const requests = [];
let indexMode = 'ok';
const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, 'http://localhost').pathname;
    requests.push(pathname);
    const path = resolve(root, '.' + (base ? pathname.replace(new RegExp(`^${base}`), '') : pathname));
    assert.ok(path === root || path.startsWith(root + sep));
    if (pathname.endsWith('/ror-locations.json') && indexMode !== 'ok') {
        response.writeHead(indexMode === 'missing' ? 404 : 200, { 'Content-Type': 'application/json' }).end(indexMode === 'missing' ? '' : '{"shards":');
        return;
    }
    const bytes = await readFile(path).catch(() => null);
    const body = bytes && pathname.endsWith('/ror-shards/01q.json')
        ? Buffer.from(JSON.stringify({ ...JSON.parse(bytes), [locationless]: { name: 'Fixture organization without coordinates', locations: [] } }))
        : bytes;
    response.writeHead(body ? 200 : 404, { 'Content-Type': types[extname(path)] || 'text/html' });
    response.end(body || await readFile(resolve(root, 'index.html')));
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const origin = `http://127.0.0.1:${server.address().port}`;
const broadcast = (page, sender, payload) => page.evaluate(([sender, payload]) => {
    const channel = new BroadcastChannel('acorn.v1.message.workspace');
    channel.postMessage({ sender, payload });
    channel.close();
}, [sender, payload]);
const organization = value => ({ name: value, identifiers: [{ value, scheme: 'ROR' }] });
const project = (title, identifier, rors, valid = true) => ({ valid, value: { title, meta: { identifier, organizations: rors.map(organization) } } });
const workspace = validations => ({ files: Object.keys(validations).map(path => ({ path, content: '{}' })), selected: Object.keys(validations)[0], skipped: 0, validations });
const results = [];
async function run(name, engine) {
    const args = gpu && name === 'chromium' ? ['--use-angle=d3d11', '--ignore-gpu-blocklist', '--enable-gpu'] : [];
    const executablePath = name === 'webkit' && webkitPath ? webkitPath : undefined;
    const browser = await engine.launch({ headless: true, args, executablePath }).catch(error => ({ error }));
    if (browser.error) { results.push({ engine: name, skipped: browser.error.message.split('\n')[0] }); return; }
    try {
        const external = [], errors = [];
        const watch = page => {
            page.on('request', request => { if (request.url().startsWith('http') && !request.url().startsWith(origin + '/')) external.push(request.url()); });
            page.on('pageerror', error => errors.push(error.message));
        };
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        watch(page);
        // The table adds rows over a few frames after a page change, so wait for the complete page.
        const rows = count => page.waitForFunction(count => document.querySelectorAll('.organization-table tbody tr').length === count, count, { polling: 'raf', timeout: 60000 });
        await page.addInitScript(() => {
            window.longTasks = [];
            if (PerformanceObserver.supportedEntryTypes?.includes('longtask')) new PerformanceObserver(list => window.longTasks.push(...list.getEntries().map(entry => entry.duration))).observe({ type: 'longtask' });
        });
        const longTasks = name === 'chromium';
        // Each step records its elapsed time and, where the engine reports long tasks, its longest main-thread task.
        const timed = async action => {
            await page.evaluate(() => { window.longTasks = []; });
            const start = performance.now();
            await action();
            const elapsed = Math.round(performance.now() - start);
            const longest = await page.evaluate(() => Math.round(Math.max(0, ...window.longTasks)));
            return { ms: elapsed, longestTaskMs: longTasks ? longest : null };
        };
        const cdp = name === 'chromium' ? await page.context().newCDPSession(page) : null;
        const heap = async () => { if (!cdp) return null; await cdp.send('HeapProfiler.collectGarbage'); return (await cdp.send('Runtime.getHeapUsage')).usedSize; };
        const retry = page.getByRole('button', { name: 'Retry local index', exact: true });
        indexMode = 'missing';
        await page.goto(`${origin}${base}/geospatial`);
        await page.locator('#geospatial-map').waitFor({ state: 'attached' });
        await page.getByRole('alert').filter({ hasText: 'bundled ROR location index could not load' }).waitFor({ timeout: 60000 });
        indexMode = 'corrupt';
        await retry.click();
        await page.getByRole('alert').filter({ hasText: 'bundled ROR location index could not load' }).waitFor();
        indexMode = 'ok';
        await retry.click();
        await page.getByText('Local NASA Black Marble imagery', { exact: false }).waitFor({ timeout: 60000 });
        assert.equal(await retry.count(), 0, 'A successful retry removes the failure');
        const globe = await page.locator('#geospatial-map canvas').count() > 0;
        const baselineHeap = await heap();
        const pages = page.getByRole('group', { name: 'Organization map pages' });
        const firstPageMs = await timed(async () => {
            await broadcast(page, 'drn03-large', workspace({ 'project.json': project('Large project', 'large-project', selectedIds) }));
            await pages.getByText('Showing 1–1000 of 1201 matching organizations', { exact: false }).waitFor({ timeout: 60000 });
            await rows(1000);
        });
        await page.getByText('1 projects · 1201 organizations · 0 unresolved · 0 without coordinates', { exact: false }).waitFor();
        const firstPageHeap = await heap();
        // Selecting on the full 1,000-row page is the costliest selection; the second page has only 201 rows.
        const firstRow = page.locator('.organization-table tbody tr').nth(3).locator('td button').first();
        const firstRowName = await firstRow.innerText();
        const fullPageSelectionMs = await timed(async () => {
            await firstRow.click();
            await page.locator('.map-focus').getByText(firstRowName, { exact: true }).waitFor();
            await page.locator('#details-drawer').waitFor();
        });
        await page.keyboard.press('Escape');
        await page.locator('#details-drawer').waitFor({ state: 'hidden' });
        const nextPageMs = await timed(async () => {
            await pages.getByRole('button', { name: 'Next organizations' }).click();
            await pages.getByText('Showing 1001–1201 of 1201 matching organizations', { exact: false }).waitFor();
            await rows(201);
        });
        assert.equal(await pages.getByRole('button', { name: 'Next organizations' }).isDisabled(), true);
        assert.equal(await pages.getByRole('button', { name: 'Previous organizations' }).isDisabled(), false);
        const secondPageHeap = await heap();
        const secondRow = page.locator('.organization-table tbody tr').first();
        const rowName = await secondRow.locator('td button').first().innerText();
        const secondPageId = await secondRow.locator('td a').first().innerText();
        const selectionMs = await timed(async () => {
            await secondRow.locator('td button').first().click();
            await page.locator('.map-focus').getByText(rowName, { exact: true }).waitFor();
        });
        assert.equal(await secondRow.locator('td button').first().getAttribute('aria-pressed'), 'true');
        await page.keyboard.press('Escape');
        await page.locator('#details-drawer').waitFor({ state: 'hidden' });
        const previousPageMs = await timed(async () => {
            await pages.getByRole('button', { name: 'Previous organizations' }).click();
            await pages.getByText('Showing 1–1000 of 1201 matching organizations', { exact: false }).waitFor();
            await rows(1000);
        });
        await page.locator('nav a[title="Inspect identifier"]').click();
        await page.locator('#content-editor').fill(secondPageId);
        await page.getByRole('button', { name: 'Inspect identifier', exact: true }).click();
        await page.getByRole('button', { name: 'View on map', exact: true }).click();
        await pages.getByText('Showing 1001–1201 of 1201 matching organizations', { exact: false }).waitFor();
        await rows(201);
        await page.getByRole('button', { name: 'Clear added locations' }).click();
        assert.ok(requests.some(path => path.endsWith('/ror-shards/000.json')));
        assert.ok(requests.some(path => path.endsWith('/ror-shards/001.json')));
        const replacementMs = await timed(async () => {
            await broadcast(page, 'drn03-replacement', workspace({
                'alpha.json': project('Alpha', 'project-alpha', ['01qz5mb56', 'https://ror.org/01qz5mb56', 'http://ror.org/01qz5mb56', '04aj4c181', unresolved, locationless]),
                'beta.json': project('Beta', 'project-beta', ['01qz5mb56']),
                'invalid.json': project('Invalid', 'invalid-project', ['04aj4c181'], false),
            }));
            const summary = '2 projects · 4 organizations · 1 unresolved · 1 without coordinates';
            await page.getByText(summary, { exact: false }).waitFor({ timeout: 60000 }).catch(async error => {
                throw new Error(`Expected "${summary}"; saw "${await page.getByText(/ projects · /).first().innerText()}"`, { cause: error });
            });
        });
        assert.equal(await pages.count(), 0, 'Small result sets need no map pages');
        await rows(4);
        const body = page.locator('.organization-table tbody');
        assert.match(await body.innerText(), /Oak Ridge National Laboratory/);
        assert.match(await body.innerText(), /Not in local registry/);
        assert.match(await body.innerText(), /No coordinates/);
        const replacementHeap = await heap();
        await page.locator('.options select').first().selectOption('project-beta');
        await rows(1);
        assert.match(await body.innerText(), /Oak Ridge National Laboratory/);
        await page.locator('.options select').first().selectOption('project-alpha');
        await rows(4);
        const restorationMs = await timed(async () => {
            await broadcast(page, 'drn03-restored', workspace({ 'project.json': project('Large project', 'large-project', selectedIds) }));
            await pages.getByText('Showing 1–1000 of 1201 matching organizations', { exact: false }).waitFor({ timeout: 60000 });
            await rows(1000);
        });
        await page.screenshot({ path: resolve(output, `${name}-restored.png`) });
        // Cesium's own error panel never shows; a globe that cannot start leaves the app's message and the table (DRN-17).
        assert.equal(await page.locator('.cesium-widget-errorPanel').count(), 0, 'Cesium error panel shown');
        const started = await page.locator('#geospatial-map canvas').count() > 0 && await page.locator('#geospatial-map').isVisible();
        if (!started) await page.getByText('The map is unavailable', { exact: false }).waitFor({ timeout: 10000 });
        const fallback = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        watch(fallback);
        await fallback.addInitScript(() => {
            const original = HTMLCanvasElement.prototype.getContext;
            HTMLCanvasElement.prototype.getContext = function (kind, ...args) { return /webgl/.test(kind) ? null : original.call(this, kind, ...args); };
        });
        await fallback.goto(`${origin}${base}/geospatial`);
        await fallback.getByText('WebGL 2 is disabled', { exact: false }).waitFor({ timeout: 60000 });
        await broadcast(fallback, 'drn03-fallback', workspace({ 'beta.json': project('Beta', 'project-beta', ['01qz5mb56']) }));
        await fallback.locator('.organization-table tbody tr').filter({ hasText: 'Oak Ridge National Laboratory' }).waitFor({ timeout: 60000 });
        assert.equal(await fallback.locator('#geospatial-map canvas').count(), 0);
        await fallback.close();
        assert.deepEqual(external, []);
        assert.deepEqual(errors, []);
        results.push({
            engine: name, version: browser.version(), globe, firstPageMs, fullPageSelectionMs, nextPageMs, selectionMs, previousPageMs, replacementMs, restorationMs,
            heapBytes: cdp ? { baseline: baselineHeap, firstPage: firstPageHeap, secondPage: secondPageHeap, replacement: replacementHeap } : null,
        });
    } finally {
        indexMode = 'ok';
        await browser.close();
    }
}
try {
    for (const name of engines) await run(name, { chromium, firefox, webkit }[name]);
    const result = {
        base: base || '/', chromiumGpu: gpu ? 'hardware (ANGLE D3D11)' : 'software (headless default)', host: { platform: platform(), release: release(), architecture: arch(), cpu: cpus()[0]?.model }, runs: results,
        limitations: 'Single headless run per engine of the built release. Long tasks are Chromium-only (null elsewhere); 0 means no task over 50 ms. Timings run from the action until Playwright observes the resulting table status, so they include workspace projection, the worker and Playwright polling. JavaScript heap after explicit GC is Chromium-only and excludes GPU and browser-process memory.',
    };
    await writeFile(resolve(output, `measurements${base.replace(/\//g, '-') || '-root'}${gpu ? '-gpu' : ''}.json`), JSON.stringify(result, null, 2) + '\n');
    console.log(JSON.stringify(result, null, 2));
    assert.ok(results.some(run => !run.skipped), 'At least one engine must run');
} finally {
    await new Promise(done => { server.close(done); server.closeAllConnections(); });
}
