// Oakley's chat in a tab of its own.
//
//   node crates/acorn-web/scripts/oakley-window-smoke.mjs <public-dir> [base-path]
//
// Serves a release bundle under its base path and starts the assistant service with its fixture provider. In Chromium and
// WebKit (`ACORN_BROWSER_ENGINE` picks one) it moves the chat to its own tab and back, and checks that the conversation goes
// along, that what Oakley does happens in ACORN's tab, and that the chat's tab gets no token.
// The service is `acorn serve assistant` from the debug build; see assistant-service.mjs.
import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, resolve, sep } from 'node:path';
import { chromium, webkit } from 'playwright';
import { startAssistant } from './assistant-service.mjs';

const root = resolve(process.argv[2] || 'target/dx/acorn-web/release/web/public');
const prefix = `/${(process.argv[3] ?? '').replace(/^\/+|\/+$/g, '')}`.replace(/\/$/, '');
const output = resolve('target/oakley-window');
const types = { '.css': 'text/css', '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.wasm': 'application/wasm' };
const server = createServer(async (request, response) => {
    const path = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
    const file = resolve(root, '.' + (path.startsWith(`${prefix}/`) ? path.slice(prefix.length) : path));
    const bytes = file.startsWith(root + sep) ? await readFile(file).catch(() => null) : null;
    response.writeHead(200, { 'Content-Type': bytes ? types[extname(file)] || 'application/octet-stream' : 'text/html' });
    response.end(bytes || await readFile(resolve(root, 'index.html')));
});
await mkdir(output, { recursive: true });
await new Promise(ready => server.listen(0, '127.0.0.1', ready));
const origin = `http://127.0.0.1:${server.address().port}`;
const ACCESS = 'oakley-window-access-bearer-0123456789';
const service = await startAssistant({
    access: ACCESS,
    assistant: { origins: [origin], provider: { type: 'fixture' }, limits: { deadlineMs: 7000, sessionRate: 500 } },
}).catch(error => { server.close(); throw error; });
const PROJECT = 'acorn-sample/amaterasu-mirror-garden/index.json';

async function run(engine, launcher) {
    const browser = await launcher.launch();
    const checks = [];
    const check = name => checks.push(name);
    const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
    const errors = [];
    const requests = { chat: 0, main: 0 };
    let opened = null;
    try {
        await context.addInitScript(() => localStorage.setItem('acorn.v1.state.oakley.hidden', 'false'));
        // Everything that reaches the chat's tab, to look for tokens in it.
        await context.addInitScript(() => {
            window.received = [];
            window.addEventListener('message', ({ data }) => window.received.push(JSON.stringify(data)));
        });
        const page = await context.newPage();
        opened = page;
        let tokens = [];
        const watch = (target, name) => {
            target.on('pageerror', error => errors.push(`${name}: ${error.message}`));
            target.on('request', request => { if (request.url().startsWith(service.origin) && request.method() === 'POST') requests[name] += 1; });
        };
        watch(page, 'main');
        page.on('response', async response => {
            if (response.url() === `${service.origin}/v1/sessions`) tokens = Object.values(await response.json().catch(() => ({}))).filter(value => typeof value === 'string' && value.length > 30);
        });
        await page.goto(`${origin}${prefix}/home`);
        const launch = page.locator('#oakley-launcher');
        const docked = page.getByRole('region', { name: 'Oakley metadata chat' });
        await page.getByRole('button', { name: 'Try Sample Data' }).click();
        await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        await page.locator('nav a[title="Settings"]').click();
        const settings = page.locator('#assistant-settings');
        if (!(await settings.evaluate(element => element.open))) await settings.locator(':scope > summary').click();
        await settings.getByLabel('Oakley service origin').fill(service.origin);
        await settings.getByLabel('Oakley access bearer').fill(ACCESS);
        await settings.getByRole('button', { name: 'Connect', exact: true }).click();
        await settings.getByText(/^Connected · /).waitFor();
        await launch.click();
        await docked.getByRole('button', { name: 'Allow', exact: true }).click();
        await page.locator('#oakley-message').fill('fixture:general Before the move');
        await page.locator('#oakley-message').press('Control+Enter');
        await docked.getByText('Fixture general reply.').waitFor();
        await page.locator('#oakley-message').fill('half a question');

        const move = async () => {
            const [popup] = await Promise.all([page.waitForEvent('popup'), docked.getByRole('button', { name: 'Open chat in new tab', exact: true }).click()]);
            watch(popup, 'chat');
            await popup.getByRole('region', { name: 'Oakley metadata chat' }).waitFor({ timeout: 30_000 });
            return popup;
        };
        let chat = await move();
        const turns = () => chat.getByRole('log').locator('.oakley-turn');
        await page.waitForFunction(() => document.querySelector('.oakley-dock').dataset.open === 'false');
        assert.equal(await docked.count(), 0, 'The chat is in one place');
        assert.equal(await turns().count(), 2, 'The conversation goes along');
        assert.equal(await chat.locator('#oakley-message').inputValue(), 'half a question', 'What was typed goes along');
        assert.equal(await chat.getByRole('navigation').count() + await chat.locator('.oakley-dock').count(), 0, 'The tab shows only the chat');
        assert.match(await chat.title(), /^Oakley · /);
        assert.equal(await chat.getByRole('button', { name: 'Close Oakley chat' }).count(), 0);
        assert.match(await launch.getAttribute('title'), /The chat is open in another tab\.$/);
        check('moves-with-its-conversation');

        for (const [width, height] of [[1440, 900], [390, 844]]) {
            await chat.setViewportSize({ width, height });
            const fit = await chat.evaluate(() => {
                const box = document.querySelector('#oakley-chat').getBoundingClientRect();
                const body = document.querySelector('#oakley-conversation');
                return { full: Math.abs(box.height - innerHeight) <= 1 && Math.abs(box.width - document.documentElement.clientWidth) <= 1, overflows: document.documentElement.scrollWidth > innerWidth || body.scrollWidth > body.clientWidth + 1 };
            });
            assert.deepEqual(fit, { full: true, overflows: false }, `The chat fills a ${width} x ${height} tab`);
            for (const theme of ['dark', 'light', 'uswds', 'grid', 'retro']) {
                // The chat's tab follows the theme of ACORN's tab.
                await page.evaluate(theme => window.acornChrome.theme.choose(theme), theme);
                await chat.locator(`.workspace[data-theme=${theme}]`).waitFor();
                await chat.evaluate(() => Promise.all(document.getAnimations().filter(({ effect }) => Number.isFinite(effect.getComputedTiming().endTime)).map(({ finished }) => finished.catch(() => {}))));
                await chat.screenshot({ path: resolve(output, `${engine}-${theme}-${width}.png`) });
            }
        }
        await chat.setViewportSize({ width: 1440, height: 900 });
        check('fills-its-tab-in-every-theme');

        // What Oakley does happens in ACORN's tab, which also sends the requests.
        const ask = async text => {
            const before = await turns().count();
            await chat.locator('#oakley-message').fill(text);
            await chat.locator('#oakley-message').press('Control+Enter');
            await turns().nth(before + 1).waitFor({ timeout: 15_000 });
            await page.waitForFunction(() => !['thinking', 'working'].includes(document.querySelector('.oakley-dock').dataset.oakleyState));
        };
        await ask(`fixture:actions ${JSON.stringify([{ name: 'open_page', input: { page: 'graph' } }])}`);
        await page.waitForURL(/\/graph/);
        assert.equal(await chat.locator('#oakley-message').inputValue(), '', 'A sent message leaves the composer');
        assert.equal(requests.chat, 0, "The chat's tab sends nothing to the service");
        check('works-in-the-acorn-tab');

        // The dashboard shows no dock, and the chat's tab stays open and keeps working.
        const steps = chat.locator('.oakley-step');
        const visit = async (target, address) => {
            const before = await steps.count();
            await chat.locator('#oakley-message').fill(`fixture:actions ${JSON.stringify([{ name: 'open_page', input: { page: target } }])}`);
            await chat.locator('#oakley-message').press('Control+Enter');
            await page.waitForURL(address);
            await steps.nth(before).waitFor();
            await chat.getByRole('button', { name: 'Cancel', exact: true, disabled: true }).waitFor();
        };
        await visit('dashboard', /\/dashboard/);
        assert.equal(await page.locator('.oakley-dock').count(), 0);
        await visit('graph', /\/graph/);
        await launch.waitFor();
        check('stays-over-the-dashboard');

        // An action that waits for an OK can be answered in the chat's tab.
        await chat.locator('#oakley-message').fill(`fixture:actions ${JSON.stringify([{ name: 'delete_file', input: { path: PROJECT } }])}`);
        await chat.getByRole('button', { name: 'Send', exact: true }).click();
        const question = chat.getByRole('group', { name: 'Oakley asks before it goes on' });
        await question.getByRole('button', { name: 'Decline', exact: true }).click();
        await question.waitFor({ state: 'detached' });
        await chat.locator('.oakley-step').nth(3).waitFor();
        check('answers-questions');

        // An edit appears in both tabs, and saving it in the chat's tab changes the workspace in ACORN's.
        const change = chat.getByRole('region', { name: `Change to ${PROJECT}` });
        await ask(`fixture:actions ${JSON.stringify([{ name: 'edit_file', input: { path: PROJECT, edits: [{ expected: '"title": "Amaterasu Mirror Garden: Light Field Atlas"', replacement: '"title": "Moved Garden"' }] } }])}`);
        await change.getByText('Not saved yet.').waitFor();
        await change.getByRole('button', { name: /^Save/ }).click();
        await change.getByText('Saved.').waitFor();
        await page.locator('nav a[title="Portfolio"]').click();
        await page.getByText('Moved Garden').first().waitFor();
        check('saves-an-edit-for-both-tabs');

        assert.ok(tokens.length > 0, 'The service gave a session token');
        const received = (await chat.evaluate(() => window.received)).join('\n');
        assert.ok(received.includes('Fixture general reply.'), 'The tab gets the conversation');
        for (const token of [ACCESS, ...tokens]) assert.ok(!received.includes(token), 'The tab gets no token');
        check('keeps-tokens-in-the-acorn-tab');

        // Reloading the tab keeps the chat, and another site's messages do nothing.
        const count = await turns().count();
        await chat.locator('#oakley-message').fill('kept over a reload');
        await chat.reload();
        await chat.getByRole('region', { name: 'Oakley metadata chat' }).waitFor({ timeout: 30_000 });
        assert.equal(await turns().count(), count);
        assert.equal(await chat.locator('#oakley-message').inputValue(), 'kept over a reload');
        await page.evaluate(() => window.postMessage({ message: { type: 'start_over' }, type: 'acorn-oakley' }, location.origin));
        await page.waitForTimeout(200);
        assert.equal(await turns().count(), count, "Only the chat's tab can give orders");
        check('survives-a-reload');

        // Back beside the workspace, by its button and by closing the tab.
        await Promise.all([chat.waitForEvent('close'), chat.getByRole('button', { name: 'Move chat back to ACORN', exact: true }).click()]);
        await docked.waitFor();
        assert.equal(await docked.getByRole('log').locator('.oakley-turn').count(), count);
        assert.equal(await page.locator('#oakley-message').inputValue(), 'kept over a reload');
        chat = await move();
        await chat.locator('#oakley-message').fill('typed in the tab');
        await Promise.all([chat.waitForEvent('close'), chat.evaluate(() => window.close())]);
        await page.getByRole('button', { name: 'Chat with Oakley', exact: true }).click();
        await docked.waitFor();
        assert.equal(await page.locator('#oakley-message').inputValue(), 'typed in the tab', 'Closing the tab keeps what was typed');
        // A message sent right before the tab closes still goes out.
        chat = await move();
        await chat.locator('#oakley-message').fill('fixture:general Sent at the last moment');
        await chat.getByRole('button', { name: 'Send', exact: true, disabled: false }).waitFor();
        await Promise.all([chat.waitForEvent('close'), chat.evaluate(() => { [...document.querySelectorAll('.oakley-chat-composer button')].find(button => button.textContent === 'Send').click(); window.close(); })]);
        await page.getByText('Sent at the last moment').waitFor({ state: 'attached' });
        await page.getByRole('button', { name: 'Chat with Oakley', exact: true }).click();
        await docked.getByText('Fixture general reply.').nth(1).waitFor();
        check('moves-back');

        // Hiding Oakley closes the tab, and what was typed there is back with Oakley.
        chat = await move();
        await chat.locator('#oakley-message').fill('typed before hiding');
        await page.locator('nav a[title="Settings"]').click();
        const visibility = value => page.getByRole('group', { name: 'Show Oakley', exact: true }).getByRole('button', { name: value, exact: true });
        await Promise.all([chat.waitForEvent('close'), visibility('OFF').click()]);
        await visibility('ON').click();
        await page.getByRole('button', { name: 'Chat with Oakley', exact: true }).click();
        assert.equal(await page.locator('#oakley-message').inputValue(), 'typed before hiding');
        check('closes-when-oakley-is-hidden');

        // Without ACORN's tab, the chat's tab goes too, and its address alone explains what to do.
        chat = await move();
        await Promise.all([chat.waitForEvent('close'), page.reload()]);
        const alone = await context.newPage();
        await alone.goto(`${origin}${prefix}/?acorn-oakley=chat`);
        await alone.getByText("Oakley's chat is not here").waitFor({ timeout: 30_000 });
        await alone.screenshot({ path: resolve(output, `${engine}-alone.png`) });
        await alone.getByRole('button', { name: 'Open ACORN here' }).click();
        await alone.getByRole('navigation', { name: 'Primary' }).waitFor({ timeout: 30_000 });
        check('explains-itself-alone');

        // A browser that blocks the tab leaves the chat where it is.
        await page.evaluate(() => { const { open } = window; window.open = () => null; window.allowPopups = () => { window.open = open; }; });
        await page.getByRole('button', { name: 'Chat with Oakley', exact: true }).click();
        await docked.getByRole('button', { name: 'Open chat in new tab', exact: true }).click();
        await docked.getByText(/did not open the chat/).waitFor();
        await page.evaluate(() => window.allowPopups());
        chat = await move();
        await docked.waitFor({ state: 'detached' });
        assert.equal(await chat.getByText(/did not open the chat/).count(), 0, 'The refusal is forgotten once the tab opens');
        check('stays-when-blocked');
        assert.deepEqual(errors, []);
        return checks;
    } catch (error) {
        console.error(`${engine} passed ${checks.join(', ')}`);
        await Promise.all(context.pages().map((open, index) => open.screenshot({ path: resolve(output, `${engine}-failure-${index}.png`) }).catch(() => {})));
        console.error(errors, opened?.url());
        throw error;
    } finally {
        await browser.close();
    }
}
try {
    const engines = [['chromium', chromium], ['webkit', webkit]].filter(([engine]) => !process.env.ACORN_BROWSER_ENGINE || process.env.ACORN_BROWSER_ENGINE === engine);
    const results = await Promise.allSettled(engines.map(([engine, launcher]) => run(engine, launcher)));
    for (const [index, result] of results.entries()) {
        if (result.status === 'fulfilled') console.log(`${engines[index][0]}: ${result.value.length} checks passed: ${result.value.join(', ')}`);
        else console.error(engines[index][0], result.reason);
    }
    assert.ok(results.every(result => result.status === 'fulfilled'), 'Oakley window smoke failed');
} finally {
    server.close();
    await service.stop();
}
