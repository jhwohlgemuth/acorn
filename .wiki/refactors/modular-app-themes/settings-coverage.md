# Retro settings coverage contract

This contract belongs to the [modular theme plan](index.md). The owner requires every control in every settings section, on every page, to use Retro. The table below is a source inventory reviewed 2026-12-23 at `cca3b1bf`. It shows where to look; it is not evidence that a control was inspected. MTH-01 turns it into exact rows.

The same rows define the settings part of the [screenshot baseline](visual-regression.md) for Dark, Light, USWDS and each Grid accent. Owner approval of a Retro change never approves a change to another theme.

## Finding every control

List routes from the `Route` enum in `src/ui.rs` and tools from `Tool` in `src/operations.rs`. Then inspect the rendered app, because some configuration controls do not sit under a heading called Settings. Source searches for `settings-section`, `tool-settings`, `result-settings`, `dashboard-settings`, `graph-settings`, `planning-settings`, `oakley-settings` and the shared field components support that inspection but do not prove coverage. Storybook specimens help design review and do not replace the production controls.

Paths are relative to `crates/acorn-web/`. Entries name components rather than lines so they survive edits.

| Surface | Source | Controls and conditions to list |
| --- | --- | --- |
| Global Settings | `src/ui.rs`: `InfoPage` | Appearance tiles, Grid accents, syntax themes and reset; data display toggles; storage status, export, delete and recovery; repository credentials; recent bucket inputs |
| Shared fields | `src/ui.rs`: `ChoiceField`, `SegmentedChoice`, `ToggleField`, `NumberStepper`, `StandardField`, `SkippedFoldersField`, `FileInput`, `UrlFileInput` | Every option length, selected, disabled, invalid and keyboard state |
| Tool settings | `src/ui.rs`: `ToolWorkspace`, `ReadabilityControls`, `BigOInputMode` | Activity, Standard, Crosswalk, FAIR, Readability, Diff, Discover, Format, Inspect and Big-O; options that change with the standard, format or metric; record why a tool has no settings panel |
| Templates | `src/ui.rs`: `TemplatePicker`, `TemplatePrompt` | Choice, prompt fields, validation and disabled states |
| Result panels | `src/results/mod.rs`: `ResultView`, `Validation`, `Fair`, `Difference`, `Discovery`, `SeverityFilters`, `DiagnosticSortControls`, `ResultSearch` | Filters, counts, search and sort, including sections that appear only for some result counts |
| Portfolio and Dashboard | `src/workspace.rs`: `Portfolio`, `BucketSources`, `LoadedFiles`, `Loader`, `TagFilter`, `RefreshConflicts` | Sort, placement, hidden cards and reset; bucket sources and storage modes; loading, empty and conflict states |
| Planning | `src/planning/`: `overview.rs`, `phases.rs`, `search.rs`, `network.rs` | Filters, sort, grouping, search modifiers, network options and empty states |
| Research graph | `src/research_graph.rs`: `ResearchGraphPage` | Search, regex and case; type filters; sort; neighborhood and focus radius; empty matches and errors |
| Geospatial | `geospatial/src/` and `geospatial/src/map.css` | Basemap, layer and provider options; token fields; local data and CZML; dialogs, offline and unavailable states |
| Oakley | `src/desktop_chat/mod.rs`: `OakleySettings`, `OakleyToggle`; `src/desktop_chat/setup.rs`: `ServiceSetup` | Context, transport, provider, endpoint, model and profile; credentials; permissions; service setup; busy and unavailable states |
| Bot | `src/bot.rs`; `src/host/provision/`: `bot.rs`, `runner.rs` | Every configuration, provisioning, progress and error control |
| Desktop host | `src/host/`: `credentials`, `daemon`, `export`, `extension`, `intake`, `local`, `mcp`, `model`, `prerequisite`, `provision`, `report`, `server`, `transfer` | Provider forms, choices, masked fields, preview, apply, progress, cancel and errors |
| Nested host sections | `src/host/extension/` (`automation`, `effects`); `src/host/intake/` (`capture`, `delivery`, `drafts`, `gather`, `graduation`, `remote`, `resolve`, `search`); `src/host/local/` (`configuration`, `doctor`, `enrichment`, `fixes`, `repository`, `snapshot`); `src/host/model/metadata.rs` | Fields shown only in the desktop app and every branch of their state |
| Other pages and windows | Install, Skills, About, Software and Export routes; detached editor windows; `src/snapshot.rs`, `src/script/mod.rs`, `src/skill/mod.rs` | Configuration disclosures and theme inheritance; record a page with no settings only after inspecting it |

## Inventory row

Each row in `crates/acorn-web/scripts/fixtures/theme-visual/inventory.json` records the route, section, control, component family, state, fixture, stable locator, appearance or accent, width, and whether it applies to web, macOS, Linux or Windows. A row that does not apply keeps its reason. Fixtures and screenshots never contain real credentials.

For each control, consider default, hover, pressed, selected, keyboard focus, disabled, read-only, invalid, busy and long content. For each container, consider closed, open and nested. Include ranges, text areas, code fields, segmented choices, filter chips, help popovers, reset and destructive actions, and loading and error notices.

## Checks

- Selection markers stay aligned at every option length, and monospace text is not clipped.
- Focus stays visible on selected and invalid backgrounds. Meaning survives forced colors and does not depend on hue alone.
- Controls mounted outside `.workspace`, such as dialogs and popovers, still receive the theme.
- Settings work by keyboard and touch at 320, 390, 768 and 1280 px and at 200% zoom.
- Reduced motion removes decoration without hiding the current selection.
- Switching themes clears the previous theme's attributes and keeps setting values.
- Desktop-only controls are readable when disabled in the browser and are inspected separately in the packaged app.
- Destructive and native actions use fixtures, disabled states or cancel paths. A theme check never deletes data, publishes, runs a model or changes a credential.
- The 20 catalog component families and five workflow patterns add to this inventory. They do not replace it.

## Completion

Retro is complete when every applicable row has accepted evidence and no Retro rule remains outside its package. A new route or settings control must add its rows and use shared tokens. A missing row is a defect even when the main workspace looks right.
