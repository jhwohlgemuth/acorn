---
type: Plan
title: Conversational RAD assistance and reviewed fixes
description: Add opt-in Ask ACORN through the Oakley corner launcher and a CopilotKit chat island, with grounded explanations, bounded A2UI finding surfaces, and reviewed fix proposals in the shared browser and desktop workspace after the desktop shell exists.
created: "2026-11-13"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-wasm, acorn-service, acorn-lib, acorn-cli]
tags: [feature, assistant, copilotkit, oakley, a2ui, dioxus, tauri, inference, fixes, privacy, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-web/src/desktop_chat.rs`, `crates/acorn-web/src/host/local/fixes.rs`, `crates/acorn-desktop/README.md`, `frontend package manifests`; overlapping history through `b8579271` and the existing uncommitted tree. Native Oakley chat and reviewed-copy workflows exist; no CopilotKit/A2UI assistant island or approved renderer fit is established. ACK remains a distinct design/implementation queue. The implemented shell is available for its bounded fit assessment without waiting for the entire ABW acceptance matrix. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Add an optional Ask ACORN experience to the **same Dioxus workspace** in browser and desktop delivery. Its entry point and face is **Oakley**, the ACORN agent's corner chat avatar, whose chat is a CopilotKit chat island. Users can ask about a selected Research Activity or diagnostic, request a grounded explanation, obtain a proposed correction, inspect its semantic diff, accept or decline each change, revalidate the result, and explicitly save or download it. All existing manual tools and offline desktop behavior remain usable without an assistant account or runtime.

**Global prerequisite:** [ABW-11](acorn-browser-workspace/index.md#abw-11--embed-the-shared-dioxus-workspace-in-a-minimal-tauri-shell) must accept the shared-frontend desktop integration before ACK-01 or any other phase begins; the development crate exists, but its manual acceptance remains open. ABW-12 and ABW-17 are additional prerequisites for native save and folder-specific acceptance. This plan does not build a second desktop UI or expand ABW-11's original three native file/folder capabilities.

# Current evidence and boundaries

- The November 29 worktree contains `crates/acorn-desktop/` and automated macOS/Linux development-package evidence in [Linux acceptance](../../crates/acorn-desktop/acceptance/linux.md). The shell is implemented; manual integration acceptance is deferred by the owner. The separately scoped native Oakley Ask entrypoint under ABW-54 does not establish the CopilotKit/A2UI reviewed-fix contract.
- On November 29, the browser installs ten read-only WebMCP tools through `crates/acorn-wasm/web/webmcp.js`, including Format. CopilotKit's WebMCP registration would duplicate this surface; do not replace it or turn fix application into a WebMCP tool.
- `AnalysisReport::suggest_fixes` and `FixReport::build_preview` exist in `acorn-lib`. The native `acorn.check::fixes` capability returns analysis, validated proposals, unified differences, and preview diagnostics without applying them. `acorn ask --interactive` already reviews one document fix at a time, checks source freshness, asks for confirmation, and executes a restricted plan. Reuse these semantics and contracts; do not treat model text as an approved edit.
- CopilotKit's current v2 React SDK supplies chat, frontend tools, tool rendering and human-in-the-loop UI. A static SPA needs a separately hosted TypeScript Copilot Runtime. Its open-source SDK/runtime are MIT; optional Intelligence services are outside this plan. Sources: [repository](https://github.com/CopilotKit/CopilotKit), [React SPA](https://docs.copilotkit.ai/react-spa), [frontend tools](https://docs.copilotkit.ai/frontend-tools), [human review](https://docs.copilotkit.ai/human-in-the-loop), [open-source scope](https://docs.copilotkit.ai/ag2/concepts/oss-vs-enterprise).
- November 27 Oakley design: the [Oakley design reference](../../crates/acorn-web/design-system/oakley/README.md) defines the avatar, four persistent states (idle, thinking, speaking, has news), six one-shot actions, theme inks for Dark, Light and USWDS, and a mock corner-launcher interaction in its offline preview. It has no mouth; states are carried by eyes and the antenna light. The current native shell mounts an interactive Oakley chat launcher; the catalog retains static specimens. ACK-03B owns only the distinct CopilotKit integration and its run-driven states.
- November 27 CopilotKit check: the [releases page](https://github.com/CopilotKit/CopilotKit/releases) lists v1.90.2 (23 November) as latest. The [React SPA guide](https://docs.copilotkit.ai/react-spa) documents the v2 entry points `@copilotkit/react-core/v2`, its self-contained `v2/styles.css`, and `@copilotkit/runtime/v2`. The [slots page](https://docs.copilotkit.ai/custom-look-and-feel/customize-built-in-ui-components) documents `CopilotChat`, `CopilotSidebar` and `CopilotPopup`, a `toggleButton` slot on the popup and sidebar, and a replaceable `messageView.assistantMessage` component. The [headless page](https://docs.copilotkit.ai/custom-look-and-feel/headless-ui) documents `useAgent` exposing `agent.messages` and `agent.isRunning`. These pages do not document external open/close control for the popup, a dedicated avatar prop, or a streaming flag; ACK-01 must confirm the chosen surface against the pinned package rather than rely on them.
- November 24 targeted A2UI review: the offline [ACORN component catalog](../../crates/acorn-web/design-system/README.md) and its [`components.json`](../../crates/acorn-web/design-system/components.json) enumerate static visual specimen families (16 then; 17 since the November 27 `agent-avatar` specimen), source selectors, states and keyboard notes. They are not an A2UI component schema, renderer, or grant of agent authority. The [A2UI specification](https://github.com/a2ui-project/a2ui/blob/main/specification/v1_0/docs/a2ui_protocol.md#the-component-catalog) defines catalogs of renderable component types, property schemas and functions; its [protocol messages](https://github.com/a2ui-project/a2ui/blob/main/specification/v1_0/docs/a2ui_protocol.md#protocol-overview--data-flow) describe streamed surfaces over a separate transport. [CopilotKit v2 documentation](https://docs.copilotkit.ai/teams/ag2/generative-ui/a2ui) describes an integrated A2UI renderer and runtime middleware. These sources establish a plausible integration path, not compatibility with ACORN's pinned build, CopilotKit package version, protocol version, theme, or accessibility contract. ACK-01 must test that path before it is chosen.
- The present About copy promises no telemetry and local files stay on-device unless the user requests a remote load. Assistant use must therefore be explicitly enabled, show exactly which content will be transmitted, and never ship a model key to the client. Disable CopilotKit OSS runtime telemetry and verify its documented opt-out; document provider-side data handling separately. Source: [telemetry](https://docs.copilotkit.ai/a2a/telemetry).

# Product and architecture contract

1. **One shared view:** Dioxus owns route, selection, form state, review state, accessible focus, and user-facing save/download controls. A lazy React island owns only CopilotKit's chat and registered tool/render components. A narrow, versioned JSON/event bridge carries selected file ID, content fingerprint, bounded diagnostic excerpts, and user-initiated requests. It never grants an agent a Tauri command handle or a reusable filesystem path.
2. **One opt-in runtime:** The browser and desktop panel connect to a separately configured, authenticated TypeScript Copilot Runtime over HTTPS or an explicitly configured loopback development endpoint. The runtime hosts an agent and server-side model credentials. No assistant code loads and no research content leaves the workspace before the user enables the feature and confirms the selected content. Unavailable runtime produces a clear disabled state and preserves manual tools. Desktop offline launch must remain network silent.
3. **Grounded answers:** Read-only calls use the current bounded WASM operations for selected content; every answer about a finding references its diagnostic path, code, or category. General knowledge answers are identified as such. The agent gets a minimal tool list and may not claim a validation result it did not receive. Existing WebMCP registration remains independent.
4. **Fix contract:** The model may ask for a fix proposal, but ACORN validates its shape, provenance, scope, and source fingerprint and produces a preview. Where the host `check::fixes` capability is available, a server-side adapter accepts only explicitly transmitted text and returns nonexecuting proposals/diffs. The UI must not expose a general path or command argument to that adapter. For a selected browser document, proposal application first changes only a review draft; the user confirms each change, ACORN revalidates it, and the user explicitly downloads it. On desktop, the same reviewed draft uses ABW-12's user-mediated save path, with stale-source rejection before overwrite. Unsupported fix kinds remain explanation-only.
5. **Security and privacy:** Authenticate runtime requests and scope threads to the current user/session; bound request, response, history, tool steps, rate, and timeout. Require an explicit content-transmission choice for each newly selected source. Redact credentials and remote URLs from prompts and logs. No automatic apply, remote tile/asset load, background upload, persistent transcript, Intelligence, memory, or analytics. Escape untrusted document text and tool output in the chat/review UI. Browser CSP/CORS and desktop Tauri origin/allowlist changes must be scoped to the configured assistant endpoint. A local model provider can be configured at the runtime; offline availability is claimed only after an observed end-to-end test.
6. **Curated agent UI:** If ACK-01 proves a compatible A2UI path, use a separate, locally bundled catalog for the assistant React island, derived from the current design system's visual language. The static `design-system/components.json` remains a specimen index, not an A2UI wire contract. Begin with a small, versioned set of read-only text, diagnostic summary, finding and comparison surfaces. Define typed props, data limits, accessible labels, a local renderer mapping, and a strict allowlist; reject unknown components, properties, functions and malformed or oversized updates. The agent cannot compose the workspace shell, editor, map, consent dialog, fix approval, download, or native save. Dioxus remains the authority for those actions. A2UI is presentation data and neither replaces ACP/MCP/WebMCP transport and tools nor grants tool, file, or Tauri authority. If the compatibility proof fails, retain deterministic CopilotKit render components and record the measured no-go before ACK-01A.
7. **Oakley is the CopilotKit chat's launcher and face:** Dioxus renders the Oakley launcher from the design reference's inline SVG with no CopilotKit code, assistant asset, or network request; it is visible only when the assistant is configured and stays a native button with an accurate accessible name. Activating it opens a Dioxus-owned panel, runs the existing consent flow, and only then lazily mounts an embedded CopilotKit chat inside that panel. CopilotKit's own popup toggle is not used, so open, close and focus stay Dioxus-owned. Oakley's state follows the CopilotKit agent's run and message state through typed, inert bridge events: thinking while a run is in progress, speaking while an assistant message streams, has news when an assistant message arrives while the panel is closed, idle otherwise. One-shot actions mirror panel events (hop on open, wink on close, double blink when a reply finishes, wiggle on all-pass results). The assistant message avatar in the chat is Oakley. Oakley never displays content the agent did not send, gains no tool or native authority, has no mouth, honors reduced motion, and follows the Dark, Light and USWDS inks. Configured ACP/MCP/endpoint sessions from ABW-54 are not surfaced through Oakley unless a later phase adds that explicitly.

# Dependencies and acceptance

The implemented desktop shell supports ACK-01 compatibility decision → ACK-01A contract → ACK-02/03 → ACK-03B Oakley launcher → ACK-03A curated UI catalog → ACK-04–07. ACK-08 additionally consumes implemented native file/folder/save contracts; ACK-09/10 accept the browser and desktop independently; ACK-11 waits for both. ACK-03A implements the selected A2UI path only if ACK-01 proves it; otherwise it records the deterministic renderer mapping and skips A2UI protocol claims. Shared `acorn-web` files, npm lockfile, workspace manifests, MCP registration and CI/Make changes serialize with the corresponding ABW, frontend-quality, interactive-chat and WebMCP owners. The desktop release plan does not wait for this optional feature; this plan does not claim signed installers.

Acceptance requires: a real selected-file conversation in both browser and desktop, opened from the Oakley launcher into the CopilotKit chat, with Oakley's idle, thinking, speaking and has-news states driven by the real agent run and no CopilotKit asset or request before opt-in; grounded diagnostic explanations; a declined fix with zero source mutation; an accepted fix with a visible diff, current-source check, revalidation and explicit download/save; blocked stale, malformed, oversized and out-of-scope proposals; offline desktop launch with no assistant requests; a runtime outage that leaves all nine manual tools working; verified no duplicate WebMCP registrations; keyboard and screen-reader review flow; model keys absent from distributable assets; and an opt-out telemetry check. The ACK-01 decision must name the tested CopilotKit/A2UI protocol and renderer versions, bundle cost, supported subset and any no-go. If A2UI is selected, fixture streams must prove valid incremental render/update/removal, rejection of unsupported components and function calls, bounded data, accessible labels and focus, and no mutation or native authority from an agent surface. The assistant catalog and the static design specimen index remain separately validated. Tests must use fixture model responses by default; opt-in live provider checks must not enter required CI.

# Execution phases

## ACK-01 — Decide A2UI compatibility after desktop creation

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: implemented desktop shell and shared-frontend digest; claim shared-UI/workspace-manifest ownership for the bounded fit assessment; retain the go/no-go decision before implementation
- Exact write set: `crates/acorn-web/assistant/a2ui-evaluation.md` (new), `crates/acorn-web/assistant/probe/` (new), `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: assistant renderer and package feasibility
- Outcome: Against the ABW-11 shared frontend, test a pinned CopilotKit v2 package set and its documented A2UI renderer with a tiny local fixture stream: create a finding surface, update its data, reject an unknown component/function, and remove it. Measure lazy-bundle cost, CSS/theme isolation, keyboard/focus behavior, protocol-version compatibility, runtime requirements and whether the React island stays bounded. Compare with deterministic CopilotKit render components. Also confirm, against the pinned v2 package, that an embedded `CopilotChat` can mount inside a host-owned panel, that `useAgent` run and message state is sufficient to drive Oakley's thinking, speaking and has-news states, and that the assistant message component can show the Oakley avatar. Record an explicit go/no-go and the exact supported version/subset; a no-go keeps the assistant outcome and chooses deterministic rendering without claiming A2UI support. No agent-controlled action is wired here.
- Focused validation: Run the probe's fixture and browser checks at root and `/acorn/`, `make web-check`, `make web-build`, `cargo xtask verify-web`, and an ABW-11 desktop smoke build; inspect output for one WASM payload, no eager assistant request, and the measured local asset delta.
- Handoff: Record package/protocol pins, evidence, rejection behavior and the selected render path; make ACK-01A eligible.

## ACK-01A — Freeze the shared assistant and render contract

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-01 decision and implemented ABW-11 desktop shell contract; no concurrent shared-UI or workspace-manifest owner
- Exact write set: `crates/acorn-web/assistant/contract.md` (new), `crates/acorn-web/assistant/bridge.schema.json` (new), `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: shared browser/desktop assistant contract
- Outcome: Freeze versioned bridge DTOs, content-transmission and approval states, bounded renderer inputs, the Oakley status events (`idle`, `thinking`, `speaking`, `news`) and panel open/close events, and the ACK-01 selected package/render path. Specify the A2UI catalog ID/version and capability negotiation only if proven; otherwise specify deterministic render components. Keep A2UI messages out of the Dioxus state bridge except for explicitly typed, inert display data. Record network, bundle and offline limits.
- Focused validation: Schema fixture validation, `make web-check`, `make web-build`, `cargo xtask verify-web`, and an ABW-11 desktop smoke build; verify replacement clears consent and no assistant asset or request loads before opt-in.
- Handoff: Commit the bridge and selected render contract; make ACK-02 eligible.

## ACK-02 — Add Dioxus selection and consent state

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-01A
- Exact write set: `crates/acorn-web/src/assistant.rs` (new), `crates/acorn-web/src/lib.rs`, `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/tests/assistant.rs` (new), `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: shared Dioxus state and route
- Outcome: Add an Ask entry for a selected file or diagnostic, bounded context projection, explicit per-source transmission consent, and deterministic reset on file replacement/clear. No network call or model UI in this phase.
- Focused validation: targeted `acorn-web` session/assistant tests and `make web-check`; verify selection changes cannot reuse prior consent.
- Handoff: Preserve the bridge state contract in tests; make ACK-03 eligible.

## ACK-03 — Mount a lazy, accessible CopilotKit chat island

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-02
- Exact write set: `crates/acorn-web/assistant/package.json` (new), `crates/acorn-web/assistant/package-lock.json` (new), `crates/acorn-web/assistant/src/` (new), `crates/acorn-web/scripts/build-assistant.mjs` (new), `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/assets/app.css`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: frontend assistant asset and chat island
- Outcome: Mount/unmount CopilotKit's React provider/chat only after the user opens Ask, relay bounded selection context, and render loading, unavailable, cancellation, empty and error states with Dioxus-owned focus restoration. Use the frozen bridge, without exposing raw Tauri APIs.
- Focused validation: assistant component/bridge tests, `make web-build`, and browser smoke at root and `/acorn/` base paths; check keyboard focus and zero requests before opt-in.
- Handoff: Record bundle delta and lazy-load evidence; make ACK-03B eligible.

## ACK-03B — Open the CopilotKit chat from the Oakley launcher

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-03 and the ACK-01 confirmation of embedded `CopilotChat` and `useAgent` run state; no concurrent shared-UI or assistant-asset owner
- Exact write set: `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/src/assistant/oakley.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/assistant/src/` (existing after ACK-03), `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-web/assistant/src/tests/`, `crates/acorn-web/design-system/oakley/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: frontend assistant asset and chat island
- Outcome: Replace the noninteractive Oakley preview with the corner launcher from the design reference, rendered by Dioxus as inline SVG with mask IDs unique per instance. Opening it shows the Dioxus-owned panel and consent flow, then mounts the ACK-03 embedded CopilotKit chat; closing unmounts nothing the user has not dismissed and restores focus to the launcher. The island relays `useAgent` run/message changes as the frozen Oakley status events, and Dioxus maps them to the idle, thinking, speaking and has-news states, the unread badge and the one-shot actions. The chat's assistant message component shows the Oakley avatar. Apply the Dark, Light and USWDS inks and reduced-motion rules; add no mouth, tool or native authority.
- Focused validation: Dioxus tests for state mapping, badge clearing on open, and per-instance mask IDs; island tests with a fixture agent that runs, streams and finishes a reply while the panel is open and closed; browser smoke at root and `/acorn/` checking zero CopilotKit requests before opt-in, launcher keyboard activation and focus return, each state with a fixture run, all three themes, reduced motion, and a runtime outage leaving Oakley idle with a clear unavailable message.
- Handoff: Record the state-to-event mapping, bundle delta and screenshots in the Oakley README; make ACK-03A eligible.

## ACK-03A — Build the curated assistant component catalog

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-03B and the ACK-01 render-path decision; no concurrent browser design-system or assistant-asset owner
- Exact write set: `crates/acorn-web/assistant/catalog/` (new), `crates/acorn-web/assistant/src/` (existing after ACK-03), `crates/acorn-web/assistant/src/tests/` (new), `crates/acorn-web/assistant/README.md` (new), `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: assistant catalog and React renderer
- Outcome: If A2UI passed, define a pinned A2UI catalog with typed, bounded read-only text, diagnostic summary, finding and comparison components, map each to locally styled accessible React output, and validate agent messages against the declared component/function allowlist. Derive names, states and theme tokens from `design-system/components.json` without converting or exposing every specimen family. Register no agent-callable mutation or native function; approval and save remain Dioxus-owned. If A2UI failed, implement and document equivalent deterministic render components under the same bounded display contract, with no A2UI compliance claim.
- Focused validation: Fixture streams cover valid create/update/delete, unknown component/property/function, malformed and oversized data, escaped source text, labels, keyboard/focus, both themes and USWDS, root and `/acorn/` builds; assert the static catalog remains a specimen index (17 families, including `agent-avatar`, at the time of writing) and manual controls do not become agent surfaces.
- Handoff: Record the supported catalog ID/version or deterministic mapping, screenshots and validation results; make ACK-04 eligible.

## ACK-04 — Provide an authenticated opt-in agent runtime

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-03A and an approved deployment origin or explicitly local development endpoint
- Exact write set: `crates/acorn-web/assistant/server/` (new), `crates/acorn-web/assistant/package.json`, `crates/acorn-web/assistant/package-lock.json`, `crates/acorn-web/assistant/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: assistant runtime and authentication boundary
- Outcome: Run a pinned TypeScript Copilot Runtime with server-held model credentials, authenticated thread ownership, bounded turns/bytes/steps/timeouts, exact CORS origins, redacted logs and telemetry disabled. Enable A2UI middleware only for the ACK-01 proved protocol/version and agent scope when that render path was selected; otherwise use deterministic rendering. Support configured model endpoints without shipping a provider key to clients; no ACORN write tool.
- Focused validation: fixture-agent HTTP tests for unauthenticated access, cross-session thread access, CORS, limits, cancellation and telemetry configuration; inspect a packaged frontend for secrets.
- Handoff: Record deployment settings, provider boundary and observed request routing; make ACK-05 eligible.

## ACK-05 — Ground Ask ACORN in read-only ACORN tools

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-04
- Exact write set: `crates/acorn-web/assistant/src/tools.ts` (new), `crates/acorn-web/assistant/src/finding-card.tsx` (new), `crates/acorn-web/assistant/server/agent.ts` (new), `crates/acorn-web/assistant/src/tests/` (new), `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: assistant read-only tool registry
- Outcome: Register selected-file validation, metadata-standard checks, identifier inspection, FAIR and diff as bounded frontend tools over the existing WASM bridge. Render finding references and actual diagnostic data through the ACK-03A read-only catalog or deterministic mapping; make unsupported questions explicit. Keep the existing ten WebMCP registrations unchanged.
- Focused validation: deterministic fixture conversations for each read-only tool, unsupported input, oversized output and prompt-injection text; verify WebMCP names/count and manual routes remain unchanged.
- Handoff: Record grounded-answer examples and tool bounds; make ACK-06 eligible.

## ACK-06 — Expose nonexecuting ACORN fix proposals

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-05; confirm the existing `acorn.check::fixes` capability accepts explicitly supplied text on the selected host transport
- Exact write set: `crates/acorn-web/assistant/server/fixes.ts` (new), `crates/acorn-web/assistant/server/agent.ts`, `crates/acorn-web/assistant/src/fix-card.tsx` (new), `crates/acorn-web/assistant/src/tests/` (new), `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: check/fix proposal adapter
- Outcome: Send only user-confirmed bounded source text to the host fix capability, return ACORN-validated proposals and unified diffs, and present per-fix provenance, risk, finding and preview failure in an app-owned review card. An A2UI surface may summarize a proposal but cannot accept/decline it or dispatch an effect. Reject path-bearing requests and never register an apply tool with the agent. When a full host check is unavailable, show the precise capability gap rather than fabricating a fix.
- Focused validation: fixture MCP/backend tests for allowed text, refused inference, malformed proposal, wrong target, no diff and bounded result; browser review-card rendering tests.
- Handoff: Record adapter transport and supported fix classes; make ACK-07 eligible.

## ACK-07 — Apply approved edits to a browser review draft

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-06
- Exact write set: `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assistant/src/fix-card.tsx`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-web/assistant/src/tests/`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: browser reviewed-draft state
- Outcome: Make Accept and Decline Dioxus-owned user actions. Compare original fingerprint, materialize only the approved document change in an unsaved draft, revalidate with WASM, and offer explicit browser download. Recipes, external effects and multi-file writes stay unavailable.
- Focused validation: accepted/declined/stale/invalid/multiple-proposal tests and browser download byte comparison.
- Handoff: Preserve the no-agent-write invariant in tests and document the exact supported edit class; make ACK-08 and ACK-09 eligible.

## ACK-08 — Save a reviewed draft through desktop effects

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-07; accepted ABW-12 native save effect and ABW-17 selected-root boundary
- Exact write set: `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: Tauri selected-source save boundary
- Outcome: Route the Dioxus-approved draft through ABW's existing user-mediated save effect. Recheck the selected native source before overwrite; preserve the original and report conflict when stale. Add no agent-callable Tauri command or new filesystem authority.
- Focused validation: desktop Tauri command tests against a temporary selected file, stale content, and an unauthorized path; offline manual save regression.
- Handoff: Record the native stale-source contract and make ACK-10 eligible.

## ACK-09 — Accept the browser assistant flow

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-07
- Exact write set: `crates/acorn-web/scripts/assistant-smoke.mjs` (new), `crates/acorn-web/assistant/README.md`, `crates/acorn-web/README.md`, `.wiki/features/assisted-rad-workspace.md`
- Primary integration lock: browser assistant acceptance
- Outcome: Record root and `/acorn/` browser evidence for the Oakley launcher and its run-driven states, consent, selected-file chat, grounded findings, proposal/decline/accept/download, runtime failure, privacy disclosure, keyboard and screen-reader operation, and unchanged ten-tool WebMCP/manual behavior. For the A2UI path, record catalog/version negotiation, accepted streamed finding updates, rejected unsupported UI/function calls, and proof that review actions remain Dioxus-owned; for the deterministic path, record its bounded render mapping and the ACK-01 no-go.
- Focused validation: fixture-backed browser smoke at both base paths, browser network trace, accessibility inspection of generated finding surfaces and app-owned review controls, and opt-in live model smoke outside required CI.
- Handoff: Record reproducible evidence and any exact browser defect; make ACK-11 eligible after desktop acceptance.

## ACK-10 — Accept the desktop assistant flow

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-08; ABW-13/14/15 native host acceptance for each claimed platform
- Exact write set: `crates/acorn-desktop/acceptance/assistant.md` (new), `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md`; external systems: only the native hosts already used by ABW-13/14/15
- Primary integration lock: desktop assistant acceptance
- Outcome: Record observed native-host evidence for the Oakley launcher, opt-in chat, review/save, offline launch, runtime outage, no background network or agent filesystem access, and the declared platform matrix. Check the ACK-01 selected display path under the packaged webview, including A2UI surface rejection and no native authority if selected. Document unobserved platforms honestly.
- Focused validation: fixture runtime on each claimed native host, offline/network trace, selected-file conflict case, accepted/rejected display fixture, keyboard/screen-reader review, and opt-in live model smoke outside required CI.
- Handoff: Record reproducible native evidence and exact remaining host blockers; make ACK-11 eligible after browser acceptance.

## ACK-11 — Publish assistant documentation and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACK-09 and ACK-10 accepted; no outstanding security, privacy or accessibility failure
- Exact write set: `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md`, `docs/src/SUMMARY.md`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/assisted-rad-workspace.md` (delete), `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: assistant product documentation and wiki retirement
- Outcome: Publish setup, the Oakley launcher and its states, supported providers, data-sharing semantics, offline/unavailable behavior, limits, fix-review guarantees, the selected A2UI catalog/protocol support or documented no-go, and the tested platform matrix. Keep the design-system specimen index documented as a separate visual reference. Remove this plan and all index/network/lane references after its acceptance is verified.
- Focused validation: documentation build, `make web-check`, focused assistant tests, wiki validator and `git diff --check`; serialize final `make lint` and `make test` after concurrent implementations settle.
- Handoff: Retain durable behavior and test evidence in product documentation and release history, with no completed plan stub.
