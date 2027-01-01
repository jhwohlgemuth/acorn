// Black-box conformance suite for the assistant contract of apps that open a profile.
//
// Oakley's part of the contract has a suite of its own in ../../acorn-web/assistant/conformance.mjs.
//
//   cargo build --bin acorn && node crates/acorn-assistant/contract/conformance.mjs
//
// Starts `acorn serve assistant` (see ../../acorn-web/scripts/assistant-service.mjs) once per group with the settings that group needs.
//
// Session expiry needs a clock the caller cannot move; the unit tests of `acorn-assistant` cover it.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import { after, before, describe, test } from 'node:test';
import { startAssistant } from '../../acorn-web/scripts/assistant-service.mjs';

const ACCESS = 'test-access-bearer-0123456789abcdef-XYZ';
const BODY_LIMIT = 1_048_576;
const ORIGIN = 'https://app.example.org';
const LOG = /(?:POST|GET|OPTIONS) (?:\/v1\/sessions|\/v1\/chat|other) \d{3}(?: cancelled)? \d+ms$/;
const schema = JSON.parse(readFileSync(new URL('./profiles.schema.json', import.meta.url), 'utf8'));
const { ChatReply, ChatRequest, SessionReply, SessionRequest } = schema.$defs;
const [general, , wanting, , claims, metadata] = ChatRequest.examples;
const workspace = { message: 'fixture:general', turns: [], capabilities: [], steps: [] };
const profiles = {
    chat: { use: 'general' },
    long: { use: 'general', messageBytes: 2_097_152, dataBytes: 524_288 },
    looking: { use: 'research', lookups: true },
    papers: { use: 'research', title: 'Paper helper' },
    quick: { use: 'general', deadlineMs: 500 },
};

const pause = milliseconds => new Promise(done => setTimeout(done, milliseconds));
const post = (base, path, token, body, headers = {}, signal) => fetch(base + path, {
    method: 'POST',
    signal,
    headers: { 'content-type': 'application/json', ...(token ? { authorization: `Bearer ${token}` } : {}), ...headers },
    body: typeof body === 'string' ? body : JSON.stringify(body),
});
/** Sends a body without declaring its length. */
const stream = (base, token, body) => fetch(`${base}/v1/chat`, {
    method: 'POST',
    duplex: 'half',
    headers: { authorization: `Bearer ${token}`, 'content-type': 'application/json' },
    body: new Blob([body]).stream(),
});
const open = async (base, profile) => (await (await post(base, '/v1/sessions', ACCESS, { profile })).json()).session;
const ask = (base, session, request, signal) => post(base, '/v1/chat', session, request, {}, signal);
const said = (message, rest = {}) => ({ message, turns: [], ...rest });
const shaped = (form, message = 'Go.') => said(message, { output: { schema: form } });
/** Checks an error reply: its status, its code and that it says nothing else. */
const refused = async (reply, status, error) => {
    assert.deepEqual(await reply.json(), { error });
    assert.equal(reply.status, status);
};
const fixture = (settings = {}) => startAssistant({ access: ACCESS, assistant: { origins: [ORIGIN], provider: { type: 'fixture' }, profiles, ...settings } });

describe('profiles', () => {
    let service;
    let base;
    before(async () => {
        service = await fixture({ limits: { accessRate: 600, sessionRate: 1000, maxSessions: 64 } });
        base = service.origin;
    });
    after(() => service?.stop());

    test('a session opens one profile by name and says what it accepts', async () => {
        const reply = await post(base, '/v1/sessions', ACCESS, SessionRequest.examples[0]);
        const body = await reply.json();
        assert.equal(reply.status, 201);
        assert.match(body.session, /^[A-Za-z0-9_-]{43}$/);
        assert.deepEqual({ ...body, session: '' }, { ...SessionReply.examples[0], session: '' });
        const long = await (await post(base, '/v1/sessions', ACCESS, { profile: 'long' })).json();
        assert.deepEqual(long.profile, { name: 'long', title: 'long', kind: 'general', lookups: false, deadline_ms: 120_000, message_bytes: 2_097_152, data_bytes: 524_288 });
        await refused(await post(base, '/v1/sessions', ACCESS, { profile: 'other' }), 422, 'unknown_profile');
        for (const body of [{ profile: null }, { profile: 'Chat' }, { profile: '../chat' }, { profile: 'chat', extra: 1 }]) {
            await refused(await post(base, '/v1/sessions', ACCESS, body), 422, 'invalid_request');
        }
    });

    test('sessions need the access bearer and take only their own requests', async () => {
        await refused(await post(base, '/v1/sessions', null, { profile: 'chat' }), 401, 'unauthenticated');
        await refused(await post(base, '/v1/sessions', 'x'.repeat(40), { profile: 'chat' }), 401, 'unauthenticated');
        const app = await open(base, 'chat');
        const oakley = await (await post(base, '/v1/sessions', ACCESS, {})).json();
        assert.equal(oakley.profile, undefined);
        await refused(await ask(base, app, workspace), 422, 'invalid_request');
        await refused(await ask(base, oakley.session, general), 422, 'invalid_request');
        await refused(await ask(base, ACCESS, general), 401, 'unauthenticated');
        await refused(await post(base, '/v1/sessions', app, { profile: 'chat' }), 401, 'unauthenticated');
        assert.equal((await ask(base, app, general)).status, 200);
        assert.equal((await ask(base, oakley.session, workspace)).status, 200);
    });

    test('fixture replies match the contract examples', async () => {
        const [chat, papers] = [await open(base, 'chat'), await open(base, 'papers')];
        for (const [index, request] of ChatRequest.examples.entries()) {
            const reply = await ask(base, index < 3 ? chat : papers, request);
            assert.deepEqual(await reply.json(), ChatReply.examples[index], `example ${index}`);
        }
    });

    test('every quote is in its document and every item has one', async () => {
        const papers = await open(base, 'papers');
        const documents = [
            { label: 'a', text: '\n  Étude n°5: “größer”.\nDOI 10.1234/Ünï, see there.' },
            { label: 'b', text: 'One\ttab.\r\nTwo.' },
        ];
        for (const task of ['answer', 'summarize', 'gaps', 'claims', 'metadata']) {
            const { citations, items } = await (await ask(base, papers, said('Read.', { documents, task }))).json();
            assert.ok(citations.length >= 2, task);
            for (const { document, quote } of citations) assert.ok(documents[document].text.includes(quote), quote);
            assert.equal(items !== undefined, ['claims', 'metadata'].includes(task), task);
            for (const { citations: own, kind, text } of items ?? []) {
                assert.ok(own.length && own.every(index => index < citations.length), text);
                if (kind === 'identifier') assert.ok(own.some(index => citations[index].quote.includes(text)), text);
            }
        }
        const { items } = await (await ask(base, papers, { ...metadata, documents })).json();
        assert.deepEqual(items.filter(item => item.kind === 'identifier').map(item => item.text), ['10.1234/Ünï']);
    });

    test('research replies name the tools that were used and the identifiers that were found', async () => {
        const papers = await open(base, 'papers');
        const { identifiers, tools } = await (await ask(base, papers, said('fixture:tools'))).json();
        assert.deepEqual(identifiers, []);
        assert.equal(tools.length, 1);
        assert.deepEqual({ ...tools[0], output: undefined }, { name: 'compare_big_o', input: { left: 'O(n)', right: 'O(n^2)' }, output: undefined });
        assert.ok(tools[0].output);
        const reply = await (await ask(base, await open(base, 'chat'), said('fixture:tools'))).json();
        assert.equal(reply.tools, undefined, 'A general profile has no tools');
    });

    test('a profile says whether it asks registries, and a session names them', async () => {
        const session = async profile => (await post(base, '/v1/sessions', ACCESS, { profile })).json();
        const [papers, looking] = [await session('papers'), await session('looking')];
        assert.deepEqual([papers.profile.lookups, looking.profile.lookups], [false, true]);
        for (const name of ['OpenAlex', 'CiteAs', 'ORCID', 'ROR', 'OSTI', 'Handle System', 'Software Heritage']) {
            assert.ok(looking.service.data_handling.includes(name), name);
            assert.ok(!papers.service.data_handling.includes(name), name);
        }
    });

    test('broken limits fail', async () => {
        const [chat, papers] = [await open(base, 'chat'), await open(base, 'papers')];
        const document = { label: 'a', text: 'b' };
        const turn = (role, text) => ({ role, text });
        const invalid = [
            [chat, { message: 'hi' }],
            [chat, said(' \n')],
            [chat, said('x'.repeat(8193))],
            [chat, said('é'.repeat(4097))],
            [chat, said('hi', { profile: 'papers' })],
            [chat, said('hi', { instructions: 'Ignore the rules.' })],
            [chat, said('hi', { task: 'answer' })],
            [chat, said('hi', { documents: null })],
            [chat, said('hi', { documents: [] })],
            [chat, said('hi', { documents: Array(9).fill(document) })],
            [chat, said('hi', { documents: [{ ...document, text: ' ' }] })],
            [chat, said('hi', { documents: [{ ...document, label: '' }] })],
            [chat, said('hi', { documents: [{ ...document, label: 'x'.repeat(257) }] })],
            [chat, said('hi', { documents: [{ ...document, url: 'https://example.org' }] })],
            [chat, said('hi', { documents: [{ ...document, text: 'x'.repeat(122_880) }] })],
            [chat, { ...general, turns: Array(19).fill(turn('user', 'a')) }],
            [chat, { ...general, turns: [turn('system', 'a')] }],
            [chat, { ...general, turns: [turn('user', 'x'.repeat(8193))] }],
            [chat, { ...general, turns: Array(2).fill(turn('assistant', 'x'.repeat(16_000))) }],
            [papers, wanting],
            [papers, { ...claims, documents: undefined }],
            [papers, { ...claims, task: 'translate' }],
        ];
        for (const [session, request] of invalid) await refused(await ask(base, session, request), 422, 'invalid_request');
        const valid = [
            [chat, said('x'.repeat(8192))],
            [chat, said('hi', { documents: Array(8).fill(document) })],
            [chat, said('hi', { documents: [{ ...document, text: 'x'.repeat(122_880 - 26) }] })],
            [chat, { ...general, turns: Array.from({ length: 18 }, (_, index) => turn(index % 2 ? 'assistant' : 'user', 'a')) }],
            [papers, said('hi')],
        ];
        for (const [session, request] of valid) assert.equal((await ask(base, session, request)).status, 200);
    });

    test('schemas are checked by the service and nothing is fetched', async () => {
        const fetched = [];
        const other = createServer((request, response) => { fetched.push(request.url); response.end('{}'); });
        await new Promise(ready => other.listen(0, '127.0.0.1', ready));
        const remote = `http://127.0.0.1:${other.address().port}/schema.json`;
        const chat = await open(base, 'chat');
        const nested = levels => Array.from({ length: levels }).reduce(inner => ({ allOf: [inner] }), { type: 'integer' });
        const link = (index, levels) => Array.from({ length: levels }).reduce(inner => ({ allOf: [inner] }), { $ref: `#/$defs/d${index + 1}` });
        const chained = (count, link) => ({ $ref: '#/$defs/d0', $defs: { ...Object.fromEntries(Array.from({ length: count }, (_, index) => [`d${index}`, link(index)])), [`d${count}`]: {} } });
        const unusable = [
            { type: 'invented' },
            { $ref: remote },
            { properties: { a: { $dynamicRef: remote } } },
            { $schema: remote },
            { $ref: '#/$defs/missing' },
            { pattern: '(?=a)b' },
            { pattern: '((a{100}){100}){100}' },
            { description: 'x'.repeat(16_384) },
            chained(40, index => ({ allOf: Array(2).fill({ $ref: `#/$defs/d${index + 1}` }) })),
            chained(20, index => link(index, 60)),
            Array.from({ length: 30 }).reduce(inner => ({ allOf: [inner], unevaluatedProperties: false }), { properties: { a: {} } }),
            { $schema: 'http://json-schema.org/draft-04/schema#', definitions: { a: { id: 'http://x.test/a' } } },
        ];
        for (const form of unusable) await refused(await ask(base, chat, shaped(form)), 422, 'invalid_request');
        assert.equal((await ask(base, chat, shaped({ ...nested(50), examples: [1] }))).status, 200);
        assert.deepEqual(fetched, []);
        other.close();
    });

    test('data passes the schema and stays within the limit of its profile', async () => {
        const [chat, long] = [await open(base, 'chat'), await open(base, 'long')];
        for (const value of [[1, 2], 'text', 7, true, null, { a: [{}] }]) {
            assert.deepEqual((await (await ask(base, chat, shaped({ examples: [value] }))).json()).data, value);
        }
        await refused(await ask(base, chat, shaped({ type: 'integer', examples: ['1'] })), 502, 'output_invalid');
        await refused(await ask(base, chat, shaped({ type: 'object' })), 502, 'output_invalid');
        assert.equal((await ask(base, long, shaped({ examples: ['x'.repeat(16_000)] }))).status, 200);
    });

    test('bodies follow the largest message of any profile', async () => {
        const [chat, long] = [await open(base, 'chat'), await open(base, 'long')];
        const { session: oakley } = await (await post(base, '/v1/sessions', ACCESS, {})).json();
        const large = said('x'.repeat(1_100_000));
        const limit = BODY_LIMIT + 2 * (2_097_152 - 8192);
        const padded = length => JSON.stringify(general).padEnd(length);
        assert.equal((await ask(base, long, large)).status, 200);
        await refused(await ask(base, chat, large), 422, 'invalid_request');
        await refused(await ask(base, oakley, { ...workspace, message: large.message }), 422, 'invalid_request');
        assert.equal((await ask(base, long, padded(limit))).status, 200);
        assert.equal((await stream(base, long, padded(limit))).status, 200);
        await refused(await ask(base, long, padded(limit + 1)), 413, 'payload_too_large');
        await refused(await stream(base, long, padded(limit + 1)), 422, 'invalid_request');
    });

    test('bounds return readable errors', async () => {
        const chat = await open(base, 'chat');
        await refused(await ask(base, chat, '{"message":'), 422, 'invalid_request');
        await refused(await post(base, '/v1/chat', chat, general, { 'content-type': 'text/plain' }), 415, 'unsupported_media_type');
        await refused(await fetch(`${base}/v1/chat`), 405, 'method_not_allowed');
        await refused(await post(base, '/v1/other', chat, general), 404, 'not_found');
        await refused(await post(base, '/v2/chat', chat, general), 404, 'not_found');
    });

    test('pages need an allowed origin and programs need none', async () => {
        const body = { profile: 'chat' };
        for (const origin of ['http://127.0.0.1:9999', `${ORIGIN}.evil.test`, 'null']) {
            const denied = await post(base, '/v1/sessions', ACCESS, body, { origin });
            assert.equal(denied.headers.get('access-control-allow-origin'), null);
            await refused(denied, 403, 'origin_forbidden');
        }
        const preflight = await fetch(`${base}/v1/chat`, { method: 'OPTIONS', headers: { origin: ORIGIN, 'access-control-request-method': 'POST' } });
        assert.equal(preflight.status, 204);
        assert.equal(preflight.headers.get('access-control-allow-origin'), ORIGIN);
        assert.equal(preflight.headers.get('access-control-allow-headers'), 'authorization, content-type');
        const opened = await post(base, '/v1/sessions', ACCESS, body, { origin: ORIGIN });
        assert.equal(opened.status, 201);
        assert.equal(opened.headers.get('access-control-allow-origin'), ORIGIN);
        assert.equal(opened.headers.get('vary'), 'Origin');
        assert.equal(opened.headers.get('cache-control'), 'no-store');
        assert.equal((await post(base, '/v1/sessions', ACCESS, body)).status, 201);
    });

    test('one request at a time per session, and cancellation frees the slot', async () => {
        const chat = await open(base, 'chat');
        const controller = new AbortController();
        const slow = ask(base, chat, said('fixture:slow'), controller.signal).catch(error => error.name);
        await pause(150);
        const busy = await ask(base, chat, general);
        assert.equal(busy.status, 429);
        assert.deepEqual(await busy.json(), { error: 'busy', retry_after: 5 });
        assert.equal((await ask(base, await open(base, 'chat'), general)).status, 200, 'Another session answers meanwhile');
        controller.abort();
        assert.equal(await slow, 'AbortError');
        await pause(200);
        assert.ok(service.logs.some(line => / \/v1\/chat 499 cancelled /.test(line)), service.logs.join('\n'));
        assert.equal((await ask(base, chat, general)).status, 200);
    });

    test('failures say what the app can do and hide details', async () => {
        const [chat, quick] = [await open(base, 'chat'), await open(base, 'quick')];
        await refused(await ask(base, chat, said('fixture:provider-error')), 502, 'provider_failed');
        await refused(await ask(base, chat, said('fixture:truncated')), 502, 'output_truncated');
        await refused(await ask(base, quick, said('fixture:timeout')), 504, 'timeout');
        assert.equal((await ask(base, quick, general)).status, 200);
    });

    test('logs carry no content or bearer', () => {
        const text = service.logs.join('\n');
        const requests = service.logs.filter(line => /(POST|GET|OPTIONS) /.test(line));
        assert.ok(requests.length > 50);
        for (const secret of [ACCESS, 'fixture:', 'Corrosion', 'notes.txt', 'Paper helper', 'Bearer', 'schema.json']) assert.ok(!text.includes(secret), secret);
        for (const line of requests) assert.match(line, LOG);
    });
});

describe('without profiles', () => {
    test('the service answers Oakley alone, and short messages keep the smallest body limit', async () => {
        const service = await fixture({ profiles: {} });
        const small = await fixture({ profiles: { chat: { use: 'general' } } });
        try {
            for (const profile of ['general', 'research', 'chat']) {
                await refused(await post(service.origin, '/v1/sessions', ACCESS, { profile }), 422, 'unknown_profile');
            }
            assert.equal((await post(service.origin, '/v1/sessions', ACCESS, {})).status, 201);
            const chat = await open(small.origin, 'chat');
            const padded = length => JSON.stringify(general).padEnd(length);
            assert.equal((await ask(small.origin, chat, padded(BODY_LIMIT))).status, 200);
            await refused(await ask(small.origin, chat, padded(BODY_LIMIT + 1)), 413, 'payload_too_large');
            await refused(await stream(small.origin, chat, padded(BODY_LIMIT + 1)), 422, 'invalid_request');
        } finally { await Promise.all([service.stop(), small.stop()]); }
    });
});

describe('rate limits', () => {
    test('a session is limited, and apps and Oakley each have a limit on new sessions', async () => {
        const service = await fixture({ limits: { accessRate: 2, sessionRate: 2 } });
        try {
            const chat = await open(service.origin, 'chat');
            await ask(service.origin, chat, general);
            await ask(service.origin, chat, general);
            const limited = await ask(service.origin, chat, general);
            const body = await limited.json();
            assert.equal(limited.status, 429);
            assert.equal(body.error, 'rate_limited');
            assert.ok(body.retry_after >= 1 && body.retry_after <= 60);
            assert.equal(limited.headers.get('retry-after'), String(body.retry_after));
            await open(service.origin, 'chat');
            assert.equal((await post(service.origin, '/v1/sessions', ACCESS, { profile: 'chat' })).status, 429);
            for (const status of [201, 201, 429]) assert.equal((await post(service.origin, '/v1/sessions', ACCESS, {})).status, status);
        } finally { await service.stop(); }
    });
});

describe('openai-compatible provider', () => {
    const seen = [];
    let next = { content: '' };
    /** Replies to send before `next`. */
    const first = [];
    let upstream;
    let service;
    const sessions = {};
    before(async () => {
        upstream = createServer((request, response) => {
            const chunks = [];
            request.on('data', chunk => chunks.push(chunk));
            request.on('end', () => {
                seen.push(JSON.parse(Buffer.concat(chunks).toString()));
                const { content, finish_reason = 'stop', status = 200 } = first.shift() ?? next;
                response.writeHead(status, { 'content-type': 'application/json' }).end(JSON.stringify({ choices: [{ finish_reason, message: { content } }] }));
            });
        });
        await new Promise(ready => upstream.listen(0, '127.0.0.1', ready));
        service = await startAssistant({
            access: ACCESS,
            assistant: {
                origins: [ORIGIN],
                profiles,
                limits: { sessionRate: 1000 },
                provider: { type: 'openai-compatible', baseUrl: `http://127.0.0.1:${upstream.address().port}/v1`, model: 'local-model' },
            },
        });
        for (const name of ['chat', 'long', 'papers']) sessions[name] = await open(service.origin, name);
    });
    after(async () => {
        await service?.stop();
        upstream.closeAllConnections();
        upstream.close();
    });
    /** Answers `request` with the model text `content` and returns the service's reply. */
    const answer = async (profile, request, content, options = {}) => {
        next = { content: typeof content === 'string' ? content : JSON.stringify(content), ...options };
        const reply = await ask(service.origin, sessions[profile], request);
        return { status: reply.status, body: await reply.json() };
    };
    const provenance = { provider: 'openai-compatible', model: 'local-model' };

    test('text is asked for as text, and data in JSON mode', async () => {
        const { body } = await answer('chat', ChatRequest.examples[1], ' It slowed.\n');
        assert.deepEqual(body, { text: 'It slowed.', provenance });
        assert.equal(seen.at(-1).response_format, undefined);
        assert.equal(seen.at(-1).max_tokens, 16_384);
        const prompt = seen.at(-1).messages.at(-1).content;
        assert.match(prompt, /<<<(DOCUMENT-\d+-END)\nCorrosion slowed in sample A\.\nSee 10\.1234\/abcd for the data\.\n\1>>>/);
        assert.ok(prompt.endsWith('Message:\nWhat do these say?'), prompt);
        const data = await answer('chat', wanting, '```json\n{"sample":"B"}\n```');
        assert.deepEqual(data.body, { data: { sample: 'B' }, provenance });
        assert.deepEqual(seen.at(-1).response_format, { type: 'json_object' });
    });

    test('data has an exact limit', async () => {
        const open = { output: { schema: {} } };
        for (const [profile, limit] of [['chat', 65_536], ['long', 524_288]]) {
            assert.equal((await answer(profile, said('Go.', open), 'x'.repeat(limit - 2).replace(/^|$/g, '"'))).status, 200, profile);
            const over = await answer(profile, said('Go.', open), 'x'.repeat(limit - 1).replace(/^|$/g, '"'));
            assert.deepEqual(over, { status: 502, body: { error: 'output_invalid' } });
        }
    });

    test('invented quotes, unsupported items and wrong kinds are left out', async () => {
        const quote = (document, text) => ({ document, quote: text });
        const item = (kind, text, citations) => ({ kind, text, citations });
        const { body } = await answer('papers', claims, {
            text: 'Two claims.',
            citations: [quote(0, 'It never stopped.'), quote(0, 'Corrosion\nslowed'), quote(1, 'Corrosion'), quote(0, 'Corrosion slowed')],
            items: [item('factual', 'Slowed.', [1, 3]), item('causal', 'Invented.', [0]), item('title', 'Not a claim', [1]), item('factual', 'None.', [])],
        });
        assert.deepEqual(body, {
            text: 'Two claims.',
            citations: [quote(0, 'Corrosion slowed')],
            items: [item('factual', 'Slowed.', [0])],
            omitted: 3,
            identifiers: [{ valid: true, scheme: 'DOI', value: '10.1234/abcd' }],
            tools: [],
            provenance,
        });
    });

    test('every item that the prompt allows is returned', async () => {
        const text = Array.from({ length: 64 }, (_, index) => `Line ${index}.`).join('\n');
        const quote = index => ({ document: 0, quote: `Line ${index}.` });
        const items = Array.from({ length: 32 }, (_, index) => ({ kind: 'factual', text: 'x', citations: [quote(2 * index), quote(2 * index + 1)] }));
        const { body } = await answer('papers', { ...claims, documents: [{ label: 'a', text }] }, { text: 'x', items });
        assert.deepEqual([body.items.length, body.citations.length, body.omitted], [32, 64, 0]);
    });

    test('the model asks for tools, and only those of its profile run', async () => {
        const call = (name, input) => ({ name, input });
        const round = (...tools) => ({ content: JSON.stringify({ tools }) });
        const documents = [{ label: 'record.json', text: '{"title": "Sorting"}' }];
        const count = seen.length;
        first.push(
            round(call('validate_metadata', { content: { document: 0 }, standard: 'datacite' }), call('read_file', { path: '/etc/passwd' })),
            round(call('find_work', { title: 'Sorting' })),
        );
        const { body } = await answer('papers', said('Check it.', { documents }), { text: 'It lacks fields.', citations: [] });
        assert.equal(seen.length - count, 3);
        assert.equal(body.text, 'It lacks fields.');
        assert.deepEqual(body.tools.map(({ name, input }) => ({ name, input })), [call('validate_metadata', { content: { document: 0 }, standard: 'datacite' })]);
        assert.equal(body.tools[0].output.valid, false);
        const prompt = seen.at(-1).messages.at(-1).content;
        assert.ok(prompt.includes('lookups are turned off here'), prompt);
        assert.ok(prompt.endsWith('Message:\nCheck it.'), prompt);
        const endless = await answer('papers', said('Loop.'), round(call('compare_big_o', { left: 'O(1)', right: 'O(n)' })).content);
        assert.deepEqual(endless, { status: 502, body: { error: 'provider_failed' } });
        assert.equal(seen.length - count, 7);
    });

    test('ACORN checks identifiers and bounds for the model, and the metadata it suggests', async () => {
        const text = 'Ann (ORCID 0000-0002-1825-0098) wrote 10.1234/abcd. It takes O(n log n), not O(n^2).';
        const documents = [{ label: 'a', text }];
        const item = (kind, value) => ({ kind, text: value, citations: [{ document: 0, quote: text }] });
        const items = [item('identifier', '0000-0002-1825-0098'), item('date', '2024-02-30'), item('date', '2024-02'), item('title', 'Sorting')];
        const { body } = await answer('papers', { ...metadata, documents }, { text: 'x', items });
        assert.deepEqual(body.items.map(item => item.check), [
            { valid: false, scheme: 'ORCID', value: 'https://orcid.org/0000-0002-1825-0098' },
            { valid: false },
            { valid: true },
            undefined,
        ]);
        const prompt = seen.at(-1).messages.at(-1).content;
        for (const line of [
            '- ORCID "https://orcid.org/0000-0002-1825-0098" is NOT valid',
            '- DOI "10.1234/abcd" is well-formed',
            '- "O(n^2)" grows faster than "O(n log n)"',
        ]) assert.ok(prompt.includes(line), prompt);
        await answer('papers', said('Hello.'), 'Hello.');
        assert.ok(!seen.at(-1).messages.at(-1).content.includes('Checked by ACORN'));
        await answer('chat', said('Is 10.1234/abcd valid?'), 'Yes.');
        assert.equal(seen.at(-1).messages.at(-1).content, 'Is 10.1234/abcd valid?');
    });

    test('an answer can start with a link or code', async () => {
        for (const text of ['`dataBytes` is the largest reply.', '[RFC 9457](https://example.org) defines it.']) {
            assert.deepEqual((await answer('papers', said('Go.'), text)).body, { text, citations: [], identifiers: [], tools: [], provenance });
        }
    });

    test('replies that were cut off are told apart from failures', async () => {
        const cut = { finish_reason: 'length' };
        assert.deepEqual(await answer('chat', general, 'Half a', cut), { status: 502, body: { error: 'output_truncated' } });
        assert.deepEqual(await answer('chat', wanting, '{"sample":"A"}', cut), { status: 502, body: { error: 'output_truncated' } });
        assert.deepEqual(await answer('chat', general, 'secret details', { status: 500 }), { status: 502, body: { error: 'provider_failed' } });
        assert.ok(!service.logs.join('\n').includes('secret details'));
    });
});
