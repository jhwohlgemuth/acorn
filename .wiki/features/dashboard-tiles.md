---
okf_version: "0.1"
type: Plan
title: Dashboard tile layout and chart tiles
description: Give the Portfolio dashboard one packed, resizable grid and a catalog of value, bar, donut, trend, coverage and update tiles.
created: "2026-12-25"
updated: "2026-12-26"
difficulty: medium
impact: medium
priority: high
package: [acorn-web]
tags: [browser, dashboard, dioxus, charts, layout, accessibility]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

People arrange the Portfolio dashboard by dragging, resizing, adding and removing tiles, and it stays readable at every width. Tiles pack tightly by default, and **Place freely** still lets people leave deliberate gaps. They can choose value, bar count, donut, trend line, coverage and recent update tiles, and switch every tile between the whole portfolio and their bookmarks. The dashboard still opens in its own browser tab or window.

# Current evidence

Source was read at `be73679e` plus uncommitted changes. Geometry was measured on 2026-12-25 in headless Chromium against the local development server with the 11-activity sample.

| Problem | Evidence |
| --- | --- |
| Number tiles collapse on phones | At 390 px, hiding Organizations leaves Contributors 0 px wide and drawn over Activities. Hiding a chart does the same to Organizations. In `app.css`, the chart rule `span 2` (line 1218) is more specific than the narrow-width reset (line 1284), so it creates a second column. |
| Moving one tile rearranges everything | The untouched layout has six columns and a two-row Top topics tile. Any change switches it to four columns with different widths. |
| Large empty areas | By default, Top topics has 291 px of blank space at 1440 px and 371 px at 820 px. One reordered layout covered 78% of its area at 1440 px, and hiding one number tile covered 77%. |
| Controls take content space | Every tile always shows four buttons and reserves 46 px above its content, or 64 px in the touch rule. |
| Tiles cannot be resized | Width depends on the tile ID, in both `dashboard/mod.rs` and `dashboard-layout.js`. |
| Dragging relies on native HTML drag events | There is no pointer or touch path, and no preview of where other tiles will go. |
| Colors change meaning | Identifier colors follow list position, so filtering out one type recolors the types after it. Colors repeat after eight types. |

Other facts that shape the work:

- Only three tile forms exist: `MetricTile`, `DonutTile` and the Top topics bars. The six tiles are fixed, and their markup and drag handlers sit inline in `workspace.rs`.
- RADS does have dated fields for a trend: `meta.typedDates` (also accepted as `dates`), `logbook.entries[].timestamp`, and output `dates` and `publicationYear`. None of the 11 sample bucket activities uses them. `assets/examples/computing.json`, `publications.json` and `summary.json` do.
- The saved layout is read only up to 4,096 characters, but saving has no matching limit. A larger layout would save and then be ignored.
- `pages-smoke.mjs` asserts the current two- and four-column counts and **Place freely**, so the column checks change with the design and the free placement checks stay.
- The design system has no dashboard tile specimen or recipe.
- `design-system/build.mjs` writes the line numbers of `app.css` rules into `tokens/foundations.json` and `themes/themes.json`. Adding or removing a line in `app.css` can change both, and `make design-check` fails until they are rebuilt.
- Dashboard tiles use validated activities that match the Portfolio search and filters. The **Bookmarks** section ignores those filters and lists every loaded bookmark.
- **Open dashboard in new tab** opens `/dashboard`, which shows only the dashboard. Workspace and layout changes reach it live. Portfolio search and filters do not, so it covers every validated activity.
- Bookmarks are saved in the browser but read again only when Portfolio opens, so an open dashboard tab would not see a new bookmark.
- `SegmentedChoice` in `ui.rs` is the app's existing slide control.
- ACORN Desktop opens separate windows only for the editor. A test in `acorn-desktop/src/commands/tests.rs` confirms that `/dashboard` is refused, so the new-tab link has no window to open there.

# CSS prototype

A static page using only CSS Grid and container queries was measured on 2026-12-25 in Chromium 158, Firefox 159 and WebKit 27.2, at container widths of 343, 757, 1062 and 2000 px. It used empty tiles in the sizes below, so real content still needs checking.

- The default, one reordered layout, each single tile hidden, and one freely placed layout had no overlap, overflow or out-of-order tile in any engine.
- At 12 columns the default is 624 px high and fills 100% of the grid. Hiding a number tile leaves 92%, hiding a donut tile 81%, and the reordered layout 80%. The lowest packed result at any width was 78%.
- Container queries and `subgrid` are [widely](https://web-platform-dx.github.io/web-features-explorer/features/container-queries/) [available](https://web-platform-dx.github.io/web-features-explorer/features/subgrid/). [View transitions](https://web-platform-dx.github.io/web-features-explorer/features/view-transitions/) have worked in every major engine since October 2025.

# Library comparison

Checked on 2026-12-25 against each project's page and npm entry.

| Option | Idea to borrow | Why not use it directly |
| --- | --- | --- |
| [Masonry](https://masonry.desandro.com/) 4.2.2 | Column-snapped widths and tight packing | Has no built-in dragging or resizing, and content height decides the layout |
| [Packery](https://packery.metafizzy.co/) 3.0.0 | Gapless packing with draggable items | Positions elements itself; filling earlier gaps separates visual order from reading order |
| [Muuri](https://github.com/haltu/muuri) 0.9.5 | Order is the layout; dragging re-sorts it with a placeholder | Needs absolutely positioned items and its own animation engine |
| [Gridstack](https://github.com/gridstack/gridstack.js) 14.1.1 | Grid units, resizing, touch and responsive columns | Closest fit, but it would own the same elements that Dioxus renders |
| [CSS `grid-lanes`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Grid_lanes) | Native masonry | [Released only in Safari](https://web-platform-dx.github.io/web-features-explorer/features/grid-lanes/) as of the October 2026 data |

# Decisions

On 2026-12-25 the owner chose to keep **Place freely** and to use built-in CSS wherever it is practical, asked for a slide control that switches between portfolio and bookmark data, asked that the dashboard keep opening in a new tab or window, and approved a dashboard window in ACORN Desktop. The other entries are the plan's recommended defaults.

- **CSS first.** Use a built-in CSS or HTML feature when it meets the need in Chromium, Firefox and WebKit. Add Rust or JavaScript only for what CSS cannot do, and say why in the code. The [table below](#what-css-does) sets the split.
- **One grid, two arrangements.** *Packed* is the default: tiles have a size and an order, and CSS Grid's automatic placement puts them in the grid. *Placed freely* also gives each tile a column and row. Both use the same columns, rows, sizes and tile frame, so switching never changes a tile's size.
- **Place freely keeps its rules.** A tile can be dropped only where it fits without overlapping, empty cells are shown while arranging, and gaps stay where people leave them. Turning it on starts from the packed positions, so nothing jumps. As now, sorting, moving up or down, or resetting returns to packed.
- **Free positions apply at 12 columns.** Narrower container queries ignore them and return to automatic placement. Tiles are written to the page by row and then column, so narrow screens keep the same reading order. Saved version 1 positions convert to the finer grid with their columns, order and side-by-side gaps kept.
- **No layout library or packing code.** Dioxus keeps control of the elements, and `acorn-web` gains no dependency.
- **Fixed units, not pure masonry.** The grid has 12 columns from 960 px of container width, 6 from 600 px and 2 below that. Rows are at least 64 px with a 16 px gap, and grow instead of clipping enlarged text.
- **Reading order matches visual order.** Use the default `grid-auto-flow: row`, which never moves a tile ahead of the one before it. Do not use `dense`, which fills gaps by breaking that order.
- **Tiles keep the size people choose.** Number tiles no longer widen when another is hidden, as they do today, because CSS cannot do that without counting tiles. People can resize a tile to fill the space.
- **Edit mode.** Drag, resize and remove controls appear only after choosing **Edit dashboard**. Otherwise tiles show content alone. The data source control and the new-tab link are always available, never only while editing.
- **One data source for every tile.** A two-state slide control, **Portfolio** or **Bookmarks**, sits at the top of the dashboard and reuses `SegmentedChoice`. *Portfolio* keeps today's behavior. *Bookmarks* uses every loaded, validated bookmark and ignores search and filters, like the **Bookmarks** section. Both share one tile layout.
- **Say what is counted.** A line beside the control gives the number of activities used, and how many bookmarks are left out because they are not loaded or not validated. With no usable bookmarks, **Bookmarks** stays selectable and explains how to add one.
- **Each tab keeps its own source.** The new tab opens with the current source in its address, such as `/dashboard?source=bookmarks`, so it survives a reload and can sit beside a tab showing the other source. The last choice is the default for the next visit. Tile layout, workspace changes and bookmarks update live in every tab.
- **Desktop allows one more kind of window.** The allowlist gains only the app's own `/dashboard` address, with or without a source. Like editor windows, a dashboard window gets no native commands, cannot open other windows, and closes with the main window.
- **Rust owns the tile catalog and validation.** `dashboard-layout.js` becomes a size-limited read, write and clear bridge. The storage key stays the same with `schema: 2`; an older open tab ignores that version and refuses to overwrite it.
- **Data and appearance are separate.** A tile combines a source with a form that suits it. Counts by category can switch between bars, donut and table.
- **Charts use HTML and CSS first.** Bars are grid rows sized by a CSS value, and donuts keep their `conic-gradient`. Only the trend line needs SVG. Every value is available as text. Category colors follow the category, never its position. A donut shows at most five categories plus **Other**.
- **Trends use recorded dates only.** Upcoming logbook entries are left out, months without entries count as zero, and the tile says how many activities have no date. File times and local history are not substitutes.

## What CSS does

| Need | Built-in feature | Code still needed |
| --- | --- | --- |
| Packing and tile sizes | CSS Grid automatic placement with `span` | Order and size values |
| Free placement | Grid lines from CSS variables | A check that the tile fits |
| Column count and tile layout by width | Container queries | None |
| Equal rows that grow with text | `grid-auto-rows: minmax(64px, auto)` | None |
| Aligned labels, bars and counts | `subgrid` | None |
| Bars and donuts | Percentage widths and `conic-gradient` | Values and category colors |
| Trend line | None that is practical | SVG path from the dated counts |
| Movement between places | View transitions, turned off by `prefers-reduced-motion` | Starting the transition; without support, tiles move at once |
| Tile picker and menus | `<dialog>` or `popover` | Catalog contents |
| Dragging, resizing and keyboard moves | None: CSS `resize` has no keyboard use and does not snap to grid sizes | Pointer and key handling; the grid itself shows the preview |

## Tile catalog

| Tile | Form | Sources | Sizes (12 columns, width × rows) |
| --- | --- | --- | --- |
| Value | One number, its label and an optional line such as "8 of 11 active" | Activities, organizations, contributors, unique identifiers, outputs | 3×2, 4×2, 6×2 |
| Bar count | Ranked horizontal bars from zero, with counts and "+N more" | Topics, technology, partners, organizations, statuses, identifier types | 4×4, 6×6, 12×4 |
| Donut | Share of a whole, with total and legend | Statuses, identifier types, project health | 4×4, 6×3, 6×4 |
| Trend line | Line over months, quarters or years, with a data table | Logbook entries, activities started, outputs by year | 6×3, 6×4, 12×4 |
| Coverage | Share of activities that have each important field | DOI, contributor ORCID, funder, dates, outputs, image | 4×4, 6×4 |
| Recent updates | Short dated list that opens the activity | Logbook entries, with project health when recorded | 4×4, 6×6 |

Coverage and recent updates are the additions beyond the requested four. Coverage shows which metadata to fix next, and recent updates makes a portfolio review useful without opening each activity.

## Default arrangement

The six current tiles at 12 columns. This is 8 rows, about 624 px, compared with 851 px measured today.

```text
| Activities 4x2 | Organizations 4x2 | Contributors 4x2 |
| Top topics 6x6            | Statuses 6x3              |
|                           | Identifiers 6x3           |
```

# Acceptance criteria

- At 390, 820, 1440 and 2000 px, no tile overlaps another, leaves the grid or is narrower than its smallest size. This holds for the default, a reordered layout, and each single tile hidden.
- Packed tiles cover at least 90% of the grid area, not counting the spacing between tiles, by default and with any one number tile hidden, at 820 px and wider. Every other layout in the first criterion covers at least 75%.
- Freely placed tiles keep their column, row, size and empty cells after a reload, after turning **Place freely** off, and after visiting a narrower width.
- Changing one tile never changes the size of another.
- Layout works with no script that measures or positions tiles. Script runs only while someone edits.
- Switching the source updates every tile, keeps the layout, and works by keyboard. An unknown source in the address falls back to **Portfolio**.
- **Open dashboard in new tab** opens the dashboard alone, with the same source and layout. Adding or removing a bookmark, changing the layout or loading files in one tab updates the other without a reload.
- In ACORN Desktop, the same link opens a dashboard window with no native commands, and every other address stays refused.
- Every edit works with a mouse, touch and the keyboard alone. Focus is kept and each result is announced.
- Every chart value is available as text, and charts stay readable in all themes, forced colors and 200% text size.
- Existing saved layouts keep their order, hidden tiles and free positions after the upgrade.
- An empty source explains what is missing and never shows a chart of zeros.

# Not included

- Selecting a bar or segment to filter activities, a map tile, a heatmap, gauges and treemaps.
- Several named dashboards, sharing a layout, or syncing it between devices.
- New RADS fields. Every source above already exists.
- A different source for each tile, more than two sources, or carrying Portfolio search and filters into the new tab.

# Risks

- **Two arrangements to maintain.** Every sizing, dragging and keyboard change needs checks in both. Both are the same CSS grid, which keeps the difference small.
- **Real content.** Long labels or enlarged text can make a row taller than the prototype showed, which leaves space in the tile beside it. DTL-04 measures this with the sample data.
- **Shared files.** On 2026-12-26 `app.css`, `pages-smoke.mjs`, `script/mod.rs`, `components.json` and the browser README had uncommitted changes from the assistant work. They must be in the shared baseline commit before DTL-01 starts. Keep edits to dashboard rules.
- **Sparse dates.** Trend tiles are empty for portfolios without dates, so they are offered in the picker and not added by default.
- **Theme baselines.** Changing dashboard styles after [Modular web and desktop themes](../refactors/modular-app-themes/index.md) captures its baseline would invalidate those scenes. Land DTL-06 first, or recapture them.

# Parallel run

This plan and the SDK plan are carried out at the same time by two agents, each on its own machine. Follow the [shared rules](../parallel-execution.md#sdk-and-dashboard-parallel-run) for setup, file ownership and handoffs.

- Work on `feat/dashboard-tiles`. No phase needs anything from the SDK.
- This branch is expected to land on `main` first. The SDK branch then merges `main` and checks the combined code.
- After any change to `app.css`, run `node crates/acorn-web/design-system/build.mjs` and commit what it writes.

# Related plans

- [Accept browser, Skill and hosted workspace behavior](acorn-browser-workspace/browser-acceptance/index.md) expects an accepted dashboard layout. Its final review should use the new one.
- [Modular web and desktop themes with complete Retro settings coverage](../refactors/modular-app-themes/index.md) restyles the dashboard's settings.
- [Browser workspace runtime performance](../refactors/browser-performance.md) records the WASM size that new chart code adds to.
- [Publish the ACORN workspace design system](../refactors/published-workspace-design-system.md) releases the new tile recipes.

# Execution phases

All phases use one lock, so they run one at a time. DTL-01 to DTL-06 fix the layout. DTL-09 to DTL-11 deliver the four requested tile types and can come before dragging and keyboard editing (DTL-07, DTL-17 and DTL-08). DTL-18 and DTL-19 add the data source and need only DTL-02, so they can come at any point after it. DTL-17 to DTL-20 appear out of sequence because phase IDs are never reused or renumbered.

After any change under `crates/acorn-web/`, run the build and Pages test steps named in `AGENTS.md`. "Pages smoke" below means those steps.

## DTL-01 — Fix collapsed number tiles on phones

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`
- Primary integration lock: browser dashboard
- Outcome: At 700 px and narrower, every visible tile in a customized dashboard has its full column width.
- Focused validation: A 390 px check that hides each tile in turn and fails on any zero-width or overlapping tile, confirmed to fail before the fix; Pages smoke
- Handoff: Record the check; DTL-02 is next.

## DTL-02 — Move the dashboard into its own component

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-01
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`
- Primary integration lock: browser dashboard
- Outcome: `workspace.rs` passes filtered activities to one `Dashboard` component, with no change to markup or behavior.
- Focused validation: `cargo nextest run --package acorn-web dashboard`; Pages smoke with no assertion edits
- Handoff: Record the component's inputs; DTL-03 is next.

## DTL-18 — Switch the dashboard between portfolio and bookmarks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-02
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: A two-state slide control feeds every tile from either the matching portfolio activities or all usable bookmarks, and the choice is remembered.
- Focused validation: Unit tests for no bookmarks, bookmarks that are not loaded or not validated, duplicates and active filters; Pages smoke that compares tile counts for both sources, uses the keyboard and reloads; `make design-check`
- Handoff: Record the rules for each source in the README; DTL-19 is next.

## DTL-19 — Keep the dashboard tab complete and in step

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-18
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/tab-sync-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: The dashboard opened in a new tab or window starts with the current source, then follows bookmark, layout and workspace changes live while keeping its own source.
- Focused validation: Unit tests for a missing or unknown source in the address; `tab-sync-smoke.mjs` with two dashboard tabs on different sources, a bookmark added and removed, a layout change, reload, direct visit and Delete all data, at both `/` and `/acorn/`; Pages smoke
- Handoff: Record what is shared and what each tab keeps; later phases must keep `tab-sync-smoke.mjs` passing.

## DTL-03 — Give every tile a size

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-02
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`
- Primary integration lock: browser dashboard
- Outcome: Each tile carries its size, and an optional free position, as data that sets CSS variables, replacing widths chosen by tile ID and `:has(.metric)` rules without changing what is displayed.
- Focused validation: Unit tests for allowed sizes, the fit check and reading order; `cargo nextest run --package acorn-web dashboard`; Pages smoke with no assertion edits
- Handoff: Record the CSS variables a tile sets; DTL-04 is next.

## DTL-04 — Use one responsive grid at every width

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-03
- Exact write set: `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: CSS Grid automatic placement and container queries lay out every dashboard in 12, 6 or 2 columns, with free placement still offered in its current three-column steps.
- Focused validation: A geometry and reading-order check at 390, 820, 1440 and 2000 px in Chromium, Firefox and WebKit covers the first two acceptance criteria with sample data; the existing free placement smoke checks still pass; `cargo nextest run --package acorn-web dashboard`; Pages smoke
- Handoff: Record the measured heights and coverage beside today's; DTL-05 and DTL-09 become eligible.

## DTL-05 — Save tile sizes and free positions in a version 2 layout

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-04
- Exact write set: `crates/acorn-web/assets/dashboard-layout.js`, `crates/acorn-web/assets/dashboard-layout.test.mjs`, `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/tab-sync-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: Tile order, visibility, size and free positions survive a reload, and version 1 layouts upgrade without losing any of them.
- Focused validation: Rust tests for version 1 with and without positions, side-by-side gaps, overlapping positions, unknown tiles, invalid sizes and corrupt data; JavaScript tests for the same limit on reading and saving; `tab-sync-smoke.mjs`; Pages smoke
- Handoff: Record the version 2 shape and limit in the README; DTL-06 is next.

## DTL-06 — Give tiles a shared frame and an edit mode

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-05
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/scripts/tab-sync-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: Tiles share one title and content frame. The size, move, remove and **Place freely** controls appear only while editing, and the data source control and new-tab link stay visible.
- Focused validation: Pages smoke for entering and leaving edit mode, choosing a size in both arrangements, a size that does not fit beside a freely placed tile, and focus after removal; `make design-check`; Storybook review in every theme
- Handoff: Record the frame recipe; DTL-07 is next.

## DTL-07 — Drag and resize packed tiles with mouse or touch

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-06
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: In the packed arrangement, pointer events move and resize tiles, and the grid itself previews each new order or size before release.
- Focused validation: Unit tests for the new order and nearest allowed size; smoke tests with mouse and emulated touch, including cancel, scrolling near an edge and page scrolling outside a handle; `make design-check`
- Handoff: Record engines tested; DTL-17 is next.

## DTL-17 — Drag and resize freely placed tiles

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-07
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: **Place freely** starts from the positions the grid already shows, and pointer events then move and resize tiles in single-column steps, with a preview of whether the tile fits.
- Focused validation: Unit tests for occupied, out-of-range and exact-fit drops; smoke tests with mouse and emulated touch that leave a gap, refuse an overlap, reload, and visit a narrower width; `make design-check`
- Handoff: Record the free placement rules in the README; DTL-08 is next.

## DTL-08 — Edit by keyboard with announcements and calm motion

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-17
- Exact write set: `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: In both arrangements, the handle can be picked up, moved, resized, dropped or canceled by keyboard, each result is announced, and view transitions animate tiles unless reduced motion is set.
- Focused validation: Keyboard-only smoke for every action, focus and announcement in both arrangements, including a refused drop; checks with reduced motion and without view transition support; `make design-check`
- Handoff: Record the key list in the README; name any screen reader review not performed.

## DTL-09 — Add value and bar count tiles

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-04
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/dashboard/chart/mod.rs`, `crates/acorn-web/src/dashboard/chart/tests.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: Typed values and category counts feed reusable value and bar tiles built with HTML, `subgrid` and CSS sizes, which replace the current number tiles and Top topics.
- Focused validation: Unit tests for empty, single, tied, long-label and overflowing categories; Pages smoke; `make design-check`
- Handoff: Record the data types; DTL-10, DTL-11, DTL-13 and DTL-14 become eligible.

## DTL-10 — Rebuild donuts and let counts change form

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-06, DTL-09
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/dashboard/chart/mod.rs`, `crates/acorn-web/src/dashboard/chart/tests.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: Donuts keep their `conic-gradient`, give each category a fixed color and group small categories as **Other**, and a count tile can be saved as bars, donut or table.
- Focused validation: Unit tests for gradient stops, stable colors and grouping; contrast check for adjacent segments in every theme, plus forced colors and print; Pages smoke for switching form and reloading; `make design-check`
- Handoff: Record the color assignment rule in the README.

## DTL-11 — Add trend line tiles

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-09
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/dashboard/chart/mod.rs`, `crates/acorn-web/src/dashboard/chart/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: Logbook entries, activity starts and outputs by year each draw a labeled SVG line, a data table and a count of undated activities.
- Focused validation: Unit tests for both date field names, time zone offsets at month ends, empty months, upcoming entries, one period and automatic month, quarter or year grouping; Pages smoke using `assets/examples/computing.json`; `make design-check`
- Handoff: Record the grouping rules; DTL-12 becomes eligible.

## DTL-12 — Add dates to the sample portfolio

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-11
- Exact write set: `crates/acorn-web/assets/examples/bucket/amaterasu-mirror-garden/index.json`, `crates/acorn-web/assets/examples/bucket/chang-e-moon-ledger/index.json`, `crates/acorn-web/assets/examples/bucket/inari-foxfire-trails/index.json`, `crates/acorn-web/assets/examples/bucket/jade-hare-observatory/index.json`, `crates/acorn-web/assets/examples/bucket/jade-river-crossing/index.json`, `crates/acorn-web/assets/examples/bucket/kaguya-bamboo-signal/index.json`, `crates/acorn-web/assets/examples/bucket/moonlit-bamboo-grove/index.json`, `crates/acorn-web/assets/examples/bucket/nuwa-stone-bridges/index.json`, `crates/acorn-web/assets/examples/bucket/seven-rivers-one-sea/index.json`, `crates/acorn-web/assets/examples/bucket/thousand-mile-wayfinder/index.json`, `crates/acorn-web/assets/examples/bucket/torii-wind-compass/index.json`, `crates/acorn-web/scripts/pages-smoke.mjs`
- Primary integration lock: browser dashboard
- Outcome: **Try Sample Data** shows a meaningful trend, with synthetic dates and logbook entries in most activities and at least one left undated.
- Focused validation: Every sample activity still validates; Pages smoke checks the trend and its undated count; Graph and Geospatial smoke results are unchanged
- Handoff: Record which activity is intentionally undated.

## DTL-13 — Add the metadata coverage tile

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-09
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/dashboard/chart/mod.rs`, `crates/acorn-web/src/dashboard/chart/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: One tile shows how many matching activities have each important field, as a count and a share.
- Focused validation: Unit tests for missing, empty and alternate field forms and for no activities; Pages smoke; `make design-check`
- Handoff: State in the tile and README that coverage is not a validation result.

## DTL-14 — Add the recent updates tile

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-09
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: browser dashboard
- Outcome: The newest logbook entries are listed with their date, project and recorded health, and selecting one opens its activity.
- Focused validation: Unit tests for ordering, limits, upcoming entries and missing logbooks; Pages smoke for opening an activity and returning focus; `make design-check`
- Handoff: Record the entry limit for each size.

## DTL-15 — Add a tile picker

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-06, DTL-10, DTL-11, DTL-13, DTL-14
- Exact write set: `crates/acorn-web/src/dashboard/mod.rs`, `crates/acorn-web/src/dashboard/tests.rs`, `crates/acorn-web/src/dashboard/view.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/design-system/tokens/foundations.json`, `crates/acorn-web/design-system/themes/themes.json`, `crates/acorn-web/scripts/pages-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/portfolio.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser dashboard
- Outcome: **Add tile** lists every catalog tile by purpose, notes sources with no data, and replaces **Restore hidden tiles**.
- Focused validation: Unit tests for adding, removing and restoring defaults without duplicates, and for adding to the first space that fits in a freely placed layout; Pages smoke by mouse and keyboard; `make design-check`
- Handoff: Record the final catalog in the README.

## DTL-20 — Open the dashboard window in ACORN Desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-19
- Exact write set: `crates/acorn-desktop/tauri.conf.json`, `crates/acorn-desktop/src/commands/tests.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-web/README.md`
- Primary integration lock: Desktop window allowlist
- Outcome: The dashboard link opens one read-and-arrange window of the app itself, with no native commands, and closing the main window closes it.
- Focused validation: Extend the allowlist test for `/dashboard` with and without a source, look-alike hosts and other routes; confirm the capability still names only `main`; one observed Desktop session
- Handoff: Record the observed host and the allowed addresses in the capability matrix.

## DTL-16 — Accept the finished dashboard

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DTL-08, DTL-12, DTL-15, DTL-19
- Exact write set: `crates/acorn-web/scripts/cross-engine-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/dashboard-tiles.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/parallel-execution.md`, `.wiki/plan-network.md`, `.wiki/progress.md`
- Primary integration lock: browser dashboard
- Outcome: Every acceptance criterion has recorded evidence from Chromium, Firefox and WebKit at both `/` and `/acorn/`.
- Focused validation: The geometry matrix with every tile type in both arrangements and both data sources; the new tab in each engine; all themes, forced colors, reduced motion and 200% text; `make lint`, `make test`, `make check-wasm` and Pages smoke; WASM size compared with the shared baseline
- Handoff: Move durable evidence to the README and open repair phases for defects. Retire this plan once DTL-20 is also complete.
