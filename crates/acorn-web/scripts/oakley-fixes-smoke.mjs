// Oakley's fixes in the editors: marks, navigation, and accepting or declining them in place.
//
//   node crates/acorn-web/scripts/oakley-fixes-smoke.mjs <public-dir> [base-path]
//
// Serves a release bundle under its base path, starts the assistant service with its fixture provider and lets Oakley propose
// fixes to a sample file in Chromium and WebKit (`ACORN_BROWSER_ENGINE` picks one). Screenshots go to target/oakley-fixes/.
// The service is `acorn serve assistant` from the debug build; see assistant-service.mjs.
import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, resolve, sep } from 'node:path';
import { chromium, webkit } from 'playwright';
import { startAssistant } from './assistant-service.mjs';
import { openSampleFolder } from './source-name.mjs';

const root = resolve(process.argv[2] || 'target/dx/acorn-web/release/web/public');
const prefix = `/${(process.argv[3] ?? '').replace(/^\/+|\/+$/g, '')}`.replace(/\/$/, '');
const output = resolve('target/oakley-fixes');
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
const ACCESS = 'oakley-fixes-access-bearer-0123456789';
const service = await startAssistant({
    access: ACCESS,
    assistant: { origins: [origin], provider: { type: 'fixture' }, limits: { deadlineMs: 7000, sessionRate: 500 } },
}).catch(error => { server.close(); throw error; });
const FOLDER = 'amaterasu-mirror-garden';

async function run(engine, launcher) {
    const browser = await launcher.launch();
    const checks = [];
    const check = name => checks.push(name);
    let opened = null;
    try {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1000 }, reducedMotion: 'reduce' });
        const page = await context.newPage();
        opened = page;
        page.setDefaultTimeout(15000);
        const errors = [];
        context.on('page', other => other.on('pageerror', error => errors.push(error.message)));
        page.on('pageerror', error => errors.push(error.message));
        // Notices from loading the sample would cover what the pictures are for.
        const dismiss = async () => { while (await page.getByRole('button', { name: 'Dismiss' }).count()) await page.getByRole('button', { name: 'Dismiss' }).first().click(); };
        // The notice about unsaved edits leaves the controls, the open chat and the other notifications free.
        const noticeIsClear = target => target.evaluate(async () => {
            const notice = document.querySelector('.editor-draft');
            await Promise.allSettled(notice.getAnimations().map(animation => animation.finished));
            const box = notice.getBoundingClientRect();
            const others = [...document.querySelectorAll('.editor-annotation-nav:not([hidden]), .editor-toolbar button, .notification, .oakley-dock[data-open=true] .oakley-chat, .run-actions')].filter(node => node.checkVisibility());
            const covered = others.map(node => [node.className, node.getBoundingClientRect()]).filter(([, other]) => other.width && box.left < other.right && other.left < box.right && box.top < other.bottom && other.top < box.bottom);
            return { covered: covered.map(([name]) => name), inView: box.top >= 0 && box.bottom <= innerHeight && box.left >= 0 && box.right <= innerWidth };
        });
        const clear = { covered: [], inView: true };
        const shot = (target, name) => target.screenshot({ path: resolve(output, `${engine}-${name}.png`) });
        await page.addInitScript(() => localStorage.setItem('acorn.v1.state.oakley.hidden', 'false'));
        await page.goto(`${origin}${prefix}/home`);
        await page.getByRole('button', { name: 'Try Sample Data' }).click();
        await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        await dismiss();
        await page.locator('nav a[title="Settings"]').click();
        const settings = page.locator('#assistant-settings');
        await settings.waitFor();
        if (!(await settings.evaluate(element => element.open))) await settings.locator(':scope > summary').click();
        await settings.getByLabel('Oakley service origin').fill(service.origin);
        await settings.getByLabel('Oakley access bearer').fill(ACCESS);
        await settings.getByRole('button', { name: 'Connect', exact: true }).click();
        await settings.getByText(/^Connected · /).waitFor();
        await page.locator('nav a[title="Review"]').click();
        await page.getByRole('heading', { name: 'Review', exact: true }).waitFor();
        await page.locator('.code-editor.cm-ready').first().waitFor();
        const tree = page.locator('.loaded-tree');
        if (await tree.getAttribute('open') === null) await tree.locator(':scope > summary').click();
        await openSampleFolder(tree);
        const folder = tree.locator('.file-tree details').filter({ has: page.locator(':scope > summary', { hasText: FOLDER }) }).last();
        if (await folder.getAttribute('open') === null) await folder.locator(':scope > summary').click();
        await folder.locator(':scope > .file-tree > li > .file-leaf').filter({ hasText: 'index.json' }).click();
        await page.waitForFunction(() => document.getElementById('content')?.value.includes('"title"'));
        const original = await page.locator('#content').inputValue();
        const text = () => page.locator('#content').inputValue();

        // The fixture proposes one edit of the title. Give it a second place, so that one fix covers two.
        const [, title] = original.match(/"title": "([^"]+)"/);
        const [subtitle] = original.match(/"subtitle": "[^"]+"|"mission": "[^"]+"/);
        const edits = [
            { expected: `"title": "${title}"`, replacement: `"title": "${title}, Second Edition"` },
            { expected: subtitle, replacement: subtitle.replace(/: "A /, ': "The second edition of a ') },
        ];
        const expected = edits.reduce((content, edit) => content.replace(edit.expected, edit.replacement), original);
        await page.route(`${service.origin}/v1/chat`, async route => {
            if (route.request().method() !== 'POST') return route.fallback();
            const response = await route.fetch();
            const body = await response.json();
            if (body.cards?.[0]?.edits) Object.assign(body.cards[0], { edits, summary: 'Name the edition in the title and the subtitle.' });
            return route.fulfill({ response, json: body });
        });
        const launch = page.getByRole('button', { name: 'Chat with Oakley', exact: true });
        const panel = page.getByRole('region', { name: 'Oakley metadata chat' });
        const message = page.locator('#oakley-message');
        const cards = panel.getByRole('article', { name: /^Proposed change fixture-title-string/ });
        await launch.click();
        await panel.getByRole('group', { name: 'Allow Oakley to receive messages' }).getByRole('button', { name: 'Allow', exact: true }).click();
        const propose = async () => {
            const before = await cards.count();
            await message.fill('fixture:proposal Suggest a fix');
            await message.press('Control+Enter');
            await cards.nth(before).getByText(/^Applies cleanly/).waitFor();
        };
        await propose();
        await shot(page, 'chat');
        await launch.click();

        const editor = page.locator('.code-editor:has(#content)');
        const marks = severity => editor.locator(`.cm-fix-${severity}`);
        const nav = editor.getByRole('group', { name: 'Fix navigation' });
        const shown = nav.locator('.editor-annotation-message');
        const position = nav.locator('.editor-annotation-position');
        // The marks may be below the part of the text that is in view, but the bar already names the first one.
        await nav.waitFor();
        assert.equal(await position.innerText(), '1 of 2');
        assert.match(await shown.innerText(), /^Suggested fix, line \d+: .+: Name the edition in the title and the subtitle\.$/);
        assert.equal(await text(), original, 'A suggestion changes nothing');
        check('proposal-is-marked-in-the-editor');

        await nav.getByRole('button', { name: 'Next fix' }).click();
        assert.equal(await position.innerText(), '2 of 2');
        await nav.getByRole('button', { name: 'Previous fix' }).click();
        await shot(page, 'page-suggested');
        await marks('proposed').first().hover();
        const popup = page.locator('.cm-diagnostic-tooltip');
        await popup.getByRole('button', { name: 'Accept in 2 places' }).waitFor();
        await shot(page, 'popup');
        await page.mouse.move(0, 0);
        check('navigation-and-popup');

        await nav.getByRole('button', { name: /^Accept fix/ }).click();
        await marks('changed').first().waitFor();
        assert.equal(await text(), expected, 'Accepting applies every edit');
        assert.equal(await marks('proposed').count(), 0);
        assert.match(await shown.innerText(), /^Unsaved fix, line \d+: /);
        assert.equal(await nav.getByRole('button', { name: /^Accept fix/ }).isVisible(), false);
        await page.locator('.editor-draft').waitFor();
        await shot(page, 'page-accepted');
        check('accepted-in-the-editor-is-an-unsaved-change');

        await page.locator('.editor-draft.is-visible').waitFor();
        await editor.getByRole('button', { name: 'Full screen', exact: true }).click();
        assert.deepEqual(await noticeIsClear(page), clear, 'The notice covers no controls in full screen');
        await shot(page, 'full-screen-accepted');
        await page.keyboard.press('Escape');
        check('notice-covers-no-controls');

        await page.locator('#content-editor').press('ControlOrMeta+z');
        await marks('proposed').first().waitFor();
        assert.equal(await text(), original, 'Undo takes the fix back and offers it again');
        check('undo');

        await editor.getByRole('button', { name: 'Full screen', exact: true }).click();
        await shot(page, 'full-screen');
        await page.keyboard.press('Escape');

        // An editor in a tab of its own shows the same fixes, and its decisions reach the conversation.
        const [popout] = await Promise.all([context.waitForEvent('page'), editor.getByRole('button', { name: 'Open code editor in new tab' }).click()]);
        popout.setDefaultTimeout(15000);
        const popoutNav = popout.getByRole('group', { name: 'Fix navigation' });
        await popoutNav.waitFor();
        assert.equal(await popoutNav.locator('.editor-annotation-position').innerText(), '1 of 2');
        await shot(popout, 'new-tab');
        await popoutNav.getByRole('button', { name: /^Accept fix/ }).click();
        await popout.locator('.cm-fix-changed').first().waitFor();
        assert.equal(await popout.locator('#content').inputValue(), expected);
        await popout.locator('.editor-draft.is-visible').waitFor();
        assert.deepEqual(await noticeIsClear(popout), clear, 'The notice covers no controls in a new tab');
        await page.waitForFunction(value => document.getElementById('content').value === value, expected);
        await shot(popout, 'new-tab-accepted');
        await popout.close();
        await shown.filter({ hasText: /^Unsaved fix, / }).waitFor();
        check('new-tab');

        await page.getByRole('button', { name: 'Discard edits' }).click();
        await shown.filter({ hasText: /^Suggested fix, / }).waitFor();
        await nav.getByRole('button', { name: 'Decline fix' }).click();
        await nav.waitFor({ state: 'hidden' });
        assert.equal(await editor.locator('.cm-fix').count(), 0, 'Declining takes the marks away');
        assert.equal(await text(), original);
        await launch.click();
        await cards.first().getByText('Declined. Nothing changed.').waitFor();
        check('declined-in-the-editor-shows-in-the-chat');

        await propose();
        await launch.click();
        await nav.getByRole('button', { name: 'Next fix' }).click();
        const toggle = page.locator('#theme-toggle');
        await toggle.click();
        await page.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
        await nav.getByRole('button', { name: 'Previous fix' }).click();
        await shot(page, 'page-dark');
        await marks('proposed').first().hover();
        await popup.waitFor();
        await shot(page, 'popup-dark');
        await toggle.click();
        await page.waitForFunction(() => document.documentElement.dataset.theme === 'light');
        await dismiss();
        await page.setViewportSize({ width: 390, height: 844 });
        await nav.evaluate(node => node.scrollIntoView({ block: 'center' }));
        assert.ok(await editor.evaluate(node => node.scrollWidth <= node.clientWidth), 'The fix controls fit on a phone');
        await shot(page, 'phone');
        check('themes-and-phone');

        // From here on, every suggestion changes one value.
        await nav.getByRole('button', { name: 'Decline fix' }).click();
        await nav.waitFor({ state: 'hidden' });
        await page.setViewportSize({ width: 1440, height: 1000 });
        const change = (key, from, to) => ({ expected: `"${key}": ${from}`, replacement: `"${key}": ${to}` });
        const suggest = async (...found) => {
            for (const edit of found) {
                edits.splice(0, edits.length, edit);
                await propose();
            }
        };
        const withChanges = (content, ...found) => found.reduce((text, edit) => text.replace(edit.expected, edit.replacement), content);
        const holds = (target, value) => target.waitForFunction(value => document.getElementById('content').value === value, value);
        const acceptButton = nav.getByRole('button', { name: /^Accept fix/ });
        const draft = panel.getByRole('region', { name: 'Review draft' });
        const notice = page.locator('.editor-draft.is-visible');

        // A fix accepted in the chat and one accepted in the editor both end up in the file.
        const [job, phone, maturity] = [change('jobTitle', '"Researcher"', '"Lead Researcher"'), change('telephone', '"202-555-0101"', '"202-555-0102"'), change('maturity', '4', '5')];
        await launch.click();
        const first = await cards.count();
        await suggest(job, phone, maturity);
        await cards.nth(first).getByRole('button', { name: /^Accept/ }).click();
        await draft.getByText('1 accepted').waitFor();
        await launch.click();
        assert.equal(await position.innerText(), '1 of 2', 'The fix in the draft of the chat is not suggested in the editor');
        await acceptButton.click();
        await holds(page, withChanges(original, phone));
        await notice.waitFor();
        await launch.click();
        await page.waitForFunction(() => document.querySelector('.editor-draft').dataset.place === 'bottom-left');
        assert.deepEqual(await noticeIsClear(page), clear, 'The notice moves away from a chat that opens');
        await shot(page, 'notice-beside-chat');
        await page.setViewportSize({ width: 390, height: 844 });
        await notice.waitFor({ state: 'detached' });
        await page.setViewportSize({ width: 1440, height: 1000 });
        await cards.nth(first + 2).getByRole('button', { name: /^Accept/ }).click();
        await holds(page, withChanges(original, phone, maturity));
        await draft.getByText('1 accepted').waitFor();
        await draft.getByRole('button', { name: 'Save to workspace' }).click();
        await panel.getByText(/^The Review editor has unsaved changes to this file\./).waitFor();
        assert.equal(await text(), withChanges(original, phone, maturity), 'The draft of the chat does not replace unsaved changes');
        await page.locator('#content-editor').press('ControlOrMeta+s');
        await page.locator('.editor-draft').waitFor({ state: 'detached' });
        await draft.getByRole('button', { name: 'Save to workspace' }).click();
        const saved = withChanges(original, phone, maturity, job);
        await holds(page, saved);
        await draft.waitFor({ state: 'detached' });
        check('chat-and-editor-keep-each-others-fixes');

        // The keyboard accepts one fix after the other, and every undo offers one of them again.
        const [name, portable, quality] = [change('givenName', '"Sample"', '"Ama"'), change('portability', '"Installable"', '"Portable"'), change('quality', '"Silver"', '"Gold"')];
        const second = await cards.count();
        await suggest(name, quality, portable);
        await launch.click();
        await dismiss();
        await nav.waitFor();
        assert.equal(await position.innerText(), '1 of 3');
        await acceptButton.focus();
        await page.keyboard.press('Enter');
        await holds(page, withChanges(saved, name));
        await shown.filter({ hasText: /^Suggested fix, / }).waitFor();
        await page.waitForFunction(() => document.activeElement?.matches('.editor-fix-accept'));
        assert.equal(await position.innerText(), '2 of 3');
        await page.keyboard.press('Enter');
        await holds(page, withChanges(saved, name, quality));
        await page.waitForFunction(() => document.activeElement?.matches('.editor-fix-accept'));
        assert.equal(await position.innerText(), '3 of 3');
        await page.locator('#content-editor').press('ControlOrMeta+z');
        await holds(page, withChanges(saved, name));
        await nav.getByRole('button', { name: 'Next fix' }).click();
        await shown.filter({ hasText: /^Suggested fix, / }).waitFor();
        assert.equal(await position.innerText(), '2 of 3', 'The first fix is still marked, and the second is suggested again');
        await launch.click();
        await cards.nth(second + 1).getByRole('button', { name: /^Accept/ }).waitFor();
        await cards.nth(second).getByText('Accepted as an unsaved change.').waitFor();
        await launch.click();
        check('keyboard-and-undo');

        // A tall notice at phone width still leaves the notifications free.
        await notice.waitFor();
        await page.setViewportSize({ width: 390, height: 844 });
        await page.evaluate(() => {
            window.acornChrome.notifications.notify('A notification to read', 'info');
            document.querySelector('.editor-draft-message p').textContent = `Edited copy of ${'a-folder-with-a-long-name/'.repeat(9)}index.json.`;
        });
        await page.getByText('A notification to read').waitFor();
        await page.waitForFunction(() => document.querySelector('.editor-draft').getBoundingClientRect().height > 144);
        const covered = async () => (await noticeIsClear(page)).covered.filter(name => /notification|run-actions/.test(name));
        assert.deepEqual(await covered(), [], 'A tall notice covers no notification');
        await shot(page, 'phone-notice');
        await dismiss();
        await page.locator('.run-actions').evaluate(node => { node.scrollIntoView({ block: 'end' }); window.dispatchEvent(new Event('resize')); });
        assert.deepEqual(await covered(), [], 'The notice covers no run buttons');
        await page.setViewportSize({ width: 1440, height: 1000 });
        check('notice-makes-room');

        // An editor in its own tab follows the window that opened it, whatever page that shows, and no other one.
        const [own] = await Promise.all([context.waitForEvent('page'), editor.getByRole('button', { name: 'Open code editor in new tab' }).click()]);
        own.setDefaultTimeout(15000);
        const ownNav = own.getByRole('group', { name: 'Fix navigation' });
        const ownPosition = ownNav.locator('.editor-annotation-position');
        await ownPosition.filter({ hasText: /of 3$/ }).waitFor();
        await page.locator('nav a[title="Portfolio"]').click();
        await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        const other = await context.newPage();
        other.setDefaultTimeout(15000);
        await other.goto(`${origin}${prefix}/review`);
        await other.locator('.code-editor.cm-ready').first().waitFor();
        await other.locator('#tool-run:not([disabled])').click();
        await other.locator('#tool-run:not([disabled])').waitFor();
        await own.waitForTimeout(300);
        assert.match(await ownPosition.innerText(), /of 3$/, 'Another workspace does not take the fixes away');
        await other.close();
        const typed = '1234567890'.repeat(6);
        await own.locator('#content-editor').press('ControlOrMeta+End');
        await own.keyboard.type(typed);
        await own.waitForTimeout(500);
        const end = withChanges(saved, name);
        assert.equal(await own.locator('#content').inputValue(), end + typed, 'Fast typing loses nothing while fixes wait');
        await ownPosition.filter({ hasText: /of 2$/ }).waitFor();
        await ownNav.getByRole('button', { name: /^Accept fix/ }).click();
        await holds(own, withChanges(end, quality) + typed);
        await ownPosition.filter({ hasText: '2 of 2' }).waitFor();
        await ownNav.getByRole('button', { name: /^Accept fix/ }).click();
        await holds(own, withChanges(end, quality, portable) + typed);
        await own.locator('#content-editor').press('ControlOrMeta+z');
        await holds(own, withChanges(end, quality) + typed);
        await ownPosition.filter({ hasText: '1 of 2' }).waitFor();
        await ownNav.getByRole('button', { name: 'Next fix' }).click();
        await ownNav.getByRole('button', { name: /^Accept fix/ }).waitFor();
        await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        check('own-tab-works-while-the-workspace-shows-another-page');

        await page.close();
        opened = own;
        await ownNav.waitFor({ state: 'hidden' });
        assert.equal(await own.locator('#content').inputValue(), withChanges(end, quality) + typed, 'The text stays');
        check('own-tab-offers-no-decision-without-its-workspace');
        assert.deepEqual(errors, []);
        console.log(`${engine}: ${checks.join(', ')} passed`);
    } catch (error) {
        await opened?.screenshot({ path: resolve(output, `${engine}-failure.png`) }).catch(() => {});
        console.error(`${engine}: after ${checks.join(', ') || 'nothing'}`);
        throw error;
    } finally { await browser.close(); }
}
try {
    const engines = [['chromium', chromium], ['webkit', webkit]].filter(([engine]) => !process.env.ACORN_BROWSER_ENGINE || process.env.ACORN_BROWSER_ENGINE === engine);
    await Promise.all(engines.map(([engine, launcher]) => run(engine, launcher)));
} finally { server.close(); await service.stop(); }
