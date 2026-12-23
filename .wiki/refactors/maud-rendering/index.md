---
type: Plan
title: Use Maud for generated reports and document markup
description: Replace handwritten report HTML and CLI Percy DOM composition with Maud, then migrate generated ASPECT SVG with output and rendering parity.
created: "2026-12-14"
updated: "2026-12-22"
difficulty: medium
impact: medium
package: [acorn-lib, acorn-cli]
tags: [refactor, maud, html, reporting, pdf, svg, escaping]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Use Maud as the implementation for ACORN-authored report HTML, fact-sheet HTML, and generated ASPECT SVG. Replace markup-bearing `format!` calls, intermediate HTML strings, manual HTML escaping, and the CLI's Percy DOM composition with typed fragments and ordinary Rust functions. Preserve report content, layout, assets, output paths, failure behavior, and existing public string interfaces.

This is an export-rendering refactor. Dioxus continues to own browser and desktop components. Runtime agent-prompt and URL templates, CSS construction, numeric formatting, and XML document serializers retain their current mechanisms.

The [audited inventory and migration rules](inventory.md) identify each target and exclusion. Seven phases have a maximum of five active hours each: 35 active hours of budget, not a duration estimate or a promise about external build/download time. Only MUD-01 is ready. This plan does not authorize implementation by its creation.

# Currency and current evidence — 2026-12-14

Baseline: `02150d63`, including the existing dirty worktree. CodeGraph was attempted first; its CLI reports that it is not installed for the active Node version, and no CodeGraph MCP tool is available. Focused source inspection supplied the evidence below. No Rust, Chromium, performance, or visual acceptance checks were run while authoring this plan.

The portfolio's recorded full review completed on December 1, so a new monthly portfolio-wide review is not due. This session reviews this new plan and overlapping renderer/dependency contracts; it does not refresh unrelated plans or reclassify existing dirty files as completed work.

| Verdict | Inspected source and observation | Consequence |
| --- | --- | --- |
| verified | `crates/acorn-lib/src/io/export/updates/html.rs`: `ActivityEntry::render`, `LogbookEntry::render`, project/title/status/legend helpers, `combine`, and `html_document` concatenate escaped text and markup strings. | Primary Maud migration surface; preserve `String` and `Option<String>` public signatures. |
| verified | `crates/acorn-cli/src/template/mod.rs`: `Renderer`, `Converter`, `HtmlHead`, and `HtmlFooter` produce Percy `VirtualNode`; the contact is inserted through its schema `View`. | Replace the CLI renderer and render the contact locally from its fields. |
| verified | `crates/acorn-cli/src/commands/export/pdf.rs` and `src/commands/infer/mod.rs` serialize the template result with `to_string()`. | Update both consumers when the CLI returns a Maud fragment. The native export backend still accepts a string callback. |
| verified | `crates/acorn-schema/src/types.rs`: `impl View for ContactPoint` is public via the third-party trait; schema `std` enables `percy-dom`. | Removing the CLI dependency does not remove Percy from the workspace. Keep this existing API in this plan. |
| verified | `crates/acorn-lib/src/io/chart.rs`: `Attribute::render` and `ChartOptions::render_svg` construct SVG with strings; the same SVG feeds `usvg`/`resvg` for PNG. | Migrate element composition after an XML round-trip qualification; preserve geometry and numeric formatting. |
| verified | `crates/acorn-lib/src/lib.rs` exposes the host `io` module under `analysis`; `chart` implies `analysis`; `pdf` implies `analysis`. | Enable optional Maud on `analysis` for shared reports and on CLI `pdf` for fact sheets. Do not add Maud to schema/core/WASM UI dependencies. |
| verified | Existing export/template/chart/report and registry tests cover escaped values, ordering, embedded assets, shared adapters, SVG/PNG, and PDF paths. PDF visual tests explicitly require Chromium and `pdftoppm`. | Reuse these fixtures and checks; their existence is not a passing result. Add missing migration assertions in dedicated files. |
| unresolved | Upstream main/API documentation identifies 0.28.0 and `Html`/`ToHtml`, while some book/feature pages still identify 0.27.0 and `Markup`/`Render`. | MUD-01 must verify one published release and its actual API, features, license and compiler requirements before pinning it. Do not combine examples from different releases. |

# Decisions and boundaries

1. **Keep the data and host boundaries.** Shared logbook composition remains in its present `acorn-lib` module. CLI embedded fonts/images, QR generation, filesystem reads/writes, Chromium initialization, print options, and output replacement remain with their current owners. This plan creates no crate and performs no export-package extraction.
2. **Keep Maud private to the renderer implementation.** Private functions return the verified release's typed fragment, preferably `maud::Html` for the API currently documented as 0.28.0. Convert with its consuming string operation once at each existing public/callback boundary. Keep the public logbook traits and `ReportHtmlAssets` shape intact. CLI-only `Converter`/`Renderer` can return the typed fragment because they belong to the binary, with both consumers updated together.
3. **Compose typed fragments internally.** Do not turn fragments into strings and wrap them as trusted markup to insert them into another template. During MUD-02, only the unchanged legacy string parents may receive a converted entry fragment; MUD-03 removes that intermediate path. Existing trait default methods accepting implementor-produced HTML may need one narrowly documented adapter; preserve downstream override semantics instead of replacing virtual trait calls with concrete-type helpers.
4. **Escape data exactly once.** Pass original metadata to Maud text and attribute positions. Remove `quick_xml::escape` only at migrated HTML sites, alongside the corresponding template change. Never unescape data to compensate for double escaping. Preserve the current public `report_period` behavior; use a private plain-text period helper so internal pages do not interpolate a pre-escaped string.
5. **Treat raw content as an explicit boundary.** Fixed embedded styles/font CSS and any retained fixed SVG drawing constants may use the selected release's raw insertion API only beside a comment naming their provenance. Prefer typed icon elements. `ReportHtmlAssets.style` and `font_faces` are caller-supplied CSS, not metadata; document their existing trusted-caller contract. Maud is not a CSS sanitizer, URL validator, or ACORN `Untrusted` verifier. No raw insertion of activity text, prompt/model output, Markdown, or arbitrary formatted strings is allowed.
6. **Preserve CSS and URL policy.** Leave `generate_font_faces`, inline background CSS, and SVG coordinate/path formatting as CSS/numeric formatting where appropriate. Pass complete attributes through Maud's attribute encoder. Preserve existing image validation and resource-resolution policy. Any new URL scheme policy or change to the accepted asset contract requires a separately bounded decision; it must not be hidden in this refactor.
7. **Keep existing public schema rendering.** The new fact-sheet contact helper preserves its current classes, separators and text order without invoking Percy. Retain schema's existing `View for ContactPoint` implementation and regression test. Complete Percy removal requires an explicit compatibility decision and separate plan; do not replace it with a new schema Maud trait or compatibility facade here.
8. **Preserve presentation.** Keep DOM hierarchy, IDs/classes, asset order, icons, section/status ordering, timestamps, paragraph splitting, empty-state handling, page geometry and print CSS. Serialization may change quote style, void-element syntax, entity spelling, or insignificant whitespace; accept only equivalent parsed structure/text and rendered output. Keep exact source assertions when they protect an actual contract. Do not bless changed pagination or content as a serialization difference.
9. **Do not claim speedups.** Retain representative baseline measurements for rendering and artifact size. Compare on identical inputs and tooling; investigate differences beyond normal variation. Changes that require accepting performance/memory trade-offs return to the owner under `AGENTS.md` before proceeding. Do not introduce streaming, caching or broad benchmark infrastructure speculatively.

# Dependency and scheduling contract

```mermaid
flowchart LR
    MUD01[MUD-01 Baseline and qualification] --> MUD02[MUD-02 Entry HTML]
    MUD02 --> MUD03[MUD-03 Complete report HTML]
    MUD02 --> MUD04[MUD-04 Fact sheets]
    MUD02 --> MUD05[MUD-05 ASPECT SVG]
    MUD03 --> MUD06[MUD-06 Artifact acceptance]
    MUD04 --> MUD06
    MUD05 --> MUD06
    MUD06 --> MUD07[MUD-07 Integration and retirement]
```

MUD-03, MUD-04, and MUD-05 have disjoint principal renderer files, but they are not an instruction to delegate. Tests and final gates must use a coherent tree. Every phase owns exactly its listed implementation files plus the common planning-maintenance write set: this entrypoint, `inventory.md`, `../index.md`, `../../index.md`, `../../plan-network.md`, and `../../parallel-execution.md`. Maintenance reconciles status/evidence and prunes completed phases; it does not expand implementation scope.

- [Workspace dependency audit](../workspace-dependency-audit.md): share the Workspace graph lock for manifests/lockfile only. Audit upgrades are neither a prerequisite nor part of the Maud dependency update; preserve unrelated lockfile changes.
- [Grouped report separators](../../features/grouped-report-separators.md): SEP-02 and MUD-03/04/06 share the report rendering/adapter boundary. Serialize their changes and rebaseline expectations against whichever lands first. Grouping is independent functionality and is not added here.
- [Database-backed artifacts](../../features/database-backed-artifact-generation.md): consume the same typed input and existing string callbacks. Database selection/manifests and Maud are independent; serialize shared export dispatch changes. Do not duplicate file/database templates or gate Maud on DuckDB.
- [Crate boundaries](../crate-boundary-architecture.md): [DCK](../../features/revealjs-presentations.md) creates `acorn-export` for RevealJS decks only, without Maud and without moving these renderers; DCK-01 and MUD-01/02/04 serialize on the Workspace graph lock. Extracting these renderers into `acorn-export` is not scheduled by this plan. These pure renderers should remain movable without Maud leaking into domain schemas or host I/O moving into templates.
- Browser workspace/themes/planning have dirty files in the current tree. No Maud phase owns them. Preserve Dioxus text escaping and the inference trust boundary.

# Execution phases

## MUD-01 — Freeze behavior and qualify one Maud release

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; recheck the dirty tree and tool availability before taking the Workspace graph lock.
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/export/updates/html.rs`, `crates/acorn-lib/src/io/export/updates/html/tests.rs` (new), `crates/acorn-cli/src/template/tests/mod.rs`, `crates/acorn-cli/src/commands/export/tests/updates.rs`.
- Primary integration lock: Workspace graph
- Outcome: Mergeable characterization tests protect the existing renderer, and a test-only Maud dependency demonstrates the chosen release's escaping, nested fragments, string conversion, CSS insertion and SVG XML behavior. Product rendering is unchanged.
- Work: Verify the release from registry metadata/source; pin it centrally with default features disabled and no web-framework adapters. Initially use a library dev-dependency. Confirm the workspace Rust version and project unsafe/lint rules support it without weakening lints. Record the actual fragment/raw-insertion API and dependency graph in durable test documentation. Add tests using existing report fixtures and synthetic values constructed in tests for all three statuses, both entry variants, compact/full/invalid timestamps, no updates, empty optional lists, and hostile characters. Freeze baseline HTML from the unmodified renderer and all relative-resource/base-URL inputs under ignored `tmp/maud-rendering/baseline/`, with exact commands, tool/font versions and dimensions; generated local acceptance artifacts are the only additional output write surface. Render baseline PDFs now when the tools exist. If Chromium/`pdftoppm` is missing, preserve the frozen HTML/resources so MUD-06 can render both old and new HTML with identical tooling, and record that unfulfilled prerequisite; do not call visual acceptance complete.
- Focused validation: `cargo nextest run -p acorn-lib --features analysis io::export`; `cargo nextest run -p acorn-cli template::tests`; `cargo nextest run -p acorn-cli commands::export::tests::updates`. Ensure the new Maud smoke and characterization tests are selected and actually run.
- Handoff: Record the selected version, API names, feature graph, baseline receipts and any absent visual tools; remove MUD-01 and make MUD-02 ready only after qualification succeeds. Do not store generated PDFs or timing logs in the active plan as historical task output.

## MUD-02 — Render logbook entries and icons with typed fragments

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-01; chosen dependency/API and escaping expectations frozen.
- Exact write set: `Cargo.lock`, `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/export/updates/html.rs`, `crates/acorn-lib/src/io/export/updates/html/tests.rs`, `crates/acorn-cli/src/commands/export/tests/updates.rs`.
- Primary integration lock: Workspace graph
- Outcome: Activity and status-update articles, optional details/lists and category icons use Maud; public entry rendering still returns `String` and unchanged string-based page parents remain usable.
- Work: Move Maud from test-only to an optional production dependency enabled by `analysis`. Render entries and icons through private fragment helpers; keep text-only details/timestamps as plain strings. Preserve heading/debug display, paragraphs, list order, classifications, event/discovery details, status health/reason/evidence/risk and all 12 icons. Keep all metadata out of raw insertion. Test literal `&amp;` as data as well as `<`, `>`, both quote types, Unicode and multiline content, proving exactly one encoding pass and correct decoded DOM text.
- Focused validation: Run the MUD-01 focused suites; `cargo check -p acorn-lib --no-default-features --features analysis`; `cargo check -p acorn-lib --no-default-features --features std`. Inspect `cargo tree -p acorn-lib --no-default-features --features std` to ensure Maud is absent from that narrow production graph.
- Handoff: Remove MUD-02; identify the private typed entry/icon boundary and the temporary conversion into legacy page strings. MUD-03/04/05 may then become ready, subject to their specific prerequisites and locks.

## MUD-03 — Compose complete report pages with Maud

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-02; rebaseline any SEP-02 changes before editing shared report HTML.
- Exact write set: `crates/acorn-lib/src/io/export/updates/html.rs`, `crates/acorn-lib/src/io/export/updates/html/tests.rs`, `crates/acorn-cli/src/commands/export/tests/updates.rs`.
- Primary integration lock: report HTML composition
- Outcome: Status groups, credits, topics, project/title/legend pages, combined output and the HTML shell use typed composition instead of HTML-bearing `format!` calls.
- Work: Keep `LogbookUpdatesHtml`, `LogbookEntryRender`, `combine`, `legend_html` and asset signatures intact. Preserve the semantics of trait default calls for external implementors, including custom project/title bodies. Use private plain-text period generation internally while retaining public period output compatibility. Keep report CSS/font content raw only through the documented caller/embedded-style boundary; encode attributes normally. Preserve all CSS selectors, status/category labeling, cover logo rules, project and legend order, and absence of blank/empty sections. Do not change `updates.css`, grouping logic, or report window selection. Exercise caller-supplied default/empty assets without adding an unrelated asset-validation API.
- Focused validation: `cargo nextest run -p acorn-lib --features analysis io::export`; `cargo nextest run -p acorn-cli commands::export::tests::updates`; structural comparisons covering empty/general-only/multiple-project documents and a test-local external implementor of the public trait.
- Handoff: Remove MUD-03; record the finite raw insertion sites and why each is necessary. Remaining formatting in this module must be plain text/CSS, with no arbitrary HTML string concatenation apart from the documented public-trait adapter.

## MUD-04 — Replace CLI Percy DOM fact sheets

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-02; the Workspace graph lock is available; recheck all template consumers.
- Exact write set: `Cargo.lock`, `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/template/mod.rs`, `crates/acorn-cli/src/template/tests/mod.rs`, `crates/acorn-cli/src/commands/export/pdf.rs`, `crates/acorn-cli/src/commands/infer/mod.rs`.
- Primary integration lock: Workspace graph
- Outcome: Fact sheets, head/footer and contact markup render through Maud; the CLI no longer directly depends on Percy DOM.
- Work: Add optional workspace Maud to CLI `pdf`, remove CLI `percy-dom` and its feature edge, and convert CLI-only render results to the qualified typed fragment. Replace `content.to_string()` at both PDF and native inference backend callbacks with the selected fragment's consuming conversion. Write a local contact fragment that borrows `ContactPoint` fields, preserving its old markup. Preserve the three branded header/footer selections, draft fallback image, authored image URL/caption, ASPECT-before-QR ordering, embedded fonts, disclaimer and missing-asset errors. Remove HTML pre-escaping alongside each template replacement. Keep CSS generation and resource preflight behavior. Do not edit schema `types.rs`, schema manifests or its existing Percy regression test.
- Focused validation: `cargo nextest run -p acorn-cli template::tests`; `cargo nextest run -p acorn-schema test_contact_view_escapes_rendered_fields`; `cargo check -p acorn-cli --no-default-features`; `cargo check -p acorn-cli --no-default-features --features pdf`. Inspect both CLI and schema dependency edges, documenting the intentionally retained schema Percy owner.
- Handoff: Remove MUD-04; record all callback conversions and the remaining Percy dependency explicitly. Do not claim that Percy is absent from the workspace or the transitive CLI graph.

## MUD-05 — Compose ASPECT SVG with Maud

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-02 and MUD-01's passing XML round-trip qualification for SVG emitted by the selected release. Failure of this qualification blocks this phase; it does not authorize a broad XML serializer change.
- Exact write set: `crates/acorn-lib/src/io/chart.rs`, `crates/acorn-lib/src/io/chart/tests.rs`.
- Primary integration lock: ASPECT chart renderer
- Outcome: SVG elements compose as typed fragments while existing SVG bytes/PNG and chart options remain the public result types.
- Work: Convert attribute foreground/labels/scores and the outer SVG to Maud. Preserve `xmlns`, case-sensitive `viewBox`, explicit closing elements, IDs, accessibility text, CSS, dimensions, layer order, colors, zero markers, missing-value behavior and all option combinations. Keep `sector_path`, color hex strings, ratios and precision formatting unchanged. Validate as standalone XML, not only an HTML DOM. Keep `usvg`/`resvg`, font selection and PNG output pipeline unchanged; use existing Maud activation through `chart -> analysis` rather than another feature family.
- Focused validation: `cargo nextest run -p acorn-lib --features chart io::chart::tests`; XML parse/namespace/attribute round-trip assertions; existing SVG-to-PNG test plus decoded geometry/content comparison against the frozen baseline. Never fix a serializer mismatch by wrapping dynamic SVG strings as raw HTML.
- Handoff: Remove MUD-05; record XML and PNG parity, with any serializer-only changes distinguished from geometry or pixels. MUD-06 waits for all three renderer migrations.

## MUD-06 — Accept direct, report and native artifact output

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-03, MUD-04, MUD-05; baseline receipts from MUD-01; configured Chromium, `pdftoppm`, fonts and required source assets. Tool installation or missing host access is a waiting prerequisite, not a passing check.
- Exact write set: `crates/acorn-cli/src/commands/export/tests/mod.rs`, `crates/acorn-cli/src/commands/export/tests/updates.rs`, `crates/acorn-cli/src/commands/export/pdf/tests.rs`, `crates/acorn-cli/src/commands/report/tests/mod.rs`, `crates/acorn-cli/tests/registry/export.rs`.
- Primary integration lock: report acceptance
- Outcome: Existing CLI and native backend integrations produce equivalent HTML/PDF and unchanged adjacent document behavior, with durable assertions for the refactor's meaningful risks.
- Work: Run the existing with-ASPECT/without-ASPECT PDF visual snapshots without automatically accepting replacements. Compare cover, general updates, project continuation, combined project order, footer/font/image loading and legend pages from existing report fixtures. Inspect page count, MediaBox, extracted text, rasterized pages and failed resource requests. Include titles/contact/captions/entry text containing hostile characters to detect content loss or double escaping. Reuse existing missing-image-before-overwrite and native registry parity tests. Exercise Markdown/DOCX/PPTX regressions to verify the shared export plumbing was preserved; Maud does not rewrite those serializers. Record baseline/new render time and artifact sizes on the same inputs without asserting a performance benefit. A new defect requiring source edits outside this write set becomes a bounded repair phase before integration.
- Focused validation: `cargo nextest run -p acorn-cli test_export_pdf_ --run-ignored all`; `cargo nextest run -p acorn-cli commands::export::pdf::tests`; `cargo nextest run -p acorn-cli commands::report::tests`; `cargo nextest run -p acorn-cli --test registry export`. Verify actual test selection and report configured/skipped environment-dependent branches accurately. The two existing visual snapshot files stay read-only unless a separately reviewed presentation change authorizes updates.
- Handoff: Remove MUD-06 only after render and integration evidence passes. Preserve durable commands and behavior assertions in tests/docs; keep unobserved environments explicit. MUD-07 is ready when no acceptance defect remains.

## MUD-07 — Verify feature boundaries and retire the plan

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MUD-06; implementation files stable and no competing workspace gate/format operation.
- Exact write set: `ARCHITECTURE.md`, `AGENTS.md`, `README.md`, plus deletion of this plan's `index.md` and `inventory.md` and updates to `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`.
- Primary integration lock: workspace validation
- Outcome: Renderer ownership/escaping rules are durable, required gates pass, and no completed plan remains in the active queue.
- Work: Update architecture to identify Maud's report/fact-sheet/SVG scope, private fragment/public-string boundary, caller-trusted CSS and retained schema Percy API. Add a concise always-on renderer rule to AGENTS only after implementation establishes it. Update README only if a user-observable export guarantee or dependency prerequisite actually changed; do not advertise a behavior-preserving refactor as a new feature. Audit target files for leftover HTML-bearing `format!`, manual HTML escaping, raw insertion, public Maud leakage and unintended dependency activation. Preserve non-HTML quick-xml, Tera and Handlebars consumers. Retire after evidence is durable; recalculate portfolio counts/rows and remove every index/network/lane reference.
- Focused validation: `make lint`, `make test`, `make check-wasm`; narrow `cargo check -p acorn-lib --no-default-features --features std` and `--features acp`, CLI no-default and PDF-only checks; inspect production `cargo tree` output for the corresponding narrow feature combinations. Run the planning validator and `git diff --check` after reconciliation. Report pre-existing/tool/network failures precisely; do not silently broaden dependency updates or modify unrelated dirty files.
- Handoff: Remove MUD-07 by deleting the plan after all criteria below pass. If a gate finds a new defect, keep remaining work as an explicit bounded phase rather than claiming retirement.

# Acceptance criteria

- Shared update/project/title/combined/legend HTML uses Maud with private typed composition; existing public string interfaces, trait overrides and asset shape remain compatible.
- CLI fact sheets, head/footer and contact use Maud; no CLI source or direct manifest edge uses Percy. Schema's legacy public Percy view remains tested and explicitly documented.
- ASPECT SVG uses typed composition, parses as standalone namespaced XML, preserves geometry/options, and still renders PNG through the existing pipeline.
- Metadata is encoded once in the right HTML context. Existing CSS, asset URL policy, `Untrusted` handling and source validation are preserved; no generic raw-string escape hatch is introduced.
- Report/PDF content, order, pagination, fonts, images, category icons, print geometry, output paths and overwrite/error behavior are accepted with rendered evidence. Snapshot changes are not automatically approved.
- Maud is optional for host renderers and absent from narrow production `std`/ACP/WASM/core/schema graphs where it is not selected. Dioxus components and runtime templates remain unaffected.
- Required focused checks, workspace gates and portability checks pass, or a named unresolved blocker prevents retirement. Test existence, compile success and environment-dependent skipped branches are not visual/runtime acceptance.

# Upstream evidence

Opened December 14, 2026: [Maud overview](https://maud.lambda.xyz/) explains the compiled `html!` model; [text and escaping](https://maud.lambda.xyz/text-escaping.html) documents default escaping and explicit raw insertion; [API index](https://docs.rs/maud/latest/maud/) and [Html API](https://docs.rs/maud/latest/maud/struct.Html.html) identify the currently documented fragment/conversion API. The [partials guide](https://maud.lambda.xyz/partials.html) illustrates composition through ordinary Rust functions but currently shows older release names. The [FAQ](https://maud.lambda.xyz/faq.html) explicitly warns that escaping is not context-aware; do not infer URL/CSS sanitization. MUD-01 resolves the observed documentation/version mismatch against the actual selected release.
