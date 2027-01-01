// Tests of the client against a stand-in service, which can misbehave as the real one never does.
//
//   node --test crates/acorn-assistant/client/acorn-assistant.test.mjs
import assert from 'node:assert/strict';
import { createServer } from 'node:http';
import { after, before, beforeEach, test } from 'node:test';
import { AssistantError, connect } from './acorn-assistant.mjs';

const SERVICE = { provider: 'fixture', model: 'm', data_handling: 'Nothing leaves this computer.' };
const PROFILE = { name: 'chat', title: 'Chat', kind: 'general', deadline_ms: 1000, message_bytes: 8192, data_bytes: 65_536 };
const provenance = { provider: 'fixture', model: 'm' };
let answers;
let profile;
let seen;
let server;
let origin;
before(async () => {
    server = createServer((request, response) => {
        const chunks = [];
        request.on('data', chunk => chunks.push(chunk));
        request.on('end', () => {
            const body = JSON.parse(Buffer.concat(chunks).toString());
            seen.push({ path: request.url, headers: request.headers, body });
            const session = { session: 's'.repeat(43), expires_in: 1800, service: SERVICE, profile };
            const [status, reply] = request.url === '/v1/sessions' ? [201, session] : answers.shift() ?? [200, { text: `Reply to ${body.message.slice(0, 20)}`, provenance }];
            if (status) response.writeHead(status, { 'content-type': 'application/json' }).end(typeof reply === 'string' ? reply : JSON.stringify(reply));
        });
    });
    await new Promise(ready => server.listen(0, '127.0.0.1', ready));
    origin = `http://127.0.0.1:${server.address().port}`;
});
beforeEach(() => {
    answers = [];
    profile = PROFILE;
    seen = [];
});
after(() => {
    server.closeAllConnections();
    server.close();
});
const open = async (changes = {}) => {
    profile = { ...PROFILE, ...changes };
    const assistant = await connect({ origin, access: 'access-bearer', profile: profile.name });
    assistant.allow();
    return assistant;
};
const fails = (promise, code, rest = {}) => assert.rejects(promise, error => {
    assert.ok(error instanceof AssistantError, String(error));
    assert.equal(error.code, code);
    for (const [name, value] of Object.entries(rest)) assert.equal(error[name], value, name);
    return true;
});
const sent = () => seen.filter(({ path }) => path === '/v1/chat');

test('connecting sends the profile name alone and shows where messages go', async () => {
    const assistant = await connect({ origin: `${origin}/ignored?path`, access: 'access-bearer', profile: 'chat' });
    assert.equal(seen.length, 1);
    assert.deepEqual(seen[0].body, { profile: 'chat' });
    assert.equal(seen[0].headers.authorization, 'Bearer access-bearer');
    assert.deepEqual([assistant.service, assistant.profile, assistant.allowed], [SERVICE, PROFILE, false]);
    assert.ok(!JSON.stringify(assistant).includes('s'.repeat(43)), 'The session bearer is out of reach');
    await fails(connect({ origin, access: 'a', profile: 'other' }), 'invalid_reply');
});

test('requests carry no cookie, referrer or cached copy and follow no redirect', async context => {
    const fetched = context.mock.method(globalThis, 'fetch');
    await (await open()).ask({ message: 'Hello' });
    assert.equal(fetched.mock.callCount(), 2);
    for (const { arguments: [, options] } of fetched.mock.calls) {
        const { cache, credentials, redirect, referrerPolicy } = options;
        assert.deepEqual([cache, credentials, redirect, referrerPolicy], ['no-store', 'omit', 'error', 'no-referrer']);
    }
});

test('nothing is sent before the person allows it', async () => {
    const assistant = await connect({ origin, access: 'a', profile: 'chat' });
    await fails(assistant.ask({ message: 'Hello' }), 'not_allowed');
    assert.deepEqual(sent(), []);
    assistant.allow();
    assert.equal((await assistant.ask({ message: 'Hello' })).text, 'Reply to Hello');
    assert.equal(sent()[0].headers.authorization, `Bearer ${'s'.repeat(43)}`);
});

test('the bearer goes only to this computer or over HTTPS', async () => {
    for (const unsafe of ['http://example.org', 'http://127.0.0.1.example.org', 'ftp://127.0.0.1', 'not a URL']) {
        await assert.rejects(connect({ origin: unsafe, access: 'a', profile: 'chat' }), TypeError, unsafe);
    }
});

test('only good replies join the conversation', async () => {
    const assistant = await open();
    answers = [[502, { error: 'provider_failed' }], undefined, [502, { error: 'output_truncated' }], undefined];
    await fails(assistant.ask({ message: 'one' }), 'provider_failed', { status: 502 });
    await assistant.ask({ message: 'two' });
    await fails(assistant.ask({ message: 'three' }), 'output_truncated');
    await assistant.ask({ message: 'four' });
    const turns = [{ role: 'user', text: 'two' }, { role: 'assistant', text: 'Reply to two' }];
    assert.deepEqual(sent().map(({ body }) => body.turns), [[], [], turns, turns]);
    assistant.clear();
    await assistant.ask({ message: 'five' });
    assert.deepEqual(sent().at(-1).body.turns, []);
});

test('old turns are dropped to keep the limits', async () => {
    const assistant = await open();
    for (let index = 0; index < 12; index += 1) await assistant.ask({ message: `question ${index}` });
    const { turns } = sent().at(-1).body;
    assert.equal(turns.length, 18);
    assert.equal(turns[0].text, 'question 2');
    assistant.clear();
    for (let index = 0; index < 4; index += 1) await assistant.ask({ message: `${index}${'é'.repeat(5000)}` });
    const long = sent().at(-1).body.turns;
    assert.deepEqual(long.filter(({ role }) => role === 'user').map(({ text }) => text[0]), ['1', '2'], 'Bytes count, not characters');
    await assistant.ask({ message: 'x'.repeat(8193) });
    await assistant.ask({ message: 'after' });
    const after = sent().at(-1).body.turns;
    assert.ok(after.every(({ text }) => text.length <= 8192) && after.at(-2).text.startsWith('3'), 'A message too long for a turn is left out with its reply');
});

test('data joins the conversation as JSON', async () => {
    const assistant = await open();
    answers = [[200, { data: { sample: 'A' }, provenance }], undefined, [200, { text: 'No data', provenance }]];
    const output = { schema: { type: 'object' } };
    assert.deepEqual((await assistant.ask({ message: 'one', output })).data, { sample: 'A' });
    await assistant.ask({ message: 'two' });
    assert.deepEqual(sent().at(-1).body.turns[1], { role: 'assistant', text: '{"sample":"A"}' });
    await fails(assistant.ask({ message: 'three', output }), 'invalid_reply');
});

test('a lost session or another model ends permission', async () => {
    for (const [answer, code] of [
        [[401, { error: 'unauthenticated' }], 'unauthenticated'],
        [[200, { text: 'x', provenance: { ...provenance, model: 'other' } }], 'service_changed'],
        [[200, { text: 'x' }], 'service_changed'],
    ]) {
        const assistant = await open();
        answers = [answer];
        await fails(assistant.ask({ message: 'one' }), code);
        assert.equal(assistant.allowed, false);
        assistant.allow();
        assert.equal(assistant.allowed, false, 'A new session needs new permission');
        const before = sent().length;
        await fails(assistant.ask({ message: 'two' }), 'unauthenticated');
        assert.equal(sent().length, before);
    }
});

test('errors say when to try again', async () => {
    const assistant = await open();
    answers = [[429, { error: 'busy', retry_after: 5 }], [200, 'not JSON'], [500, {}]];
    await fails(assistant.ask({ message: 'one' }), 'busy', { retryAfter: 5, status: 429 });
    await fails(assistant.ask({ message: 'one' }), 'invalid_reply', { status: 200 });
    await fails(assistant.ask({ message: 'one' }), 'invalid_reply', { status: 500 });
    await fails(connect({ origin: 'http://127.0.0.1:1', access: 'a', profile: 'chat' }), 'unreachable');
    assert.equal(assistant.allowed, true);
});

test('cancelling rejects with the reason of the signal', async () => {
    const assistant = await open();
    answers = [[0]];
    const controller = new AbortController();
    const asking = assistant.ask({ message: 'one', signal: controller.signal });
    setTimeout(() => controller.abort(), 50);
    await assert.rejects(asking, { name: 'AbortError' });
    await assert.rejects(assistant.ask({ message: 'two', signal: controller.signal }), { name: 'AbortError' });
    assert.equal(sent().length, 1);
    await assistant.ask({ message: 'three' });
    assert.deepEqual(sent().at(-1).body.turns, []);
});

test('the client waits a little longer than the profile', async () => {
    const assistant = await open({ deadline_ms: -4700 });
    answers = [[0]];
    const began = Date.now();
    await fails(assistant.ask({ message: 'one' }), 'timeout');
    assert.ok(Date.now() - began >= 250);
});

test('a request that the browser gives up is a timeout', async context => {
    const assistant = await open();
    let now = 0;
    let wait = 60_000;
    context.mock.method(performance, 'now', () => now);
    context.mock.method(globalThis, 'fetch', async () => {
        now += wait;
        throw new TypeError('Load failed');
    });
    await fails(assistant.ask({ message: 'Hello' }), 'timeout');
    wait = 1000;
    await fails(assistant.ask({ message: 'Hello' }), 'unreachable');
});

test('quotes must be in the documents that were sent', async () => {
    const assistant = await open({ name: 'papers', kind: 'research' });
    const documents = [{ label: 'a', text: 'It slowed.' }];
    const reply = (citations, items) => [200, { text: 'x', citations, identifiers: [], tools: [], ...(items ? { items } : {}), provenance }];
    const good = { document: 0, quote: 'slowed' };
    const item = citations => ({ kind: 'factual', text: 'x', citations });
    answers = [reply([good], [item([0])])];
    assert.equal((await assistant.ask({ message: 'm', documents, task: 'claims' })).items.length, 1);
    for (const bad of [
        reply([{ document: 1, quote: 'slowed' }]),
        reply([{ document: 0, quote: 'stopped' }]),
        reply([{ document: 0, quote: '' }]),
        reply([good], [item([1])]),
        reply([good], [item([])]),
        [200, { text: 'x', provenance }],
    ]) {
        answers = [bad];
        await fails(assistant.ask({ message: 'm', documents }), 'invalid_reply');
    }
});

test('a conversation cleared during a request stays cleared', async () => {
    const assistant = await open();
    const asking = assistant.ask({ message: 'one' });
    await new Promise(done => setTimeout(done));
    assistant.clear();
    await asking;
    await assistant.ask({ message: 'two' });
    assert.deepEqual(sent().at(-1).body.turns, []);
});
