---
type: Plan
title: Rust browser and Tauri desktop workspace for ACORN tools
description: Complete browser, macOS and Linux work while deferring the grouped Windows-host track; preserve the later React and shadcn/ui migration handoff.
created: "2026-11-07"
updated: "2026-11-29"
difficulty: high
impact: high
package: [workspace, acorn-web, acorn-desktop, acorn-wasm, acorn-host, acorn-service, acorn-analysis, acorn-schema, acorn-cli, acorn-daemon, acorn-server]
tags: [feature, browser, desktop, tauri, rust, wasm, webmcp, dioxus, react, shadcn, dashboard, resium, cesiumjs, geospatial, accessibility, ornl, os:windows, os:macos, os:linux, os:debian, packaging, winget, scoop, appimage, homebrew, skills]
status: in-progress
execution: phased
phase_budget_hours: 5
---

# Goal

Complete the current Rust-authored ACORN browser workspace and deliver it in a local Tauri 2 desktop application. The current frontend is Dioxus Web; Tauri embeds its built static assets and adds explicit, typed host capabilities for selected files, native exports, local workflows, daemon management, and configured agent communication. Browser and desktop share one frontend at each stage. This plan also establishes reusable, user-configurable dashboard tiles and the handoff contract for an eventual separately phased transition to React with official shadcn/ui web components, retaining portable Rust computation, the bounded WebAssembly operation contract, and one browser/desktop product experience.

The application uses the [OKF Plan Browser home](https://www.jasonwohlgemuth.com/okf-plan-browser/home) as its design authority: the same shell proportions, typography hierarchy, spacing, navigation treatment, centered Home loading flow, restrained cards, and responsive behavior, adapted to ACORN content and green branding. The [November 11 design review](design-review.md) records the revised design specifications and accepted normal and exceptional-state specifications. ACORN content and workflows replace all planning-specific concepts.

The first release provides a visual portfolio for loaded Research Activity Data, manual interfaces for Research Activity validation, metadata-standard validation, persistent-identifier discovery and inspection, content diff, FAIR assessment, metadata crosswalk, readability, Big-O comparison, and a geospatial view of referenced organization locations and projects. The Portfolio adapts the research index catalog interaction model at [research-int.ornl.gov](https://research-int.ornl.gov) and consults the public [OKF Plan Browser source](https://github.com/jhwohlgemuth/okf-plan-browser) for bounded interaction and credential-lifecycle patterns without importing its planning-domain model or application shell. A follow-on browser phase loads multiple GitHub/GitLab buckets into one bounded index. The same application explicitly installs the existing read-only WebMCP tools when `document.modelContext` is supported; every manual workflow remains available when WebMCP is absent.

# Design preview

**November 27 Oakley agent avatar:** The [Oakley design](../../../crates/acorn-web/design-system/oakley/README.md) records the corner chat launcher's acorn avatar, its states and one-shot actions. Its SVGs, generator, and interactive preview live beside the [component catalog](../../../crates/acorn-web/design-system/README.md), which shows Oakley as its Agent avatar specimen. The shared browser shell now shows a noninteractive Oakley idle preview in the corner, with theme color and reduced-motion treatment. [ACK-03B](../assisted-rad-workspace.md#ack-03b--open-the-copilotkit-chat-from-the-oakley-launcher) replaces that preview with the functional CopilotKit launcher after ABW-11 and the preceding ACK phases.

**November 26 geospatial objects:** The [managed model library](../../../crates/acorn-web/assets/models/README.md) now contains 40 validated research, landmark, wonder and drone GLBs, with twelve Risk models delivered separately under `/Users/o9w/dev/risk`. Sources, ORNL materials, catalogs, concept sheets and inspected Cesium previews are durable assets. Liberty uses the requested natural copper patina. The completed asset-production plan is retired; ABW-37 still gates live-globe adoption after measured map acceptance.

**Historical November 11 baseline:** The 16 editable route SVGs below record the original design, including separate Research Activity and Metadata Standard pages. They are reference artifacts, not the current route inventory or acceptance evidence. The current browser combines Review tabs and now includes ASPECT and S3A construction routes; the route table below is authoritative. The [design review](design-review.md) records the original normal and exceptional states.

**November 16 live Portfolio:** [Desktop index](_assets/portfolio-index-desktop-20261116.png) and [390px index](_assets/portfolio-index-mobile-20261116.png) show the release browser's validated sample catalog. These Chromium captures supersede the static Portfolio board for the implemented index layout.

| Tab | Route | Individual SVG |
|---|---|---|
| Home | `/home` | [Home](_assets/acorn-browser-workspace-preview.svg) |
| Portfolio | `/portfolio` | [Portfolio](_assets/acorn-browser-portfolio-preview.svg) |
| Research activity | `/validate/activity` | [Research activity](_assets/acorn-browser-research-activity-preview.svg) |
| Metadata standard | `/validate/standard` | [Metadata standard](_assets/acorn-browser-metadata-standard-preview.svg) |
| Crosswalk | `/crosswalk` | [Crosswalk](_assets/acorn-browser-crosswalk-preview.svg) |
| FAIR metadata | `/fair` | [FAIR metadata](_assets/acorn-browser-fair-preview.svg) |
| Readability | `/readability` | [Readability](_assets/acorn-browser-readability-preview.svg) |
| Content diff | `/diff` | [Content diff](_assets/acorn-browser-diff-preview.svg) |
| Big-O comparison | `/big-o` | [Big-O comparison](_assets/acorn-browser-big-o-preview.svg) |
| Geospatial | `/geospatial` | [Geospatial](_assets/acorn-browser-geospatial-preview.svg) |
| Discover | `/identifiers/discover` | [Discover](_assets/acorn-browser-discover-preview.svg) |
| Inspect | `/identifiers/inspect` | [Inspect](_assets/acorn-browser-inspect-preview.svg) |
| Install | `/install` | [Install](_assets/acorn-browser-install-preview.svg) |
| ACORN Skill | `/skill` | [ACORN Skill](_assets/acorn-browser-skill-preview.svg) |
| Settings | `/settings` | [Settings](_assets/acorn-browser-settings-dark-preview.svg) |
| About | `/about` | [About](_assets/acorn-browser-about-preview.svg) |

## Home

![ACORN Home tab](_assets/acorn-browser-workspace-preview.svg)

## Portfolio

![ACORN Portfolio tab](_assets/acorn-browser-portfolio-preview.svg)

## Research activity

![ACORN Research activity tab](_assets/acorn-browser-research-activity-preview.svg)

## Metadata standard

![ACORN Metadata standard tab](_assets/acorn-browser-metadata-standard-preview.svg)

## Crosswalk

![ACORN Crosswalk tab](_assets/acorn-browser-crosswalk-preview.svg)

## FAIR metadata

![ACORN FAIR metadata tab](_assets/acorn-browser-fair-preview.svg)

## Readability

![ACORN Readability tab](_assets/acorn-browser-readability-preview.svg)

## Content diff

![ACORN Content diff tab](_assets/acorn-browser-diff-preview.svg)

## Big-O comparison

![ACORN Big-O comparison tab](_assets/acorn-browser-big-o-preview.svg)

## Geospatial

![ACORN Geospatial tab](_assets/acorn-browser-geospatial-preview.svg)

## Discover

![ACORN Discover tab](_assets/acorn-browser-discover-preview.svg)

## Inspect

![ACORN Inspect tab](_assets/acorn-browser-inspect-preview.svg)

## Install

![ACORN Install tab](_assets/acorn-browser-install-preview.svg)

## ACORN Skill

![ACORN ACORN Skill tab](_assets/acorn-browser-skill-preview.svg)

## Settings

![ACORN Settings tab](_assets/acorn-browser-settings-dark-preview.svg)

## About

![ACORN About tab](_assets/acorn-browser-about-preview.svg)

## Charts and diagrams

The current Portfolio dashboard shows Activities, Organizations, and Contributors metric tiles, a Top topics bar tile, and Statuses and Identifiers donut tiles from the same filtered activities as its catalog. The donuts share one reusable Rust component and segment model in `crates/acorn-web/src/dashboard.rs`; `--portfolio-gap` controls spacing. Each Portfolio tile has a stable page-scoped ID. Labeled move and visibility controls save order and hidden tiles; Reset layout restores the default. ASPECT and S3A currently show construction messages and no data visualization. FAIR uses proportion bars with explicit satisfied/available counts. Readability plots the returned score against the selected metric’s configured target. Content diff pairs a before/after diagram with field or line counts appropriate to the selected diff mode. Big-O includes a labeled illustration of `n` and `n²` alongside the authoritative symbolic comparison.

Keep labels and numeric or tabular equivalents visible; do not require color, hover or a chart to understand a result. Stack charts on narrow screens. Missing values, zero denominators, off-scale scores and unsupported plot inputs need explicit states. Big-O finite samples illustrate growth and never determine symbolic dominance; the initial plot is a bundled `n`/`n²` example, not a new general expression evaluator. Other comparisons retain their structured symbolic result without suggesting the example plots their inputs.

## Theme and responsive variants

![ACORN Settings in light mode](_assets/acorn-browser-settings-light-preview.svg)

![Portrait and landscape ACORN layouts](_assets/acorn-browser-responsive-preview.svg)

![Collapsed desktop navigation](_assets/acorn-browser-collapsed-preview.svg)

![Mobile navigation drawer](_assets/acorn-browser-drawer-preview.svg)

Grouped comparison boards remain available for [validation and crosswalk](_assets/acorn-browser-validation-preview.svg), [analysis](_assets/acorn-browser-analysis-preview.svg), [identifiers](_assets/acorn-browser-identifiers-preview.svg), and [Settings themes](_assets/acorn-browser-settings-preview.svg). Update the matching individual and grouped SVGs together when a design changes.

The SVGs specify a 220 px desktop sidebar, 420 px Home column, 848 px tool/Install/Skill content column, 624 px About column and 464 px Settings column. Shared navigation, outlined icons, muted charcoal surfaces, green selection and action styles, 10 px card corners and 24 px section spacing follow the reference with documented ACORN adaptations. Version numbers and loaded data are examples, not release or runtime acceptance evidence.

# Current evidence

- November 29 desktop follow-up: macOS and native x86-64 (Oklahoma)/ARM64 (Dante) packages include all four review fixes, persistent ABW-49 category/network/prerequisite fixtures, ABW-54 scoped endpoint chat and ABW-75 outbound MCP. Each Linux architecture passes 48 host and 14 desktop tests, strict Clippy, PDF rendering, protected-store lifecycle and extracted-package integrity checks. The shared 493-file frontend passes production-CSP smoke and script-catalog validation. See [Linux evidence](../../../crates/acorn-desktop/acceptance/linux.md). ABW-15 remains in progress for owner UI acceptance; no signed publication or broader host-matrix completion is claimed.
- November 28 desktop MVP execution: owner authorized desktop-first implementation and deferred manual acceptance. ABW-11 is in progress; the shared frontend remains Dioxus. Browser/map and native acceptance rows stay open. The native Oakley Ask entrypoint requested by the owner extends ABW-54; the separate ACK CopilotKit reviewed-edit experience remains queued.

- November 25 ABW-07 acceptance at `e4d9d74e` plus the workspace smoke: `make test-webmcp` passed 47 tests; Rustup-toolchain `make build-wasm` passed the package check, 12 real-WASM binding tests and two doc tests. Built Chromium 158.0.8127.18 registered nine strict read-only tools in a fake supported context, compared representative fields from all nine with the app worker path, retained one registration set across route remount, exercised busy/cancel/bounds/failure cleanup, and retained manual Review for unsupported contexts. Local Google Chrome 158.0.8127.88 on the secure loopback app origin had no `document.modelContext.registerTool`, leaving native discovery/invocation unverified for ABW-08. The [browser README](../../../crates/acorn-web/README.md) records the exact commands and limits.

- November 25 ABW-16 acceptance at `e4d9d74e` plus the browser smoke change: Firefox 159.0 and Playwright WebKit 27.2 passed nested folder selection, partial acceptance, batched synthetic directory drop, simulated directory-API fallback with subsequent file loading, and 500-file selection/last-file inspection. Final local timings were 163/335 ms in Firefox and 284/425 ms in WebKit for load/inspection. Native Firefox chooser and an actually unsupported directory API remain unverified; the [browser README](../../../crates/acorn-web/README.md) retains these limits. ABW-09 owns keyboard and assistive-technology tree acceptance.

- November 25 ABW-06 acceptance at `e4d9d74e` plus the browser-effect change: Firefox 159.0 and Playwright WebKit 27.2 passed built-release file and nested-folder intake, cancellation preservation, clipboard success/denial, JSON/unified-diff/JSON-Patch bytes, filename and MIME, download-failure feedback, URL cleanup, and no external requests or page errors. The focused Node tests passed failure cleanup. Firefox native chooser remains unverified because automation injects through its actual file input; the [browser README](../../../crates/acorn-web/README.md) records the limits.

- November 25 ABW-04/05 acceptance at `e4d9d74e` plus the browser smoke change: `make web-pages` built a single 7,660,833-byte WASM payload with nine operation exports; `make web-test-wasm` passed all 14 real-WASM tests. The full Chromium parity smoke passed 56 checks on a frozen release copy, including seven readability metrics, both 41-finding FAIR standards, equal/changed/invalid JSON Patch, all 12 identifier kinds, ordered ambiguity, explicit mismatch, deduplication, inspection drill-down, and the 101-result/100-card boundary. The [browser README](../../../crates/acorn-web/README.md) records the result contract; final accessible output belongs to ABW-09.

- November 25 ABW-32 acceptance at `e4d9d74e` plus the browser smoke change: the real-WASM test covers equivalent, incomparable and undetermined symbolic outcomes and invalid assumptions. The built Chromium parity smoke passed 51 checks, including matching verdict labels, preserved operands, invalid-assumption feedback and the 256-byte boundary. The [browser README](../../../crates/acorn-web/README.md) records the illustrative chart contract. Final accessible output belongs to ABW-09.

- November 25 ABW-19 local recheck at `041577d0` plus current browser smoke: `make web-pages` built a single 7,550,967-byte WASM payload with nine operation exports; `make web-test-pages` passed its Chromium route and IndexedDB tests, and the focused index parity smoke passed five checks on the current 10-activity/40-file sample. The older `workspace-storage-smoke.mjs` still expects the former four-activity sample and fails at that stale assertion; its later rows are unverified, and the newer storage browser tests do not by themselves close ABW-19. The hosted private-provider recheck remains open. Browser access through the connected UI is currently unavailable, so no hosted private session was observed in this pass.

- November 25 ABW-03 acceptance at `041577d0` plus the browser smoke change: native result tests cover missing-path grouping and full count with 100 visible diagnostics. `make web-test-wasm` passed 14 real-WASM tests including malformed metadata, vocabulary policy, contact seed, and unsupported crosswalk pairs. `make web-pages` built one 7,550,967-byte WASM payload with nine exports; `make web-test-pages` passed. The full built Chromium parity smoke passed 50 checks, including ordered/grouped diagnostics, vocabulary controls, required-seed and unsupported-pair errors, and preserved editor content. The [browser README](../../../crates/acorn-web/README.md) retains the commands and limits; ABW-09 owns final screen-reader acceptance.

- November 24 targeted CZML planning check: `geospatial/src/map.tsx` renders ROR/project markers and Cesium layer controls; its map view has no local CZML picker, drop handling, or CZML data source. `src/geospatial_page.rs` owns the surrounding route and equivalent organization table. [Cesium's CZML API](https://cesium.com/learn/cesiumjs/ref-doc/CzmlDataSource.html) accepts in-memory CZML objects and supplies a clock for temporal data; the [CZML packet schema](https://github.com/AnalyticalGraphicsInc/czml-writer/blob/main/Schema/Packet.json) defines document clock/version fields. ABW-72 adds only a user-supplied map overlay after ABW-18 measures the project map; no CZML behavior was implemented or tested in this planning pass.

- November 19 cross-engine Pages check: The root built Pages smoke passed in Firefox 159 and Playwright WebKit 27.2 with 16 KiB editor input and real worker execution after the CodeMirror bridge's deferred input event restored the latest visible text. WebKit's native readability select now has an explicit 29 px height. Chromium's full Pages suite passed again. The focused `make web-check` lint gate and nine real WASM tests passed after replacing a strict-Clippy JSON index assignment with an object insertion. File/folder/copy/download and screen-reader matrices remain open.

- November 19 parity repair: The full root Chromium parity suite passed 48 checks after updating its Review navigation, sample counts, inline source control, current file bounds, map fixture reload, and repository request expectations. The 390×667 Home overflow was removed; Escape closes the details drawer when its source editor holds focus. The rebuilt static app has one 7,228,068-byte WASM payload and nine exports; `make web-test` and `make web-test-pages` passed. Firefox/WebKit and screen-reader evidence is still pending.

- November 19 dashboard acceptance: Portfolio has six stable tile IDs, a page-scoped versioned layout preference separate from source data and tokens, labeled pointer/keyboard move and hide/show controls, Reset layout, and an explicit all-hidden state. The current default visual arrangement remains. Three JavaScript storage tests, 42 Rust library and 18 binary tests, one 7,228,068-byte WASM release payload with nine exports, and the root Chromium Pages suite passed move/reload/hide/show/reset, 390 px, dark-theme, and source-data-preservation checks. The [browser README](../../../crates/acorn-web/README.md) retains the layout contract.

- November 19 worktree review baseline: `crates/acorn-web/src/ui.rs` routes `/review` with Metadata, FAIR, and Readability tabs; `/discover` and `/inspect` sit under WORKSPACE, while ANALYZE contains Geospatial, ASPECT, S3A, Content diff, and Big-O comparison. ASPECT and S3A have titled, direct-linkable construction pages and no data adapter yet. `src/workspace.rs` composes the Portfolio catalog and dashboard from filtered validated activities; `src/dashboard.rs` owns a reusable card, metric tile, donut segment, gradient, chart, legend, and empty state. `src/session.rs` deduplicates identifier values by scheme. `assets/app.css` defines `--portfolio-gap:16px`; the Top topics tile stretches to the combined donut stack height. `scripts/pages-smoke.mjs` checks those chart states, route navigation, and direct refresh. Focused `cargo test -p acorn-web` passed 42 library and 14 binary tests; root and `/acorn/` `make web-pages` builds each produced one WASM payload with nine operation exports, and `make web-test-pages` passed Chromium route and chart checks at both base paths. The current browser uses Dioxus, with React confined to the geospatial island. `crates/acorn-desktop/` is still absent. The planned [shadcn-style Dioxus component transition](../../migrations/acorn-web-shadcn-components.md) is a separate interim component effort, not the later official React/shadcn migration.

- November 18 Review navigation: The Review page has Metadata, FAIR assessment, and Readability tabs, and Review, Discover, and Inspect appear directly under WORKSPACE. Metadata selects RAD or another standard in one Settings section; RAD retains vocabulary, skip, and readability options across supported input formats. `/review` is the canonical page, while `/metadata`, `/research-activity`, and `/metadata-standard` remain working routes. The browser release build and Chromium Pages smoke passed the combined tab, standard switching, RAD diagnostics, and legacy routes. The nine operation identifiers remain stable for worker and WebMCP compatibility.

- November 19 storage update: The single-bucket workspace now saves separate file records and metadata in one IndexedDB transaction, stores raster bytes as Blobs, migrates a valid localStorage snapshot after a successful write, falls back to localStorage when IndexedDB cannot open, and rejects stale-tab writes after another tab changes or deletes the stored workspace. Failed writes leave the stored state unchanged. Settings shows saved content and the browser's approximate origin usage/quota. Remote imports report unsupported paths/formats, file-size rejects, invalid content, download failures, and total-limit rejects separately. Focused Node and Chromium storage tests, `cargo test -p acorn-web`, `make web-build`, and a built-app Chromium save/reload/delete smoke passed. Browser-only storage tests now run in `web-test-pages`, whose CI job installs Chromium; the standard `web-test` job remains browser-free. A live authenticated NSSD load is still needed to determine its current skip breakdown; ABW-19 hosted acceptance remains open.
- November 18 browser review: Research Activity validation now runs the portable RAD prose readability check with CLI-default FKGL, optional metric/threshold selection, and a real Readability skip. Optional tool controls share a collapsible Settings section. Chromium smoke verified the vocabulary controls at 320 px and the aligned skip and readability controls at desktop width. The local service, WASM, and web library tests, focused Clippy checks, `make web-pages`, and `make web-test-pages` passed. Desktop checks remain planned: ABW-45 inventories every CLI category/standard pair, ABW-49 implements supported host checks including Link and actual skip execution, and ABW-56 accepts the complete capability matrix.

- November 16 implementation and live acceptance evidence: `session.rs` retains the 500-file/256-KiB/16-MiB bounds and rechecks persisted files on restore. `main.rs` revalidates restored JSON and holds loading controls until revalidation finishes. `workspace-storage.js` now saves a versioned complete workspace snapshot automatically after a load and restores it until **Delete all data**; a failed later save reports failure and retains the previous snapshot. Credentials remain separate from localStorage. ABW-38 was accepted against the earlier opt-in flow; this November 17 worktree behavior needs ABW-19 reacceptance. ABW-39 established secure-context sessionStorage credentials with masked controls and removal; ABW-40 accepted private GitLab loading with exact provider/host token scope; ABW-41 sends a scoped GitHub PAT only in provider headers, rejects redirects, and preserves anonymous loading. The focused remote loader suite passed 15 tests, `make web-pages` built one 7,000,573-byte WASM payload with nine operation exports, `make web-test-pages` passed, and `workspace-storage-smoke.mjs` passed mocked private GitLab loading plus authenticated/anonymous token lifecycle in Chromium. On the hosted HTTPS origin `https://www.jasonwohlgemuth.com/acorn/`, the user completed a private NSSD load on November 16; Chromium showed 38 files loaded, 40 entries skipped, zero validated activities, and a masked token configured for `code.ornl.gov`. Successful browser-side fetches verify the private request and CORS path. The app displayed its `read_api` requirement before the user entered the token; the raw scope and commit ID are intentionally not exposed in the UI. Source and tests verify revision pinning, host isolation, redirect rejection, redaction, token removal, and exclusion from workspace/history storage. ABW-42/43 catalog projection and navigation are accepted with focused Chromium and 500-file evidence; Cesium project associations and 3D model feasibility remain open.
- November 17 catalog media evidence: ABW-60–62 now accept signature-matched PNG/JPEG/WebP local files and pinned GitHub/GitLab image bytes as canonical data URLs under the stored-byte limit. Rust restore rechecks signatures and excludes images from text tools. The Portfolio and activity overview render mixed SVG/raster slides, retain touch controls and a placeholder for missing references, and restore images from localStorage until **Delete all data**. `make web-test`, `make web-check`, `make web-build`, 38 focused JavaScript tests, focused Rust raster tests, a four-check index parity run, and the Chromium workspace smoke passed locally. That smoke exercised a 500-file index in about 1.8 seconds, token-backed mocked private GitLab raster loading, reload, and token exclusion. The new build has not yet had its hosted private-provider recheck; ABW-19 is now user-deferred pending that acceptance step.
- November 17 live development check: the already-running `make web-dev` app at `127.0.0.1:8080` loaded and restored the four-project fictional sample; search, Cards/table parity, equal gaps, and image controls worked. A synthetic PNG/JSON pair loaded through the real file picker, validated as one activity, rendered its image and a missing-reference placeholder, and restored after reload without browser errors. Dark Portfolio title links now use a calmer sage green and underline on hover or keyboard focus. The one-record label is singular. A second dev coordinator refused the occupied Vite port as designed.
- November 17 multi-bucket planning baseline: `Workspace::replace` accepts one selection and resets the prior files, validation results, and single `source`; the Home remote-load handler calls it for every successful repository load and labels the action as replacing the session. `workspace-storage.js` persists that single workspace in IndexedDB. No multi-bucket append, per-bucket removal, or aggregate-source identity is implemented. ABW-63/64 add those capabilities after ABW-19's initial single-bucket acceptance; ABW-65 accepts the combined behavior.

- November 12 desktop icon selection: [ACORN – Brown](../../../docs/src/_assets/dark/app-icon.svg) is the canonical app-icon source, preserved from the selected generated book preview because `docs/book/` is ignored output. The SVG uses the original acorn geometry in `#80350E`, dark details and a `#1D2922` rounded-square background, with a 512×512 viewBox and 112-unit corner radius. Native icon generation and Tauri wiring remain ABW-11 work.

- November 12 parity items 1–5 are implemented: Home/About/chrome and corrected previews, nine tool-specific results, bounded browser file/folder state, Portfolio, local ROR/Resium map, explicit Settings, verified browser Skill and pending Install channels. ABW-10 is accepted and pruned. Other affected phases retain only unfinished acceptance or native/publication integration, with stable IDs. Durable implementation, asset budgets and test commands are in the [browser README](../../../crates/acorn-web/README.md). Chromium 158 parity automation covers 20 checks; native/real-WASM/effect/map tests and the 3,066-test workspace run pass. This is not Safari/Firefox, assistive-technology or Tauri acceptance.

- ABW-21 accepted November 11: deterministic tracked-source skill folder/raw/ZIP/manifest staging is wired into browser releases. Seven packaging tests, skill validation, source/CLI extraction/staged byte parity and `make web-build` passed. The subsequent optimizer repair passes with one 6,259,734-byte payload and nine exports; local reload acceptance is recorded in the browser README and hosted Pages/HTTPS acceptance remains in ABW-36. Durable bundle commands and metadata are in the browser README.

- Initial browser review: `acorn-web` inherits the workspace package version. `Display` and `EnumIter` own tool presentation/iteration, documentation artwork is staged from its canonical source, and bundled RAD examples cover summary, publication/organization/output and compute-resource fields. ACRE 2.0.0 is a separate downloadable CLI configuration, not a browser validation tool.

- November 11 implementation evidence: `acorn-web` now provides a local nine-operation Dioxus initial browser release with one WASM payload and unchanged `acorn-wasm` computation/adapter ownership. `acorn-desktop` remains planned. [Browser README](../../../crates/acorn-web/README.md) records commands, measured sizes, passing tests, observed Safari/Chrome behavior and unverified release rows. Concurrent design and unrelated implementation edits are preserved. ABW-02 and ABW-10 are accepted; the November 12 implementation and remaining acceptance below supersede the earlier gaps. Local watcher evidence is in the README; ABW-36 owns hosted acceptance.
- November 16 desktop scope review at the current worktree: `crates/acorn-desktop/` is absent. `crates/acorn-cli/src/cli/mod.rs` exposes host commands for check, doctor, download, export, format, gather, import, infer/ask, link, MCP, report, serve, and SWHID. `FileFormat` includes PDF, PowerPoint, DOCX, BagIt and structured formats; `ReportFormat` includes PDF and PowerPoint. `crates/acorn-lib/Cargo.toml` gates native PDF/PowerPoint and ACP/MCP work; `crates/acorn-server/src/client/mod.rs` has a typed JSON-RPC client; `crates/acorn-daemon/src/install/mod.rs` only has target-path discovery, while [ACD-09–13](../acornd-service.md#acd-09--add-local-cli-daemon-management) still own daemon control and OS service registration. The [native parity inventory](../../../tests/fixtures/routing/parity.json) covers 72 CLI behavior rows, 46 with bounded native bindings and 26 explicit exclusions; desktop support is not established by that CLI evidence. ABW-45 freezes the desktop-facing host capability matrix against those sources before implementation.
- `crates/acorn-wasm/examples/webmcp/` already supplies accessible manual controls, adapter invocation feedback, an unsupported-browser fallback, and a native smoke route. It proves the operations, but it is a test/demo page rather than a routed product workspace.
- `docs/src/_assets/acorn.svg`, `dark/banner.png`, and `light/banner.png` are the current repository-owned ACORN mark and theme banners. The shared workspace reuses those assets rather than drawing a substitute logo, and every canonical route preview embeds the exact brown vector mark from `acorn.svg`. The live OKF Plan Browser audit on November 8, 2026 confirms transferable chrome: collapsible sidebar, icon-rich navigation, version display, guided tour, theme choices, notification region, Settings/About routes, local file/drop and sample-data entry points, and the made-with-heart credit. Its About route uses a narrow left-aligned content column, prominent source/contribution card, short labeled narrative sections and cards, a three-column technology grid, and a bordered AI-disclosure card; ACORN adopts that hierarchy for its applicable project, local-first, delivery-target, source, technology, and disclosure content while keeping the tour entry point on Home rather than copying every OKF control.
- `docs/src/_assets/schema-logos/rust.svg` and `webassembly.svg` already provide repository-held Rust and WebAssembly marks. The technology credit may also use the unchanged icon-only Tauri artwork from the official `create-tauri-app` repository and the unchanged `dioxus_color.svg` from the official Dioxus brand repository, subject to retaining their provenance and license notices and without implying endorsement: [Tauri template asset](https://github.com/tauri-apps/create-tauri-app/blob/dev/templates/_assets_/tauri.svg), [Tauri trademark guidance](https://v2.tauri.app/about/trademark/), and [Dioxus brand resources](https://github.com/DioxusLabs/brand).
- The About-page AI-use disclosure identifies the tools with the official Codex login mark from the [`openai/codex` login asset](https://github.com/openai/codex/blob/main/codex-rs/login/src/assets/error.html), the official [GitHub Copilot Octicon](https://github.com/primer/octicons/blob/main/icons/copilot-24.svg), and the repository-held `docs/src/_assets/artifact-logos/microsoft.svg` vendor mark beside the Microsoft 365 Copilot label. Imported marks remain unchanged, linked labels identify the exact products, provenance and license notices are retained, and the disclosure does not imply endorsement. Home and non-About chrome identify only the human author; About has no made-with-heart line.
- The official [AI Assisted badge](https://www.aihonestybadge.com/ai-assisted-badge) describes work led and shaped by a person with AI helping, including cases where AI produced most of the code. The publisher allows personal or commercial use, hotlinking without attribution, and provides a single light/dark-compatible image with no script or tracking. ACORN bundles the unchanged [small SVG](https://www.aihonestybadge.com/badges/ai-assisted-small.svg) for offline/static delivery, links it to the badge explanation, gives it an accessible name, and keeps the more specific agent/tool disclosure beside it. The preview copy retrieved November 8, 2026 has SHA-256 `E5342204B418C42AE9F5E981E558CCEE71754252E52FCEF9A9B7ED8B4A52D5A6`.
- Driver.js 1.10.2 is the selected guided-tour implementation. Its official configuration exposes ordered steps, progress, keyboard control, close labels, reduced-animation control, and destroy hooks; the application bundles a pinned local copy of its JavaScript and CSS so the tour does not introduce a runtime CDN dependency: [Driver.js configuration](https://driverjs.com/docs/configuration), [installation](https://driverjs.com/docs/installation), and [changelog](https://driverjs.com/docs/changelog).
- `crates/acorn-service` owns portable supplied-content validation, readability, and repository-processing contracts; `acorn-analysis`, `acorn-schema`, `acorn-core`, and `acorn-diff` provide the remaining in-memory behavior. `ARCHITECTURE.md` keeps reusable browser adapters in `acorn-wasm` and UI composition in `acorn-web` and excludes native host adapters from the portable graph.
- The active [crate-boundary architecture](../../refactors/crate-boundary-architecture.md) is the ownership authority for this plan: portable computation stays in `acorn-core`, `acorn-schema`, `acorn-analysis`, `acorn-diff`, and `acorn-service`; reusable JavaScript bindings stay in `acorn-wasm`; native filesystem effects stay in `acorn-host`; and interface crates select those capabilities without importing `acorn-lib`. The [portability coordination record](../../refactors/portability/index.md) requires a concrete browser workflow before adding a narrow browser adapter contract; this workspace is that concrete consumer and must extend the matrix rather than bypass it.
- The current WebMCP adapter bounds metadata documents to 256 KiB, each diff side to 128 KiB, prose and discovery text to 16 KiB, identifier/resource values to 2 KiB, output to 256 KiB, diagnostics to 100, and discovered identifiers to 100. Both delivery modes consume those limits rather than inventing broader ones.
- The active [WebMCP and MCP interoperability plan](../../testing/webmcp-evaluations.md) owns independent evaluation data, external evaluator tooling, agent-selection evidence, layered MCP checks, and compatible-runner CI. It does not own the ACORN product workspace.
- Dioxus 0.7 documents Web as its best-supported target, compiles to `wasm32-unknown-unknown`, renders DOM nodes, and exposes browser APIs through `wasm-bindgen`: [Dioxus Web](https://dioxuslabs.com/learn/0.7/guides/platforms/web/). This matches ACORN's current target and accessibility requirements.
- Freya 0.5 added an experimental canvas-based browser backend and states that not every desktop integration works in the browser: [Freya 0.5](https://freyaui.dev/posts/0.5). The shared semantic Dioxus Web frontend plus Tauri shell is the selected cross-delivery path; Freya is not a first-release renderer.
- Resium supplies React lifecycle wrappers for CesiumJS and requires `react-dom`; CesiumJS itself requires DOM, WebGL, Web Workers, and static runtime assets. Resium recommends a Vite React project plus `vite-plugin-cesium`, which copies those assets and sets `CESIUM_BASE_URL`; Vite's official React plugin provides React Fast Refresh over its HMR transport: [Resium guide](https://resium.reearth.io/guide/), [Resium installation](https://resium.reearth.io/installation/), [Vite HMR](https://vite.dev/guide/features.html#hot-module-replacement), and [Vite plugins](https://vite.dev/plugins/#official-plugins). Preserving that map-specific Fast Refresh loop is the primary reason to select Resium instead of hand-managing the Cesium viewer from unstructured JavaScript. In the current Dioxus stage, Resium remains a route-local React island behind an explicit bridge; ABW-69 defines how the later React frontend can absorb that island without duplicating map state.
- Dioxus CLI supplies integrated development serving and hot reload for RSX, CSS, and static assets, while Tauri's `devUrl` and `beforeDevCommand` are designed to load and start a frontend development server with hot reload/HMR: [Dioxus hot reload](https://dioxuslabs.com/learn/0.7/essentials/ui/hotreload/), [Dioxus Web](https://dioxuslabs.com/learn/0.7/guides/platforms/web/), and [Tauri build configuration](https://v2.tauri.app/reference/config/#buildconfig). The accepted development workflow composes the Dioxus and Vite servers on fixed loopback-only ports; production still consumes static, relative-base-safe assets and contains no HMR client or development URL.
- CesiumJS ships Natural Earth II local imagery, and ACORN bundles local map assets. Current browser behavior also offers opt-in live imagery/buildings and an in-memory ion token in the map widget, as recorded in the [browser README](../../../crates/acorn-web/README.md). Preserve explicit opt-in for remote requests and never embed/persist the ion token by default: [CesiumJS imagery](https://cesium.com/learn/cesiumjs-learn/cesiumjs-imagery/), [Ion reference](https://cesium.com/learn/cesiumjs/ref-doc/Ion.html), and [offline guide](https://github.com/CesiumGS/cesium/blob/main/Documentation/OfflineGuide/README.md).
- ROR Schema 2.1 records latitude and longitude under `locations[].geonames_details`, and the versioned ROR data dump is CC0. A pinned, generated location-only subset can resolve ROR identifiers without a runtime registry call, provided the build records the dump version, digest, license, generation command, and output size: [ROR data structure](https://ror.readme.io/docs/ror-data-structure) and [data dump](https://ror.readme.io/docs/data-dump).
- Rune is a pre-release, revision-pinned native GPU-rendered Rust UI framework with its own renderer, text, layout, state, animation, platform shells, and headless agent-driven rendering. Those capabilities overlap rather than complement Dioxus/Tauri and do not solve Resium's React requirement. Rune is therefore not added to this plan; its headless PNG/element-tree testing model remains a useful idea for a later bounded spike if the selected stack fails measured performance or testability gates: [Rune README](https://github.com/anomalyco/rune) and [Rune plan](https://github.com/anomalyco/rune/blob/dev/PLAN.md).
- Tauri 2 is frontend-agnostic and can embed a static HTML/CSS/JavaScript/WASM directory through `frontendDist`, so the built Dioxus Web output can be reused instead of creating a second renderer: [Tauri frontend configuration](https://v2.tauri.app/start/frontend/) and [Tauri configuration](https://v2.tauri.app/reference/config/). Its capability files constrain which windows may invoke commands, and production builds generate platform-specific bundles: [Tauri capabilities](https://v2.tauri.app/security/capabilities/) and [Tauri distribution](https://v2.tauri.app/distribute/).
- ORNL publicly identifies green as its signature color, but the public page does not publish a machine-readable ACORN token: [OLCF media assets](https://www.olcf.ornl.gov/about-olcf/media-assets/). The initial theme therefore uses `#00662C` only as a provisional ORNL-inspired accent unless an approved ORNL source confirms a production value. No ORNL logo or implied official endorsement is in scope.

- The November 11 [design review](design-review.md) inspected all eight rendered ACORN boards and the live OKF Home, About, Install and Planning Skill pages. The reference now makes skill discovery and app/skill acquisition prominent. The revised SVGs now include those routes. A follow-up live comparison also inspected loaded Portfolio, Settings in both themes, 390×844 portrait and 844×390 landscape. Full exceptional-state and interaction acceptance remains separate.
- `crates/acorn-cli/assets/skills/acorn/SKILL.md` is the existing canonical authored ACORN skill. `crates/acorn-cli/src/commands/skill/mod.rs` embeds it and extracts it to the platform cache; [CLI documentation](../../../docs/src/cli-reference/commands/skill.md) explains this behavior. The canonical skill bundle and compatibility manifest are now staged by the browser build; Browser acquisition is implemented and verified; desktop delivery and publication remain pending.
- `.gitlab-ci.yml` defines CLI release publication including Debian and AppImage links; this review did not run that pipeline or verify published binaries. Those entries do not establish publication of the proposed Tauri GUI. Desktop package identity, launch target and artifact provenance must be distinct from the CLI while remaining compatible when installed together.
- Primary distribution references inspected November 11: [WinGet submission](https://learn.microsoft.com/en-us/windows/package-manager/package/) requires a package manifest and repository submission; [Scoop manifests](https://github.com/ScoopInstaller/Scoop/wiki/App-Manifests) support versioned URLs, hashes, architecture and lifecycle fields; [Homebrew casks](https://docs.brew.sh/Cask-Cookbook) describe version, hash, URL and app artifacts. Tauri documents [Debian bundles](https://v2.tauri.app/distribute/debian/), [AppImage bundles and Linux baseline constraints](https://v2.tauri.app/distribute/appimage/), and [macOS signing/notarization](https://v2.tauri.app/distribute/sign/macos/). Publication credentials, public artifact access, signing identities, bucket/tap ownership and native release hosts remain unverified prerequisites.

# Boundaries and decisions

## In scope

- The existing `crates/acorn-web` Dioxus Web composition root targeting `wasm32-unknown-unknown`, followed by a separately gated transition of its presentation layer to official React/shadcn/ui components while retaining the ACORN Rust/WASM domain boundary.
- A new `crates/acorn-desktop` Tauri 2 shell that embeds the release output from `acorn-web`, opens the same routes in a system webview, and contains no second ACORN UI or computation implementation.
- A light/dark/system-aware OKF-inspired application shell using the repository ACORN mark and matching theme banner, grouped routes, collapsible desktop sidebar, accessible narrow-screen drawer, home callout, runtime status, and one icon-labeled entry per tool. The persistent chrome presents theme state as a real native toggle button with a visible switch track, light/dark label, and accessible pressed state; System is the default without a saved choice, saved appearance uses localStorage, and Settings can clear it.
- Reusable page-scoped dashboard tiles for Portfolio and future ASPECT/S3A data views: stable identity, accessible reordering and add/hide controls, bounded persisted layout state, and an explicit default/reset path. ASPECT/S3A data adapters and visualizations require their own source and validation contract before replacing construction pages.
- Applicable OKF Plan Browser affordances adapted to ACORN: icon-rich navigation, sidebar version and runtime summary, a Home-only Driver.js guided tour with **Try sample data** immediately to its right, an ACORN-specific Research Activity Portfolio, Settings and About routes, locally saved theme choice with a system default and temporary URL override, polite notification region, one combined **Open file or folder** action beside the retained drop-zone loader, bundled sample data, visible WebMCP status, tooltips for collapsed icon controls, and the linked Home/non-About credit “Made with ❤️ by [**jhwohlgemuth**](https://github.com/jhwohlgemuth)”. About has no tour control or made-with-heart line; its AI-use disclosure uses the unchanged linked AI Assisted honesty badge and incorporates linked Codex, GitHub Copilot, and Microsoft 365 Copilot names and marks alongside the human-review explanation. The About technology cards use the Rust, WebAssembly, Tauri, and Dioxus marks with visible names, without a second “official project marks” strip. OKF planning-domain semantics, dependency graphs, repository tokens, and planning-specific prompts do not carry over. Its Install and Skill presentation patterns do carry over, with ACORN-specific distribution and workflows.
- Manual routed workflows for the nine tool names frozen by the current adapter:
  - `acorn_assess_fair_metadata`
  - `acorn_check_readability`
  - `acorn_compare_big_o`
  - `acorn_crosswalk_metadata`
  - `acorn_diff_content`
  - `acorn_discover_persistent_identifiers`
  - `acorn_inspect_persistent_identifier`
  - `acorn_validate_metadata_standard`
  - `acorn_validate_research_activity`
- Typed Rust state and result presentation over the same portable operations used by the JavaScript bindings. UI mappings may be new; domain algorithms, validation rules, limits, and result semantics are reused.
- One generated Dioxus/WASM application module that links the `acorn-wasm` rlib and retains its `wasm-bindgen` exports. The initial browser release export inspection proves this packaging seam; a silent second copy of the ACORN WASM graph is not an accepted fallback.
- Explicit `createAcornWebMcpAdapter(...)` installation, status, invocation feedback, and disposal. Importing the application or adapter remains side-effect free until the page installs it.
- Platform effects behind one typed UI boundary: native browser file/folder selection and download in browser builds; user-mediated Tauri file/folder open, save, export, and explicitly configured host operations in desktop builds. A loaded folder becomes a deterministic tree of supported text and image files, automatically saved in IndexedDB (or localStorage fallback) until explicit deletion. Selecting a text leaf supplies that file to a manual tool without running it; selecting an image opens a preview. The desktop backend traverses only the root returned by its native folder dialog inside a bounded Rust command, so the webview receives sanitized relative paths and content but never a reusable filesystem capability, absolute path, persisted directory grant, or ambient home-directory access.
- Structured results before optional raw JSON: ordered diagnostics, FAIR profiles/findings, readability checks, conversion warnings, unified diff or JSON Patch, and normalized identifier states.
- A `/portfolio` route that derives a deterministic view of the Research Activity Data in the current or automatically restored workspace: Activities, Organizations, and Contributors metric tiles; Top topics bars; Statuses and unique Identifiers donuts; text and status/type filters; sortable activity catalog; quick-preview details; and visible saved-data deletion and failure status. The visual summary never becomes the sole representation and invents no new domain state. User-managed tile layout preferences do not change the underlying activity data.
- Portfolio catalog behavior that lets users explore a research index of loaded projects/activities, with searchable and filterable records, useful catalog summaries, and record-to-organization detail navigation. Use the accessible information hierarchy and interaction flow of the ORNL Research Index Catalog, while honoring its terms, linking it as inspiration, and keeping ACORN-specific loaded-data boundaries.
- Automatic IndexedDB persistence for loaded project/activity data, associated images, and the selected workspace state across reloads until **Delete all data**. Keep schema/version handling, quota/error feedback, bounded intake size, credential exclusion, and a visible deletion control. Preserve the prior saved snapshot after a failed replacement save.
- Optional GitHub and GitLab personal access token entry for repository loading, with provider-specific scopes kept minimal, explicit user consent, masked fields, validation/error feedback, and save/delete controls. Browser saves are restricted to provider/host-scoped sessionStorage so they survive a same-tab reload but end with the tab session; PATs never enter localStorage, URLs, logs, history, errors, or redirects. Desktop host operations use a separate protected, user-controlled credential store after ABW-48; a token reaches only its selected provider request, never a generic tool or agent context.
- A `/geospatial` route that extracts ROR identifiers from loaded Research Activity Data, resolves them against a lazy-loaded, versioned ROR 2.1 location subset, and plots deduplicated organizations and associated projects on the Cesium globe. Dioxus owns route state, filters, selection details, the accessible organization/project table, empty/error/WebGL-unavailable states, and all ACORN data handling; a route-local React/Resium island owns only the Cesium viewer and marker/model lifecycle. During development, that island is served by Vite with React Fast Refresh while the surrounding Dioxus application retains its own hot-reload loop; release builds replace both development clients with one static asset graph.
- A route-local CZML drop zone on the Cesium globe, with an equivalent file picker, accepts one bounded, self-contained local CZML file as a removable visualization overlay. It does not add CZML to the RAD workspace or request referenced remote assets.
- A semantic DOM, keyboard navigation, visible focus, route-title/focus management, restrained live regions, reduced motion, 200% zoom, and desktop/phone portrait/phone landscape acceptance.
- An ORNL-inspired green accent system with accessible solid, subtle, hover, selected, and focus tokens. The production documentation must distinguish an approved brand value from a provisional inspired value.

## Out of scope

- Reimplementing ACORN rules, codecs, crosswalks, identifier logic, FAIR checks, readability, or diff behavior in UI code.
- Replacing `webmcp.js`, its contract tests, the existing native smoke, or the independent WebMCP evaluation plan.
- Unprompted filesystem access, traversal outside an explicitly selected root, symlink following, automatic directory watching or daemon installation, arbitrary shell/process execution, direct webview host APIs, unattended inference, a required server for ordinary tools, or remote persistence. Desktop-only PDF/PPTX export, diagnostics, selected repository/model work, daemon controls, and configured agent/protocol connections are explicit opt-in phases below.
- A TypeScript/React application shell in the current Dioxus release, server-side rendering, a separate desktop UI, a Freya or Rune production renderer, or a generic dynamic-form framework. The bounded Resium map island is the only React-owned surface today; an explicit later migration to official React/shadcn/ui is planned below.
- Automatic ROR API calls, user tracking, or making the WebGL globe the only way to inspect organization/project locations. Cesium ion credentials and remote imagery/terrain retain their separate explicit opt-in controls.
- In-app auto-update, background startup, tray integration, global shortcuts, deep links, remote content, mobile Tauri targets, Microsoft Store/App Store publication, and admission to the Debian archive. Production signing/notarization and the five requested distribution channels are in scope; credentials and authorized release hosts are external prerequisites. Unsigned local bundles are development evidence only. Package-manager updates do not require an updater plugin.
- Automatic clipboard writes, automatic downloads, tool execution on page load, telemetry, or unconsented ACORN-originated network requests.
- Copying the OKF Plan Browser application wholesale, its planning content, or its product name. Its public source may be consulted for the bounded token lifecycle and Portfolio interaction patterns, while ACORN retains its Rust/Dioxus shell, domain model, and styling ownership.
- Using an ORNL logo, DOE mark, trademarked asset, or claim of official branding without an approved repository asset and authorization.

## Product and architecture decisions

1. **Use Dioxus Web and the DOM for the current release.** The product requires native inputs, semantic navigation, browser file controls, text-heavy results, and screen-reader evidence. A later React/shadcn migration must keep those contracts rather than introduce a second simultaneous product frontend.
2. **Keep one UI composition root.** `acorn-web` owns routes, presentation state, and a typed platform-effect interface; portable ACORN crates own computation; `acorn-wasm` owns JavaScript DTO conversion and WebMCP bindings. `acorn-desktop` embeds the compiled frontend and implements only the native side of approved effects. Browser, webview, and Tauri types do not cross into portable crates.
3. **Prove one WASM payload before page work.** Link the existing `acorn-wasm` rlib into the Dioxus module and verify the generated JavaScript exports all ten bindings. If a future build cannot preserve those exports, a bounded repair phase must decide the packaging change; do not ship two unmeasured copies.
4. **Manual controls are the baseline.** WebMCP status is `initializing`, `installed`, `unsupported`, `failed`, or `disposed`; unsupported WebMCP never disables the manual tools.
5. **Use structured Rust presentation state.** Distinguish idle, running, valid/success, invalid input, bounded rejection, operation failure, and unsupported capability. Invalid metadata is not an application crash.
6. **Retain loaded workspaces until deletion.** Save loaded data and workspace selection automatically to IndexedDB with a localStorage fallback, display stored size, quota estimates and save failures, bound intake data, handle legacy snapshot migration and quota failures, and offer **Delete all data**. Repository suggestions already use localStorage. Newly saved browser PATs use a separate provider/host-scoped sessionStorage record only after explicit save action, are masked in the UI, and have visible deletion controls; legacy project-bound tab entries stay narrow until replaced. They never enter persisted workspace records.
7. **Use a provisional green honestly.** Start with `#00662C` as `--ornl-green` only when the UI and documentation call it ORNL-inspired. Replace or confirm it from an approved brand source before claiming official ORNL branding. Derive accessible light/dark variants rather than using the base green for every foreground.
8. **Do not treat blue or purple as the primary accent.** Informational states may use a distinct accessible color, but actions, active navigation, focus treatment, and brand highlights use the green token family.
9. **Carry over applicable OKF chrome deliberately.** Reuse the interaction ideas—collapse/drawer, icon labels and tooltips, tour, theme choices, version, Settings/About, notifications, local open/drop/sample entry points, runtime status, and made-with-heart credit. Shape Portfolio catalog behavior after the linked ORNL research index and OKF Plan Browser reference, and support explicitly authenticated GitHub/GitLab loads within the bounded repository loader.
10. **Keep the desktop authority narrow and visible.** The main Tauri window loads bundled assets and uses an explicit Content Security Policy. ABW-12/17 first add only open-text, open-folder, and save-text commands; later desktop phases add separately allowlisted commands for native exports, host operations, daemon control, and agent connections. Every effect has typed inputs, explicit user action, bounded output, and a named native owner. The webview receives no generic filesystem, shell, process, updater, persisted-scope, or remote-URL capability. HTML file drops remain content-only; do not enable path-wide scope as a shortcut.
11. **Do not emulate WebMCP with privileged IPC.** The desktop app reports the actual `document.modelContext` result from its system webview. Manual tools remain the baseline when it is unsupported. Tauri commands never masquerade as WebMCP tools, and WebMCP invocations never inherit native file authority. Outbound ACP/MCP/inference sessions are separate, explicitly configured desktop actions; the assisted RAD plan owns its own consented conversational experience, which the workspace presents through the Oakley corner launcher and a CopilotKit chat island (ACK-03/03B). The owner-authorized ABW-54 slice exposes grounded ACP and endpoint metadata chat through Oakley; the ACK reviewed-edit flow remains separate.
12. **Make the chrome theme control a toggle.** The header uses one native button with `aria-pressed` to express explicit dark/light state and a visible switch track plus label. It initializes from the system preference when no saved choice exists; activating it selects the opposite explicit theme and saves that choice in localStorage. Settings can return to System or clear saved settings. A URL light/dark override is temporary and does not change the saved preference.
13. **Use Driver.js for the tour.** Bundle pinned Driver.js 1.10.2 JavaScript, CSS, license, and provenance with the static application; do not load it from a CDN. A thin application adapter owns stable target IDs, ordered steps, progress, keyboard controls, close/done handling, focus return, teardown, theme tokens, and reduced-motion behavior. Driver.js never owns routes, product state, analytics, or persistence.
14. **Treat a folder as bounded supplied content.** Browser and desktop folder pickers may recursively enumerate only the selected root. Keep at most 500 supported regular files, 20 relative-path segments, 256 KiB per loaded file, and 16 MiB total decoded UTF-8 content; accept `.json`, `.yaml`, `.yml`, `.md`, and `.txt`; sort normalized relative paths lexicographically; never follow symlinks; and report skipped, rejected, and truncated entries. Operation-specific bounds still apply when a leaf is sent to a tool.
15. **Isolate Resium as a hot-reloadable map island.** The primary reason for Resium is a productive geospatial development loop: a small Vite-built React module mounts only inside the `/geospatial` viewer host and receives React Fast Refresh/HMR without rebuilding the Dioxus WASM application for compatible TSX or map-style edits. Dioxus passes an immutable, bounded marker DTO and receives selection/camera/error events through one versioned JavaScript bridge. The island does not parse RAD, resolve ROR, own application navigation, duplicate theme state, call ACORN operations, register WebMCP tools, or import Tauri APIs. Rust, bridge-schema, package, and Vite-configuration changes may trigger their normal rebuild or full reload; the plan does not claim that every edit preserves state.
16. **Keep geospatial resolution local and inspectable.** Generate a minimal ROR-id/display-name/latitude/longitude/country index from a pinned Schema 2.1 data dump, record its digest and CC0 provenance, and lazy-load it only on `/geospatial`. Deduplicate by normalized ROR ID, preserve every source reference count, report unresolved and locationless identifiers, and provide the same ordered organization table when WebGL is unavailable. Cesium starts with its bundled Natural Earth II TMS imagery and without ion, geocoder, remote imagery, or terrain.
17. **Do not add Rune to the first-release stack.** Rune's renderer, layout, state, and platform shells compete with Dioxus/Tauri rather than supplying missing components. Reconsider it only in a separate time-boxed spike with explicit parity, accessibility, Web/desktop, Resium integration, binary-size, and headless-test gates after a measured failure of the selected architecture; borrowing its headless-testing concepts does not require a dependency.
18. **Assess organization models before runtime adoption.** The user-authorized [model asset library](../../../crates/acorn-web/assets/models/README.md) provides original managed GLBs independently of map acceptance. ABW-37 assesses provenance/license, Cesium compatibility, placement metadata, packaging size, scene rendering cost and 2.5D camera/selection against ABW-18 measurements. Recommend a go/no-go and marker/footprint fallback; production bundling, runtime fetching and live-globe integration require a supported assessment and a separately bounded implementation phase.
19. **Use a fixed native companion contract.** ABW-45 inventories the CLI/service host surface and packages a version-matched `acorn` companion for allowlisted operations that still live in `acorn-lib`. The desktop backend owns typed requests and result limits; `acorn-host` owns fixed executable invocation and cancellation. No user-supplied command, executable path, argument vector, or ambient directory crosses IPC. A missing typed result contract is an extraction task in the owning crate, not permission for the webview to run the CLI. The desktop bundle verifies companion version and digest at startup and remains usable for browser-equivalent tools when a host capability is unavailable.
20. **Give dashboard tiles stable, portable state.** `DashboardTile` and `DonutTile` are rendering primitives. The versioned, page-scoped tile registry and user layout preferences store no chart data or credentials. Default tiles remain visible without a saved preference; keyboard and pointer controls produce the same order; hiding a tile never removes its source data. ASPECT/S3A can adopt the same contract only after their data sources are specified.
21. **Transition the shared frontend to official React/shadcn/ui after a measured boundary freeze.** The current [shadcn-style Dioxus plan](../../migrations/acorn-web-shadcn-components.md) covers an interim Rust component approach and the existing React map island; it does not implement the requested eventual full React transition. ABW-69 freezes the handoff contract and opens a separately phased React migration before implementation. That migration must carry routes, loaded workspace, tile preferences, native Tauri effects, WebMCP, accessibility, styling, and the one-product browser/desktop build without duplicating domain rules or running both main UI frameworks indefinitely.

## Crate-boundary contract

| Package | Role in this plan | Forbidden ownership |
|---|---|---|
| `acorn-core`, `acorn-schema`, `acorn-analysis`, `acorn-diff`, `acorn-service` | Existing portable values, codecs, operations, findings, and orchestration consumed directly by first-party interfaces | DOM, Tauri, filesystem, WebMCP registration, presentation state, or duplicated UI-specific result models |
| `acorn-wasm` | Reusable `wasm-bindgen` ABI, JavaScript DTO conversion, and the existing ten-tool WebMCP adapter | Dioxus routes/components, CSS, Tauri commands, native host effects, or a dependency on `acorn-web` |
| `acorn-web` | Static Dioxus interface composition root: routes, components, presentation state, accessibility, ephemeral DOM effects, and the narrow bridge to a route-local Resium map island | Portable domain policy, duplicate JS DTO/adapter logic, a React application shell, ACORN logic inside the map island, native filesystem/process dependencies, `acorn-host`, or `acorn-lib` |
| `acorn-host` | Native filesystem owner for selected paths and, after ABW-45, fixed allowlisted companion execution with cancellation and resource limits | Tauri window/dialog types, Dioxus state, product routing, or WebMCP policy |
| `acorn-desktop` | Tauri composition root that embeds `acorn-web`, authorizes typed IPC, selects native files/destinations, checks companion provenance, and delegates filesystem/process effects to `acorn-host` | Reimplemented ACORN operations, direct `std::fs` or generic process policy, a second UI tree, reusable path authority, or privileged WebMCP bridging |
| `acorn-cli`, `acorn-daemon`, `acorn-server` | Existing host operation, daemon lifecycle, and typed service-client contracts consumed through narrowly packaged native adapters | Desktop-only forks of command behavior or a browser dependency on native crates |
| `acorn-lib` | No direct role in the new browser or desktop dependency graphs; existing CLI companion may continue to depend on it | Compatibility re-exports or direct desktop host shortcuts that conceal the narrow owning crates |

`acorn-web` is a new interface root, not a replacement browser-adapter owner. Its DOM effects are presentation mechanics over user-supplied in-memory values; reusable JavaScript ABI and WebMCP behavior remain in `acorn-wasm`. If a required operation is absent from the portable owners, the implementing phase stops and opens a bounded extraction/repair phase under the crate-boundary architecture instead of adding the operation to either UI crate.

## Desktop host capability inventory

ABW-45 freezes one versioned, testable matrix against `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, the 72-row native parity fixture, and the daemon/agent plans. These rows are the minimum desktop scope; new host-only CLI capabilities require a matrix decision and a bounded implementation phase before ABW-56 can pass. The check matrix enumerates every `CheckCategory` (Schema, Link, Prose, Quality, Compute, FAIR, Readability, Crosswalk) per supported standard, including execution, `--skip`, unsupported states, and host prerequisites. A command-line flag does not require a separate GUI control when a typed workflow carries the same user intent and result. Browser-only delivery remains limited to the existing portable operations.

| Host capability family | Desktop phase | Required result |
|---|---|---|
| Selected local content, folders, and save | ABW-12/17 | Bounded dialogs and normalized content without reusable path authority |
| PDF export and report rendering | ABW-46 | Existing ACORN PDF output from an explicit selected source/destination, with Chromium availability shown honestly |
| PowerPoint and remaining export/report formats | ABW-47 | Existing PPTX and applicable structured/DOCX/BagIt outputs with format-specific validation |
| Local diagnostics and checks | ABW-49 | Full CLI check-category coverage, including Link and actual skip behavior, plus read-only doctor output with bounded results and no automatic fix |
| Local creation and mutation | ABW-50 | Create, format, link, SWHID and reviewed check fixes with source freshness and preview before write |
| Repository, gather, import, and intake | ABW-51 | Consent-bound network/source selection, bounded download and clear offline/unavailable states |
| Model assets and native prerequisites | ABW-52 | Explicit model, Needle, Chromium and Vale acquisition plus import/sync, verified assets, quotas and cleanup |
| `acornd` lifecycle and job control | ABW-53 | Local status/history/run/pause/resume/reload plus supported install/start/stop/uninstall after ACD ownership lands |
| Configured ACP, MCP, and endpoint inference | ABW-54/75 | Explicit outbound connection/session controls, bounded turns/results, cancellation, no implicit tool or filesystem authority |
| Inbound ACORN protocol servers | ABW-55 | Explicit start/stop/status for supported `serve` modes without unsolicited listening or public bind |
| Constrained and trusted Rhai extensions | ABW-57 | Explicit static check, manifest/hook validation, bounded script execution, and separately consented trusted automation |
| Native integration provisioning | ABW-58 | Reviewed `create mcp/runner/bot/secret` output with deployment and clipboard effects disclosed before execution |
| Report publication | ABW-59 | Preview and explicitly publish bounded report artifacts to a named authorized GitLab target |
| Native credentials and configuration | ABW-48 | Protected user-controlled secrets, scoped provider/endpoint use, redaction and deletion |
| Terminal-only TUI | ABW-45/56 | Record that the shared Dioxus UI is the desktop interaction equivalent; no nested terminal emulator or hidden command invocation |
| Complete host matrix and native bundles | ABW-56 then ABW-13/14/15 | Every row implemented or explicitly unavailable for a verified platform prerequisite; no silent omission |

# Routes and first-release behavior

| Route | Manual workflow | Required presentation |
|---|---|---|
| `/` and `/home` | Choose the Portfolio, a review or analysis tool, local file/folder, remote repository, or bundled sample | ACORN artwork, tour and one-click sample actions, skill/install entry points, content loader, session file tree, theme control, WebMCP status, and runtime feedback |
| `/portfolio` | Explore and filter loaded validated Research Activity Data | Project/activity catalog with list/cards and quick-preview drawer; Activities, Organizations, and Contributors metric tiles; Top topics bars; Statuses and unique Identifiers donuts; shared gap token; filter/sort/search controls and semantic activity table. Tile order and visibility are saved per page with labeled controls and Reset layout. |
| `/review` | Validate metadata, assess FAIR, and analyze readability in one tabbed workspace | Metadata, FAIR, and Readability tabs; format/standard then check-skip and vocabulary controls; `#fair` and `#readability` deep links. `/metadata`, `/research-activity`, and `/metadata-standard` remain legacy entry routes. |
| `/crosswalk` | Run a supported typed crosswalk | Converted content, output format, mandatory loss warnings, copy/download |
| `/fair` and `/readability` | Open the corresponding Review tab directly | FAIR findings/proportion bars and readability metric/target results retain their individual deep routes as well as Review hash links |
| `/big-o` | Compare two Big-O expressions with explicit symbol assumptions | Normalized expressions, assumptions, left/right/equivalent/incomparable/undetermined dominance, structured invalid-input feedback, and optional raw result; 256 UTF-8 bytes per expression/assumption name and at most 64 assumptions |
| `/diff` | Compare before/after content | Unified or RFC 6902 result, before/after diagram and mode-appropriate change counts, changed state, copy/download |
| `/discover` | Discover identifiers in text | Ordered normalized identifiers, count, truncation |
| `/inspect` | Inspect one identifier and optional kind | Valid, invalid, or ambiguous state and deterministic candidates |
| `/geospatial` | Map organizations and projects referenced by loaded Research Activity Data | Resium/CesiumJS globe, project-aware deduplicated locations, unresolved/locationless summary, selected-organization/project details, synchronized accessible table, WebGL fallback, and ROR dataset version/provenance; optional organization models only after feasibility gate |
| `/aspect` | Open the future ASPECT data view | ASPECT title and an Under construction message; no visualization or data import yet |
| `/s3a` | Open the future S3A data view | S3A title and an Under construction message; no visualization or data import yet |
| `/install` | Acquire or update the desktop app and matching skill | OKF-style app/skill entry cards, five-channel platform table, exact supported architectures, versioned artifact links/checksums, explicit publication status, upgrade/removal instructions, and a link to `/skill` |
| `/skill` | Read, copy or download the release-matched ACORN skill | Canonical source link, app/skill version and digest, workflow guide, raw definition, complete folder download, compatibility and manual install/update/removal instructions; works offline from bundled content |
| `/settings` | Configure appearance, saved workspace data, and repository credentials | Dark, light, and system choices; current version/runtime; automatic bounded workspace save/restore status and **Delete all data**; masked GitHub/GitLab token save/delete controls with provider, host, scope, and tab-only disclosure |
| `/about` | Explain boundaries, authorship, AI use, and implementation technology | Narrow OKF-inspired content column with source card and no tour control, project narrative, local-first and delivery-target cards, three-column technology grid with labeled marks and no duplicate mark strip, version/runtime and WebMCP boundaries, bordered AI-use disclosure with the linked AI Assisted badge plus linked agent names and marks, and no made-with-heart footer |

# Dependencies and coordination

- [Frontend build quality](../../testing/frontend-build-quality.md) owns CSS/JS/TS analysis and verified minification for the shared frontend. Its FBQ-01–06 phases serialize overlapping assets, adapter staging and Make/CI files with ABW-18/35; ABW retains product/performance acceptance. ABW-11 must consume the accepted build contract when embedding the frontend, without creating a separate lint/minification pipeline.

- The [crate-boundary architecture](../../refactors/crate-boundary-architecture.md) is an upstream coordination dependency, and this plan is its concrete atomic browser/desktop consumer. That record remains authoritative for ownership direction; this plan owns the bounded implementation phases. The [portability coordination record](../../refactors/portability/index.md) supplies the existing WASM/feature gates records the accepted single-payload `acorn-web` composition.
- ABW-20 is accepted with six rendered exceptional-state previews and a dated 1440×900 live comparison; the shared shell, Install/Skill pages and nine-tool inventory are already reflected in the revised SVGs. The browser composition is accepted; exceptional-state design does not block local review. Future manifest/lockfile edits still require exclusive ownership.
- The branded shell and Home/chrome contract and the metadata, analysis, identifier, Big-O, browser-effect, and folder capability matrices are accepted. Shared UI and asset changes still serialize with other frontend owners.
- ABW-39 provides the independent credential boundary, ABW-41 accepts scoped GitHub loading, and ABW-38 supplied the separate full workspace snapshot. ABW-42/43 index projection and catalog navigation are accepted. ABW-40 private GitLab loading and CORS were accepted on the authorized private NSSD project and hosted HTTPS origin on November 16. ABW-60–62 bounded image intake and presentation were accepted with local and mocked private-provider browser checks on November 17. ABW-19 now owns initial single-bucket catalog acceptance and the hosted recheck of the new build; ABW-63 adds multi-bucket state/persistence, ABW-64 adds the load and catalog controls, and ABW-65 accepts the integrated browser behavior.
- ABW-44 follows ABW-65 to project all retained buckets onto the existing organization map. ABW-18 follows ABW-44 for maximum project/marker resource and performance acceptance. ABW-72 then adds bounded local CZML intake to that measured map; it owns the same map-island files exclusively and feeds ABW-08 browser acceptance. ABW-37 follows ABW-18 and is assessment-only; it does not block marker-based geospatial acceptance.
- Stable dashboard tile IDs, a separate saved-layout schema, accessible reordering, and available-tile visibility/reset controls are implemented. The construction-only ASPECT/S3A routes can later supply their own tile catalogs without inheriting Portfolio preferences. ABW-69 records the subsequent full React/shadcn/ui migration boundary after browser and Tauri embedding contracts stabilize; the actual conversion belongs to its separately phased migration plan, not to the interim Dioxus component plan.
- WebMCP workspace integration is accepted with the unchanged adapter and a separate built-browser fake-context smoke. ABW-08 retains the native supported-Chrome row when that capability becomes available; the current local Chrome probe was unsupported.
- ABW-08 requires the complete manual and geospatial functional route matrix, including the map island's static assets, CZML drop/picker overlay, WebGL fallback, and organization table data. ABW-09 owns table accessibility acceptance. Live WebMCP registration requires a supported Chrome build and flag/configuration; missing support blocks only that matrix row, not manual browser acceptance.
- ABW-11 follows ABW-18 as well as the frozen browser build seam and shell, then claims the workspace manifest/lockfile alone to add the Tauri shell and connect `cargo tauri dev` to the accepted coordinated hot-reload workflow. ABW-12 follows the accepted browser effects, serializes the `acorn-host` filesystem leaf, and adds bounded native single-file open/save commands without a general filesystem permission or direct filesystem implementation in `acorn-desktop`. ABW-17 then adds one selected-folder command against the ABW-16 tree contract and the same `acorn-host` ownership boundary.
- ABW-45 follows ABW-17 and freezes the complete desktop host matrix and version-matched fixed companion contract. ABW-46/47 own PDF then PowerPoint/other export flows; ABW-48 owns protected credentials; ABW-49/50 own local diagnostics and reviewed local mutation; ABW-51/52 own repository, model and native-prerequisite operations. Their shared host command, Tauri capability, and Dioxus host-view files serialize. ABW-53 consumes the accepted ACD Linux/macOS service-manager contracts; deferred ABW-76 consumes ACDW-13/26 without implementing the daemon again. ABW-54 consumes the landed configured MCP/ACP/endpoint adapters; ABW-55 adds separately consented inbound server control. ABW-57/58/59 cover trusted extensions, native integration provisioning and report publication. The [assisted RAD plan](../assisted-rad-workspace.md) retains the distinct conversational review experience and does not substitute for host transport acceptance. ABW-56 checks every matrix row and packaged companion before native OS acceptance.
- ABW-14/15 validate macOS/Linux after ABW-56 and ABW-08. Windows ABW-13 is owner-deferred with ABW-24/28/29/76/77; it is not a prerequisite for macOS/Linux acceptance or publication.
- The canonical skill bundle is accepted against the browser composition; ABW-22 exposes it after the shared chrome and browser/native file effects exist. ABW-23 freezes release identities and manifests after ABW-45 has specified the companion and the accepted skill bundle; ABW-31 consumes that contract for Install UI before ABW-08. ABW-24/25 produce signed Windows/macOS releases after their native acceptance; ABW-26/27 publish separate Debian/AppImage artifacts after Linux acceptance. ABW-28/29 consume the Windows release for WinGet/Scoop; ABW-30 consumes the notarized macOS release for Homebrew cask. Missing hosts, signing, public URLs or channel ownership block only the dependent publication phases.
- ABW-09 follows browser/macOS/Linux behavior, skill lifecycle and their publication phases; it owns their accessibility, documentation and broad gates. Windows accessibility is deferred ABW-77; ABW-78 owns final retirement after both tracks close.
- ABW-09 also waits for ABW-69 to preserve the separately scoped React/shadcn migration handoff; ABW-78 owns eventual umbrella retirement. Configurable dashboard behavior is accepted. The [interim shadcn-style Dioxus plan](../../migrations/acorn-web-shadcn-components.md) must be re-evaluated at ABW-69 so the same controls are not migrated twice without value.
- The pinned Dioxus CLI and `acorn-web` dependency now both use 0.7.10. A fresh development page mounts one routed workspace and one script instance without page errors. The November 19 local smoke accepted map TSX/CSS and Dioxus RSX/CSS/static updates, session retention, and watcher teardown; the browser README retains the evidence.
- The November 21 local cross-engine effects smoke passed in Firefox 159 and Playwright WebKit 27.2 for local JSON, nested folder partial acceptance and keyboard inspection, preserved state after picker cancellation, copy success/denial, JSON download bytes/name/MIME and object-URL cleanup, and no external requests. Firefox's native chooser automation intermittently cancelled before file injection, so its successful processing and cancellation paths used deterministic input injection; native Firefox chooser behavior remains unverified. The November 25 ABW-06/16 evidence above supersedes the remaining effect and maximum-session rows.
- The November 21 review repair added a dashboard script-ready handshake and disabled tile edits until saved preferences restore; Settings now reports rejected preference removal. Root and `/acorn/` Pages smokes passed delayed-script and storage-failure checks, and Firefox/WebKit effects smokes passed under both base paths. The browser README retains the durable behavior and test commands.
- The [WebMCP and MCP interoperability plan](../../testing/webmcp-evaluations.md) remains authoritative for external evaluator, model-selection, MCP Inspector/conformance, public MCP control, and required-CI decisions. This plan owns the product page and manual parity.
- Big-O symbolic boundary, browser presentation, and unchanged-adapter workspace acceptance passed on November 25.

# Validation strategy

## Focused Rust and package checks

```text
cargo test -p acorn-web
cargo check -p acorn-web --target wasm32-unknown-unknown
cargo check -p acorn-wasm --target wasm32-unknown-unknown
cargo test -p acorn-host --features fs
cargo test -p acorn-host --features process
cargo test -p acorn-desktop
cargo test -p acorn-daemon
cargo test -p acorn-server
cargo check -p acorn-desktop
(from crates/acorn-desktop) cargo tauri build --no-bundle
(from crates/acorn-web/geospatial) npm ci && npm test && npm run build
make test-webmcp
make test-webmcp-package
make build-wasm
```

The Dioxus production build must record generated JavaScript/WASM sizes and prove that the nine `wasm-bindgen` exports and routed application share one payload. Generated output stays under `target/`.

The Tauri build must consume that exact release asset directory through `frontendDist`; it must not fetch a remote page or stage another UI. `cargo tauri build` runs on each native desktop host because platform bundles are host-specific. Generated binaries, installers, and Tauri schemas stay under ignored build output.

## Development feedback loop

- `make web-dev` starts `dx serve` for the Dioxus application and `npm run dev` for the route-local geospatial island together on documented, fixed loopback-only ports. Startup fails clearly if either server fails; interruption tears both down without leaving a watcher behind.
- Development-only island resolution loads the Vite entry from its local server so TSX and map-style edits use React Fast Refresh/HMR without a Dioxus/WASM rebuild. Dioxus RSX, CSS, and static assets keep the framework's own hot-reload behavior. Changes outside those supported boundaries may rebuild or reload normally.
- `cargo tauri dev` uses `beforeDevCommand` to start the same composite frontend workflow and points `devUrl` at the Dioxus development server, so the system webview observes both Dioxus reloads and Resium Fast Refresh. It does not use `frontendDist` until a production build.
- Release builds fail acceptance if generated HTML, JavaScript, configuration, or the Tauri bundle contains a localhost development URL, Vite HMR client, React Refresh preamble, or development-only cross-origin/CSP allowance.

## Browser matrix

- Desktop at 1440×900.
- Phone portrait at 390×844.
- Phone landscape at 844×390; do not apply desktop sidebar behavior merely because the width exceeds a small-phone breakpoint.
- Chrome, Firefox, and Safari/WebKit for manual tools when available. WebMCP registration is a separate supported-Chrome row, not a universal-browser expectation.
- Keyboard-only route, drawer, form, result, disclosure, copy, and download flows.
- Visible focus, skip link, route heading focus, Escape/return focus for the drawer and guided tour, 200% zoom, reduced motion, status announcements, icon tooltips, and no color-only validity or active state.
- Dark, light, and system theme states; collapsed desktop sidebar; narrow-screen drawer; version/runtime display; tour steps; local open/drop/sample entry points; notification lifecycle; Settings/About routes; and made-with-heart footer.
- Geospatial route with representative duplicate, invalid, unresolved, and locationless ROR values; marker/table selection parity; bundled Natural Earth II imagery; no-ion/offline mode; WebGL-unavailable fallback; theme and resize changes; lazy loading; and no external map, registry, terrain, imagery, geocoder, or telemetry request.
- CZML drop and keyboard-accessible picker with a local static and time-varying fixture, visible filename/count/status and clear action, rejected malformed/oversized/external-resource content, replacement and route cleanup, preserved RAD markers/table, and no network request caused by the file.
- Development smoke proves Dioxus RSX/CSS/asset hot reload and Vite React Fast Refresh for representative geospatial TSX and map-style edits without manually rebuilding the full application; expected full-reload boundaries are documented rather than disguised as HMR failures.
- Valid, invalid, empty, oversized, operation-error, and unsupported-capability states for each applicable tool.
- Browser console free of application errors; no ACORN operation request observed on the network panel.

Static, unit, or headless checks do not count as live desktop/portrait/landscape or screen-reader evidence. Record unavailable browsers or assistive technologies as unverified rather than passing them by inference.

ABW-09 owns final browser/macOS/Linux accessibility testing; deferred ABW-77 owns Windows accessibility after the route, geospatial, and bundle phases land. Earlier phases retain functional and safety validation; their keyboard, semantic, zoom, contrast, reduced-motion, focus, and screen-reader acceptance rows belong to ABW-09 or ABW-77 for Windows. Preserve any observations made earlier as preliminary evidence without marking the final accessibility matrix passed.

## Desktop matrix

Windows rows below belong to deferred ABW-13/76/77. They do not gate macOS/Linux or shared-contract acceptance.

- Windows 11 native WebView2, macOS native WebKit, and a supported Linux WebKitGTK host; record OS, architecture, webview version, bundle type, and exact unsigned artifact path for every observed row.
- Launch from `cargo tauri dev` and from the locally built bundle with networking unavailable; both must show the same routes, ACORN assets, theme states, keyboard behavior, and bounded operation results as the browser build.
- Under `cargo tauri dev`, representative Dioxus and geospatial-island edits reach the existing webview through their respective hot-reload channels. The production bundle launches without either development server and contains no development client or loopback dependency.
- Native open and save dialogs cover success, cancel, invalid extension, invalid UTF-8, oversized input, safe suggested filename, write failure, and preservation of current editor/result state.
- Capability inspection proves the bundled main window only loads local assets and cannot invoke generic filesystem, shell, process, updater, or remote-content APIs. Each custom command is enumerated in the frozen matrix, bound to the main window, and rejects forged paths/identities; the folder result exposes only normalized relative paths beneath the dialog-selected root.
- PDF, PowerPoint, structured/DOCX/BagIt export and report flows use an explicit selected source and destination, retain CLI-equivalent bytes or documented format semantics, and show missing Chromium, template, companion or platform prerequisites instead of silently dropping a format.
- Local checks, doctor, creation/format/link/SWHID, repository/gather/import/intake, and model setup each have a visible start, cancel or unsupported state and a bounded outcome. Mutations show a preview and require confirmation; remote calls show provider, host, scope and data before consent.
- `acornd` shows authenticated local health/status/history and supported job/lifecycle controls only after its CLI and OS service-manager contracts land. ACP/MCP/endpoint sessions and inbound ACORN servers are separately opt-in, bounded, cancellable, redacted and offline-aware; neither receives selected files or native effects by default.
- Installed bundles verify the pinned companion and skill versions/digests, work for portable manual tools offline, and never require an existing system `acorn` on PATH. Platform-specific protected-store and service prerequisites are recorded as unverified until exercised on their native host.
- WebMCP status reflects the embedded webview's real support. Unsupported is an accepted desktop state; no native IPC shim or elevated tool registration is present.
- Platform-specific packaging checks run on their native hosts. Unsigned local acceptance does not satisfy publication. Production releases need the channel-specific signing/notarization, immutable public downloads, manifest validation and installed-app evidence defined below.

# Acceptance criteria

- ABW-20 closes the [design-review findings](design-review.md): all route previews match the live OKF shell/layout at equal viewports with documented ACORN adaptations, Install and Skill are included, and remaining exceptional-state behavior is accepted before full release.
- The canonical ACORN skill is bundled from the same release revision into CLI, browser and desktop artifacts. Build checks prove byte/hash and version compatibility; install, upgrade, rollback and removal follow the lifecycle contract below without silently changing user-managed agent folders.
- The desktop GUI is published and installable through WinGet, Scoop, a Debian `.deb`, an AppImage, and a Homebrew cask. Each channel records public artifact/manifest URLs, exact version/architecture/checksums and native install/launch/update/removal evidence. A local bundle, pending upstream PR, or inaccessible URL does not satisfy publication.

- `crates/acorn-web` is the documented Rust/Dioxus composition root and compiles for `wasm32-unknown-unknown` without native ACORN host dependencies; `crates/acorn-desktop` embeds that exact static build in Tauri 2 without duplicating routes, components, or domain logic.
- Portfolio tiles have stable IDs, a page-scoped, versioned order/visibility preference, keyboard/pointer controls to move/add/hide/reset available tiles, and a default layout that survives absent or corrupt preferences. ASPECT/S3A remain honest construction pages until their own data contracts land. ABW-69 must preserve a separately phased official React/shadcn/ui transition plan with measured route, state, operation, desktop-effect, accessibility, and bundle parity; an interim Dioxus component is not represented as official React shadcn/ui.
- Desktop acceptance requires the ABW-45 capability matrix to account for every host-only CLI/service family with an implemented typed path, a documented shared-UI equivalent, or an explicit, evidenced platform prerequisite. Every CLI check category, including Link, must be reachable through the desktop check workflow when supported for the selected standard; skipped categories must not execute, and unsupported or unavailable categories must show their reason. ABW-56 proves category-level check parity, export, diagnostics, local mutations, repository/model and native-prerequisite work, daemon control, agent communication, inbound service lifecycle, trusted extensions, integration provisioning and report publication with negative permission/secret tests before ABW-13/14/15 native bundle acceptance; an omitted family is not complete.
- `cargo tree` and target checks prove `acorn-web` has no `acorn-host` or `acorn-lib` edge, `acorn-wasm` has no UI or native-host edge, and `acorn-desktop` delegates selected-path filesystem work to the narrowly enabled `acorn-host/fs` capability rather than owning direct filesystem policy.
- The application uses an OKF-inspired light/dark/system shell, grouped collapsible icon-rich sidebar, centered home workflow, responsive drawer, tool entries, Settings/About routes, locally bundled Driver.js tour, notification region, and routed detail pages without copying OKF planning content or source. The persistent theme control is one native toggle button with visible state, switch geometry, and correct `aria-pressed`; Settings can restore system preference.
- The repository `acorn.svg`, dark banner, and light banner are reused with appropriate accessible alternatives; `v0.6.3`-style version placement derives from the built package rather than hard-coded UI state. Home and non-About footers display exactly “Made with ❤️ by [**jhwohlgemuth**](https://github.com/jhwohlgemuth)” and contain no agent names or marks. About contains no made-with-heart line. Its AI-use disclosure displays the unchanged, locally bundled [AI Assisted badge](https://www.aihonestybadge.com/ai-assisted-badge) with an accessible name and link, then names and links [**Codex**](https://openai.com/codex/), [**GitHub Copilot**](https://github.com/features/copilot), and [**Microsoft 365 Copilot**](https://www.microsoft.com/microsoft-365/copilot) beside their marks and the human direction/review/testing explanation. Each linked label and adjacent mark belongs to one accessible external link, wraps without clipping at narrow widths, and retains a readable text-only meaning when images are unavailable.
- The About page displays unchanged Rust, WebAssembly, Tauri, and Dioxus marks inside their existing technology cards with adjacent text labels, useful alternative text, provenance, and retained license notices. It does not repeat them in a separate “official project marks” strip. The marks do not appear in the persistent footer, remain secondary technology credits, are not recolored or combined into a new logo, and do not imply project endorsement.
- The About page follows the live OKF reference hierarchy closely while using ACORN content: narrow left-aligned column, source/contribution card, project and local-first sections, delivery-target cards, three-column technology grid, and bordered AI-use disclosure. It contains no tour action; the guided-tour entry point remains on Home. The disclosure leads with the AI Assisted honesty badge, incorporates linked names and marks for the three agent products, explains the maintainer's direction/review/testing role, and advises review of AI-generated code; no separate attribution footer is present.
- The accent system uses an approved ORNL signature-green value or explicitly labels `#00662C` and its derived variants as ORNL-inspired/provisional. Purple and blue are not the primary interactive accent; no unapproved logo is present.
- All manual operations accepted in ABW-20 are reachable from the home page and sidebar, use existing ACORN computation, enforce current bounds, and render structured results before optional raw JSON.
- The Portfolio is reachable from Home and the sidebar, follows the catalog exploration pattern of the linked ORNL Research Index and OKF Plan Browser reference, derives its catalog and details from loaded Research Activity data, provides semantic equivalents for every visual summary, and handles empty, single-record, multi-record, and narrow-screen states. Users can retain multiple GitHub/GitLab buckets in one index, identify the source of every activity and image, refresh or remove one bucket without altering the others, and see aggregate file/byte limits before adding another. Same-named paths or project slugs from different buckets remain distinct. Failed, cancelled, or over-limit loads leave the existing index intact. Loaded data is saved automatically to localStorage with bounded/versioned data and a visible **Delete all data** control. Loading controls remain unavailable until saved validation finishes; a failed automatic save is reported, retains the previous snapshot, and leaves the current workspace open.
- One Dioxus/WASM payload contains the application and all ten JavaScript bindings, with recorded release size and no silent duplicated ACORN module.
- `/geospatial` plots deduplicated ROR-backed organization locations and associated loaded projects from RAD using the isolated Resium/CesiumJS island while Dioxus retains all ACORN state and an equivalent accessible table. The production build includes Cesium workers/widgets, locally bundled imagery, and a lazy, pinned, digest-verified ROR location subset with license/provenance; optional external Cesium layers require explicit user choice. It reports unresolved/locationless records plus WebGL failure without losing the table. Organization models remain gated on ABW-37 feasibility evidence.
- The globe accepts one self-contained local CZML overlay through drag and drop or a keyboard-accessible picker. Accepted content renders with an accessible entity summary and explicit clear/replacement controls; rejected content leaves the current map and overlay intact. CZML does not persist in the RAD workspace or trigger remote resource requests.
- GitHub/GitLab PAT entry uses provider-minimum scopes and explicit consent, with newly saved browser credentials bound to one provider and HTTPS host; legacy project-bound entries stay project-bound until replaced. A user may explicitly save a masked credential in sessionStorage so it survives reloads in that tab; visible deletion clears both memory and sessionStorage. Tokens never enter localStorage, URLs, logs, history, errors, redirects, or ACORN services, and anonymous loading remains available. Desktop protected credentials use the separate ABW-48 contract.
- The documented browser and Tauri development commands start one coordinated Dioxus/Vite feedback loop: supported Dioxus UI/style/asset edits hot reload, and compatible Resium TSX/map-style edits use React Fast Refresh without rebuilding the WASM application. Watcher startup, failure, and shutdown are deterministic; production output contains no HMR client, refresh preamble, localhost URL, or development-only CSP allowance.
- The page explicitly installs exactly ten WebMCP tools when supported, reports installation state, routes invocation feedback safely, disposes registrations, and keeps manual controls functional when unsupported.
- Local file or folder selection never uploads content, failed reads preserve the current editor, and the session tree contains only normalized relative paths and supported UTF-8 content under the 500-file/20-segment/256-KiB-per-file/16-MiB-total limits. Unsupported and rejected entries are summarized; no operation runs until the user selects a leaf and invokes it. Copy/download/save actions require explicit user action, object URLs are revoked, and generated filenames are safe. Desktop file/folder open and save occur inside bounded Rust commands after native dialog selection, delegate filesystem work to `acorn-host`, never follow symlinks, and grant no ambient filesystem or absolute-path access to the webview.
- Route changes set a useful document title and focus; navigation, tools, disclosures, results, copy/download, and the responsive drawer pass keyboard acceptance with visible focus and semantic DOM controls.
- Desktop, phone portrait, and phone landscape pass without horizontal page overflow. The globe yields space or collapses behind the accessible organization list at narrow sizes without hiding data. Manual-tool acceptance records the browsers actually observed; WebMCP acceptance records the exact supported Chrome version/configuration.
- Desktop bundle, window, launcher/taskbar/Dock and installer icons use native assets derived from [ACORN – Brown](../../../docs/src/_assets/dark/app-icon.svg). ABW-13/14/15 record visual icon checks on their respective native hosts; regeneration instructions and the canonical source remain in desktop documentation.
- Unsigned local Tauri bundles launch and pass the shared manual-tool contract on observed Windows, macOS, and Linux hosts. Each platform row records native evidence; an unavailable host remains a named blocker. The desktop app works offline, loads only bundled assets, exposes only the three approved file/folder dialog commands, and does not elevate WebMCP.
- Focused Rust, WASM, adapter, browser, Tauri, capability, and native-package checks pass. Final `make lint`, `make test`, `make check-wasm`, documentation build, `git diff --check`, and wiki validation pass without unrelated changes.
- Durable user/developer documentation records browser installation and serving, Tauri prerequisites and local build commands, static-host base paths, privacy/network/native-capability boundaries, supported tools, WebMCP limitations, browser and native-platform evidence, build sizes, unsigned-bundle limitations, and brand-token status, plus public channel commands and the coordinated skill lifecycle.
- After both platform tracks and all criteria pass, ABW-78 deletes this plan and removes its feature-index, portfolio, dependency-network, and parallel-lane entries.

# Desktop distribution and ACORN skill lifecycle

## Release contract

WinGet and Scoop remain deferred/unavailable until ABW-24/28/29 execute. Their absence does not block macOS/Linux publication or ABW-31 shared UI acceptance.

Publish the **Tauri desktop GUI**, using one workspace-versioned frontend/skill payload. Keep the desktop package name, application identifier, executable and install paths distinct from the existing CLI artifacts; installing or removing the GUI must not replace `acorn` on PATH or remove a separately installed CLI. ABW-23 freezes the common schema, public origin and macOS/Linux release identities, architectures and Homebrew tap. Windows identity, signing/runner verification and Scoop bucket ownership move to deferred ABW-24; the shared manifest records Windows as deferred without invented IDs or URLs. Prefer existing ACORN release infrastructure after proving anonymous access; private GitLab package URLs cannot be advertised as public downloads.

| Channel | Required artifact and publication outcome | Acceptance evidence |
|---|---|---|
| WinGet | Signed Windows installer, versioned installer URLs and SHA-256 values, application identity and silent install/uninstall metadata; accepted manifest in `microsoft/winget-pkgs` | Manifest validation, public source discovery, clean install/launch, upgrade from a prior accepted version and uninstall without CLI collision |
| Scoop | Windows desktop archive with the complete runtime/resources and Start Menu shortcut in a maintainer-owned public bucket; pinned hashes and architecture mapping | Bucket add/install/update/uninstall; GUI launch and WebView2 prerequisites; `checkver`/`autoupdate` resolve verified assets rather than mutable bytes |
| Debian | Desktop `.deb` and checksum published as immutable release assets; GUI desktop entry/icon, runtime dependencies, architecture and license metadata | Install with dependency resolution on the oldest declared Debian baseline, offline launch, upgrade and remove/purge behavior; no claim of Debian archive or apt-repository inclusion |
| AppImage | Desktop `.AppImage` and checksum published as immutable release assets per supported architecture | Launch on the oldest declared Linux baseline and a second declared distribution, documented FUSE/extraction requirements, executable permission, manual replacement/rollback/removal; no universal-portability claim |
| Homebrew cask | Signed and notarized macOS app in a DMG/ZIP, published through a maintainer-owned public tap with version/architecture hashes and `app` stanza | Cask audit/style, tap install/launch, upgrade and uninstall with Gatekeeper enabled; no assumption that admission to `homebrew/cask` is automatic |

ABW-13/14/15 retain their value as local functional acceptance. ABW-24–30 add production artifacts and public channel acceptance. Signing keys, Apple credentials, public release access, bucket/tap ownership, native hosts and upstream review are external prerequisites; do not invent their availability or count waiting as active implementation time. A pending WinGet submission remains a blocker to that channel's completion. Additional architecture rows require their own native evidence; x86_64/ARM64 are never implied merely by listing an OS.

Release jobs verify the shared frontend, skill and fixed companion digests before publishing versioned artifacts; channel manifests must reference those bytes. Publish channel availability separately from intended support so `/install` can represent pending/unavailable channels truthfully. Upgrades use the package manager or explicit replacement; no background network checks, updater plugin, automatic agent execution, or capability outside the ABW-45 matrix is added.

The application publication inventory is `packaging/applications.json`, enforced by `make check-release-apps` through Rust `xtask` commands and tests. Packaging, verification and immutable uploads also live in `xtask/src/application_release/`; future desktop release validation extends that module. Browser preview builds, checks, deterministic ZIP/checksum packaging, immutable generic-registry upload and GitLab release links are wired into the existing default-branch version-change lifecycle. The archive carries workspace version, source revision, content hashes and the desktop's planned state. GitHub Pages is enabled with a main-only deployment environment. The mirror-triggered workflow builds and smoke-tests the preview, with local root and `/acorn/` Chromium evidence; first hosted deployment and HTTPS enforcement await the workflow reaching the mirror and GitHub certificate provisioning. Anonymous access to the GitLab release archives and full release acceptance remain unverified. The desktop crate is absent and no native download is advertised. Both GUI distributions are application artifacts only, with `publish = false` required when their crates exist.

## Skill lifecycle contract

1. **Author and review:** retain `crates/acorn-cli/assets/skills/acorn/` as the single authored source. Update the skill whenever UI routes, available operations, limits, WebMCP behavior or desktop capabilities change. Distinguish browser manual operations, optional WebMCP and CLI-only host operations; the GUI does not execute the agent skill.
2. **Build and release:** derive the raw definition, complete skill archive and a manifest containing app version, source revision, skill digest and compatibility information from that source at build time. Bundle the same bytes in browser and Tauri output, retain the CLI embedding, and publish the archive with the same release. CI rejects stale staging, missing referenced files, mismatched hashes/versions and undocumented operation drift. Skill-only changes still produce a coordinated app/skill release; no independently floating skill download.
3. **Discover and install:** Home links prominently to `/skill`; shared navigation includes `/install` and `/skill`; About explains their relationship. The skill page reads bundled content offline, offers explicit copy/download actions and complete repository-skill installation instructions, and links to canonical source and the matching versioned release. Browser builds may download the full archive through the existing content-only download boundary; desktop builds export the current raw definition through the existing `save_text` dialog and link to the matching public archive for full-folder acquisition. Do not add binary-save, shell, updater or agent-install commands to IPC. A downloaded skill may be used independently in a compatible agent; it grants no additional permission or app access.
4. **Upgrade and rollback:** replacing the app replaces its bundled skill atomically. User-exported or agent-installed copies remain user-managed; show their version/digest and instructions to compare and explicitly replace them. Do not claim the UI can detect external skill copies without user-supplied evidence. Retain prior versioned app/skill artifacts for rollback; never pair an older app with a silently fetched latest skill.
5. **Remove:** uninstall removes package-owned bundled skill resources with the app. Preserve separately exported skills, repository copies, the separately installed CLI and user data; describe explicit optional cleanup rather than deleting agent directories from package scripts. Browser session clearing does not remove or reinstall any skill.

## Additional validation

For every native channel, record the exact OS/architecture, artifact URL/hash, app version, skill manifest/digest, GUI launch, offline manual operation and file-dialog smoke, install/upgrade/removal result, and preservation of unrelated CLI/agent files. Exercise version mismatch and rollback from a previous release. Check the skill source, CLI-embedded definition, browser download, desktop-bundled download and published archive for equality. The browser and desktop Install/Skill routes also enter the normal keyboard, focus, dark/light and responsive matrix. Availability of a build or manifest alone is not successful publication.

# Browser execution milestone — November 11, 2026

The authorized implementation milestone is a locally runnable browser for use, review and testing. It includes the shared Dioxus shell, nine manual operations, structured results, explicit local input and result download, theme/responsive navigation, and optional WebMCP installation. `make web-dev`, `make web-build`, `make web-preview`, `make web-check` and `make web-test` provide reproducible entry points. Product completion still requires the remaining exceptional-state design, full Portfolio/folder/map, skill lifecycle, desktop and publication phases below; none is implied by initial browser release acceptance.

The single-payload composition and nine-operation initial browser release are implemented and exercised. Durable evidence is in [the browser README](../../../crates/acorn-web/README.md). Completed initial browser release phases have been pruned; remaining phase outcomes below cover full-release work only. The browser milestone does not wait for desktop signing, channel identities, native save dialogs or geospatial assets. ABW-22's desktop-only export and ABW-31's published-channel metadata remain release prerequisites, while initial browser release navigation can truthfully identify their pending status.

One integration owner edits manifests/lockfile, `Makefile`, route and module registration, shared components and planning indexes. Parallel page assignments own only their named operation/page/test leaves against the accepted shared result contract. ABW-11/12 serialize with ACD-03, SPD-24 and dependency-audit manifest work. ABW-18 serializes with other frontend build owners. Final broad gates serialize after the implementation batch.

# Prepared execution batch — November 12, 2026

The user authorized parity-review items 1–5: shared chrome, all tool presentations, browser file/folder workspace, Portfolio, Geospatial, Settings, and browser Skill/Install. Execute serially through the actual shared UI and operation files. Browser-only implementation does not depend on native export or published desktop artifacts. Live acceptance remains required and must not be inferred from unit tests; unavailable browser control is an external validation prerequisite, not a blocker for independent implementation. ABW-08 consolidates the cross-route live matrix while each phase retains its outstanding focused evidence.

The integration owner may use `src/ui.rs`, `src/main.rs`, `src/lib.rs`, new focused `src/presentation.rs`, `src/session.rs`, `src/workspace.rs`, `src/skill.rs` and `src/results.rs` modules, `assets/app.css`, `assets/effects.js`, `assets/effects.test.mjs`, `scripts/acceptance.test.mjs`, the browser README, and the ABW planning/progress surfaces instead of the speculative page/component paths below. Geospatial retains its separate bounded data/bridge/build write set. Settings theme/count/clear/browser-identity behavior is implemented and included in the Chromium parity suite; broader browser acceptance belongs to ABW-08 and native skill export to ABW-22.

# Platform scheduling — Windows deferred

The owner deferred Windows-only work on November 29, 2026. Continue shared/browser,
macOS and Linux phases subject to their own prerequisites and the existing manual
acceptance deferral. Do not schedule native Windows execution, Windows-specific
implementation, signing, installer lifecycle or WinGet/Scoop publication until the
owner explicitly resumes that track. Host availability alone does not resume it.

The [deferred Windows-host group](#deferred-windows-host-phases) preserves existing
phase IDs and gathers the Windows portions of mixed phases:

| Windows-dependent work | Deferred owner | Shared work that can proceed |
| --- | --- | --- |
| WebView2 bundle, dialogs/files, Skill bytes, companion integrity, exports/checks, agent/MCP/server and negative-IPC acceptance | ABW-13 | ABW-11/12/17/22/45–59/75 implementation and macOS/Linux evidence |
| Credential Manager fresh-process lifecycle, unavailable-store and native credential-use evidence | ABW-13, transferred from ABW-48 | ABW-48 shared credential contract and Keychain/Secret Service acceptance |
| Windows acornd service/control adapter and SCM evidence | ABW-76, split from ABW-53 | ABW-53 Unix service managers and shared controls |
| Windows release identity, signing/runner setup and installer/archive lifecycle | ABW-24; ABW-13 supplies local bundle evidence | ABW-23 common manifest schema and macOS/Linux release identities |
| WinGet/Scoop installation, update, removal and verified Install metadata | ABW-28/29 | ABW-25/26/27/30 publication and ABW-31 pending/unavailable channel UI |
| Windows keyboard, zoom, focus, semantics and screen-reader acceptance | ABW-77, split from ABW-09 | ABW-09 browser/macOS/Linux accessibility and documentation |

ABW-56 accepts the shared contract and available macOS/Linux evidence while mapping
all unverified Windows rows to ABW-13/76/77. ABW-09 no longer waits for Windows
publication or accessibility. Final plan retirement is ABW-78 and remains blocked
until the deferred track is completed or explicitly removed from scope; deferral
never counts as Windows acceptance.

# Execution phases — shared, browser, macOS and Linux

## ABW-22 — Accept native Skill export

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-12 native save boundary implemented; owner deferred manual acceptance; accepted browser Skill implementation and bundle; verified archive metadata for native full-folder links
- Exact write set: `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/README.md`, `crates/acorn-web/src/skill.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`; native save boundary owned by ABW-12
- Primary integration lock: shared Skill route and application chrome
- Outcome: Connect the implemented shared Skill route to native raw-text save after ABW-12 and a verified exact-version full-folder archive after release metadata exists. Preserve browser digest verification and manual lifecycle guidance.
- Focused validation: Native save/cancel/failure and exported-byte parity; browser/Tauri shared-route identity; exact release archive URL/digest with no agent-folder inspection.
- Current evidence: the existing shared raw-definition download uses `save_text`; the production-CSP desktop smoke now verifies exact bundled SKILL.md bytes, cancelled-save silence and redacted failure. Native live dialogs and verified full-folder release export remain open.
- Handoff: Remove ABW-22 and retain lifecycle documentation plus parity tests; include Skill in ABW-08 and every native package acceptance row.

## ABW-23 — Freeze desktop release identity and publication metadata

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 and accepted skill bundle; maintainer-confirmed public release origin, macOS/Linux publisher identity and Homebrew tap destination; no concurrent CI/build owner
- Exact write set: `packaging/applications.json`, `xtask/Cargo.toml`, `xtask/src/application_release/`, `Makefile`, `crates/acorn-desktop/release/contract.md` (new), `crates/acorn-desktop/release/manifest.schema.json` (new), `xtask/src/application_release/desktop.rs` (new), `.gitlab-ci.yml`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: desktop release manifest and CI integration
- Outcome: Freeze collision-checked desktop identities, exact supported OS/architecture rows, immutable asset naming/URLs, channel ownership, signing requirements and publication-state metadata. Include the bundled ACORN companion in native artifact/version/digest and signing rules without replacing a separately installed CLI. Extend the checked application lifecycle and existing immutable artifact uploader with native build/upload dependencies, per-platform checksums and conditional GitLab release links. Retain development/pending states until actual artifact and channel acceptance. Wire app/frontend/skill/companion consistency into release CI and identify native runners/protected signing inputs without storing credentials in the repository.
- Platform scope: common schema and macOS/Linux identities/runners only. Windows identity, signing inputs, native runners and Scoop bucket verification belong to ABW-24; keep those manifest rows deferred.
- Focused validation: Schema tests reject mismatched versions, missing skill digests, mutable or authenticated asset URLs, duplicate identifiers and unsupported architecture claims; verify public origin anonymously and Homebrew tap ownership; inspect existing CLI release behavior for regressions; CI configuration validation and release dry run.
- Handoff: Remove ABW-23 only with concrete destinations and release contract recorded; make platform publishing and ABW-31 eligible. Missing external identities/access keep this phase blocked, without speculative credentials or made-up package IDs.


## ABW-25 — Publish signed and notarized macOS desktop artifacts

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-14 and ABW-23; authorized native macOS hosts for declared architectures, Apple signing/notarization credentials and public release access
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json`, `crates/acorn-desktop/release/macos.sh` (new), `crates/acorn-desktop/acceptance/macos-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external systems: Apple notarization service and ACORN public desktop release origin frozen by ABW-23
- Primary integration lock: macOS desktop release publication
- Outcome: Build/sign/notarize and publish the macOS app in the release contract's DMG/ZIP format with architecture-specific hashes and the matching skill payload. Retain verification evidence and package identity for the cask.
- Focused validation: Code-signature verification, notarization result, stapling where applicable, Gatekeeper assessment and normal downloaded-app launch without bypasses; public hash verification; offline tool/skill/dialog smoke; upgrade/rollback/removal and preservation of unrelated CLI/agent files.
- Handoff: Remove ABW-25 after accepted public macOS artifacts exist; release ABW-30. Apple service waiting and unavailable credentials do not count as active phase time.

## ABW-26 — Publish the Debian desktop package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-15 and ABW-23; authorized declared Debian baseline/architecture hosts and public release access
- Exact write set: `crates/acorn-desktop/tauri.debian.conf.json` (new), `crates/acorn-desktop/release/debian.sh` (new), `crates/acorn-desktop/acceptance/debian-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by ABW-23
- Primary integration lock: Debian desktop package publication
- Outcome: Build and publish the Tauri GUI `.deb` and checksum with correct dependencies, architecture, desktop entry/icon, license, package identity and bundled skill, independently of existing CLI Debian packages.
- Focused validation: Package metadata/content inspection and Debian package lint; anonymous fetch/hash check; clean dependency-resolving install on the oldest supported baseline; GUI/offline skill/manual-tool/native-dialog smoke; upgrade, rollback, remove and purge with unrelated CLI/agent files preserved. Record the exact distribution and architecture tested.
- Handoff: Remove ABW-26 after published package and native acceptance evidence are retained; do not claim an apt repository or Debian archive acceptance from a downloadable `.deb`.

## ABW-27 — Publish the portable desktop AppImage

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-15 and ABW-23; native build hosts for declared architectures, oldest supported Linux build baseline, second declared Linux runtime host and public release access
- Exact write set: `crates/acorn-desktop/tauri.appimage.conf.json` (new), `crates/acorn-desktop/release/appimage.sh` (new), `crates/acorn-desktop/acceptance/appimage-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by ABW-23
- Primary integration lock: desktop AppImage publication
- Outcome: Publish versioned GUI AppImages and checksums containing the accepted frontend, local map resources and matching skill. Document minimum runtime, FUSE/extraction requirements and explicit replacement/rollback/removal behavior.
- Focused validation: Anonymous download/hash check; execute on the oldest declared baseline and a second declared distribution per supported architecture; offline GUI/skill/map/dialog smoke, resource paths and executable permissions; replace with newer and retained prior versions; remove without changing exported skills or the CLI. No inference of universal Linux support.
- Handoff: Remove ABW-27 after public assets and exact tested runtime rows are recorded; retain all unsupported/unavailable rows honestly in release documentation.



## ABW-30 — Publish a Homebrew cask for the desktop app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-25; authorized maintainer-owned public tap and collision-checked cask token frozen by ABW-23; native macOS hosts for declared architectures
- Exact write set: `crates/acorn-desktop/release/homebrew/acorn-desktop.rb` (new), `crates/acorn-desktop/acceptance/homebrew.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public Homebrew tap frozen by ABW-23
- Primary integration lock: Homebrew desktop cask publication
- Outcome: Publish a cask with immutable versioned DMG/ZIP URLs, architecture-specific SHA-256 values, app identity, supported macOS floor and update metadata. Preserve the CLI formula and avoid unrequested agent-directory cleanup.
- Focused validation: `brew style` and `brew audit --cask` for the exact token; fresh public tap install, normal Gatekeeper-enabled app launch, offline skill/tool/dialog smoke, upgrade and uninstall on each supported architecture; verify version/hash parity and retained CLI/user-managed skill files.
- Handoff: Remove ABW-30 after public tap installability and lifecycle evidence are recorded; document exact tap/cask commands and distinguish this publication from admission to the Homebrew core cask repository.

## ABW-31 — Populate verified Install release metadata

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-23 schema/identity contract and accepted pending-channel browser UI; consume verified publication metadata only for channels already published, without waiting for publication; Windows channels remain explicitly deferred
- Exact write set: `crates/acorn-web/src/skill.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: shared Install route and release presentation
- Outcome: Replace pending-only GUI channel rows with bundled, schema-checked publication metadata when ABW-23 and the actual channels supply it. Add available/pending/unavailable fixtures without fabricating installability.
- Focused validation: Validate versions, architecture rows, immutable URLs and hashes for published channels plus explicit deferred/unavailable WinGet/Scoop fixtures; explicit copy actions and safe links; shared browser/Tauri and offline rendering.
- Handoff: Remove ABW-31 after route and fixture checks pass; add Install to ABW-08. Windows channel activation and live metadata verification remain ABW-28/29; their publication does not block this shared-route phase.

## ABW-19 — Accept the initial Research Activity Index capability

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: accepted bounded image pipeline, validated/restored workspace, authenticated loaders including private GitLab access, index projection and catalog navigation; no concurrent owner of shared Portfolio state
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/workspace-storage-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/research-activity-index/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: loaded Research Activity Index state and Portfolio route; claim when the user-deferred hosted recheck resumes
- Outcome: Accept the initial token-backed Research Activity Index end to end: load a private GitLab or GitHub bucket with associated images, automatically restore the bounded workspace until **Delete all data**, project only validated RAD, search and count results, switch alphabetical/relevance sort and project List/Cards while matching activities remain tabular, navigate project/activity details and source links, and preserve correct behavior through replacement, deletion, empty, single-record, mixed-record, narrow-screen, and 500-file sessions.
- Focused validation: Use fictional public and private-provider fixtures plus restored-workspace fixtures; compare projection/catalog/detail counts, exercise search/sort/layout/navigation, image and placeholder controls, verify token redaction, and record maximum-session timing in Chromium with unavailable cross-engine rows named rather than inferred. Recheck the hosted private-provider path after publishing the new media build without retaining private records in the repository. ABW-09 owns keyboard and semantic-equivalence acceptance.
- Handoff: Remove ABW-19 after preserving the accepted initial index contract and dated evidence in tests/README; make ABW-63 eligible. Keep the Research Activity Index epic until ABW-65 accepts multiple buckets.

## ABW-63 — Compose multiple repository buckets in one bounded workspace

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-19 accepted; no concurrent owner of workspace state, catalog projection, or browser storage schema
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/media.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: multi-bucket workspace and persisted source identity
- Outcome: Add an atomic append/refresh/remove contract for several GitHub/GitLab buckets. Retain provider, host, project, path, and pinned revision per bucket; namespace same-named files and project identities so validation, media, details, and source links resolve to the correct bucket. Apply the existing 500-file, 2-MiB-per-file, and 32-MiB stored limits to the combined workspace. Keep existing data on failed, cancelled, or over-limit additions, migrate a valid single-bucket IndexedDB workspace, and keep credentials out of persistent workspace data. Define local-file/sample replacement behavior explicitly without broadening this phase into local multi-source intake.
- Focused validation: Rust state/index/media tests for two providers, duplicate relative paths and project slugs, refresh/removal, validation isolation, combined limits, and failure atomicity; JavaScript storage tests for versioned single-bucket migration, multi-bucket restore/delete, corrupt entries, and token exclusion.
- Handoff: Preserve the source-aware state and storage contract in tests; make ABW-64 eligible without changing its UI write set.

## ABW-64 — Load and explore multiple buckets in the browser

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-63; no concurrent owner of Home loader, Portfolio, shared CSS, or browser parity scripts
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/assets/remote.test.mjs`, `crates/acorn-web/assets/app.css`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Home repository loader and Portfolio source controls
- Outcome: Let users add another public or token-backed GitHub/GitLab bucket, refresh one, and remove one while keeping other loaded buckets, their validation results, and selected activity intact. Show each source, aggregate usage, and per-activity provenance in Home, Portfolio, and details; make append versus replacement clear. Keep provider/host token scoping, cancellation, partial-file reporting, and explicit **Delete all data** behavior. Preserve single-file and local-folder workflows.
- Focused validation: Focused Rust and remote-loader tests plus a local Chromium two-bucket smoke for add, refresh, remove, and source labels; verify no token exposure. Leave the complete cross-state/browser functional matrix to ABW-65 and keyboard acceptance to ABW-09.
- Handoff: Preserve UI behavior in focused tests; make ABW-65 eligible and retain the Research Activity Index epic.

## ABW-65 — Accept multiple-bucket index behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-64; built browser with multi-bucket state and controls; no concurrent owner of browser parity scripts or documentation
- Exact write set: `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/workspace-storage-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/research-activity-index/index.md`
- Primary integration lock: multi-bucket browser acceptance matrix
- Outcome: Accept combined GitHub/GitLab buckets across loading, validation, Portfolio, persistence, and source links without silent replacement, provenance loss, credential leakage, or aggregate-limit bypass. Record unsupported browser or hosted-provider rows explicitly; any product defect outside this write set opens a bounded repair phase.
- Focused validation: Chromium flows for two public buckets, mixed public/private hosts, duplicate paths and slugs, refresh, per-bucket removal, reload, cancellation/error/limit rollback, 390px layout, source links, token redaction, and a 500-file aggregate. Recheck the hosted private-provider path if loader or credential behavior changed; run focused Rust/JavaScript tests and compare saved-workspace behavior after reload and **Delete all data**. ABW-09 owns keyboard-control acceptance.
- Handoff: Record dated evidence and limits in the README, remove ABW-65, retire the Research Activity Index epic, and make ABW-44 and ABW-08 eligible.

## ABW-69 — Freeze the React and shadcn/ui frontend handoff

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: accepted dashboard layout, ABW-08 browser route/operation acceptance, and ABW-11 desktop embedding contract; no concurrent frontend architecture plan owner
- Exact write set: `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/migrations/acorn-web-shadcn-components.md`, `.wiki/migrations/acorn-web-react-shadcn.md` (new), `.wiki/migrations/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `crates/acorn-web/README.md`
- Primary integration lock: shared frontend migration contract
- Outcome: Define a separately phased official React/shadcn/ui migration for the complete browser and Tauri frontend. Freeze the route, workspace/tile-state, WASM/WebMCP, native-effect, map-island, styling, accessibility, and build handoff; decide whether the interim Dioxus shadcn-style phases remain useful or are retired. The React migration must preserve one product frontend and avoid a second domain implementation.
- Focused validation: Compare the current route and feature matrix with the accepted Dioxus/browser/Tauri evidence, enumerate a first bounded React proof for direct-route refresh, one WASM operation, native-effect handoff, and bundle-size measurement, then validate both wiki plans and the dependency network. Carry keyboard/focus requirements into the migration plan and leave their ABW acceptance to ABW-09. Do not count this contract phase as completed React migration.
- Handoff: Publish the migration plan with bounded phases and explicit prerequisites, remove ABW-69, and keep the actual React conversion in that child plan.

## ABW-44 — Visualize the loaded project buckets on Cesium

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-65; accepted index projection and existing organization/ROR map bridge; no concurrent owner of geospatial route or island
- Exact write set: `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`, `crates/acorn-web/geospatial/tests/home.test.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/acorn-browser-workspace/_assets/acorn-browser-geospatial-preview.svg`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: Project all retained buckets into the existing Cesium route. Associate validated projects/activities with resolved ROR locations, deduplicate organization coordinates without losing source-aware project membership, render project-aware markers or clusters, add project filters and synchronized selection/details, and retain an equivalent ordered table for unresolved, locationless, narrow-screen, and WebGL-unavailable states. Add no new runtime registry or model request.
- Focused validation: Run focused Rust projection tests and geospatial bridge tests, then Chromium checks for multiple projects per organization, projects spanning organizations, duplicate/missing ROR identifiers, filter/selection parity, replacement/restoration, table data parity, no-network default, and bounded payload size. ABW-09 owns accessible-table equivalence.
- Handoff: Preserve the versioned project DTO and fallback behavior in tests/README; make ABW-18 eligible.

## ABW-18 — Accept project-aware map resource and performance budgets

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-44; no concurrent owner of `acorn-web` geospatial route, island, or final static-asset staging
- Exact write set: `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`, `crates/acorn-web/geospatial/tests/home.test.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/acorn-browser-workspace/_assets/acorn-browser-geospatial-preview.svg`
- Primary integration lock: Resium/CesiumJS project rendering and measured resource budget
- Outcome: Complete maximum-project/marker timing and memory measurements, lazy-index failure/retry, and remaining browser selection/fallback acceptance for the project-aware offline map. Review the measured static and runtime budgets before release. Native-webview acceptance belongs to ABW-11 and ABW-13–15.
- Focused validation: Exercise the 500-file workspace at up to 1,000 project/location entities, absent/corrupt local index, duplicate/unresolved/locationless organizations, table/marker selection, filtering, WebGL failure, and replacement/restoration across available engines; measure memory and interaction response and preserve the no-network and Fast Refresh checks. ABW-09 owns keyboard selection acceptance.
- Handoff: Remove ABW-18 after preserving the project DTO, bridge schema, measured budget, no-network configuration, and accessible fallback in `crates/acorn-web/README.md`; make ABW-37, ABW-72, and ABW-11 eligible. ABW-08 waits for ABW-72 as well.

## ABW-72 — Load local CZML on the Cesium globe

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-18 measured map budget; no concurrent owner of the geospatial island, map styles, or browser smoke scripts
- Exact write set: `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/czml.ts` (new), `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/czml.test.mjs` (new), `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Cesium viewer data-source and local drop lifecycle
- Outcome: Make the globe host a visibly labeled drop target for one local `.czml` or CZML JSON file, with an equivalent keyboard-accessible picker. Preflight at most 2 MiB and 1,000 packets, require a CZML document packet, and reject malformed or external-resource references before passing content to Cesium's CZML data source. Show file name, entity count, load/error status, a bounded text list of entity names, and a Clear control; support time-varying positions with visible playback controls. Replacing or clearing the overlay removes its data source and listeners without changing RAD markers, project filters, the organization table, saved workspace, or default offline behavior. An invalid replacement preserves the prior overlay.
- Focused validation: Geospatial unit tests for static/time-varying CZML, size/packet bounds, malformed JSON, external resource references, and replacement/clear; built Chromium drag/drop and picker smoke at root and `/acorn/` base paths, visible status and route-away/remount cleanup, WebGL failure, marker/table parity, and network inspection proving no request from dropped content. Record viewer memory and interaction response against ABW-18's measured budget; a budget failure becomes a bounded repair phase. ABW-09 owns keyboard and announced-status acceptance.
- Handoff: Preserve the local-file contract, limits, accessible summary, and observed budget in the browser README; remove ABW-72 and make its geospatial row eligible for ABW-08.

## ABW-37 — Assess 3D research-organization models

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-18 project-aware map measurements accepted
- Exact write set: `.wiki/features/acorn-browser-workspace/organization-model-feasibility.md` (new), `.wiki/features/acorn-browser-workspace/_assets/organization-model-spike/index.html` (new, optional), `.wiki/features/acorn-browser-workspace/_assets/organization-model-spike/spike.js` (new, optional), `.wiki/features/acorn-browser-workspace/_assets/organization-model-spike/README.md` (new, optional measurements/provenance), `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Cesium organization/project visualization contract
- Outcome: Produce a source-backed go/no-go assessment for displaying research-organization 3D models in a 2.5D Cesium view. Begin with the original managed supercomputer and the [managed asset library](../../../crates/acorn-web/assets/models/README.md), whose creation is separately authorized and does not wait for this phase. Evaluate provenance/license/attribution, glTF/glb compatibility, coordinate/orientation/scale metadata, loading/caching and bundle budgets, WebGL/device cost, camera/selection behavior, accessibility, and marker/footprint fallback. Distinguish a generic category model from accurate organization architecture. This phase adopts no production runtime request or release-bundle change.
- Focused validation: Inspect official Cesium model/scene guidance and exact candidate licenses/metadata. If evidence is otherwise insufficient, build only the smallest disposable 2.5D prototype and record asset size, load/render observations, camera behavior, attribution, accessible alternative, and comparison with ABW-18 budgets. Mark missing evidence unresolved.
- Handoff: Open a separately bounded implementation phase only for a supported go decision; otherwise preserve the no-go/conditional assessment and retain accessible project-aware markers and table.

## ABW-08 — Accept responsive and bounded browser behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-18, ABW-19, ABW-65, ABW-72, accepted manual tool/effect/folder and WebMCP fake-context matrices, and accepted dashboard layout; browser Skill and pending Install contracts are implemented; native/publication acceptance remains independent
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/dashboard.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: browser workspace acceptance matrix
- Outcome: Close responsive, performance, WebGL-fallback, and bounded-error defects across the current route matrix, including Review tabs, configurable Portfolio tiles, the CZML drop zone and picker, and honest ASPECT/S3A construction states, at desktop, phone portrait, and phone landscape without changing operation or geospatial bridge contracts. ABW-09 owns final accessibility testing.
- Focused validation: Run the complete manual-tool and geospatial functional matrix in available Chrome, Firefox, and Safari/WebKit; supported-Chrome WebMCP matrix separately; no horizontal overflow at all three viewports; forced WebGL failure; console/network inspection proving no external map/ROR request; maximum-bound timing and interaction responsiveness; rerun focused Rust/WASM, Resium bridge, and WebMCP tests after repairs.
- Handoff: Remove ABW-08 and record dated browser/OS/viewport functional evidence plus every unavailable row. Hand the complete route and viewport inventory to ABW-09 for accessibility testing. Any acceptance defect outside the exact write set becomes a bounded repair phase.

## ABW-11 — Embed the shared Dioxus workspace in a minimal Tauri shell

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: current shared browser composition and shell; no concurrent workspace-manifest, frontend-development-server, or lockfile owner. On November 28 the owner explicitly prioritized desktop MVP and Oakley chat; browser/map gates and manual acceptance are deferred until after implementation.
- Exact write set: `packaging/applications.json`, `xtask/Cargo.toml`, `xtask/src/application_release/`, `.gitlab-ci.yml`, `Makefile`, `Cargo.toml`, `Cargo.lock`, `crates/acorn-desktop/Cargo.toml` (new), `crates/acorn-desktop/build.rs` (new), `crates/acorn-desktop/tauri.conf.json` (new), `crates/acorn-desktop/capabilities/main.json` (new), `crates/acorn-desktop/icons/` (new, derived from `docs/src/_assets/dark/app-icon.svg`), `crates/acorn-desktop/src/main.rs` (new), `crates/acorn-desktop/README.md` (new), `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/acorn-browser-workspace/_assets/acorn-browser-workspace-preview.svg`
- Primary integration lock: workspace manifest and Tauri application shell
- Outcome: Add a flat interface workspace member for Tauri 2 with `version.workspace = true` and `publish = false`; transition its publication inventory from `planned` to `development`, add native CI/build checks and explicitly exclude it from Cargo workspace packaging. Then point `frontendDist` at the accepted static `acorn-web` output, set `devUrl` to the loopback Dioxus development server, and use `beforeDevCommand` to start the accepted coordinated Dioxus/Vite workflow. Generate the native PNG, ICO and ICNS icon assets from [ACORN – Brown](../../../docs/src/_assets/dark/app-icon.svg), preserving its colors, dark details, rounded background and transparent outer corners; configure the Tauri bundle and main-window icon from those assets and document the regeneration command. Open one labeled main window with that icon, inject restrictive production and development Content Security Policies, and prove browser and desktop load the same route/component build. Development policy permits only the documented loopback HMR origins; production permits neither. The shell exposes no custom command or plugin permission yet, imports neither `acorn-lib` nor portable operation crates, and never loads a remote production URL.
- Focused validation: `make check-release-apps`; CI configuration and offline Cargo workspace packaging checks; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; build `acorn-web`, launch `cargo tauri dev` from `crates/acorn-desktop`, verify `beforeDevCommand` starts and stops both frontend watchers, and observe representative Dioxus RSX/CSS and Resium TSX/map-style edits update the existing webview through their respective hot-reload channels; run `cargo tauri build --no-bundle`; inspect the embedded asset manifest, window label, development and production CSPs, enabled capability list, binary provenance, offline launch, route parity, version/runtime display, JS/WASM hash equality with the accepted web build, and absence of HMR clients, localhost URLs, and development-only CSP sources from release output; inspect configured PNG/ICO/ICNS assets against the selected brown SVG at small and large sizes, checking colors, dark details, transparency and clipping; compare the implementation with the canonical UI SVG.
- Handoff: Remove ABW-11, preserve the canonical icon source, regeneration command, exact dev/build prerequisites and shared-asset proof in `crates/acorn-desktop/README.md`, and mark ABW-12 ready. Any need for a second frontend or remote URL fails the phase and requires an architecture repair.

## ABW-12 — Add least-privilege native open and save effects

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-11 and accepted browser effects; no concurrent workspace-manifest, lockfile, or `acorn-web` effect-boundary owner
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-host/src/fs.rs`, `crates/acorn-host/src/tests/fs.rs`, `crates/acorn-desktop/Cargo.toml`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/src/commands.rs` (new), `crates/acorn-desktop/src/tests.rs` (new), `crates/acorn-web/src/desktop_chat.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Tauri IPC capability and shared platform-effect contract
- Outcome: Add exactly two typed, bounded commands: open a user-selected UTF-8 text file and save user-provided text to a user-selected destination. Each Tauri command owns its native dialog and bounds, delegates the selected-path read/write to `acorn-host::fs`, returns cancellation as a non-error state, and reveals no reusable path authority. Add only the missing focused host text-write primitive beside the existing `read_text`; do not duplicate direct filesystem policy in `acorn-desktop`. Explicit capability entries expose only those commands to the bundled `main` window; do not add Tauri filesystem, shell, process, updater, persisted-scope, or remote-content plugins.
- Focused validation: `cargo test -p acorn-host --features fs`; unit tests for the host write primitive, DTO serialization, accepted extensions, oversize and invalid UTF-8 rejection, cancellation, safe suggested names, write failure, and forged path absence; `cargo tree -p acorn-desktop` proves only the narrow `acorn-host/fs` capability and no `acorn-lib`; capability-schema inspection; negative invoke tests for unlisted commands, wrong window/origin, arbitrary caller paths, directories, traversal, and remote content; live dialog open/cancel/save flows; offline operation; browser effect regression; verify HTML drops do not widen native scope and WebMCP requests cannot invoke native commands.
- Handoff: Remove ABW-12, preserve the single-file command/capability threat model plus the `acorn-host` ownership decision in `crates/acorn-desktop/README.md`, and mark ABW-17 ready.

## ABW-17 — Add least-privilege native folder loading

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-12 and accepted browser folder contract; no concurrent `acorn-host` filesystem, Tauri command/capability, or shared platform-effect owner
- Exact write set: `crates/acorn-host/src/selected_folder.rs` (new), `crates/acorn-host/Cargo.toml`, `crates/acorn-desktop/Cargo.toml`, `Cargo.lock`, `crates/acorn-web/src/desktop_chat.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-host/src/fs.rs`, `crates/acorn-host/src/tests/fs.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/effects/desktop_file.rs`, `crates/acorn-web/src/components/content_input.rs`, `crates/acorn-web/src/components/file_tree.rs`, `crates/acorn-web/src/tests/effects.rs`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: selected-root traversal and Tauri IPC capability contract
- Outcome: Add exactly one `open_folder` command beside the accepted `open_text` and `save_text` commands. The command owns a native directory dialog, delegates deterministic selected-root traversal to a focused `acorn-host::fs` primitive, applies the ABW-16 extension/count/depth/per-file/total bounds, never follows symlinks, and returns only sanitized relative paths, UTF-8 content, and rejection summaries. Cancellation is non-error; absolute paths, reusable handles, arbitrary caller paths, and persisted scopes never cross IPC. The shared Dioxus session tree remains the only folder UI.
- Focused validation: `cargo test -p acorn-host --features fs`; host tests for nested ordering, root confinement, symlink exclusion, depth/count/size/UTF-8/extension limits, read races, and partial summaries; desktop DTO and cancellation tests; capability-schema inspection proving only three approved commands; negative invokes for unlisted commands, wrong window/origin, arbitrary paths, traversal, symlinks, directories outside the selected root, remote content, and WebMCP callers; live native file/folder open and save dialogs; browser effect regression; offline operation; `cargo tree -p acorn-desktop` proving narrow `acorn-host/fs` use and no `acorn-lib`.
- Handoff: Remove ABW-17, preserve the selected-root threat model and limits in `crates/acorn-desktop/README.md`, and mark ABW-45 ready.

## ABW-45 — Freeze the native capability matrix and companion boundary

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-11, ABW-12, and ABW-17; exclusive native command owner; owner authorized implementation ahead of deferred manual acceptance
- Exact write set: `crates/acorn-cmd/src/runtime.rs`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/script/mod.rs`, `Cargo.toml`, `Cargo.lock`, `crates/acorn-host/Cargo.toml`, `crates/acorn-host/src/lib.rs`, `crates/acorn-host/src/command.rs` (new), `crates/acorn-host/src/tests/command.rs` (new), `crates/acorn-desktop/Cargo.toml`, `crates/acorn-desktop/tauri.conf.json`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/companion.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md` (new), `crates/acorn-desktop/README.md`, `crates/acorn-web/src/host.rs` (new), `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/ui.rs`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: versioned desktop companion and host process contract
- Outcome: Freeze every host-only CLI/service behavior against the current command inventory and 72-row native parity fixture, with owner, input/output, effect, platform prerequisite, consent, and ABW phase. Establish the shared desktop host route with browser-unavailable states. Bundle a version-matched `acorn` companion under a fixed app-owned path, verify its version/digest, and add a bounded `acorn-host` invocation port that accepts only named operations from the desktop backend. Never accept executable paths, arbitrary arguments, directories, or shell text from the webview; ordinary WASM tools work if the companion is unavailable.
- Current evidence: runtime digest and exact version checks, scoped child environment, bounded named IPC and the 72-row capability matrix are implemented. macOS and both Linux architectures pass boundary/real-companion tests and package inspection; the shared Desktop route passes native-fixture/browser-isolation smoke. Manual negative-origin/permission acceptance remains deferred.
- Focused validation: Fake-executable and corrupted/mismatched-companion tests; cancellation, timeout, output and environment limits; package and capability inspection; no `acorn-lib` desktop edge, PATH fallback, generic Tauri process permission, or browser behavior change.
- Handoff: Remove ABW-45 only after the matrix and companion contract are recorded; make ABW-46/48/49 ready and ABW-23 eligible for its release-manifest work.

## ABW-46 — Export PDF from a selected desktop source

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-45/12 implementation available; owner explicitly defers manual acceptance
- Exact write set: `crates/acorn-host/src/command.rs`, `crates/acorn-host/src/command/export.rs` (new), `crates/acorn-host/src/fs.rs`, `crates/acorn-host/src/tests/fs.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/README.md`, `ARCHITECTURE.md`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/export.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/export.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: typed native export IPC
- Outcome: Present PDF export/report options over selected content, show destination and renderer readiness, and invoke the existing ACORN PDF path through the fixed companion only after the user confirms. Preserve current PDF settings and exact output-file semantics; no renderer or arbitrary path access crosses IPC.
- Focused validation: Fixture PDF and report output, cancel/failure/oversize cases, missing Chromium state, selected-source freshness, wrong-window invoke denial, and browser route regression.
- Current evidence: bounded fact-sheet and logbook-update PDF preparation, native-only artifact cache, one-shot Save/discard, renderer detection, stale-options rejection and shared cancellation are implemented. Real macOS Chrome and negative boundary tests pass; see the desktop capability matrix. Real Linux renderer tests pass on both architectures. Multi-project report and live native permission/dialog checks remain open.
- Handoff: Record renderer and artifact evidence, remove ABW-46, and make ABW-47 ready.

## ABW-47 — Export PowerPoint and remaining native formats

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-46 native artifact boundary implemented; manual acceptance deferred
- Exact write set: `README.md`, `ARCHITECTURE.md`, `crates/acorn-host/src/command/export.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/build-linux.sh`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/export.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/export.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: native export format contract
- Outcome: Add PPTX export/report plus applicable DOCX, BagIt, CFF, JSON, JSON-LD, JSONL, Markdown, RDF/XML, Turtle, YAML, and ZON outputs from the existing CLI format contract. Keep format-specific inputs, artifact naming and binary/text save behavior explicit; never present an unsupported format as complete.
- Focused validation: One golden artifact per format family, PPTX structure/openability, malformed source, cancellation, destination collision, size bounds and source/CLI equivalence; matrix records any host-only prerequisite.
- Current evidence: synthetic CLI probes succeed for DOCX updates, CFF, JSON/JSONL, Markdown, YAML and ZON. PowerPoint now accepts an explicit reference deck through a native picker, and its real CLI fixture generates valid OOXML; JSON-LD/RDF/XML/Turtle fail for the probe fixture. BagIt requires a directory workflow. Nine offered native formats are implemented and verified on macOS plus both Linux architectures. The shared frontend smoke covers PDF readiness, source/options freshness, cancelled Save/discard, DOCX cutoff handling and PowerPoint reference cancellation/retry. Package and renderer evidence is in `crates/acorn-desktop/acceptance/linux.md`; directory exports, linked-data conversion choices and multi-project reports remain open.
- Handoff: Record the supported format/renderer matrix and remove ABW-47.

## ABW-48 — Store desktop credentials with explicit scope

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-45
- Exact write set: `Cargo.lock`, `crates/acorn-desktop/Cargo.toml`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/scripts/desktop-credential-save.js` (new), `crates/acorn-web/assets/scripts/desktop-credential-status.js` (new), `crates/acorn-web/assets/scripts/desktop-credential-delete.js` (new), `crates/acorn-web/src/script/lint.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/README.md`, `README.md`, `ARCHITECTURE.md`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/credentials.rs` (new), `crates/acorn-desktop/src/commands/credentials.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/credentials.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/linux.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: native protected-store and secret IPC
- Outcome: Add masked save/replace/delete/status controls for provider-host PATs and named daemon/agent/endpoint profiles using an OS-protected user store. Keep secrets out of workspace persistence, companion arguments, process output, logs, errors and agent context; expose only scoped handles to later host operations.
- Focused validation: Per-profile isolation, delete/restart, unavailable protected store, wrong-host/agent use, redaction and negative IPC tests on macOS/Linux; native Windows Credential Manager lifecycle and use move to ABW-13; browser sessionStorage behavior remains independent.
- Current evidence: scoped keyring storage and masked consent/save/replace/delete/status UI are implemented. Nine default native tests, strict native/WASM Clippy, fixed-script inventory and production-CSP smoke pass. Real macOS Keychain and x86-64/ARM64 Linux Secret Service tests prove fresh-process reopen, replace and delete; isolated Linux unavailable-store behavior and both Linux package integrity checks pass. Explicit Endpoint profiles now apply to Oakley endpoint chat and MCP HTTP requests; ACP retains its native authentication. Live packaged IPC/permission acceptance remains deferred.
- Handoff: Record store backend and platform prerequisites, remove ABW-48, and make remote/agent integration eligible.

## ABW-49 — Expose local checks and diagnostics

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 boundary implemented; owner authorized execution ahead of deferred acceptance
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/check/execution.rs` (new), `crates/acorn-cli/tests/check.rs`, `CommandLineHelp.md`, `crates/acorn-desktop/README.md`, `README.md`, `crates/acorn-host/src/command.rs`, `crates/acorn-host/src/command/local.rs` (new), `crates/acorn-host/src/command/local/regression.rs` (new), `crates/acorn-desktop/build-linux.sh`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/local.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/local.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: local diagnostic command contract
- Outcome: Run explicit `check` and read-only `doctor` workflows on selected local content or app diagnostics through the fixed companion. Expose all CLI check categories supported by the selected standard (Schema, Link, Prose, Quality, Compute, FAIR, Readability, Crosswalk), real category skip selection, and CLI-equivalent findings and executed/skipped/unsupported states. Link checks use the native companion with explicit offline and website-check controls; do not silently omit them because browser WASM cannot perform host network checks. Show missing tool prerequisites, progress and cancellation without automatically fixing or exposing an ambient working directory.
- Active contract: finish repeatable category/network/prerequisite fixtures and preserve opt-in `check --output json-report` with versioned category execution metadata; preserve the existing `--output json` shape and execution behavior. The desktop pinned companion selects the richer report.
- Current evidence: selected-text checks, all eight category controls with standard capability filtering, explicit content-bound network/website consent, native existing-Vale selection, offline read-only diagnostics, shared cancellation and stale-selection rejection are implemented. Completed reports now retain the checked source and options, label the original filename and hide findings after selection, content or setting changes. Real companion tests cover schema findings, ZON source staging and skip-all nonexecution. The production-CSP smoke also verifies every native picker extension against workspace acceptance. The opt-in version-1 `json-report` output now preserves per-standard category execution states and skip reasons, and desktop selects it. Integration tests prove unchanged legacy JSON findings/fixes, eight category records, offline Link skips and skip-all nonexecution. A real CLI probe also covers all eight category states across all 13 desktop standards; a local HTTP fixture proves online Link execution and zero requests for offline, disabled-website and explicit-skip modes. Persistent real-companion fixtures now verify expected RAD Quality/FAIR/Readability findings, invalid Schema, Compute execution, unsupported Crosswalk, Link 404 and zero-request skip modes, and synthetic Vale findings and missing prerequisites. Native dialogs, broader per-standard golden findings and packaged acceptance remain open.
- Focused validation: CLI-equivalent fixture findings and category statuses for every category on supported standards, including a local HTTP link fixture, offline/disabled website checks, actual skip nonexecution, absent Vale or other prerequisite, wrong source, timeout, oversized output, cancellation and forged-command rejection.
- Handoff: Record diagnostic parity rows, remove ABW-49, and make ABW-50 ready.

## ABW-50 — Review local creation and mutation workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-49 and ABW-12
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/local.rs`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/local.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: reviewed local write contract
- Outcome: Add the host-only local creation, `format`, `link`, SWHID, check-fix and doctor-fix rows with typed selection, dry run or diff preview where mutation is possible, explicit confirmation, source freshness and bounded artifact destinations. Pure in-memory equivalents continue to use WASM; integration provisioning from `create mcp/runner/bot/secret` belongs to ABW-58.
- Focused validation: Per-command fixture results, denied/stale/changed source, cancel, selected-root confinement, preview versus applied bytes, rollback on failure, and no arbitrary path or command invocation.
- Handoff: Record row-level local parity, remove ABW-50, and make ABW-51 ready.

## ABW-51 — Add consented repository and intake workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-48 and ABW-45
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/repository.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/repository.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: desktop source and network authority
- Outcome: Expose the existing host `download`, `gather`, API-spec `import`, and intake stage/inspect/apply/export/deliver/run rows through explicit source, destination, provider, host and scope selection. Use existing ACORN repository/authorization policy through the companion; never share a saved token with another host or persist downloaded content without user choice. Model metadata import belongs to ABW-52.
- Focused validation: Offline, private/public source, wrong-host token, redirect, cancellation, partial download, input/output bounds and CLI-equivalent fixture outcomes; consent shown before network access.
- Handoff: Record provider and offline evidence, remove ABW-51, and make ABW-52 ready.

## ABW-52 — Manage native model assets and configuration

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-48 and ABW-45
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/model.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/model.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: model acquisition and native configuration
- Outcome: Add user-started model and Needle download/verification, model metadata import, Chromium/Vale prerequisite acquisition, and `sync` setup using the existing ACORN host policy, with license/size/destination disclosure, progress, cancellation and cleanup. Do not start inference or fetch assets at app launch.
- Focused validation: Fake registry and cached assets, checksum/license refusal, quota, offline, cancel/partial cleanup, per-prerequisite readiness, exact destination and no credential or arbitrary command leak.
- Handoff: Record supported model/profile rows and remove ABW-52.

## ABW-53 — Manage acornd on macOS and Linux

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45, accepted local daemon CLI and Linux/macOS registration; no concurrent daemon CLI/service owner
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/daemon.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/daemon.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: daemon control adapter
- Platform scope: macOS/Linux service adapters and shared controls; Windows adaptation and ACDW-13/26 evidence belong to deferred ABW-76 and do not gate this phase.
- Outcome: Present authenticated local health/status/history and explicit run/pause/resume/reload plus install/start/stop/uninstall only where the acornd plan has implemented that host manager. Use its CLI/client and protected local token; never implement a second scheduler or silently install/start the service.
- Focused validation: Absent/stopped/unauthorized daemon, bounded history, job control and lifecycle fixtures, failure rollback, secret redaction, offline local loopback and native service-manager evidence per available OS.
- Handoff: Record ACD version/host dependency, remove ABW-53, and leave unavailable OS rows open for native acceptance.

## ABW-70 — Show GitLab bot status in desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-11, ABW-48, and GBO-02 in the [bot live-status plan](../gitlab-bot-live-status.md), coordinated by the [SSE bot observability epic](../sse-bot-observability.md)
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/bot.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/bot.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/bot.rs` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: desktop bot observation bridge and shared dashboard UI
- Outcome: Add an opt-in named bot connection and a dashboard with current status, poll/processed counts, worker state, last error, and a clear reconnect/stale state. The native bridge holds the scoped credential; the webview receives only bounded status data. Keep local `acornd` lifecycle and job controls under ABW-53; do not imply GitLab bot control from an SSE subscription.
- Focused validation: Mock bot feed and state snapshot, unavailable/unauthorized host, reconnect, stale data, cancellation, secret redaction, and typed bridge isolation tests.
- Handoff: Record desktop connection and status evidence, remove ABW-70, and pass the shared view to ABW-71.

## ABW-71 — Enable read-only bot status in hosted web

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-70 and accepted GBO-02 browser access and origin contract
- Exact write set: `crates/acorn-web/src/bot.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/scripts/pages-smoke.mjs`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: browser bot connection and shared dashboard UI
- Outcome: Reuse the status dashboard for an explicitly configured, authorized bot origin. Show unsupported origin/CORS, expired access, disconnect, and stale-state feedback. Keep hosted web read-only and retain ordinary offline tools without a bot connection.
- Focused validation: Mock authenticated cross-origin stream, forbidden origin, reconnect with fresh snapshot, no URL secret, offline and no-connection Pages smokes.
- Handoff: Record hosted-origin and privacy evidence, then remove ABW-71.

## ABW-54 — Connect configured agents and named endpoints

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: configured ACP/MCP/endpoint adapter contracts remain available. November 28 owner override permits the bounded native Oakley metadata-chat slice alongside ABW-11; the broader companion matrix and manual native acceptance remain unfinished.
- Exact write set: `crates/acorn-host/src/command.rs` (new), `crates/acorn-host/src/command/agent.rs` (new), `crates/acorn-host/src/command/agent/regression.rs` (new), `crates/acorn-desktop/src/credentials.rs`, `crates/acorn-web/src/host/credentials.rs`, `crates/acorn-desktop/build-linux.sh`, `crates/acorn-desktop/README.md`, `ARCHITECTURE.md`, `progress.md`, `crates/acorn-host/Cargo.toml`, `crates/acorn-host/src/lib.rs`, `crates/acorn-web/src/desktop_chat.rs` (new), `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs` (new), `crates/acorn-web/assets/app.css`, `crates/acorn-desktop/stage-companion.py` (new), `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/agent.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/agent.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: desktop agent transport and consent
- Outcome: Expose configured `infer`/Ask, ACP and named endpoint sessions with explicit target, content sharing, bounded turns/results, cancellation, offline and mutation policy. Preserve agent provenance; never treat model text or an MCP description as native authority. ACK owns its distinct conversational RAD review panel.
- Focused validation: Fake ACP/endpoint transports, wrong profile/host, refusal, timeout, malformed result, cancellation, denied mutation, no selected-file transfer before consent, and no reusable path or Tauri handle in agent context.
- Current evidence: explicit Chat completions/Responses endpoints use exact origin/profile credentials and content-bound consent; offline mode permits loopback endpoints only. Real-companion fixtures verify both wire formats, refusal, malformed replies, provenance, scoped bearer credentials and cancellation. ACP retains native agent authentication. Arbitrary prompts and one-shot Needle routing remain open.
- Handoff: Record supported profiles and transport evidence, keep deferred native acceptance and unavailable external agents explicit. Outbound MCP is split into ABW-75 to retain a separate five-hour transport slice.

## ABW-75 — Expose configured outbound MCP tools

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 companion boundary and ABW-48 protected storage implemented; owner authorized ABW-54 transport follow-up ahead of manual acceptance
- Exact write set: `crates/acorn-host/src/command.rs`, `crates/acorn-host/src/command/mcp.rs` (new), `crates/acorn-host/src/command/mcp/tests.rs` (new), `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/mcp.rs` (new), `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/mcp.rs` (new), `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/src/script/lint.rs`, `crates/acorn-web/assets/scripts/desktop-mcp.js` (new), `crates/acorn-web/scripts/desktop-chat-smoke.mjs`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `ARCHITECTURE.md`, `progress.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: desktop outbound MCP transport and consent
- Outcome: List and invoke named tools from explicitly selected trusted MCP configuration through the pinned companion. Preserve the CLI's server/tool allowlists, offline policy and mutation denial, bounded inputs/results, content-sharing confirmation and cancellation. No arbitrary command or caller filesystem path crosses IPC.
- Focused validation: fake MCP transport with list/call, denied tool and mutation, wrong configuration identity, malformed output, timeout/cancellation, offline refusal and browser isolation.
- Current evidence: native configuration snapshots, read-only allowlisted list/call, explicit scoped credentials, offline policy, bounded results and cancellation are implemented. Real-companion HTTP and local-process fixtures and production-CSP browser smoke pass. Live packaged dialog/provider acceptance remains deferred.
- Handoff: preserve transport evidence, then remove ABW-75 after acceptance; include this contract in ABW-56.

## ABW-55 — Control opt-in local ACORN protocol servers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 and ABW-48
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/server.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/server.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: inbound service lifecycle
- Outcome: Offer explicit start/stop/status for supported ACORN `serve` MCP, RPC, gRPC and bot modes through the fixed companion, with loopback default, authenticated/non-loopback policy, visible bind address and clean shutdown. The shared UI's manual tools never depend on a running server.
- Focused validation: No listener before consent, bind/auth refusal, address collision, status/cancel/exit, bounded logs, redacted token and process cleanup; remote/bot prerequisites remain visible and unavailable without configuration.
- Handoff: Record accepted protocol modes and remove ABW-55.

## ABW-57 — Review and run native Rhai extensions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45, ABW-48, and ABW-50; accepted executable-hook manifest policy
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/extension.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/extension.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: selected-script trust and extension-effect contract
- Outcome: Offer `exec check-safe`, manifest and hook checks, then bounded `exec check` on an explicitly selected script and input. Require a separate trust decision, effect preview and confirmation for `exec automation`; preserve the CLI's trusted-local-script distinction, cancellation and output limits without granting the webview a generic script or process primitive.
- Focused validation: Static and manifest fixtures, denied manifest, script/input freshness, timeout and resource limits, extension error redaction, automation refusal and confirmation, mutation preview, wrong-window denial and no script evaluation before consent.
- Handoff: Record extension policy and fixture equivalence, then remove ABW-57.

## ABW-58 — Provision native integration resources

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 and ABW-48; configured GitLab and container prerequisites when applicable
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/provision.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/provision.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: integration provisioning and external mutation consent
- Outcome: Expose reviewed `create mcp`, `create runner`, `create bot` and `create secret` workflows through typed forms. Show generated configuration or target changes before applying them, require explicit authorization for GitLab/container mutations, and keep generated secrets in protected storage or the user's explicit clipboard action.
- Focused validation: CLI-equivalent generated artifacts, absent Docker/GitLab, wrong-host credential, refused deployment, idempotent retry, secret redaction, clipboard failure, cancellation and no network or container action before consent.
- Handoff: Record per-resource outcome and prerequisite evidence, then remove ABW-58.

## ABW-59 — Publish reviewed native reports

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45, ABW-47, and ABW-48; configured GitLab publication target
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/report.rs` (new), `crates/acorn-desktop/src/tests.rs`, `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/report.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: report artifact and publication authority
- Outcome: Preview the bounded artifacts, commit/source identity, time range and immutable GitLab package target represented by `acorn report`; require an explicit publish action with a matching protected credential. Separate local artifact preview from external publication and show the final package identity and failure state.
- Focused validation: Fixture report equivalence, missing or wrong-host token, changed source/commit, package collision, retry, upload failure, cancellation, redaction and proof that preview produces no remote write.
- Handoff: Record artifact and target evidence, then remove ABW-59.

## ABW-56 — Accept the desktop host capability matrix

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-46 through ABW-55, ABW-57 through ABW-59, ABW-75, ABW-22, and ABW-17; accepted versioned companion and native host prerequisites
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/src/tests.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/tests.rs` (new), `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: complete desktop capability acceptance
- Platform scope: shared fixtures and macOS/Linux host evidence. Record Windows rows as owner-deferred under ABW-13/76/77; no Windows host, Windows daemon or Windows publication prerequisite gates this phase.
- Outcome: Reconcile each host-only CLI/service row and each `CheckCategory`/standard pair with a reachable typed desktop workflow, an explicitly recorded shared-UI equivalent such as `tui`, or an evidenced unsupported/platform-prerequisite state; prove exact frontend/skill/companion version and digest, browser isolation, negative IPC cases, offline baseline, and no silent capability omissions. Link and other host checks must run through the accepted companion when their prerequisites are met. Preserve OS-specific live evidence for ABW-13/14/15 rather than claiming it from fixtures.
- Focused validation: `cargo test -p acorn-desktop`, `cargo test -p acorn-host`, `cargo check -p acorn-desktop`, focused web host-view tests, matrix-to-command and category/standard inventory checks (including Link execution and `--skip` nonexecution), local `cargo tauri build --no-bundle`, capability/CSP inspection and `git diff --check`.
- Handoff: Remove ABW-56 only with row-level evidence and hand the shared matrix and platform-specific evidence to ABW-14/15 and later deferred ABW-13; missing prerequisite or oversized row remains an explicit bounded phase.


## ABW-14 — Accept the local macOS desktop bundle

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-08 and ABW-56; authorized macOS Apple Silicon or x86_64 host with current Tauri prerequisites
- Exact write set: `crates/acorn-desktop/tauri.macos.conf.json` (new), `crates/acorn-desktop/acceptance/macos.md` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: macOS Tauri bundle acceptance
- Outcome: Produce and launch an unsigned local macOS application bundle, prove shared UI plus the complete ABW-56 host capability matrix under the system webview, and record OS, architecture, WebKit, artifact, companion, size, capability, and offline evidence without claiming signing, notarization, or App Store readiness. ABW-09 owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build --bundles app`; launch/quarantine limitation smoke for the local app bundle; complete ten-tool, geospatial and ABW-56 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows including security-scoped selection, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes and artifact paths without committing generated bundles.
- Handoff: Remove ABW-14 and retain the dated macOS evidence in `crates/acorn-desktop/acceptance/macos.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## ABW-15 — Accept the local Linux desktop bundle

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: full acceptance follows ABW-08 and ABW-56. November 28 owner override authorizes the current desktop MVP build on Oklahoma (x86_64) and Dante (ARM64), with manual acceptance afterward.
- Exact write set: `crates/acorn-desktop/Dockerfile.linux` (new), `crates/acorn-desktop/build-linux.sh` (new), `crates/acorn-desktop/verify-linux.sh` (new), `crates/acorn-desktop/stage-companion.py`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/tauri.linux.conf.json` (new), `crates/acorn-desktop/acceptance/linux.md` (new), `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: Linux Tauri bundle acceptance
- Outcome: Produce and launch one unsigned local Linux bundle, prove shared UI plus the complete ABW-56 host capability matrix under WebKitGTK, and record distribution, architecture, WebKitGTK, artifact, companion, size, capability, and offline evidence without claiming repository, package-manager, or store publication. ABW-09 owns native accessibility acceptance.
- Focused validation: Native `cargo tauri build` for the selected local bundle type; clean launch/removal smoke; complete ten-tool, geospatial and ABW-56 host capability matrix; theme toggle/system reset, Driver.js tour, notification, icon, footer, offline Resium/Cesium assets and ROR markers/table, forced WebGL fallback, file/folder open/cancel/partial/error and save flows, nested tree selection, symlink exclusion, offline, console, network, capability-negative, and actual WebMCP-support checks; record hashes, dynamic-library prerequisites, and artifact paths without committing generated bundles.
- Handoff: Remove ABW-15 and retain the dated Linux evidence in `crates/acorn-desktop/acceptance/linux.md`. Defects outside the write set open a bounded repair phase; a missing authorized host keeps this phase blocked.

## ABW-09 — Accept browser, macOS and Linux accessibility and workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-08, accepted Home/chrome and manual-tool/folder/WebMCP matrices, ABW-14/15, ABW-22/23/25/26/27/30/31, ABW-36, ABW-56, ABW-69, and ABW-72; dashboard layout is accepted
- Exact write set: `Makefile`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/macos.md`, `crates/acorn-desktop/acceptance/linux.md`, `docs/src/packages/acorn-web.md`, `docs/src/packages/acorn-desktop.md` (new), `docs/src/SUMMARY.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: final browser/native acceptance and wiki retirement
- Outcome: Execute the browser/macOS/Linux accessibility matrix after all route, map, and bundle phases land; record dated browser/OS/webview/assistive-technology evidence and every unavailable row without inferring a pass. Publish copy/paste browser and Tauri development/build workflows, including the coordinated Dioxus/Vite hot-reload loop, supported hot-reload versus full-reload boundaries, deterministic watcher shutdown, local serving and local-bundle prerequisites, static-host base paths, privacy and capability boundaries, Portfolio and supported-tool behavior, desktop host capability matrix and companion/renderer/service/agent prerequisites, WebMCP behavior, geospatial data/provenance/no-network behavior, ROR refresh procedure, browser/native evidence, measured WASM/map/dataset and bundle sizes, published install/update/removal commands, skill compatibility and rollback, signing/notarization status, and brand-token guidance; add stable focused Make targets; run final integration gates; hand final retirement to ABW-78 while Windows work remains deferred.
- Focused validation: Clean focused and release Dioxus builds; `cargo test -p acorn-web`; `cargo check -p acorn-web --target wasm32-unknown-unknown`; run the documented `make web-dev` and `cargo tauri dev` hot-reload smokes and confirm watcher cleanup; `npm ci && npm test && npm run build` from `crates/acorn-web/geospatial`; deterministic ROR-index regeneration/digest check; `cargo test -p acorn-host --features fs`; `cargo test -p acorn-desktop`; `cargo check -p acorn-desktop`; dependency-tree checks for every forbidden edge in the crate-boundary contract; local `cargo tauri build --no-bundle`; inspect retained macOS/Linux native and Debian/AppImage/Homebrew evidence; verify Windows channels remain explicitly deferred; verify source/CLI/browser/desktop/published skill hashes, manifest versions, upgrade/rollback/removal checks and Install availability metadata; `make test-webmcp`; `make test-webmcp-package`; `make build-wasm`; `make lint`; `make test`; `make check-wasm`; documentation build and link check; `git diff --check`; planning-wiki validation; verify generated files remain under ignored build output and no HMR client, React Refresh preamble, loopback URL, development-only CSP source, ion token, unapproved brand asset, signing material, or secret is committed.
- Accessibility validation: Execute the Browser matrix at desktop, phone portrait, and phone landscape with keyboard-only route, form, editor, result, folder-tree, Portfolio, geospatial table, CZML picker/status/clear, drawer, tour, copy, and download flows; inspect semantics and accessible names, visible focus and focus return, skip link and heading focus, status and result announcements with an observable screen reader, 200% zoom, reduced motion, contrast, no color-only state, and automated accessibility checks. Repeat applicable keyboard, zoom, focus, announcement, and semantic rows in the retained macOS/WebKit and Linux/WebKitGTK bundles on their native hosts. Record exact versions, fixture, outcome, and unavailable rows in the browser README and native acceptance files. A defect outside this phase's write set opens a bounded repair phase; ABW-09 remains open until its accessibility matrix and final gates pass.
- Handoff: Preserve browser/macOS/Linux evidence and remove ABW-09 when its scoped gates pass. Windows accessibility stays with ABW-77; ABW-78 handles final plan retirement.

## ABW-36 — Accept mirrored GitHub Pages and HTTPS

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: a successful workflow build on the GitHub mirror and a provisioned Pages certificate; access to the hosted preview and its deployment record
- Exact write set: `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/index.md`; external system: `jhwohlgemuth/acorn` GitHub Actions and Pages
- Primary integration lock: hosted browser deployment acceptance
- Outcome: Verify the first mirrored GitHub Pages deployment, anonymous route refresh, asset loading, and HTTPS enforcement against the actual hosted origin. Mirror run 43971897844 reached the browser smoke but timed out because WebMCP setup ran before its status element mounted. Waiting for that element and adding timeout diagnostics repaired the failure locally: `make web-test-pages WEB_BASE_PATH=/acorn` passed on November 16. The repaired workflow still needs to reach the mirror; hosted deployment and HTTPS remain unverified.
- Focused validation: Inspect the mirror commit and deployment result, open the live direct tool route, confirm HTTPS/certificate state and unexpected request count, and record the deployed revision and result.
- Handoff: Record live hosted evidence in the README, remove ABW-36, or retain the exact mirror/certificate blocker without holding local development acceptance.

# Deferred Windows-host phases

All phases in this group are blocked by the owner's Windows deferral, regardless
of host availability. Resume only on explicit instruction. The order is ABW-76 →
ABW-13, then ABW-77 accessibility and ABW-24 → ABW-28/29 publication. Retain the
five-hour budget for each phase; any oversized repair becomes its own bounded
phase. macOS/Linux and shared work do not depend on completion of this group.

## ABW-76 — Connect the Windows daemon service adapter

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; authorized native Windows host; ABW-53 shared controls and accepted ACDW-13 registration plus ACDW-26 local control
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
- Prerequisites: owner explicitly resumes Windows work; ABW-13 and ABW-23; authorized native Windows release host, Windows publisher/package identity, signing identity and runner access, public release access and authorized Scoop bucket destination
- Exact write set: `crates/acorn-desktop/tauri.windows.conf.json`, `crates/acorn-desktop/release/contract.md`, `packaging/applications.json`, `crates/acorn-desktop/release/windows.ps1` (new), `crates/acorn-desktop/acceptance/windows-release.md` (new), `.gitlab-ci.yml`, `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public desktop release origin frozen by ABW-23
- Primary integration lock: Windows desktop release publication
- Outcome: Complete the Windows release identities, runner/signing and Scoop bucket verification deferred from ABW-23, then build/sign/publish a Windows installer for WinGet and a complete signed desktop archive for Scoop, with versioned URLs, SHA-256 sidecars and matching frontend/skill metadata. Preserve the current CLI package and PATH behavior.
- Focused validation: Signature and timestamp verification; anonymous download/hash check; clean installer and archive launch on each declared architecture; WebView2 prerequisites; offline tool/skill and native-dialog smoke; upgrade/rollback/removal and coexistence with installed CLI; complete resource coverage.
- Handoff: Remove ABW-24 after recording public artifact and installed-app evidence; release ABW-28/29. Missing signing, hosts or publication access remain explicit blockers.

## ABW-28 — Publish the desktop app through WinGet

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-24; collision-checked publisher/package ID from ABW-24; authorized submission account and native Windows host; upstream review completion is external waiting
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/winget/` (new, generated versioned manifest set), `crates/acorn-desktop/acceptance/winget.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: `microsoft/winget-pkgs`
- Primary integration lock: WinGet desktop package publication
- Outcome: Generate validated version/installer/locale manifests against the signed release bytes, submit them to WinGet and establish public installability of the ACORN GUI with correct silent install, upgrade and uninstall metadata.
- Focused validation: `winget validate` on the manifest set; local-manifest installation before submission; after acceptance refresh the public source, find the exact ID/version, install/launch/upgrade/uninstall and verify app/skill version plus preservation of the standalone CLI. Record submission URL, accepted revision and public source result.
- Install metadata: activate only this channel in the ABW-31 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove ABW-28 only after public-source installation succeeds. A submitted or pending PR remains incomplete and blocked on upstream acceptance; preserve the exact next check without claiming publication.

## ABW-29 — Publish the desktop app through Scoop

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner explicitly resumes Windows work; ABW-24; authorized maintainer-owned public bucket frozen by ABW-24; native Windows host
- Exact write set: `packaging/applications.json`, `crates/acorn-web/src/skill.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-desktop/release/scoop/acorn-desktop.json` (new), `crates/acorn-desktop/acceptance/scoop.md` (new), `.wiki/features/acorn-browser-workspace/index.md`; external system: ACORN public Scoop bucket frozen by ABW-24
- Primary integration lock: Scoop desktop package publication
- Outcome: Publish an architecture-aware desktop manifest for the complete Windows archive, verified SHA-256 values, GUI shortcut, WebView2 prerequisite and pinned update metadata. Keep executable shims distinct from `acorn` and avoid scripts that edit user agent folders.
- Focused validation: Manifest/schema validation and update detection; add the public bucket on a clean Windows account, install, launch, update and uninstall; check published hashes, app/skill version, offline operations, resource paths, shortcut cleanup and preservation of CLI/exported skills.
- Install metadata: activate only this channel in the ABW-31 shared route after public lifecycle checks; verify its displayed version, architecture, URL and hash against the accepted bytes.
- Handoff: Remove ABW-29 after public bucket installation and lifecycle evidence are recorded; document bucket add and exact package commands without claiming Scoop main/extras admission.

# Final retirement after both tracks

## ABW-78 — Retire the completed browser and desktop plan

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: ABW-09 and ABW-13/24/28/29/76/77 accepted; no other executable outcomes remain. Owner-deferred Windows work prevents retirement but does not block independent implementation or acceptance.
- Exact write set: `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/acorn-browser-workspace/` (delete after preserving durable requirements/evidence), `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: ABW evidence and plan retirement
- Outcome: Verify that both platform tracks preserve their accepted commands, capability and accessibility evidence, publication metadata, skill lifecycle and compatibility requirements in durable product documentation; then delete the completed plan and its index/network/lane entries.
- Focused validation: Audit remaining phases and dated evidence, documentation links and release-channel metadata; run planning-wiki validation and `git diff --check`. Deferred/unverified rows cannot be counted as accepted.
- Handoff: Retire ABW only after all retained outcomes are accepted or the owner explicitly removes them from scope.
