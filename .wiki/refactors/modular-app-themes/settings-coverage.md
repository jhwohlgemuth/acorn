# Retro settings coverage contract

Owner requirement, November 30: every control across all pages' settings sections must use Retro. Retro is now an active hard-coded production appearance, but this document remains an initial source-based inventory, not completed coverage or acceptance. MTH-01 must enumerate exact route/control/state rows against the current production app before package extraction; changes to routes invalidate the corresponding inventory rows.

The same inventory also defines the settings portion of the mandatory [existing-theme screenshot baseline](visual-regression.md). Capture each applicable control/state before refactoring for Dark, Light, USWDS and every Grid accent, then compare matched production images after migration. Retro's new design approval cannot authorize visual changes to existing themes or replace their before-image evidence.

## Discovery and evidence

Enumerate routes from `src/ui.rs` and `Tool::slug` in `src/operations.rs`. Inspect actual rendered settings, including controls under labels other than the literal word Settings. Supplement that with source searches for `settings-section`, `tool-settings`, `result-settings`, `dashboard-settings`, `graph-settings`, `oakley-settings`, map settings and shared `ChoiceField`/`ToggleField` consumers. Text matching alone is not a coverage proof. Dioxus owns the production controls and interactions. HTML Storybook specimens support design review but cannot substitute for exercising rendered Dioxus controls; the existing map is tested through its current React bridge. No new React implementation is required for this inventory.

| Surface | Inspected entrypoints | Controls and conditional branches to enumerate |
| --- | --- | --- |
| Global Settings | `src/ui.rs:717–856` | Appearance tiles, Grid accents, syntax theme choices, reset; data display toggles; browser storage status/export/delete/recovery; repository access credentials; recent bucket inputs; release/Skill controls. |
| Review/activity and metadata-standard checks | `src/ui.rs:1773–1854`, `src/results/mod.rs` | Standard/format choices, skip-all and individual check groups, readability metric/threshold, vocabulary matching; native check options and result severity/sort/filter sections after actual fixture results. |
| Format | `src/ui.rs:1782–1801,1842–1854` | Standard-specific allowed format choices and vocabulary matching; changing the standard changes which controls/options exist. |
| Crosswalk | `src/ui.rs:1802–1816,1867+` | Input/output standards/formats, import seeds, contact code editor, identifier field, inline help and warnings. |
| Readability, Diff, Inspect, FAIR, Big-O | `src/ui.rs:1778–1781,1855–1866`, `src/results/mod.rs` | Metric/threshold, diff format and operation filters, identifier choices, metadata standard, input-mode choices, symbol-assumption editor, error/result-dependent sections. |
| Discovery and other routes without a tool Settings panel | `src/ui.rs:1773`, route and Tool inventory | Explicitly record the conditional absence of that panel; inspect any result settings/adjacent configuration. Absence is not assumed for the entire route. |
| Result panels | `src/results/mod.rs:233,317,452,637,786` | Patch-operation filters, counts, severity/type filters, sort, search and optional sections rendered only when result counts exceed one. |
| Portfolio and Dashboard | `src/workspace.rs:647–659`, remaining workspace filters | Original/A–Z/Z–A sort, free placement, restore hidden, reset, disabled/loading and all-hidden states; loaded-file/result filters. |
| Research graph | `src/research_graph.rs:577–610,781,821` | Search/regex/case/error, entity/relationship types, sorting, OFF/ON neighborhood, focus radius, entity/edge tab settings, empty matches. |
| Geospatial | `geospatial/src/map.css`, `geospatial/src/map.tsx` and imported local controls | Basemap/layer choices, provider options and token fields, local data/CZML controls, selected/checked states, popover/dialog placement, zoom and unavailable/offline states. Enumerate exact component owners in MTH-01. |
| Oakley | `src/desktop_chat/mod.rs:109` onward and remaining settings body | Context, transport, provider/endpoint/model/profile controls, saved credentials, offline and permissions, conditional transport sections, busy/disabled/native-unavailable states. |
| Desktop/Host | `src/host.rs`, `src/host/{local,mcp,credentials,model,report,server,daemon,transfer,export,provision,extension,intake,prerequisite}.rs`, `src/bot.rs` | Every application-owned settings subsection, provider-specific form, choice/toggle, masked input, progress/cancel, preview/apply/save control and errors. Include nested modules below these roots. |
| Nested host workflows | `src/host/local/{configuration,doctor,enrichment,fixes,repository,snapshot}.rs`; `src/host/intake/{capture,delivery,drafts,gather,graduation,remote,resolve,search}.rs`; `src/host/provision/{bot,runner}.rs`; `src/host/model/metadata.rs`; `src/host/extension/automation.rs` | Enumerate conditional/native-only fields and all state branches. Use local mocked responses for visual tests; no operation authority follows from a theme test. |
| Other pages and popouts | Current route inventory, standalone editor, export/install/Skill/about views | Mark exact no-settings cases only after inspection. Check popout inheritance, any configuration disclosures and controls added since this inventory. |

## Per-control acceptance row

The machine-readable production inventory at `crates/acorn-web/scripts/theme-settings-coverage.json` should record route, section, fixture/preconditions, stable semantic locator, component family, applicable states and supported surface (web, native or both). Evidence records include engine/platform, revision, theme/accent, viewport/device scale, fixture hash, before/after/diff image IDs and outcome. Existing-theme visual acceptance requires screenshots; assertions supplement them. Do not store real credentials in fixtures or screenshots.

For each applicable control, inspect default, hover, active/pressed, selected/checked, keyboard focus, disabled, read-only, invalid, busy and long-label/content states. For containers, inspect closed/open and nested disclosures. Include number/range inputs, checkboxes/radios, selects, textarea/code fields, segmented choice bars, OFF/ON groups, filter/count chips, search modifiers, help popovers, destructive/reset actions and loading/error notices. An inapplicable state is documented; it is not silently skipped.

Specific checks:

- Selection pseudo-elements, moving indicators and text remain aligned at all option lengths. Monospace does not clip fixed-width abbreviations or obscure the selected state.
- Focus remains visible over selected and invalid backgrounds; meaningful differences remain in forced colors and without hue alone.
- Buttons and form controls inherit appropriate theme tokens despite selector specificity, nested containers or portal mounting outside `.workspace`.
- Compact settings remain usable by keyboard and touch, at 200% zoom and 320/390/768/1280 px widths. Horizontal scrolling is limited to genuinely wide controls/data and retains reachable focus.
- Reduced motion removes decorative movement without hiding current selection. Switching themes clears prior presentation attributes and preserves settings values.
- Disabled native-only controls remain readable in web mode; enabled desktop controls are separately inspected in the packaged application.
- Destructive/native controls are verified with fixtures and disabled/cancel paths, not by deleting user data, publishing, running models or changing credentials.
- The 19 current catalog families and five existing pattern families supplement this inventory; they do not replace route coverage.

## Completion rule

Retro remains available in the current app, but it is not MTH-complete until every applicable route/section/control/state row has accepted evidence and its hard-coded presentation is extracted into the package contract. Any owner-deferred platform remains explicit. New routes or settings controls must update this inventory and consume shared tokens. Missing coverage or hard-coded appearance escaping the future package contract is a defect, even when the main workspace looks correct.

Each refactored existing theme remains unaccepted until all its settings rows satisfy the frozen near-pixel-perfect before/after contract. A shared control change for Retro must preserve all existing-theme baselines. Missing controls, changed wrapping/geometry, lost focus outlines or altered selection appearance cannot be accepted by regenerating snapshots or masking the affected region.
