---
type: Plan
title: "Accept and publish the Windows desktop app"
description: "Accept and publish the Windows desktop app: daemon service adapter, local bundle, accessibility, signed release, WinGet and Scoop."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: medium
package: [acorn-desktop, acorn-daemon, workspace]
tags: [feature, desktop, os:windows, winget, scoop, packaging]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept and publish the Windows desktop app: daemon service adapter, local bundle, accessibility, signed release, WinGet and Scoop. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

The owner resumed Windows work on 2026-12-21. The order is DWN-01 → DWN-02, then DWN-03 and DWN-04 → DWN-05/DWN-06. SCM hosting, registration and signed `acornd` releases stay in the [Windows acornd service](../../acornd-windows.md) plan.

# Execution phases

## DWN-01 — Connect the Windows daemon service adapter

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: authorized native Windows host; DAS-04 shared controls, and the accepted Windows service registration and local control
- Exact write set: `crates/acorn-desktop/src/commands/daemon.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/windows.md`, `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`
- Primary integration lock: Windows daemon control adapter
- Outcome: Adapt the shared desktop controls to the accepted Windows acornd CLI/service contract. Keep SCM hosting and registration implementation in the ACDW plan; preserve explicit lifecycle consent and native credential isolation.
- Focused validation: Native absent/stopped/unauthorized service, authenticated health/history and job controls, install/start/stop/uninstall, failure cleanup and secret redaction using the accepted Windows daemon implementation.
- Handoff: Record Windows adapter evidence for DWN-02; remove this phase only after native validation, without reopening accepted Unix controls.

## DWN-02 — Accept the local Windows desktop bundle

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BWA-03, DRP-02 and DWN-01; authorized Windows 11 x86_64 or ARM64 host with current Tauri prerequisites
- Exact write set: `crates/acorn-desktop/tauri.windows.conf.json` (new), `crates/acorn-desktop/acceptance/windows.md` (new), `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`
- Primary integration lock: Windows Tauri bundle acceptance
- Outcome: Produce and launch an unsigned local Windows bundle, prove shared UI plus the complete DRP-02 host capability matrix under WebView2, and record OS, architecture, WebView2, artifact, companion, size, capability, and offline evidence without claiming production signing or Store readiness. DWN-03 owns Windows accessibility acceptance.
- Consolidated Windows tasks: native open/save/folder and Skill export; Credential Manager create/reopen/replace/delete/unavailable-store behavior and credential application; companion pin/environment isolation; exports, category reports, process cancellation, ACP/endpoint/MCP and inbound server lifecycle; icons and negative window/IPC permissions. These are the Windows acceptance rows transferred from DSH-01/DSH-02/DSH-03/BWA-01/DSH-04/DLW-02/DLW-03/DSH-05/DLW-04/DLW-01/DRI-01/DAS-03/DAS-04/DAS-01/DAS-05/DRP-02/DAS-06/DRI-02/DLW-05/DAS-02. Shared implementation defects open separate bounded repair phases.
- Focused validation: Native `cargo tauri build`; clean install/launch/uninstall smoke for the selected local bundle type; complete ten-tool, geospatial and DRP-02 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes and artifact paths without committing generated bundles.
- Handoff: Remove DWN-02 and retain the dated Windows evidence in `crates/acorn-desktop/acceptance/windows.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## DWN-03 — Accept Windows desktop accessibility

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DWN-02; authorized Windows/WebView2 host and observable Windows screen reader
- Exact write set: `crates/acorn-desktop/acceptance/windows.md`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`
- Primary integration lock: Windows desktop accessibility acceptance
- Outcome: Execute the Windows portion transferred from BWA-05: keyboard routes/forms/editor/results/folder tree/Portfolio/map/CZML, native dialogs, focus return, semantics, announcements, 200% zoom, reduced motion, contrast and no color-only state.
- Focused validation: Record exact Windows/WebView2/screen-reader versions, fixtures and observed results against the packaged application; unavailable rows stay unverified. Open bounded repair phases for defects outside this evidence write set.
- Handoff: Preserve native accessibility evidence, remove DWN-03 after its matrix passes and record it for the [Browser Workspace](../index.md) Epic completion.

## DWN-04 — Publish signed Windows desktop release artifacts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DWN-02 and the implemented release contract; authorized native Windows release host, Windows publisher/package identity, signing identity and runner access, public release access and authorized Scoop bucket destination
- Exact write set: `crates/acorn-desktop/tauri.windows.conf.json`, `crates/acorn-desktop/release/contract.md`, `packaging/applications.json`, `crates/acorn-desktop/release/windows.ps1` (new), `crates/acorn-desktop/acceptance/windows-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: Windows desktop release publication
- Outcome: Complete the Windows release identities, runner/signing and Scoop bucket verification deferred from the implemented release contract, then build/sign/publish a Windows installer for WinGet and a complete signed desktop archive for Scoop, with versioned URLs, SHA-256 sidecars and matching frontend/skill metadata. Preserve the current CLI package and PATH behavior.
- Focused validation: Signature and timestamp verification; anonymous download/hash check; clean installer and archive launch on each declared architecture; WebView2 prerequisites; offline tool/skill and native-dialog smoke; upgrade/rollback/removal and coexistence with installed CLI; complete resource coverage.
- Handoff: Remove DWN-04 after recording public artifact and installed-app evidence; release DWN-05/DWN-06. Missing signing, hosts or publication access remain explicit blockers.

## DWN-05 — Publish the desktop app through WinGet

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DWN-04; collision-checked publisher/package ID from DWN-04; authorized submission account and native Windows host; upstream review completion is external waiting
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/winget/` (new, generated versioned manifest set), `crates/acorn-desktop/acceptance/winget.md` (new), `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`; external system: `microsoft/winget-pkgs`
- Primary integration lock: WinGet desktop package publication
- Outcome: Generate validated version/installer/locale manifests against the signed release bytes, submit them to WinGet and establish public installability of the ACORN GUI with correct silent install, upgrade and uninstall metadata.
- Focused validation: `winget validate` on the manifest set; local-manifest installation before submission; after acceptance refresh the public source, find the exact ID/version, install/launch/upgrade/uninstall and verify app/skill version plus preservation of the standalone CLI. Record submission URL, accepted revision and public source result.
- Install metadata: activate only this channel in the DRP-01 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove DWN-05 only after public-source installation succeeds. A submitted or pending PR remains incomplete and blocked on upstream acceptance; preserve the exact next check without claiming publication.

## DWN-06 — Publish the desktop app through Scoop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DWN-04; authorized maintainer-owned public bucket frozen by DWN-04; native Windows host
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/scoop/acorn-desktop.json` (new), `crates/acorn-desktop/acceptance/scoop.md` (new), `.wiki/features/acorn-browser-workspace/windows-desktop/index.md`; external system: ACORN public Scoop bucket frozen by DWN-04
- Primary integration lock: Scoop desktop package publication
- Outcome: Publish an architecture-aware desktop manifest for the complete Windows archive, verified SHA-256 values, GUI shortcut, WebView2 prerequisite and pinned update metadata. Keep executable shims distinct from `acorn` and avoid scripts that edit user agent folders.
- Focused validation: Manifest/schema validation and update detection; add the public bucket on a clean Windows account, install, launch, update and uninstall; check published hashes, app/skill version, offline operations, resource paths, shortcut cleanup and preservation of CLI/exported skills.
- Install metadata: activate only this channel in the DRP-01 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove DWN-06 after public bucket installation and lifecycle evidence are recorded; document bucket add and exact package commands without claiming Scoop main/extras admission.
