---
type: Plan
title: Add an optional USWDS theme to the ACORN browser workspace
description: Add a selectable, persistent USWDS-inspired browser appearance grounded in official design tokens and component guidance, with accessible states across the existing workspace.
created: "2026-11-23"
updated: "2026-12-01"
difficulty: high
impact: medium
package: [acorn-web]
tags: [browser, theme, uswds, accessibility, design-system]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-web/assets/effects.js and app.css`, `design-system catalog`, `parity/cross-engine scripts`, `browser README`; overlapping history through `b8579271` and the existing uncommitted tree. USWDS implementation and automated browser evidence exist. USW-05 retains actual screen-reader announcements and live-map keyboard observation. No active implementation is underway and no accessibility pass is inferred from source or an accessibility tree. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal and boundary

Add **USWDS** (the U.S. Web Design System; “USDWS” in the request appears to be a transposition) as a fourth appearance choice in the Dioxus browser workspace. It is an opt-in light appearance. Retain Dark, Light, and System as existing choices and defaults. Apply the new appearance to shared chrome, forms, tables, cards, results, overlays, the code editor, and embedded map controls where ACORN owns their styling. Preserve routes, data, operations, and the current light/dark appearance.

First establish an **ACORN browser design system** describing the components actually in use today. Publish it as a standalone static test website with a visual specimen for each component family and state, alongside a machine-readable catalog. This is the current-state reference against which USWDS styling is mapped and reviewed. It must be useful without starting Dioxus, loading WASM, or accessing a network.

This is a **USWDS-informed theme for ACORN**, not a claim that the entire application implements official USWDS components or meets federal conformance requirements. The linked [designer guide](https://designsystem.digital.gov/documentation/getting-started-for-designers/) points to official Figma/Sketch kits, live component HTML, design tokens, and component-specific accessibility notes. Use those as the visual and behavioral reference. The [developer guide](https://designsystem.digital.gov/documentation/getting-started-for-developers/) describes installing and compiling USWDS Sass; decide whether a scoped, pinned Sass build is justified in USW-01 before changing dependencies. A token translation into existing CSS is the initial implementation path because the current browser build has one app stylesheet and no USWDS pipeline. If fidelity requires the actual package, document its version, license, asset weight, and build integration in a revised bounded phase before adoption.

The terminal theme picker, report/PDF/PPTX templates, public documentation site, and any UI framework replacement are outside this plan. Do not add a government banner, agency identifier, or claim of official endorsement to an ACORN research tool merely to make it look federal. Keep the current brand and task content; adapt the style of appropriate controls.

# Current evidence

The USWDS named theme, bundled icons/artwork, production styling and component catalog are implemented. The [workspace guide](../../crates/acorn-web/README.md), catalog, `assets/effects.test.mjs`, map tests and browser smoke scripts preserve token mappings, exceptions, offline behavior and earlier automated evidence. Existing Dark/Light and Grid preferences remain regression boundaries.

USW-05 retains observed screen-reader announcements on representative forms, editor, navigation, drawer and map controls, plus live-map keyboard behavior. The earlier VoiceOver attempt did not yield observable spoken output; source/accessibility-tree inspection is not that acceptance. No implementation lock is held while waiting for this manual session.

# Design contract

0. **Current ACORN catalog.** Inventory every current browser component family and its meaningful variants/states, with route/source ownership and accessible behavior. Build `crates/acorn-web/design-system/index.html` as a navigable, responsive, static specimen site using the real app stylesheet and a small catalog-only layout sheet; `components.json` is its stable machine-readable index with a top-level schema version. Each catalog item has a unique ID shared by the JSON record, HTML section, and test selector; a name, category, source path and line/symbol locator, production CSS selector, variants/states, semantic role/accessible name, keyboard expectations, and specimen anchor. Include both existing light and dark rendered modes, with a theme switch that can later expose the USWDS mode without rebuilding the catalog. Group shared primitives (type/color/spacing, icon, button/link, input/select/textarea, status/badge/alert, card/table, navigation/tabs, dialog/drawer), composite route patterns (workspace tree, Portfolio tiles/list, results/charts, editor diagnostics, map controls), and empty/loading/error/disabled/focus states. For complex live widgets, provide a static representative shell plus a clearly labeled link to the production smoke fixture; do not imply a static specimen proves its interactive behavior. Static examples use synthetic, nonprivate text/data. The page must work when served from the crate root over a simple static server and from a local file where feasible; no Dioxus/WASM, external font, network fetch, or separate CSS copy is required. Document how a person browses/compares specimens and how a test runner reads/selects them.
1. **Reference and mapping.** Pin a USWDS 3 release and record the official source URL, token keys, resolved values, and target ACORN roles in a compact mapping table: canvas/surface, primary/action/link, text/muted, border, focus, success/warning/error, selected/hover/disabled, and chart series. Include type family/size/line height, spacing, radius, and button/input/table patterns. Record deliberate ACORN exceptions. Prefer local fonts/assets only after license and bundle review; use documented fallbacks. Do not copy a generic color palette and call it USWDS.
2. **Theme state.** Use `uswds` as the stable stored, DOM, and preview URL value. Treat render mode as a named value rather than a dark boolean. `System` continues to resolve to light/dark according to the operating system; USWDS never changes with that preference. A saved USWDS choice survives reload and route changes; URL override is temporary. Invalid stored/URL values retain existing fallback. Reset removes the saved choice. Show an unlinked 🇺🇸 flag followed by a USWDS text link to the official homepage in place of the header light/dark toggle while USWDS is rendered; use Settings to choose another appearance. The toggle remains available with an accurate accessible name and state in Dark and Light.
3. **Scope styles.** Activate via `[data-theme=uswds]` on the existing workspace and document root. Build on existing role variables where possible; explicitly audit hard-coded colors and light-only rules. Scope any USWDS styles so baseline themes and external widgets remain stable. Preserve focus order, native controls, reduced-motion behavior, editor diagnostics, alert meaning, chart data equivalents, and map attribution. Avoid a global reset, duplicate stylesheet, or new network dependency.
4. **Meaningful validation.** Test normal, hover, focus, selected, disabled, busy, error, and success states. Measure text/control contrast and visible focus against the chosen WCAG AA criteria, including ACORN-specific badges and charts; verify labels, keyboard actions, 390px mobile, 200% zoom, reduced motion, and browser engines. Manual assistive-technology review is a separate acceptance observation, not inferred from passing automated checks.

# Dependencies and decisions

- USW-00–04 are implemented and accepted in the current worktree. USW-05 holds final manual accessibility acceptance and plan retirement. Shared browser files remain under the browser UI/style lock until acceptance closes.
- Share the browser UI/style lock with [browser workspace](acorn-browser-workspace/index.md), [Grid design previews](grid-design-previews.md), [browser performance](../refactors/browser-performance.md), and [frontend build quality](../testing/frontend-build-quality.md). Coordinate exact write sets before touching active web files. SCU's visual parity baseline applies to existing light/dark; its screenshots should use an explicit theme and exclude the new opt-in state from its zero-difference claim. MTH must preserve the `uswds` preference contract and existing appearance while migrating theme packaging.
- No dependency on ABW-19 hosted private-provider acceptance, desktop creation, or the shadcn component migration. Final local acceptance uses synthetic data and a built Pages artifact. Recheck static asset size against existing browser performance budgets; a future hosted publication remains ABW's owner.

# Acceptance criteria

- The current ACORN catalog covers every browser component family and meaningful state discovered in the source inventory. Every JSON record resolves to exactly one HTML specimen with a stable selector and production source locator; every HTML specimen has a corresponding JSON record. The static site loads offline, shows existing light/dark specimens at desktop and mobile widths, and has no broken local asset links. Human reviewers can inspect it; machine consumers can enumerate components/states and capture a named specimen without scraping prose.
- A documented token/component mapping cites the pinned official USWDS sources, identifies every adapted ACORN surface and exception, and records whether packaged Sass was declined or adopted with evidence.
- Settings chooses USWDS, announces the selected mode, persists it, and restores it before first paint; URL override, reset, system preference, and header toggle/text link visibility follow the design contract. Existing dark/light behavior and screenshots stay stable.
- Shared and specialized views show consistent USWDS styling without unreadable hard-coded states or broken chart/diagnostic distinctions. No package or asset is fetched at runtime solely for the theme.
- Focused unit and browser checks pass, including all four preference modes, root and `/acorn/` builds, mobile and zoom states, and a documented manual keyboard/screen-reader review. Record any unresolved accessibility defect as a bounded repair phase before claiming acceptance.
- `make web-check`, `make web-build`, `make web-test-pages`, and relevant focused JS/map checks pass on a stable tree; inspect CSS/asset size and first-paint behavior. Run broader gates only after shared browser edits settle.

# Execution phases

## USW-05 — Accept accessibility, build, and user documentation

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: stable shared browser tree
- Exact write set: `crates/acorn-web/README.md`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `.wiki/features/uswds-browser-theme.md`
- Primary integration lock: browser theme acceptance
- Outcome: Complete the screen-reader announcement review on representative forms, editor, navigation, dialogs, and map controls, and the live-map keyboard row. Record actual results, then retire the plan if the acceptance criteria hold. The full named-mode/browser matrix, user documentation, and available native Chrome keyboard rows are recorded above.
- Focused validation: `make web-check`, `make web-build`, `make web-test-pages`, focused JS/map tests, root and `/acorn/` smoke, CSS/asset-size comparison, and manual mobile/200%-zoom/keyboard/assistive-technology pass.
- Handoff: If all acceptance criteria hold, preserve durable details in README/tests and retire this plan and its index/network/lane entries. If a concrete defect remains, add a bounded repair phase with its exact write set.
