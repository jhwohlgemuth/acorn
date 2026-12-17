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
- **Provider:** `openai-compatible` asks for a JSON answer with grounding and diagnostic references. References outside what the browser sent are dropped; a `diagnostic` answer left with none becomes `general`. Plain text becomes a `general` answer. Provider errors become `502 provider_failed` with no provider text.
- **Logs:** one line per request with method, route, status and duration. No message, file content, bearer or key.

## Check and test

```sh
npm ci --ignore-scripts
npm run check   # tsc --noEmit
npm test        # node --test with the fixture provider and a fake OpenAI-compatible upstream
```
