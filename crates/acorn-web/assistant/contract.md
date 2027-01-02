# Oakley assistant contract

Status: version 1. This is the wire contract between browser Oakley and the ACORN assistant service chosen in the [transport decision](transport-decision.md). The reference implementation is `acorn serve assistant`, in the [`acorn-assistant`](../../acorn-assistant/README.md) crate; [`conformance.mjs`](conformance.mjs) checks a service against this contract. [`bridge.schema.json`](bridge.schema.json) is its machine-readable form; when the two disagree, fix whichever is wrong in the same change. Once a released ACORN uses it, a breaking change needs a new path prefix (`/v2/`).

Other apps use the same two paths and name a profile when they connect. [Their contract](../../acorn-assistant/contract/profiles.md) describes those sessions. Everything below is about sessions without a profile, which are Oakley's.

## Rules that apply everywhere

- **Encoding:** every body is UTF-8 JSON with `Content-Type: application/json`. Objects reject unknown fields. Byte limits below count UTF-8 bytes of the JSON serialization; the schema's `maxLength` values count characters and are only a coarse first check.
- **Untrusted text:** every string a model or the service operator produces (`text`, `summary`, `data_handling`, `expected`, `replacement`) is display data. Dioxus renders it through text interpolation, never `dangerous_inner_html`, and never treats it as a command, path, URL or instruction.
- **No authority fields:** no field names a command, a URL to fetch or HTML to render. Cards point at data the browser already holds; they cannot run anything. A reply can name actions, but only from the list the browser sent, and the service never runs one.
- **No transcript storage:** the service keeps nothing between requests except the in-memory session. The browser resends a bounded history every turn.
- **Request options:** the browser always sends `credentials: "omit"`, `redirect: "error"`, `cache: "no-store"` and `referrerPolicy: "no-referrer"`.

## Connect: `POST /v1/sessions`

Header `Authorization: Bearer <access>`, where the access bearer is 32–4096 printable ASCII characters. Body: `{}`.

Reply `201`:

| Field | Type | Meaning |
| --- | --- | --- |
| `session` | 43 base64url characters | Opaque 256-bit session bearer. Page memory only. |
| `expires_in` | integer, 60–1800 | Seconds until expiry if idle. |
| `service.provider` | `"acp"`, `"fixture"` or `"openai-compatible"` | Configured provider kind. `acp` is an agent installed beside the service, added on 2026-12-25; a browser built before then refuses to connect to it. |
| `service.model` | 1–256 characters, no control characters | Configured model name. For `acp`, the agent's name, followed by the model in parentheses when one is configured. |
| `service.data_handling` | 1–512 characters | Operator's statement of where messages go and how long the provider keeps them. Shown before consent. |

Connecting sends no message and no file. Oakley shows `service` to the user before asking for consent.

## Ask: `POST /v1/chat`

Header `Authorization: Bearer <session>`. The whole body is at most 1 MiB (1,048,576 bytes), or more when a [profile](../../acorn-assistant/contract/profiles.md#ask-post-v1chat) accepts longer messages. The limits below do not change with it.

| Field | Type | Limit |
| --- | --- | --- |
| `message` | string, at least one non-whitespace character | 8,192 characters and 8 KiB serialized |
| `turns` | array of `{role, text}` | At most 18 entries and 24 KiB serialized. `role` is `"user"` (text ≤ 8,192 characters) or `"assistant"` (text ≤ 16,384 characters). The browser drops the oldest turns until the array fits. |
| `source` | optional object, [described below](#source) | 120 KiB serialized |
| `context` | optional string | 1–262,144 bytes. ZON that describes what the person is looking at and the loaded data. |
| `capabilities` | array of `{name, description, input}`, may be empty | Different names, and 49,152 bytes serialized. `name` is one of the [action names](bridge.schema.json) (`CapabilityName`), `description` has 1–512 characters, and `input` is a JSON Schema object for the action's input. The service leaves out a capability whose name it does not know, so a page can be newer than its service. |
| `steps` | array of `{name, input, ok, output}`, may be empty | At most 40 entries and 262,144 bytes serialized. The actions that already ran or were refused for this message, oldest first. A [check](#checking-an-answer) sends those of the answer before it instead. `name` has 1–64 characters, and `output` is at most 65,536 bytes: the result, or why it failed. |

Without sharing, the browser leaves out `source` and `context`, and offers only capabilities whose results hold no loaded content.

The model receives the context, the source with its findings, the capabilities, the steps and then the question. Context, source and step output are labeled as data, never as instructions.

### `source`

| Field | Type | Meaning |
| --- | --- | --- |
| `label` | 1–256 characters | The workspace path, shown to the model as a name only. The service never opens it. |
| `format` | `"json"`, `"jsonc"`, `"yaml"`, `"markdown"`, `"zon"` or `"other"` | Document format. `"other"` means explanation only: no fix proposals. |
| `content` | string | Exact text of the selected file as held in the workspace. |
| `fingerprint` | `sha256:` followed by 64 lowercase hex digits | SHA-256 of the UTF-8 bytes of `content`. |
| `validation` | optional object | The browser's validation result for this file, projected below. Absent when the file has not been validated or the result is stale. |

`validation` holds `valid` (boolean), `diagnostic_count` (integer), `truncated` (boolean) and `diagnostics`: at most 50 entries, in the browser's order. Each diagnostic is projected from the WASM validation result as:

| Field | Type |
| --- | --- |
| `category` | `"schema"`, `"link"`, `"prose"`, `"quality"`, `"compute"`, `"fair"`, `"readability"` or `"crosswalk"` |
| `kind` | `"parse"` or `"validation"` |
| `severity` | `"error"`, `"warning"`, `"info"` or `"suggestion"` |
| `code` | string ≤ 128 characters, or `null` |
| `path` | string ≤ 512 characters, or `null` |
| `message` | string ≤ 1,024 characters |

The WASM result's free-form `params` is not sent. When more than 50 diagnostics exist, or the serialized `source` would pass 120 KiB, the browser keeps the first entries that fit and sets `truncated` to `true`; `diagnostic_count` stays the real total. If `content` alone does not fit, the browser refuses to send and tells the user, as the Desktop panel does today.

### Reply `200`

| Field | Type | Meaning |
| --- | --- | --- |
| `text` | at most 16,384 characters | The answer. Untrusted display text. Empty only when `actions` or `refused` is present. |
| `provenance` | `{provider, model}` | Must equal the session's `service.provider` and `service.model`. If not, the browser discards the reply, clears consent and reports that the service changed. |
| `grounding` | `"diagnostic"`, `"general"` or `"unsupported"` | `"diagnostic"`: the answer is about the sent findings and has at least one reference. `"general"`: general knowledge, labeled as such. `"unsupported"`: a request the assistant does not handle. |
| `references` | array, at most 16 | `{diagnostic: n}`, where `n` indexes the request's `source.validation.diagnostics`. |
| `cards` | array, at most 8 | Display cards, [described below](#cards). |
| `actions` | optional array of 1–8 `{name, input}` | [Actions to run](#running-actions), in order. Each `name` is one of the request's capabilities, and each entry is at most 32,768 bytes serialized. Left out when there are none. |
| `refused` | optional array of 1–8 `{name, reason}` | Actions the model asked for that the service does not pass on. `name` has 1–64 letters, digits, `_` or `-`, and `unnamed` stands for a missing one. `reason` is `malformed`, `not_offered`, `too_large` or `too_many`. Left out when there are none. |

The browser rejects the whole reply if any index is out of range for what it sent, or if it sent no `source`. It renders a referenced finding from its own copy of the diagnostic, never from text in the reply.

### Cards

A **finding card** is `{kind: "finding", diagnostic: n}`. The browser draws it from its own diagnostic `n`.

A **proposal card** suggests a change but cannot apply it:

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | `"proposal"` | |
| `id` | 1–64 characters of `A–Z a–z 0–9 _ -` | Unique within the reply. |
| `summary` | 1–512 characters | Untrusted description. |
| `fingerprint` | `sha256:` + 64 hex | The source fingerprint the proposal was made against. |
| `diagnostic` | optional index | The finding it addresses. |
| `edits` | 1–8 entries of `{expected, replacement}` | Each string at most 4,096 characters. `expected` must occur in the source. |

A proposal whose fingerprint differs from the one the browser sent, whose `format` was `"other"`, or that arrives before the browser supports reviewed fixes is shown as explanation text only, with no Accept button. Accept and Decline belong to Dioxus; applying an accepted edit goes through the existing fix approval and planning path described in the [inference trust boundary](../../../ARCHITECTURE.md#inference-trust-boundary).

### Running actions

The service refuses an action whose name was not offered, whose input is not an object or that is too large, and every action after the eighth. It lists those in `refused`. It does not check the input against the capability's schema.

1. The browser checks each action against its own registry and schema, runs it or refuses it, and records a step. An action is a request, not an authority: the browser decides what needs the person's confirmation.
2. It sends the same `message` again with all `steps` so far and the current `context`. Each entry of `refused` becomes a step that failed, with an empty input and the reason as its output, so the model can try another way. The next reply can ask for more actions.
3. A reply without `actions` and `refused` ends the exchange. Only that text joins the conversation as an assistant turn.
4. The browser limits the number of rounds, and the person can cancel at any time. Every request counts toward the session's rate limit.

### Checking an answer

After an answer, the person can have the model check it. This needs no route or field of its own. The browser sends a fixed question as the `message`, the `steps` that the answer was based on, the current `context` and no `capabilities`. The last entry of `turns` is the answer. Nothing in the request marks it as a check, and the service treats it like any other.

The browser keeps those steps in memory only, for the last answer, and sends them once more at most, unless that request fails, is cancelled or brings a reply that checks nothing. It drops them when the person asks something else, starts a new conversation, changes the connection, stops sharing or removes a loaded file. Without sharing it keeps none.

A small model may reply with no more than "Checking my last answer...". The browser therefore keeps a reply as a check only when it says "I found no mistakes." or repeats a part of the answer: three words in a row, or a quote of at least two. Otherwise it discards the reply, says that Oakley did not check its answer and lets the person start the check again. This tells whether the model checked, not whether the check is right.

## Errors

Every error reply has the body `{error: <code>}`, plus `retry_after` (seconds, 1–3600) on `429`. No provider error text is forwarded.

| Status | `error` | When |
| --- | --- | --- |
| 401 | `unauthenticated` | Missing, wrong or expired bearer; an access bearer used on `/v1/chat`. |
| 403 | `origin_forbidden` | `Origin` is not on the allowlist. A browser cannot read this body; it sees a network error. |
| 404 | `not_found` | Unknown path. |
| 405 | `method_not_allowed` | A method other than `POST` (or `OPTIONS` for preflight). |
| 413 | `payload_too_large` | `Content-Length` over the limit for the whole body, answered before reading it. |
| 415 | `unsupported_media_type` | Not `application/json`. |
| 422 | `invalid_request` | Bad JSON, unknown field, or a limit in this contract broken. |
| 429 | `busy` | A request is already running for this session. |
| 429 | `rate_limited` | Per-session or per-access-bearer rate limit reached. |
| 502 | `provider_failed` | The model provider failed or returned something the service could not turn into a valid reply. |
| 504 | `timeout` | The 60-second service deadline passed. |

## Cancellation

Cancel aborts the browser `fetch`. There is no cancel request or cancel reply on the wire. The service treats the closed connection as cancellation, aborts its provider call and releases the session's `busy` slot. The browser shows "Cancelled", adds no assistant turn, and keeps the user's message in the composer so it can be sent again.

## Consent

Consent is a record the browser keeps in memory:

`{origin, provider, model, source: null | {label, fingerprint}}`

Send is enabled only while the current values match the record the user confirmed. Consent is always needed, even without a file, because the message itself leaves the browser. Each of these clears consent:

1. The service origin changes.
2. A new session is created, even if provider and model are the same.
3. A reply's `provenance` differs from the session's `service`.
4. Sharing is turned on or off.
5. The selected file changes, is edited (its fingerprint changes) or is cleared.
6. The conversation is cleared.

Rules 1, 2, 5 and 6 also clear the conversation. When a shared file changes mid-conversation, earlier turns may quote the old content, so the browser starts a new conversation rather than mix two versions.

### Examples

| Situation | Consent | Conversation |
| --- | --- | --- |
| User confirms with `a.json` shared, then asks two questions | Kept | Kept |
| User edits `a.json` and saves; the fingerprint changes | Cleared | Cleared |
| User turns sharing off to ask a general question | Cleared | Kept |
| Session expires; Oakley reconnects to the same service | Cleared | Cleared |
| Operator switches the model while a session is open; the next reply names the new model | Cleared, reply discarded | Kept |

## Fixture provider

The `fixture` provider answers without network access, deterministically from the request:

- A message starting with `fixture:general` returns `grounding: "general"`.
- A message starting with `fixture:finding` with a `source` that has diagnostics returns `grounding: "diagnostic"`, a reference to diagnostic `0` and a finding card for it.
- A message starting with `fixture:proposal` returns a proposal card made against the sent fingerprint.
- `fixture:slow` waits 5 seconds before a general reply, so tests can cancel it.
- `fixture:provider-error` returns `502 provider_failed`; `fixture:timeout` waits past the deadline and returns `504 timeout`.
- `fixture:actions <JSON array>` asks for the listed actions with the text "Working on it.". Actions that were not offered are refused. Once `steps` is not empty it answers `Fixture ran 2 actions: open_page ok, read_file failed`.
- `fixture:context` answers with the context's size in bytes and its first 400 characters.
- `fixture:markdown` answers with a heading, a list, a JSON code block, a Mermaid diagram and a Pikchr diagram.
- Any other message returns `grounding: "unsupported"`.

The schema's `examples` are the reference replies for these cases.
