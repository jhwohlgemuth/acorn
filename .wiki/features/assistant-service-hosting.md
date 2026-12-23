---
type: Plan
title: Run the assistant service from the acorn CLI and acornd
description: Replace Oakley's Node assistant service with a Rust service configured in ACRE, started by `acorn serve assistant` and supervised by acornd, so hosts need no Node or npm.
difficulty: high
impact: high
priority: high
package: [acorn-assistant, acorn-acre, acorn-lib, acorn-cli, acorn-daemon, acorn-web]
tags: [feature, inference, assistant, oakley, daemon, acre, cli, os:linux, os:macos]
status: ready
execution: phased
phase_budget_hours: 5
created: "2026-12-18"
updated: "2026-12-23"
---

# Priority

The owner made this plan high priority on 2026-12-18. It sits directly after [ACK](assisted-rad-workspace.md) in the portfolio order. It removes the manual `cd crates/acorn-web/assistant && npm start` step that Oakley's browser chat needs today, along with the Node runtime behind it. It also gives ACK-10 a supported way to start the service.

# Goal

A user describes Oakley's assistant service once in their ACRE document (`.acorn.json`, `.acorn.jsonc`, TOML or RON). They can then either:

- run it in the foreground with `acorn serve assistant`, or
- have acornd start, restart and stop it with the daemon.

Neither route needs Node or npm. The service is Rust code in a new `acorn-assistant` crate, built into the `acorn` binary. Oakley's Settings page explains both routes and the matching ACRE snippet.

The browser contract stays byte-for-byte compatible with the [assistant contract](../../crates/acorn-web/assistant/contract.md) and its [JSON Schema](../../crates/acorn-web/assistant/bridge.schema.json). That includes the access-to-session exchange, exact origins, server-held provider keys and non-executing proposal cards. The existing Node service stays the reference implementation until the Rust service passes the same conformance suite. It is then deleted.

# Owner decision — 2026-12-18

Drop the Node requirement by porting the service to Rust. The owner also decided that the new additive ACRE sections keep `schemaVersion` `2.0.0`. Option 1 in the earlier ASV-01 comparison was chosen over shipping a Node runtime in the bundle and over keeping Node as a host prerequisite.

This reverses one point of the [transport decision](../../crates/acorn-web/assistant/transport-decision.md), which rejected a Rust route for the first release. The reason for that rejection still holds: model calls must stay out of `acorn-server`, which holds native ACORN authority behind a bearer. The port honors it in two ways:

- The service is its own crate, `acorn-assistant`. It has no dependency on `acorn-server` or its operation registry.
- acornd runs the service in a separate child process (`acorn serve assistant`), never inside the JSON-RPC/gRPC process.

ASV-01 records the amendment.

# Current evidence — 2026-12-18

Inspected at `75c61704` plus the uncommitted working tree.

- **Node service to port** (`crates/acorn-web/assistant/server/`, 877 lines of TypeScript plus 584 lines of tests):

  | File | Lines | Contents |
  | --- | ---: | --- |
  | `contract.ts` | 170 | Version 1 wire checks: a 160 KiB body limit, an 8 KiB message limit, typed `source` with a SHA-256 fingerprint |
  | `service.ts` | 241 | `node:http` routes `POST /v1/sessions` and `POST /v1/chat` only; exact-origin CORS; access → session bearer; per-session and per-access rate limits; `Content-Length` checked before reading the body; a deadline, with a closed connection treated as cancellation; logs of route and status only |
  | `config.ts` | 130 | Settings from `ACORN_ASSISTANT_*`, with ranges (below) |
  | `fixture.ts` | 90 | The deterministic fixture provider, including a delayed reply for cancellation |
  | `openai.ts` | 139 | OpenAI-compatible Chat Completions; callers never choose the URL, model or key |
  | `fixes.ts` + `agent.ts` | 88 | Every proposal card is checked against the exact source text that was sent; the model never names a path, command or tool |
  | `main.ts` | 19 | Logs the readiness line; closes on `SIGINT`/`SIGTERM` |
  | `service.test.ts` | 584 | Behavior tests; the conformance oracle for the port |

- **Settings and their ranges** (`config.ts`). Every setting is an `ACORN_ASSISTANT_*` variable:

  | Setting | Rule or default |
  | --- | --- |
  | `ACCESS`, `ACCESS_FILE` | Required; 32–4096 printable ASCII characters |
  | `ORIGINS` | Required; exact HTTPS origins, or HTTP on loopback |
  | `PROVIDER` | `fixture` (the default) or `openai-compatible` |
  | `MODEL` | 1–256 characters, no control characters |
  | `BASE_URL` | HTTPS, or HTTP on loopback |
  | `PROVIDER_KEY`, `PROVIDER_KEY_FILE` | Optional provider key |
  | `DATA_HANDLING` | 1–512 characters |
  | `HOST`, `PORT` | Default `127.0.0.1:8787` |
  | `SESSION_SECONDS` | 60–1800 |
  | `DEADLINE_MS` | 100–60000 |
  | `MAX_SESSIONS` | 1–10000 |
  | `SESSION_RATE`, `ACCESS_RATE` | 1–1000 |

  An invalid setting is reported by its name, never its value.
- **Node consumers to switch.** `crates/acorn-web/scripts/oakley-browser-smoke.mjs` starts `../assistant/server/main.ts` with `process.execPath`. `crates/acorn-web/assistant/package.json` declares `start`, `check` (`tsc`) and `test`. `crates/acorn-web/src/desktop_chat/setup.rs` builds the `cd crates/acorn-web/assistant`, environment and `npm start` commands, with tests in `setup/tests.rs`. No Make target, CI job or release script runs the service.
- **Reusable Rust pieces:**
  - `axum` and `axum-server` are workspace dependencies already used by `acorn-server`.
  - `tokio` and async `reqwest` 0.13 (rustls) are in the workspace.
  - `acorn-lib/src/io/api/openai/inference.rs` already has an async `infer_checked`, with Ollama and OpenAI-compatible endpoints and loopback handling.
- **CLI.** `ServeCommands` in `crates/acorn-cli/src/cli/mod.rs` has `Bot`, `Grpc`, `Mcp` and `Rpc`, with handlers in `crates/acorn-cli/src/commands/serve/`. The global `--offline` flag exists.
- **ACRE.** `AcreConfiguration` (`crates/acorn-acre/src/configuration.rs`, `deny_unknown_fields`, `schemaVersion` `2.0.0` only) has no assistant section.
  - `daemon` (`crates/acorn-acre/src/daemon.rs`) holds `bind {grpc, rpc}`, `jobs` and `tls` as portable strings. `acorn-lib/src/io/config/application/mod.rs` mirrors them as host types through `TryFrom`.
  - `McpTransportConfiguration::StreamableHttp.bearer_token_env` is the precedent for naming a secret's environment variable instead of inlining the secret.
  - `acorn export schema` (`crates/acorn-lib/src/io/export/schema.rs`) exports the ACRE JSON Schema.
  - ACRE is offered on the browser Review and Format pages (`b42dab51`).
- **acornd.** `crates/acorn-daemon/src/lib.rs` `run_composed` starts the job scheduler and then the listeners.
  - Jobs already run the installed `acorn` binary as a child process (`runner.rs`, `targets.binary()`). There is no long-running child kind.
  - Service registration covers Linux, macOS and Windows. Live Windows SSH acceptance remains in [ACDW](acornd-windows.md), and the macOS ARM64 bundle, activation and SSH remain in [ACDM](acornd-macos.md).
  - The signed bundle (`scripts/package-acornd.sh`) already ships `acorn` and `acornd`, so the Rust service needs no extra packaging.

# Boundaries

- **Wire compatibility.** The Rust service must accept and produce exactly what `bridge.schema.json` and `contract.md` describe: the same status codes, limits, CORS headers and error bodies. Any intended difference is a contract change, made in `contract.md` first.
- **Authority separation.** `acorn-assistant` depends on neither `acorn-server` nor the service registry. The service can't read files, run commands or call ACORN operations. Proposal cards stay non-executing and are checked against the exact source text sent.
- **Secrets.** Secret values never appear in an ACRE document, on a command line, in logs, in `Debug` output or in process listings. ACRE names a file path or an environment variable.
- **Offline.** `--offline` allows only the `fixture` provider or a loopback `baseUrl`.
- **Supervision.** acornd supervises the service as a separate process. It never proxies, inspects or stores chat traffic, and records only lifecycle state and exit status.
- **Scope.** Desktop keeps its native ACP, endpoint and Needle routes; this plan doesn't add the browser-service transport to Desktop. Windows supervision follows ACDW. CLI foreground mode works on every platform `acorn` builds for.
- **Host-only code.** The HTTP service is behind a host-only feature, and portable contract types stay buildable without it. `make check-wasm` must keep passing.

# Proposed ACRE shape (frozen by ASV-01)

There is one top-level `assistant` section, shared by both launchers, plus a daemon switch:

```jsonc
{
  "schemaVersion": "2.0.0",
  "assistant": {
    "bind": "127.0.0.1:8787",
    "origins": ["http://localhost:8080", "https://acorn.ornl.gov"],
    "provider": {
      "type": "openai-compatible",          // or "fixture"
      "baseUrl": "http://127.0.0.1:11434/v1",
      "model": "llama3.2",
      "keyFile": "~/.config/acorn/assistant-provider.key"   // or "keyEnv": "OPENAI_API_KEY"
    },
    "access": { "file": "~/.config/acorn/assistant-access" }, // or { "env": "ACORN_ASSISTANT_ACCESS" }
    "dataHandling": "Messages go to Ollama on this computer.",
    "limits": { "sessionSeconds": 1800, "deadlineMs": 60000, "maxSessions": 256, "sessionRate": 20, "accessRate": 30 }
  },
  "daemon": {
    "assistant": { "enabled": true, "restart": "on-failure" }
  }
}
```

The validation rules carry over from `config.ts` unchanged, the ranges included:

- Origins are exact HTTPS, or HTTP on loopback, without credentials, a path, a query or a fragment.
- `baseUrl` is HTTPS, or HTTP on loopback.
- `model` is 1–256 characters with no control characters.
- `dataHandling` is 1–512 characters, and defaults to the fixture text when the provider is `fixture`.
- `access` and the provider key accept exactly one of `file` or `env`. An inline value is a validation error.

One shared fixture table of valid and invalid settings is read by the `acorn-acre` tests and the `acorn-assistant` tests.

# Decisions frozen by ASV-01

1. **Launch model.** Decided by the owner: a Rust service, with no Node.
2. **Crate layout.** `crates/acorn-assistant`:
   - Portable `contract` and `proposal` modules, with no I/O, under `alloc`.
   - A host-only `server` feature for the axum listener and providers.
   - A `config` module that resolves ACRE values, with file and environment secrets, into a runtime configuration.
   - It depends on `acorn-acre` and on the `acorn-lib` OpenAI client. It never depends on `acorn-server`.
3. **Provider transport.** Either reuse `acorn-lib`'s async `infer_checked` (recommended, if it can be made to honor cancellation and the reply byte limit) or write a small dedicated async `reqwest` client. Freeze which, and the bounds on reply bytes and redirects.
4. **Readiness.** `acorn serve assistant` prints one machine-readable readiness line after it binds. acornd waits for that line with a timeout. The contract gains no health route.
5. **Access bearer.** When no `access` is configured, `acorn serve assistant` generates a 256-bit bearer into a `0600` file in the ACORN data directory. It prints the file path, not the value. `--print-access` prints the value once, so it can be pasted into Oakley.
6. **Schema compatibility.** Decided by the owner on 2026-12-18: the additive optional `assistant` and `daemon.assistant` sections keep `schemaVersion` `2.0.0`. Documents that omit them still parse unchanged. Older ACORN builds reject documents that include them, because of `deny_unknown_fields`, so the release notes and ACRE documentation must say which version first accepts them.
7. **Daemon state surface.** The states are `stopped`, `starting`, `running`, `backing-off` and `failed`, plus the last exit. They are reported through the existing control registry and `daemon service-status`, not through a new listener.
8. **Conformance and retirement.** `service.test.ts` becomes a black-box suite that takes a base URL, run against both implementations until ASV-12. ASV-12 deletes `server/`, `package.json`, `package-lock.json` and `tsconfig.json`, and keeps `contract.md`, `bridge.schema.json`, the decision records and the README.

# Validation and acceptance

- Documents with `schemaVersion` `2.0.0` (or none) accept the new sections, and existing 2.0.0 fixtures without them parse unchanged.
- The ACRE round trip works in JSON, JSONC, TOML and RON. Validation reports name the field paths, and the exported schema contains `assistant` and `daemon.assistant`.
- Every row of the shared validation fixture passes in both `acorn-acre` and `acorn-assistant`.
- The black-box conformance suite passes against the Rust service, covering status codes, CORS, limits, rate limits, cancellation and the deadline. Logs hold only the route and status.
- The Oakley browser smoke passes against `acorn serve assistant --provider fixture` on a host or container with no `node` in `PATH`. It must work when started from flags only and from an ACRE document only.
- acornd run in the foreground, and as a Linux user service, starts the service:
  - The service answers Oakley.
  - It restarts once after a forced kill.
  - It stops on daemon stop and on reload when disabled.
  - `daemon service-status` shows each state.
- No secret value appears in argv (`ps`), logs, ACRE exports or smoke output.
- On a host with Ollama, an opt-in live check outside CI completes one chat.

# Execution phases

## ASV-01 — Freeze the Rust service, ACRE and secret contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assistant/hosting-decision.md` (new), `crates/acorn-web/assistant/transport-decision.md` (amendment pointer), `.wiki/features/assistant-service-hosting.md`
- Primary integration lock: assistant service boundary
- Outcome: An accepted decision record covering:
  - the decisions above
  - the final ACRE field names and rules
  - the crate layout and feature flags
  - the provider transport choice
  - the readiness line format and the daemon state values
  - a requirement-by-requirement table mapping every `contract.md` rule and `service.test.ts` case to the Rust module that will own it

  The transport decision gets a dated amendment linking to it.
- Focused validation: Check the mapping table against `contract.md` and `service.test.ts` until no rule is unowned. Prototype `infer_checked` cancellation, either by dropping its future or by sending an abort signal, against a delayed local endpoint.
- Handoff: Update this plan's proposed shape. ASV-02 and ASV-04 become `ready`.

## ASV-02 — Add the ACRE `assistant` section and its host mirror

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-01
- Exact write set: `crates/acorn-acre/src/assistant.rs` (new), `crates/acorn-acre/src/assistant/tests.rs` (new), `crates/acorn-acre/src/configuration.rs`, `crates/acorn-acre/src/daemon.rs`, `crates/acorn-acre/src/lib.rs`, `crates/acorn-acre/tests/fixtures/assistant/` (new), `crates/acorn-lib/src/io/config/application/mod.rs`, `crates/acorn-lib/src/io/config/tests/mod.rs`
- Primary integration lock: ACRE crate
- Outcome: The portable `AssistantConfiguration` and `DaemonAssistantConfiguration` are defined. They:
  - use `deny_unknown_fields` and carry `///` docs and a JSON Schema
  - are validated under the `assistant.*` and `daemon.assistant.*` paths, and reject inline secrets
  - build under `alloc` and wasm
  - have a host mirror in `acorn-lib` for `daemon.assistant`
  - are checked by the shared valid/invalid fixture table
- Focused validation: `cargo nextest run -p acorn-acre assistant`, `cargo nextest run -p acorn-lib config`, `cargo check -p acorn-acre --no-default-features --features alloc --target wasm32-unknown-unknown`, `acorn export schema` output inspection, and `make rubric-check` with no new errors.
- Handoff: Record the field names. ASV-03 becomes `ready`.

## ASV-03 — Resolve ACRE settings into the service configuration

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-02, ASV-04
- Exact write set: `crates/acorn-assistant/src/config.rs` (new), `crates/acorn-assistant/src/config/tests.rs` (new), `crates/acorn-assistant/src/lib.rs`
- Primary integration lock: assistant service crate
- Outcome: The runtime `ServiceConfig` is built from the ACRE value plus explicit overrides. It reads secret files and environment variables at startup, expanding `~`. It reports errors by setting name only. Its `offline()` check allows only the fixture provider or a loopback base URL. `Debug` and `Display` never show secret values.
- Focused validation: `cargo nextest run -p acorn-assistant config`, run against the shared fixture table, with tests for missing, unreadable and empty secret files.
- Handoff: ASV-05 consumes `ServiceConfig`.

## ASV-04 — Port the wire contract, fixture provider and proposal checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-01
- Exact write set: `Cargo.toml` (workspace member), `Cargo.lock`, `crates/acorn-assistant/Cargo.toml` (new), `crates/acorn-assistant/src/lib.rs` (new), `crates/acorn-assistant/src/contract.rs` (new), `crates/acorn-assistant/src/contract/tests.rs` (new), `crates/acorn-assistant/src/fixture.rs` (new), `crates/acorn-assistant/src/proposal.rs` (new), `crates/acorn-assistant/src/proposal/tests.rs` (new), `ARCHITECTURE.md`
- Primary integration lock: Workspace graph
- Outcome: A new `acorn-assistant` crate with:
  - serde request and response types that match `bridge.schema.json`, with `deny_unknown_fields` and the size and turn limits
  - the source fingerprint check
  - the deterministic fixture provider, including its delayed and error cases
  - the port of `fixes.ts` and `agent.ts`: proposal cards checked against the exact source text sent

  It is portable (`alloc`) and has no I/O. ARCHITECTURE.md records the crate and the fact that it doesn't depend on `acorn-server`.
- Focused validation: `cargo nextest run -p acorn-assistant`, plus a test that validates serialized responses against `bridge.schema.json` with `jsonschema`. Also `cargo check -p acorn-assistant --no-default-features --target wasm32-unknown-unknown`, then `make check-wasm`.
- Handoff: ASV-03 and ASV-10 build on the crate.

## ASV-10 — Serve the HTTP routes with sessions, CORS and limits

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-04
- Exact write set: `crates/acorn-assistant/Cargo.toml`, `crates/acorn-assistant/src/server.rs` (new), `crates/acorn-assistant/src/server/session.rs` (new), `crates/acorn-assistant/src/server/tests.rs` (new), `crates/acorn-web/assistant/server/service.test.ts` (accept a base URL)
- Primary integration lock: assistant service crate
- Outcome: Behind the `server` feature, an axum service that:
  - serves `POST /v1/sessions` and `POST /v1/chat` only
  - answers preflight with exact-origin CORS and returns 403 for other origins
  - exchanges an access bearer for an opaque 256-bit session bearer, with expiry, a session cap and both rate limits
  - checks `Content-Length` before reading the body, returning a readable 413
  - enforces the deadline, and cancels when the connection closes
  - logs only the route and status
  - shuts down gracefully on a signal or a future
  - runs the fixture provider
- Focused validation: `cargo nextest run -p acorn-assistant --features server server`, plus the black-box `service.test.ts` run against the Rust fixture service. It must pass every case that doesn't need the OpenAI provider.
- Handoff: ASV-11 adds the OpenAI-compatible provider.

## ASV-11 — Add the OpenAI-compatible provider

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-10
- Exact write set: `crates/acorn-assistant/src/provider.rs` (new), `crates/acorn-assistant/src/provider/tests.rs` (new), `crates/acorn-assistant/src/server.rs`; plus `crates/acorn-lib/src/io/api/openai/inference.rs` only if ASV-01 froze changes to `infer_checked`
- Primary integration lock: assistant service crate
- Outcome: A `Provider` covering `fixture` and `openai-compatible`. The configured base URL, model and key are fixed, so callers never choose them. HTTPS or loopback HTTP only, with no redirects. Reply bytes are bounded. Cancellation and the deadline abort the upstream request. Provider failures map to the contract's error bodies without echoing provider text that leaks the key.
- Focused validation: Provider tests against a local stub server: a normal reply, a slow reply that is cancelled, an oversized reply, a redirect refused, a 401 or 500 mapped to the contract error, and the key never logged. Then the full black-box `service.test.ts` against the Rust service.
- Handoff: ASV-12 can run full conformance.

## ASV-12 — Prove conformance, switch the smokes and retire the Node service

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-05, ASV-11
- Exact write set: `crates/acorn-web/scripts/oakley-browser-smoke.mjs`, `crates/acorn-web/assistant/conformance.mjs` (new, from `service.test.ts`), `crates/acorn-web/assistant/server/` (delete), `crates/acorn-web/assistant/package.json` (delete), `crates/acorn-web/assistant/package-lock.json` (delete), `crates/acorn-web/assistant/tsconfig.json` (delete), `crates/acorn-web/assistant/README.md`, `crates/acorn-web/assistant/contract.md`
- Primary integration lock: assistant service boundary
- Outcome: The black-box suite passes against `acorn serve assistant` and is kept as `conformance.mjs`. The Oakley browser smoke starts the Rust service through the `acorn` debug binary instead of Node. The TypeScript service and its npm manifests are removed. `contract.md` names the Rust service as the reference implementation.
- Focused validation: `node crates/acorn-web/assistant/conformance.mjs <origin>` against the Rust service, plus the Oakley browser smoke in Chromium and WebKit. The browser smoke must also run in a container without Node in `PATH` for the service process (the smoke runner itself still uses Node). Finally, `rg "assistant/server|npm start"` over the repository must return no stale references.
- Handoff: ASV-08 drops the source-checkout route.

## ASV-05 — Add `acorn serve assistant`

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-03, ASV-11
- Exact write set: `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant.rs` (new), `crates/acorn-cli/src/commands/serve/mod.rs`, `crates/acorn-cli/src/commands/serve/tests/assistant.rs` (new), `CommandLineHelp.md`, `README.md`
- Primary integration lock: CLI contract
- Outcome: `acorn serve assistant [--config PATH] [--bind ADDR] [--origin ORIGIN]... [--provider fixture|openai-compatible] [--model M] [--base-url URL] [--access-file PATH] [--provider-key-file PATH] [--print-access]` runs the `acorn-assistant` server in-process. It:
  - lets flags override the ACRE `assistant` section, and validates the merged result
  - honors `--offline`
  - generates a private access bearer when none is configured
  - prints the readiness line plus `Label` status: the listening origin, the allowed origins and the bearer file path
  - runs until ctrl-c or `SIGTERM`
  - ships in release builds, with its feature on by default
  - has examples for Ollama, LM Studio and a hosted provider; `make help-cli` is regenerated
- Focused validation: `cargo nextest run -p acorn-cli serve_assistant`, plus the Oakley browser smoke against a CLI-started fixture service, both from flags only and from an ACRE file only.
- Handoff: ASV-06, ASV-08 and ASV-12 can rely on the command.

## ASV-06 — Supervise the assistant service from acornd

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-02, ASV-05
- Exact write set: `crates/acorn-daemon/src/assistant.rs` (new), `crates/acorn-daemon/src/tests/assistant.rs` (new), `crates/acorn-daemon/src/config.rs`, `crates/acorn-daemon/src/lib.rs`, `crates/acorn-daemon/src/reload.rs`, `crates/acorn-daemon/src/control.rs`
- Primary integration lock: Daemon runtime
- Outcome: When `daemon.assistant.enabled` is set, `run_composed` does the following:
  - After the scheduler is ready, it starts `<targets.binary()> serve assistant --config <daemon config>` as a separate child, built with `cmd!`/`args!`, without a shell and with a cleared environment.
  - It waits for the readiness line.
  - It restarts the child on failure with a bounded backoff, and stops it on shutdown.
  - On `reload`, it starts, stops or restarts the child when the `assistant` section changes.
  - It exposes the frozen state values and the last exit through the control registry and `daemon service-status`.
  - It never reads chat content.
- Focused validation: `cargo nextest run -p acorn-daemon assistant` with the fixture provider, covering start, kill-and-restart, give-up after the backoff limit, reload enable/disable/change, and shutdown with no orphaned child. A foreground `acornd run` must then answer the Oakley browser smoke.
- Handoff: ASV-09 accepts it under the installed user service. No bundle change is needed, because the service lives in `acorn`.

## ASV-08 — Point Oakley's setup at the CLI and acornd routes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-05, ASV-06, ASV-12
- Exact write set: `crates/acorn-web/src/desktop_chat/setup.rs`, `crates/acorn-web/src/desktop_chat/setup/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/README.md`, `crates/acorn-web/scripts/oakley-browser-smoke.mjs`
- Primary integration lock: Oakley settings UI
- Outcome: "Set up an assistant service" offers a **Run with** choice: `acorn` CLI or acornd. For each Model Provider it shows:
  - the `acorn serve assistant …` command, in PowerShell or POSIX form, or
  - the ACRE `assistant` + `daemon.assistant` snippet with `acorn daemon reload`.

  The `cd crates/acorn-web/assistant` and `npm start` route is removed. **Copy command** and **Use these settings** stay, and no secret is written into a snippet that gets saved.
- Focused validation: `cargo nextest run -p acorn-web setup`, the Oakley browser smoke in Chromium and WebKit, and a visual check in the Light, Dark, Grid and Retro themes.
- Handoff: ASV-09 documents the same commands.

## ASV-09 — Accept the hosted routes and publish documentation

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ASV-06, ASV-08, ASV-12; an available Linux user-service host without Node installed (the macOS row follows ACDM-32)
- Exact write set: `crates/acorn-web/assistant/acceptance.md` (new), `docs/src/packages/acorn-web.md`, `docs/src/cli-reference.md`, `ARCHITECTURE.md`, `.wiki/features/assistant-service-hosting.md`; external systems: the Linux user-service host, plus an optional Ollama host
- Primary integration lock: assistant hosting acceptance
- Outcome: Observed evidence, on a host with no Node, that the fixture service under `acorn serve assistant` and under the installed acornd user service answers Oakley at both base paths:
  - It restarts after a kill and stops cleanly.
  - It exposes no secret in argv, logs or exports.
  - It refuses non-loopback providers under `--offline`.

  One opt-in live Ollama chat is recorded outside CI, and ARCHITECTURE.md records the supervision boundary.
- Focused validation: the acceptance worksheet, `mdbook build`, `make web-pages-check`, the wiki validator and `git diff --check`. Serialize the final `make lint` / `make test`.
- Handoff: Retire this plan when acceptance is recorded. Hand any macOS or Windows rows to ACDM and ACDW.

# Dependencies

- ASV-01 → ASV-02 (ACRE) and ASV-04 (crate). These two can run in parallel.
- ASV-04 → ASV-10 → ASV-11.
- ASV-02 + ASV-04 → ASV-03.
- ASV-03 + ASV-11 → ASV-05 → ASV-06 and ASV-12. These two can run in parallel, but both touch the smoke: ASV-12 owns `oakley-browser-smoke.mjs` until it lands.
- ASV-05 + ASV-06 + ASV-12 → ASV-08 → ASV-09.
- The former ASV-07 (packaging the Node service in the signed bundle) was removed when the owner chose the Rust port. `acorn` already ships in the bundle.
- **Feeds [ACK](assisted-rad-workspace.md):** ACK-10 can use `acorn serve assistant` once ASV-05 lands. ACK doesn't wait on this plan, and its Node-based fixture smoke keeps working until ASV-12.
- **Consumes [ACD](acornd-service.md), [ACDM](acornd-macos.md) and [ACDW](acornd-windows.md):** Linux supervision is in scope here. macOS ARM64 acceptance follows ACDM-32, and Windows follows ACDW.
- **Coordinates with [CMD](../refactors/command-macro-convergence.md):** ASV-06 builds the child process with the existing `cmd!`/`args!` forms.
