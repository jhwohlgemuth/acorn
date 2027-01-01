// Client for apps that talk to the ACORN assistant service, `acorn serve assistant`. Copy this file into your app; it needs nothing else.
//
//   const assistant = await connect({ origin: 'http://127.0.0.1:8787', access, profile: 'general' });
//   // Show assistant.service.data_handling, and call allow() once the person agrees to send.
//   assistant.allow();
//   const { text } = await assistant.ask({ message: 'Hello' });
//
// Every string in a reply was written by a model or copied from a document. Show it as text, never as HTML.
// The contract is https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-assistant/contract/profiles.md

/**
 * @typedef {{ label: string, text: string }} Document
 * @typedef {'answer' | 'summarize' | 'gaps' | 'claims' | 'metadata'} Task
 * @typedef {{ document: number, quote: string }} Citation
 * @typedef {{ valid: boolean, scheme?: string, value?: string }} Check
 * @typedef {{ kind: string, text: string, citations: number[], check?: Check }} Item
 * @typedef {{ name: string, input: unknown, output?: unknown, source?: string }} ToolUse
 * @typedef {{ provider: string, model: string, data_handling: string }} Service
 * @typedef {{ name: string, title: string, kind: 'general' | 'research', lookups: boolean, deadline_ms: number, message_bytes: number, data_bytes: number }} Profile
 * @typedef {{ text?: string, data?: unknown, citations?: Citation[], items?: Item[], omitted?: number, identifiers?: Check[], tools?: ToolUse[], provenance: { provider: string, model: string } }} Reply
 * @typedef {{ message: string, documents?: Document[], output?: { schema: object }, task?: Task, signal?: AbortSignal }} Question
 * @typedef {object} Assistant
 * @property {boolean} allowed Whether `ask` may send. It ends with the session.
 * @property {Profile} profile The profile and its limits.
 * @property {Service} service Where messages go. Show `data_handling` before you ask for permission.
 * @property {() => void} allow Record that the person agreed to send.
 * @property {(question: Question) => Promise<Reply>} ask Send a message with the conversation so far.
 * @property {() => void} clear Start a new conversation in the same session.
 */

/** Time given to the service to report its own deadline, in milliseconds. */
const GRACE = 5000;
/** Longest wait for a session, in milliseconds. */
const CONNECT = 15_000;
/** A request that fails after this many milliseconds was given up by the browser or a proxy. Safari does so after about a minute. */
const PATIENCE = 55_000;
const MAX_TURNS = 18;
const TURNS_BYTES = 24_576;
/** Longest earlier message and reply, in characters. */
const TURN_TEXT = { user: 8192, assistant: 16_384 };

/**
 * Reason that `connect` or `ask` failed.
 *
 * `code` is an error code of the contract, or one of these:
 * - `not_allowed`: call `allow` first.
 * - `unreachable`: the service is not running, or it does not allow this page's origin. A browser does not say which.
 * - `service_changed`: the reply came from another provider or model than the person agreed to, so it was discarded.
 * - `invalid_reply`: the reply does not keep to the contract.
 */
export class AssistantError extends Error {
    /**
     * @param {string} code
     * @param {{ cause?: unknown, retryAfter?: number, status?: number }} [details]
     */
    constructor(code, { cause, retryAfter, status } = {}) {
        super(`The assistant service did not answer: ${code}`, { cause });
        this.name = 'AssistantError';
        this.code = code;
        /** Seconds to wait before trying again, for `busy` and `rate_limited`. */
        this.retryAfter = retryAfter;
        this.status = status;
    }
}

/** Drops the oldest exchanges until the conversation fits in a request. */
const trimmed = turns => {
    const fits = turns.length <= MAX_TURNS && new TextEncoder().encode(JSON.stringify(turns)).length <= TURNS_BYTES;
    return fits ? turns : trimmed(turns.slice(2));
};
/** The turns that a good answer adds. An exchange with a text too long for a turn is left out as a whole. */
const exchange = (message, { data, text = JSON.stringify(data) }) => {
    const turns = [{ role: 'user', text: message }, { role: 'assistant', text }];
    return turns.every(turn => [...turn.text].length <= TURN_TEXT[turn.role]) ? turns : [];
};
/** Whether a reply has the form that the request asked for and quotes only what was sent. */
const isExpected = (reply, { documents = [], output }, { kind }) => {
    const isText = typeof reply.text === 'string' && reply.text !== '';
    const { citations, identifiers, items = [], tools } = reply;
    const isQuoted = ({ document, quote }) => typeof quote === 'string' && quote !== '' && Boolean(documents[document]?.text.includes(quote));
    const isCited = item => Array.isArray(item.citations) && item.citations.length > 0 && item.citations.every(index => index in citations);
    const isEvident = () => [citations, identifiers, items, tools].every(Array.isArray) && citations.every(isQuoted) && items.every(isCited);
    if (output) return 'data' in reply;
    return isText && (kind !== 'research' || isEvident());
};
/** Sends one request without cookies, a referrer or a cached copy, and returns the JSON reply. */
const post = async (url, bearer, body, limit, signal) => {
    const timeout = AbortSignal.timeout(limit);
    const started = performance.now();
    let response;
    let reply;
    try {
        response = await fetch(url, {
            method: 'POST',
            headers: { authorization: `Bearer ${bearer}`, 'content-type': 'application/json' },
            body: JSON.stringify(body),
            cache: 'no-store',
            credentials: 'omit',
            redirect: 'error',
            referrerPolicy: 'no-referrer',
            signal: signal ? AbortSignal.any([signal, timeout]) : timeout,
        });
        reply = await response.json();
    } catch (cause) {
        if (signal?.aborted) throw signal.reason;
        const isOverdue = timeout.aborted || (!response && performance.now() - started >= PATIENCE);
        if (isOverdue) throw new AssistantError('timeout', { cause });
        throw new AssistantError(response ? 'invalid_reply' : 'unreachable', { cause, status: response?.status });
    }
    if (!response.ok) throw new AssistantError(reply?.error ?? 'invalid_reply', { retryAfter: reply?.retry_after, status: response.status });
    return reply;
};
/** Returns the service's origin. The bearer goes only to this computer or over HTTPS. */
const checked = origin => {
    const url = new URL(origin);
    const isLocal = ['127.0.0.1', '[::1]', 'localhost'].includes(url.hostname);
    if (url.protocol !== 'https:' && !(url.protocol === 'http:' && isLocal)) throw new TypeError('The service needs HTTPS unless it runs on this computer.');
    return url.origin;
};

/**
 * Open a session with one of the operator's profiles. This sends no message.
 *
 * The bearers stay inside the returned object. Keep the access bearer out of storage, URLs and your page's source.
 *
 * @param {{ origin: string, access: string, profile: string }} options `origin` is the service's own, and `access` the bearer it prints.
 * @returns {Promise<Assistant>}
 */
export const connect = async ({ origin, access, profile: name }) => {
    const base = checked(origin);
    const opened = await post(`${base}/v1/sessions`, access, { profile: name }, CONNECT);
    const { profile, service } = opened;
    if (!opened.session || profile?.name !== name || !service?.data_handling) throw new AssistantError('invalid_reply');
    let session = opened.session;
    let allowed = false;
    let turns = [];
    const close = () => {
        session = null;
        allowed = false;
        turns = [];
    };
    return Object.freeze({
        get allowed() { return allowed; },
        profile,
        service,
        allow: () => { allowed = session !== null; },
        ask: async ({ message, documents, output, task, signal }) => {
            if (session === null) throw new AssistantError('unauthenticated');
            if (!allowed) throw new AssistantError('not_allowed');
            signal?.throwIfAborted();
            const before = turns;
            const request = { message, turns, documents, output, task };
            const reply = await post(`${base}/v1/chat`, session, request, profile.deadline_ms + GRACE, signal).catch(error => {
                if (error.code === 'unauthenticated') close();
                throw error;
            });
            const { model, provider } = reply?.provenance ?? {};
            if (model !== service.model || provider !== service.provider) {
                close();
                throw new AssistantError('service_changed');
            }
            if (!isExpected(reply, request, profile)) throw new AssistantError('invalid_reply');
            // A conversation that was cleared while the service answered stays cleared.
            if (turns === before) turns = trimmed([...turns, ...exchange(message, reply)]);
            return reply;
        },
        clear: () => { turns = []; },
    });
};
