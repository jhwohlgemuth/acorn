---
type: Plan
title: "Accept and publish macOS and Linux desktop releases"
description: "Accept the desktop host capability matrix and local macOS/Linux bundles, then publish trusted macOS, Debian, AppImage and Homebrew channels with verified Install metadata."
created: "2026-12-21"
updated: "2026-12-31"
difficulty: high
impact: high
package: [acorn-desktop, acorn-web, workspace]
tags: [feature, desktop, packaging, homebrew, appimage, os:macos, os:linux, os:debian]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the desktop host capability matrix and local macOS/Linux bundles, then publish trusted macOS, Debian, AppImage and Homebrew channels with verified Install metadata. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

Publication follows the Epic's [release contract](../index.md#release-contract). Windows channels belong to the [Windows desktop plan](../windows-desktop/index.md).

# Execution phases

## DRP-01 — Populate verified Install release metadata

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: implemented desktop release schema/identity contract and accepted pending-channel browser UI; consume verified publication metadata only for channels already published, without waiting for publication; Windows channels belong to DWN-04, DWN-05 and DWN-06
- Exact write set: `crates/acorn-desktop/release/manifest.rs` (new shared portable contract), `crates/acorn-desktop/release/manifest.json` (new), `crates/acorn-web/src/lib.rs`, `crates/acorn-web/src/release.rs` (new), `xtask/src/application_release/desktop.rs` (new), `crates/acorn-web/src/skill/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/desktop-release/index.md`
- Current evidence: November 30: Install consumes the same bundled validator as xtask, renders available artifact version/architecture/hash/component evidence and safe links, and hides downloads/commands for pending, unavailable or deferred rows. Current channels remain pending; Windows channels are not yet published. Compile checks pass; available/unavailable fixture runtime acceptance remains final-stage work.
- Primary integration lock: shared Install route and release presentation
- Outcome: Replace pending-only GUI channel rows with bundled, schema-checked publication metadata when the implemented release contract and the actual channels supply it. Add available/pending/unavailable fixtures without fabricating installability.
- Focused validation: Validate versions, architecture rows, immutable URLs and hashes for published channels plus explicit deferred/unavailable WinGet/Scoop fixtures; explicit copy actions and safe links; shared browser/Tauri and offline rendering.
- Handoff: Remove DRP-01 after route and fixture checks pass; add Install to BWA-03. Windows channel activation and live metadata verification remain DWN-05/DWN-06; their publication does not block this shared-route phase.

## DRP-02 — Accept the desktop host capability matrix

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: DLW-01, DLW-02, DLW-03, DLW-04, DLW-05, DSH-05, DRI-01, DRI-02, DAS-01, DAS-02, DAS-03, DAS-04, DAS-05, DAS-06, BWA-01, and DSH-03; accepted versioned companion and native host prerequisites
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/tests.rs` (new), `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/desktop-release/index.md`
- Primary integration lock: complete desktop capability acceptance
- Platform scope: shared fixtures and macOS/Linux host evidence. Record Windows rows under DWN-01/DWN-02/DWN-03; no Windows host, Windows daemon or Windows publication prerequisite gates this phase.
- Scope: Accept non-Needle capabilities only; retain Needle rows as owner-deferred, without claiming them supported or blocking active release acceptance.
- Outcome: Reconcile each host-only CLI/service row and each `CheckCategory`/standard pair with a reachable typed desktop workflow, an explicitly recorded shared-UI equivalent such as `tui`, or an evidenced unsupported/platform-prerequisite state; prove exact frontend/skill/companion version and digest, browser isolation, negative IPC cases, offline baseline, and no silent capability omissions. Link and other host checks must run through the accepted companion when their prerequisites are met. Preserve OS-specific live evidence for DWN-02/DRP-03/DRP-04 rather than claiming it from fixtures.
- Focused validation: `cargo test -p acorn-desktop`, `cargo test -p acorn-host`, `cargo check -p acorn-desktop`, focused web host-view tests, matrix-to-command and category/standard inventory checks (including Link execution and `--skip` nonexecution), local `cargo tauri build --no-bundle`, capability/CSP inspection and `git diff --check`.
- Handoff: Remove DRP-02 only with row-level evidence and hand the shared matrix and platform-specific evidence to DRP-03/DRP-04 and later deferred DWN-02; missing prerequisite or oversized row remains an explicit bounded phase.

## DRP-03 — Accept the local macOS desktop bundle

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: BWA-03 and DRP-02; authorized macOS Apple Silicon or x86_64 host with current Tauri prerequisites
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json` (new), `crates/acorn-desktop/acceptance/macos.md` (new), `.wiki/features/acorn-browser-workspace/desktop-release/index.md`
- Primary integration lock: macOS Tauri bundle acceptance
- Outcome: Produce and launch an unsigned local macOS application bundle, prove shared UI plus the complete DRP-02 host capability matrix under the system webview, and record OS, architecture, WebKit, artifact, companion, size, capability, and offline evidence without claiming signing, notarization, or App Store readiness. BWA-05A in [Accept accessibility](../../../testing/accessibility-acceptance.md) owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build --bundles app`; launch/quarantine limitation smoke for the local app bundle; complete ten-tool, geospatial and DRP-02 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows including security-scoped selection, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes and artifact paths without committing generated bundles.
- Handoff: Remove DRP-03 and retain the dated macOS evidence in `crates/acorn-desktop/acceptance/macos.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## DRP-04 — Accept the local Linux desktop bundle

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: full acceptance follows BWA-03 and DRP-02. November 28 owner override authorizes the current desktop MVP build on Oklahoma (x86_64) and Dante (ARM64), with manual acceptance afterward.
- Exact write set: `crates/acorn-desktop/Dockerfile.linux` (new), `crates/acorn-desktop/build-linux.sh` (new), `crates/acorn-desktop/verify-linux.sh` (new), `crates/acorn-desktop/stage-companion.py`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/tauri.linux.conf.json` (new), `crates/acorn-desktop/acceptance/linux.md` (new), `.wiki/features/acorn-browser-workspace/desktop-release/index.md`
- Primary integration lock: Linux Tauri bundle acceptance
- Outcome: Produce and launch one unsigned local Linux bundle, prove shared UI plus the complete DRP-02 host capability matrix under WebKitGTK, and record distribution, architecture, WebKitGTK, artifact, companion, size, capability, and offline evidence without claiming repository, package-manager, or store publication. BWA-05B in [Accept accessibility](../../../testing/accessibility-acceptance.md) owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build` for the selected local bundle type; clean launch/removal smoke; complete ten-tool, geospatial and DRP-02 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes, dynamic-library prerequisites, and artifact paths without committing generated bundles.
- Handoff: Remove DRP-04 and retain the dated Linux evidence in `crates/acorn-desktop/acceptance/linux.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## DRP-05 — Publish signed and notarized macOS desktop artifacts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRP-03 and the implemented release contract; authorized native macOS hosts for declared architectures, Apple signing/notarization credentials and public release access
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json`, `crates/acorn-desktop/release/macos.sh` (new), `crates/acorn-desktop/acceptance/macos-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/desktop-release/index.md`; external systems: Apple notarization service and ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: macOS desktop release publication
- Outcome: Build/sign/notarize and publish the macOS app in the release contract's DMG/ZIP format with architecture-specific hashes and the matching skill payload. Retain verification evidence and package identity for the cask.
- Focused validation: Code-signature verification, notarization result, stapling where applicable, Gatekeeper assessment and normal downloaded-app launch without bypasses; public hash verification; offline tool/skill/dialog smoke; upgrade/rollback/removal and preservation of unrelated CLI/agent files.
- Handoff: Remove DRP-05 after accepted public macOS artifacts exist; release DRP-08. Apple service waiting and unavailable credentials do not count as active phase time.

## DRP-06 — Publish the Debian desktop package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRP-04 and the implemented release contract; authorized declared Debian baseline/architecture hosts and public release access
- Exact write set: `crates/acorn-desktop/tauri.debian.conf.json` (new), `crates/acorn-desktop/release/debian.sh` (new), `crates/acorn-desktop/acceptance/debian-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/desktop-release/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: Debian desktop package publication
- Outcome: Build and publish the Tauri GUI `.deb` and checksum with correct dependencies, architecture, desktop entry/icon, license, package identity and bundled skill, independently of existing CLI Debian packages.
- Focused validation: Package metadata/content inspection and Debian package lint; anonymous fetch/hash check; clean dependency-resolving install on the oldest supported baseline; GUI/offline skill/manual-tool/native-dialog smoke; upgrade, rollback, remove and purge with unrelated CLI/agent files preserved. Record the exact distribution and architecture tested.
- Handoff: Remove DRP-06 after published package and native acceptance evidence are retained; do not claim an apt repository or Debian archive acceptance from a downloadable `.deb`.

## DRP-07 — Publish the portable desktop AppImage

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRP-04 and the implemented release contract; native build hosts for declared architectures, oldest supported Linux build baseline, second declared Linux runtime host and public release access
- Exact write set: `crates/acorn-desktop/tauri.appimage.conf.json` (new), `crates/acorn-desktop/release/appimage.sh` (new), `crates/acorn-desktop/acceptance/appimage-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/desktop-release/index.md`; external system: ACORN public desktop release origin frozen by the implemented release contract
- Primary integration lock: desktop AppImage publication
- Outcome: Publish versioned GUI AppImages and checksums containing the accepted frontend, local map resources and matching skill. Document minimum runtime, FUSE/extraction requirements and explicit replacement/rollback/removal behavior.
- Focused validation: Anonymous download/hash check; execute on the oldest declared baseline and a second declared distribution per supported architecture; offline GUI/skill/map/dialog smoke, resource paths and executable permissions; replace with newer and retained prior versions; remove without changing exported skills or the CLI. No inference of universal Linux support.
- Handoff: Remove DRP-07 after public assets and exact tested runtime rows are recorded; retain all unsupported/unavailable rows honestly in release documentation.

## DRP-08 — Publish a Homebrew cask for the desktop app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: the trusted `acorn-desktop` channel retains DRP-05. Owner requested Homebrew availability before signing: the separate `acorn-desktop-preview` token consumes verified manual ZIPs in the existing public tap; Developer ID/notarization and lifecycle acceptance remain deferred.
- Exact write set: `crates/acorn-desktop/release/preview-cask.py`, `Makefile`, generated `output/desktop/<packet>/acorn-desktop-preview.rb`, `crates/acorn-desktop/acceptance/homebrew.md` (new), `.wiki/features/acorn-browser-workspace/desktop-release/index.md`; external system: ACORN public Homebrew tap frozen by the implemented release contract
- Primary integration lock: Homebrew desktop cask publication
- Current evidence: the separate `acorn-desktop-preview` cask is published in the existing tap, commit `eec30f5f10481b7e328677de3193af7087a387e3`, pointing to publicly verified manual ZIP `0.8.1-unsigned-release-20261201T005616Z`. Homebrew loader and checksum fetch pass; Ruby syntax passes. Homebrew style is blocked by RubyGems TLS verification. No app installation was performed. Trusted signing/channel and lifecycle acceptance remain deferred; CLI formula preserved. Repeat with the documented Make tasks.
- Outcome: Publish a cask with immutable versioned DMG/ZIP URLs, architecture-specific SHA-256 values, app identity, supported macOS floor and update metadata. Preserve the CLI formula and avoid unrequested agent-directory cleanup.
- Focused validation: `brew style` and `brew audit --cask` for the exact token; fresh public tap install, normal Gatekeeper-enabled app launch, offline skill/tool/dialog smoke, upgrade and uninstall on each supported architecture; verify version/hash parity and retained CLI/user-managed skill files.
- Handoff: Remove DRP-08 after public tap installability and lifecycle evidence are recorded; document exact tap/cask commands and distinguish this publication from admission to the Homebrew core cask repository.
