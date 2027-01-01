// Browser smoke of the client and its example page.
//
//   cargo build --bin acorn && node crates/acorn-assistant/client/browser-smoke.mjs
//
// Serves example.html on loopback, starts the fixture service on another origin and drives the page in Chromium and WebKit
// (`ACORN_BROWSER_ENGINE` picks one; `ACORN_CHROMIUM_PATH` and `ACORN_WEBKIT_PATH` override the browser executables).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { connect as dial, createServer as listen } from 'node:net';
import { startAssistant } from '../../acorn-web/scripts/assistant-service.mjs';

const { chromium, webkit } = createRequire(new URL('../../acorn-web/package.json', import.meta.url))('playwright');
const ACCESS = 'client-smoke-access-bearer-0123456789';
const DOCUMENT = 'Corrosion slowed in sample A.\nSee 10.1234/abcd for the data.';
const files = { 'example.html': 'text/html', 'acorn-assistant.mjs': 'text/javascript' };
/** Origin of the service as each engine reaches it. */
const reached = {};
let service;
const server = createServer(async (request, response) => {
    const [, engine, file] = request.url.split('/');
    const type = files[file];
    // The policy that the developer guide describes: the page may connect to the service and nowhere else.
    const policy = `default-src 'none'; connect-src ${reached[engine]}; script-src 'self' 'unsafe-inline'; style-src 'unsafe-inline'`;
    response.writeHead(type ? 200 : 404, { 'content-type': type ?? 'text/plain', 'content-security-policy': policy, 'set-cookie': 'page=1; SameSite=Lax' });
    response.end(type ? await readFile(new URL(file, import.meta.url)) : '');
});
await new Promise(ready => server.listen(0, '127.0.0.1', ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const engines = Object.entries({ chromium: [chromium, process.env.ACORN_CHROMIUM_PATH], webkit: [webkit, process.env.ACORN_WEBKIT_PATH] });
const wanted = process.env.ACORN_BROWSER_ENGINE;

/** Passes connections on to the service and keeps what the browser sent, because an engine's own report of its headers can be wrong. */
const tap = async () => {
    const sent = [];
    const sockets = new Set();
    const proxy = listen(client => {
        const upstream = dial(Number(new URL(service.origin).port), '127.0.0.1');
        client.on('data', bytes => sent.push(bytes.toString('latin1')));
        for (const [from, to] of [[client, upstream], [upstream, client]]) {
            sockets.add(from);
            from.on('error', () => to.destroy()).on('close', () => to.destroy()).pipe(to);
        }
    });
    await new Promise(ready => proxy.listen(0, '127.0.0.1', ready));
    const stop = () => {
        proxy.close();
        sockets.forEach(socket => socket.destroy());
    };
    return { origin: `http://127.0.0.1:${proxy.address().port}`, sent, stop };
};
/** Checks the page in one engine. */
const check = async (engine, launcher, executablePath) => {
    const browser = await launcher.launch(executablePath ? { executablePath } : {});
    const wire = await tap();
    reached[engine] = wire.origin;
    try {
        const page = await browser.newPage();
        page.setDefaultTimeout(10_000);
        const errors = [];
        const requests = [];
        page.on('pageerror', error => errors.push(error.message));
        page.on('request', request => { if (!request.url().startsWith(origin)) requests.push(request); });
        const status = text => page.getByRole('status').filter({ hasText: text }).waitFor();
        const connect = async (profile, { access = ACCESS, to = wire.origin } = {}) => {
            await page.getByLabel('Service origin').fill(to);
            await page.getByLabel('Access bearer').fill(access);
            await page.getByLabel('Profile').fill(profile);
            await page.getByRole('button', { name: 'Connect' }).click();
        };
        const ask = async (message, { document = '', schema, task } = {}) => {
            await page.getByLabel('Document', { exact: true }).fill(document);
            if (schema !== undefined) await page.getByLabel('JSON Schema').fill(schema);
            if (task) await page.getByLabel('Task').selectOption(task);
            await page.getByLabel('Message', { exact: true }).fill(message);
            await page.getByRole('button', { name: 'Send' }).click();
        };
        const reply = page.getByRole('region', { name: 'Reply' });
        const shown = async text => {
            await status('Done.');
            assert.equal(await page.locator('#text').textContent(), text);
        };

        await page.route('**/acorn-assistant.mjs', route => route.abort());
        await page.goto(`${origin}/${engine}/example.html`);
        await status('has not loaded');
        await page.getByLabel('Access bearer').fill(ACCESS);
        await page.getByLabel('Access bearer').press('Enter');
        assert.ok(await page.getByRole('button', { name: 'Connect' }).isDisabled());
        assert.ok(!page.url().includes(ACCESS), 'A page without its script keeps the bearer out of the address');
        await page.unroute('**/acorn-assistant.mjs');
        await page.goto(`${origin}/${engine}/example.html`);
        assert.match(await page.locator('#command').textContent(), new RegExp(`--origin ${origin}$`));
        await connect('general', { access: 'x'.repeat(40) });
        await status('the access bearer is wrong');
        await connect('other');
        await status('no profile of that name');
        await connect('general', { to: 'http://127.0.0.1:1' });
        await status('not running');

        await connect('general');
        await status('Nothing was sent.');
        assert.match(await page.locator('#notice').textContent(), /^fixture-1: Deterministic test replies/);
        assert.equal(await page.getByLabel('Access bearer').inputValue(), '');
        assert.ok(await page.getByRole('button', { name: 'Send' }).isDisabled(), 'Sending waits for permission');
        assert.ok(!requests.some(request => request.url().endsWith('/v1/chat')));
        await page.getByLabel('Send my messages').check();
        await ask('Hello');
        await shown('Fixture general reply.');
        await ask('What does it say?', { document: DOCUMENT });
        await shown('Fixture general reply about 1 documents.');
        assert.equal(requests.at(-1).postDataJSON().turns.length, 2, 'The conversation goes along');
        await ask('Which sample?', { schema: JSON.stringify({ type: 'object', examples: [{ sample: 'A' }] }) });
        await shown('{\n  "sample": "A"\n}');
        await ask('Which sample?', { schema: '{"type": "integer", "examples": ["A"]}' });
        await status('does not fit the schema');
        await ask('Which sample?', { schema: '{' });
        await status('The schema is not JSON.');

        await ask('fixture:markup', { schema: '' });
        await status('Done.');
        assert.match(await page.locator('#text').textContent(), /^<img src="x" onerror=.*<b>Bold<\/b>$/);
        assert.equal(await reply.locator('img, b').count(), 0, 'A reply is shown as text');
        assert.equal(await page.title(), 'ACORN assistant example');

        await ask('fixture:slow');
        await page.getByRole('button', { name: 'Cancel' }).click();
        await status('Cancelled.');
        await ask('fixture:provider-error');
        await status('provider_failed');
        await ask('fixture:truncated');
        await status('cut off');
        await page.getByRole('button', { name: 'New conversation' }).click();
        await ask('Hello');
        await shown('Fixture general reply.');
        assert.deepEqual(requests.at(-1).postDataJSON().turns, []);
        await ask('fixture:timeout');
        await status('took too long');

        await connect('research');
        await status('Nothing was sent.');
        assert.ok(await page.getByRole('button', { name: 'Send' }).isDisabled(), 'A new session needs new permission');
        await page.getByLabel('Send my messages').check();
        for (const task of ['answer', 'summarize', 'gaps', 'claims', 'metadata']) {
            await ask('Read it.', { document: DOCUMENT, task });
            await status(['claims', 'metadata'].includes(task) ? '2 items without evidence were left out' : 'Done.');
            await shown(`Fixture ${task} reply.`);
            const quotes = await reply.locator('blockquote').allTextContents();
            assert.ok(quotes.length && quotes.every(quote => DOCUMENT.includes(quote)), task);
            assert.equal(await reply.getByRole('listitem').count(), { claims: 1, metadata: 2 }[task] ?? 0, task);
        }

        const headers = wire.sent.join('\n');
        const bearers = [...headers.matchAll(/^authorization: Bearer (\S+)/gim)].map(([, bearer]) => bearer);
        assert.ok(bearers.length > 15 && bearers.includes(ACCESS));
        assert.equal(headers.match(/^referer:.*/im)?.[0], undefined);
        // Playwright's Windows build of WebKit sends the cookies of a host with every fetch, whatever its `credentials` say.
        if (engine !== 'webkit' || process.platform !== 'win32') assert.equal(headers.match(/^cookie:.*/im)?.[0], undefined);
        const kept = await page.evaluate(async () => JSON.stringify([
            { ...localStorage }, { ...sessionStorage }, document.cookie, location.href, document.documentElement.outerHTML, history.state,
            await indexedDB.databases(), 'caches' in window ? await caches.keys() : [],
        ]));
        for (const bearer of bearers) assert.ok(!kept.includes(bearer), 'The page keeps no bearer');
        // The page's policy stops the attempt at another port before it is a request.
        assert.deepEqual([...new Set(requests.map(request => new URL(request.url()).origin))], [wire.origin]);
        assert.deepEqual(errors, []);
    } finally {
        await browser.close();
        wire.stop();
    }
};
try {
    const profiles = { general: { use: 'general', deadlineMs: 2000 }, research: { use: 'research' } };
    const limits = { accessRate: 100, sessionRate: 100 };
    service = await startAssistant({ access: ACCESS, assistant: { limits, origins: [origin], profiles, provider: { type: 'fixture' } } });
    const chosen = engines.filter(([name]) => !wanted || wanted === name);
    assert.ok(chosen.length, `Unknown browser engine ${wanted}`);
    await Promise.all(chosen.map(async ([name, [launcher, path]]) => {
        await check(name, launcher, path);
        console.log(`${name}: passed`);
    }));
} finally {
    await service?.stop();
    server.closeAllConnections();
    server.close();
}
