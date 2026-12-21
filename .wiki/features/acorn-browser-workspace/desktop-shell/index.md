---
type: Plan
title: "Accept the Tauri shell, native effects and host foundations"
description: "Accept the implemented minimal Tauri shell, least-privilege open/save/folder effects, companion boundary and scoped credentials that every other desktop workflow consumes."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: high
package: [acorn-desktop, acorn-host, acorn-web, acorn-service]
tags: [feature, desktop, tauri, rust, acceptance, os:macos, os:linux]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the implemented minimal Tauri shell, least-privilege open/save/folder effects, companion boundary and scoped credentials that every other desktop workflow consumes. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

# Execution phases

## DSH-01 — Embed the shared Dioxus workspace in a minimal Tauri shell

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: current shared browser composition and shell; no concurrent workspace-manifest, frontend-development-server, or lockfile owner. On November 28 the owner explicitly prioritized desktop MVP and Oakley chat; browser/map gates and manual acceptance are deferred until after implementation.
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: workspace manifest and Tauri application shell
- Outcome: Accept the implemented shared frontend/system-webview identity, offline launch and isolation against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `make check-release-apps`; CI configuration and offline Cargo workspace packaging checks; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; build `acorn-web`, launch `cargo tauri dev` from `crates/acorn-desktop`, verify `beforeDevCommand` starts and stops both frontend watchers, and observe representative Dioxus RSX/CSS and Resium TSX/map-style edits update the existing webview through their respective hot-reload channels; run `cargo tauri build --no-bundle`; inspect the embedded asset manifest, window label, development and production CSPs, enabled capability list, binary provenance, offline launch, route parity, version/runtime display, JS/WASM hash equality with the accepted web build, and absence of HMR clients, localhost URLs, and development-only CSP sources from release output; inspect configured PNG/ICO/ICNS assets against the selected brown SVG at small and large sizes, checking colors, dark details, transparency and clipping; compare the implementation with the canonical UI SVG.
- Handoff: Remove DSH-01, preserve the canonical icon source, regeneration command, exact dev/build prerequisites and shared-asset proof in `crates/acorn-desktop/README.md`, and mark DSH-02 ready. Any need for a second frontend or remote URL fails the phase and requires an architecture repair.

## DSH-02 — Add least-privilege native open and save effects

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: DSH-01 and accepted browser effects; no concurrent workspace-manifest, lockfile, or `acorn-web` effect-boundary owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: Tauri IPC capability and shared platform-effect contract
- Outcome: Accept the implemented native open/save, cancellation, denial and path confinement against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `cargo test -p acorn-host --features fs`; unit tests for the host write primitive, DTO serialization, accepted extensions, oversize and invalid UTF-8 rejection, cancellation, safe suggested names, write failure, and forged path absence; `cargo tree -p acorn-desktop` proves only the narrow `acorn-host/fs` capability and no `acorn-lib`; capability-schema inspection; negative invoke tests for unlisted commands, wrong window/origin, arbitrary caller paths, directories, traversal, and remote content; live dialog open/cancel/save flows; offline operation; browser effect regression; verify HTML drops do not widen native scope and WebMCP requests cannot invoke native commands.
- Handoff: Remove DSH-02, preserve the single-file command/capability threat model plus the `acorn-host` ownership decision in `crates/acorn-desktop/README.md`, and mark DSH-03 ready.

## DSH-03 — Add least-privilege native folder loading

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: DSH-02 and accepted browser folder contract; no concurrent `acorn-host` filesystem, Tauri command/capability, or shared platform-effect owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: selected-root traversal and Tauri IPC capability contract
- Outcome: Accept the implemented bounded native folder loading, rejection and cancellation against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: `cargo test -p acorn-host --features fs`; host tests for nested ordering, root confinement, symlink exclusion, depth/count/size/UTF-8/extension limits, read races, and partial summaries; desktop DTO and cancellation tests; capability-schema inspection proving only three approved commands; negative invokes for unlisted commands, wrong window/origin, arbitrary paths, traversal, symlinks, directories outside the selected root, remote content, and WebMCP callers; live native file/folder open and save dialogs; browser effect regression; offline operation; `cargo tree -p acorn-desktop` proving narrow `acorn-host/fs` use and no `acorn-lib`.
- Handoff: Remove DSH-03, preserve the selected-root threat model and limits in `crates/acorn-desktop/README.md`, and mark DSH-04 ready.

## DSH-04 — Freeze the native capability matrix and companion boundary

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: DSH-01, DSH-02, and DSH-03; exclusive native command owner; owner authorized implementation ahead of deferred manual acceptance
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: versioned desktop companion and host process contract
- Outcome: Accept the implemented capability inventory, pinned companion identity and negative IPC boundaries against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake-executable and corrupted/mismatched-companion tests; cancellation, timeout, output and environment limits; package and capability inspection; no `acorn-lib` desktop edge, PATH fallback, generic Tauri process permission, or browser behavior change.
- Handoff: Remove DSH-04 only after the matrix and companion contract are recorded; record final boundary acceptance; DLW-02/DSH-05/DLW-04 and the implemented release contract implementation already consume this contract.

## DSH-05 — Store desktop credentials with explicit scope

- Status: planned
- Scheduling: Final testing/acceptance stage; the implemented interface may be consumed now.
- Budget: 5 active hours maximum
- Prerequisites: DSH-04
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: native protected-store and secret IPC
- Outcome: Accept the implemented scoped protected credentials, replace/delete, redaction and unavailable-store behavior against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Per-profile isolation, delete/restart, unavailable protected store, wrong-host/agent use, redaction and negative IPC tests on macOS/Linux; native Windows Credential Manager lifecycle and use move to DWN-02; browser sessionStorage behavior remains independent.
- Handoff: Record store backend and platform prerequisites, remove DSH-05, and record final credential acceptance; remote/agent implementation may already consume this contract.
