// Oakley at work: the dock, the chat and what Oakley does in the workspace.
//
//   node crates/acorn-web/scripts/oakley-actions-smoke.mjs <public-dir> [base-path]
//
// Serves a release bundle under its base path, starts the assistant service with its fixture provider and has Oakley run
// actions in Chromium and WebKit (`ACORN_BROWSER_ENGINE` picks one). The fixture asks for exactly the actions in the message, so
// this checks the page's side: what a request carries, how each action changes the workspace, and what the person sees.
// The service is `acorn serve assistant` from the debug build; see assistant-service.mjs.
import assert from 'node:assert/strict';
import { mkdir, readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { extname, resolve, sep } from 'node:path';
import { chromium, webkit } from 'playwright';
import { startAssistant } from './assistant-service.mjs';

const root = resolve(process.argv[2] || 'target/dx/acorn-web/release/web/public');
const prefix = `/${(process.argv[3] ?? '').replace(/^\/+|\/+$/g, '')}`.replace(/\/$/, '');
const output = resolve('target/oakley-actions');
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
const ACCESS = 'oakley-actions-access-bearer-0123456789';
const service = await startAssistant({
    access: ACCESS,
    assistant: { origins: [origin], provider: { type: 'fixture' }, limits: { deadlineMs: 7000, sessionRate: 500 } },
}).catch(error => { server.close(); throw error; });
const PROJECT = 'acorn-sample/amaterasu-mirror-garden/index.json';

/** Note every reaction that Oakley starts, in `window.reactions`. */
function recordReactions() {
    window.reactions = [];
    new MutationObserver(changes => {
        for (const { target } of changes) if (target.dataset.oakleyReaction) window.reactions.push(target.dataset.oakleyReaction);
    }).observe(document, { attributeFilter: ['data-oakley-reaction'], subtree: true });
}
async function run(engine, launcher) {
    const browser = await launcher.launch();
    const checks = [];
    let opened = null;
    const check = name => checks.push(name);
    try {
        const page = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
        const errors = [];
        opened = page;
        const requests = [];
        page.on('pageerror', error => errors.push(error.message));
        page.on('request', request => { if (request.url() === `${service.origin}/v1/chat` && request.method() === 'POST') requests.push(request.postDataJSON()); });
        await page.addInitScript(() => localStorage.setItem('acorn.v1.state.oakley.hidden', 'false'));
        await page.addInitScript(recordReactions);
        await page.goto(`${origin}${prefix}/home`);
        const launch = page.getByRole('button', { name: 'Chat with Oakley', exact: true });
        const panel = page.getByRole('region', { name: 'Oakley metadata chat' });
        const dock = page.locator('.oakley-dock');
        const message = page.locator('#oakley-message');
        const transcript = panel.getByRole('log');
        const steps = transcript.locator('.oakley-step');
        const mood = () => dock.getAttribute('data-oakley-state');
        const go = async name => {
            await page.locator(`nav a[title="${name}"]`).click();
            await page.getByRole('heading', { name, exact: true, level: 1 }).or(page.getByRole('heading', { name, exact: true })).first().waitFor();
        };
        // The open chat covers half of the page, so people close it to reach what is under it.
        const underChat = async locator => {
            await launch.click();
            await locator.click();
            await launch.click();
        };
        await page.getByRole('button', { name: 'Try Sample Data' }).click();
        await page.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();

        const connect = async () => {
            await go('Settings');
            const settings = page.locator('#assistant-settings');
            if (!(await settings.evaluate(element => element.open))) await settings.locator(':scope > summary').click();
            await settings.getByLabel('Oakley service origin').fill(service.origin);
            await settings.getByLabel('Oakley access bearer').fill(ACCESS);
            await settings.getByRole('button', { name: 'Connect', exact: true }).click();
            await settings.getByText(/^Connected · /).waitFor();
            return settings;
        };
        assert.equal(await mood(), 'sleeping', 'Oakley sleeps until someone uses it');
        await connect();
        assert.equal(await mood(), 'idle', 'Oakley wakes when a service is connected');
        await go('Portfolio');
        await launch.click();
        const consent = panel.getByRole('group', { name: 'Allow Oakley to receive messages' });
        await consent.getByText('70 files loaded in this workspace').waitFor();
        // Every row of buttons in the chat ends at the right.
        const aligned = async (...labels) => {
            const rows = await panel.locator('.oakley-chat-actions, .oakley-starters').evaluateAll(rows => rows.map(row => {
                const end = row.getBoundingClientRect().right;
                const last = row.querySelectorAll('button, a');
                return { text: row.innerText.replaceAll(/\s+/g, ' ').trim(), gap: end - Math.max(...[...last].map(item => item.getBoundingClientRect().right)) };
            }));
            for (const label of labels) assert.ok(rows.some(({ text }) => text.includes(label)), `${label} is among ${JSON.stringify(rows)}`);
            assert.deepEqual(rows.filter(({ gap }) => Math.abs(gap) > 1), [], 'Buttons in the chat are on the right');
        };
        await aligned('Allow', 'Send', 'Assess with ASPECT');
        const overview = panel.getByRole('group', { name: 'Connection overview', exact: true });
        const route = `fixture-1 · test replies · ${new URL(service.origin).host} · Can share 70 loaded files`;
        assert.equal(await overview.locator('p').textContent(), `Needs your OK · ${route}`);
        await consent.getByRole('button', { name: 'Allow', exact: true }).click();
        await page.locator('.oakley-overview[data-readiness=ready]').waitFor();
        assert.equal(await overview.locator('p').textContent(), `Ready · ${route}`);
        check('consent-names-what-is-shared');

        // Ctrl+Enter sends; Enter alone makes a new line.
        const ask = async (text, reply) => {
            const before = await transcript.locator('.oakley-turn[data-speaker=oakley]').count();
            await message.fill(text);
            await message.press('Control+Enter');
            const turn = transcript.locator('.oakley-turn[data-speaker=oakley]').nth(before);
            await turn.waitFor({ timeout: 15000 });
            if (reply) await turn.getByText(reply).waitFor();
            await page.waitForFunction(() => !['thinking', 'working'].includes(document.querySelector('.oakley-dock').dataset.oakleyState));
            return turn;
        };
        const act = (actions, reply) => ask(`fixture:actions ${JSON.stringify(actions)}`, reply);
        await message.fill('one');
        await message.press('Enter');
        assert.equal(await message.inputValue(), 'one\n');
        assert.equal(requests.length, 0, 'Enter alone sends nothing');
        await ask('fixture:general Hello', 'Fixture general reply.');
        assert.equal(await message.inputValue(), '');
        assert.equal(await transcript.locator('.oakley-turn svg').count(), 0, 'Turns carry no icons');
        check('ctrl-enter-sends');
        await page.waitForFunction(() => window.reactions.join() === 'hop,nod,double-blink', null, { timeout: 8000 });
        check('nods-when-asked-and-blinks-when-done');

        // A page about the whole portfolio sends all of it as ZON, and every action is offered.
        const [first] = requests;
        assert.match(first.context, /^view\{.*page:portfolio/m);
        assert.equal((first.context.match(/activity\{/g) ?? []).length + (first.source ? 1 : 0), 11, 'Every activity goes along, the selected one as the source');
        assert.match(first.context, /note:"?The request carries this file on its own/);
        assert.ok(first.capabilities.length <= 64 && JSON.stringify(first.capabilities).length <= 49152, 'The service accepts every action');
        const names = first.capabilities.map(({ name }) => name);
        for (const name of ['edit_file', 'open_page', 'assess_aspect', 'save_note', 'read_skill', 'read_prompt']) assert.ok(names.includes(name), `${name} is offered`);
        const registered = await page.evaluate(() => window.acornWebMcp.tools.map(({ name }) => name));
        assert.ok(registered.length > 0);
        assert.deepEqual(names.filter(name => name.startsWith('acorn_')), registered, 'Every WebMCP tool is offered');
        check('portfolio-context-and-every-action');

        // Replies are drawn: headings, highlighted code and both kinds of diagram. The newest reply is in view.
        const drawn = await ask('fixture:markdown Show me', 'Fixture heading');
        await drawn.locator('.code-block .token').first().waitFor();
        for (const kind of ['mermaid', 'pikchr']) await drawn.locator(`.plan-detail-${kind}[data-${kind}-state=ready]`).waitFor({ timeout: 15000 });
        const inView = () => page.evaluate(() => {
            const body = document.getElementById('oakley-conversation');
            const turn = [...body.querySelectorAll('.oakley-turn')].at(-1).getBoundingClientRect();
            const box = body.getBoundingClientRect();
            return turn.top >= box.top - 1 && turn.top < box.bottom - 24;
        });
        await page.waitForFunction(() => { const body = document.getElementById('oakley-conversation'); return body.scrollHeight > body.clientHeight; });
        assert.equal(await inView(), true, 'The start of the newest reply is in view');
        await page.screenshot({ path: resolve(output, `${engine}-reply.png`) });
        check('replies-draw-code-and-diagrams');

        // Someone who scrolled up to read is left there.
        const body = page.locator('#oakley-conversation');
        await body.hover();
        await page.mouse.wheel(0, -4000);
        await page.waitForFunction(() => document.getElementById('oakley-conversation').scrollTop === 0);
        await page.evaluate(() => { document.querySelector('.oakley-chat-transcript').style.paddingBottom = '40px'; });
        await page.waitForTimeout(200);
        assert.equal(await body.evaluate(element => element.scrollTop), 0, 'Scrolling up stops the chat from following');
        await page.evaluate(() => { document.querySelector('.oakley-chat-transcript').style.paddingBottom = ''; });
        await ask('fixture:general Again', 'Fixture general reply.');
        assert.equal(await inView(), true, 'Sending a message follows again');
        check('chat-follows-replies');

        // Moving around, and focus on what is open.
        await act([{ name: 'open_page', input: { page: 'graph' } }, { name: 'read_file', input: { path: 'nowhere.json' } }], 'open_page ok, read_file failed');
        await page.waitForURL(/\/graph(\?|$)/);
        assert.deepEqual(await steps.evaluateAll(all => all.slice(-2).map(step => step.dataset.ok)), ['true', 'false']);
        await act([{ name: 'open_file', input: { path: PROJECT, place: 'review' } }], 'open_file ok');
        await page.waitForURL(/\/review/);
        await ask('fixture:general What is this?');
        const review = requests.at(-1);
        assert.match(review.context, new RegExp(`paths:\\["?${PROJECT}`), 'The open project is the focus');
        assert.equal(review.source.label, PROJECT, 'The open file goes along with its validation');
        assert.match(review.context, /^related\{/m, 'Connected data goes along');
        check('navigation-and-focus');

        // Oakley stays as it is while someone moves around: open, with its conversation, its connection and an unsent message.
        await message.fill('Not sent yet');
        await dock.evaluate(element => { element.dataset.kept = 'yes'; });
        const said = await transcript.innerText();
        for (const name of ['Convert', 'Portfolio', 'Graph', 'Planning', 'Home', 'Review']) {
            await page.locator(`nav a[title="${name}"]`).click();
            await page.locator(`nav a[title="${name}"][aria-current=page]`).waitFor();
            assert.deepEqual(
                [await dock.getAttribute('data-open'), await dock.getAttribute('data-kept'), await message.inputValue(), await transcript.innerText()],
                ['true', 'yes', 'Not sent yet', said],
                `Oakley stays as it was on ${name}`,
            );
        }
        await message.fill('');
        await ask('fixture:general Still here?', 'Fixture general reply.');
        check('stays-across-pages');

        // An edit is an unsaved change like the person's own, with the same ways to keep or drop it.
        const title = '"title": "Amaterasu Mirror Garden: Light Field Atlas"';
        const edit = replacement => act([{ name: 'edit_file', input: { path: PROJECT, edits: [{ expected: title, replacement }] } }], 'edit_file ok');
        await edit('"title": "First try"');
        // The editor draws only the lines in view; its form field holds all of them.
        const edited = text => page.waitForFunction(wanted => document.getElementById('content')?.value.includes(wanted), text);
        const change = transcript.getByRole('region', { name: `Change to ${PROJECT}` });
        await change.last().getByText('Not saved yet.').waitFor();
        await aligned('Discard');
        await edited('"First try"');
        await page.screenshot({ path: resolve(output, `${engine}-change.png`) });
        await change.last().getByRole('button', { name: /^Discard/ }).click();
        await change.last().getByText(/discarded or replaced/).waitFor();
        await edited(title);
        await edit('"title": "Second try"');
        await change.last().getByRole('button', { name: /^Save/ }).click();
        await change.last().getByText('Saved.').waitFor();
        await ask('fixture:general And now?');
        assert.match(requests.at(-1).context + requests.at(-1).source.content, /Second try/, 'Oakley sees the saved text');
        assert.match(requests.at(-1).context, /unsaved_changes:?"?\{\}/, 'Nothing is unsaved');
        check('edits-are-drafts-to-save-or-discard');

        // Unsaved text of the person is not replaced without asking.
        const editor = page.locator('#content-editor');
        await editor.press('ControlOrMeta+End');
        await editor.pressSequentially('typed by hand');
        await edited('typed by hand');
        const rewrite = `fixture:actions ${JSON.stringify([{ name: 'write_file', input: { path: PROJECT, content: '{}' } }])}`;
        const asks = panel.getByRole('group', { name: 'Oakley asks before it goes on' });
        await message.fill(rewrite);
        await message.press('Control+Enter');
        await asks.getByText('including your unsaved changes').waitFor();
        await asks.getByRole('button', { name: 'Decline', exact: true }).click();
        await transcript.getByText('write_file failed').last().waitFor();
        await edited('typed by hand');
        await act([{ name: 'discard_changes', input: { path: 'nowhere.json' } }], 'discard_changes failed');
        check('unsaved-work-is-kept');

        // Discarding an edit gives back the text that the person had not saved yet.
        const second = '"title": "Second try"';
        await act([{ name: 'edit_file', input: { path: PROJECT, edits: [{ expected: second, replacement: '"title": "Third try"' }] } }], 'edit_file ok');
        await edited('"Third try"');
        await edited('typed by hand');
        await change.last().getByText(/Your own unsaved changes are part of it/).waitFor();
        await change.last().getByRole('button', { name: /^Discard/ }).click();
        await change.last().getByText(/Your own unsaved changes are still there/).waitFor();
        await edited(second);
        await edited('typed by hand');
        check('discard-keeps-the-persons-text');

        // With the editor in its own tab and another page here, both sides see each change.
        const opening = page.context().waitForEvent('page');
        await underChat(page.locator('.code-editor:has(#content)').getByRole('button', { name: 'Open code editor in new tab' }));
        const popout = await opening;
        popout.on('pageerror', error => errors.push(error.message));
        const inPopout = text => popout.waitForFunction(wanted => document.getElementById('content')?.value.includes(wanted), text);
        await inPopout('typed by hand');
        await popout.locator('.code-editor.cm-ready').first().waitFor();
        await go('Portfolio');
        await act([{ name: 'edit_file', input: { path: PROJECT, edits: [{ expected: second, replacement: '"title": "From afar"' }] } }], 'edit_file ok');
        await inPopout('"From afar"');
        await popout.locator('#content-editor').press('ControlOrMeta+End');
        await popout.locator('#content-editor').pressSequentially(' and there');
        await inPopout('typed by hand and there');
        await change.last().getByText('Changed again since.').waitFor();
        await act([{ name: 'edit_file', input: { path: PROJECT, edits: [{ expected: '"title": "From afar"', replacement: '"title": "Back again"' }] } }], 'edit_file ok');
        await inPopout('"Back again"');
        await inPopout('typed by hand and there');
        await go('Review');
        await edited('"Back again"');
        await edited('typed by hand and there');
        await popout.close();
        await change.last().getByRole('button', { name: /^Discard/ }).click();
        await edited('"From afar"');
        check('edits-reach-the-editor-in-another-window');

        // An action that cannot run shows as a failed step, and the model hears why.
        await act([{ name: 'delete_everything', input: {} }], 'delete_everything failed');
        assert.equal(await steps.last().getAttribute('data-ok'), 'false');
        assert.equal(requests.at(-1).steps[0].output, 'The action delete_everything is not available.');
        check('refused-actions-say-why');

        // A reply keeps what stands between two rules.
        const answered = text => ({ text, provenance: { provider: 'fixture', model: 'fixture-1' }, grounding: 'general', references: [], cards: [] });
        const allowed = { 'access-control-allow-origin': origin };
        await page.route(`${service.origin}/v1/chat`, route => route.fulfill({ json: answered('Start\n\n---\nMiddle part\n\n---\nEnd'), headers: allowed }), { times: 1 });
        await ask('fixture:general Rules', 'Middle part');
        check('text-between-rules');

        // A service that takes no more requests for a moment does not end a question whose actions already ran.
        let sent = 0;
        await page.route(`${service.origin}/v1/chat`, route => {
            sent += 1;
            return sent === 2 ? route.fulfill({ status: 429, json: { error: 'rate_limited', retry_after: 1 }, headers: allowed }) : route.continue();
        });
        await act([{ name: 'list_changes', input: {} }], 'list_changes ok');
        assert.equal(sent, 3, 'The refused request is sent again');
        await page.unroute(`${service.origin}/v1/chat`);
        check('waits-for-the-rate-limit');

        // A question that broke off names its finished actions in the next one, and a finished question does not.
        assert.ok(!JSON.stringify(requests.at(-1).turns).includes('do not run them again'));
        let answers = 0;
        await page.route(`${service.origin}/v1/chat`, route => {
            answers += 1;
            return answers === 2 ? route.fulfill({ status: 502, json: { error: 'provider_error' }, headers: allowed }) : route.continue();
        });
        await message.fill(`fixture:actions ${JSON.stringify([{ name: 'list_changes', input: {} }])}`);
        await message.press('Control+Enter');
        await panel.getByText(/The model provider failed/).waitFor();
        await page.unroute(`${service.origin}/v1/chat`);
        await ask('fixture:general Go on', 'Fixture general reply.');
        assert.match(requests.at(-1).turns.at(-1).text, /do not run them again[^]*List unsaved changes: done/);
        check('goes-on-without-repeating-actions');

        // Cancelling while an action runs keeps the question above what the action did.
        const bundle = Promise.withResolvers();
        const fetching = Promise.withResolvers();
        await page.route('**/catalog.json', async route => { fetching.resolve(); await bundle.promise; await route.continue(); }, { times: 1 });
        const reading = `fixture:actions ${JSON.stringify([{ name: 'read_skill', input: { skill: 'planning' } }])}`;
        await message.fill(reading);
        await message.press('Control+Enter');
        await fetching.promise;
        await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
        await panel.getByText('Cancelled', { exact: true }).waitFor();
        assert.equal(await message.inputValue(), '', 'The message stays in the chat');
        const count = await steps.count();
        bundle.resolve();
        await steps.nth(count).waitFor();
        assert.equal(await transcript.locator('.oakley-turn[data-speaker=user]').last().innerText().then(text => text.includes('read_skill')), true);
        check('cancel-keeps-the-question-of-a-running-action');

        // Deleting asks first. Declining changes nothing and tells the model.
        const remove = `fixture:actions ${JSON.stringify([{ name: 'delete_file', input: { path: PROJECT } }])}`;
        const files = () => page.locator('.sidebar').getByText(/activities? · \d+ files/).textContent();
        const loaded = await files();
        const question = panel.getByRole('group', { name: 'Oakley asks before it goes on' });
        for (const [answer, expected] of [['Decline', 'delete_file failed'], ['Allow', 'delete_file ok']]) {
            await message.fill(remove);
            await message.press('Control+Enter');
            await question.waitFor();
            assert.equal(await mood(), 'asking');
            await aligned('Decline');
            assert.equal(await files(), loaded, 'Nothing happens before the answer');
            await question.getByRole('button', { name: answer, exact: true }).click();
            await transcript.getByText(expected).last().waitFor();
        }
        assert.notEqual(await files(), loaded, 'The allowed action ran');
        check('destructive-actions-ask-first');

        // ASPECT: a chart in the chat, which the person can add to the project.
        const other = 'acorn-sample/chang-e-moon-ledger/index.json';
        await act([{ name: 'assess_aspect', input: { path: other, aspect: { maturity: 4 } } }], 'assess_aspect ok');
        const aspect = transcript.getByRole('region', { name: `ASPECT assessment of ${other}` });
        await aspect.locator('svg').first().waitFor();
        await aspect.scrollIntoViewIfNeeded();
        await aligned('Add to the project');
        await page.screenshot({ path: resolve(output, `${engine}-aspect.png`) });
        const add = aspect.getByRole('button', { name: 'Add to the project' });
        await add.click();
        await aspect.getByText('Added as an unsaved change.').waitFor();
        check('aspect-assessment');

        // Skills and WebMCP tools answer.
        await act([{ name: 'read_skill', input: { skill: 'diagrams' } }], 'read_skill ok');
        assert.match(await steps.last().locator('pre').textContent(), /Pikchr/);
        check('skills');
        await act([{ name: 'read_prompt', input: { template: 'summarize' } }], 'read_prompt ok');
        assert.match(await steps.last().locator('pre').textContent(), /name: summarize[^]*expert summarizer/);
        check('prompt-templates');

        // Notes outlive the page.
        await act([{ name: 'save_note', input: { text: 'Prefers short answers' } }], 'save_note ok');
        await page.reload();
        await page.getByRole('heading', { name: 'Review', exact: true }).waitFor();
        const again = await connect();
        await again.getByRole('list', { name: "Oakley's notes" }).getByText('Prefers short answers').waitFor();
        await launch.click();
        await panel.getByRole('button', { name: 'Allow', exact: true }).click();
        await ask('fixture:general Hello again', 'Fixture general reply.');
        assert.match(requests.at(-1).context, /Prefers short answers/, 'A later chat gets the note');
        // The preview of what is shared follows the content while it is open.
        await underChat(again.getByText('Review content to share', { exact: true }));
        const shared = again.locator('pre').filter({ hasText: 'completeness' });
        await shared.filter({ hasText: 'Prefers short answers' }).waitFor();
        await underChat(again.getByRole('button', { name: 'Delete note 1' }));
        await shared.filter({ hasNotText: 'Prefers short answers' }).waitFor();
        await again.getByText('Oakley has no notes.').waitFor();
        check('notes');

        // With sharing off, no content goes out and an action that reads content is refused.
        await underChat(again.getByRole('group', { name: 'Share what is loaded in the workspace' }).getByRole('button', { name: 'OFF', exact: true }));
        await panel.getByRole('button', { name: 'Allow', exact: true }).click();
        const forged = { text: '', provenance: { provider: 'fixture', model: 'fixture-1' }, grounding: 'general', references: [], cards: [], actions: [{ name: 'read_file', input: { path: other } }] };
        await page.route(`${service.origin}/v1/chat`, route => route.fulfill({ json: forged, headers: { 'access-control-allow-origin': origin } }), { times: 1 });
        await ask('fixture:general Read it');
        const quiet = requests.at(-1);
        assert.deepEqual(quiet.steps.map(({ name, ok, output }) => [name, ok, output]), [['read_file', false, 'The action read_file is not available.']], 'The page refuses an action that it did not offer');
        assert.equal(quiet.context, undefined);
        assert.equal(quiet.source, undefined);
        assert.deepEqual(quiet.capabilities.map(({ name }) => name).filter(name => !name.startsWith('acorn_')).toSorted(), ['close_details', 'open_page', 'read_prompt', 'read_skill', 'set_appearance']);
        check('sharing-off');

        // The dock: half of the window from each edge, all of it on a phone, and the choice is kept.
        assert.equal(await page.locator('.oakley-tab button').count(), 1, 'The dock holds only Oakley');
        await panel.getByRole('button', { name: 'New conversation' }).click();
        assert.equal(await panel.locator('.oakley-turn').count(), 0, 'A new conversation starts empty');
        assert.equal(await panel.getByRole('group', { name: 'Starter questions' }).getByRole('button').count(), 4, 'An empty chat suggests questions');
        const place = page.getByRole('group', { name: "Oakley's place" });
        const fits = async (width, height, expected) => {
            const box = await panel.boundingBox();
            // Chromium keeps room for a scroll bar beside everything that spans the window.
            const gutter = await page.evaluate(() => {
                const probe = document.body.appendChild(Object.assign(document.createElement('div'), { style: 'position:fixed;inset:0' }));
                const { width: spanned } = probe.getBoundingClientRect();
                probe.remove();
                return innerWidth - spanned;
            });
            const wide = expected.width - (expected.half ? 0 : gutter);
            assert.ok(Math.abs(box.width - wide) <= 1 && Math.abs(box.height - expected.height) <= 1, `${JSON.stringify(box)} at ${width}x${height}, expected ${JSON.stringify(expected)}`);
            const tab = await launch.boundingBox();
            assert.ok(tab.x >= 0 && tab.y >= 0 && tab.x + tab.width <= width && tab.y + tab.height <= height, 'Oakley stays in the window');
        };
        for (const [edge, expected] of [['Bottom', { width: 1220, height: 450 }], ['Top', { width: 1220, height: 450 }], ['Right', { width: 720, height: 900, half: true }]]) {
            await place.getByRole('button', { name: edge, exact: true }).evaluate(button => button.click());
            await page.locator(`.oakley-dock[data-position=${edge.toLowerCase()}]`).waitFor();
            await fits(1440, 900, expected);
            await page.screenshot({ path: resolve(output, `${engine}-${edge.toLowerCase()}.png`) });
            await page.setViewportSize({ width: 390, height: 844 });
            await fits(390, 844, { width: 390, height: 844 });
            await page.screenshot({ path: resolve(output, `${engine}-${edge.toLowerCase()}-phone.png`) });
            await page.setViewportSize({ width: 1440, height: 900 });
        }
        // The dock and the chat float over the app: nothing in it moves for them, from any edge.
        await go('Portfolio');
        await page.locator('.catalog-activity-section :is(.catalog-activity-title,.catalog-activity-card-title)').first().click();
        const drawer = page.locator('.details-drawer');
        await drawer.waitFor();
        const layout = () => page.evaluate(() => {
            const boxes = () => [...document.querySelectorAll('.sidebar, main, main > *, .details-drawer')].map(element => JSON.stringify(element.getBoundingClientRect()));
            const [oakley, gap] = [document.querySelector('.oakley-dock'), document.createComment('')];
            const shown = boxes();
            oakley.replaceWith(gap);
            const absent = boxes();
            gap.replaceWith(oakley);
            return { absent, shown };
        });
        const onTop = locator => locator.evaluate(element => {
            const { height, width, x, y } = element.getBoundingClientRect();
            return element.contains(document.elementFromPoint(x + width / 2, y + height / 2));
        });
        const keepsLayout = async state => {
            const { absent, shown } = await layout();
            assert.deepEqual(shown, absent, `Oakley moves nothing in the app: ${state}`);
        };
        // At the right edge, the dock stands beside the details drawer, and the chat narrows before it covers any of it.
        const besideDrawer = async state => {
            await keepsLayout(state);
            const [tab, chat, details] = [await page.locator('.oakley-tab').boundingBox(), await panel.count() ? await panel.boundingBox() : null, await drawer.boundingBox()];
            const edge = chat ?? tab;
            // A drawer that leaves too little room stops the dock at the left edge of the window.
            const overlap = edge.x + edge.width - details.x;
            assert.ok(tab.x >= 0 && (Math.abs(overlap) <= 2 || (tab.x <= 1 && overlap <= 4)), `The dock is beside the drawer: ${state} ${JSON.stringify({ tab, chat, details })}`);
            assert.ok(!chat || chat.width >= 359, `The chat stays wide enough to read: ${state} ${chat?.width}`);
            assert.ok(await onTop(launch), `Oakley is on top: ${state}`);
        };
        await besideDrawer('open chat');
        await page.screenshot({ path: resolve(output, `${engine}-right-details.png`) });
        await message.press('Escape');
        await besideDrawer('closed chat');
        await page.screenshot({ path: resolve(output, `${engine}-right-details-closed.png`) });
        await drawer.locator('.details-resize').press('ArrowLeft');
        await besideDrawer('wider drawer');
        await page.setViewportSize({ width: 800, height: 900 });
        await besideDrawer('small window');
        await launch.click();
        const [narrow, tab] = [await panel.boundingBox(), await page.locator('.oakley-tab').boundingBox()];
        assert.ok(narrow.width >= 359 && tab.x >= 0 && await onTop(panel), `Where both do not fit, the chat covers part of the drawer: ${JSON.stringify(narrow)}`);
        await page.setViewportSize({ width: 1440, height: 900 });
        await drawer.getByRole('button', { name: 'Close details' }).click();
        await drawer.waitFor({ state: 'hidden' });
        assert.ok(Math.abs((await panel.boundingBox()).width - 720) <= 1, 'Without the drawer, the chat is back at the edge');
        await keepsLayout('open chat without the drawer');
        check('floats-over-the-app');
        await go('Settings');
        await place.getByRole('button', { name: 'Bottom', exact: true }).evaluate(button => button.click());
        await message.press('Escape');
        await page.waitForFunction(() => document.activeElement?.id === 'oakley-launcher');
        assert.equal(await panel.count(), 0, 'The closed chat is out of reach');
        const joined = await dock.evaluate(element => {
            const [tab, chat] = ['.oakley-tab', '.oakley-chat'].map(name => element.querySelector(name).getBoundingClientRect());
            return { gap: chat.top - tab.bottom, line: getComputedStyle(element.querySelector('.oakley-tab')).borderBottomWidth };
        });
        assert.ok(joined.gap <= 0 && joined.line === '0px', `The dock and the chat are one piece: ${JSON.stringify(joined)}`);
        await page.reload();
        await page.locator('.oakley-dock[data-position=bottom]').waitFor();
        check('dock');

        // Leaving Settings while it connects does not stop the connection.
        const held = Promise.withResolvers();
        const asked = Promise.withResolvers();
        await page.route(`${service.origin}/v1/sessions`, async route => { asked.resolve(); await held.promise; await route.continue(); }, { times: 1 });
        const connected = connect();
        await asked.promise;
        await page.locator('nav a[title="Convert"]').click();
        await page.locator('#assistant-settings').waitFor({ state: 'detached' });
        held.resolve();
        await page.locator('nav a[title="Settings"]').click();
        await connected;
        check('connects-while-you-leave');

        // Without the WebMCP adapter, a message that is cancelled while Oakley waits for it is never sent, and later ones do not wait.
        const adapter = Promise.withResolvers();
        await page.route(/webmcp[^/]*\.js(\?|$)/, async route => { await adapter.promise; await route.abort(); });
        await page.reload();
        await connect();
        await launch.click();
        await panel.getByRole('button', { name: 'Allow', exact: true }).click();
        const before = requests.length;
        await message.fill('fixture:general Too early');
        await message.press('Control+Enter');
        await panel.getByRole('button', { name: 'Cancel', exact: true }).click();
        assert.equal(await message.inputValue(), 'fixture:general Too early', 'Cancel gives the message back');
        adapter.resolve();
        await page.waitForFunction(() => window.acornWebMcpSettled);
        await page.waitForTimeout(300);
        assert.equal(requests.length, before, 'A message cancelled before it goes out is not sent');
        const began = Date.now();
        await ask('fixture:general Without tools', 'Fixture general reply.');
        assert.ok(Date.now() - began < 4_000, 'A failed adapter does not hold up messages');
        await page.unroute(/webmcp[^/]*\.js(\?|$)/);
        errors.splice(0, errors.length, ...errors.filter(message => !/webmcp/i.test(message)));
        check('works-without-the-webmcp-adapter');

        // Deleting all data empties the chat too.
        await message.fill('Not sent');
        await go('Settings');
        assert.ok(await transcript.locator('.oakley-turn').count() > 0);
        await message.press('Escape');
        const saved = page.locator('details.settings-section').filter({ has: page.locator('button', { hasText: 'Delete all data' }) });
        if (!(await saved.evaluate(element => element.open))) await saved.locator(':scope > summary').click();
        await page.getByRole('button', { name: 'Delete all data' }).click();
        await launch.click();
        await panel.locator('.oakley-turn').first().waitFor({ state: 'detached' });
        assert.deepEqual([await panel.locator('.oakley-turn, .oakley-step').count(), await message.inputValue()], [0, '']);
        check('delete-all-data-empties-the-chat');

        // A reaction plays once over the state, and only when something happened.
        const livelyPage = await browser.newPage({ viewport: { width: 1440, height: 900 } });
        livelyPage.on('pageerror', error => errors.push(error.message));
        await livelyPage.addInitScript(() => localStorage.setItem('acorn.v1.state.oakley.hidden', 'false'));
        await livelyPage.addInitScript(recordReactions);
        await livelyPage.goto(`${origin}${prefix}/home`);
        const seen = (...names) => livelyPage.waitForFunction(names => window.reactions.join() === names && !document.querySelector('.oakley-dock').dataset.oakleyReaction, names.join(), { timeout: 10_000 });
        const showing = name => livelyPage.locator(`.oakley-dock[data-oakley-reaction=${name}][data-oakley-state=idle] .oakley-launcher`);
        opened = livelyPage;
        const visit = async name => { await livelyPage.locator(`nav a[title="${name}"]`).click(); await livelyPage.getByRole('heading', { name, exact: true }).first().waitFor(); };
        await livelyPage.getByRole('button', { name: 'Try Sample Data' }).click();
        await livelyPage.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        await seen();
        await livelyPage.locator('.oakley-dock[data-oakley-state=sleeping]').waitFor();
        const avatar = livelyPage.getByRole('button', { name: 'Chat with Oakley', exact: true });
        await avatar.hover();
        await showing('stretch').locator('.ok-stretch').waitFor({ state: 'attached' });
        await seen('stretch');
        await livelyPage.mouse.move(0, 0);
        await avatar.hover();
        await avatar.click();
        const hops = showing('hop').locator('.ok-hop, .okp-hop');
        await hops.first().waitFor({ state: 'attached' });
        assert.deepEqual(await hops.evaluateAll(all => all.map(body => getComputedStyle(body).animationIterationCount)), ['1', '1'], 'Both drawings hop once');
        await seen('stretch', 'hop');
        await livelyPage.getByRole('button', { name: 'New conversation' }).click();
        await livelyPage.waitForTimeout(300);
        await livelyPage.locator('#oakley-message').press('Escape');
        await showing('wink').waitFor();
        await seen('stretch', 'hop', 'wink');
        await livelyPage.locator('.oakley-launcher .ok-blink').first().waitFor({ state: 'attached' });
        await visit('Review');
        await livelyPage.locator('.code-editor.cm-ready').first().waitFor();
        await livelyPage.waitForFunction(() => document.getElementById('content')?.value.includes('"title"'));
        await livelyPage.locator('#tool-run').click();
        await seen('stretch', 'hop', 'wink', 'wiggle');
        const type = async text => { await livelyPage.locator('#content-editor').press('ControlOrMeta+End'); await livelyPage.keyboard.insertText(text); await livelyPage.waitForFunction(text => document.getElementById('content').value.endsWith(text), text); };
        await type(' ');
        await livelyPage.locator('#tool-save').click();
        await visit('Portfolio');
        await livelyPage.locator('.batch-actions').getByRole('button', { name: 'Validate', exact: true }).click();
        await seen('stretch', 'hop', 'wink', 'wiggle', 'wiggle');
        await visit('Review');
        await livelyPage.locator('.code-editor.cm-ready').first().waitFor();
        await livelyPage.waitForFunction(() => document.getElementById('content')?.value.includes('"title"'));
        await type('}');
        await livelyPage.locator('#tool-run').click();
        await livelyPage.locator('.results .status.invalid, .results .operation-error').first().waitFor();
        await livelyPage.waitForTimeout(300);
        await seen('stretch', 'hop', 'wink', 'wiggle', 'wiggle');
        await livelyPage.close();
        check('stretches-awake-and-reacts-to-the-chat-and-to-valid-checks');

        // Oakley wakes when someone points at it, and sleeps or is bored when nobody uses it.
        const quietPage = await browser.newPage({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
        quietPage.on('pageerror', error => errors.push(error.message));
        await quietPage.addInitScript(() => localStorage.setItem('acorn.v1.state.oakley.hidden', 'false'));
        // Chance decides which of the two it is, so the check sets the chance.
        await quietPage.addInitScript(() => { window.chance = 0.25; Math.random = () => window.chance; });
        await quietPage.clock.install();
        await quietPage.goto(`${origin}${prefix}/home`);
        const state = name => quietPage.locator(`.oakley-dock[data-oakley-state=${name}]`).waitFor();
        const pass = async seconds => { await quietPage.clock.fastForward(seconds * 1_000); await quietPage.waitForTimeout(100); };
        const launcher = quietPage.getByRole('button', { name: 'Chat with Oakley', exact: true });
        await state('sleeping');
        await launcher.hover();
        await state('idle');
        await pass(30);
        await launcher.focus();
        await pass(20);
        assert.equal(await quietPage.locator('.oakley-dock').getAttribute('data-oakley-state'), 'idle', 'Using Oakley keeps it awake');
        await pass(46);
        await state('sleeping');
        await launcher.press('Shift');
        await state('idle');
        check('wakes-and-sleeps');
        await quietPage.evaluate(() => { window.chance = 0.75; });
        await pass(46);
        await pass(46);
        await state('bored');
        assert.equal(await quietPage.locator('#oakley-state').textContent(), 'Not connected');
        for (const drawing of ['.ok-bored', '.okp-bored']) assert.equal(await launcher.locator(drawing).count(), 1, `The dock holds ${drawing}`);
        await launcher.press('Shift');
        await state('idle');
        assert.equal(await quietPage.locator('.oakley-dock').getAttribute('data-oakley-reaction'), null, 'Only a sleeping Oakley stretches');
        await pass(46);
        await pass(46);
        await state('bored');
        check('is-bored-instead-of-asleep');

        // Behind another tab even a bored Oakley sleeps at once, and coming back does not wake it; using it does.
        const see = visibility => quietPage.evaluate(value => {
            Object.defineProperty(document, 'visibilityState', { configurable: true, value });
            document.dispatchEvent(new Event('visibilitychange'));
        }, visibility);
        await see('hidden');
        await state('sleeping');
        await launcher.press('Shift');
        await quietPage.waitForTimeout(200);
        assert.equal(await quietPage.locator('.oakley-dock').getAttribute('data-oakley-state'), 'sleeping', 'Oakley does not wake where nobody sees it');
        await see('visible');
        await quietPage.waitForTimeout(200);
        assert.equal(await quietPage.locator('.oakley-dock').getAttribute('data-oakley-state'), 'sleeping', 'Coming back does not wake Oakley');
        await launcher.press('Shift');
        await state('idle');
        check('sleeps-in-a-hidden-tab');
        await quietPage.close();

        // System notifications: a stand-in records them, because a headless browser allows none.
        const context = await browser.newContext({ viewport: { width: 1440, height: 900 }, reducedMotion: 'reduce' });
        const awayPage = await context.newPage();
        opened = awayPage;
        awayPage.on('pageerror', error => errors.push(error.message));
        await awayPage.addInitScript(() => {
            window.away = false;
            window.notices = [];
            document.hasFocus = () => !window.away;
            window.Notification = class extends EventTarget {
                static get permission() { return localStorage.getItem('test-permission') ?? 'default'; }
                static async requestPermission() { localStorage.setItem('test-permission', window.answer); return window.answer; }
                constructor(title, options) { super(); this.title = title; Object.assign(this, options); window.notices.push(this); }
                close() { this.dispatchEvent(new Event('close')); }
            };
        });
        await awayPage.goto(`${origin}${prefix}/home`);
        await awayPage.getByRole('button', { name: 'Try Sample Data' }).click();
        await awayPage.getByRole('heading', { name: 'Portfolio', exact: true }).waitFor();
        await awayPage.locator('nav a[title="Settings"]').click();
        const awaySettings = awayPage.locator('#assistant-settings');
        await awaySettings.locator(':scope > summary').click();
        const option = (label, name) => awaySettings.getByRole('group', { name: label, exact: true }).getByRole('button', { name, exact: true });
        const pressed = (label, name) => awayPage.waitForFunction(([label, name]) => [...document.querySelectorAll(`#assistant-settings [aria-label="${label}"] button`)].find(button => button.textContent.trim() === name)?.getAttribute('aria-pressed') === 'true', [label, name]);
        const notices = () => awayPage.evaluate(() => window.notices.map(({ body, title }) => `${title}: ${body}`));
        await pressed('System notifications', 'OFF');
        await awayPage.evaluate(() => { window.answer = 'denied'; });
        await option('System notifications', 'ON').click();
        await awaySettings.getByRole('alert').getByText('Your browser does not allow notifications from this site.').waitFor();
        await pressed('System notifications', 'OFF');
        assert.deepEqual(await notices(), []);
        await awayPage.evaluate(() => { window.answer = 'granted'; });
        await option('System notifications', 'ON').click();
        await pressed('System notifications', 'ON');
        assert.equal(await awaySettings.getByRole('alert').count(), 0);
        const told = ['Oakley: I will let you know here when you cannot see me.'];
        assert.deepEqual(await notices(), told);
        const pictures = async () => {
            const icon = await awayPage.evaluate(() => window.notices.at(-1).icon);
            const response = await awayPage.request.get(icon);
            assert.equal((await response.body()).subarray(1, 4).toString(), 'PNG', icon);
            return icon;
        };
        assert.match(await pictures(), /\/notification-(?!pixel)[^/]*\.png$/);

        await option('Show Oakley', 'ON').click();
        await awaySettings.getByLabel('Oakley service origin').fill(service.origin);
        await awaySettings.getByLabel('Oakley access bearer').fill(ACCESS);
        await awaySettings.getByRole('button', { name: 'Connect', exact: true }).click();
        await awaySettings.getByText(/^Connected · /).waitFor();
        await option('Allow this agent to receive my messages and what I share', 'ON').click();
        const away = value => awayPage.evaluate(value => { window.away = value; }, value);
        const talk = awayPage.getByRole('region', { name: 'Oakley metadata chat' });
        const composer = awayPage.locator('#oakley-message');
        const tell = async text => { await composer.fill(text); await composer.press('Control+Enter'); };
        const until = async text => {
            told.push(`Oakley: ${text}`);
            await awayPage.waitForFunction(count => window.notices.length >= count, told.length, { timeout: 15_000 });
            assert.deepEqual(await notices(), told);
        };
        await awayPage.getByRole('button', { name: 'Chat with Oakley', exact: true }).click();
        await tell('fixture:general Here');
        await talk.getByText('Fixture general reply.').first().waitFor();
        await awayPage.waitForTimeout(200);
        assert.deepEqual(await notices(), told, 'Oakley sends none while someone is looking');
        await away(true);
        await tell('fixture:general Away');
        await until('Your answer is ready.');
        await tell(`fixture:actions ${JSON.stringify([{ name: 'delete_file', input: { path: PROJECT } }])}`);
        await until('I need your OK before I go on.');
        await talk.getByRole('button', { name: 'Decline', exact: true }).click();
        await until('Your answer is ready.');
        await tell('fixture:provider-error Broken');
        await until('I could not finish. Open the chat to see why.');
        check('notifies-in-the-background');

        // Hidden in Settings while it still works: the notification is the way back.
        await away(false);
        await awayPage.locator('nav a[title="Settings"]').click();
        await tell('fixture:slow While hidden');
        await option('Show Oakley', 'OFF').click();
        await awayPage.locator('.oakley-dock').waitFor({ state: 'detached' });
        await until('Your answer is ready.');
        await awayPage.evaluate(() => window.notices.at(-1).dispatchEvent(new Event('click')));
        await awayPage.locator('.oakley-dock[data-open=true]').waitFor();
        await awayPage.waitForFunction(() => document.activeElement?.id === 'oakley-message');
        assert.equal(await awayPage.evaluate(() => localStorage.getItem('acorn.v1.state.oakley.hidden')), 'true', 'Coming back is for this visit');

        // The picture follows the chosen look, and a browser that no longer allows notifications turns them off.
        await awayPage.locator('#oakley-message').press('Escape');
        await option("Oakley's look", 'Retro').click();
        await option('System notifications', 'OFF').click();
        await pressed('System notifications', 'OFF');
        await option('System notifications', 'ON').click();
        await until('I will let you know here when you cannot see me.');
        assert.match(await pictures(), /\/notification-pixel[^/]*\.png$/);
        await awayPage.evaluate(() => localStorage.setItem('test-permission', 'denied'));
        await awayPage.reload();
        if (!(await awaySettings.evaluate(element => element.open))) await awaySettings.locator(':scope > summary').click();
        await pressed('System notifications', 'OFF');
        await context.close();
        check('notifies-while-hidden');
        assert.deepEqual(errors, []);
        return `${engine}: ${checks.join(', ')} passed`;
    } catch (error) {
        await opened?.screenshot({ path: resolve(output, `${engine}-failure.png`) }).catch(() => {});
        throw error;
    } finally { await browser.close(); }
}
try {
    const engines = [['chromium', chromium], ['webkit', webkit]].filter(([engine]) => !process.env.ACORN_BROWSER_ENGINE || process.env.ACORN_BROWSER_ENGINE === engine);
    const results = await Promise.allSettled(engines.map(([engine, launcher]) => run(engine, launcher)));
    for (const { reason, value } of results) console.log(value ?? reason);
    process.exitCode = results.every(({ status }) => status === 'fulfilled') ? 0 : 1;
} finally { server.close(); await service.stop(); }
