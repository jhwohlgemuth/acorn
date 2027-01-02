---
type: Plan
title: "Modular web and desktop themes with complete Retro settings coverage"
description: "Land the finished theme packages with screenshot-proven parity, remove the last hand-written theme lists, and deliver Retro across every settings control."
created: "2026-11-30"
updated: "2027-01-01"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop]
tags: [themes, design-system, accessibility, storybook, os:macos, os:linux, os:windows]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Adding or changing an ACORN theme takes one theme folder and a build, with no edits to routes, settings markup, startup code or Storybook. Dark, Light, USWDS, Grid and Retro all use that system without visual change, and Retro then covers every settings control in the browser and desktop apps.

# Current evidence

Reviewed 2026-12-29 on `codex/modular-themes`, and rebased onto `main` at `1afa7fa73` on 2027-01-01. The package system exists on that branch ([MR !29](https://code.ornl.gov/research-enablement/acorn/-/merge_requests/29)) and is **not on `main`**. File paths below are on the branch.

- **All five themes are packages.** `crates/acorn-web/themes/` holds `acorn-dark`, `acorn-light`, `grid`, `retro` and `uswds`, each with `theme.json`, `tokens.css` and `overrides.css`. The [authoring guide](../../../crates/acorn-web/themes/README.md) describes them.
- **One generator writes every consumer file.** `scripts/build-themes.py` reads the packages and three templates (`assets/app.template.css`, `geospatial/src/map.template.css`, `index.template.html`). It writes `assets/app.css`, `geospatial/src/map.css`, `index.html`, `src/themes_generated.rs` and `assets/generated/themes/`. Cargo, the map and editor builds, Storybook and the development server run it. `make web-theme-test` rejects stale output and is part of `make web-test`.
- **Startup, preferences, the favicon, the Settings picker, the map and the Storybook menu read the registry.** Shared light rules select on `data-color-scheme`.
- **`main`'s styles through `1afa7fa73` are in the templates and packages.** Compared rule by rule, the generated `app.css` differs from `main`'s only where a rule was split by theme, where a light rule changed selector, and in the branch's own generated preview and startup rules. `map.css` is identical.
- **A first browser check found no visible change.** On 2026-12-29 the branch's release build was rendered in Chromium with `main`'s stylesheet and with the branch's: 22 routes, two widths and nine appearances, comparing computed styles on every distinct element. The only difference was two alignment values on the ACORN card in Settings, which lay out the same. This covers CSS on unloaded pages. It does not cover startup, map rendering, loaded data, or Firefox and WebKit, so MTH-16 is still needed. It also predates the 2027-01-01 rebase, so it does not cover the styles ported then, such as Oakley's dock and the editor's fix marks.
- **The Retro smoke test passes in Chromium, Firefox and WebKit** against the 2026-12-29 release build under `/acorn`.
- **Some theme knowledge is still written by hand:** 20 lines in `app.template.css` name themes; `src/ui.rs` lists the Grid accents again and names USWDS and Retro in `Shell`; `index.template.html` and `assets/effects.js` name Grid accents; `src/assistant/capability/settings.rs` lists the themes Oakley can choose; `crates/acorn-schema/src/browser_storage/mod.rs` lists the saved themes and accents, and a test compares them with the registry; `assets/scripts/oakley-notice.js` names Grid and Retro; LEAF's `design-system/build.mjs` keeps a `THEMES` list, as do its HTML example and `docs/src/concepts/leaf.md`.
- **Capture and comparison tools exist.** `scripts/theme-visual-capture.mjs` takes three repeats per scene in Chromium, Firefox and WebKit, and `theme-visual-compare.mjs` and `theme-visual-matrix-compare.mjs` compare them. The [native fixtures](../../../crates/acorn-desktop/scripts/visual-fixtures/README.md) capture the macOS and Linux apps. No scene definitions are tracked, so a run cannot be repeated from the repository alone.
- **The recorded screenshot results are out of date.** The [stored reports](_assets/mr29-validation/summary.json) show 306 browser scenes, 54 macOS pairs and 99 Linux pairs matching exactly, but they compare `95cf521f` with an early December revision. They do not cover the current code.
- **Windows can be driven without a package.** The [capability matrix](../../../crates/acorn-desktop/acceptance/capability-matrix.md) records an unpackaged debug build driven over the WebView2 debugging port on 2026-12-26. No script for it is in the repository, and no packaged Windows app is accepted.

# Decisions

## Owner requirements

- Keep Rust and Dioxus components, routing, state and event handlers. The React and shadcn migration was cancelled on 2026-11-30 and must not return through this plan.
- Every theme and Grid accent uses the discovered package system. None stays on a hand-written path.
- Accept each theme only against screenshots of the old implementation, under the [visual regression contract](visual-regression.md).
- Theme every control in every settings section for Retro, as listed in the [settings coverage contract](settings-coverage.md).
- Pushing the branch, merging it and accepting the Retro gap list are the owner's decisions.

## The baseline is a commit

The old implementation is `main` at `1afa7fa73`. It can be built in a separate worktree at any time, so the reference images do not have to exist before the package code does. This replaces the earlier rule that all browser, macOS, Linux and Windows images be captured before any product change, which could not be met without three native hosts at once.

- If `main` gains a browser style change before the branch lands, port it to the packages and use the new `main` commit as the baseline.
- After landing, `1afa7fa73` (or its replacement) stays the reference for the native comparisons.
- **Browser parity blocks landing. Native parity does not:** the desktop apps embed the same web build, and each native comparison runs right after landing, as soon as its host is available. The plan is not finished without them.

## Package contract

- `theme.json` declares ID, label, order, color scheme, accents, branding, default syntax and an optional effect from a fixed list. It holds no code. `themes/contract.json` lists the allowed values and required tokens.
- `tokens.css` is the only authored source of a theme's token values. `overrides.css` holds what tokens cannot express. It may not hide controls or change behavior.
- Numbered `slot` blocks keep moved rules at their original place in the cascade. A new theme does not need them.
- `system` is a preference that resolves to `dark` or `light`. It is not a package.
- Folder names may differ from saved IDs: `acorn-dark` holds `dark` and `acorn-light` holds `light`.

## Limits

- Preserve saved IDs, storage keys, URL overrides, the `gridcn` alias, accent and syntax preferences, and cross-window synchronization.
- A visual correction is a separate owner-reviewed change with its own references.
- Retro stays light-only. The user's default theme does not change.
- Runtime theme installation, per-theme JavaScript, a second component library, lazy loading, CLI and TUI themes, report styling and native window chrome are out of scope.
- Native acceptance covers macOS ARM64, one supported Linux package and Windows 11 x86_64. Windows uses an unpackaged local build. Packaging, signing and store work belong to the [Windows desktop plan](../../features/acorn-browser-workspace/windows-desktop/index.md).

# Shared validation

Every phase that changes files under `crates/acorn-web/` runs these browser gates in addition to its focused checks. They do not stop local web servers.

```sh
make web-theme-test
make design-check
MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-pages WEB_BASE_PATH=/acorn
MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-test-pages WEB_BASE_PATH=/acorn
```

Edit templates and packages, never generated files. "Generated theme files" in a write set means `assets/app.css`, `geospatial/src/map.css`, `index.html`, `src/themes_generated.rs`, `assets/generated/themes/`, and LEAF's `tokens/` and `themes/`, all under `crates/acorn-web/`. A browser test that switches themes sets `data-theme` and `data-color-scheme` together. A visible or markup change also updates the matching LEAF specimen, recipe, story and changelog entry.

# Acceptance criteria

- The packages are on `main`, and every appearance and Grid accent matched the old implementation in the browser matrix first.
- Adding and then removing a temporary theme folder updates startup, Settings, the map, Storybook and LEAF with no other authored edit.
- No hand-written theme or accent list remains in the app, templates, Storybook or LEAF generation.
- Each named native environment has a recorded comparison. Missing images, unexplained differences and refreshed baselines fail.
- Every row of the settings inventory has an accepted Retro state or a recorded reason that it does not apply.
- Keyboard use, contrast, forced colors, reduced motion, 200% zoom and narrow layouts are checked on the real controls.
- The authoring guide, regression gate and evidence live outside `.wiki` before this plan is retired.

# Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| `main` changes `app.css` while the branch waits, and each change must be ported by hand. | High | Run MTH-16 and MTH-17 first. Once landed, `app.css` is generated and other plans edit the template. |
| Other plans name `assets/app.css` in their write sets. | Medium | MTH-17 tells their next phase to edit `app.template.css` or a package. The freshness check rejects direct edits. |
| A native difference is found after landing. | Medium | MTH-10, MTH-11 and MTH-11A follow landing directly. A defect becomes a bounded repair phase. |
| The settings inventory is larger than one capture phase can hold. | Medium | MTH-01 counts rows. Oversized work becomes more phases before it starts. |
| WebView2 updates itself between the two Windows captures. | Low | Capture both sides in one session and record the version. |

# Related plans

- [Accept accessibility](../../testing/accessibility-acceptance.md) owns MTH-09A, the check of every theme under accessibility conditions, since 2026-12-31. It still follows MTH-08B and precedes MTH-12.
- [Publish the workspace design system](../published-workspace-design-system.md) owns LEAF releases. Serialize MTH-02B with WDS-08.
- [RevealJS presentations](../../features/revealjs-presentations.md) uses its own three deck themes and waits for these packages before adding Retro and Grid. Serialize `main.rs` and `effects.js` with it.
- [Browser performance](../browser-performance.md) and [frontend build quality](../../testing/frontend-build-quality.md) share `effects.js`, `ui.rs`, `bridge.ts` and CI files.
- [Windows desktop](../../features/acorn-browser-workspace/windows-desktop/index.md) owns the Windows package. No phase here waits for it.
- [Browser Workspace](../../features/acorn-browser-workspace/index.md) owns desktop behavior and release acceptance.

# Execution phases

## MTH-16 — Compare the rebased branch with main in browsers

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/scenes.json`, `crates/acorn-web/scripts/fixtures/theme-visual/results/landing-browser.json`; image output in `target/theme-visual/`
- Primary integration lock: Theme visual baseline
- Outcome: Every route in all nine appearances has a recorded result for the branch against `main` at the baseline commit, from scene definitions that anyone can run again.
- Focused validation: Build each side from a clean worktree; at least the 306 scenes named in the stored reports, at 1280 and 390 px in Chromium and a representative set in Firefox and WebKit; three stable repeats per side; `theme-visual-matrix-compare.mjs` reports no unexplained difference; the comparator still rejects its seeded defects.
- Handoff: Remove MTH-16 and the stored browser reports it replaces, and mark MTH-17 ready. A real difference becomes a bounded repair phase before MTH-17.

## MTH-17 — Land the theme packages on main

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-16; the owner force-pushes the rebased branch and approves the merge
- Exact write set: named external system: GitLab MR !29; `.wiki/parallel-execution.md`
- Primary integration lock: Theme artifact contract
- Outcome: `main` builds every theme from its package, and later browser style work edits templates and packages.
- Focused validation: The branch contains current `main`; `make web-theme-test`; `make lint`; `make test`; `make check-wasm`; the browser gates; the merge request pipeline passes on the exact head.
- Handoff: Remove MTH-17. Mark MTH-01G (if MTH-01 is done), MTH-02B, MTH-03A, MTH-10 and MTH-11 ready, and note in the browser lanes that `app.css` is generated.

## MTH-01 — List every theme and settings scene

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/inventory.json`, `.wiki/refactors/modular-app-themes/settings-coverage.md`
- Primary integration lock: Theme settings inventory
- Outcome: One machine-readable inventory lists every settings control by route, section, state, width and environment, with row counts for each capture phase.
- Focused validation: Every route, tool and settings container in source maps to a row or a recorded reason; the JSON parses; row counts fit MTH-01G and MTH-18; no product file changes.
- Handoff: Remove MTH-01 and, once MTH-17 has landed, mark MTH-01G ready. Split any capture phase whose rows do not fit one window.

## MTH-01G — List what Retro misses in settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01, MTH-17
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, `.wiki/refactors/modular-app-themes/settings-coverage.md`; image output in `target/theme-visual/`
- Primary integration lock: Theme visual baseline
- Outcome: Every Retro settings row has a reviewed image, and each control that Retro misses or renders poorly is listed for the owner.
- Focused validation: No missing inventory row; three stable repeats; one gap entry with scene, problem and proposed treatment for each defect.
- Handoff: Remove MTH-01G and send the gap list to the owner. MTH-07 becomes ready when the owner accepts it; drop any repair phase with no accepted entry.

## MTH-02B — Build LEAF from the theme packages

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-17
- Exact write set: `crates/acorn-web/design-system/build.mjs`, `crates/acorn-web/design-system/scripts/check-drift.mjs`, `crates/acorn-web/design-system/scripts/check-drift.test.mjs`, `crates/acorn-web/design-system/examples/html/index.html`, `crates/acorn-web/design-system/README.md`, `crates/acorn-web/themes/acorn-dark/leaf.json`, `crates/acorn-web/themes/acorn-light/leaf.json`, `crates/acorn-web/themes/grid/leaf.json`, `crates/acorn-web/themes/retro/leaf.json`, `crates/acorn-web/themes/uswds/leaf.json`, `docs/src/concepts/leaf.md`
- Primary integration lock: workspace design-system release
- Outcome: LEAF takes its theme list and per-theme notes from the packages, and its generated example menu and theme table follow.
- Focused validation: `node crates/acorn-web/design-system/build.mjs` leaves published token and theme values unchanged; `npm --prefix crates/acorn-web run test:design-system`; a temporary package appears with no edit to `build.mjs`; the browser gates.
- Handoff: Remove MTH-02B.

## MTH-03A — Remove the remaining theme lists from the app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-17
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/index.template.html`, `crates/acorn-web/scripts/build-themes.py`, `crates/acorn-web/scripts/test-build-themes.py`, the generated theme files
- Primary integration lock: Shared frontend theme runtime
- Outcome: Grid accents, their default, and the initial toolbar state come from the registry in Rust, startup and preferences.
- Focused validation: `python3 crates/acorn-web/scripts/test-build-themes.py`; `node --test crates/acorn-web/assets/effects.test.mjs`; `cargo nextest run -p acorn-web`; `node crates/acorn-web/scripts/retro-smoke.mjs`; saved, URL, alias and invalid accents behave as before; header and appearance scenes from MTH-16 still match; the browser gates.
- Handoff: Remove MTH-03A and mark MTH-04C ready.

## MTH-04C — Remove theme names from the shared style template

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-03A
- Exact write set: `crates/acorn-web/assets/app.template.css`, `crates/acorn-web/themes/acorn-dark/overrides.css`, `crates/acorn-web/themes/acorn-light/overrides.css`, `crates/acorn-web/themes/grid/overrides.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/themes/uswds/overrides.css`, `crates/acorn-web/scripts/build-themes.py`, `crates/acorn-web/scripts/test-build-themes.py`, the generated theme files
- Primary integration lock: Shared frontend styles
- Outcome: The 20 remaining rules move to packages, color scheme or tokens, and the generator rejects a theme name in a shared template.
- Focused validation: A test proves the rejection; all nine appearances from MTH-16 match before and after; `node crates/acorn-web/scripts/retro-smoke.mjs`; the browser gates.
- Handoff: Remove MTH-04C and mark MTH-09B ready.

## MTH-07 — Repair Retro in shared settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01G; the owner-accepted Retro gap list
- Exact write set: `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, the generated theme files
- Primary integration lock: Retro theme package
- Outcome: Every control in global, tool and result settings has its accepted Retro treatment in every applicable state.
- Focused validation: Each shared gap entry has a new reviewed reference; Retro scenes without a gap entry and all other themes are unchanged; the browser gates.
- Handoff: Remove MTH-07 and mark MTH-08 ready.

## MTH-08 — Repair Retro in graph, map, dashboard and Planning settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-07
- Exact write set: `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, the generated theme files
- Primary integration lock: Retro theme package
- Outcome: Every graph, map, dashboard and Planning settings control has its accepted Retro treatment.
- Focused validation: Each specialized gap entry has a new reviewed reference, including empty and unavailable states; other scenes are unchanged; the browser gates.
- Handoff: Remove MTH-08 and mark MTH-08A ready.

## MTH-08A — Repair Retro in desktop host settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08
- Exact write set: `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, the generated theme files
- Primary integration lock: Retro theme package
- Outcome: Every settings section under `src/host/` has its accepted Retro treatment, including unavailable, busy and error states.
- Focused validation: Each host gap entry has a new reviewed reference from fictional native responses; no real credential, publication, model or service action runs; the browser gates.
- Handoff: Remove MTH-08A and mark MTH-08B ready.

## MTH-08B — Repair Retro in Oakley and Bot settings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08A
- Exact write set: `crates/acorn-web/themes/retro/tokens.css`, `crates/acorn-web/themes/retro/overrides.css`, `crates/acorn-web/design-system/storybook/stories/retro-settings.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/scripts/fixtures/theme-visual/baseline/retro.json`, the generated theme files
- Primary integration lock: Retro theme package
- Outcome: Oakley context, transport, model, permission and service-setup controls and all Bot settings have their accepted Retro treatment.
- Focused validation: Each remaining gap entry has a new reviewed reference; no inventory row is left without a Retro result; `node crates/acorn-web/scripts/desktop-chat-smoke.mjs`; the browser gates.
- Handoff: Remove MTH-08B and mark MTH-09 and MTH-09A ready.

## MTH-09 — Accept every theme in three browser engines

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-08B, MTH-02B, MTH-04C
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/browser.json`; image output in `target/theme-visual/`
- Primary integration lock: Theme browser acceptance
- Outcome: Each appearance and Grid accent has a recorded pass or fail for its complete Chromium, Firefox and WebKit matrix on the finished code.
- Focused validation: Scenes without an accepted Retro repair match the baseline commit; repaired scenes match their reviewed references; a person reviews every nonzero difference; no baseline is refreshed to obtain a pass.
- Handoff: Remove MTH-09 and mark MTH-18 ready. A failure becomes a new bounded repair phase.

## MTH-09B — Prove folder-only theme addition

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-02B, MTH-04C
- Exact write set: `crates/acorn-web/scripts/theme-package-smoke.mjs`, `crates/acorn-web/scripts/fixtures/theme-package/theme.json`, `crates/acorn-web/scripts/fixtures/theme-package/tokens.css`
- Primary integration lock: Theme browser acceptance
- Outcome: A test adds and removes a temporary theme and finds it in startup, Settings, the map, Storybook and LEAF without another authored edit.
- Focused validation: Root and `/acorn/` builds; a saved choice of a removed theme falls back safely; offline reload; a clean `git status` after the test.
- Handoff: Remove MTH-09B.

## MTH-10 — Compare themes in the macOS app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-17; an available macOS ARM64 host
- Exact write set: `crates/acorn-desktop/scripts/visual-fixtures/macos-probe.py`, `crates/acorn-desktop/scripts/visual-fixtures/macos-scenes.json`, `crates/acorn-web/scripts/fixtures/theme-visual/results/macos.json`; named external system: local ACORN macOS ARM64 builds of the baseline and landed commits
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded macOS comparison between the old implementation and the landed packages, including desktop-only settings.
- Focused validation: Both sides captured in one session with `macos-probe.py` and compared with `compare-native-matrices.mjs`; fixtures use the current `acorn.v1.*` storage keys; bundle digests and host recorded; no browser image stands in for a native one.
- Handoff: Remove MTH-10 and the stored macOS report. A failure becomes a new bounded repair phase.

## MTH-11 — Compare themes in the Linux app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-17; an available supported Linux host
- Exact write set: `crates/acorn-desktop/scripts/visual-fixtures/linux-probe.py`, `crates/acorn-desktop/scripts/visual-fixtures/linux-census.py`, `crates/acorn-desktop/scripts/visual-fixtures/linux-scenes.json`, `crates/acorn-web/scripts/fixtures/theme-visual/results/linux.json`; named external system: ACORN Linux packages of the baseline and landed commits
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded Linux comparison between the old implementation and the landed packages, including desktop-only settings.
- Focused validation: Both sides captured in one session with `linux-xvfb.py` and compared with `compare-native-matrices.mjs`; fixtures use the current `acorn.v1.*` storage keys; package digests, distribution and webview recorded; no macOS or browser image stands in.
- Handoff: Remove MTH-11 and the stored Linux report. A failure becomes a new bounded repair phase.

## MTH-01L — Add repeatable Windows capture

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; this phase uses an unpackaged debug build on Windows 11 x86_64
- Exact write set: `crates/acorn-desktop/scripts/visual-fixtures/windows-probe.mjs`, `crates/acorn-desktop/scripts/visual-fixtures/windows-probe.test.mjs`, `crates/acorn-desktop/scripts/visual-fixtures/README.md`
- Primary integration lock: Theme native capture
- Outcome: One command captures application content from the Windows webview repeatably and without window chrome.
- Focused validation: Build with `cargo build -p acorn-desktop --features custom-protocol`; three identical repeats of a shared page and a desktop-only settings section using fictional responses and a new profile; Windows build, WebView2 version, fonts and display scale recorded; the debugging port is set only for the capture run, never in shipped configuration.
- Handoff: Remove MTH-01L and, once MTH-17 has landed, mark MTH-11A ready.

## MTH-11A — Compare themes in the Windows app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-01L, MTH-17
- Exact write set: `crates/acorn-desktop/scripts/visual-fixtures/windows-scenes.json`, `crates/acorn-web/scripts/fixtures/theme-visual/results/windows.json`; named external system: unpackaged ACORN Windows x86_64 builds of the baseline and landed commits
- Primary integration lock: Theme native capture
- Outcome: Every appearance has a recorded Windows comparison between the old implementation and the landed packages, including desktop-only settings.
- Focused validation: Both sides captured in one session on one WebView2 version; keyboard, zoom and Windows contrast themes checked; the result says the app was unpackaged; no Chromium image stands in.
- Handoff: Remove MTH-11A. A failure becomes a new bounded repair phase.

## MTH-18 — Check repaired Retro settings in a desktop app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09; a build of the accepted revision on one macOS, Linux or Windows host
- Exact write set: `crates/acorn-web/scripts/fixtures/theme-visual/results/retro-desktop.json`; named external system: that local ACORN desktop build
- Primary integration lock: Theme native capture
- Outcome: Every desktop-only Retro settings row has a reviewed result from a real desktop webview.
- Focused validation: No missing desktop row; fictional native responses only; keyboard, scrolling and zoom checked; host and build digest recorded.
- Handoff: Remove MTH-18. A failure becomes a new bounded repair phase.

## MTH-12 — Add a visual regression gate

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-09, MTH-09A, MTH-09B
- Exact write set: `Makefile`, `.github/workflows/acorn-web-pages.yml`, `.gitlab-ci.yml`, `crates/acorn-web/package.json`
- Primary integration lock: CI/build
- Outcome: Continuous integration rejects a visual change in a fast representative scene set and a broken folder-only addition, in addition to the existing freshness check.
- Focused validation: The gate passes on the accepted revision, fails on a seeded one-pixel change, and reports its run time.
- Handoff: Remove MTH-12.

## MTH-13 — Document themes and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MTH-10, MTH-11, MTH-11A, MTH-12, MTH-18; an owner-chosen archive for the images
- Exact write set: `crates/acorn-web/themes/README.md`, `crates/acorn-web/README.md`, `README.md`, `ARCHITECTURE.md`, `.wiki/refactors/modular-app-themes/`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Theme artifact contract
- Outcome: Authors have one guide to add a theme and review its baseline, the evidence is archived, and the plan is retired.
- Focused validation: A reader adds a sample theme from the guide alone; archived images match their recorded hashes; `make lint`; `make test`; planning wiki validation.
- Handoff: Delete this folder and every index, network and lane entry.
