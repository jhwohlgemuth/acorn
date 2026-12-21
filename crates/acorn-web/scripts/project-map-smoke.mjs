import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, resolve, sep } from 'node:path';
import { chromium } from 'playwright';

const root = resolve('target/dx/acorn-web/release/web/public');
const ids = [];
for (const prefix of ['000', '001']) {
    const shard = JSON.parse(await readFile(`crates/acorn-web/assets/geospatial/ror-shards/${prefix}.json`));
    ids.push(...Object.keys(shard));
}
const selectedIds = ids.slice(0, 1201);
assert.equal(selectedIds.length, 1201);
const types = { '.css': 'text/css', '.js': 'text/javascript', '.json': 'application/json', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.png': 'image/png', '.jpg': 'image/jpeg', '.glb': 'model/gltf-binary' };
const requests = [];
const server = createServer(async (request, response) => {
    const pathname = new URL(request.url, 'http://localhost').pathname;
    requests.push(pathname);
    const path = resolve(root, '.' + pathname.replace(/^\/acorn/, ''));
    assert.ok(path === root || path.startsWith(root + sep));
    const bytes = await readFile(path).catch(() => null);
    response.writeHead(bytes ? 200 : 404, { 'Content-Type': types[extname(path)] || 'text/html' });
    response.end(bytes || await readFile(resolve(root, 'index.html')));
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const browser = await chromium.launch({ headless: true });
try {
    const page = await browser.newPage();
    const external = [];
    page.on('request', request => {
        if (request.url().startsWith('http') && !request.url().startsWith(`http://127.0.0.1:${server.address().port}/`)) external.push(request.url());
    });
    await page.goto(`http://127.0.0.1:${server.address().port}/acorn/geospatial`);
    await page.locator('#geospatial-map').waitFor();
    await page.evaluate(ids => {
        const channel = new BroadcastChannel('acorn.workspace.live.v1');
        channel.postMessage({ sender: 'drn01-smoke', payload: {
            files: [{ path: 'project.json', content: '{}' }], selected: 'project.json', skipped: 0,
            validations: { 'project.json': { valid: true, value: { title: 'Large project', meta: { identifier: 'large-project', ror: ids } } } },
        } });
        channel.close();
    }, selectedIds);
    const pages = page.getByRole('group', { name: 'Organization map pages' });
    await pages.getByText('Showing 1–1000 of 1201 matching organizations', { exact: false }).waitFor({ timeout: 60000 });
    assert.equal(await page.locator('.organization-table tbody tr').count(), 1000);
    await pages.getByRole('button', { name: 'Next organizations' }).click();
    await pages.getByText('Showing 1001–1201 of 1201 matching organizations', { exact: false }).waitFor();
    assert.equal(await page.locator('.organization-table tbody tr').count(), 201);
    assert.equal(await pages.getByRole('button', { name: 'Next organizations' }).isDisabled(), true);
    assert.equal(await pages.getByRole('button', { name: 'Previous organizations' }).isDisabled(), false);
    const secondRow = page.locator('.organization-table tbody tr').first();
    const name = await secondRow.locator('td button').first().innerText();
    const secondPageId = await secondRow.locator('td a').first().innerText();
    await secondRow.locator('td button').first().click();
    await page.locator('.map-focus').getByText(name, { exact: true }).waitFor();
    await page.keyboard.press('Escape');
    await page.locator('#details-drawer').waitFor({ state: 'hidden' });
    await pages.getByRole('button', { name: 'Previous organizations' }).click();
    assert.equal(await page.locator('.organization-table tbody tr').count(), 1000);
    await page.locator('nav a[title="Inspect identifier"]').click();
    await page.locator('#content-editor').fill(secondPageId);
    await page.getByRole('button', { name: 'Inspect identifier', exact: true }).click();
    await page.getByRole('button', { name: 'View on map', exact: true }).click();
    await pages.getByText('Showing 1001–1201 of 1201 matching organizations', { exact: false }).waitFor();
    assert.equal(await page.locator('.organization-table tbody tr').count(), 201);
    await page.getByRole('button', { name: 'Clear added locations' }).click();
    assert.ok(requests.some(path => path.endsWith('/ror-shards/000.json')));
    assert.ok(requests.some(path => path.endsWith('/ror-shards/001.json')));
    await page.evaluate(() => {
        const channel = new BroadcastChannel('acorn.workspace.live.v1');
        channel.postMessage({ sender: 'drn01-replacement', payload: {
            files: ['alpha.json', 'beta.json', 'invalid.json'].map(path => ({ path, content: '{}' })),
            selected: 'alpha.json', skipped: 0,
            validations: {
                'alpha.json': { valid: true, value: { title: 'Alpha', meta: { identifier: 'project-alpha', ror: ['01qz5mb56', 'https://ror.org/01qz5mb56', 'http://ror.org/01qz5mb56', '04aj4c181'] } } },
                'beta.json': { valid: true, value: { title: 'Beta', meta: { identifier: 'project-beta', ror: ['01qz5mb56'] } } },
                'invalid.json': { valid: false, value: { title: 'Invalid', meta: { identifier: 'invalid-project', ror: ['04aj4c181'] } } },
            },
        } });
        channel.close();
    });
    await page.locator('.organization-table tbody tr').filter({ hasText: 'Oak Ridge National Laboratory' }).waitFor();
    assert.equal(await page.locator('.organization-table tbody tr').count(), 2);
    await page.locator('.options select').first().selectOption('project-beta');
    assert.equal(await page.locator('.organization-table tbody tr').count(), 1);
    assert.match(await page.locator('.organization-table tbody').innerText(), /Oak Ridge National Laboratory/);
    await page.locator('.options select').first().selectOption('project-alpha');
    assert.equal(await page.locator('.organization-table tbody tr').count(), 2);
    assert.deepEqual(external, []);
    console.log(JSON.stringify({ pages: 2, first: 1000, second: 201, sharedProjects: 2, shardRequests: requests.filter(path => path.includes('ror-shards/')) }));
} finally {
    await browser.close();
    await new Promise(done => server.close(done));
}
