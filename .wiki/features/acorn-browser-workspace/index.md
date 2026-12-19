---
type: Plan
title: Rust browser and Tauri desktop workspace for ACORN tools
description: Prioritize desktop and web capability and UX; consolidate testing and acceptance at the end, defer Needle indefinitely, and retain the deferred Windows track.
created: "2026-11-07"
updated: "2026-12-15"
difficulty: high
impact: high
package: [workspace, acorn-web, acorn-desktop, acorn-wasm, acorn-host, acorn-service, acorn-analysis, acorn-schema, acorn-cli, acorn-daemon, acorn-server]
tags: [feature, browser, desktop, tauri, rust, wasm, webmcp, dioxus, react, shadcn, dashboard, resium, cesiumjs, geospatial, accessibility, ornl, os:windows, os:macos, os:linux, os:debian, packaging, winget, scoop, appimage, homebrew, skills]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: shared Dioxus route and page ownership, `crates/acorn-web/src/host.rs`, `crates/acorn-desktop/src/commands/`, `crates/acorn-host/src/command/`, desktop acceptance/release manifests, and current child-plan links. The requested shared/macOS/Linux capability batch remains implemented. The 2026-12-09 review found no active Terminal page or Copilot CLI profile and added independent executable plans rather than expanding this acceptance plan. Remaining ABW phases are acceptance, actual channel delivery, the reproduced system Save-panel blocker, and owner-deferred Windows/signing work. Retain worksheet names and IDs; neither Needle nor Windows gates shared capability. Source inspection is distinguished from fresh execution acceptance.


# Remaining outcome

Finish acceptance and channel delivery for the implemented browser/desktop workspace. The owner prioritizes capability/UX and has deferred manual acceptance, Windows, Needle and trusted desktop signing as described below. Completed implementation details are maintained in the [workspace guide](../../../crates/acorn-web/README.md), [desktop guide](../../../crates/acorn-desktop/README.md), [capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md) and typed host/desktop contracts, rather than as a historical task ledger here.

# Current evidence

The shared Dioxus app, native shell/companion/credentials, content selection, local/repository/intake workflows, maps/CZML, exports, agents/MCP, models, daemon/servers, Rhai, provisioning, reports and bot status are implemented. Source, unit/IPC fixtures and earlier packaged/browser observations establish capability; they do not close the full live-provider/native/accessibility matrix. Multi-bucket state/controls and hosted bot observation are already accepted at their defined fixture boundary. The ORNL marker fulfills the owner-selected 3D-object outcome. Full React/shadcn migration is cancelled; modular Dioxus themes have a separate plan.

The manual macOS ARM64 preview and separate `acorn-desktop-preview` cask have published-byte evidence recorded in the desktop guide. Trusted channels remain pending in the bundled manifest. ABW-97's disabled Save state reproduced in Apple TextEdit as well as ACORN; application responsibility has not been established. An optimized rebuild does not resolve that host observation.

# Desktop follow-on map

ABW remains the shared shell, host authority, acceptance and publication umbrella. New capabilities get independent plans and return their observed rows here at release:

| Capability | Owner | ABW relationship |
| --- | --- | --- |
| In-app ACORN command composition, output, and cancellation | [Desktop Terminal](../desktop-terminal.md) | Consumes ABW selected-root, companion, write-review, save and process-lifecycle boundaries; adds no arbitrary shell |
| GitHub Copilot CLI selection beside Claude, Codex and OpenCode | [Copilot CLI agent](../copilot-cli-agent.md) | Extends ABW-54 without changing consent, selected-context or deny-mutation policy |
| Deterministic-first RAD enrichment and reviewed agent assistance | [Discovery and Enrichment](../discovery-enrichment/index.md) | ABW-50 and ABW-51 consume completed child contracts; broad ABW acceptance does not block each child |
| Image similarity and duplicate evidence | [Visual media similarity](../visual-media-similarity.md) | Reports into existing reviewed report/media surfaces; no automatic source replacement |
| Non-RAD concepts, reasoning and nanopublications | [Ontology, Reasoning, and Nanopublications](../ontology-reasoning/index.md) | Extends the read-only Graph after RAD graph acceptance; ABW-65 identity/source behavior remains the baseline |
| Existing RAD templates, graph, theme and agent chat | TPL, GPH, USW and ACK plans | These remain separately owned acceptance/implementation children rather than missing ABW features |
| Publishable workspace design system for downstream apps and agents | [Workspace design system publication](../../refactors/published-workspace-design-system.md) | Consumes the shared production UI, catalog, Storybook and theme contract; static consumption does not replace native ABW behavior or acceptance |
| `.wiki` portfolio browsing and the multi-skill development workflow | Implemented in the shared ACORN workspace | Browser evidence and remaining platform acceptance are recorded in the [native capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md#planning-and-skill-migration-closeout-december-15-2026); ABW-08/09/14/15/97 own outstanding observations. No parallel shell or source authority was added. |

The principal remaining ABW work is:

- acceptance of implemented local, repository, report, agent, MCP, model, daemon/server, extension, publication and bot workflows;
- native dialog/provider/accessibility/package observations on supported hosts;
- the unresolved macOS Save-state diagnosis;
- trusted release signing/publication channels; and
- explicit Windows/Needle resumption where noted.

# Release contract

Release identity, GitLab generic-package destination, existing Homebrew tap, immutable filenames/digests, shared manifest validation, review/publish tooling and native CI candidate jobs are implemented and documented in the [desktop publication contract](../../../crates/acorn-desktop/release/contract.md). Their implementation phase is pruned. ABW-31 retains Install fixture/runtime acceptance; ABW-25/26/27/30 retain actual trusted artifact/channel and lifecycle evidence. The landing page is `https://www.jasonwohlgemuth.com/acorn`; binary hosting is the existing ACORN GitLab project. Preview publication does not activate trusted Install rows.

# Acceptance references and boundaries

Use the unchanged [worksheet names and check IDs](acceptance-reference.md) from the [canonical checklist](../../../crates/acorn-desktop/acceptance/abw-checklist.md) and its printable PDF. Report the check ID, worksheet, platform/build, expected/actual behavior and evidence. An unchecked box is not a pass. The worksheet reference maps completed implementation IDs to their remaining acceptance owners.

Retain the [transfer](transfer-contract.md), [callback delivery](intake-delivery-contract.md), [polling](intake-polling-contract.md) and [effectful workflow](effectful-workflow-contract.md) contracts as constraints during acceptance. Earlier approvals cover their implementation; actual external effects still require the in-app review/consent described by those contracts. Bot deployments use ad hoc private-network origins, not a fixed public URL.

- No active implementation lock is held merely because acceptance is pending. Claim the exact test/evidence files before a session; shared manifests/UI/commands require coordination for a discovered repair.
- Needle work is indefinitely deferred. Windows phases require explicit owner resumption; missing Windows evidence does not block shared/macOS/Linux capability work.
- Developer ID signing/notarization are owner-deferred alongside acceptance. Manual preview artifacts remain a separate supported delivery path. Daemon Minisign releases have their own ACD plan and are not Apple signing.
- Native shell/file/companion/credential APIs are implemented prerequisites for TPL and ACK. Each consumer retains its own integration and acceptance criteria; broad ABW acceptance is not an implementation gate.
- Run focused checks after a repair, then the final matrix and serialized workspace gates. Do not infer native dialogs, live providers, assistive technology, signing or package installation from mocked browser tests.

# Bot observation boundary

The bot remains the source of state; SSE carries observation from bot to viewer only. It does not replace GitLab webhook POST or polling, does not authorize bot controls, and leaves GitLab ingress and durable work processing on their existing contracts. A disconnected viewer shows stale status and obtains a fresh snapshot on reconnect. ABW-53 separately owns local `acornd` management; any future bot control action needs its own typed operation, authority and acceptance plan. The Vergil deployment and callback acceptance plan remains independent.

The bounded authenticated `/state` and `/events` feed, native protected-credential bridge and shared desktop/browser dashboard are implemented; the owner approved the breaking `/state` authentication change and exact browser-origin allowlist on 2026-11-30. On 2026-12-10 the owner accepted loopback evidence for the feed: `acorn-lib` bot tests cover the dedicated bearer and exact origin, refused query tokens, 16-stream capacity and its release, unread clients that neither delay polling nor receive replayed states, a reconnect that gets a fresh snapshot with no event IDs or replay, a restart with a rotated token that refuses the previous one, 15-second heartbeats and 15-minute expiry. Hosted-web observation is fixture-accepted. Live deployment connectivity is accepted only through ABW-70.

# Execution phases

The original IDs and headings below remain stable for worksheet references. Capability phases now contain only their outstanding acceptance outcome. Each session is bounded to five active hours; split an oversized matrix into explicit follow-up slices instead of declaring unobserved rows complete.

## ABW-50 — Review local creation and mutation workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-49 local-check and ABW-12 selected-file contracts; their acceptance is deferred; exclusive native mutation UI owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: reviewed local write contract
- Outcome: Accept the implemented local creation, formatting, link/SWHID, reviewed fixes and enrichment against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Per-command fixture results, denied/stale/changed source, cancel, selected-root confinement, preview versus applied bytes, rollback on failure, and no arbitrary path or command invocation.
- Handoff: Record row-level local parity, remove ABW-50, and continue ABW-51 independently of pending mutation acceptance. Needle-backed fix generation remains indefinitely deferred; non-Needle preview/apply flows remain in scope.

## ABW-51 — Add consented repository and intake workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-48 scoped credentials and ABW-45 companion contracts; acceptance deferred; configured sources required only for actual remote operations
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop source and network authority
- November 30 callback follow-up: owner-approved exact-selection delivery is implemented and under verification. Read-only existing-SQLite preview, scoped protected callback URLs, digest-bound selection, atomic claims/receipts, stop-on-failure and offline interruption receipt lookup now span CLI, host, native IPC and desktop controls. Live configured-target acceptance remains deferred; remote polling/run is separate and has a [reviewed capture/admission proposal](intake-polling-contract.md) approved by the owner on November 30.
- Remote discovery follow-up: bounded public DOE CODE project/people/organization searches now use the existing CLI with organization filtering, explicit manual pages, source-bound consent and report Save. Two host refusal/command fixtures and actual CLI offline argument validation pass. Reviewed DOI/arXiv/Handle/ISNI/ORCID/RAiD/ROR/SWHID resolution is now implemented as a separate bounded follow-up, including fixed-origin protected ORCID/RAiD profiles, exact-list validation, credential-echo refusal and explicit report Save. Five host resolver tests and frontend extraction tests pass. Discovery/resolution and DOE CODE reports now include opt-in partial project drafts using the existing identity grouping and lossless RAD mapping. Source-evidence review precedes explicit Add/Save; Add selects the new editor content and preserves existing files. `gather --drafts` requires disabled database persistence and leaves ordinary report output unchanged. Two library projection tests, one real CLI boundary fixture and one real native captured-document fixture pass. Complete and validate drafts before selected-RAD enrichment or reviewed intake; custom RAiD service points remain outside the lookup adapter. A separate native-selected SQLite admission flow now previews canonical candidate merging without writes and requires a one-use exact review before transactional admission; ambiguous matches, trigger-bearing tables and stale proposals are refused. Loaded repository diagnostics are implemented under ABW-49. No live provider requests were performed.
- Outcome: Accept the implemented repository downloads, reviewed transfers, remote intake, SQLite admission, graduation and exact reviewed callback delivery against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Offline, private/public source, wrong-host token, redirect, cancellation, partial download, input/output bounds and CLI-equivalent fixture outcomes; consent shown before network access.
- Handoff: Record provider and offline evidence, remove ABW-51, and make ABW-52 ready.

## ABW-44 — Visualize the loaded project buckets on Cesium

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: verified multi-bucket state and controls; existing index projection and organization/ROR bridge; ABW-65 acceptance deferred; exclusive geospatial owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: Make the primary workflow explicit and complete: **Home loads files, Portfolio validates projects, and Geospatial displays every unique ROR referenced by each validated project on the globe**. A validated project contributes all of its distinct resolved ROR organizations and preserves the project-to-organization membership for filtering and selection. Deduplicate repeated ROR values across files and projects, retain every distinct ROR without silently truncating the validated-project set, keep unresolved or locationless RORs visible in the equivalent table with an explanation, and never add RORs from invalid or unvalidated files. Accept the implemented source-aware project maps, selection, accessible fallback and corresponding worksheet/platform matrix; open a bounded repair phase for defects rather than claiming an unchecked pass.
- Focused validation: Load mixed/duplicate files on Home, validate them in Portfolio, then verify Geospatial contains one map point for every distinct resolved ROR referenced by every validated project. Cover projects spanning organizations, one organization used by multiple projects, one project with more than 1,000 referenced organizations, invalid/unvalidated and locationless records excluded from map points but reported correctly, duplicate HTTP/HTTPS/bare ROR forms, filter/selection and table/marker parity, replacement/restoration, no-network default, and bounded rendering that preserves complete membership/results rather than dropping validated project RORs. ABW-09 owns accessible-table equivalence.
- Handoff: Record the implemented project DTO and fallback contract; continue ABW-72. Preserve final test/resource obligations under ABW-18.

## ABW-72 — Load local CZML on the Cesium globe

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-44 project-map contract implemented; retain the specified 2 MiB/1,000-packet bounds; ABW-18 measurements deferred; exclusive geospatial owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: Cesium viewer data-source and local drop lifecycle
- Outcome: Accept the implemented bounded local CZML loading, playback, replacement, rejection and cleanup against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Geospatial unit tests for static/time-varying CZML, size/packet bounds, malformed JSON, external resource references, and replacement/clear; built Chromium drag/drop and picker smoke at root and `/acorn/` base paths, visible status and route-away/remount cleanup, WebGL failure, marker/table parity, and network inspection proving no request from dropped content. Record viewer memory and interaction response against ABW-18's measured budget; a budget failure becomes a bounded repair phase. ABW-09 owns keyboard and announced-status acceptance.
- Handoff: Preserve the local-file contract, limits, accessible summary, and observed budget in the browser README; remove ABW-72 and make its geospatial row eligible for ABW-08.

## ABW-46 — Export PDF from a selected desktop source

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45/12 artifact and save contracts; acceptance/testing deferred to the final stage
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: typed native export IPC
- Outcome: Accept the implemented JSON/YAML and selected-folder PDF preparation, authored media, preview and native Save against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fixture PDF and report output, cancel/failure/oversize cases, missing Chromium state, selected-source freshness, wrong-window invoke denial, and browser route regression.
- Handoff: Record renderer and artifact evidence, remove ABW-46, and make ABW-47 ready.

## ABW-47 — Export PowerPoint and remaining native formats

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-46 artifact boundary; acceptance/testing deferred to the final stage
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: native export format contract
- Outcome: Accept the implemented PPTX, directory/BagIt, linked-data and combined-report exports against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: One golden artifact per format family, PPTX structure/openability, malformed source, cancellation, destination collision, size bounds and source/CLI equivalence; matrix records any host-only prerequisite.
- Handoff: Record the supported format/renderer matrix and remove ABW-47.

## ABW-49 — Expose local checks and diagnostics

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45 companion boundary; finish missing diagnostic surfaces now, defer broader fixture and acceptance work
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: local diagnostic command contract
- Outcome: Accept the implemented all supported check categories, directory/repository and committed-history diagnostics, and reviewed repairs against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Loaded snapshot evidence: offline diagnostics now accept the exact loaded workspace or one source-qualified repository bucket, preserving sibling files, loaded revision, limits and source/options freshness. Three frontend selection fixtures, native authority/refusal coverage and an actual CLI schema-failure fixture pass. Reports redact both absolute staging paths and CLI-relative temporary basenames. This snapshot covers loaded files. A separate native-selected repository flow now pins revisions, reads committed blobs without checkout/fetch, reports deletions and checks the bounded snapshot offline; working files remain unchanged.
- Active contract: diagnostic UX, directory and pinned-repository operations are implemented; defer category/network/prerequisite fixture expansion to the final stage. Preserve opt-in `check --output json-report` with versioned category execution metadata; preserve the existing `--output json` shape and execution behavior. The desktop pinned companion selects the richer report.
- Focused validation: CLI-equivalent fixture findings and category statuses for every category on supported standards, including a local HTTP link fixture, offline/disabled website checks, actual skip nonexecution, absent Vale or other prerequisite, wrong source, timeout, oversized output, cancellation and forged-command rejection.
- Handoff: Record diagnostic parity rows, remove ABW-49, and record final diagnostic acceptance; ABW-50 implementation does not wait for the broader fixture matrix.

## ABW-54 — Connect configured agents and named endpoints

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Existing configured ACP and named-endpoint adapters plus implemented native consent/credential contracts; acceptance deferred; all Needle work excluded indefinitely
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop agent transport and consent
- Outcome: Accept the implemented non-Needle agent and named-endpoint sessions, consent, cancellation and offline behavior against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake ACP/endpoint transports, wrong profile/host, refusal, timeout, malformed result, cancellation, denied mutation, no selected-file transfer before consent, and no reusable path or Tauri handle in agent context.
- Handoff: Record supported profiles and transport evidence, keep deferred native acceptance and unavailable external agents explicit. The independently qualified [Copilot CLI profile](../copilot-cli-agent.md) joins this matrix after its protocol and permission contract is accepted; its implementation is not hidden inside ABW-54. Outbound MCP is split into ABW-75 to retain a separate five-hour transport slice.

## ABW-75 — Expose configured outbound MCP tools

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 companion boundary and ABW-48 protected storage implemented; owner authorized ABW-54 transport follow-up ahead of manual acceptance
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop outbound MCP transport and consent
- Outcome: Accept the implemented configured outbound MCP discovery, schema-guided arguments, invocation and bounded results against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: fake MCP transport with list/call, denied tool and mutation, wrong configuration identity, malformed output, timeout/cancellation, offline refusal and browser isolation.
- Handoff: preserve transport evidence, then remove ABW-75 after acceptance; include this contract in ABW-56.

## ABW-52 — Manage native model assets and configuration

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-48/45 protected-store and companion contracts; acceptance deferred; Needle acquisition and verification excluded indefinitely
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: model acquisition and native configuration
- Outcome: Accept the implemented model/prerequisite acquisition, verification, import and sync review against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake registry and cached assets, checksum/license refusal, quota, offline, cancel/partial cleanup, per-prerequisite readiness, exact destination and no credential or arbitrary command leak.
- Handoff: Record supported model/profile rows and remove ABW-52.

## ABW-53 — Manage acornd on macOS and Linux

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45 companion contract and available macOS/Linux daemon CLI/service-manager interfaces; defer acceptance; no concurrent daemon owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: daemon control adapter
- Platform scope: macOS/Linux service adapters and shared controls; Windows adaptation and ACDW-13/26 evidence belong to deferred ABW-76 and do not gate this phase.
- Outcome: Accept the implemented macOS/Linux daemon lifecycle, native authorization and persistent installed paths against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Absent/stopped/unauthorized daemon, bounded history, job control and lifecycle fixtures, failure rollback, secret redaction, offline local loopback and native service-manager evidence per available OS.
- Handoff: Record ACD version/host dependency, remove ABW-53, and leave unavailable OS rows open for native acceptance.

## ABW-55 — Control opt-in local ACORN protocol servers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45/48 companion and protected-store contracts; acceptance deferred; existing supported server lifecycle interfaces
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: inbound service lifecycle
- Outcome: Accept the implemented explicit local protocol-server lifecycle, authenticated bindings and shutdown against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: No listener before consent, bind/auth refusal, address collision, status/cancel/exit, bounded logs, redacted token and process cleanup; remote/bot prerequisites remain visible and unavailable without configuration.
- Handoff: Record accepted protocol modes and remove ABW-55.

## ABW-57 — Review and run native Rhai extensions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45/48 contracts for static review and restricted check evaluation; automation additionally needs ABW-50 reviewed mutation UI and executable-hook manifest policy; acceptance deferred
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: selected-script trust and extension-effect contract
- Trusted automation implementation: native-selected immutable source, source/arguments-bound consent, one-use selection and separate native trust confirmation now delegate to fixed `exec automation`. The full-trust effect review discloses filesystem/process/network authority and cancellation limits; staging is private and output is withheld. A real-companion inert-print fixture now verifies retained-source execution, output withholding and cancellation; the CLI print callback regression is repaired and tested. Native trust-dialog acceptance remains deferred.
- Outcome: Accept the implemented manifest-scoped Rhai evaluation and separately reviewed transactional writes against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Static and manifest fixtures, denied manifest, script/input freshness, timeout and resource limits, extension error redaction, automation refusal and confirmation, mutation preview, wrong-window denial and no script evaluation before consent.
- Handoff: Record extension policy and fixture equivalence, then remove ABW-57.

## ABW-58 — Provision native integration resources

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45/48 contracts; configured GitLab/container prerequisites and target authorization only when actually applying external changes
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: integration provisioning and external mutation consent
- Secret creation: native-only OS-random 256-bit tokens are implemented for scoped Endpoint/Daemon profiles, with consent, no replacement and status-only responses. No token file or external service is configured.
- Bot prerequisite: explicit CLI host binds now preserve the requested interface in Docker port publication, including localhost. No container was launched; the desktop adapter now uses explicit loopback publication.
- Runner setup: typed native plan and consent-bound GitLab project runner creation are implemented through fixed Docker CLI arguments and exact-origin protected credentials. Preview has no side effects; apply discloses persistent directories, socket authority, cancellation limits and partial failures. No runner or container was created during implementation.
- Bot setup: native JSON configuration and parent-folder selection retain an exact review; a pinned image, project, GitLab profile and separate loopback observation profile are required. Apply consumes the review, reconfirms trust natively, verifies unchanged source, writes a private permanent snapshot and invokes fixed detached Docker delivery in the reviewed polling, webhook or hybrid mode. The plan discloses image pulling, credential visibility to Docker administrators, named-volume reuse, handler effects and partial-failure persistence. Webhook/hybrid modes now review a canonical HTTPS receiver, separate protected legacy/signing profiles and optional project webhook registration. The listener stays loopback-only; an owner-managed HTTPS proxy is required. Six host provisioning/ownership fixtures and native/WASM Clippy pass. Remote Docker contexts now have native endpoint/fingerprint review, verified configuration-volume staging through a stopped credential-free helper, read-only volume delivery and context-bound immutable container ownership. Start rechecks copied configuration; changed contexts and insecure transports are refused. A deployment-specific HTTPS observation origin supports private networks. No container was started. Three provisioning fixtures, the CLI observation-token forwarding fixture and immutable-ID ownership/refusal tests pass; native Docker acceptance remains open.
- Outcome: Accept the implemented integration provisioning, including context-bound remote Docker volume/container ownership against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: CLI-equivalent generated artifacts, absent Docker/GitLab, wrong-host credential, refused deployment, idempotent retry, secret redaction, clipboard failure, cancellation and no network or container action before consent.
- Handoff: Record per-resource outcome and prerequisite evidence, then remove ABW-58.

## ABW-59 — Publish reviewed native reports

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-45/47/48 companion, export and credential contracts; local preview can proceed before a configured/authorized GitLab publication target
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: report artifact and publication authority
- Outcome: Accept the implemented reviewed report preparation and immutable GitLab publication against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fixture report equivalence, missing or wrong-host token, changed source/commit, package collision, retry, upload failure, cancellation, redaction and proof that preview produces no remote write.
- Handoff: Record artifact and target evidence, then remove ABW-59.

## ABW-70 — Show GitLab bot status in desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented ABW-11/48 shell and credentials; the implemented authenticated bot feed (loopback-accepted 2026-12-10; see [Bot observation boundary](#bot-observation-boundary)); bot origins are configured per ad hoc private-network deployment, as confirmed by the owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop bot observation bridge and shared dashboard UI
- Outcome: Accept the implemented native bot credentials, bounded status, disconnect/stale behavior and deployment-specific connectivity against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Mock bot feed and state snapshot, unavailable/unauthorized host, reconnect, stale data, cancellation, secret redaction, and typed bridge isolation tests.
- Handoff: Record desktop connection and status evidence, remove ABW-70; the shared hosted view is already implemented and fixture-accepted.

# Release preparation and shared UX

## ABW-31 — Populate verified Install release metadata

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: implemented desktop release schema/identity contract and accepted pending-channel browser UI; consume verified publication metadata only for channels already published, without waiting for publication; Windows channels remain explicitly deferred
- Exact write set: `crates/acorn-desktop/release/manifest.rs` (new shared portable contract), `crates/acorn-desktop/release/manifest.json` (new), `crates/acorn-web/src/lib.rs`, `crates/acorn-web/src/release.rs` (new), `xtask/src/application_release/desktop.rs` (new), `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Current evidence: November 30: Install consumes the same bundled validator as xtask, renders available artifact version/architecture/hash/component evidence and safe links, and hides downloads/commands for pending, unavailable or deferred rows. Current channels remain pending; Windows is deferred. Compile checks pass; available/unavailable fixture runtime acceptance remains final-stage work.
- Primary integration lock: shared Install route and release presentation
- Outcome: Replace pending-only GUI channel rows with bundled, schema-checked publication metadata when the implemented release contract and the actual channels supply it. Add available/pending/unavailable fixtures without fabricating installability.
- Focused validation: Validate versions, architecture rows, immutable URLs and hashes for published channels plus explicit deferred/unavailable WinGet/Scoop fixtures; explicit copy actions and safe links; shared browser/Tauri and offline rendering.
- Handoff: Remove ABW-31 after route and fixture checks pass; add Install to ABW-08. Windows channel activation and live metadata verification remain ABW-28/29; their publication does not block this shared-route phase.

## ABW-22 — Accept native Skill export

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-12 native save boundary implemented; owner deferred manual acceptance; accepted browser Skill implementation and bundle; verified archive metadata for native full-folder links
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: shared Skill route and application chrome
- Outcome: Accept the implemented raw Skill and complete archive Save/cancel/failure and exact bundled-byte parity against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Native save/cancel/failure and exported-byte parity; browser/Tauri shared-route identity; exact release archive URL/digest with no agent-folder inspection.
- Handoff: Remove ABW-22 and retain lifecycle documentation plus parity tests; include Skill in ABW-08 and every native package acceptance row.

## ABW-97 — Accept native Skill archive Save on macOS

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: restore working native Save dialogs on this macOS session; the same disabled state reproduces in Apple TextEdit. The optimized package and Skill manifest are now rebuilt/verified.
- Exact write set: temporary Skill ZIP under `/tmp/` or ignored `target/desktop-validation/`, `crates/acorn-desktop/README.md`, `.wiki/progress.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: native application interaction
- Current evidence: ACORN archive cancellation works; ZIP and SKILL.md Save remain disabled in writable destinations. November 30 comparison reproduced disabled Save in a newly created disposable Apple TextEdit document, both Documents and `/private/tmp`, confirmed visually. This supports a system-level failure; no ACORN-specific defect is established and no application workaround or privacy change was made. Native Save acceptance (PDF 5.5/5.6) remains blocked on restoring the system dialog. The optimized app launches and verifies companion integrity; its Save panel is still disabled and cancellation works. The TextEdit probe close timed out in computer control; its process was not killed to avoid affecting another document. Retain checks 5.5/5.6 as blocked.
- Outcome: Launch the current local app, exercise native archive Save/cancel against the bundled Skill and verify saved bytes against its manifest; no user document is opened.
- Focused validation: observed macOS system Save dialog and exact ZIP SHA-256; keep other platform and permission rows open.
- Handoff: Record actual native evidence, close only the fixture app and prune after success.

## ABW-11 — Embed the shared Dioxus workspace in a minimal Tauri shell

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: current shared browser composition and shell; no concurrent workspace-manifest, frontend-development-server, or lockfile owner. On November 28 the owner explicitly prioritized desktop MVP and Oakley chat; browser/map gates and manual acceptance are deferred until after implementation.
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: workspace manifest and Tauri application shell
- Outcome: Accept the implemented shared frontend/system-webview identity, offline launch and isolation against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `make check-release-apps`; CI configuration and offline Cargo workspace packaging checks; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; build `acorn-web`, launch `cargo tauri dev` from `crates/acorn-desktop`, verify `beforeDevCommand` starts and stops both frontend watchers, and observe representative Dioxus RSX/CSS and Resium TSX/map-style edits update the existing webview through their respective hot-reload channels; run `cargo tauri build --no-bundle`; inspect the embedded asset manifest, window label, development and production CSPs, enabled capability list, binary provenance, offline launch, route parity, version/runtime display, JS/WASM hash equality with the accepted web build, and absence of HMR clients, localhost URLs, and development-only CSP sources from release output; inspect configured PNG/ICO/ICNS assets against the selected brown SVG at small and large sizes, checking colors, dark details, transparency and clipping; compare the implementation with the canonical UI SVG.
- Handoff: Remove ABW-11, preserve the canonical icon source, regeneration command, exact dev/build prerequisites and shared-asset proof in `crates/acorn-desktop/README.md`, and mark ABW-12 ready. Any need for a second frontend or remote URL fails the phase and requires an architecture repair.

## ABW-12 — Add least-privilege native open and save effects

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: ABW-11 and accepted browser effects; no concurrent workspace-manifest, lockfile, or `acorn-web` effect-boundary owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: Tauri IPC capability and shared platform-effect contract
- Outcome: Accept the implemented native open/save, cancellation, denial and path confinement against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `cargo test -p acorn-host --features fs`; unit tests for the host write primitive, DTO serialization, accepted extensions, oversize and invalid UTF-8 rejection, cancellation, safe suggested names, write failure, and forged path absence; `cargo tree -p acorn-desktop` proves only the narrow `acorn-host/fs` capability and no `acorn-lib`; capability-schema inspection; negative invoke tests for unlisted commands, wrong window/origin, arbitrary caller paths, directories, traversal, and remote content; live dialog open/cancel/save flows; offline operation; browser effect regression; verify HTML drops do not widen native scope and WebMCP requests cannot invoke native commands.
- Handoff: Remove ABW-12, preserve the single-file command/capability threat model plus the `acorn-host` ownership decision in `crates/acorn-desktop/README.md`, and mark ABW-17 ready.

## ABW-17 — Add least-privilege native folder loading

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: ABW-12 and accepted browser folder contract; no concurrent `acorn-host` filesystem, Tauri command/capability, or shared platform-effect owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: selected-root traversal and Tauri IPC capability contract
- Outcome: Accept the implemented bounded native folder loading, rejection and cancellation against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `cargo test -p acorn-host --features fs`; host tests for nested ordering, root confinement, symlink exclusion, depth/count/size/UTF-8/extension limits, read races, and partial summaries; desktop DTO and cancellation tests; capability-schema inspection proving only three approved commands; negative invokes for unlisted commands, wrong window/origin, arbitrary paths, traversal, symlinks, directories outside the selected root, remote content, and WebMCP callers; live native file/folder open and save dialogs; browser effect regression; offline operation; `cargo tree -p acorn-desktop` proving narrow `acorn-host/fs` use and no `acorn-lib`.
- Handoff: Remove ABW-17, preserve the selected-root threat model and limits in `crates/acorn-desktop/README.md`, and mark ABW-45 ready.

## ABW-45 — Freeze the native capability matrix and companion boundary

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: ABW-11, ABW-12, and ABW-17; exclusive native command owner; owner authorized implementation ahead of deferred manual acceptance
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: versioned desktop companion and host process contract
- Outcome: Accept the implemented capability inventory, pinned companion identity and negative IPC boundaries against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake-executable and corrupted/mismatched-companion tests; cancellation, timeout, output and environment limits; package and capability inspection; no `acorn-lib` desktop edge, PATH fallback, generic Tauri process permission, or browser behavior change.
- Handoff: Remove ABW-45 only after the matrix and companion contract are recorded; record final boundary acceptance; ABW-46/48/49 and the implemented release contract implementation already consume this contract.

## ABW-48 — Store desktop credentials with explicit scope

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: ABW-45
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: native protected-store and secret IPC
- Outcome: Accept the implemented scoped protected credentials, replace/delete, redaction and unavailable-store behavior against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Per-profile isolation, delete/restart, unavailable protected store, wrong-host/agent use, redaction and negative IPC tests on macOS/Linux; native Windows Credential Manager lifecycle and use move to ABW-13; browser sessionStorage behavior remains independent.
- Handoff: Record store backend and platform prerequisites, remove ABW-48, and record final credential acceptance; remote/agent implementation may already consume this contract.

## ABW-19 — Accept the initial Research Activity Index capability

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete; current bounded media, workspace, provider and catalog contracts; authorized hosted session for private-provider acceptance
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/workspace-storage-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: loaded Research Activity Index state and Portfolio route; claim when the user-deferred hosted recheck resumes
- Outcome: Accept the initial token-backed Research Activity Index end to end: load a private GitLab or GitHub bucket with associated images, automatically restore the bounded workspace until **Delete all data**, project only validated RAD, search and count results, switch alphabetical/relevance sort and project List/Cards while matching activities remain tabular, navigate project/activity details and source links, and preserve correct behavior through replacement, deletion, empty, single-record, mixed-record, narrow-screen, and 500-file sessions.
- Focused validation: Use fictional public and private-provider fixtures plus restored-workspace fixtures; compare projection/catalog/detail counts, exercise search/sort/layout/navigation, image and placeholder controls, verify token redaction, and record maximum-session timing in Chromium with unavailable cross-engine rows named rather than inferred. Recheck the hosted private-provider path after publishing the new media build without retaining private records in the repository. ABW-09 owns keyboard and semantic-equivalence acceptance.
- Handoff: Remove ABW-19 after preserving the accepted initial index contract and dated evidence in tests/README; preserve the implemented multi-bucket consumer contract. ABW-65 retains combined-source acceptance.

## ABW-65 — Accept multiple-bucket index behavior

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete; verified multi-bucket controls and ABW-19 acceptance available; exclusive browser acceptance owner
- Exact write set: `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/workspace-storage-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: multi-bucket browser acceptance matrix
- Outcome: Accept combined GitHub/GitLab buckets across loading, validation, Portfolio, persistence, and source links without silent replacement, provenance loss, credential leakage, or aggregate-limit bypass. Record unsupported browser or hosted-provider rows explicitly; any product defect outside this write set opens a bounded repair phase.
- Focused validation: Chromium flows for two public buckets, mixed public/private hosts, duplicate paths and slugs, refresh, per-bucket removal, reload, cancellation/error/limit rollback, 390px layout, source links, token redaction, and a 500-file aggregate. Recheck the hosted private-provider path if loader or credential behavior changed; run focused Rust/JavaScript tests and compare saved-workspace behavior after reload and **Delete all data**. ABW-09 owns keyboard-control acceptance.
- Handoff: Record dated evidence and limits in the README, remove ABW-65 and feed ABW-08 final acceptance; ABW-44 implementation does not wait for this phase.

## ABW-18 — Accept project-aware map resource and performance budgets

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete, including ABW-44 and ABW-72; exclusive geospatial/build acceptance owner
- Exact write set: `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`, `crates/acorn-web/geospatial/tests/home.test.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/acorn-browser-workspace/_assets/acorn-browser-geospatial-preview.svg`
- Primary integration lock: Resium/CesiumJS project rendering and measured resource budget
- Outcome: Prove that the project-aware offline map remains complete for **every unique ROR referenced by validated projects**, including project sets larger than 1,000 markers, while meeting measured timing and memory budgets. Use progressive/batched/clustered rendering or another bounded presentation strategy when all simultaneous globe entities would exceed the viewer budget, but do not use the bridge/render limit to discard ROR membership or table results. Complete lazy-index failure/retry and remaining browser selection/fallback acceptance. Native-webview acceptance belongs to ABW-11 and ABW-13–15.
- Focused validation: Exercise the 500-file workspace, a validated project with more than 1,000 distinct ROR references, absent/corrupt local index, duplicate/unresolved/locationless organizations, full membership counts versus table/map projections, table/marker selection, filtering, WebGL failure, and replacement/restoration across available engines; measure memory and interaction response at each presentation batch/cluster and preserve the no-network and Fast Refresh checks. Any displayed-marker truncation must be visible and navigable, but the underlying validated-project ROR set must remain complete. ABW-09 owns keyboard selection acceptance.
- Handoff: Remove ABW-18 after preserving the project DTO, bridge schema, measured budget, no-network configuration, and accessible fallback in `crates/acorn-web/README.md`; feed ABW-08 and native release acceptance. ABW-72 and ABW-11 implementation do not wait for these measurements.

## ABW-08 — Accept responsive and bounded browser behavior

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: ABW-18, ABW-19, ABW-65, ABW-72, accepted manual tool/effect/folder and WebMCP fake-context matrices, and accepted dashboard layout; browser Skill and pending Install contracts are implemented; native/publication acceptance remains independent
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/dashboard.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: browser workspace acceptance matrix
- Outcome: Close responsive, performance, WebGL-fallback, and bounded-error defects across the current route matrix, including Review tabs, configurable Portfolio tiles, the CZML drop zone and picker, and honest ASPECT/S3A construction states, at desktop, phone portrait, and phone landscape without changing operation or geospatial bridge contracts. ABW-09 owns final accessibility testing.
- Focused validation: Run the complete manual-tool and geospatial functional matrix in available Chrome, Firefox, and Safari/WebKit; supported-Chrome WebMCP matrix separately; no horizontal overflow at all three viewports; forced WebGL failure; console/network inspection proving no external map/ROR request; maximum-bound timing and interaction responsiveness; rerun focused Rust/WASM, Resium bridge, and WebMCP tests after repairs.
- Handoff: Remove ABW-08 and record dated browser/OS/viewport functional evidence plus every unavailable row. Hand the complete route and viewport inventory to ABW-09 for accessibility testing. Any acceptance defect outside the exact write set becomes a bounded repair phase.

## ABW-56 — Accept the desktop host capability matrix

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: ABW-46 through ABW-55, ABW-57 through ABW-59, ABW-75, ABW-22, and ABW-17; accepted versioned companion and native host prerequisites
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/tests.rs` (new), `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: complete desktop capability acceptance
- Platform scope: shared fixtures and macOS/Linux host evidence. Record Windows rows as owner-deferred under ABW-13/76/77; no Windows host, Windows daemon or Windows publication prerequisite gates this phase.
- Scope: Accept non-Needle capabilities only; retain Needle rows as owner-deferred, without claiming them supported or blocking active release acceptance.
- Outcome: Reconcile each host-only CLI/service row and each `CheckCategory`/standard pair with a reachable typed desktop workflow, an explicitly recorded shared-UI equivalent such as `tui`, or an evidenced unsupported/platform-prerequisite state; prove exact frontend/skill/companion version and digest, browser isolation, negative IPC cases, offline baseline, and no silent capability omissions. Link and other host checks must run through the accepted companion when their prerequisites are met. Preserve OS-specific live evidence for ABW-13/14/15 rather than claiming it from fixtures.
- Focused validation: `cargo test -p acorn-desktop`, `cargo test -p acorn-host`, `cargo check -p acorn-desktop`, focused web host-view tests, matrix-to-command and category/standard inventory checks (including Link execution and `--skip` nonexecution), local `cargo tauri build --no-bundle`, capability/CSP inspection and `git diff --check`.
- Handoff: Remove ABW-56 only with row-level evidence and hand the shared matrix and platform-specific evidence to ABW-14/15 and later deferred ABW-13; missing prerequisite or oversized row remains an explicit bounded phase.

## ABW-14 — Accept the local macOS desktop bundle

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: ABW-08 and ABW-56; authorized macOS Apple Silicon or x86_64 host with current Tauri prerequisites
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json` (new), `crates/acorn-desktop/acceptance/macos.md` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: macOS Tauri bundle acceptance
- Outcome: Produce and launch an unsigned local macOS application bundle, prove shared UI plus the complete ABW-56 host capability matrix under the system webview, and record OS, architecture, WebKit, artifact, companion, size, capability, and offline evidence without claiming signing, notarization, or App Store readiness. ABW-09 owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build --bundles app`; launch/quarantine limitation smoke for the local app bundle; complete ten-tool, geospatial and ABW-56 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows including security-scoped selection, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes and artifact paths without committing generated bundles.
- Handoff: Remove ABW-14 and retain the dated macOS evidence in `crates/acorn-desktop/acceptance/macos.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## ABW-15 — Accept the local Linux desktop bundle

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: full acceptance follows ABW-08 and ABW-56. November 28 owner override authorizes the current desktop MVP build on Oklahoma (x86_64) and Dante (ARM64), with manual acceptance afterward.
- Exact write set: `crates/acorn-desktop/Dockerfile.linux` (new), `crates/acorn-desktop/build-linux.sh` (new), `crates/acorn-desktop/verify-linux.sh` (new), `crates/acorn-desktop/stage-companion.py`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/tauri.linux.conf.json` (new), `crates/acorn-desktop/acceptance/linux.md` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Linux Tauri bundle acceptance
- Outcome: Produce and launch one unsigned local Linux bundle, prove shared UI plus the complete ABW-56 host capability matrix under WebKitGTK, and record distribution, architecture, WebKitGTK, artifact, companion, size, capability, and offline evidence without claiming repository, package-manager, or store publication. ABW-09 owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build` for the selected local bundle type; clean launch/removal smoke; complete ten-tool, geospatial and ABW-56 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes, dynamic-library prerequisites, and artifact paths without committing generated bundles.
- Handoff: Remove ABW-15 and retain the dated Linux evidence in `crates/acorn-desktop/acceptance/linux.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

# Final release and hosted acceptance

## ABW-25 — Publish signed and notarized macOS desktop artifacts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-14 and the implemented release contract; authorized native macOS hosts for declared architectures, Apple signing/notarization credentials and public release access
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json`, `crates/acorn-desktop/release/macos.sh` (new), `crates/acorn-desktop/acceptance/macos-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external systems: Apple notarization service and ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: macOS desktop release publication
- Outcome: Build/sign/notarize and publish the macOS app in the release contract's DMG/ZIP format with architecture-specific hashes and the matching skill payload. Retain verification evidence and package identity for the cask.
- Focused validation: Code-signature verification, notarization result, stapling where applicable, Gatekeeper assessment and normal downloaded-app launch without bypasses; public hash verification; offline tool/skill/dialog smoke; upgrade/rollback/removal and preservation of unrelated CLI/agent files.
- Handoff: Remove ABW-25 after accepted public macOS artifacts exist; release ABW-30. Apple service waiting and unavailable credentials do not count as active phase time.

## ABW-26 — Publish the Debian desktop package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-15 and the implemented release contract; authorized declared Debian baseline/architecture hosts and public release access
- Exact write set: `crates/acorn-desktop/tauri.debian.conf.json` (new), `crates/acorn-desktop/release/debian.sh` (new), `crates/acorn-desktop/acceptance/debian-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: Debian desktop package publication
- Outcome: Build and publish the Tauri GUI `.deb` and checksum with correct dependencies, architecture, desktop entry/icon, license, package identity and bundled skill, independently of existing CLI Debian packages.
- Focused validation: Package metadata/content inspection and Debian package lint; anonymous fetch/hash check; clean dependency-resolving install on the oldest supported baseline; GUI/offline skill/manual-tool/native-dialog smoke; upgrade, rollback, remove and purge with unrelated CLI/agent files preserved. Record the exact distribution and architecture tested.
- Handoff: Remove ABW-26 after published package and native acceptance evidence are retained; do not claim an apt repository or Debian archive acceptance from a downloadable `.deb`.

## ABW-27 — Publish the portable desktop AppImage

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-15 and the implemented release contract; native build hosts for declared architectures, oldest supported Linux build baseline, second declared Linux runtime host and public release access
- Exact write set: `crates/acorn-desktop/tauri.appimage.conf.json` (new), `crates/acorn-desktop/release/appimage.sh` (new), `crates/acorn-desktop/acceptance/appimage-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: desktop AppImage publication
- Outcome: Publish versioned GUI AppImages and checksums containing the accepted frontend, local map resources and matching skill. Document minimum runtime, FUSE/extraction requirements and explicit replacement/rollback/removal behavior.
- Focused validation: Anonymous download/hash check; execute on the oldest declared baseline and a second declared distribution per supported architecture; offline GUI/skill/map/dialog smoke, resource paths and executable permissions; replace with newer and retained prior versions; remove without changing exported skills or the CLI. No inference of universal Linux support.
- Handoff: Remove ABW-27 after public assets and exact tested runtime rows are recorded; retain all unsupported/unavailable rows honestly in release documentation.

## ABW-30 — Publish a Homebrew cask for the desktop app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: the trusted `acorn-desktop` channel retains ABW-25. Owner requested Homebrew availability before signing: the separate `acorn-desktop-preview` token consumes verified manual ZIPs in the existing public tap; Developer ID/notarization and lifecycle acceptance remain deferred.
- Exact write set: `crates/acorn-desktop/release/preview-cask.py`, `Makefile`, generated `output/desktop/<packet>/acorn-desktop-preview.rb`, `crates/acorn-desktop/acceptance/homebrew.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public Homebrew tap frozen by the implemented release contract
- Primary integration lock: Homebrew desktop cask publication
- Current evidence: the separate `acorn-desktop-preview` cask is published in the existing tap, commit `eec30f5f10481b7e328677de3193af7087a387e3`, pointing to publicly verified manual ZIP `0.8.1-unsigned-release-20261201T005616Z`. Homebrew loader and checksum fetch pass; Ruby syntax passes. Homebrew style is blocked by RubyGems TLS verification. No app installation was performed. Trusted signing/channel and lifecycle acceptance remain deferred; CLI formula preserved. Repeat with the documented Make tasks.
- Outcome: Publish a cask with immutable versioned DMG/ZIP URLs, architecture-specific SHA-256 values, app identity, supported macOS floor and update metadata. Preserve the CLI formula and avoid unrequested agent-directory cleanup.
- Focused validation: `brew style` and `brew audit --cask` for the exact token; fresh public tap install, normal Gatekeeper-enabled app launch, offline skill/tool/dialog smoke, upgrade and uninstall on each supported architecture; verify version/hash parity and retained CLI/user-managed skill files.
- Handoff: Remove ABW-30 after public tap installability and lifecycle evidence are recorded; document exact tap/cask commands and distinguish this publication from admission to the Homebrew core cask repository.

## ABW-36 — Accept mirrored GitHub Pages and HTTPS

- Status: blocked
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: a successful workflow build on the GitHub mirror and a provisioned Pages certificate; access to the hosted preview and its deployment record
- Exact write set: `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`; external system: `jhwohlgemuth/acorn` GitHub Actions and Pages
- Primary integration lock: hosted browser deployment acceptance
- Outcome: Verify the first mirrored GitHub Pages deployment, anonymous route refresh, asset loading, and HTTPS enforcement against the actual hosted origin. Mirror run 43971897844 reached the browser smoke but timed out because WebMCP setup ran before its status element mounted. Waiting for that element and adding timeout diagnostics repaired the failure locally: `make web-test-pages WEB_BASE_PATH=/acorn` passed on November 16. Subsequent Pages workflow/build fixes are committed through b8579271; this review did not verify a hosted deployment or HTTPS certificate. Recheck the mirror deployment rather than assuming the old failed run is current.
- Focused validation: Inspect the mirror commit and deployment result, open the live direct tool route, confirm HTTPS/certificate state and unexpected request count, and record the deployed revision and result.
- Handoff: Record live hosted evidence in the README, remove ABW-36, or retain the exact mirror/certificate blocker without holding local development acceptance.

## ABW-09 — Accept browser, macOS and Linux accessibility and workflows

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: ABW-08, accepted Home/chrome and manual-tool/folder/WebMCP matrices, ABW-14/15, ABW-22/23/25/26/27/30/31, ABW-36, ABW-56 and ABW-72; React handoff is complete; dashboard layout is accepted
- Exact write set: `Makefile`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/macos.md`, `crates/acorn-desktop/acceptance/linux.md`, `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md` (new), `docs/src/SUMMARY.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: final browser/native acceptance and wiki retirement
- Outcome: Execute the browser/macOS/Linux accessibility matrix after all route, map, and bundle phases land; record dated browser/OS/webview/assistive-technology evidence and every unavailable row without inferring a pass. Publish copy/paste browser and Tauri development/build workflows, including the coordinated Dioxus/Vite hot-reload loop, supported hot-reload versus full-reload boundaries, deterministic watcher shutdown, local serving and local-bundle prerequisites, static-host base paths, privacy and capability boundaries, Portfolio and supported-tool behavior, desktop host capability matrix and companion/renderer/service/agent prerequisites, WebMCP behavior, geospatial data/provenance/no-network behavior, ROR refresh procedure, browser/native evidence, measured WASM/map/dataset and bundle sizes, published install/update/removal commands, skill compatibility and rollback, signing/notarization status, and brand-token guidance; add stable focused Make targets; run final integration gates; hand final retirement to ABW-78 while Windows work remains deferred.
- Focused validation: Clean focused and release Dioxus builds; `cargo test -p acorn-web`; `cargo check -p acorn-web --target wasm32-unknown-unknown`; run the documented `make web-dev` and `cargo tauri dev` hot-reload smokes and confirm watcher cleanup; `npm ci && npm test && npm run build` from `crates/acorn-web/geospatial`; deterministic ROR-index regeneration/digest check; `cargo test -p acorn-host --features fs`; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; dependency-tree checks for every forbidden edge in the crate-boundary contract; local `cargo tauri build --no-bundle`; inspect retained macOS/Linux native and Debian/AppImage/Homebrew evidence; verify Windows channels remain explicitly deferred; verify source/CLI/browser/desktop/published skill hashes, manifest versions, upgrade/rollback/removal checks and Install availability metadata; `make test-webmcp`; `make test-webmcp-package`; `make build-wasm`; `make lint`; `make test`; `make check-wasm`; documentation build and link check; `git diff --check`; planning-wiki validation; verify generated files remain under ignored build output and no HMR client, React Refresh preamble, loopback URL, development-only CSP source, ion token, unapproved brand asset, signing material, or secret is committed.
- Accessibility validation: Execute the Browser matrix at desktop, phone portrait, and phone landscape with keyboard-only route, form, editor, result, folder-tree, Portfolio, geospatial table, CZML picker/status/clear, drawer, tour, copy, and download flows; inspect semantics and accessible names, visible focus and focus return, skip link and heading focus, status and result announcements with an observable screen reader, 200% zoom, reduced motion, contrast, no color-only state, and automated accessibility checks. Repeat applicable keyboard, zoom, focus, announcement, and semantic rows in the retained macOS/WebKit and Linux/WebKitGTK bundles on their native hosts. Record exact versions, fixture, outcome, and unavailable rows in the browser README and native acceptance files. A defect outside this phase's write set opens a bounded repair phase; ABW-09 remains open until its accessibility matrix and final gates pass.
- Handoff: Preserve browser/macOS/Linux evidence and remove ABW-09 when its scoped gates pass. Windows accessibility stays with ABW-77; ABW-78 handles final plan retirement.

# Indefinitely deferred Needle work

Owner-deferred on November 29, with no target date and no automatic resumption when other phases finish. Do not schedule Needle downloads, model packaging/verification, route preview UX, routed handler execution, calibration, runtime/provider checks, fixtures or acceptance. This includes the Needle portions formerly interleaved with ABW-52/54 and Needle-backed fix or agent work in other ABW surfaces. General models, ACP, named endpoints, MCP and reviewed non-Needle fixes remain active.

Preserve the existing preview code, local assets and recorded evidence; this scheduling change does not remove a feature or claim its remaining work complete. No ABW capability or acceptance gate may depend on Needle/PAR/NDL progress. On explicit owner resumption, recheck the runtime and contract, then split the retained acquisition, routing and acceptance outcomes into bounded phases before execution. Final ABW retirement requires acceptance or an explicit scope-removal decision for this deferred work.

# Deferred Windows-host phases

All Windows-only work remains deferred until explicit owner resumption, regardless of host availability. The order on resumption is ABW-76 → ABW-13, then ABW-77 and ABW-24 → ABW-28/29. Shared/macOS/Linux capability and acceptance work do not depend on this track.

## ABW-76 — Connect the Windows daemon service adapter

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; authorized native Windows host; ABW-53 shared controls, the accepted Windows service registration, and ACDW-26 local control
- Exact write set: `crates/acorn-desktop/src/commands/daemon.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/windows.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Windows daemon control adapter
- Outcome: Adapt the shared desktop controls to the accepted Windows acornd CLI/service contract. Keep SCM hosting and registration implementation in the ACDW plan; preserve explicit lifecycle consent and native credential isolation.
- Focused validation: Native absent/stopped/unauthorized service, authenticated health/history and job controls, install/start/stop/uninstall, failure cleanup and secret redaction using the accepted Windows daemon implementation.
- Handoff: Record Windows adapter evidence for ABW-13; remove this phase only after native validation, without reopening accepted Unix controls.

## ABW-13 — Accept the local Windows desktop bundle

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-08, ABW-56 and ABW-76; authorized Windows 11 x86_64 or ARM64 host with current Tauri prerequisites
- Exact write set: `crates/acorn-desktop/tauri.windows.conf.json` (new), `crates/acorn-desktop/acceptance/windows.md` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Windows Tauri bundle acceptance
- Outcome: Produce and launch an unsigned local Windows bundle, prove shared UI plus the complete ABW-56 host capability matrix under WebView2, and record OS, architecture, WebView2, artifact, companion, size, capability, and offline evidence without claiming production signing or Store readiness. ABW-77 owns Windows accessibility acceptance.
- Consolidated Windows tasks: native open/save/folder and Skill export; Credential Manager create/reopen/replace/delete/unavailable-store behavior and credential application; companion pin/environment isolation; exports, category reports, process cancellation, ACP/endpoint/MCP and inbound server lifecycle; icons and negative window/IPC permissions. These are the Windows acceptance rows transferred from ABW-11/12/17/22/45–59/75. Shared implementation defects open separate bounded repair phases.
- Focused validation: Native `cargo tauri build`; clean install/launch/uninstall smoke for the selected local bundle type; complete ten-tool, geospatial and ABW-56 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes and artifact paths without committing generated bundles.
- Handoff: Remove ABW-13 and retain the dated Windows evidence in `crates/acorn-desktop/acceptance/windows.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## ABW-77 — Accept Windows desktop accessibility

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-13; authorized Windows/WebView2 host and observable Windows screen reader
- Exact write set: `crates/acorn-desktop/acceptance/windows.md`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Windows desktop accessibility acceptance
- Outcome: Execute the Windows portion transferred from ABW-09: keyboard routes/forms/editor/results/folder tree/Portfolio/map/CZML, native dialogs, focus return, semantics, announcements, 200% zoom, reduced motion, contrast and no color-only state.
- Focused validation: Record exact Windows/WebView2/screen-reader versions, fixtures and observed results against the packaged application; unavailable rows stay unverified. Open bounded repair phases for defects outside this evidence write set.
- Handoff: Preserve native accessibility evidence, remove ABW-77 after its matrix passes and hand the result to ABW-78.

## ABW-24 — Publish signed Windows desktop release artifacts

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-13 and the implemented release contract; authorized native Windows release host, Windows publisher/package identity, signing identity and runner access, public release access and authorized Scoop bucket destination
- Exact write set: `crates/acorn-desktop/tauri.windows.conf.json`, `crates/acorn-desktop/release/contract.md`, `packaging/applications.json`, `crates/acorn-desktop/release/windows.ps1` (new), `crates/acorn-desktop/acceptance/windows-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: Windows desktop release publication
- Outcome: Complete the Windows release identities, runner/signing and Scoop bucket verification deferred from the implemented release contract, then build/sign/publish a Windows installer for WinGet and a complete signed desktop archive for Scoop, with versioned URLs, SHA-256 sidecars and matching frontend/skill metadata. Preserve the current CLI package and PATH behavior.
- Focused validation: Signature and timestamp verification; anonymous download/hash check; clean installer and archive launch on each declared architecture; WebView2 prerequisites; offline tool/skill and native-dialog smoke; upgrade/rollback/removal and coexistence with installed CLI; complete resource coverage.
- Handoff: Remove ABW-24 after recording public artifact and installed-app evidence; release ABW-28/29. Missing signing, hosts or publication access remain explicit blockers.

## ABW-28 — Publish the desktop app through WinGet

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-24; collision-checked publisher/package ID from ABW-24; authorized submission account and native Windows host; upstream review completion is external waiting
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/winget/` (new, generated versioned manifest set), `crates/acorn-desktop/acceptance/winget.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: `microsoft/winget-pkgs`
- Primary integration lock: WinGet desktop package publication
- Outcome: Generate validated version/installer/locale manifests against the signed release bytes, submit them to WinGet and establish public installability of the ACORN GUI with correct silent install, upgrade and uninstall metadata.
- Focused validation: `winget validate` on the manifest set; local-manifest installation before submission; after acceptance refresh the public source, find the exact ID/version, install/launch/upgrade/uninstall and verify app/skill version plus preservation of the standalone CLI. Record submission URL, accepted revision and public source result.
- Install metadata: activate only this channel in the ABW-31 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove ABW-28 only after public-source installation succeeds. A submitted or pending PR remains incomplete and blocked on upstream acceptance; preserve the exact next check without claiming publication.

## ABW-29 — Publish the desktop app through Scoop

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-24; authorized maintainer-owned public bucket frozen by ABW-24; native Windows host
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/scoop/acorn-desktop.json` (new), `crates/acorn-desktop/acceptance/scoop.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public Scoop bucket frozen by ABW-24
- Primary integration lock: Scoop desktop package publication
- Outcome: Publish an architecture-aware desktop manifest for the complete Windows archive, verified SHA-256 values, GUI shortcut, WebView2 prerequisite and pinned update metadata. Keep executable shims distinct from `acorn` and avoid scripts that edit user agent folders.
- Focused validation: Manifest/schema validation and update detection; add the public bucket on a clean Windows account, install, launch, update and uninstall; check published hashes, app/skill version, offline operations, resource paths, shortcut cleanup and preservation of CLI/exported skills.
- Install metadata: activate only this channel in the ABW-31 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove ABW-29 after public bucket installation and lifecycle evidence are recorded; document bucket add and exact package commands without claiming Scoop main/extras admission.

# Final retirement

## ABW-78 — Retire the completed browser and desktop plan

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: ABW-09 and deferred Windows outcomes accepted; Needle work explicitly resumed and accepted or explicitly removed from scope; no executable or deferred outcomes remain
- Exact write set: `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/` (delete after preserving durable requirements/evidence), `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: ABW evidence and plan retirement
- Outcome: Verify that active and explicitly resumed deferred tracks preserve their accepted commands, capability and accessibility evidence, publication metadata, skill lifecycle and compatibility requirements in durable product documentation; then delete the completed plan and its index/network/lane entries.
- Focused validation: Audit remaining phases and dated evidence, documentation links and release-channel metadata; run planning-wiki validation and `git diff --check`. Deferred/unverified rows cannot be counted as accepted.
- Handoff: Retire ABW only after all retained outcomes are accepted or the owner explicitly removes them from scope.
