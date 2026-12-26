# Browser chat service boundary

Status: accepted on 2026-12-13. This record decides how Oakley's browser chat reaches a model. The [assistant contract](contract.md) turns it into a frozen wire format.

**Amended on 2026-12-24:** the [hosting decision](hosting-decision.md) replaces the Node service host below with a Rust service in its own crate, started by `acorn serve assistant`. The boundary, authentication, origins and contract are unchanged, and model calls still stay out of `acorn-server`.

**Amended on 2026-12-25:** ACORN Desktop can now connect to the same service. The owner chose this so that Desktop Oakley can offer reviewed changes and save them. The Desktop item below replaces the original one, which kept the service out of Desktop.

## Decision

Oakley in the browser talks to a small, separately deployed **ACORN assistant service**. The browser never talks to a model provider directly.

- **Service host:** a Node 22 process with no runtime dependencies. It uses `node:http` and the global `fetch`. Source is TypeScript, type-checked with `tsc --noEmit` and run through Node's built-in type stripping. On 2026-12-13, local Node 22.23.5 ran a `.ts` file without flags. It lives in `crates/acorn-web/assistant/` and is deployed per private-network deployment, like the GitLab bot. It can also run on loopback for development and smoke tests. A static Pages build cannot host it, and no public URL is required.
- **Authentication:** each deployment has one **access bearer** of 32–4096 printable ASCII characters. The user pastes it into Oakley's settings. The browser exchanges it for a short-lived **session bearer** through `POST /v1/sessions`. Every chat request carries the session bearer, never the access bearer. Both stay in page memory only: no storage, cookies or URLs. The service keeps sessions in memory, with a 30-minute idle expiry and one request in flight per session. All browser requests use `credentials: "omit"`, `redirect: "error"`, `cache: "no-store"` and `referrerPolicy: "no-referrer"`.
- **Origins:** the service has an exact allowlist of browser origins. It echoes `Access-Control-Allow-Origin` only for a single matching `Origin` header and answers every other origin with 403, including on preflight. It allows only `POST` with the `authorization` and `content-type` headers and always sends `Vary: Origin` and `Cache-Control: no-store`. Root and `/acorn/` builds served from the same host share one origin, so allowing that origin covers both base paths.
- **Model provider:** the service operator configures one provider, either `fixture` or `openai-compatible` (since 2026-12-25 also [`acp`](hosting-decision.md#installed-agents), an agent installed beside the service). An `openai-compatible` provider has a base URL (HTTPS, or HTTP on loopback), an allowlist of models and an optional key. The first release uses only the Chat Completions API (`/v1/chat/completions`), which hosted providers and local runtimes such as Ollama share. The key comes from an environment variable or file on the service host. It never reaches the browser, a reply or a log. Callers cannot supply a provider URL.
- **Discovery:** the user types the service origin into Oakley's browser settings. It is checked the same way the bot observer checks origins (`assets/remote.js`): an exact HTTPS origin, or an HTTP loopback origin, without credentials, path, query or fragment. Nothing about the service is built into the Pages bundle, and nothing is requested until the user acts.
- **Cancellation:** Cancel aborts the browser `fetch`. The service treats a closed connection as cancellation and aborts its call to the provider through an `AbortSignal`. A 60-second service timeout cancels in the same way. There is no separate cancel endpoint.
- **Fixture transport:** the `fixture` provider returns deterministic replies without network access. CI and the browser smoke tests run the service on loopback with this provider. Fixtures must cover a normal reply, a delayed reply (for cancellation), a provider error and a timeout.
- **Desktop:** Desktop keeps its native ACP, endpoint and Needle routes and adds the service as a fourth connection, with the same contract, consent, reply checks, proposals and draft as the browser.
  - The page's CSP stays as it was: `connect-src` allows only `'self'` and IPC. The page hands each request to the native `ask_service` command, which sends it.
  - The command accepts only `/v1/sessions` and `/v1/chat`, on an exact HTTPS origin or an HTTP loopback origin. It refuses redirects, limits both bodies to 256 KiB, stops after 75 seconds and cancels with the other native chat requests. With **Offline** on, it reaches loopback only.
  - The request carries no `Origin` header, which the service already accepts from callers other than browsers. The bearer still authorizes every request. The Desktop setup steps list the service's own origin, because the service requires at least one and that one serves no page.
  - Both bearers stay in page memory, as in the browser. They are not saved in the protected credential store.

## Options compared

| | Authenticated service (chosen) | Browser straight to a loopback model |
| --- | --- | --- |
| Provider key | Held on the service host | Hosted providers would need a key in the browser, which the plan forbids; works only for local models without a key |
| Request limits | The service enforces size, turn, rate and time limits on a fixed contract | The page talks to a general model API that it can't limit |
| CORS | Exact allowlist under ACORN's control | Depends on the runtime's settings (for Ollama, the `OLLAMA_ORIGINS` environment variable); each user must configure it |
| Grounding and later fixes | Space for a read-only context projection and a nonexecuting fix adapter | Nowhere to put them except the page |
| Static Pages build | Works through an origin the user enters | Works only for one local model on one machine |
| Precedent | Same pattern as the GitLab bot observation stream: exact origins, dedicated bearer, refused redirects | None |

A Rust route in `acorn-server` was considered and rejected for this release. That server exposes ACORN APIs with native authority behind a bearer token. Putting model calls there mixes model-reply handling with that authority. It would also replace the TypeScript service the assistant plan already scopes.

## Exercised sketch

A throwaway sketch, not committed, was run on 2026-12-13 at `0492bffc` with the current uncommitted tree. It used Node 22.23.5 and Playwright 1.65.0 Chromium. It implemented the boundary above: exact-origin CORS, the access-to-session exchange, a bounded JSON body, the fixture provider and cancellation on disconnect. Pages were served from one allowed and one disallowed loopback origin.

| Check | Observed |
| --- | --- |
| Create a session with no bearer, or with the wrong access bearer | 401, readable by the allowed page |
| Create a session with the access bearer | 201 with an opaque 256-bit session bearer |
| Send chat with the access bearer instead of a session bearer | 401 |
| Send a valid chat request | 200 `{text, provenance: {provider, model}}` |
| Send an unknown field (`tools`) | 422 |
| Send a 200 KiB body | The service logged 413, but the browser saw a network `TypeError`, because the service cut off the upload |
| Abort a delayed fixture request after 300 ms | The browser saw `AbortError`; the service recorded the request as cancelled; the next request on the same session got 200 |
| Request from a disallowed origin | Preflight got 403; the browser saw `TypeError`; the `POST` never reached the service |
| Service log | Only route and status: no message, context or bearer text |

**Finding for the service build:** to return a readable 413, check `Content-Length` before reading the body. Don't cut off the upload. The browser should also refuse oversized input before sending, as the Desktop panel already does at 128 KiB of context.

## Contract

The [assistant contract](contract.md) and its [JSON Schema](bridge.schema.json) replace the draft requirements this record first listed. The draft's free-form `context` became a typed `source` object with a SHA-256 fingerprint, the 160 KiB body is split into fixed budgets, and replies gained grounding labels, diagnostic references and display cards.

## Not supported in this release

- Streamed replies. A complete reply is enough for working chat; streaming can be added later if the contract allows it.
- The Responses API, more than one provider per deployment, and choosing a provider per request.
- Provider keys or provider URLs in the browser, or calls from the browser straight to a provider.
- Cookie, OAuth or per-user account login. Access is one shared bearer per deployment.
- A service URL built into the Pages bundle, auto-discovery, or configuration through query strings.
- Saving bearers, sessions or transcripts anywhere.
- Model tool calls or any write capability.

## Not yet observed

- The sketch tested only a loopback page calling a loopback service, both over HTTP. Calling a loopback or private-network service from the public HTTPS Pages origin may hit browser local-network permission prompts or mixed-content rules, and Chromium and WebKit may differ. It must be observed at both base paths before that deployment is claimed to work.
- No live provider was called. An optional live-provider smoke test outside CI is still to be run.
