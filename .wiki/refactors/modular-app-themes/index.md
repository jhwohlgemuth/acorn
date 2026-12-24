---
type: Plan
title: "Modular web and desktop themes with complete Retro settings coverage"
description: "Keep the Dioxus UI, migrate all themes to automatic package discovery with screenshot-proven parity, and deliver Retro across every settings control."
created: "2026-11-30"
updated: "2026-12-23"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop]
tags: [themes, design-system, accessibility, storybook, os:macos, os:linux, os:windows]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Adding or changing an ACORN theme takes one theme folder and a build, with no edits to routes, settings markup, startup code or Storybook. Dark, Light, USWDS, Grid and Retro all move to that system without visual change, and Retro then covers every settings control in the browser and desktop apps.

# Current evidence

Reviewed 2026-12-23 at `cca3b1bf` (clean tree) by source inspection. No capture, browser or native run was performed.

- **All five appearances are in production.** Retro is selectable in Settings and has its own [smoke test](../../../crates/acorn-web/scripts/retro-smoke.mjs). It is current behavior to preserve, not a proposal.
- **Theme IDs are written by hand in several consumers:** `crates/acorn-web/index.html` (startup), `assets/effects.js` (preferences, labels, favicon), `src/ui.rs` (`InfoPage` picker, `Shell` brand icons), `src/main.rs` (favicon links), `geospatial/src/bridge.ts` (type and allowlist), Storybook's `preview.js`, the catalog page and `design-system/build.mjs`.
- **LEAF already describes the themes.** The [design-system package](../../../crates/acorn-web/design-system/README.md) generates `tokens/tokens.css` and `themes/themes.json` from production `assets/app.css`, using a theme list written inside `build.mjs`. `make design-check` fails when the lists it compares disagree. This detects duplication; it does not remove it.
- **Theme styling is mixed into shared CSS.** `assets/app.css` has 3,098 lines. Lines naming a theme in a `data-theme` selector number 188 for USWDS, 159 for Retro, 104 for Grid and 103 for Light, with many lines naming several. Dark is the unqualified base. `geospatial/src/map.css` has a smaller set.
- **Light, Retro and USWDS share a selector group** that means "light color scheme" but lists theme names, so a new light theme would have to edit shared rules.
- **No theme package, generated registry or frozen screenshot baseline exists.** `scripts/component-parity.mjs` compares catalog screenshots with a 1% tolerance, which is too loose for this plan.
- **Startup reads the theme before first paint** in an inline script, so a registry must be available there without a network round trip.
- **Desktop uses the same web build.** Tauri consumes the release web output, so one theme implementation reaches both products. Native rendering still needs its own evidence.
- **Windows has no accepted desktop package yet.** The [capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md) records that, so a bundle must first be shown to build and launch. Windows uses WebView2, which [Playwright can drive](https://playwright.dev/docs/webview2) through a debugging port. This has not been tried with ACORN.

# Decisions

## Owner requirements

- Keep Rust and Dioxus components, routing, state and event handlers. The React and shadcn migration was cancelled on 2026-11-30 and must not return through this plan.
- Move every existing theme and Grid accent to the discovered package system. None stays on a hand-written path.
- Freeze production screenshots before changing shared theme code, and accept each theme only against them under the [visual regression contract](visual-regression.md).
- Theme every control in every settings section for Retro, as listed in the [settings coverage contract](settings-coverage.md).
- Product code changes start only after the owner authorizes them. Inventory, harness and capture work does not need that authorization because it changes no product behavior.

## Package contract

Each theme is a folder under `crates/acorn-web/themes/`, named by its saved ID:

```text
themes/
  schema.json
  README.md
  dark/theme.json, tokens.css
  light/theme.json, tokens.css
  grid/theme.json, tokens.css, overrides.css
  retro/theme.json, tokens.css, overrides.css
  uswds/theme.json, tokens.css, overrides.css
```

- `theme.json` declares schema version, ID, label, color scheme, accents, brand and favicon assets, default syntax treatment and optional effects from a fixed list. It holds no code.
- `tokens.css` is the only authored source of that theme's token values.
- `overrides.css` holds styling that tokens cannot express, scoped to the theme. It may not hide controls or change behavior.
- Shared rules select on a resolved `data-color-scheme` attribute, not on theme names.
- `system` stays a preference that resolves to `dark` or `light`. It is not a package.
- Artwork stays in `docs/src/_assets/`, the existing source of truth. Packages refer to it by path.

One generator, `crates/acorn-web/scripts/build-themes.mjs`, discovers the folders and writes these files:

| Output | Consumer |
| --- | --- |
| `crates/acorn-web/assets/themes/registry.js` | Startup and preferences |
| `crates/acorn-web/assets/themes/themes.css` | App, catalog page and Storybook |
| `crates/acorn-web/src/theme_registry.rs` | Dioxus picker and brand icons |
| `crates/acorn-web/geospatial/src/themes.ts` | Map bridge |

The outputs are tracked in Git, as LEAF's generated files are, so a clean checkout compiles and the catalog still opens as a local file. A `--check` mode fails on stale, missing or invalid output. `design-system/build.mjs` reads the same packages, so there is one theme list.

## Limits

- Preserve saved IDs, storage keys, URL overrides, the `gridcn` alias, accent and syntax preferences, and cross-window synchronization.
- Extract first and improve later. A visual correction is a separate owner-reviewed change with its own references.
- Retro stays light-only. The user's default theme does not change.
- Runtime theme installation, per-theme JavaScript, a second component library, lazy loading, CLI and TUI themes, report styling and native window chrome are out of scope.
- Native acceptance covers macOS ARM64, one supported Linux package and Windows 11 x86_64. The owner added Windows on 2026-12-23. Other architectures are not included and must not be reported as passed.
- Windows captures use an unsigned local bundle. They do not wait for the signing, accessibility or store phases of the [Windows desktop plan](../../features/acorn-browser-workspace/windows-desktop/index.md), which also owns packaging defects.

# Shared validation

Every phase that changes files under `crates/acorn-web/` runs these browser gates in addition to its focused checks. They follow the repository rule for browser workspace changes and do not stop local web servers.

```sh
make design-check
MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-pages WEB_BASE_PATH=/acorn
MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-test-pages WEB_BASE_PATH=/acorn
```

A visible or markup change also updates the matching specimen, recipe, story and changelog entry in LEAF.

# Acceptance criteria

- Adding and then removing a temporary theme folder updates startup, Settings, the map, Storybook and LEAF checks with no other authored edit.
- No hand-written theme list remains for startup, preferences, picker, favicon, map, Storybook or LEAF generation.
- Every existing appearance and Grid accent passes its complete before and after comparison in each required environment. Missing images, unexplained differences and refreshed baselines fail.
- Preferences, URL overrides, first paint, reload, offline use, editor windows and the map keep their current behavior at the root and `/acorn/` paths.
- Every row of the settings inventory has an accepted Retro state or a recorded reason that it does not apply.
- Invalid manifests, duplicate IDs, missing tokens and missing assets fail generation with a useful message.
- Keyboard use, contrast, forced colors, reduced motion, 200% zoom and narrow layouts are checked on the real controls.
- The authoring guide, regression gate and baseline evidence live outside `.wiki` before this plan is retired.

# Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| The screenshot matrix is larger than the capture phases can hold. | High | MTH-01 counts rows per capture phase before any capture. Oversized work becomes additional phases before it starts. |
| Other work changes the UI while the baseline is frozen. | High | Baselines name one clean commit. An unrelated visual change gets a new versioned reference captured from the old theme implementation. |
| Rule order changes when styles move between files. | High | Move one theme at a time, load generated CSS at a fixed point, and compare computed styles and images after each move. |
| macOS has no supported automation for the packaged webview. | Medium | MTH-01J proves a repeatable capture method before the macOS baseline depends on it. |
| A package change alters LEAF's public output before or after its first release. | Medium | MTH-02B requires unchanged generated LEAF files. |
| No Windows bundle has been accepted, so the Windows baseline may wait on packaging repairs. | High | MTH-01L starts only with a bundle that launches. MTH-02 and every later product phase wait for the Windows baseline, so check the bundle early. |

# Related plans

- [Publish the workspace design system](../published-workspace-design-system.md) owns LEAF releases. Its first release does not wait for this plan. Serialize MTH-02B and MTH-04 with WDS-08.
- [RevealJS presentations](../../features/revealjs-presentations.md) uses its own three deck themes and waits for these packages before adding Retro and Grid. Serialize `main.rs` and `effects.js` with it.
- [Browser performance](../browser-performance.md) and [frontend build quality](../../testing/frontend-build-quality.md) share `effects.js`, `Dioxus.toml`, `main.rs`, `ui.rs`, `bridge.ts` and CI files.
- The USWDS theme is complete. This plan preserves its appearance and preference contract, recorded in the [workspace guide](../../../crates/acorn-web/README.md#browser-appearance-and-component-catalog).
- [Windows desktop](../../features/acorn-browser-workspace/windows-desktop/index.md) owns the Windows bundle. MTH-01L needs one that launches, not full DWN-02 acceptance.
- [Browser Workspace](../../features/acorn-browser-workspace/index.md) owns desktop behavior and release acceptance.

# Execution phases

## MTH-01 — Freeze the theme and settings inventory

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/inventory.json`, `.wiki/refactors/modular-app-themes/settings-coverage.md`, `.wiki/refactors/modular-app-themes/index.md`
- Primary integration lock: Theme visual baseline
- Outcome: One machine-readable inventory lists every required scene by route, section, control, state, appearance, width and environment, with a row count for each capture phase.
- Focused validation: Every route, tool and settings container in source maps to a row or a recorded reason; the JSON parses; row counts are recorded and fit each capture phase; no product file changes.
- Handoff: Remove MTH-01 and mark MTH-01A ready. Add phases for any capture group whose count does not fit one window.

## MTH-01A — Build the browser capture harness

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01
- Exact write set: `crates/acorn-web/scripts/theme-visual-capture.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/scenes.mjs`
- Primary integration lock: Theme visual baseline
- Outcome: One command captures any inventory row from a release web build with fixed data, clock, fonts, viewport and motion.
- Focused validation: Three identical repeats of a form, a table, the graph, the map and an open settings section in Chromium, Firefox and WebKit; each image records its scene, build and environment.
- Handoff: Remove MTH-01A and mark MTH-01H ready.

## MTH-01H — Build the image comparator

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A
- Exact write set: `crates/acorn-web/scripts/theme-visual-compare.mjs`, `crates/acorn-web/scripts/theme-visual.test.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline.json`
- Primary integration lock: Theme visual baseline
- Outcome: A comparator accepts identical scenes and rejects any difference beyond the visual regression contract, with a difference image and report.
- Focused validation: `node --test crates/acorn-web/scripts/theme-visual.test.mjs`; it rejects a one-pixel shift, a color change, a missing focus outline, changed wrapping, a missing control and a size mismatch.
- Handoff: Remove MTH-01H. Record the clean baseline commit in `baseline.json`; every capture phase uses that commit.

## MTH-01B — Freeze the Dark and Light browser baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/dark.json`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/light.json`; image output in `target/theme-visual/before/`
- Primary integration lock: Theme visual baseline
- Outcome: Every Dark and Light browser row, including system resolution and syntax overrides, has a reviewed image and recorded hash.
- Focused validation: No missing inventory row, three stable repeats, and a reviewed contact sheet showing the intended state in each scene.
- Handoff: Remove MTH-01B.

## MTH-01C — Freeze the Grid browser baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/grid.json`; image output in `target/theme-visual/before/`
- Primary integration lock: Theme visual baseline
- Outcome: Every Grid browser row has a reviewed image and hash for each of the Tron, Clu, Quorra, Rinzler and Neon accents.
- Focused validation: No missing row for any accent, three stable repeats, fixed effect keyframes, and a reviewed contact sheet for each accent.
- Handoff: Remove MTH-01C.

## MTH-01D — Freeze the USWDS browser baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/uswds.json`; image output in `target/theme-visual/before/`
- Primary integration lock: Theme visual baseline
- Outcome: Every USWDS browser row, including its substituted icons and square controls, has a reviewed image and recorded hash.
- Focused validation: No missing inventory row, three stable repeats, no missing font or icon, and a reviewed contact sheet.
- Handoff: Remove MTH-01D.

## MTH-01G — Freeze the Retro browser baseline and gap list

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, `.wiki/refactors/modular-app-themes/settings-coverage.md`; image output in `target/theme-visual/before/`
- Primary integration lock: Theme visual baseline
- Outcome: Every Retro browser row has a reviewed image and hash, and each control that Retro misses or renders poorly is listed for owner review.
- Focused validation: No missing inventory row, three stable repeats, and one gap entry with scene, problem and proposed treatment for each defect.
- Handoff: Remove MTH-01G. Send the gap list to the owner; MTH-07 onward depends on the accepted list.

## MTH-01J — Prove repeatable macOS capture

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A; an available macOS ARM64 host
- Exact write set: `crates/acorn-web/scripts/theme-visual-macos.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/environments/macos.json`; named external system: the local ACORN macOS ARM64 bundle
- Primary integration lock: Theme native capture
- Outcome: A documented method captures application content from the packaged macOS webview repeatably and excludes system window chrome.
- Focused validation: Three identical repeats of a shared page and a desktop-only settings section; OS, webview, font and display scale are recorded.
- Handoff: Remove MTH-01J, or keep it blocked and record why no repeatable method exists.

## MTH-01E — Freeze the packaged macOS baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H, MTH-01J; a macOS bundle built from the baseline commit
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/macos.json`; image output in `target/theme-visual/before/`; named external system: the local ACORN macOS ARM64 bundle
- Primary integration lock: Theme native capture
- Outcome: Every macOS inventory row, including desktop-only settings, has a reviewed image and recorded hash.
- Focused validation: No missing native row, stable repeats from one bundle, and no browser image standing in for a native one.
- Handoff: Remove MTH-01E and keep the bundle digest in the baseline file.

## MTH-01K — Prove repeatable Linux capture

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A; an available supported Linux host
- Exact write set: `crates/acorn-web/scripts/theme-visual-linux.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/environments/linux.json`; named external system: the ACORN Linux desktop package on that host
- Primary integration lock: Theme native capture
- Outcome: A documented method captures application content from the packaged Linux webview repeatably.
- Focused validation: Three identical repeats of a shared page and a desktop-only settings section; distribution, package, webview and fonts are recorded.
- Handoff: Remove MTH-01K, or keep it blocked and record why no repeatable method exists.

## MTH-01F — Freeze the packaged Linux baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H, MTH-01K; a Linux package built from the baseline commit
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/linux.json`; image output in `target/theme-visual/before/`; named external system: the ACORN Linux desktop package on the recorded host
- Primary integration lock: Theme native capture
- Outcome: Every Linux inventory row, including desktop-only settings, has a reviewed image and recorded hash.
- Focused validation: No missing native row, stable repeats from one package, and no macOS or browser image standing in for a Linux one.
- Handoff: Remove MTH-01F and keep the package digest in the baseline file.

## MTH-01L — Prove repeatable Windows capture

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01A; an unsigned ACORN desktop bundle that launches on an available Windows 11 x86_64 host
- Exact write set: `crates/acorn-web/scripts/theme-visual-windows.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/environments/windows.json`; named external system: the local ACORN Windows x86_64 bundle
- Primary integration lock: Theme native capture
- Outcome: A documented method captures application content from the packaged Windows webview repeatably and excludes system window chrome.
- Focused validation: Three identical repeats of a shared page and a desktop-only settings section; Windows build, WebView2 version, fonts, text rendering and display scale are recorded; any debugging port is set only for the capture run, never in shipped configuration.
- Handoff: Remove MTH-01L, or keep it blocked and record why no repeatable method exists.

## MTH-01M — Freeze the packaged Windows baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01H, MTH-01L; a Windows x86_64 bundle built from the baseline commit
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/windows.json`; image output in `target/theme-visual/before/`; named external system: the local ACORN Windows x86_64 bundle
- Primary integration lock: Theme native capture
- Outcome: Every Windows inventory row, including desktop-only settings, has a reviewed image and recorded hash.
- Focused validation: No missing native row, stable repeats from one bundle and one WebView2 version, and no Chromium browser image standing in for a WebView2 one.
- Handoff: Remove MTH-01M and keep the bundle digest in the baseline file.

## MTH-02 — Generate a registry from theme packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01B, MTH-01C, MTH-01D, MTH-01G, MTH-01E, MTH-01F, MTH-01M; owner authorization for product changes
- Exact write set: `crates/acorn-web/themes/schema.json`, `crates/acorn-web/themes/README.md`, `crates/acorn-web/themes/dark/theme.json`, `crates/acorn-web/themes/light/theme.json`, `crates/acorn-web/themes/grid/theme.json`, `crates/acorn-web/themes/retro/theme.json`, `crates/acorn-web/themes/uswds/theme.json`, `crates/acorn-web/scripts/build-themes.mjs`, `crates/acorn-web/scripts/build-themes.test.mjs`, `crates/acorn-web/assets/themes/registry.js`, `crates/acorn-web/src/theme_registry.rs`, `crates/acorn-web/geospatial/src/themes.ts`
- Primary integration lock: Theme artifact contract
- Outcome: A deterministic generator turns the five discovered manifests into matching JavaScript, Rust and TypeScript descriptors.
- Focused validation: `node --test crates/acorn-web/scripts/build-themes.test.mjs`; byte-stable reruns, duplicate and invalid IDs, a missing asset, path escape, and descriptors equal to today's IDs, labels, accents and icons.
- Handoff: Remove MTH-02 and mark MTH-02A ready.

## MTH-02A — Run theme generation in builds and development

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02
- Exact write set: `Makefile`, `crates/acorn-web/Dioxus.toml`, `crates/acorn-web/scripts/dev.py`, `scripts/tests/test_web_dev.py`
- Primary integration lock: CI/build
- Outcome: Web checks fail on stale theme output, and the development server regenerates it when a theme folder is added, edited or removed.
- Focused validation: `python3 -m unittest discover -s scripts/tests -p 'test_web_dev.py'`; `make web-check` fails on a stale file and passes after generation; one edit causes one rebuild without a loop.
- Handoff: Remove MTH-02A and mark MTH-02B and MTH-03 ready.

## MTH-02B — Build LEAF from the theme packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02A
- Exact write set: `crates/acorn-web/design-system/build.mjs`, `crates/acorn-web/design-system/scripts/check-drift.mjs`, `crates/acorn-web/design-system/scripts/check-drift.test.mjs`, `crates/acorn-web/design-system/storybook/.storybook/preview.js`, `crates/acorn-web/design-system/README.md`
- Primary integration lock: workspace design-system release
- Outcome: LEAF generation and the Storybook theme menu take their theme list from the packages while the published files stay unchanged.
- Focused validation: `node crates/acorn-web/design-system/build.mjs` leaves `tokens/` and `themes/` byte-identical; `npm --prefix crates/acorn-web run test:design-system`; the browser gates.
- Handoff: Remove MTH-02B.

## MTH-03 — Start the app from the theme registry

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02A
- Exact write set: `crates/acorn-web/index.html`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`
- Primary integration lock: Shared frontend theme runtime
- Outcome: Startup, preferences, labels, favicon and the new color-scheme attribute come from the generated registry before first paint.
- Focused validation: `node --test crates/acorn-web/assets/effects.test.mjs`; saved, URL, alias, invalid, `system` and cross-window cases; loader and first-paint scenes match the baseline; the browser gates.
- Handoff: Remove MTH-03 and mark MTH-03A ready.

## MTH-03A — Render the theme picker from the registry

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-03
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/lib.rs` (module declaration only)
- Primary integration lock: Shared frontend theme runtime
- Outcome: The Settings theme picker, Grid accents and brand icons render from generated descriptors with unchanged markup and behavior.
- Focused validation: `cargo nextest run -p acorn-web`; `node crates/acorn-web/scripts/retro-smoke.mjs`; appearance settings and header scenes match the baseline; the browser gates.
- Handoff: Remove MTH-03A and mark MTH-04 ready.

## MTH-04 — Move token values into the packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02B, MTH-03A
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/dark/tokens.css`, `crates/acorn-web/themes/light/tokens.css`, `crates/acorn-web/themes/grid/tokens.css`, `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/uswds/tokens.css`, `crates/acorn-web/assets/themes/themes.css`, `crates/acorn-web/scripts/build-themes.mjs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/design-system/build.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/storybook/.storybook/preview.js`
- Primary integration lock: Shared frontend styles
- Outcome: Each theme's token values are authored once in its package and load in the app, catalog and Storybook with no computed-value change.
- Focused validation: `scripts/design-system-foundations.test.mjs` parity for all themes and accents; LEAF token files unchanged; every affected baseline scene passes; the browser gates.
- Handoff: Remove MTH-04 and mark MTH-04C ready.

## MTH-04C — Select shared light rules by color scheme

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/build.mjs`
- Primary integration lock: Shared frontend styles
- Outcome: Rules that mean "light color scheme" no longer list theme names, so a new light theme inherits them.
- Focused validation: Light, Retro and USWDS baseline scenes pass, Dark and Grid are unchanged, computed specificity order is preserved; the browser gates.
- Handoff: Remove MTH-04C and mark MTH-04A ready.

## MTH-04A — Move USWDS rules into its package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04C
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/uswds/overrides.css`, `crates/acorn-web/assets/themes/themes.css`
- Primary integration lock: Shared frontend styles
- Outcome: All USWDS-only workspace styling lives in its package with unchanged typography, icons and controls.
- Focused validation: No USWDS selector remains in `app.css`; every USWDS browser scene passes; a check of the other themes shows no difference; the browser gates.
- Handoff: Remove MTH-04A and mark MTH-04B ready.

## MTH-04B — Move Grid rules into its package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04A
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/grid/overrides.css`, `crates/acorn-web/assets/themes/themes.css`
- Primary integration lock: Shared frontend styles
- Outcome: All Grid-only workspace styling lives in its package with unchanged accents, glow and pixel artwork.
- Focused validation: No Grid selector remains in `app.css`; every browser scene for all five accents passes; a check of the other themes shows no difference; the browser gates.
- Handoff: Remove MTH-04B and mark MTH-06 ready.

## MTH-06 — Move Retro rules into its package

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-04B
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/assets/themes/themes.css`
- Primary integration lock: Shared frontend styles
- Outcome: All Retro-only workspace styling lives in its package with its current appearance unchanged.
- Focused validation: No Retro selector remains in `app.css`; every Retro browser scene passes before any gap is repaired; `node crates/acorn-web/scripts/retro-smoke.mjs`; the browser gates.
- Handoff: Remove MTH-06 and mark MTH-05 ready.

## MTH-05 — Theme the map from the registry

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-06
- Exact write set: `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`
- Primary integration lock: Shared frontend styles
- Outcome: The map accepts every registered theme and styles its controls from tokens and color scheme instead of its own theme list.
- Focused validation: `npm --prefix crates/acorn-web/geospatial test`; valid and invalid theme messages; every map control scene passes; imagery and attribution are unchanged; the browser gates.
- Handoff: Remove MTH-05.

## MTH-07 — Repair Retro in shared settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-05; the owner-accepted Retro gap list from the baseline review
- Exact write set: `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/assets/themes/themes.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`
- Primary integration lock: Retro theme package
- Outcome: Every control in global, tool and result settings has its accepted Retro treatment in every applicable state.
- Focused validation: Each shared gap entry has a new reviewed reference; Retro scenes without a gap entry are unchanged; other themes are untouched; the browser gates.
- Handoff: Remove MTH-07 and mark MTH-08 ready.

## MTH-08 — Repair Retro in graph, map, dashboard and Planning settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-07
- Exact write set: `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/assets/themes/themes.css`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`
- Primary integration lock: Retro theme package
- Outcome: Every graph, map, dashboard and Planning settings control has its accepted Retro treatment.
- Focused validation: Each specialized gap entry has a new reviewed reference, including empty and unavailable states; other scenes are unchanged; the browser gates.
- Handoff: Remove MTH-08 and mark MTH-08A ready.

## MTH-08A — Repair Retro in desktop host settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08
- Exact write set: `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/assets/themes/themes.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`
- Primary integration lock: Retro theme package
- Outcome: Every settings section under `src/host/` has its accepted Retro treatment, including unavailable, busy and error states.
- Focused validation: Each host gap entry has a new reviewed reference from mocked native responses; no real credential, publication, model or service action runs; the browser gates.
- Handoff: Remove MTH-08A and mark MTH-08B ready.

## MTH-08B — Repair Retro in Oakley and Bot settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08A
- Exact write set: `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/assets/themes/themes.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`
- Primary integration lock: Retro theme package
- Outcome: Oakley context, transport, model, permission and service-setup controls and all Bot settings have their accepted Retro treatment.
- Focused validation: Each remaining gap entry has a new reviewed reference; no inventory row is left without a Retro result; `node crates/acorn-web/scripts/desktop-chat-smoke.mjs`; the browser gates.
- Handoff: Remove MTH-08B and mark MTH-09, MTH-09A and MTH-09B ready.

## MTH-09 — Accept every theme in three browser engines

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08B
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/browser.json`; image output in `target/theme-visual/after/`
- Primary integration lock: Theme browser acceptance
- Outcome: Each appearance and Grid accent has a recorded pass or fail for its complete Chromium, Firefox and WebKit matrix.
- Focused validation: No missing after image, every nonzero difference reviewed by a person, and no baseline refreshed to obtain a pass.
- Handoff: Remove MTH-09. A failure becomes a new bounded repair phase.

## MTH-09A — Check themes under accessibility conditions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08B
- Exact write set: `crates/acorn-web/scripts/theme-conditions-smoke.mjs`, `crates/acorn-web/scripts/fixtures/theme-visual/results/conditions.json`
- Primary integration lock: Theme browser acceptance
- Outcome: Settings controls in every appearance stay usable by keyboard and under contrast, forced-colors, reduced-motion, zoom and narrow-width conditions.
- Focused validation: The new smoke test in Chromium, Firefox and WebKit at 320, 390, 768 and 1280 px and at 200% zoom; an unavailable condition is recorded as pending.
- Handoff: Remove MTH-09A. A failure becomes a new bounded repair phase.

## MTH-09B — Prove folder-only theme addition

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08B
- Exact write set: `crates/acorn-web/scripts/theme-package-smoke.mjs`, `crates/acorn-web/scripts/fixtures/theme-package/theme.json`, `crates/acorn-web/scripts/fixtures/theme-package/tokens.css`
- Primary integration lock: Theme browser acceptance
- Outcome: A test adds and removes a temporary theme and finds it in startup, Settings, the map and Storybook without another authored edit.
- Focused validation: Root and `/acorn/` builds, saved selection of a removed theme falling back safely, offline reload, and a clean `git status` after the test.
- Handoff: Remove MTH-09B.

## MTH-10 — Accept themes in the packaged macOS app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; a macOS ARM64 bundle of the accepted revision
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/macos.json`; image output in `target/theme-visual/after/`; named external system: the local ACORN macOS ARM64 bundle
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded result against the macOS baseline, including startup, editor windows, offline assets and desktop-only settings.
- Focused validation: Complete native comparison plus keyboard and zoom checks; bundle digest and host recorded; browser evidence is not reused.
- Handoff: Remove MTH-10. A failure becomes a new bounded repair phase.

## MTH-11 — Accept themes in the packaged Linux app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; a Linux package of the accepted revision on the recorded host
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/linux.json`; image output in `target/theme-visual/after/`; named external system: the ACORN Linux desktop package on the recorded host
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded result against the Linux baseline, including fallback fonts, focus, scrolling and desktop-only settings.
- Focused validation: Complete native comparison plus keyboard and zoom checks; package digest, distribution and webview recorded; macOS evidence is not reused.
- Handoff: Remove MTH-11. A failure becomes a new bounded repair phase.

## MTH-11A — Accept themes in the packaged Windows app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; a Windows x86_64 bundle of the accepted revision on the recorded host
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/windows.json`; image output in `target/theme-visual/after/`; named external system: the local ACORN Windows x86_64 bundle
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded result against the Windows baseline, including startup, editor windows, offline assets and desktop-only settings.
- Focused validation: Complete native comparison plus keyboard, zoom and Windows contrast-theme checks; bundle digest, Windows build and WebView2 version recorded and equal to the reference environment; Chromium evidence is not reused.
- Handoff: Remove MTH-11A. A failure becomes a new bounded repair phase.

## MTH-12 — Add the theme regression gate

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09, MTH-09A, MTH-09B
- Exact write set: `Makefile`, `.github/workflows/acorn-web-pages.yml`, `.gitlab-ci.yml`, `crates/acorn-web/package.json`
- Primary integration lock: CI/build
- Outcome: Continuous integration rejects stale theme output, a broken folder-only addition and a visual change in a fast representative scene set.
- Focused validation: The gate passes on the accepted revision, fails on a seeded one-pixel change and a stale registry, and reports its run time.
- Handoff: Remove MTH-12.

## MTH-13 — Document themes and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-10, MTH-11, MTH-11A, MTH-12; an owner-chosen archive for the baseline and result images
- Exact write set: `crates/acorn-web/themes/README.md`, `crates/acorn-web/README.md`, `README.md`, `ARCHITECTURE.md`, `.wiki/refactors/modular-app-themes/`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Theme artifact contract
- Outcome: Authors have one guide to add a theme and review its baseline, the evidence is archived, and the plan is retired.
- Focused validation: A reader adds a sample theme from the guide alone; archived images match their recorded hashes; `make lint`; `make test`; planning wiki validation.
- Handoff: Delete this folder and every index, network and lane entry.
