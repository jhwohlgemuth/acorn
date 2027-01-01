---
type: Plan
title: "Browser Workspace"
code: E-BWS
description: "Coordinate acceptance and channel delivery for the implemented Rust browser and Tauri desktop workspace across shell, local, intake, agent, index, map, browser, release and Windows plans."
created: "2026-11-07"
updated: "2026-12-31"
difficulty: high
impact: high
package: [workspace, acorn-web, acorn-desktop, acorn-wasm, acorn-host, acorn-service, acorn-analysis, acorn-schema, acorn-cli, acorn-daemon, acorn-server]
tags: [feature, browser, desktop, tauri, rust, wasm, webmcp, dioxus, dashboard, resium, cesiumjs, geospatial, accessibility, ornl, os:windows, os:macos, os:linux, os:debian, packaging, winget, scoop, appimage, homebrew, skills]
status: ready
execution: coordination
---

# Outcome

Finish acceptance and channel delivery for the implemented browser/desktop workspace. The shared Dioxus app, native shell/companion/credentials, content selection, local/repository/intake workflows, maps/CZML, exports, agents/MCP, models, daemon/servers, Rhai, provisioning, reports and bot status are implemented. The owner prioritizes capability/UX and has deferred manual acceptance, Needle and trusted desktop signing as described below; Windows work resumed on 2026-12-21. Completed implementation details live in the [workspace guide](../../../crates/acorn-web/README.md), [desktop guide](../../../crates/acorn-desktop/README.md), [capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md) and typed host/desktop contracts.

This Epic contains no executable work. It was split from the single ABW plan on 2026-12-21; the former `ABW-NN` phase IDs map to the child-plan IDs in the [phase ID map](#phase-id-map). The Epic is complete when every executable child plan is retired, BWA-05, BWA-05A, BWA-05B and DWN-03 in [Accept accessibility](../../testing/accessibility-acceptance.md) have passed, and the owner has accepted or removed the deferred Needle work.

# Child plans

- [Accept the Tauri shell, native effects and host foundations](desktop-shell/index.md) (`DSH`) — Tauri shell, native open/save/folder effects, companion boundary and scoped credentials.
- [Accept desktop local checks, edits, exports and report publication](local-workflows/index.md) (`DLW`) — diagnostics, reviewed local mutation, PDF/PowerPoint/native exports and report publication.
- [Accept consented repository intake and integration provisioning](repository-intake/index.md) (`DRI`) — repository downloads, reviewed transfers, intake, callback delivery and provisioning.
- [Accept desktop agents, models and local services](agents-services/index.md) (`DAS`) — agents and endpoints, outbound MCP, models, acornd, local servers, Rhai and bot status.
- [Accept the Research Activity Index and multiple buckets](research-index/index.md) (`RIX`) — initial index capability and multi-bucket acceptance.
- [Accept browser, Skill and hosted workspace behavior](browser-acceptance/index.md) (`BWA`) — Skill export and Save, responsive browser behavior, GitHub Pages, published workflows and the final gates.
- [Accept and publish macOS and Linux desktop releases](desktop-release/index.md) (`DRP`) — host capability matrix, local bundles, trusted channels and Install metadata.
- [Accept and publish the Windows desktop app](windows-desktop/index.md) (`DWN`) — Windows daemon adapter, bundle, signed release, WinGet and Scoop.

# Current coordination

Source, unit/IPC fixtures and earlier packaged/browser observations establish capability; they do not close the full live-provider/native/accessibility matrix. Multi-bucket state/controls and hosted bot observation are already accepted at their defined fixture boundary. The ORNL marker fulfills the owner-selected 3D-object outcome. Full React/shadcn migration is cancelled; modular Dioxus themes have a separate plan.

The manual macOS ARM64 preview and separate `acorn-desktop-preview` cask have published-byte evidence recorded in the desktop guide. Trusted channels remain pending in the bundled manifest. BWA-02's disabled Save state reproduced in Apple TextEdit as well as ACORN; application responsibility has not been established. An optimized rebuild does not resolve that host observation.

- Order: DLW-01 and DRI-01 lead the capability/acceptance work; project maps, local CZML and the map budget are accepted in the drone plan; then exports, diagnostics, agents, native management and release. BWA-05, BWA-05A and BWA-05B then accept accessibility, and BWA-06 runs the final gates and depends on every other active child.
- Shared Rust UI, CSS/effects, IPC, manifests and assets keep single-writer coordination across child plans. Claim the exact test/evidence files before a session.
- The [execution preparation](execution-preparation.md), [design review](design-review.md) and contract documents in this folder apply to every child plan.

# Related plans

The child plans own the shared shell, host authority, acceptance and publication. These separately owned plans build on them and return their observed rows to the child plans at release; they stay separately owned:

| Capability | Owner | Relationship |
| --- | --- | --- |
| In-app ACORN command composition, output, and cancellation | [Desktop Terminal](../desktop-terminal.md) | Consumes ABW selected-root, companion, write-review, save and process-lifecycle boundaries; adds no arbitrary shell |
| Deterministic-first RAD enrichment and reviewed agent assistance | [Discovery and Enrichment](../discovery-enrichment/index.md) | DLW-01 and DRI-01 consume completed child contracts; broad ABW acceptance does not block each child |
| Accessibility of the browser workspace and desktop apps, every theme and the sponsor PDF | [Accept accessibility](../../testing/accessibility-acceptance.md) | Owns BWA-05, BWA-05A, BWA-05B and DWN-03 since 2026-12-31 |
| Image similarity and duplicate evidence | [Visual media similarity](../visual-media-similarity.md) | Reports into existing reviewed report/media surfaces; no automatic source replacement |
| Non-RAD concepts, reasoning and nanopublications | [Ontology, Reasoning, and Nanopublications](../ontology-reasoning/index.md) | Extends the read-only Graph after RAD graph acceptance; RIX-02 identity/source behavior remains the baseline |
| Existing RAD templates, graph, theme and agent chat | TPL plan; agent chat, the graph and the USWDS theme are complete | These remain separately owned acceptance/implementation children rather than missing ABW features |
| Publishable workspace design system for downstream apps and agents | [Workspace design system publication](../../refactors/published-workspace-design-system.md) | Consumes the shared production UI, catalog, Storybook and theme contract; static consumption does not replace native ABW behavior or acceptance |
| `.wiki` portfolio browsing and the multi-skill development workflow | Implemented in the shared ACORN workspace | Browser evidence and remaining platform acceptance are recorded in the [native capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md#planning-and-skill-migration-closeout-december-15-2026); BWA-03/BWA-05/DRP-03/DRP-04/BWA-02 own outstanding observations. No parallel shell or source authority was added. |


# Release contract

Release identity, GitLab generic-package destination, existing Homebrew tap, immutable filenames/digests, shared manifest validation, review/publish tooling and native CI candidate jobs are implemented and documented in the [desktop publication contract](../../../crates/acorn-desktop/release/contract.md). Their implementation phase is pruned. DRP-01 retains Install fixture/runtime acceptance; DRP-05/DRP-06/DRP-07/DRP-08 retain actual trusted artifact/channel and lifecycle evidence. The landing page is `https://www.jasonwohlgemuth.com/acorn`; binary hosting is the existing ACORN GitLab project. Preview publication does not activate trusted Install rows.

# Acceptance references and boundaries

Use the unchanged [worksheet names and check IDs](acceptance-reference.md) from the [canonical checklist](../../../crates/acorn-desktop/acceptance/abw-checklist.md) and its printable PDF. Report the check ID, worksheet, platform/build, expected/actual behavior and evidence. An unchecked box is not a pass. The worksheet reference maps each worksheet to its owning child-plan phases.

Retain the [transfer](transfer-contract.md), [callback delivery](intake-delivery-contract.md), [polling](intake-polling-contract.md) and [effectful workflow](effectful-workflow-contract.md) contracts as constraints during acceptance. Earlier approvals cover their implementation; actual external effects still require the in-app review/consent described by those contracts. Bot deployments use ad hoc private-network origins, not a fixed public URL.

- No active implementation lock is held merely because acceptance is pending. Claim the exact test/evidence files before a session; shared manifests/UI/commands require coordination for a discovered repair.
- Needle work is indefinitely deferred. Missing Windows evidence does not block shared/macOS/Linux capability work.
- Developer ID signing/notarization are owner-deferred alongside acceptance. Manual preview artifacts remain a separate supported delivery path. macOS daemon Minisign releases have their own ACDM plan and are not Apple signing.
- Native shell/file/companion/credential APIs are implemented prerequisites for TPL. Each consumer retains its own integration and acceptance criteria; broad ABW acceptance is not an implementation gate.
- Run focused checks after a repair, then the final matrix and serialized workspace gates. Do not infer native dialogs, live providers, assistive technology, signing or package installation from mocked browser tests.

# Bot observation boundary

The bot remains the source of state; SSE carries observation from bot to viewer only. It does not replace GitLab webhook POST or polling, does not authorize bot controls, and leaves GitLab ingress and durable work processing on their existing contracts. A disconnected viewer shows stale status and obtains a fresh snapshot on reconnect. DAS-04 separately owns local `acornd` management; any future bot control action needs its own typed operation, authority and acceptance plan. The Vergil deployment and callback acceptance plan remains independent.

The bounded authenticated `/state` and `/events` feed, native protected-credential bridge and shared desktop/browser dashboard are implemented; the owner approved the breaking `/state` authentication change and exact browser-origin allowlist on 2026-11-30. On 2026-12-10 the owner accepted loopback evidence for the feed: `acorn-lib` bot tests cover the dedicated bearer and exact origin, refused query tokens, 16-stream capacity and its release, unread clients that neither delay polling nor receive replayed states, a reconnect that gets a fresh snapshot with no event IDs or replay, a restart with a rotated token that refuses the previous one, 15-second heartbeats and 15-minute expiry. Hosted-web observation is fixture-accepted. Live deployment connectivity is accepted only through DAS-07.

# Indefinitely deferred Needle work

Owner-deferred on November 29, with no target date and no automatic resumption when other phases finish. Do not schedule Needle downloads, model packaging/verification, route preview UX, routed handler execution, calibration, runtime/provider checks, fixtures or acceptance. This includes the Needle portions formerly interleaved with DAS-03/DAS-01 and Needle-backed fix or agent work in other ABW surfaces. General models, ACP, named endpoints, MCP and reviewed non-Needle fixes remain active.

Preserve the existing preview code, local assets and recorded evidence; this scheduling change does not remove a feature or claim its remaining work complete. No ABW capability or acceptance gate may depend on Needle/PAR/NDL progress. On explicit owner resumption, recheck the runtime and contract, then split the retained acquisition, routing and acceptance outcomes into bounded phases before execution. Final ABW retirement requires acceptance or an explicit scope-removal decision for this deferred work.

# Windows track

The owner resumed Windows work on 2026-12-21. Windows-only work lives in the [Windows desktop plan](windows-desktop/index.md); shared/macOS/Linux capability and acceptance do not depend on it, and DWN phases depend only on the shared phases they name.

# Phase ID map

Phase IDs are ephemeral and agent-controlled. The 2026-12-21 split renamed the remaining ABW phases as follows; ABW-78 (plan retirement) was replaced by this Epic's completion condition. Dated history in `progress.md` and the changelog keeps the former IDs, and phases pruned before the split keep their `ABW-NN` IDs wherever they are mentioned.

| Former ID | Current ID |
| --- | --- |
| ABW-22 | BWA-01 |
| ABW-97 | BWA-02 |
| ABW-08 | BWA-03 |
| ABW-36 | BWA-04 |
| ABW-09 | BWA-05, BWA-05A, BWA-05B (accessibility) and BWA-06 (workflows and final gates) |
| ABW-54 | DAS-01 |
| ABW-75 | DAS-02 |
| ABW-52 | DAS-03 |
| ABW-53 | DAS-04 |
| ABW-55 | DAS-05 |
| ABW-57 | DAS-06 |
| ABW-70 | DAS-07 |
| ABW-50 | DLW-01 |
| ABW-46 | DLW-02 |
| ABW-47 | DLW-03 |
| ABW-49 | DLW-04 |
| ABW-59 | DLW-05 |
| ABW-51 | DRI-01 |
| ABW-58 | DRI-02 |
| ABW-44 | DRN-01 |
| ABW-72 | DRN-02 |
| ABW-18 | DRN-03 |
| ABW-31 | DRP-01 |
| ABW-56 | DRP-02 |
| ABW-14 | DRP-03 |
| ABW-15 | DRP-04 |
| ABW-25 | DRP-05 |
| ABW-26 | DRP-06 |
| ABW-27 | DRP-07 |
| ABW-30 | DRP-08 |
| ABW-11 | DSH-01 |
| ABW-12 | DSH-02 |
| ABW-17 | DSH-03 |
| ABW-45 | DSH-04 |
| ABW-48 | DSH-05 |
| ABW-76 | DWN-01 |
| ABW-13 | DWN-02 |
| ABW-77 | DWN-03 |
| ABW-24 | DWN-04 |
| ABW-28 | DWN-05 |
| ABW-29 | DWN-06 |
| ABW-19 | RIX-01 |
| ABW-65 | RIX-02 |
