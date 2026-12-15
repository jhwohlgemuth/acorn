# Rendering inventory and migration contracts

Source inspection on December 14, 2026 at `02150d63` plus the dirty working tree. Locators below identify inspected symbols, not historical line numbers. Recheck them before implementing. This is supporting evidence for the [executable plan](index.md), not a separate plan or phase queue.

## Adopt Maud

| Source | Current mechanism | Planned replacement | Preserved contract |
| --- | --- | --- | --- |
| `crates/acorn-lib/src/io/export/updates/html.rs`: `ActivityEntry::render` | `format!` articles, paragraph/list strings, explicit XML escaping | Private entry fragment with normal text interpolation | Paragraph splitting/trim rules, optional list presence, category/event/discovery/classification/archive labels, compact/full timestamps |
| Same module: `DisplayIcon::icon` | Fixed SVG drawing strings plus formatted wrapper | Typed SVG fragment, preferably with fixed typed paths/shapes | All 12 categories, path data, currentColor styling, `viewBox` and `aria-hidden` |
| Same module: `LogbookEntry::render` | Formatted status article and optional health/evidence/risk paragraphs | Typed status-entry fragment | Health/summary/significance/date and optional detail order |
| Same module: `render_status_group`, `project_body` | Concatenated articles/status groups/credits/subtitle/topics | Typed loops, conditional fragments, project wrapper | Completed/in-progress/upcoming ordering, status updates first, singular/plural credit labels, trimmed nonempty topics and empty states |
| Same module: `title_body`, `legend_body`, `combine`, `html_document` | Full-document and section strings, CSS and asset interpolation | Typed document/page fragments with reviewed CSS insertion | Cover-only header logos, title month, report period, project order, legend explanations, print CSS and footer assets |
| `crates/acorn-cli/src/template/mod.rs`: `ExportContext<ResearchActivity>::render` | Percy `html!`/`VirtualNode`, list node vectors, manual escaping | Maud fragment functions | Scalar/list projection, draft errors/fallback, authored image/caption, branded headers, research focus and code ordering |
| Same module: `HtmlHead::render`, `HtmlFooter::render`, contact insertion | Percy nodes and schema `View` conversion | Private head/footer/contact functions | Existing selectors, separators, text whitespace, font/disclaimer/logo order and embedded asset errors |
| `crates/acorn-lib/src/io/chart.rs`: `Attribute::render`, `render_svg` | Formatted SVG element strings and joined sectors | Typed SVG fragments after XML qualification | Namespaces, case-sensitive attributes, precision, colors, layering, zero versus missing values, independent label/score toggles, SVG/PNG output |

## Retain existing mechanisms

| Source / surface | Evidence | Reason to retain |
| --- | --- | --- |
| `crates/acorn-web/src/main.rs`, `workspace.rs` and other Dioxus components | `rsx!`, signals and Dioxus launch already own UI | Maud does not improve reactive components or their lifecycle. No Maud dependency in `acorn-web`. |
| `crates/acorn-web/src/ui.rs`: `Icon` | A formatted SVG `use` string is inserted through `dangerous_inner_html` alongside static legacy artwork | Prefer a future native RSX `use` node if this component is revised. Do not add a host template engine to remove this isolated browser string; current dirty UI files are outside the write set. |
| `crates/acorn-web/src/syntax.rs` and syntax/highlight JavaScript | Highlighting produces HTML consumed as a browser fragment | This is a highlighter output boundary, not a report template. Preserve its escaping and size limits. |
| `crates/acorn-lib/src/io/api/mod.rs`: `render_template` | `Tera::one_off(template, &context, false)` renders runtime URL/path templates | User/config-supplied template strings cannot become compile-time Maud source; preserve URL semantics. |
| `crates/acorn-schema/src/agent/mod.rs`: prompt rendering | Handlebars strict mode, JSON helper and disabled HTML escaping render runtime prompt bodies | Prompt text/frontmatter are not HTML. Maud would change their contract. |
| `crates/acorn-schema/src/types.rs`: `View for ContactPoint`; `src/tests/types.rs` | Public third-party trait implementation with a focused escaping test | Keep API compatibility. Removing this last schema Percy consumer is a separate explicit compatibility decision; do not add a replacement schema Maud implementation here. |
| `crates/acorn-lib/src/io/export/updates/mod.rs`: `write_docx_updates`; PowerPoint/OOXML code | XML declarations, namespace-qualified `w:*` elements, relationships and ZIP parts | HTML serialization is not a general XML/OOXML serializer. Preserve quick-xml and existing XML escaping. |
| `template/mod.rs`: `DataUri`, `generate_font_faces`, background styles | Asset encoding and CSS text generation, not element trees | Keep MIME/base64/error behavior and CSS formatting; embed the result at a documented CSS boundary. |
| `chart.rs`: `color_hex`, `sector_path`, score formatting | Numeric/path syntax and fixed precision | Keep `format!` for values. Maud controls elements/attributes, not geometry calculations. |
| RDF/Turtle/N-Triples, Markdown, terminal labels, SQL, identifiers, plist and diagnostics | Some strings contain angle brackets or markup-like delimiters | Matching `<` or `format!` is not evidence that the output is HTML. No repository-wide format-macro replacement. |
| Static HTML, vendor assets, documentation, SVG banners, test fixtures and comments | Authored files/fixtures are not Rust HTML string composition | Do not translate static assets into macros or edit generated banner copies. |

## Consumers and feature placement

- `crates/acorn-cli/src/commands/export/html.rs` supplies embedded `ReportHtmlAssets` and delegates to shared string-returning methods; no new alternate renderer is required.
- `crates/acorn-cli/src/commands/report/mod.rs` composes combined and separate reports through that adapter. Its selection/window/grouping/manifest policy stays outside Maud templates.
- `crates/acorn-lib/src/io/mcp/tools/native/export/projection.rs` consumes shared updates HTML. `export/mod.rs` accepts a callback returning HTML strings. Preserve those callback types.
- `crates/acorn-cli/src/commands/export/pdf.rs` and `src/commands/infer/mod.rs` both consume the CLI fact-sheet renderer. Update both conversion sites in MUD-04.
- `acorn-lib` gates the main `io` surface on `analysis`. Put optional Maud there; `chart` already implies `analysis`. Adding a new `html` feature with a second unrelated public surface is unnecessary for this migration.
- CLI `pdf` currently selects Percy, Chromium and charts. Replace only its direct Percy edge with optional Maud. The schema `std` dependency still selects Percy; the workspace lockfile may legitimately retain Percy packages afterward.
- The Maud dependency must not enable web-framework adapters. Record the chosen release's license and compiler floor in MUD-01 and check compatibility with workspace `rust-version = "1.98.0"` without assuming the latest documentation equals the published crate.

## Test and fixture map

| Existing evidence | Use during migration | Limitation |
| --- | --- | --- |
| `crates/acorn-cli/src/commands/export/tests/updates.rs` | Metadata/credit/topic order, paragraph escaping, timestamps, cover-only assets, all legend icons and shared/CLI equality | Primarily string assertions, not PDF or browser rendering. |
| `crates/acorn-cli/src/template/tests/mod.rs` | HECATE, sectionless draft, populated/escaped context, authored/fallback image, missing assets and ASPECT-before-QR | Does not alone prove fonts, whitespace layout or pagination. |
| `tests/fixtures/data/highlight/hecate/index.json`; `tests/fixtures/report/materials-discovery/index.json`; `tests/fixtures/report/config.json` | Existing data for frozen before/after documents and reports | Verify their present content/config and renderer tool availability; do not assume a new fixture directory exists. |
| `crates/acorn-cli/src/commands/export/tests/mod.rs`: `test_export_pdf_with_aspect_visual_snapshot`, `test_export_pdf_without_aspect_visual_snapshot`, missing-image-before-output-replacement test | Direct fact-sheet PDF/content and overwrite policy | Explicitly ignored by default and require installed tools; a default test pass does not execute them. |
| Existing snapshots under `crates/acorn-cli/src/commands/export/tests/snapshots/` | Frozen PDF raster baselines | Read-only by default. Never update them just to make the new serializer pass. |
| `crates/acorn-cli/src/commands/export/pdf/tests.rs` | Combined PDF order/inherited page geometry | Synthetic PDF merge test; it does not render report HTML. |
| `crates/acorn-cli/src/commands/report/tests/mod.rs` | General-only combined selection, per-project reports/manifests, PDF when Chrome is configured, adjacent PPTX behavior | Environment-dependent branches may execute without performing a render; inspect branch receipts. |
| `crates/acorn-cli/tests/registry/export.rs` | Direct/shared/native PDF, updates documents and neighboring PPTX parity | Some checks need the configured native rendering environment. |
| `crates/acorn-lib/src/io/chart/tests.rs` | Full/missing/zero values, label/score combinations, viewBox/path geometry and PNG signature | Add standalone XML and decoded image assertions; a PNG signature alone is weak visual evidence. |
| `crates/acorn-schema/src/tests/types.rs`: `test_contact_view_escapes_rendered_fields` | Protect the retained schema API while moving the CLI consumer | This legacy test must remain; migrate equivalent coverage into the new CLI contact helper too. |

## Escaping and parity matrix

1. Text fields: titles, subtitles, names, credits, captions, list items, keywords, timestamps including invalid fallback strings, health evidence/reason/risk and report labels. Assert decoded DOM text equals input and no new element/attribute is injected.
2. Character cases: `<script>`, `</style>` as ordinary metadata, `&`, literal `&amp;`, both quote types, Unicode and paragraph breaks. Literal pre-escaped-looking data must remain literal data after one encoding pass.
3. Attributes: authored image source/alt and embedded asset URIs. Assert attribute boundaries and decoded values; preserve current URL/resource checks rather than treating HTML escaping as scheme validation.
4. CSS: exercise bundled `project.css`/`updates.css`, generated font faces, cover backgrounds and footer images. CSS must not become visible escaped text or contain altered quotes/entities. Caller-supplied CSS retains its documented trusted-caller precondition; this migration makes no sanitizer claim.
5. Fragments: nested helpers remain typed until a public boundary. No double-encoding of trusted renderer output, and no blanket raw wrapper around formatted metadata. Public trait overrides remain observable through default document methods.
6. Standalone SVG: parse with the existing XML tooling, require the SVG namespace and exact `viewBox`/path/ID/accessibility values, then render with `usvg`/`resvg`. Do not use HTML parser recovery as proof of XML validity.
7. Printing: compare source/DOM content separately from PDF text, page geometry and raster output. Serialization-equivalent whitespace can still affect inline contact separators or paginated reports; rendered parity decides those cases.
8. Runtime and graph: record meaningful test execution, render time and artifact size on identical tools/inputs. Compile success, a test returning early for unavailable tools, or an unchanged string snapshot is not a complete acceptance result.

## Repair and retirement rules

Unexpected dependency incompatibility, broken external trait behavior, unsafe raw insertion, standalone SVG serialization failure, or a layout difference creates bounded repair work with its own exact files and validation. It does not silently enlarge the current five-hour phase. Keep the relevant phase blocked until its prerequisite exists.

At retirement, move the durable renderer contract into `ARCHITECTURE.md`/the relevant code tests and any new always-on rule into `AGENTS.md`. Remove this inventory with the entrypoint; `.wiki` retains only remaining work.
