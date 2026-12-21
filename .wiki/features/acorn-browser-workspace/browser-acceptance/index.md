---
type: Plan
title: "Accept browser, Skill and hosted workspace behavior"
description: "Accept native Skill export, responsive and bounded browser behavior, the mirrored GitHub Pages deployment and the final browser/macOS/Linux accessibility matrix."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-wasm]
tags: [feature, browser, accessibility, skills, acceptance, os:macos, os:linux]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept native Skill export, responsive and bounded browser behavior, the mirrored GitHub Pages deployment and the final browser/macOS/Linux accessibility matrix. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

# Execution phases

## BWA-01 — Accept native Skill export

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DSH-02 native save boundary implemented; owner deferred manual acceptance; accepted browser Skill implementation and bundle; verified archive metadata for native full-folder links
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: shared Skill route and application chrome
- Outcome: Accept the implemented raw Skill and complete archive Save/cancel/failure and exact bundled-byte parity against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Native save/cancel/failure and exported-byte parity; browser/Tauri shared-route identity; exact release archive URL/digest with no agent-folder inspection.
- Handoff: Remove BWA-01 and retain lifecycle documentation plus parity tests; include Skill in BWA-03 and every native package acceptance row.

## BWA-02 — Accept native Skill archive Save on macOS

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: restore working native Save dialogs on this macOS session; the same disabled state reproduces in Apple TextEdit. The optimized package and Skill manifest are now rebuilt/verified.
- Exact write set: temporary Skill ZIP under `/tmp/` or ignored `target/desktop-validation/`, `crates/acorn-desktop/README.md`, `.wiki/progress.md`, `.wiki/features/acorn-browser-workspace/browser-acceptance/index.md`
- Primary integration lock: native application interaction
- Current evidence: ACORN archive cancellation works; ZIP and SKILL.md Save remain disabled in writable destinations. November 30 comparison reproduced disabled Save in a newly created disposable Apple TextEdit document, both Documents and `/private/tmp`, confirmed visually. This supports a system-level failure; no ACORN-specific defect is established and no application workaround or privacy change was made. Native Save acceptance (PDF 5.5/5.6) remains blocked on restoring the system dialog. The optimized app launches and verifies companion integrity; its Save panel is still disabled and cancellation works. The TextEdit probe close timed out in computer control; its process was not killed to avoid affecting another document. Retain checks 5.5/5.6 as blocked.
- Outcome: Launch the current local app, exercise native archive Save/cancel against the bundled Skill and verify saved bytes against its manifest; no user document is opened.
- Focused validation: observed macOS system Save dialog and exact ZIP SHA-256; keep other platform and permission rows open.
- Handoff: Record actual native evidence, close only the fixture app and prune after success.

## BWA-03 — Accept responsive and bounded browser behavior

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: DRN-03, RIX-01, RIX-02, DRN-02, accepted manual tool/effect/folder and WebMCP fake-context matrices, and accepted dashboard layout; browser Skill and pending Install contracts are implemented; native/publication acceptance remains independent
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/dashboard.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/browser-acceptance/index.md`
- Primary integration lock: browser workspace acceptance matrix
- Outcome: Close responsive, performance, WebGL-fallback, and bounded-error defects across the current route matrix, including Review tabs, configurable Portfolio tiles, the CZML drop zone and picker, and honest ASPECT/S3A construction states, at desktop, phone portrait, and phone landscape without changing operation or geospatial bridge contracts. BWA-05 owns final accessibility testing.
- Focused validation: Run the complete manual-tool and geospatial functional matrix in available Chrome, Firefox, and Safari/WebKit; supported-Chrome WebMCP matrix separately; no horizontal overflow at all three viewports; forced WebGL failure; console/network inspection proving no external map/ROR request; maximum-bound timing and interaction responsiveness; rerun focused Rust/WASM, Resium bridge, and WebMCP tests after repairs.
- Handoff: Remove BWA-03 and record dated browser/OS/viewport functional evidence plus every unavailable row. Hand the complete route and viewport inventory to BWA-05 for accessibility testing. Any acceptance defect outside the exact write set becomes a bounded repair phase.

## BWA-04 — Accept mirrored GitHub Pages and HTTPS

- Status: blocked
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: a successful workflow build on the GitHub mirror and a provisioned Pages certificate; access to the hosted preview and its deployment record
- Exact write set: `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/browser-acceptance/index.md`; external system: `jhwohlgemuth/acorn` GitHub Actions and Pages
- Primary integration lock: hosted browser deployment acceptance
- Outcome: Verify the first mirrored GitHub Pages deployment, anonymous route refresh, asset loading, and HTTPS enforcement against the actual hosted origin. Mirror run 43971897844 reached the browser smoke but timed out because WebMCP setup ran before its status element mounted. Waiting for that element and adding timeout diagnostics repaired the failure locally: `make web-test-pages WEB_BASE_PATH=/acorn` passed on November 16. Subsequent Pages workflow/build fixes are committed through b8579271; this review did not verify a hosted deployment or HTTPS certificate. Recheck the mirror deployment rather than assuming the old failed run is current.
- Focused validation: Inspect the mirror commit and deployment result, open the live direct tool route, confirm HTTPS/certificate state and unexpected request count, and record the deployed revision and result.
- Handoff: Record live hosted evidence in the README, remove BWA-04, or retain the exact mirror/certificate blocker without holding local development acceptance.

## BWA-05 — Accept browser, macOS and Linux accessibility and workflows

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: BWA-03, accepted Home/chrome and manual-tool/folder/WebMCP matrices, DRP-03/DRP-04, BWA-01/DRP-05/DRP-06/DRP-07/DRP-08/DRP-01, BWA-04, DRP-02 and DRN-02; React handoff is complete; dashboard layout is accepted
- Exact write set: `Makefile`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/macos.md`, `crates/acorn-desktop/acceptance/linux.md`, `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md` (new), `docs/src/SUMMARY.md`, `.wiki/features/acorn-browser-workspace/browser-acceptance/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: final browser/native acceptance and wiki retirement
- Outcome: Execute the browser/macOS/Linux accessibility matrix after all route, map, and bundle phases land; record dated browser/OS/webview/assistive-technology evidence and every unavailable row without inferring a pass. Publish copy/paste browser and Tauri development/build workflows, including the coordinated Dioxus/Vite hot-reload loop, supported hot-reload versus full-reload boundaries, deterministic watcher shutdown, local serving and local-bundle prerequisites, static-host base paths, privacy and capability boundaries, Portfolio and supported-tool behavior, desktop host capability matrix and companion/renderer/service/agent prerequisites, WebMCP behavior, geospatial data/provenance/no-network behavior, ROR refresh procedure, browser/native evidence, measured WASM/map/dataset and bundle sizes, published install/update/removal commands, skill compatibility and rollback, signing/notarization status, and brand-token guidance; add stable focused Make targets; run final integration gates; hand final Epic completion to the [Browser Workspace](../index.md) Epic; Windows accessibility is DWN-03.
- Focused validation: Clean focused and release Dioxus builds; `cargo test -p acorn-web`; `cargo check -p acorn-web --target wasm32-unknown-unknown`; run the documented `make web-dev` and `cargo tauri dev` hot-reload smokes and confirm watcher cleanup; `npm ci && npm test && npm run build` from `crates/acorn-web/geospatial`; deterministic ROR-index regeneration/digest check; `cargo test -p acorn-host --features fs`; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; dependency-tree checks for every forbidden edge in the crate-boundary contract; local `cargo tauri build --no-bundle`; inspect retained macOS/Linux native and Debian/AppImage/Homebrew evidence; verify Windows channels belong to DWN-04, DWN-05 and DWN-06; verify source/CLI/browser/desktop/published skill hashes, manifest versions, upgrade/rollback/removal checks and Install availability metadata; `make test-webmcp`; `make test-webmcp-package`; `make build-wasm`; `make lint`; `make test`; `make check-wasm`; documentation build and link check; `git diff --check`; planning-wiki validation; verify generated files remain under ignored build output and no HMR client, React Refresh preamble, loopback URL, development-only CSP source, ion token, unapproved brand asset, signing material, or secret is committed.
- Accessibility validation: Execute the Browser matrix at desktop, phone portrait, and phone landscape with keyboard-only route, form, editor, result, folder-tree, Portfolio, geospatial table, CZML picker/status/clear, drawer, tour, copy, and download flows; inspect semantics and accessible names, visible focus and focus return, skip link and heading focus, status and result announcements with an observable screen reader, 200% zoom, reduced motion, contrast, no color-only state, and automated accessibility checks. Repeat applicable keyboard, zoom, focus, announcement, and semantic rows in the retained macOS/WebKit and Linux/WebKitGTK bundles on their native hosts. Record exact versions, fixture, outcome, and unavailable rows in the browser README and native acceptance files. A defect outside this phase's write set opens a bounded repair phase; BWA-05 remains open until its accessibility matrix and final gates pass.
- Handoff: Preserve browser/macOS/Linux evidence and remove BWA-05 when its scoped gates pass. Windows accessibility belongs to [DWN-03](../windows-desktop/index.md); retiring the last child plan completes the [Epic](../index.md).
