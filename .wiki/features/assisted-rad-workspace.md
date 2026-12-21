---
type: Plan
title: Conversational RAD assistance and reviewed fixes
description: Extend the existing Dioxus Oakley panel with opt-in browser chat, grounded findings, and reviewed fix proposals across browser and desktop without a second frontend.
created: "2026-11-13"
updated: "2026-12-18"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-wasm, acorn-lib]
tags: [feature, assistant, oakley, dioxus, tauri, inference, fixes, privacy, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review - 2026-12-18

Scope: `crates/acorn-web/src/assistant.rs` and `src/assistant/{context,display,review}.rs`, `src/desktop_chat/mod.rs`, `crates/acorn-wasm/web/webmcp.js`, `scripts/assistant-smoke.mjs`, `assistant/README.md`, the web README validation section, and DSH-02/DSH-03 in the browser-workspace plan. ACK-02 through ACK-07 are implemented and pruned. The December 5 note that browser Send was disabled is retired.

# Current evidence

Browser Oakley uses the decided [service boundary](../../crates/acorn-web/assistant/transport-decision.md) and the version 1 [contract](../../crates/acorn-web/assistant/contract.md). The [service README](../../crates/acorn-web/assistant/README.md), `crates/acorn-web/src/assistant.rs` and its `context`, `display` and `review` modules hold the behavior: a dependency-free Node 22 fixture or OpenAI-compatible service, a fingerprinted source projection with source-bound consent, browser chat with reply checks and real Oakley states, local grounding, service- and browser-checked proposals, and an unsaved revalidated review draft with Download. The service does not call Desktop `acorn.check::fixes`. Only the title-revision edit class is exercised end to end.

On 2026-12-18, `scripts/assistant-smoke.mjs` passed all 14 fixture checks in Chromium (Playwright 1.65.0) and WebKit 27.2 at `/` and `/acorn`. The [web README](../../crates/acorn-web/README.md#validation-evidence) lists them; evidence is under `target/assistant-acceptance/`. The smoke compares the source fingerprint and the byte-exact projection before and after accept and download, refuses six tampered replies in flight, and shows that the eleven WebMCP registrations and a readability result are unchanged after chat. Tab from the panel's last enabled control goes to `<body>`, then to the top of the page.

ACK-09 browser acceptance completed on 2026-12-18 and is pruned; the web README holds its evidence. Its observations constrain the remaining work:

- **Live model:** the opt-in run against local Ollama (`qwen2.5-coder:1.5b-base`) exercised the whole path but gave no grounded reply. A base model cannot follow the JSON answer format, and with no `max_tokens` it ran to the 60-second deadline. ACK-12 (completed and pruned the same day) now sends `max_tokens: 4096` and treats a reply cut off at that bound as `502 provider_failed`; the same run then finished in 9 seconds. Grounding quality with an instruction-tuned model is unobserved.
- **Public Pages to loopback:** `jhwohlgemuth.github.io/acorn/` redirects to the HTTP custom domain, which the service cannot allow. On `https://www.jasonwohlgemuth.com/acorn/`, Chromium 158 connects after Local Network Access is granted; WebKit 27.2 blocks the call as mixed content.
- **Accessibility:** the panel's tree is correctly structured, and ACK-13 (completed and pruned the same day) names each proposal and its Accept and Decline buttons with its message, as in "Proposed change fixture-title-string in message 6"; the smoke checks the names are unique. No screen reader has been run.

# Goal

Make Oakley a functional opt-in assistant in the existing Dioxus browser and Desktop workspace. The first milestone is a real browser conversation about a selected Research Activity or diagnostic, backed by an authenticated endpoint with server-held model credentials. The complete assistant outcome also provides grounded explanations, nonexecuting fix proposals, semantic diffs, individual acceptance or decline, revalidation, and explicit download or Desktop save. Manual tools and offline Desktop launch remain usable when chat is unavailable.

CopilotKit, A2UI and a React assistant island are outside this MVP plan. They may be evaluated separately after the Dioxus flow is accepted; no phase or acceptance criterion here depends on them. Needle's current offline route preview is not general conversational inference, and its broader work remains owner-deferred.

# Current evidence and boundaries

- The [Oakley panel](../../crates/acorn-web/src/desktop_chat/mod.rs) owns the launcher, bounded context preview, consent toggle, transcript, composer, cancellation and focus. Browser chat goes through the assistant service (ACK-03); [the browser script](../../crates/acorn-web/src/script/mod.rs) invokes Tauri for Desktop submissions. Reuse this panel instead of creating another chat frontend.
- The [Desktop command](../../crates/acorn-desktop/src/commands.rs) supports an installed ACP agent, a named endpoint and a separate one-prompt Needle route preview. [Endpoint handling](../../crates/acorn-host/src/command/agent/mod.rs) requires HTTPS outside loopback and a native-resolved credential for remote origins. Browser chat needs its own authenticated service boundary; do not expose native commands or credentials to the browser.
- The browser registers eleven bounded WebMCP operations through `crates/acorn-wasm/web/webmcp.js`. The assistant reuses the underlying portable operations with explicit selected-file context. It does not add a second public registration or grant WebMCP write access.
- Browser proposals are checked in the draft. Desktop `acorn.check::fixes` is not on the service path. Never treat model text as an approved edit.
- DSH-02 and DSH-03 native save and selected-root effects are implemented, and their observed acceptance is still open. That blocks claimed Desktop save (ACK-08), not the remaining browser acceptance.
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

The grounded browser chat milestone is implemented against the fixture service. Remaining work is Desktop save and acceptance, not another chat frontend; no phase is ready. ACK-08 stays planned until DSH-02 and DSH-03 have observed acceptance. ACK-10 then needs that save plus DWN-02/DRP-03/DRP-04 for each claimed packaged host. ACK-11 publishes and deletes this plan only after ACK-10. [ASV](assistant-service-hosting.md) can later replace the manual Node start; ACK does not wait for it. The desktop release does not wait for this optional assistant. Reviewed fixes stay behind the [inference trust boundary](../../ARCHITECTURE.md#inference-trust-boundary).

Fixture evidence already covers a selected-file conversation at both base paths, grounded replies, source-bound consent, decline with no mutation, accept with revalidation and download, six tampered replies, cancellation, provider error, timeout, outage, and unchanged WebMCP and manual tools. The live-model path, keyboard order and the public HTTPS-to-loopback call are observed. Still required before this plan can retire: an owner-run live smoke with an instruction-tuned model that shows grounded replies, a spoken screen-reader pass of the browser panel, Desktop save and offline launch, and observed host evidence for every claimed platform. CI uses deterministic fixture replies, not live provider credentials.

# Execution phases

## ACK-08 - Save a reviewed draft through Desktop effects

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: the browser review draft described above; observed DSH-02 native save and DSH-03 selected-root boundaries
- Exact write set: `crates/acorn-web/src/assistant/review.rs`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: Tauri selected-source save boundary
- Outcome: Route only the Dioxus-approved draft through user-mediated native save, rechecking the current selected source before overwrite; preserve the original on conflict. No agent-callable Tauri command.
- Focused validation: native temporary-file, stale content and unauthorized path tests; offline manual-save regression.
- Handoff: Record the native stale-source contract; make ACK-10 eligible.

## ACK-10 - Accept the Desktop assistant flow

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-08; DWN-02/DRP-03/DRP-04 observed host acceptance for each claimed platform
- Exact write set: `crates/acorn-desktop/acceptance/assistant.md` (new), `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`; external systems: claimed native hosts
- Primary integration lock: Desktop assistant acceptance
- Outcome: Record observed native-host chat, reviewed save, offline launch, runtime outage, cancellation and absence of background upload or agent filesystem authority. State the tested platform matrix accurately.
- Focused validation: fixture service on claimed hosts, offline network trace, selected-file conflict, keyboard/screen reader and opt-in live-model smoke outside CI.
- Handoff: Record reproducible native evidence and remaining blockers; make ACK-11 eligible after browser acceptance.

## ACK-11 - Publish assistant documentation and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-10 accepted; owner-recorded evidence of a live smoke with an instruction-tuned model (`ACORN_ASSISTANT_LIVE=1`) showing grounded replies and of a spoken screen-reader pass of the browser panel; no outstanding security, privacy or accessibility failure
- Exact write set: `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md`, `docs/src/SUMMARY.md`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md` (delete), `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: assistant documentation and wiki retirement
- Outcome: Document setup (including that Safari cannot reach a loopback service from an HTTPS page and Chromium asks for Local Network Access), providers, consent, Oakley states, offline/unavailable behavior, limits, grounded findings, fix review and observed platform support. Retire this plan when its acceptance is verified.
- Focused validation: documentation build, `make web-check`, focused assistant tests, wiki validator and `git diff --check`; serialize final workspace gates.
- Handoff: Preserve durable behavior and evidence in product documentation and release history.
