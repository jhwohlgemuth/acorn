# ACORN assistant service

The service that browser Oakley talks to. It holds the model credentials, checks every request against the [version 1 contract](contract.md), and answers from one configured provider. The [transport decision](transport-decision.md) explains why it exists.

It runs on Node 22.18 or later with no runtime dependencies. Node runs the TypeScript sources directly by stripping types.

## Run it

```sh
cd crates/acorn-web/assistant
ACORN_ASSISTANT_ACCESS_FILE=/path/to/access-bearer \
ACORN_ASSISTANT_ORIGINS=http://127.0.0.1:8080 \
node server/main.ts
```

The service listens on `127.0.0.1:8787` by default. In Oakley's browser settings, enter the service origin and the access bearer. Oakley exchanges the bearer for a session and keeps both in page memory only.

## Settings

| Variable | Default | Meaning |
| --- | --- | --- |
| `ACORN_ASSISTANT_ACCESS` or `ACORN_ASSISTANT_ACCESS_FILE` | required | Deployment access bearer, 32–4096 printable ASCII characters. Prefer the file form. |
| `ACORN_ASSISTANT_ORIGINS` | required | Comma-separated exact browser origins: HTTPS, or HTTP on `127.0.0.1`, `[::1]` or `localhost`. No path. Root and `/acorn/` builds on one host share an origin. |
| `ACORN_ASSISTANT_PROVIDER` | `fixture` | `fixture` or `openai-compatible`. |
| `ACORN_ASSISTANT_MODEL` | `fixture-1` for the fixture | Model name sent to the provider and shown to the user. |
| `ACORN_ASSISTANT_DATA_HANDLING` | fixture statement | Up to 512 characters telling users where messages go and how long the provider keeps them. Required for `openai-compatible`. |
| `ACORN_ASSISTANT_BASE_URL` | none | For `openai-compatible`: the API base, such as `https://api.example.com/v1` or `http://127.0.0.1:11434/v1` for Ollama. HTTPS, or HTTP on loopback. The service calls `<base>/chat/completions`. |
| `ACORN_ASSISTANT_PROVIDER_KEY` or `ACORN_ASSISTANT_PROVIDER_KEY_FILE` | none | Optional provider key. Sent only to the provider. |
| `ACORN_ASSISTANT_HOST`, `ACORN_ASSISTANT_PORT` | `127.0.0.1`, `8787` | Listen address. |
| `ACORN_ASSISTANT_SESSION_SECONDS` | `1800` | Idle session expiry, 60–1800. |
| `ACORN_ASSISTANT_DEADLINE_MS` | `60000` | Per-request deadline, up to 60 seconds. |
| `ACORN_ASSISTANT_MAX_SESSIONS` | `256` | Sessions held in memory; the oldest idle one is dropped when full. |
| `ACORN_ASSISTANT_SESSION_RATE` | `20` | Chat requests per session per minute. |
| `ACORN_ASSISTANT_ACCESS_RATE` | `30` | New sessions per minute for the deployment. |

Callers cannot choose the provider, its URL, the model or the key. Configuration errors name the setting, never its value.

## Behavior

- **CORS:** only a listed `Origin` gets `Access-Control-Allow-Origin`; any other `Origin` gets 403, preflight included. Requests without `Origin` (command-line tools) still need a bearer. Every reply sends `Vary: Origin` and `Cache-Control: no-store`.
- **Limits:** a `Content-Length` over 160 KiB gets a readable 413 before the body is read. Bodies are checked against every field and byte limit in the contract; anything else is 422.
- **Sessions:** one request at a time per session (`429 busy`), a per-minute rate (`429 rate_limited` with `retry_after`), and idle expiry. Nothing is stored between requests except the in-memory session.
- **Cancellation:** a closed connection aborts the provider call and frees the session. A request that passes the deadline returns 504.
- **Provider:** `openai-compatible` asks for a JSON answer with grounding and diagnostic references, with `max_tokens` set to 4,096 (the 16,384-character reply limit at about four characters per token). A reply cut off at that bound (`finish_reason: "length"`) is a provider failure, never a partial answer, so a runaway model ends quickly instead of holding the session until the deadline. Endpoints that reject `max_tokens`, such as OpenAI reasoning models that want `max_completion_tokens`, are not supported. References outside what the browser sent are dropped; a `diagnostic` answer left with none becomes `general`. Plain text becomes a `general` answer. Provider errors become `502 provider_failed` with no provider text.
- **Logs:** one line per request with method, route, status and duration. No message, file content, bearer or key.

## Check and test

```sh
npm ci --ignore-scripts
npm run check   # tsc --noEmit
npm test        # node --test with the fixture provider and a fake OpenAI-compatible upstream
```

### Browser acceptance

`crates/acorn-web/scripts/assistant-smoke.mjs` drives Oakley against this service in a release build. It takes the public folder and the build's base path, starts the fixture service on loopback with that page as the only allowed origin, and runs Chromium and WebKit (`ACORN_BROWSER_ENGINE=chromium|webkit` picks one; `ACORN_CHROMIUM_PATH` and `ACORN_WEBKIT_PATH` point at other browser builds):

```sh
node crates/acorn-web/scripts/assistant-smoke.mjs target/dx/acorn-web/release/web/public          # build made with WEB_BASE_PATH=/
node crates/acorn-web/scripts/assistant-smoke.mjs target/dx/acorn-web/release/web/public /acorn   # build made with WEB_BASE_PATH=/acorn
```

It checks: no request before Connect; the refused bearer; consent over the exact projection; grounded fixture replies; decline with no draft; accept, revalidate and download while the source fingerprint and projection stay byte-identical; tampered replies refused (stale edit, foreign fingerprint, an extra key, nine edits, an unknown diagnostic, an oversized replacement); cancellation; provider error, timeout and outage; that the manual graph still works afterwards; and that the WebMCP registrations and a readability call are unchanged after chat. It also checks the network trace (only `/v1/sessions` and `/v1/chat`, session bearer, no cookie or referrer, no native call, every page request under the base path) and that service logs carry no message or bearer. Evidence goes to `target/assistant-acceptance/<base>/`: `evidence.json`, an accessibility-tree snapshot of the panel, the downloaded draft and a screenshot for each engine.

A live model is opt in and never runs in CI. Set `ACORN_ASSISTANT_LIVE=1` with `ACORN_ASSISTANT_BASE_URL`, `ACORN_ASSISTANT_MODEL` and `ACORN_ASSISTANT_PROVIDER_KEY` (omit the key for a loopback model). The run asks about a finding, a fix and an off-topic question, and writes the replies and their grounding to `live-evidence.json` for review instead of asserting fixture text.

Use an instruction-tuned chat model: a base model cannot follow the JSON answer format. A page reaches a loopback service only from a loopback page or an HTTPS page; Chromium then asks for Local Network Access, and WebKit (Safari) blocks it as mixed content, so Safari users need an HTTPS service.
