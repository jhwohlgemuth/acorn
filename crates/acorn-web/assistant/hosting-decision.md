# Assistant service hosting

Status: accepted on 2026-12-24. This record decides how the Oakley assistant service is built, configured and started. It amends the service-host choice in the [transport decision](transport-decision.md). The [assistant contract](contract.md) and its [JSON Schema](bridge.schema.json) do not change.

## Decision

The service is Rust code in a new crate, `acorn-assistant`, built into the `acorn` binary. Hosts need no Node or npm. The owner chose this on 2026-12-18 over shipping a Node runtime and over keeping Node as a prerequisite.

The reason the transport decision gave for rejecting a Rust route still holds: model calls stay out of `acorn-server`, which holds native ACORN authority. So:

- `acorn-assistant` depends on neither `acorn-server` nor the operation registry.
- acornd runs the service as a separate child process, `acorn serve assistant`, never inside its own listeners.

## Crate layout

| Module | Feature | Contents |
| --- | --- | --- |
| `contract` | `alloc` | Request and reply types, limits, request parsing, `Answer` checks |
| `proposal` | `alloc` | Edit application, proposal checks, mapping model proposals to cards |
| `fixture` | `alloc` | Deterministic answers; delays are returned as data, so the module does no waiting |
| `readiness` | `alloc` | The readiness line, written by the command and read by acornd |
| `config` | `server` | `ServiceConfig`: ACRE values plus overrides, with secrets read from files or the environment |
| `server` | `server` | axum routes, sessions, CORS, rate limits, deadline, logging |
| `provider` | `server` | The fixture and OpenAI-compatible providers, and the interface an agent implements |

`alloc` builds for `wasm32-unknown-unknown`. `server` is host-only and is on in the `acorn` binary. Each module with tests is a `name/mod.rs` with a `name/tests.rs`, as `AGENTS.md` requires.

## ACRE fields

```jsonc
{
  "assistant": {
    "bind": "127.0.0.1:8787",
    "origins": ["https://acorn.ornl.gov"],
    "provider": {
      "type": "openai-compatible",
      "baseUrl": "http://127.0.0.1:11434/v1",
      "model": "llama3.1:8b",
      "key": { "file": "~/.config/acorn/assistant-provider.key" }
    },
    "access": { "env": "${ACORN_ASSISTANT_ACCESS}" },
    "privacyNotice": "Messages go to Ollama on this computer.",
    "limits": { "sessionSeconds": 1800, "deadlineMs": 60000, "maxSessions": 256, "sessionRate": 20, "accessRate": 30 }
  },
  "daemon": { "assistant": { "enabled": true, "restart": "on-failure" } }
}
```

| Field | Rule | Default |
| --- | --- | --- |
| `bind` | Socket address with a literal IP address | `127.0.0.1:8787` |
| `origins` | At least one exact HTTPS origin, or HTTP on loopback | the published web app, `https://www.jasonwohlgemuth.com` |
| `provider.type` | `acp`, `fixture` or `openai-compatible` | `openai-compatible` |
| `provider.agent` | `claude`, `codex`, `copilot` or `opencode`; `acp` only | required |
| `provider.executable` | Path or command name; `acp` only | the agent's usual command |
| `provider.baseUrl` | HTTPS, or HTTP on loopback; no credentials, query or fragment | `http://127.0.0.1:11434/v1`, Ollama on this computer |
| `provider.model` | 1–256 characters, no control characters | `fixture-1` for `fixture`, `llama3.1:8b` at the default base URL, the agent's own choice for `acp`; otherwise required |
| `provider.key` | Optional secret source; `openai-compatible` only | none |
| `access` | Optional secret source | a generated file; see [Access bearer](#access-bearer) |
| `privacyNotice` | 1–512 characters; `data_handling` in the browser contract | the fixture text for `fixture`; otherwise names the provider's host or the agent |
| `limits.sessionSeconds` | 60–1800 | 1800 |
| `limits.deadlineMs` | 100–60000 | 60000 |
| `limits.maxSessions` | 1–10000 | 256 |
| `limits.sessionRate`, `limits.accessRate` | 1–1000 a minute | 20, 30 |
| `daemon.assistant.enabled` | boolean | `false` |
| `daemon.assistant.restart` | `on-failure` or `never` | `on-failure` |

A **secret source** is an object with exactly one of `file` (a path; a leading `~/` is the home directory) or `env` (a `${NAME}` reference). There is no field for an inline value. `env` reuses ACRE's existing `EnvironmentReference`, which rejects a literal secret when the document is parsed. The plan's draft used `keyFile`, `keyEnv` and a bare variable name; one shared shape replaces them.

On 2026-12-25 the owner asked for a default for every setting, so `daemon.assistant.enabled` needs no `assistant` section. `llama3.1:8b` is the default model because it is the one observed to give grounded replies. The sections are optional and additive, so `schemaVersion` stays `2.0.0` (owner decision, 2026-12-18). Older ACORN builds reject documents that use them, so the release notes must name the first version that accepts them.

## Provider transport

`acorn-assistant` uses its own small async `reqwest` client. `acorn-lib`'s `infer_checked` was the recommended candidate and does not fit:

- It sends one prompt body. The contract sends up to 18 earlier turns as separate messages.
- It refuses a non-loopback endpoint without a token. The provider key is optional here.
- Its response-format and output-token settings are not the ones this service sends (`json_object` and 4,096 tokens).

Changing a client with other callers to suit one service was the worse trade. This also keeps `acorn-lib` out of the crate's dependencies.

The client refuses redirects, ignores proxy settings for loopback URLs and reads at most 1 MiB of reply. After a 400 it asks once more without `response_format`, because LM Studio refuses `json_object`; a plain reply is read as well. Cancellation is dropping the request future.

A throwaway probe on 2026-12-24 (`reqwest` 0.13.5, `tokio` 1.55.0, Windows) checked those three behaviours against loopback listeners:

| Check | Observed |
| --- | --- |
| Abandon a request to a server that never answers after 300 ms | The server saw the connection close, 312 ms after it had read the request |
| Server answers 302 | The client returned the 302 and did not follow it |
| Endless reply with a 1,024-byte bound | Reading stopped at 1,280 bytes |

## Readiness line

After binding, `acorn serve assistant` writes one JSON line to stdout and nothing else when stdout is not a terminal, unless `--print-access` asks for the bearer, which then comes first on a line of its own:

```json
{"event":"ready","service":"acorn-assistant","address":"127.0.0.1:8787","provider":"fixture"}
```

`address` is the bound address, so port `0` reports the real port. Status text goes through `tracing`. acornd waits up to 30 seconds for this line, because the version check of an agent alone may take 10. The HTTP contract gains no health route.

## Access bearer

With no `access` configured, `acorn serve assistant` creates a 256-bit base64url bearer in `assistant-access` in the ACORN data directory and reuses it afterwards. On Unix the file mode is `0600`. The command reports the path. `--print-access` prints the value once. On a terminal, the command shows the service origin and the bearer instead of the JSON line, for a person to copy into Oakley's settings. The bearer never goes to the status log.

## Daemon states

`stopped`, `starting`, `running`, `backing-off` and `failed`. The control operation `acorn.assistant.status` returns `state`, `address` and `lastExit`, whose `reason` is `exited`, `not-ready` or `not-started`. `daemon service-status` reports the same values.

Every reload starts the service again, even with unchanged settings, because a secret file may hold a new value.

acornd sends its validated settings to the service as one line on standard input (`--supervised`, a hidden flag). A restart therefore uses the settings loaded last, not a file that is being edited. acornd keeps that input open, and the service stops when it closes, so it cannot outlive an acornd that was killed or crashed.

After a failure acornd waits 1 second before the next start and doubles the wait up to 30 seconds. After five failures in a row it reports `failed` and leaves the service down until a reload or until acornd restarts. A run of 60 seconds clears the count. On shutdown it asks the child to stop, then ends its process group if it is still running.

acornd clears the child's environment and passes only:

- the variables that `access.env` and `provider.key.env` name
- for an agent, `PATH` and the variables that locate its programs and sign-in; only the configured agent's credential variables are passed
- the platform variables that locate the home, data, temporary and certificate directories
- `HTTPS_PROXY`, `HTTP_PROXY`, `ALL_PROXY` and `NO_PROXY`, in either case

The child reads the `.env` file beside its configuration, as every ACORN command does. A bundle installation copies that file with the configuration. An agent receives none of its variables except its own sign-in. acornd never reads chat traffic.

## Requirement owners

Quoted names are cases of the Node service's test suite, `service.test.ts`, which `conformance.mjs` replaced.

| Contract rule or quoted case | Owner |
| --- | --- |
| Encoding, unknown fields, request limits; "schema request examples pass and broken limits fail" | `contract` |
| Reply shape, reference and card bounds, unique card ids | `contract` |
| Proposal cards; "edits apply in order…", "proposals that do not apply…", "model proposals carry only…" | `proposal` |
| Fixture provider; "fixture replies match the contract examples", "the fixture revises a real title" | `fixture` |
| Session exchange, expiry and cap; "session creation requires…", "chat requires a session bearer…", "sessions expire when idle" | `server::session` |
| Rate limits and `retry_after`; "per-session chat and access-bearer session limits" | `server::session` |
| Status codes, `Content-Length` check; "bounds return readable errors" | `server` |
| Origins and preflight; "CORS allows only exact origins" | `server` |
| Cancellation and deadline; "one request at a time…", "provider failure and timeout hide details" | `server` |
| Log contents; "logs carry no content or bearer" | `server` |
| Settings; "rejects unsafe settings without echoing values" | `acorn-acre` `assistant` for shape and ranges; `config` for secrets |
| Upstream calls; the "openai-compatible provider" cases | `provider` |
| Request options, consent, rendering | Browser; unchanged |

## Behaviour kept from the Node service

These points are looser than, or silent in, `contract.md`. The Rust service keeps the Node behaviour, so the switch changes nothing for browsers:

- The 8 KiB message limit counts the message's own UTF-8 bytes, not its JSON-escaped form.
- `source.fingerprint` is checked for format only. The service does not hash `content`.
- A body over the limit without a `Content-Length` returns 422, not 413.

Two differences are accepted. Both affect only requests the Oakley client never sends, and both return `422 invalid_request`: a count written as a decimal such as `1.0`, and text that is not valid Unicode (broken UTF-8, or a `\u` escape for half a surrogate pair).

## Retirement

The Node service was deleted on 2026-12-25, after the Rust service passed [`conformance.mjs`](conformance.mjs), the black-box suite made from `service.test.ts`, and both browser smokes in Chromium and WebKit at `/` and `/acorn`. That removed `server/`, `package.json`, `package-lock.json` and `tsconfig.json`. The contract, schema, decision records and README stay.

## Release

Older builds reject a document that uses the `assistant` or `daemon.assistant` section, so the release notes of the first version with them must say so. `schemaVersion` stays `2.0.0` (owner, 2026-12-18).

## Installed agents

Added on 2026-12-25, and GitHub Copilot on 2026-12-30. The `acp` provider answers through Claude, Codex, GitHub Copilot or OpenCode over the Agent Client Protocol. `acorn-assistant` defines the `Agent` trait and never starts a process; `acorn serve assistant` implements it with the ACP client in `acorn-lib`. acornd needs no change beyond the variables it passes, because it runs the same command.

Refusing permission requests does not keep an agent from reading files. With its own defaults, OpenCode 2.4.3 returned a planted file from outside its directory through `read`, `shell` and `grep` without asking, when a stand-in model requested it. So each agent starts with its tools turned off by its own settings, an agent too old for those settings is refused, and a reply is discarded when the agent completed a tool call. With those settings, the same stand-in was offered no tools and all of its calls failed.

Codex still starts the MCP servers in the user's Codex configuration, because `CODEX_CONFIG` can only add settings. The last check is what covers them.

GitHub Copilot CLI speaks the protocol itself, through `copilot --acp`. An empty tool list (`--available-tools=`) leaves the model no tools; versions before 1.0.115 read it as every tool. Copilot also starts the MCP servers in the user's configuration, but in a test with a stand-in server the model was not offered its tool. Copilot writes its own notices, such as the names of disabled tools, into the reply without a message identifier. The client keeps only the labeled answer, so ACORN requires 1.0.120, the oldest version seen to label its answers.
