---
type: Plan
title: Conversational RAD assistance and reviewed fixes
description: Extend the existing Dioxus Oakley panel with opt-in browser chat, grounded findings, and reviewed fix proposals across browser and desktop without a second frontend.
created: "2026-11-13"
updated: "2026-12-17"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-wasm, acorn-lib]
tags: [feature, assistant, oakley, dioxus, tauri, inference, fixes, privacy, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review - 2026-12-05

Scope: clean `.wiki` at `33b972bd`; current `crates/acorn-web/src/desktop_chat/mod.rs`, `src/script/mod.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-host/src/command/agent/mod.rs`, browser WebMCP registry, ABW acceptance phases, and current web README. Other browser files have concurrent uncommitted changes; this revision does not edit them. The shared Dioxus Oakley panel already opens in both runtimes, reviews selected context, and offers Desktop ACP, endpoint and one-shot Needle routes. Browser Send and consent are disabled because submission invokes Tauri. Desktop reviewed-copy facilities exist separately. The assistant-specific browser backend, grounded conversational findings and integrated review flow remain unimplemented. The December 1 portfolio-wide review remains current for this month; this is a focused plan review.

# Transport decision - 2026-12-13

The [browser chat service boundary](../../crates/acorn-web/assistant/transport-decision.md) is decided. Browser Oakley talks to a separately deployed, dependency-free Node 22 TypeScript service in `crates/acorn-web/assistant/`. The user enters the service origin. A per-deployment access bearer is exchanged for an in-memory session bearer. The service holds an exact origin allowlist, the model credentials and a single `fixture` or `openai-compatible` Chat Completions provider. Cancellation aborts the connection. A browser sketch exercised CORS, authentication, fixture replies and cancellation at `0492bffc`. The sketch also found that ACK-04 must return a readable 413 by checking `Content-Length` before reading the body. Calling a loopback service from the public HTTPS Pages origin is still unobserved; ACK-03 must check it.

The [assistant contract](../../crates/acorn-web/assistant/contract.md) and its [JSON Schema](../../crates/acorn-web/assistant/bridge.schema.json) were frozen as version 1 on 2026-12-13. They define the session and chat DTOs, byte budgets, the SHA-256 source fingerprint, diagnostic references by index, finding and proposal cards, error codes, cancellation by abort, consent-reset rules and fixture message prefixes. A scratch validator built on the workspace `jsonschema` 0.57.0 crate accepted all 12 schema examples, rejected 26 invalid cases and accepted 3 boundary cases. The current release bundle contains no provider key, provider variable name or assistant path, and browser Send stays disabled.

# Current evidence - 2026-12-17

ACK-02 to ACK-07 are implemented on branch `claude/project-thread-r7l968` (PR 7, unmerged) and pruned. The [service README](../../crates/acorn-web/assistant/README.md), the [contract](../../crates/acorn-web/assistant/contract.md), `crates/acorn-web/src/assistant.rs` and its `context`, `display` and `review` modules, and `scripts/oakley-browser-smoke.mjs` hold the behavior: a dependency-free Node 22 fixture/OpenAI-compatible service, a fingerprinted source projection with source-bound consent, browser chat with reply checks and real Oakley states, local grounding, service- and browser-checked proposals, and an unsaved revalidated review draft with Download. Service and browser assistant tests pass, and the Chromium smoke passed at root with the fixture service on loopback.

Open for ACK-08 to ACK-10:

- Not yet observed: the `/acorn/` base path, WebKit, a public HTTPS Pages page calling a loopback service, and a live model's grounding quality.
- The service cannot call Desktop's `acorn.check::fixes`, so proposal results are validated only in the browser draft. Only the title-revision edit class is exercised end to end, and the smoke's "loaded file unchanged" check reads the share preview, which is weak.
- Existing gates outside this plan still fail on stable 1.100.1: `acorn-web` clippy at `src/ui.rs:1067` and `src/tests/mod.rs:987`, and the stale `js-lint` catalog test (240-byte limit, count 157).

# Goal

Make Oakley a functional opt-in assistant in the existing Dioxus browser and Desktop workspace. The first milestone is a real browser conversation about a selected Research Activity or diagnostic, backed by an authenticated endpoint with server-held model credentials. The complete assistant outcome also provides grounded explanations, nonexecuting fix proposals, semantic diffs, individual acceptance or decline, revalidation, and explicit download or Desktop save. Manual tools and offline Desktop launch remain usable when chat is unavailable.

CopilotKit, A2UI and a React assistant island are outside this MVP plan. They may be evaluated separately after the Dioxus flow is accepted; no phase or acceptance criterion here depends on them. Needle's current offline route preview is not general conversational inference, and its broader work remains owner-deferred.

# Current evidence and boundaries

- The [Oakley panel](../../crates/acorn-web/src/desktop_chat/mod.rs) owns the launcher, bounded context preview, consent toggle, transcript, composer, cancellation and focus. Browser chat goes through the assistant service (ACK-03); [the browser script](../../crates/acorn-web/src/script/mod.rs) invokes Tauri for Desktop submissions. Reuse this panel instead of creating another chat frontend.
- The [Desktop command](../../crates/acorn-desktop/src/commands.rs) supports an installed ACP agent, a named endpoint and a separate one-prompt Needle route preview. [Endpoint handling](../../crates/acorn-host/src/command/agent/mod.rs) requires HTTPS outside loopback and a native-resolved credential for remote origins. Browser chat needs its own authenticated service boundary; do not expose native commands or credentials to the browser.
- The browser registers ten bounded WebMCP operations through `crates/acorn-wasm/web/webmcp.js`. The assistant may reuse the underlying portable operations with explicit selected-file context, without adding a second public registration or granting WebMCP write access.
- `AnalysisReport::suggest_fixes`, `FixReport::build_preview`, Desktop `acorn.check::fixes`, and the CLI's interactive reviewed-fix path provide existing validation and preview semantics. Confirm the exact selected-text adapter before exposing proposals; never treat model text as an approved edit.
- The implemented ABW-11/12/17 shell and file effects are available for integration, but their manual acceptance remains open. This does not block browser contract and implementation work; Desktop release acceptance depends on the relevant observed host evidence.
- The current About copy promises no telemetry and local files stay on-device unless the user requests a remote load. Assistant requests must be opt-in, show the exact selected context, and identify the endpoint's data handling. No provider key belongs in the browser bundle.

# Product and architecture contract

1. **One shared UI:** Dioxus owns the Oakley launcher, conversation, selected context, consent, findings, fix review, focus and save/download actions. Its existing panel grows incrementally; no React dependency or second frontend is required.
2. **Provider-neutral transport:** Browser chat calls a separately deployed, authenticated HTTPS service (or explicitly configured loopback development service), which holds model credentials and calls a configured hosted or local OpenAI-compatible model endpoint, as specified in the [transport decision](../../crates/acorn-web/assistant/transport-decision.md). Keep a small bounded request/reply contract rather than exposing a general model proxy. Desktop retains its existing native ACP and endpoint paths. The operator configures the provider and allowed origins for each deployment. A static Pages build alone cannot host the service.
3. **Consent and context:** Sending a question without selected content does not transmit a file. Sharing a selected source requires an explicit preview and consent tied to its fingerprint and destination; replacement or clear revokes it. Bound message, selected content, history and output. No chat request, model asset, background upload or persistent transcript on page load.
4. **Grounded answers:** Use bounded read-only portable checks on the selected source. A reply about a finding references actual diagnostic evidence; unsupported requests and general knowledge are labeled. Document text and model output remain untrusted display data. No model-generated command, file path or tool invocation gains native authority.
5. **Reviewed fixes:** ACORN validates proposal shape, target, provenance and source fingerprint and supplies a nonexecuting preview and diff. Dioxus owns Accept/Decline. Accepted edits change only a draft, revalidate, and require explicit browser download or user-mediated Desktop save with stale-source rejection. Unsupported fix kinds are explanation-only.
6. **Availability and privacy:** Authenticate service requests and scope conversations to a session; enforce size, turn, rate and timeout bounds, exact CORS/CSP origins, redacted logs and cancellation. Never persist transcripts or send telemetry. Desktop offline launch remains network silent. A runtime outage leaves the manual tools intact. Claim local/offline inference only after an observed end-to-end test.
7. **Oakley states:** Use the design reference's idle, thinking, speaking and news states, driven by actual request and reply events in the Dioxus panel. Keep the accessible launcher, focus return, theme colors and reduced-motion behavior. Streaming is optional for initial functional chat; speaking must reflect observable reply progress, not a fabricated stream.

# Dependencies and acceptance

The transport decision and the frozen assistant contract fix the browser service boundary and its DTO and consent rules. ACK-04 establishes a fixture-tested service before ACK-03 enables browser Send. ACK-02 prepares source-bound Dioxus consent; ACK-03 connects browser requests; ACK-03B wires real Oakley states; ACK-03A adds deterministic finding display; ACK-05 grounds answers. This completes the **functional, grounded chat milestone**. ACK-06/07/08 add reviewed fixes; ACK-06 consumes the typed fix-action boundary implemented on 2026-12-07 ([inference trust boundary](../../ARCHITECTURE.md#inference-trust-boundary)). ACK-09 and ACK-10 accept browser and Desktop respectively; ACK-11 publishes and retires the full plan. ABW-12/17 observed acceptance is needed for claimed native save, and ABW-13/14/15 for claimed packaged hosts. The desktop release does not wait for this optional assistant. Shared `acorn-web` and native files remain serialized with concurrent work.

The chat milestone requires a selected-file browser conversation at root and `/acorn/`, grounded diagnostic references, source-bound consent, a working fixture service, an optional live-provider smoke outside CI, unavailable and cancellation states, no model key or unsolicited request in the browser bundle, Desktop ACP/endpoint regression, and unchanged WebMCP/manual behavior. Full-plan acceptance additionally requires a declined fix with zero source mutation; an accepted fix with diff, stale-source check, revalidation and explicit download/save; rejection of malformed, oversized and out-of-scope proposals; offline Desktop launch; keyboard and screen-reader review; and observed host evidence for every claimed platform. CI uses deterministic fixture replies, not live provider credentials.

# Execution phases

## ACK-08 - Save a reviewed draft through Desktop effects

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: the browser review draft described above; observed ABW-12 native save and ABW-17 selected-root boundaries
- Exact write set: `crates/acorn-web/src/assistant/review.rs`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: Tauri selected-source save boundary
- Outcome: Route only the Dioxus-approved draft through user-mediated native save, rechecking the current selected source before overwrite; preserve the original on conflict. No agent-callable Tauri command.
- Focused validation: native temporary-file, stale content and unauthorized path tests; offline manual-save regression.
- Handoff: Record the native stale-source contract; make ACK-10 eligible.

## ACK-09 - Accept the browser assistant flow

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: the browser review draft described above
- Exact write set: `crates/acorn-web/scripts/assistant-smoke.mjs` (new), `crates/acorn-web/assistant/README.md`, `crates/acorn-web/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: browser assistant acceptance
- Outcome: Record root and `/acorn/` evidence for consent, selected-file Oakley chat, grounded findings, decline/accept/download, runtime outage, privacy, keyboard/screen reader and unchanged manual/WebMCP behavior.
- Focused validation: fixture browser smoke, network trace, accessibility inspection and opt-in live-model smoke outside CI.
- Handoff: Record reproducible evidence and defects; make ACK-11 eligible after Desktop acceptance.

## ACK-10 - Accept the Desktop assistant flow

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-08; ABW-13/14/15 observed host acceptance for each claimed platform
- Exact write set: `crates/acorn-desktop/acceptance/assistant.md` (new), `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`; external systems: claimed native hosts
- Primary integration lock: Desktop assistant acceptance
- Outcome: Record observed native-host chat, reviewed save, offline launch, runtime outage, cancellation and absence of background upload or agent filesystem authority. State the tested platform matrix accurately.
- Focused validation: fixture service on claimed hosts, offline network trace, selected-file conflict, keyboard/screen reader and opt-in live-model smoke outside CI.
- Handoff: Record reproducible native evidence and remaining blockers; make ACK-11 eligible after browser acceptance.

## ACK-11 - Publish assistant documentation and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-09 and ACK-10 accepted; no outstanding security, privacy or accessibility failure
- Exact write set: `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md`, `docs/src/SUMMARY.md`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md` (delete), `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: assistant documentation and wiki retirement
- Outcome: Document setup, providers, consent, Oakley states, offline/unavailable behavior, limits, grounded findings, fix review and observed platform support. Retire this plan when its acceptance is verified.
- Focused validation: documentation build, `make web-check`, focused assistant tests, wiki validator and `git diff --check`; serialize final workspace gates.
- Handoff: Preserve durable behavior and evidence in product documentation and release history.
