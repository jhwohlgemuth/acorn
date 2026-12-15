---
type: Plan
title: "Modular web and desktop themes with complete Retro settings coverage"
description: "Keep the Dioxus UI, migrate all themes to automatic package discovery with screenshot-proven parity, and deliver Retro across every settings control."
created: "2026-11-30"
updated: "2026-12-15"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop]
tags: [themes, design-system, accessibility, storybook, os:macos, os:linux]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: current `crates/acorn-web/assets/{app.css,effects.js}`, `src/ui.rs`, `main.rs`, `index.html`, geospatial bridge, 19-family component catalog, 151-story Storybook, generated artwork staging, `build.rs`, and recent UI changes through 2026-12-07. Theme IDs and styles still remain registered across separate consumers and there is no generated package-discovery registry. Retro is now a production-selectable hard-coded appearance with local artwork and substantial scoped CSS, so the plan's older premise that Retro does not yet exist is stale. No MTH package extraction or required immutable before/after matrix is recorded. Source, current behavior tests and documentation were inspected; no new visual baseline or migration run was performed.

## 2026-12-09 viability and difficulty assessment

**Viability: high for modular themes, but the original plan must change starting conditions.** The current CSS and JS already show that a semantic token/cascade migration is feasible, and the Storybook/catalog provides much more coverage than was available when MTH was drafted. A generated theme registry remains a sound target.

**Difficulty: high, not medium.**

- `app.css` is now a large production stylesheet with broad selectors and extensive theme-specific state rules, including many light/Retro/USWDS shared selectors.
- Retro has moved from proposal to an actual hard-coded production appearance, with picker, boot, favicon/icon, banner, Oakley and route-specific treatment.
- The theme contract is duplicated across `index.html`, `effects.js`, Dioxus picker/branding, Storybook preview, geospatial consumers, and asset staging.
- Storybook is synthetic HTML plus production CSS. It is useful for visual contract review but cannot supply production Dioxus interaction or prove native parity.
- No MTH baseline was frozen before recent Retro and UI changes. The correct pre-refactor baseline is the current stable implementation captured now, not a reconstructed November state.
- The requested near-pixel-perfect matrix remains the dominant cost and scheduling risk. Code package extraction is smaller than preserving every route/control/state across existing themes and native hosts.
- MTH remains useful only as the theme package/discovery/preservation work. Publication to other apps is a separate concern and now belongs to [Publish the ACORN workspace design system](../published-workspace-design-system.md).

**Updated estimate:** 60–110 active hours. The lower bound assumes MTH-01 captures a manageable matrix and no visual defects. The upper bound reflects baseline recapture, three browser engines, packaged native captures, extraction from the expanded stylesheet, and parallel UI drift. MTH can proceed, but it should be treated as a high-difficulty, acceptance-heavy migration rather than a small Retro packaging task.

MTH-01 must rebaseline the **current** production appearances, including Retro as a current-state row. Existing-theme preservation remains mandatory. Retro-specific “add package and activate preview” wording must be revised to “extract and validate the already active hard-coded appearance” so completed production behavior is not described as future implementation.

# Outcome and authority

Make a theme a versioned, locally bundled presentation artifact. Adding a theme should require a new theme directory, generation and review, without edits to route components, theme-name conditionals, settings markup or Storybook theme lists. Web and desktop consume the same artifact.

**UI ownership:** retain Rust/Dioxus components, routing, reactive state and event handlers. The owner cancelled the full React/shadcn migration on November 30. MTH introduces no replacement frontend, React shell, Tailwind reset, second WASM runtime or speculative framework adapter. Existing JavaScript effects, CodeMirror, graph rendering and the bounded React/Resium map retain their current responsibilities. Rust changes are limited to registry consumption and measured styling hooks in existing components; theme packages contain no component implementations.

**Mandatory migration scope:** ACORN Dark (`dark`), ACORN Light (`light`), USWDS (`uswds`) and Grid (`grid`, including Tron, Clu, Quorra, Rinzler/hot-pink and Neon accents) must all move to the same automatically discovered package workflow as Retro. Leaving existing themes on a hard-coded legacy path does not satisfy this plan. Preserve `system` resolution, aliases, saved IDs, independent syntax choices and branding. Existing themes are behavior-preserving refactors, not redesigns.

**Mandatory visual-preservation requirement:** capture and freeze extensive production screenshots before refactoring any existing theme or shared theme machinery. Accept each migrated theme only against its matched before screenshots under the [visual regression contract](visual-regression.md). The baseline covers pages, every settings section, component states, overlays and specialized surfaces, not a few representative landing pages. Capture and compare separately for each browser/native environment. No baseline captures or migrated-theme acceptance have been completed by this planning update.

The owner requested assessment and a plan, not implementation. The Field Terminal/Retro implementation now exists in production source and Storybook, but its complete settings/native acceptance and package migration are not evidenced by MTH. The catalog and composed workflows supplement, but do not replace, production route coverage.

**Mandatory owner requirement:** Retro must theme every control inside every page's settings sections. This includes nested, conditional, result-dependent, empty, disabled, invalid, selected and expanded/collapsed states, plus desktop-only and Oakley settings. A top-level Settings page or generic control gallery is insufficient. The [settings coverage contract](settings-coverage.md) is part of acceptance.

Keep the implementation ID `retro`; use **Retro** in the picker, with **Field Terminal** as the design's descriptive name. The proposed first version is light-only. A dark Retro variant is a separate design decision. Do not replace application layout or workflow with the mockup's simplified shell. OS-owned title bars, file pickers, credential prompts and system menus retain native rendering; controls that launch them are covered.

# Inspected evidence — November 30, 2026

Baseline: `b8579271` plus the current dirty worktree. Concurrent frontend, desktop and planning changes exist; recheck all write sets before implementation. November 29 is the recorded portfolio-wide currency review, current for this planning session.

| Verified source | Consequence |
| --- | --- |
| `crates/acorn-desktop/tauri.conf.json:8–20` builds `web-pages` and consumes `target/dx/acorn-web/release/web/public`. | One shared theme implementation can reach both products; native verification is still separate. |
| `crates/acorn-web/assets/app.css:1–85` has base variables, hard-coded primary/danger styling, appearance-specific branding, icons and pixel Oakley. The file has 1,813 physical lines in this snapshot, many compressed. | The palette is partly modular already; shape, state colors and assets need a common contract. Physical CSS line counts understate declarations. |
| `crates/acorn-web/index.html:19–54` validates theme IDs and initializes loader colors before the app. | Theme discovery must cover startup, URL selection and the loading screen, not only runtime CSS. |
| `crates/acorn-web/assets/effects.js:186–221,308–342` repeats ID lists, labels, favicon selection and Grid behavior; it persists `acorn.theme.v1` and separate syntax/accent choices. | Centralize metadata while preserving preference precedence, storage keys and cross-window synchronization. |
| `crates/acorn-web/src/ui.rs:206–242,717–754,1773–1905` has fixed-width choice bars, an OFF/ON wrapper, explicit theme tiles and conditional tool settings. | Settings cannot be covered by generic input/button overrides alone; monospace labels and selected-indicator geometry require inspection. |
| `crates/acorn-web/assets/app.css:241–261,328–336,545–547` styles selection pseudo-elements, filter chips and disclosure indicators. | Theme the indicator, text, focus and selected background together; retain meaningful geometry and hit targets. |
| `crates/acorn-web/geospatial/src/bridge.ts` has a hard-coded theme union and runtime allowlist; `geospatial/src/map.css` mixes inherited tokens and hard-coded controls. | A production CSS appearance is incomplete if specialized consumers retain independent allowlists. |
| `crates/acorn-web/assets/app.css` has independent syntax overrides and broad light/Retro/USWDS selectors; `editor/editor.js` uses class-based syntax highlighting. | Reuse the existing editor and CSS token mechanism while preserving Retro's active scheme and all explicit syntax preferences. |
| `crates/acorn-web/design-system/storybook/.storybook/preview.js` currently lists five production appearances; `design-system/components.json` still lists three. | Registry duplication has increased rather than converged as production added Retro. |
| `src/results/mod.rs`, `research_graph.rs`, `workspace.rs`, `desktop_chat/mod.rs` and `src/host/` render additional settings families. | Acceptance needs route, section, control and state coverage, including sections only rendered after results or native availability. |
| `crates/acorn-web/build.rs` already stages local generated assets; `src/main.rs:186` loads the common stylesheet. | A deterministic build-time discovery step fits the existing local asset pipeline. |
| `src/main.rs` composes Dioxus state/router and `src/ui.rs:206–242` renders choices and handles changes in Rust. | Keep that ownership; generated Rust descriptors feed the existing picker while CSS supplies presentation. |

Inspected tests include theme persistence/URL override/syntax cases in `assets/effects.test.mjs`, map allowlist tests in `geospatial/tests/bridge.test.mjs`, and existing Storybook/browser smoke entrypoints. They were not rerun during this assessment. Prior prototype interaction checks establish only isolated mockup behavior, not production readiness.

# Recommendation and effort

Reassessment after the owner decision: this remains a viable, worthwhile Dioxus refactor. Use declarative bundled theme packages plus one generated registry. Retain existing component implementations and add the missing semantic styling hooks once. Do not introduce a runtime plugin loader, remote theme marketplace, per-theme executable JavaScript or a component tree per theme.

Planning estimates for one developer familiar with this repository, including focused checks and the newly requested settings coverage:

| Approach | Active effort | Approximate authored change |
| --- | --- | --- |
| Add Retro through current hard-coded seams | 12–20 hours | 300–700 lines of CSS/wiring/tests across roughly 10–15 files; future themes still require repeated edits. |
| Dioxus modular foundation, migrate every existing theme with extensive before/after screenshot acceptance, complete Retro and verify settings | 60–100 hours | Roughly 1,500–2,800 new or substantively changed lines across 25–40 files, plus relocated CSS, generated output and baseline image assets. |
| Later theme using the established contract and existing asset styles | 4–10 hours | Usually 3–5 authored files and about 100–300 lines of manifest/tokens/limited overrides; no app component edits. Review and acceptance remain necessary. |

These are estimates, not measured implementation costs. Exclude design approval wait, build queues, unavailable native hosts, release signing/publication and new component behavior. Re-estimate after MTH-01 and the registry proof. Unexpected accessibility or cross-engine defects get bounded repair phases. A new layout, new control behavior, novel animation system or icon implementation is not a cheap token-only theme.

Dropping the frontend migration removes a separate rewrite; the previous MTH estimate already excluded it, so there is no equivalent saving to subtract from MTH. The revised upper allowance covers earlier build/watch integration and separate USWDS/Grid extraction. Twenty-one initial phases are scheduling bounds, not a guarantee that the full matrix fits 105 hours. The census must split any oversized capture, settings or acceptance phase before execution; do not silently reduce coverage to meet an estimate.

The screenshot requirement adds an estimated 20–30 active hours to the previous modular estimate, primarily for deterministic fixtures, extensive baseline capture, native capture and difference triage. MTH-01 freezes and counts the matrix; if it cannot fit the allotted phases, split capture/acceptance by theme, route family or platform rather than reducing coverage. Image count and storage cost are outputs of that inventory, not arbitrary acceptance targets. The one-off Retro approach above does not satisfy the owner's now-required migration of existing themes.

# Artifact contract

Proposed authored layout under `crates/acorn-web/themes/`:

```text
contract.json
acorn-dark/theme.json, tokens.css
acorn-light/theme.json, tokens.css
grid/theme.json, tokens.css, overrides.css
uswds/theme.json, tokens.css, overrides.css
retro/theme.json, tokens.css, overrides.css, assets/
```

Directory names need not equal persisted IDs; preserve the existing `dark`, `light`, `grid`, `uswds` values. Each manifest declares a schema version, stable ID, display/group labels, light/dark color scheme, preview status, local asset references, default syntax treatment and existing icon/Oakley style capabilities. Grid's accent choices remain metadata. Existing optional effects use an explicit allowlist implemented by shared runtime code; packages supply no executable effects.

`tokens.css` is the sole authored source of token values. `contract.json` describes required semantic names and constraints without duplicating their values. Cover surfaces and paired text, borders, primary/secondary/destructive actions and their states, selection, focus, success/warning/error/info, typography, control/container radii, border widths, shadows, spacing hooks, syntax and chart/map UI roles. Native radio and range semantics remain intact; do not apply a universal zero-radius or shadow rule to every element.

`overrides.css` is optional and scoped to a theme root and documented component hooks. Use it for a visual treatment that cannot be expressed with existing tokens. Do not let it alter routing, hide required controls, redefine operation semantics or depend on incidental DOM nesting. New generic styling needs should expand the contract rather than accumulate page-specific overrides.

One deterministic generator discovers manifests and creates a registry for JavaScript/TypeScript, a small Rust descriptor table for the retained Dioxus settings renderer, and bundled styles/asset references. Use the same IDs and metadata for startup, settings previews, runtime selection, favicon/branding, map validation, catalog and Storybook. This is one contract with concrete existing consumers, not a generic rendering interface. Build-time discovery is not dynamic disk loading in a browser. Generated files are not manually edited.

Automatic detection must apply to existing and new packages alike. Adding, removing or changing a package is detected by generation and the development watcher; builds fail on stale/missing generated output. Do not retain separate hand-maintained IDs for existing themes, special-case picker markup, map unions, or catalog entries. The browser and packaged desktop consume the generated registry at runtime. Downloading/installing executable themes into a running released app is outside this workflow. Prove discovery by adding and removing a temporary fixture package with no handwritten application or registry edits.

Use an explicit resolved color-scheme attribute rather than asking whether a theme ID equals `light` or `uswds`. Propagate theme tokens to the document root as well as the workspace, and scope preview roots so isolated stories can show another theme. This covers portals, dialogs, loading UI and detached editor windows. Preserve explicit syntax choices; `auto` consumes the theme's defaults. Preserve `system` as preference behavior, not a fifth physical theme package.

Keep all assets local and usable under both `/` and `/acorn/`, including packaged/offline Tauri. Start with the current bundled-theme delivery model; measure CSS bytes and startup behavior before considering lazy loading. Native window styling, CLI/TUI themes and exported report styling are outside this contract.

Preserve current DOM and CSS cascade order during extraction. First package existing values and selectors without visual changes; then replace repeated literals with shared semantic tokens under screenshot checks. Theme-specific legacy treatment may live in scoped package overrides. Do not redesign existing themes merely to force identical token usage.

Wire directory discovery, asset staging and development regeneration before consumers depend on generated output. A clean checkout must generate before Rust asset expansion, map/editor builds and Storybook; theme folder additions/removals must trigger regeneration without restarting the watcher. The generator must publish consistent outputs, avoid rewriting unchanged bytes and reject incomplete packages. Prove root/subpath loading, offline Tauri assets and first paint before activation.

Storybook remains HTML/Vite and does not execute Dioxus. Use it for design review with the same generated theme assets; production Dioxus screenshots and interaction checks are the acceptance source. Do not build a second component library solely to make theme stories interactive. Expose actual rendered states through fixtures and stable semantic locators where feasible.

# Retro specifics

Carry the reviewed direction: canvas `#c7d1a4`, panel `#d3dbb2`, reading surface `#e6ebd2`, selected surface `#bcc794`, ink `#2c3618`, heading `#1e2610`, border `#3d4a24`, secondary `#445026`, warning `#5b4a0c`, error `#7a2a1a`, information/focus `#24506b`. The prototype darkens secondary/amber ink from the Oakley reference. These are proposed values pending component review.

Square control/container corners, quiet single-pixel content rules, two-pixel action outlines, selective three-pixel hard shadows and existing pixel Oakley. Keep passive tables/cards visually quiet. Check paired text/background states, not isolated swatches. Avoid all-caps paragraph text and aggressive monospace compression. Decide readable-body typography during design review; fixed-width segmented controls may need a shared sizing correction after measurement.

# Dependencies and locks

MTH-01 can prepare review evidence; MTH-01A–01G establish immutable pre-refactor baselines. All applicable baseline rows must exist and pass capture-repeatability checks before MTH-02–08 may change shared theme presentation or discovery. Unavailable native hosts leave those rows pending and block their migration acceptance; a faithful frozen baseline build is retained so capture never relies on an already-refactored app. Product implementation requires a separate owner instruction and approval of the proposed controls, including the settings expansion. Existing ABW capabilities retain priority. All current shared CSS, effects, UI, map and build files have concurrent owners; claim one phase's exact write set before editing. Serialize shared frontend work with ABW, USW and ACK; CI/build wiring takes the existing CI/build lock. No blanket dependency on final ABW acceptance is introduced. MTH has no frontend-migration prerequisite or handoff.

Windows and Intel macOS remain owner-deferred in the existing portfolio. Native acceptance here covers macOS ARM64 and available Linux targets; Windows remains explicitly unverified. Native host availability and test data are prerequisites, not implied permission to access credentials or run live operations. Settings tests use local examples and mocked native responses for consequential controls.

# Acceptance

- Rust/Dioxus retains components, routing, reactive state and event handlers; no framework conversion or new domain/interaction bridge is required to add a theme.
- Every existing theme and Grid accent is a first-class discovered package; none remains dependent on a separate legacy registration or theme-specific application path. Automatic addition/removal and development regeneration are demonstrated.
- Each existing theme has a complete immutable before-image inventory and matching after/diff evidence under the visual regression contract. All required image pairs pass near-pixel-perfect checks and human difference review before that migrated theme is accepted. Missing snapshots, unexplained differences or auto-updated baselines fail acceptance.
- Existing appearances, saved IDs, `system`, URL overrides, Grid accents, explicit syntax selections and cross-tab/editor synchronization retain behavior.
- Retro is already selectable in normal application settings; MTH acceptance now means complete route/state coverage and package-owned presentation, not first activation.
- Every entry in the settings coverage contract has an observed themed state or an explicit not-applicable explanation. No undocumented skipped route or collapsed section is accepted.
- All controls and states in the component inventory are covered, including custom choice indicators, popovers, result filters, map controls, graph controls, nested native panels and Oakley settings.
- Theme additions require only a package directory and generation/verification; a temporary additional fixture theme proves settings, Storybook and map integration without handwritten app edits.
- Invalid manifests/unknown IDs have a tested fallback or build error; missing required tokens/assets fail generation. Switching never leaves old-theme presentation attributes behind.
- Web root/subpath and packaged desktop use the same registry, local assets and CSS. First paint, reload, offline use and editor popouts retain the selected appearance.
- Keyboard, contrast, forced colors, reduced motion, zoom and narrow layouts are checked against actual controls. Visual changes do not change native action authorization or stored data.

# Execution phases

## MTH-01 — Expand the design and freeze settings coverage

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Current route and control sources rechecked; no product implementation permission needed for design work
- Exact write set: this plan, `settings-coverage.md`, `visual-regression.md`, `_assets/retro-settings-review.html`, `_assets/retro-settings/`
- Primary integration lock: Retro design evidence
- Outcome: Complete the route/section/control/state manifest and extend the review design with real segmented choices, toggles, filters, nested native/Oakley sections and result-dependent settings. Enumerate and count the complete existing-theme before-screenshot matrix from `visual-regression.md`, including every Grid accent and capture environment. Decide Retro typography and active/disabled indicators explicitly.
- Focused validation: Every current route and conditional settings branch mapped to review specimens; keyboard/narrow-layout inspection of the expanded proposal; no production changes.
- Handoff: Owner-reviewable design and full coverage inventory. Product phases await design approval and implementation authorization.

## MTH-01A — Establish repeatable pre-refactor capture

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01 route/state matrix and chosen stable pre-refactor source snapshot; no product theme changes
- Exact write set: `crates/acorn-web/scripts/theme-visual-capture.mjs`, `crates/acorn-web/scripts/theme-visual-compare.mjs`, `crates/acorn-web/scripts/theme-visual.test.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/`, `_assets/visual-baseline/environment/`, `_assets/visual-baseline/fixtures/`, `_assets/visual-baseline/manifest.json`, `visual-regression.md`, this plan
- Primary integration lock: Theme visual baseline
- Outcome: Preserve a reproducible baseline build including the relevant dirty-worktree inputs; implement deterministic scene capture, comparator and before/after/diff reporting. Pin fixtures, environment, readiness, crop/mask rules and exact default tolerance. Verify actual native capture adapters are available; do not substitute browser rendering for a native webview.
- Focused validation: Three-repeat self-comparisons on representative normal and specialized scenes plus fixture-only negative checks for one-pixel movement, color, missing focus, wrapping and missing controls. No changed production CSS or rendering logic.
- Handoff: Stable capture protocol and frozen source/build/environment identifiers for every baseline family. Split unresolved capture infrastructure into bounded phases before migration begins.

## MTH-01B — Capture ACORN Dark and Light before images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A repeatable protocol and unmodified baseline build
- Exact write set: `_assets/visual-baseline/before/browser/dark/`, `_assets/visual-baseline/before/browser/light/`, `_assets/visual-baseline/reports/acorn.json`, `visual-regression.md`, this plan
- Primary integration lock: Theme visual baseline
- Outcome: Capture the complete Dark/Light route, settings, state, component, responsive and browser-engine matrix, including system resolution and syntax overrides. Review full-page/contact-sheet evidence and control crops for completeness.
- Focused validation: All enumerated images exist, load correctly, identify the intended state, repeat within the frozen noise contract and have source/environment/fixture hashes. No generic-dark or generic-light surrogate is allowed.
- Handoff: Immutable ACORN before references; missing/unstable scenes remain outstanding and block refactor start.

## MTH-01C — Capture Grid and every accent before images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A repeatable protocol and unmodified baseline build
- Exact write set: `_assets/visual-baseline/before/browser/grid/`, `_assets/visual-baseline/reports/grid.json`, `visual-regression.md`, this plan
- Primary integration lock: Theme visual baseline
- Outcome: Capture the complete Grid matrix for Tron, Clu, Quorra, Rinzler/hot-pink and Neon, including accent-specific branding, pixel Oakley, glow, selected/focus states, map controls and documented effect keyframes.
- Focused validation: Every accent has its own complete before references, stable repetitions and manifest linkage; one accent cannot stand in for the others.
- Handoff: Immutable Grid references; split by accent/route family if necessary rather than dropping coverage.

## MTH-01D — Capture USWDS before images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A repeatable protocol and unmodified baseline build
- Exact write set: `_assets/visual-baseline/before/browser/uswds/`, `_assets/visual-baseline/reports/uswds.json`, `visual-regression.md`, this plan
- Primary integration lock: Theme visual baseline
- Outcome: Capture the complete USWDS route/settings/state and browser matrix, including icon substitutions, typography, control geometry and specialized surface styling.
- Focused validation: Complete state/crop inventory, stable repetitions, no missing fonts or unresolved assets, and immutable per-image/source/environment hashes.
- Handoff: USWDS before references ready for package extraction comparison.

## MTH-01G — Capture active Retro browser images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A repeatable protocol and the same stable current-production baseline build
- Exact write set: `_assets/visual-baseline/before/browser/retro/`, `_assets/visual-baseline/reports/retro.json`, `settings-coverage.md`, `visual-regression.md`, this plan
- Primary integration lock: Theme visual baseline
- Outcome: Capture every route, settings/control state, specialized surface, responsive case, syntax choice and cross-window behavior for the already active Retro appearance before package extraction.
- Focused validation: Complete state/crop inventory, three stable repetitions, no missing assets, and immutable per-image/source/environment hashes.
- Handoff: Retro is now part of the frozen before matrix; package extraction must preserve current production behavior.

## MTH-01E — Capture packaged macOS before images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A protocol; reproducible unmodified macOS ARM64 baseline bundle and local fixture workspace
- Exact write set: `_assets/visual-baseline/before/macos/`, `_assets/visual-baseline/reports/macos.json`, `_assets/visual-baseline/environment/macos.json`, `visual-regression.md`, this plan; named external system: local unmodified ACORN macOS ARM64 baseline bundle
- Primary integration lock: Theme visual baseline
- Outcome: Capture every existing theme/accent on the actual native webview, including complete page/settings coverage, native-only branches, chat, editor/popouts, startup and supported window sizes. Separate app content from OS-owned chrome using fixed recorded boundaries.
- Focused validation: Same-bundle repeat captures and exact OS/webview/font/device-scale identity; browser screenshots cannot fill missing native rows.
- Handoff: Immutable macOS references tied to a preserved before bundle; unavailable host/scene remains a prerequisite.

## MTH-01F — Capture packaged Linux before images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A protocol; reproducible unmodified Linux baseline bundle, selected supported host and local fixture workspace
- Exact write set: `_assets/visual-baseline/before/linux/`, `_assets/visual-baseline/reports/linux.json`, `_assets/visual-baseline/environment/linux.json`, `visual-regression.md`, this plan; named external system: owner-provided Linux host running the unmodified ACORN baseline bundle
- Primary integration lock: Theme visual baseline
- Outcome: Capture every existing theme/accent and the full applicable settings/page/native-state matrix in the actual Linux webview, including fallback fonts and supported window sizes. Record the exact distribution, package and renderer.
- Focused validation: Complete per-theme native coverage and repeatability under the frozen protocol; no inference from macOS or browser images. Reconcile all baseline manifests before migration starts.
- Handoff: Immutable Linux before references; MTH-02 becomes eligible only when all required baseline families, owner design review and implementation authority are satisfied.

## MTH-02 — Establish deterministic theme packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01 accepted, MTH-01A–01G baseline matrix complete and frozen, and implementation authorized
- Exact write set: `crates/acorn-web/themes/contract.json`, `crates/acorn-web/themes/README.md`, `crates/acorn-web/themes/acorn-dark/`, `crates/acorn-web/themes/acorn-light/`, `crates/acorn-web/themes/grid/`, `crates/acorn-web/themes/uswds/`, `crates/acorn-web/themes/retro/`, `crates/acorn-web/scripts/build-themes.py`, `crates/acorn-web/scripts/test-build-themes.py`, `crates/acorn-web/assets/generated/themes/`, `crates/acorn-web/src/generated/themes.rs`, this plan
- Primary integration lock: Theme artifact contract
- Outcome: Define metadata and required tokens, establish manifests for Dark, Light, USWDS, Grid/every accent, and the already active Retro appearance from current values, then generate consistent local CSS, JS/TS and Rust descriptors without changing presentation. MTH-04/04A/04B and MTH-06 own lossless stylesheet extraction; this phase does not normalize the entire application CSS. Specify version errors, local asset validation and deterministic ordering. Do not hand-register existing packages as exceptions.
- Focused validation: Valid/invalid manifests, duplicate IDs, missing tokens/assets, path confinement and byte-stable regeneration; generated outputs can be built without remote resources.
- Handoff: A single source of truth ready for runtime integration.

## MTH-02A — Wire discovery into the existing build and watcher

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02; frozen before baselines and implementation authority; CI/build ownership available
- Exact write set: `Makefile`, `crates/acorn-web/build.rs`, `crates/acorn-web/Dioxus.toml`, `crates/acorn-web/scripts/build-themes.py`, `crates/acorn-web/scripts/test-build-themes.py`, `crates/acorn-web/themes/README.md`, generated theme outputs, this plan
- Primary integration lock: CI/build
- Outcome: Run discovery before existing Rust/map/Storybook consumers build; stage local assets and regenerate on package addition, removal and edits. Preserve existing release commands and renderer ownership. Avoid build loops and partial generated output.
- Focused validation: Clean generation, unchanged second run, invalid package rejection, and temporary fixture package add/edit/remove through the running development watcher; prove offline assets at root and subpath. Do not activate a fifth appearance.
- Handoff: Consumers can rely on generated metadata and assets during all following phases; final CI regression gating remains MTH-12.

## MTH-03 — Connect registry to startup and settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02A; shared frontend ownership available
- Exact write set: `crates/acorn-web/index.html`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/scripts/theme-runtime-smoke.mjs`, this plan
- Primary integration lock: Shared frontend theme runtime
- Outcome: Consume generated descriptors for boot/URL/storage choices, Dioxus picker rendering, labels, scheme, assets and existing effects. Retain Dioxus handlers, state and DOM semantics. Preserve old IDs and syntax/accent precedence; no new default theme.
- Focused validation: Existing theme preference tests plus invalid-ID, reload, boot and detached-window checks; compare changed entry surfaces with their frozen before images. No persistence migration unless current evidence demands one.
- Handoff: Existing themes selected from one registry with unchanged behavior.

## MTH-04 — Extract shared tokens and Dark/Light packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-03
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/contract.json`, the Dark, Light, Grid, USWDS and Retro package `tokens.css` and `overrides.css` files, `crates/acorn-web/assets/generated/themes/`, `crates/acorn-web/scripts/theme-contract.test.mjs`, this plan
- Primary integration lock: Shared frontend styles
- Outcome: Extract Dark/Light presentation and shared semantic hooks while preserving cascade, specificity and all five appearances. Keep USWDS/Grid/Retro values unchanged through compatibility aliases; their selector extraction belongs to MTH-04A/04B/06. Introduce only tokens needed by existing controls and the approved Retro design.
- Focused validation: Run the frozen existing-theme screenshot matrix for all affected routes, settings and components, including each Grid accent. Compare exact geometry/computed states and produce before/after/diff images; satisfy the visual regression contract rather than approving representative samples only. Also run token-completeness checks and CSS lint.
- Handoff: Generic control and surface styling driven by the contract.

## MTH-04A — Extract the USWDS theme without visual changes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04; frozen USWDS before images
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/uswds/`, `crates/acorn-web/assets/generated/themes/`, `crates/acorn-web/scripts/theme-contract.test.mjs`, this plan
- Primary integration lock: Shared frontend styles
- Outcome: Move USWDS-specific values and rules into its discovered package, preserving typography, icons, layout and state styling. Keep shared control behavior in Dioxus.
- Focused validation: All affected USWDS screenshots and Dark/Light/Grid regression scenes pass the frozen comparison contract; no changed preference or asset paths.
- Handoff: USWDS is fully package-owned with matched before/after evidence.

## MTH-04B — Extract Grid and all accent variants without visual changes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04A; frozen Grid before images for all five accents
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/grid/`, `crates/acorn-web/assets/generated/themes/`, `crates/acorn-web/scripts/theme-contract.test.mjs`, this plan
- Primary integration lock: Shared frontend styles
- Outcome: Move Grid-specific values and rules into its discovered package, preserving all accent metadata, artwork, indicators, glow and pixel Oakley treatment. Remove the superseded stylesheet definitions without altering shared interactions.
- Focused validation: All affected Grid/accent images and other-theme regression scenes pass the frozen contract; saved accent and syntax preferences remain unchanged.
- Handoff: Dark, Light, USWDS and Grid have package-owned styling; the already active Retro appearance is extracted in MTH-06 before specialized consumer integration closes.

## MTH-05 — Integrate specialized surfaces and previews

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04B
- Exact write set: `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/storybook/.storybook/preview.js`, `crates/acorn-web/design-system/storybook/story.js`, `crates/acorn-web/scripts/theme-contract.test.mjs`, this plan
- Primary integration lock: Theme consumer adapters
- Outcome: Replace the map's independent theme allowlist with the generated registry; connect map UI, automatic syntax and graph styling to semantic tokens. Derive preview options from the registry. Keep geographic imagery and explicit syntax choices intact.
- Focused validation: Map valid/unknown-theme tests, editor/popout syntax selection, graph readability and Storybook build; every changed specialized surface must match its frozen existing-theme screenshots. Theme selection and preview options come exclusively from discovery.
- Handoff: Specialized surfaces accept registered themes without new ID branches.

## MTH-06 — Extract the active Retro appearance into a package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-05 and accepted design
- Exact write set: `crates/acorn-web/themes/retro/`, `crates/acorn-web/assets/generated/themes/`, `crates/acorn-web/src/generated/themes.rs`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/scripts/retro-theme-smoke.mjs`, this plan
- Primary integration lock: Retro theme package
- Outcome: Extract the already active Retro palette, type, shapes, shadows, paired action/status states, syntax defaults, icon/banner and pixel assets into the package contract without changing current selection behavior. Keep the evidence/compatibility status separate from its existing production availability.
- Focused validation: Seventeen component families and five workflows, token contrasts, all state pairs and no runtime asset requests outside the application.
- Handoff: Reviewable package demonstrating the modular add-theme path.

## MTH-07 — Complete shared page settings controls

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-06 and the complete MTH-01 coverage inventory
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/scripts/theme-settings-coverage.json`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `settings-coverage.md`, this plan
- Primary integration lock: Shared frontend settings controls
- Outcome: Theme ChoiceField/ToggleField, vocabulary/metric/skip groups, filters/sort, search modifiers, numeric controls, code inputs, disclosures and indicators across tool/result/global settings. Address measured label clipping through shared styling hooks, retaining control semantics.
- Focused validation: Every shared settings control/state row mapped to a production specimen; focus/selected/disabled contrast, long labels, touch and reduced-motion behavior. Rerun frozen existing-theme control screenshots after any shared styling or sizing change; Retro-specific geometry cannot leak into migrated appearances.
- Handoff: Complete common settings coverage, with specialist rows explicitly remaining for MTH-08.

## MTH-08 — Complete specialized and native settings controls

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-07
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/scripts/theme-settings-coverage.json`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `settings-coverage.md`, this plan
- Primary integration lock: Shared frontend settings controls
- Outcome: Cover dashboard layout controls, graph entity/edge filters, map layer/provider/CZML controls, all host/native subsections and Oakley transport/model/context/permission settings. Use existing controls and fixture states, including unavailable capabilities.
- Focused validation: Every specialist inventory row exercised, with collapsed/expanded, busy and validation states; compare all affected existing-theme images against their before baselines. No live destructive actions or credentials required.
- Handoff: No unmapped application-owned settings control remains.

## MTH-09 — Verify browser and catalog coverage

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08
- Exact write set: `crates/acorn-web/scripts/theme-settings-smoke.mjs`, `crates/acorn-web/scripts/retro-theme-smoke.mjs`, `crates/acorn-web/design-system/storybook/test.mjs`, `crates/acorn-web/scripts/theme-settings-coverage.json`, `settings-coverage.md`, `visual-regression.md`, `_assets/browser-acceptance/`, `_assets/visual-baseline/comparisons/browser/`, this plan
- Primary integration lock: Theme browser acceptance
- Outcome: Check web root/subpath, fresh/reloaded/offline boot, cross-tab/editor behavior and the route-by-settings matrix. Accept each migrated existing theme and every accent only after all of its required before/after/diff comparisons pass; record per-theme verdicts. Add and remove a temporary fixture package to prove registry-driven discovery and preview coverage without app edits.
- Focused validation: Chromium, Firefox and WebKit where available; keyboard/focus, zoom, contrast, forced colors, reduced motion and 320/390/768/1280 px layouts. Record unavailable rows as pending, never passed.
- Handoff: Browser evidence plus an explicit bounded repair phase for any defect that cannot fit this slice.

## MTH-10 — Verify packaged macOS appearance

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; usable macOS ARM64 development bundle and local test workspace
- Exact write set: `_assets/macos-acceptance/`, `_assets/visual-baseline/comparisons/macos/`, `settings-coverage.md`, `visual-regression.md`, this plan; named external system: local ACORN macOS ARM64 development bundle
- Primary integration lock: Theme native acceptance
- Outcome: Compare every migrated existing theme/accent against MTH-01E's macOS before images and require near-pixel-perfect acceptance. Confirm the same Retro artifact in packaged WebKit, startup, native-only settings, chat, popup/editor windows and offline local assets. Visually inspect native control boundaries without attempting to replace them.
- Focused validation: Packaged app keyboard/zoom/layout and state matrix; record exact bundle revision and host. OS-owned dialogs assessed only for readable application entry controls.
- Handoff: macOS evidence, separate from signing or release publication.

## MTH-11 — Verify packaged Linux appearance

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; available Linux native development bundle and host
- Exact write set: `_assets/linux-acceptance/`, `_assets/visual-baseline/comparisons/linux/`, `settings-coverage.md`, `visual-regression.md`, this plan; named external system: owner-provided Linux ACORN test host
- Primary integration lock: Theme native acceptance
- Outcome: Compare every migrated existing theme/accent against MTH-01F's Linux before images and require near-pixel-perfect acceptance. Check actual Linux webview rendering, fallback fonts, settings controls, focus, scrolling and offline assets on the chosen supported package/host. Do not infer native success from Chromium screenshots.
- Focused validation: Same applicable settings matrix as macOS; record distribution, webview and bundle. Windows/Intel macOS remain deferred.
- Handoff: Linux evidence or an explicit host prerequisite; no false cross-platform completion.

## MTH-12 — Enforce regression gates and enable the accepted theme

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09/10/11 accepted; remaining design decisions resolved; stable shared tree and build ownership
- Exact write set: `Makefile`, `crates/acorn-web/build.rs`, `crates/acorn-web/Dioxus.toml`, `crates/acorn-web/themes/retro/theme.json`, `crates/acorn-web/themes/README.md`, `crates/acorn-web/README.md`, `crates/acorn-web/scripts/fixtures/theme-visual/`, `README.md`, `ARCHITECTURE.md`, generated theme outputs, this plan
- Primary integration lock: CI/build
- Outcome: Enforce the MTH-02A directory discovery/generation/drift checks and screenshot regression checks in normal development/release paths, verify watcher behavior under the complete package set, and preserve Retro's already available picker behavior without changing the user's default. Document authoring and baseline-review rules. Preserve baseline fixtures, images, hashes and accepted comparisons in durable repository test artifacts or an immutable artifact store before this plan is retired. All existing themes must already be accepted as discovered packages; retain the existing Dioxus release frontend.
- Focused validation: `make web-lint`, `make web-test`, Storybook build/checks, release `web-pages` root/subpath packaging; serialize applicable Rust formatting/Clippy/tests and portability gates with the integration owner. Final checks must demonstrate no per-theme application edits for the temporary fixture package.
- Handoff: Durable authoring/architecture documentation and verified theme. Retire this plan only after all remaining acceptance is satisfied; publication is separate work.
