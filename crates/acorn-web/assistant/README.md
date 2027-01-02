# ACORN assistant service

The service that Oakley talks to in the browser and, when the user chooses it, in ACORN Desktop. It holds the model credentials, checks every request against the [contract](contract.md), and answers from one configured provider. The [transport decision](transport-decision.md) explains why it exists, and the [hosting decision](hosting-decision.md) how it is built and started. The [acceptance worksheet](acceptance.md) records what was observed on Linux and Windows, with a live model and with installed agents.

It is Rust code in the [`acorn-assistant`](../../acorn-assistant/README.md) crate, built into the `acorn` command. The host needs no Node or npm.

## Run it

```sh
acorn serve assistant
```

Every setting has a default. The service listens on `127.0.0.1:8787`, sends messages to `llama3.1:8b` in Ollama on the same computer, and accepts the published web app and ACORN Desktop. For a page from another address, add it as `--origin`. For fixed test replies without a model, use `--provider fixture`. The terminal shows the service origin and access bearer to enter in Oakley's settings. Oakley exchanges the bearer for a session and keeps both in page memory only.

[Oakley's assistant service](../../../docs/src/cli-reference/commands/serve.md#oakleys-assistant-service) covers Ollama and hosted providers. acornd can [keep the service running](../../../docs/src/cli-reference/commands/daemon.md#run-oakleys-assistant-service).

## Settings

Settings come from the `assistant` section of the ACRE configuration, and flags replace the matching ones. The hosting decision lists every [field, rule and default](hosting-decision.md#acre-fields).

| Flag | Setting |
| --- | --- |
| `--bind` | `bind` |
| `--origin`, repeated for more | `origins` |
| `--provider` | `provider.type` |
| `--base-url` | `provider.baseUrl` |
| `--model` | `provider.model` |
| `--agent` | `provider.agent` |
| `--executable` | `provider.executable` |
| `--provider-key-file` | `provider.key` |
| `--access-file` | `access` |
| `--privacy-notice` | `privacyNotice` |

`limits` has no flags. Secrets are read from a file or an environment variable, never from a flag or the configuration itself. Callers cannot choose the provider, its URL, the model or the key. Configuration errors name the setting, never its value.

## Behavior

- **CORS:** only a listed `Origin` gets `Access-Control-Allow-Origin`; any other `Origin` gets 403, preflight included. Requests without `Origin` (command-line tools and ACORN Desktop) still need a bearer. Every reply sends `Vary: Origin` and `Cache-Control: no-store`.
- **Limits:** a `Content-Length` over 1 MiB gets a readable 413 before the body is read. Bodies are checked against every field and byte limit in the contract; anything else is 422.
- **Connections:** a connection that sends no complete request headers for 10 seconds is closed. At most 200 are open at once; later ones wait for a free place.
- **Sessions:** one request at a time per session (`429 busy`), a per-minute rate (`429 rate_limited` with `retry_after`), and idle expiry. Nothing is stored between requests except the in-memory session.
- **Workspace actions:** the service passes the workspace context and capabilities to the model and returns the actions it asks for. It names the ones it refuses, such as actions the page did not offer, and never runs one. Each round of actions is a request, so it counts toward the session rate.
- **Cancellation:** a closed connection aborts the provider call and frees the session. A request that passes the deadline returns 504.
- **Agent:** `acp` starts the configured agent for each request without its tools, and stops it when the request ends. See [Installed agents](hosting-decision.md#installed-agents).
- **Provider:** `openai-compatible` asks for a JSON answer with grounding and diagnostic references, with `max_tokens` set to 8,192, so that one action can reach its 32,768-byte limit at about four characters per token. An endpoint that answers 400 is asked again without JSON mode, then with 4,096 tokens, for models that write or hold less. A reply cut off at that bound (`finish_reason: "length"`) is a provider failure, never a partial answer, so a runaway model ends quickly instead of holding the session until the deadline. Endpoints that reject `max_tokens`, such as OpenAI reasoning models that want `max_completion_tokens`, are not supported. References outside what the browser sent are dropped; a `diagnostic` answer left with none becomes `general`. Plain text becomes a `general` answer. Provider errors become `502 provider_failed` with no provider text.
- **Logs:** one line per request with method, route, status and duration. No message, file content, bearer or key.

## Check and test

```sh
cargo nextest run -p acorn-assistant --features server
cargo build --bin acorn
node crates/acorn-web/assistant/conformance.mjs
```

`conformance.mjs` checks the contract from outside, over HTTP. It starts `acorn serve assistant` with the fixture provider and with a stand-in for an OpenAI-compatible provider. To check a fixture service that is already running, pass its origin, the file with its access bearer and one of its allowed browser origins:

```sh
node crates/acorn-web/assistant/conformance.mjs http://127.0.0.1:8787 /path/to/access-bearer http://127.0.0.1:8080
```

The script and the browser checks below use `target/debug/acorn`; set `ACORN_BINARY` to use another build. They need Node, but the service does not.

### Browser acceptance

The [browser spec](../README.md#browser-specs) `assistant` drives Oakley against this service in a release build. It starts the fixture service on loopback with that page as the only allowed origin, in Chromium and WebKit (`--project` picks one; `ACORN_CHROMIUM_PATH` and `ACORN_WEBKIT_PATH` point at other browser builds):

```sh
# build made with WEB_BASE_PATH=/
npm --prefix crates/acorn-web exec -- playwright test -c crates/acorn-web/playwright.config.mjs --project=chromium --project=webkit browser/assistant.spec
# build made with WEB_BASE_PATH=/acorn
ACORN_WEB_BASE_PATH=acorn npm --prefix crates/acorn-web exec -- playwright test -c crates/acorn-web/playwright.config.mjs --project=chromium --project=webkit browser/assistant.spec
```

It checks: no request before Connect; the refused bearer; consent over the exact projection; grounded fixture replies; decline with no draft; accept, revalidate and download while the source fingerprint and projection stay byte-identical; tampered replies refused (stale edit, foreign fingerprint, an extra key, nine edits, an unknown diagnostic, an oversized replacement); cancellation; provider error, timeout and outage; that the manual graph still works afterwards; and that the WebMCP registrations and a readability call are unchanged after chat. It also checks the network trace (only `/v1/sessions` and `/v1/chat`, session bearer, no cookie or referrer, no native call, every page request under the base path) and that service logs carry no message or bearer. Evidence goes to `target/assistant-acceptance/<base>/`: `evidence.json`, an accessibility-tree snapshot of the panel, the downloaded draft and a screenshot for each engine.

`crates/acorn-web/scripts/oakley-actions-smoke.mjs` takes the public folder and the build's base path and checks Oakley at work in both engines. The fixture asks for exactly the actions in the message, such as `fixture:actions [{"name":"open_page","input":{"page":"graph"}}]`. It checks what a request carries for the portfolio, for an open project and with sharing off; that every WebMCP tool and workspace action is offered; drawn code and diagrams; that the chat follows replies; edits that are saved or discarded; questions before deleting; the ASPECT card; skills; notes after a reload; the dock at each edge and on a phone; and that Oakley wakes and sleeps. Screenshots go to `target/oakley-actions/`. `make desktop-ui-test` runs it too.

A live model is opt in and never runs in CI. Set `ACORN_ASSISTANT_LIVE=1` with `ACORN_ASSISTANT_BASE_URL`, `ACORN_ASSISTANT_MODEL` and `ACORN_ASSISTANT_PROVIDER_KEY` (omit the key for a loopback model). To answer through an installed agent instead, set `ACORN_ASSISTANT_AGENT` to `claude`, `codex`, `copilot` or `opencode`; `ACORN_ASSISTANT_MODEL` is then optional. `ACORN_ASSISTANT_PRIVACY_NOTICE` and `ACORN_ASSISTANT_DEADLINE_MS` are optional. The run asks about a finding, a fix and an off-topic question, and writes the replies and their grounding to `live-evidence.json` for review instead of asserting fixture text.

Use an instruction-tuned chat model: a base model cannot follow the JSON answer format. A page reaches a loopback service only from a loopback page or an HTTPS page; Chromium then asks for Local Network Access, and WebKit (Safari) blocks it as mixed content, so Safari users need an HTTPS service.
