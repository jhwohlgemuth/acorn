import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, resolve, sep } from 'node:path';
import { chromium, webkit } from 'playwright';

const root = resolve(process.argv[2] || 'target/dx/acorn-web/release/web/public');
const output = resolve('target/oakley-browser-review');
const types = { '.css': 'text/css', '.html': 'text/html', '.js': 'text/javascript', '.json': 'application/json', '.svg': 'image/svg+xml', '.wasm': 'application/wasm' };
const server = createServer(async (request, response) => {
    const file = resolve(root, '.' + new URL(request.url, 'http://localhost').pathname);
    if (file === root || file.startsWith(root + sep)) {
        const bytes = await readFile(file).catch(() => null);
        response.writeHead(200, { 'Content-Type': bytes ? types[extname(file)] || 'application/octet-stream' : 'text/html' });
        response.end(bytes || await readFile(resolve(root, 'index.html')));
    } else response.writeHead(403).end();
});
await mkdir(output, { recursive: true });
await new Promise(ready => server.listen(0, '127.0.0.1', ready));
try {
    for (const [engine, launcher] of [['chromium', chromium], ['webkit', webkit]].filter(([engine]) => !process.env.ACORN_BROWSER_ENGINE || process.env.ACORN_BROWSER_ENGINE === engine)) {
        const browser = await launcher.launch();
        try {
            const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
            const errors = [];
            const external = [];
            const origin = `http://127.0.0.1:${server.address().port}`;
            page.on('pageerror', error => errors.push(error.message));
            page.on('request', request => { if (/^https?:/.test(request.url()) && !request.url().startsWith(origin)) external.push(request.url()); });
            await page.addInitScript(() => {
                localStorage.setItem('acorn-oakley-hidden', 'false');
                window.nativeCalls = [];
                window.__TAURI__ = { core: { invoke: (name) => { window.nativeCalls.push(name); throw new Error('Native call from browser'); } } };
            });
            await page.goto(origin + '/home');
            const launch = page.getByRole('button', { name: 'Chat with Oakley', exact: true });
            const panel = page.getByRole('region', { name: 'Oakley metadata chat' });
            await launch.click();
            await page.waitForFunction(() => document.activeElement?.id === 'oakley-message');
            const settings = panel.locator('#oakley-settings');
            assert.equal(await settings.evaluate(element => element.open), false, 'Settings start collapsed');
            assert.equal(await panel.getByRole('button', { name: 'Send', exact: true }).isVisible(), true);
            const notice = panel.getByRole('note', { name: 'Desktop required' });
            await notice.getByText('Chat requires ACORN Desktop', { exact: true }).waitFor();
            const beforeSettings = await page.locator('#oakley-message').boundingBox();
            const chatUrl = page.url();
            await notice.getByRole('link', { name: 'See settings', exact: true }).focus();
            await page.keyboard.press('Enter');
            await page.waitForFunction(() => document.querySelector('#oakley-settings').open && document.activeElement === document.querySelector('#oakley-settings > summary'));
            assert.equal(page.url(), chatUrl, 'See settings opens the chat disclosure without navigating');
            assert.deepEqual(await page.locator('#oakley-message').boundingBox(), beforeSettings, 'Opening settings from the notice keeps the input in place');
            assert.equal(await panel.getByRole('button', { name: 'Validate selected research activity' }).count(), 0);
            await panel.getByText(/Browser · Context review/).waitFor();
            assert.equal(await panel.getByRole('group', { name: 'Oakley connection' }).getByRole('button', { name: 'Local', exact: true }).getAttribute('aria-pressed'), 'true');
            for (const name of ['Agent', 'Endpoint']) assert.equal(await panel.getByRole('group', { name: 'Oakley connection' }).getByRole('button', { name, exact: true }).isDisabled(), true);
            for (const name of ['Send', 'Cancel']) assert.equal(await panel.getByRole('button', { name, exact: true }).isDisabled(), true);
            assert.equal(await panel.getByRole('group', { name: 'Allow this agent to receive my messages and the displayed context' }).getByRole('button', { name: 'ON', exact: true }).isDisabled(), true);
            await page.locator('#oakley-message').fill('A question to draft locally');
            await page.locator('#oakley-message').press('Escape');
            await page.waitForFunction(() => document.activeElement?.id === 'oakley-launcher');
            assert.equal(await panel.count(), 0);
            await launch.click();
            assert.equal(await page.locator('#oakley-message').inputValue(), 'A question to draft locally');
            await panel.getByRole('button', { name: 'Clear conversation' }).click();
            assert.equal(await page.locator('#oakley-message').inputValue(), '');
            await settings.locator(':scope > summary').click();
            await panel.getByRole('link', { name: 'View Desktop capabilities' }).click();
            await page.getByRole('heading', { name: 'Desktop features unavailable in this browser' }).waitFor();
            await panel.getByRole('button', { name: 'Close Oakley chat' }).click();
            await page.locator('nav a[title="Home"]').click();
            await page.getByRole('button', { name: 'Try Sample Data' }).click();
            await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
            await launch.click();
            await settings.locator(':scope > summary').click();
            assert.equal(await panel.locator('.oakley-validation').count(), 0);
            const sharing = panel.getByRole('group', { name: 'Share selected file and its validation findings' });
            await sharing.getByRole('button', { name: 'OFF', exact: true }).focus();
            await page.keyboard.press('Enter');
            assert.equal(await sharing.getByRole('button', { name: 'OFF', exact: true }).getAttribute('aria-pressed'), 'true');
            await sharing.getByRole('button', { name: 'ON', exact: true }).focus();
            await page.keyboard.press('Space');
            await panel.getByText('Review content to share', { exact: true }).click();
            await panel.locator('details pre').filter({ hasText: '"content"' }).waitFor();
            assert.equal(await panel.getByRole('button', { name: 'Send', exact: true }).isDisabled(), true);
            await panel.getByText('Review content to share', { exact: true }).click();
            await settings.locator(':scope > summary').click();
            for (const theme of ['dark', 'light', 'uswds', 'grid']) {
                await page.evaluate(theme => window.acornChrome.theme.choose(theme), theme);
                if (theme === 'light') {
                    const colors = await panel.getByRole('button', { name: 'Send', exact: true }).evaluate(button => ({ background: getComputedStyle(button).backgroundColor, color: getComputedStyle(button).color, border: getComputedStyle(button).borderColor }));
                    assert.deepEqual(colors, { background: 'rgb(247, 248, 250)', color: 'rgb(93, 101, 112)', border: 'rgb(214, 218, 225)' }, 'Disabled Send uses neutral Light colors');
                }
                for (const [width, height] of [[1440, 900], [390, 900], [390, 500]]) {
                    await page.setViewportSize({ width, height });
                    const bounds = await panel.boundingBox();
                    assert.ok(bounds.x >= 0 && bounds.x + bounds.width <= width, 'Panel fits the viewport');
                    assert.equal(await panel.locator('.oakley-chat-body').evaluate(element => element.scrollWidth <= element.clientWidth + 1), true, 'Panel has no horizontal overflow');
                    assert.equal(await panel.getByRole('button', { name: 'Close Oakley chat' }).locator('svg').count(), 1);
                    for (const name of ['Send', 'Cancel', 'Clear conversation']) assert.equal(await panel.getByRole('button', { name, exact: true }).locator('svg').count(), 1);
                    const input = page.locator('#oakley-message');
                    const composer = await input.boundingBox();
                    const actions = await panel.locator('.oakley-chat-actions').boundingBox();
                    const conversation = panel.locator('.oakley-conversation');
                    const conversationBounds = await conversation.boundingBox();
                    await settings.locator(':scope > summary').click();
                    assert.deepEqual(await input.boundingBox(), composer, 'Expanding Settings keeps the input in place');
                    assert.deepEqual(await panel.locator('.oakley-chat-actions').boundingBox(), actions, 'Expanding Settings keeps actions in place');
                    assert.deepEqual(await conversation.boundingBox(), conversationBounds, 'Expanding Settings keeps Conversation in place');
                    assert.equal(await conversation.locator('h3').evaluate(element => {
                        const bounds = element.getBoundingClientRect();
                        return document.elementFromPoint(bounds.x + bounds.width / 2, bounds.y + bounds.height / 2) === element;
                    }), true, 'Conversation remains visible above the composer');
                    await panel.locator('.oakley-chat-body').evaluate(element => { element.scrollTop = element.scrollHeight; });
                    assert.deepEqual(await input.boundingBox(), composer, 'Scrolling Settings keeps the input in place');
                    assert.deepEqual(await conversation.boundingBox(), conversationBounds, 'Scrolling Settings keeps Conversation in place');
                    await page.screenshot({ path: resolve(output, `${engine}-${theme}-${width}x${height}-settings.png`) });
                    await settings.locator(':scope > summary').click();
                    assert.deepEqual(await input.boundingBox(), composer, 'Collapsing Settings keeps the input in place');
                    const close = panel.getByRole('button', { name: 'Close Oakley chat' });
                    const beforeScroll = await close.boundingBox();
                    await panel.locator('.oakley-chat-body').evaluate(element => { element.scrollTop = element.scrollHeight; });
                    assert.deepEqual(await close.boundingBox(), beforeScroll, 'Close control stays fixed while the panel scrolls');
                    await panel.locator('.oakley-chat-body').evaluate(element => { element.scrollTop = 0; });
                    await page.screenshot({ path: resolve(output, `${engine}-${theme}-${width}x${height}.png`) });
                }
            }
            await panel.getByRole('button', { name: 'Close Oakley chat' }).click();
            await page.setViewportSize({ width: 1440, height: 900 });
            await page.locator('nav a[title="Graph"]').click();
            await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
            const finite = await page.locator('.graph-node circle').evaluateAll(circles => circles.length > 0 && circles.every(circle => ['cx', 'cy'].every(name => Number.isFinite(Number(circle.getAttribute(name))))));
            assert.equal(finite, true, 'The imported force module settles the rendered graph');
            await page.screenshot({ path: resolve(output, `${engine}-graph.png`) });
            await page.locator('[data-graph-action="reset"]').click();
            await page.locator('.graph-svg[data-layout-settled="false"]').waitFor();
            await page.locator('.graph-svg[data-layout-settled="true"]').waitFor({ timeout: 20000 });
            assert.deepEqual(await page.evaluate(() => window.nativeCalls), []);
            assert.deepEqual(external, []);
            assert.deepEqual(errors, []);
            console.log(`${engine}: Oakley browser capabilities, context, draft, focus, four themes and graph module/reset passed`);
        } finally { await browser.close(); }
    }
} finally { server.close(); }
