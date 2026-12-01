---
type: Plan
title: "Grid component catalog and Oakley design previews"
description: "Prepare independent Grid design previews while preserving the existing Dioxus UI and map integration."
created: "2026-11-17"
updated: "2026-12-01"
difficulty: high
impact: medium
package: [acorn-web]
tags: [design-system, gridcn, dioxus, visual-parity, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-web/design-system/index.html`, `design-system/oakley/`, `geospatial Grid theme`, `design-system test scripts and README files`; overlapping history through `b8579271` and the existing uncommitted tree. Production Grid and its map-control island exist. Separate Grid catalog and Oakley preview sites are absent; SCU-02A/02B remain implementation work. The cancelled full React/shadcn migration is not a prerequisite or future handoff. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Prepare separate component-catalog and Oakley previews for the existing Grid theme. Preserve production Dark, Light, USWDS and Grid appearances, the current map bridge and the release's single Rust WASM payload. The Rust/Dioxus application remains the owner of routes and state. Grid and its local map controls are existing implementation evidence, not remaining migration work.

The GridCN registry publishes React and Tailwind source, so it cannot be imported into Dioxus RSX as a Rust component. The prior UI SDK approach is superseded. The owner cancelled the full React/shadcn conversion on November 30. This plan retains only independent design previews; it authorizes no UI framework migration. The component catalog and Oakley still need separate Grid-themed previews for side-by-side design review; those previews must not replace the current specimens or alter production behavior.

# Evidence and decision — November 28, 2026

- **SCU-01 baseline accepted.** On `41303beb` plus the local browser worktree, `make web-build` produced one 9,182,364-byte WASM file with ten operation exports. The fixed sample data has ten activities and forty files. `target/scu-01-baseline/` holds the focused Chromium captures and manifest (`95289590060849783b03bc70b09ebea6a4536e3138d9f87b689f198d3b1cef77` SHA-256); `target/scu-01-repeat-verified/comparison.json` records a passing repeat. Five of eight named pairs were byte-identical; the remaining differences were bounded raster noise, at most 3,206 of 1,806,090 pixels with channel delta 2. `target/scu-all-pages-baseline/` holds 54 page captures: 18 surfaces in each existing theme. The unrelated full smoke Review Save assertion timed out after these captures; it is not baseline acceptance. `scripts/component-parity.mjs` and `scripts/parity-smoke.mjs` are the repeatable capture procedure.
- **SCU-02 GridCN proof accepted.** An isolated React 19.3.1/Vite 8.3.8/Tailwind 4.3.5 app in `target/scu-02-gridcn-proof/` compiled official registry Button, Data Card, and Tron theme source. Its production output was 256.80 kB JavaScript (80.40 kB gzip) and 57.22 kB CSS (10.66 kB gzip). A Chromium click, keyboard, desktop/mobile style, and offline network check passed; see `browser-results.json`, `desktop.png`, and `mobile.png` in that directory. The proof used no production Dioxus assets. [GridCN installation](https://thegridcn.com/docs/install) requires the React/shadcn/Tailwind toolchain. Its Tron theme uses global `:root`, `*`, `body`, and heading selectors, so that stylesheet cannot be loaded into ACORN without changing existing themes. The registry components themselves can be scoped in the React island.
- **Viability verdict.** React island: **yes**, with local registry source, pinned Radix dependencies, and widget-scoped ACORN CSS. Direct Dioxus component import: **no**; it would need a separate integration or a React rewrite. Whole app conversion: technically possible but not a component swap and not justified by this proof. The [registry repository](https://github.com/educlopez/thegridcn-ui) README claims MIT, but its root `LICENSE` artifact was not found when inspected; resolve that publication detail before a shipped release.
- **Fourth theme and map controls accepted locally.** At this checkpoint, Settings offered Grid as a dark-only fourth theme, with four named-for-accessibility color squares in one row and no visible accent names. `?theme=grid` previews it (`?theme=gridcn` remains an alias); the saved mode and accent persist. The React map uses pinned registry `RadioGroup`, `RadioGroupItem`, and `Checkbox`; `geospatial/COMPONENTS.md` records provenance. A fresh build from `HEAD` measured the original map at 5,757.25 kB JavaScript (1,438.56 kB gzip) and 27.81 kB CSS (6.27 kB gzip). The accepted map at this checkpoint was 5,826.67 kB JavaScript (1,457.73 kB gzip) and 29.44 kB CSS (6.51 kB gzip): +69.42 kB JavaScript (+19.17 kB gzip) and +1.63 kB CSS (+0.24 kB gzip). `npm --prefix crates/acorn-web/geospatial run check`, `test` (8 tests), and `build`; `make web-lint`, `make web-check`, `make web-build`, and wiki validation passed. That release had one 9,184,807-byte WASM and ten operation exports.
- **Initial visual and interaction acceptance.** `target/scu-four-theme-release/` contains 72 page/review screenshots (18 surfaces × Dark, Light, USWDS, Grid) and four fresh open-map screenshots. The eight focused component comparisons passed: five byte-identical and three bounded raster differences of 42, 326, or 3,206 pixels. Of 54 existing-theme page pairs, 42 were byte-identical; three Settings captures grew by 216 px because of the new theme tile. The remaining changed pixels came from Graph simulation, map rendering, and transient notifications, confirmed by visual review. Grid Settings visibly has four colored squares on one line, with the selected cyan square retaining its fill. In Chromium, map ArrowDown, ArrowRight, and Space changed the selected radio, and both ion checkboxes were disabled without a token. The broader full smoke still times out at an unrelated Review Save assertion; this focused acceptance does not claim that gate.

- **Grid refinement accepted locally.** The visible theme name is Grid; Settings and the top-right control expose five accessible color squares in one row, including hot pink `#ff3ea5` and neon green `#6dff3f`. The accent now colors surfaces, section borders and 4px outside corner marks, the selected nav row's straight 4px border, loaded-file hover and folder icons, map controls, progress bars, and Pixel Oakley. Grid buttons use flat outlined states and mostly square corners. The Home toolbar aligns with other pages at desktop and phone widths. A sidebar indicator slides within Workspace, Analyze, or Application and jumps between them in all four themes; reduced motion disables the slide. `target/scu-gridcn-accent-audit/` records desktop/phone and map captures plus computed color checks for all five accents. `target/scu-five-accent-slide-release/` holds 72 page/review captures; all eight focused existing-theme screenshot pairs are byte-identical to the SCU-01 baseline, and its parity script passed 11 checks including navigation motion. `make web-build` produced one 9,196,642-byte WASM with ten operation exports; the 25 theme/effects tests and three Oakley preview tests passed.

Raw screenshot PNGs and disposable build outputs stay under ignored `target/`. The decision, source/version evidence, commands, and acceptance results belong in this wiki plan. Durable implementation guidance belongs beside the source and in `crates/acorn-web/README.md`.

# Component disposition

| Surface | Decision |
| --- | --- |
| React geospatial layer radio and checkboxes | Use pinned GridCN registry components with scoped CSS and retain native disclosure, password field, Cesium, and bridge. |
| Dioxus shell, forms, Portfolio, details, and results | Keep their Rust/native implementation. GridCN TSX is not a Dioxus component; no replacement is planned. |
| CodeMirror, Driver.js, Cesium controls | Keep specialized integrations. |
| Component catalog and Oakley | Add review-only GridCN previews in the two remaining bounded phases. |

# Dependencies and coordination

- Lane: [Rust browser and desktop workspace](../parallel-execution.md). Serialize edits to browser Rust, `app.css`, map, manifests, and parity scripts with any active ABW, NTR, Oakley, browser performance, and frontend build owners. Preserve concurrent work and do not run workspace-wide autoformat while another implementation edits.
- Theme choice must persist in local storage; `?theme=grid` is a temporary preview (`?theme=gridcn` remains an alias). Grid is dark only and does not follow the OS light setting. Dark, Light, and USWDS retain their existing colors, geometry, artwork, and behavior.
- No CDN, remote font, runtime registry request, second app runtime, or global Tailwind preflight enters production. The local map bundle may grow by pinned Radix/Lucide dependencies; record its delta against the accepted baseline.

# Validation and acceptance

The two remaining preview phases must remain offline, use synthetic data, cover current catalog families and Oakley poses/actions, and link to their current counterparts. Production parity applies to the app; previews are proposed Grid designs. Recheck the locally accepted theme and map contracts above if preview work touches shared assets. Formal upstream registry license evidence remains a publication gate.

# Execution phases

## SCU-02A — Build a Grid component catalog preview

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: accepted fourth theme and map controls; settled current catalog revision
- Exact write set: `crates/acorn-web/design-system/shadcn/index.html`, `crates/acorn-web/design-system/shadcn/preview.css`, `crates/acorn-web/design-system/README.md`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/scripts/design-system-shadcn.test.mjs`, and this plan
- Primary integration lock: browser design-system catalog preview
- Outcome: Make a separate offline Grid version of the component catalog with the same families and meaningful states, explicit links to current specimen IDs, dark-only Grid tokens, and a clear proposed-design label. Use GridCN registry source where it fits. Do not change current `components.json` or production CSS.
- Focused validation: Compare specimen coverage with `components.json`; review desktop and 390px captures, focus, offline links, and no remote asset requests.
- Handoff: Record design choices and exceptions, then prune SCU-02A.

## SCU-02B — Build a Grid Oakley preview

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SCU-02A; settled Oakley preview revision
- Exact write set: `crates/acorn-web/design-system/oakley/shadcn/index.html`, `crates/acorn-web/design-system/oakley/shadcn/preview.css`, `crates/acorn-web/design-system/oakley/README.md`, `crates/acorn-web/design-system/oakley/index.html`, `crates/acorn-web/scripts/design-system-oakley.test.mjs`, and this plan
- Primary integration lock: Oakley design preview
- Outcome: Show Oakley's existing smooth/pixel poses, actions, and launcher within the Grid dark presentation while preserving current SVG source, timing, behavior, and current preview. Link both directions between current and proposed views and from the Grid catalog agent specimen.
- Focused validation: Review poses and actions, launcher and focus, desktop and 390px captures, reduced motion, offline links, and focused Oakley tests.
- Handoff: Record the accepted preview and exceptions, prune SCU-02B, then retire this plan and its inbound wiki references.

# Completion handling

When the remaining phases pass, move lasting source/version, component decisions, screenshots procedure, and native exceptions into browser documentation and tests. Delete this plan and remove its index, network, and lane references together.
