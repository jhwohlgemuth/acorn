---
okf_version: "0.1"
type: Plan
title: Integrate planning portfolios into the ACORN Browser Workspace
description: Migrate the useful OKF Plan Browser capability into ACORN web/Desktop as a native Planning page, a multi-skill catalog, and a Waza-backed skill development workflow.
created: "2026-12-10"
updated: "2026-12-14"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-wasm, acorn-web, acorn-desktop, acorn-cli]
tags: [feature, browser, desktop, planning, wiki, skills, waza, ast-grep, code, rust, gitlab, github, graph, search, accessibility]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-10

Scope: the local `~/dev/re/okf-plan-browser` repository and its published capability inventory in `README.md`; its `src/`, `src-tauri/src/main.rs`, planning skill, Waza evals, release workflow, and parser/graph tests; ACORN's current `crates/acorn-web/src/ui.rs`, `workspace.rs`, `session.rs`, `research_graph.rs`, `skill.rs`, `tabs.rs`, `details.rs`, `assets/effects.js`, `assets/remote.js`, `build.rs`, `crates/acorn-cli/assets/skills/acorn`, `scripts/package-acorn-skill.py`, desktop skill Save contract, `.agents/skills/acorn-dev`, and the separate guidelines/Rust/sort skill inventory; the existing ABW, graph, design-system, browser-performance, desktop-terminal, and planning-skill plans. No OKF production component is copied. These are current local-source observations, not a rerun of the published OKF site or a fresh cross-platform acceptance session.

# Implemented foundation — 2026-12-11

PWB-01 through PWB-03 are complete. The durable evidence is code, rustdoc and tests, not this plan:

- **Placement correction:** the plan originally placed the parser in `acorn-lib::io`. That module only builds with the host `analysis` feature and `acorn-wasm` does not depend on `acorn-lib` (`crates/acorn-lib/src/lib.rs`, `crates/acorn-wasm/Cargo.toml`), so it could not serve the WASM adapter. Values, parser and projections therefore live in the allocation-gated `acorn_schema::planning` folder module (`values`, `types`, `document`, `frontmatter`, `phase`, `link`, `plan`, `portfolio`, `path`, `projection`; each under 500 lines), beside the crate's other pure codecs; [ARCHITECTURE.md](../../../ARCHITECTURE.md) records the boundary.
- **Values:** strict serde/JSON Schema types (`deny_unknown_fields`) for statuses, plan/Epic kind, phases (held directly on `Plan::phases`), links and resolved targets (including `LinkTarget::Epic`), edges (`Edges`), rankings, source modes and workspace-file input, without `Plan`/`Planning` name prefixes. `Difficulty`, `Impact` and `Priority` share one `Level` (`low`/`medium`/`high`) and add only their own values; `difficulty` keeps `easy`/`hard` aliases. Plan front matter is `agent::FrontMatter`, extended with optional typed plan fields, and is split with the shared `frontmatter_and_body`/`MimeType` path. Shared review follow-through (2026-12-11): diagnostics are `acorn_core::Diagnostic` (also replacing `CodecDiagnostic`), budgets are `acorn_core::time::Hours`, assets are `MimeType` values (new `Pikchr` variant), operating systems are the unified `acorn_schema::infrastructure::Platform` (re-exported by `acorn-lib`, MCP Bundle serde names unchanged), and buckets are the portable `acorn_schema::bucket` identity re-exported by `acorn-lib`. Authored tags stay unchanged; `Plan::platforms` is derived beside them.
- **Parser:** `Portfolio::new(&[WorkspaceFile])` is pure and deterministic regardless of input order. It normalizes BOM/CRLF, rejects traversal/absolute/drive paths, enforces 10,000-file/256 MiB portfolio and 2 MiB per-document bounds, recognizes only an exact `.wiki` component, classifies project-with-wiki/standalone-wiki/project-without-wiki per member, ignores fenced examples, accepts suffix phase IDs such as `PWB-10A`, legacy `Phase N`/numbered list phases, `Remaining`→`Budget`→`phase_budget_hours` estimates, folder plans with adjacent documents and PDF/Pikchr/image assets, and resolves links to plan, document, asset, project, external, unresolved or unsafe targets. Invalid metadata becomes located diagnostics rather than coerced values.
- **Projections:** Plan Network edges (`dependency`, `reference`, `phase-reference`, `epic-child`) never cross a wiki root; ranking preserves the root index `| Order | Plan |` table and appends unlisted plans by the documented fallback (phase urgency, priority, impact, title, path) with a `priority-fallback` warning when no table resolves; `PortfolioSummary::new` provides dashboard totals; `is_related`/`project_source` allow plan-to-research association only inside the `.wiki` parent's own project.
- **Fixtures:** `tests/fixtures/planning/` holds the synthetic minimized corpus (project-with-wiki, standalone, no-wiki, mixed and malformed buckets) recast from the OKF parser, phase, priority, time, link and integrity test concerns; its README maps each case.
- **Validation (2026-12-11, uncommitted tree on `aa52573e`):** `cargo nextest run --package acorn-schema planning` passed 34 tests, including a snapshot, input-order determinism and a parse of this repository's own `.wiki` (all 65 `type: Plan` entrypoints, including CRLF working-tree files, with no YAML errors); the full `acorn-schema` suite passed 682 tests; `acorn-schema` Clippy added no warnings; `acorn-schema` `core`/`alloc`/`wasm` and `acorn-wasm` checks passed for `wasm32-unknown-unknown`. OKF parity was reviewed by inspecting its current parser and tests at `541e59c`, not by executing them against the ACORN fixtures. After the Hunk review restructure the planning suite has 35 tests (Epic link targets, platform tags, `Validate` on `Plan`/`Phase`, viewable assets added; the snapshot was re-accepted after review).

# Workspace adapter and `.wiki` tree — 2026-12-11

PWB-04 and PWB-05 are complete. Durable evidence is code, rustdoc and tests:

- **Projection API:** `acorn_web::session::Workspace::planning()` recomputes a `Planning { portfolio, summary }` from the immutable workspace files on demand; nothing is persisted or editable. `planning_input(FileMode)` maps each file to a `WorkspaceFile`: repository buckets become a `Bucket` named by their workspace prefix (`bucket-N`) with a credential-free GitHub/GitLab/Git source identity, legacy single-source snapshots use the next prefix, and local files have no bucket. In `FileMode::Read` only `.wiki` Markdown within 2 MiB carries text; `FileMode::Metadata` copies none. `planning_sources()` classifies source modes without reading plan text, `planning_location()` maps a workspace path to its bucket-relative location, `planning_folder()` maps a source to its tree folder, and `related_plans()` delegates to the schema's same-parent `is_related`. The web app calls `acorn-schema` directly; there is no worker hop, so the "worker fallback" check does not apply.
- **WASM binding:** `acorn_wasm::planning::plan` and the `planPortfolio` export accept `{ files: PlanningWorkspaceFile[] }` (`deny_unknown_fields`), reject more than 10,000 files or 256 MiB of declared size before parsing, and return `{ portfolio, summary }` with TypeScript definitions.
- **Tree semantics:** loaded-tree folders named exactly `.wiki` render the new `planning` icon, a bordered **Planning wiki** text badge, an accent border and an explanatory title; lookalikes such as `.wiki-backup` do not. When any wiki is loaded, project folders carry a **Project with planning wiki**, **Standalone planning wiki** or **Project without planning wiki** badge and `data-source-mode`; the tree header lists wiki and mode counts, and each repository bucket lists its planning-wiki count. Forced-colors mode keeps badges and the border in `CanvasText`.
- **Assets:** `.pdf` and `.pikchr` files are accepted only beneath a `.wiki` directory, in the local picker/drop path (`effects.js`), both remote loaders (`remote.js`, including GitLab GraphQL binary batches) and Rust `valid_path`, which composes `WorkspacePath::from(path)` safety, format and planning-asset checks. PDFs are stored as verified `data:application/pdf;base64,` URLs (`%PDF-` header, canonical base64, 16 MiB file limit); Pikchr stays UTF-8 text. `SuppliedFile::stored_size` verifies raster and PDF data URLs through `MimeType::signature`, which now recognizes PDF. `MimeType::is_media` (images and PDFs) excludes them from editor content, text tools and tree selection until PWB-10 adds a viewer.
- **Validation:** `cargo nextest run --package acorn-web --package acorn-wasm` passed 220 tests; Clippy for both crates added no warnings; both passed `cargo check --target wasm32-unknown-unknown`; `remote.test.mjs` passed 36 tests (GitHub and GitLab `.wiki` asset acceptance and rejection); oxlint passed on the changed scripts. Browser check (2026-12-11, uncommitted tree on `7fd29f15`, `make web-build` release output, Playwright Chromium, dark theme): a local folder holding a project wiki, a standalone wiki and a no-wiki project loaded 6 files with the `.wiki-backup` PDF skipped; the header read "2 planning wikis · 1 project with planning wiki · 1 project without planning wiki · 1 standalone planning wiki"; Enter toggled folder disclosures; the `.wiki` folder showed the icon, badge and a 3px accent; the PDF leaf was disabled; no page errors. Forced-colors and 200% zoom renders were inspected. The full `parity-smoke.mjs` run stopped at an unrelated earlier step (line 257, Review diagnostics dialog `.diagnostic-location`), so its new `.wiki` step has not run there; light/USWDS/Retro themes, screen readers and remote GitHub/GitLab browser loads were not observed.

# Planning Search — 2026-12-13

`crates/acorn-web/src/planning/search.rs` adds the fourth **Search** tab (`ptab=search`). It matches with the shared `SearchField`/`SearchPattern` toggles (match case, regex, whole word) over titles, descriptions, entrypoint and document paths, repositories, tags and packages (deduplicated), headings, section lines, phase headings and bodies (each line is attributed to the phase that owns it, including fenced lines), adjacent document lines read from bounded `.wiki` Markdown, and asset paths. Filters (source, file extension, path substring) apply before limits. Results are frozen in authoritative queue order; within a plan the order is front matter in `Field` order, entrypoint lines, documents, then assets. Collection stops at 5,000 matches (`more`), 200 are drawn, queries over 256 characters are refused (`Problem::TooLong`), and invalid regexes are `Problem::Regex`. Snippets keep 48 characters of context around the first highlighted occurrence and are char-boundary safe. Deep links: phase matches go to `ptab=phases&pplan&pphase`, and every other match goes to `ptab=overview&pplan`. Plan identity keeps buckets apart. Documents with no readable text are reported as a warning. Query and filter state lives in the Planning page, not the URL. Validation (2026-12-13, uncommitted on `a7b0b742`): `cargo nextest run -p acorn-web` passed 207 tests, including 7 new search tests. `cargo clippy -p acorn-web --no-deps --all-targets` reported no warnings. rustfmt and stylelint were clean on the changed files. An in-app browser check on the `make web-dev` build covered the sample wiki (literal, regex, invalid regex, phase deep link and back with the query kept), 375px mobile, and Grid and light themes. No console errors appeared beyond one stale module load during a hot rebuild. That development run did not cover the release build, forced colors or screen readers.

The December 13 integration run at `0492bffc` plus working changes passed 207 web tests and 54 WASM adapter tests. A separate release Chromium check loaded the sample, verified the Overview counts and eight phase controls, opened Graph and followed a Search result to FNS-01. The query survived the return to Search. The 375-pixel forced-colors check found no horizontal overflow. The Pages suite passed. Broader parity stopped before Planning at the Checks drawer location action. Both cross-engine runs stopped at a duplicate load-status match. Retain those gaps and observed assistive-technology acceptance for PWB-14.

# Plan detail — 2026-12-13

`crates/acorn-web/src/planning/detail/` (`markdown`, `phase`, `panel` and `render` submodules) draws a plan or Epic inside the shared details drawer (`Detail::plan`, registered in `details.rs`). Selecting an Overview row, or opening a `ptab=overview&pplan=<id>` link, opens it; the route effect keeps the drawer open while its plan matches `pplan`. The old inline Overview summary card was removed. The drawer opens at 45% of the window with **Plan**, **Source** and **Related** tabs. Plan follows the OKF Plan Browser layout: **Jump to phases**, the description as a Summary callout, and one metadata card (kind, status, impact and difficulty badges, remaining hours, created and updated dates, package and tag chips, and the source). Source shows the selected document's Markdown in the read-only highlighted editor, filling the panel. Related lists child, dependency, reference and reverse relations as grouped plan links, then related research. Every plan title in Search, the Graph's Selected panel and Epic coordination opens the drawer over the current tab. Parse warnings and copyable agent commands (next phase and review, naming the bucket host, project and revision for repository plans) are collapsed. On Plan, the entrypoint or an adjacent document follows, with a row of phase links (ID, bordered in the status colour) under its phases heading that each focus that phase's heading. Each phase is a card whose header shows its title and status and whose body lists the parsed budget, remaining hours, write set, lock, prerequisites, validation, handoff and related phases before any remaining prose; then assets. OS tags such as `os:linux` show the platform logo and brand colour. The Phase Tracker card's plan button opens the same drawer without leaving the tab, and expanding a card keeps the window's scroll position.

- **Markdown:** `pulldown-cmark` 0.13 (already in the lockfile; added to `acorn-web` without default features, so no HTML writer) produces events that `markdown` turns into a typed `Node` tree. Front matter is skipped. Raw HTML becomes a muted literal text node, so no author markup reaches the DOM. Tables, task lists, strikethrough and code blocks render; headings get unique GitHub-style anchors (`goal`, `goal-1`). A **Show source** toggle shows the raw Markdown; a document over the planning limit reports that its text is not loaded.
- **Links:** `resolve` turns each destination into an `Href`. Entrypoint links reuse the parser's `LinkTarget`; adjacent documents resolve relative to their folder. Plans and Epics open in the drawer, adjacent documents replace the shown document, `#anchors` focus their heading and missing anchors stay text, assets focus their card, `http`/`https`/`mailto` open in a new tab with `noopener noreferrer`, files outside the wiki show their path, and other schemes, protocol-relative URLs, control characters and bucket escapes are inert text. In-drawer links are buttons, because router-handled `#` anchors closed the drawer.
- **Assets:** raster images and SVG display through `Workspace::image_file` as `img` data URLs; PDFs load inline only after **Show PDF**, with a Download link; Pikchr shows its source, clipped at 20,000 characters, because no in-browser renderer exists.
- **Drawer width:** the shared drawer now defaults to 60% of the window, as the OKF Plan Browser does, and can be dragged up to 90%.
- **Write set:** the phase also changed `planning/overview.rs` (row opening, deep-link effect, summary removal), `crates/acorn-web/Cargo.toml` and `Cargo.lock` (direct `pulldown-cmark`), and `assets/details.js` (width). `parity-smoke.mjs` was not changed.
- **Validation (2026-12-13, uncommitted on `02150d63`):** `cargo nextest run -p acorn-web` passed 220 tests, including 5 new plan-detail tests for link resolution and unsafe targets, HTML and front matter, tables, tasks and anchors, agent commands, and bucket file lookup. Clippy reported no warnings and `cargo fmt -p acorn-web --check` was clean. An in-app browser check on the `make web-dev` build at 1500×950 opened the drawer at 900px from a row click and from a deep link, followed an Epic child link and a phase link, toggled source, and returned focus to the row on Escape.
- **Acceptance (PWB-10, 2026-12-14, uncommitted on `02150d63`):** `parity-smoke.mjs` now opens a plan's drawer from an Overview row, loads `tests/fixtures/planning/project-with-wiki` while the browser context is offline, follows the Epic → Alpha → Beta plan links, returns focus to the opening row on Escape, reopens Beta from its `pplan` deep link, focuses BET-02 from its phase link, follows the `notes` document link, checks the Source tab text, draws the inline SVG, shows the Pikchr source, toggles Show/Hide PDF and downloads `brief.pdf`, and asserts the drawer has no horizontal overflow at 375px with emulated forced colors and at 200% CSS zoom. The script also removes `showDirectoryPicker` in its context so folder loads use the file-input fallback Playwright can drive, and expands the now-collapsed `_assets` tree folder. Only that Planning section was run, in an extracted harness against the `make web-build` release output (Chromium, dark theme), and it passed; no product defect was found. The full script still stops at line 211, before Planning, because the sample's `11 activities · 40 files` count no longer matches the working tree's sample bucket. Playwright's forced-colors emulation switches the media query but does not repaint system colours, so true high-contrast rendering, screen readers and other engines remain PWB-14 acceptance. `cargo nextest run -p acorn-web planning` passed 68 tests; Clippy and `cargo fmt -p acorn-web --check` were clean.

# Planning navigation

Search and detail views should reuse the existing `/planning` links. The `ptab` parameter selects Overview, Phase Tracker or Plan Network, `pplan` identifies the plan and `pphase` identifies a phase within it.

# Goal

Make ACORN Browser Workspace the single local-first web and Desktop home for research tools and `.wiki` planning portfolios. A user should be able to load a local project or GitHub/GitLab repository once, then inspect research activities and its planning portfolio through the same selected workspace, source provenance, credential, refresh, file-tree, storage, search, drawer, graph, theme, accessibility, and native host infrastructure, while preserving project boundaries: a plan portfolio is related only to RAD/research source content under the same parent project root adjacent to that `.wiki` directory.

The Planning capability appears directly below **Portfolio** in the Workspace navigation. It is a page with four tabs, with **Overview** first and selected by default:

1. **Overview** — Settings plus the ordered list of plans and Epics, without a metrics dashboard;
2. **Phase Tracker** — board or list views of remaining executable phases;
3. **Plan Network** — dependencies, phase references, child-plan links, references, and blocked paths;
4. **Search** — full-text and regex search across plans, phases, documents, tags, packages, and `.wiki` assets.

Rename the current singular **ACORN Skill** page to **Skills**, with **ACORN**, **Planning**, and **ACORN Dev** tabs. Preserve a compatibility route for existing `/skill` links while canonicalizing navigation and documentation to `/skills`.

Fold the useful OKF Plan Browser about material into ACORN's existing **About** page as one project overview. Do not create a second product identity, a separate OKF-branded shell, or a React island inside Dioxus.

# Product boundary

## In scope

- Read-only local and remote `.wiki` portfolio loading through ACORN's existing workspace and repository buckets.
- Three distinct source modes: one or more project folders with `.wiki` roots, a standalone `.wiki` folder/collection, and one or more project folders with no `.wiki` roots. A project-wiki mode may associate its plans only with RAD/source files beneath the same adjacent project parent; standalone planning and no-wiki research collections never gain inferred cross-project plan relationships.
- Multiple repositories in one ACORN workspace, with existing bucket provenance, branch/ref pinning, cancellation, retry, credential, and refresh behavior.
- Portable plan/frontmatter/phase/link models and strict, diagnostic parser behavior implemented in ACORN crates.
- Overview prioritized plan list, Phase Tracker, Plan Network, Search, and accessible plan/document detail surfaces.
- `.wiki` directories treated as a first-class workspace folder type, with a unique planning icon and distinct accent treatment in every file-tree presentation. Do not rely on color alone; expose a textual/accessible label such as “Planning wiki”.
- Markdown plan body rendering, internal plan and phase navigation, safe external links, adjacent Markdown documents, and bounded image/PDF/Pikchr assets.
- Browser and Desktop parity for read-only planning, local-folder selection, remote buckets, persistence, and plan detail.
- Copy-ready agent commands and links to the current Planning skill, without automatic plan mutation from the page.
- One Skills page containing the ACORN, Planning, and ACORN Dev bundles, version/catalog integrity, raw definition and archive download, and native Save support.
- A general per-skill packaging, evaluation, and release contract so future bundled skills follow the same path, with ACORN Dev owning the future skill-plus-ast-grep-rules model.
- A robust Waza development loop for all ACORN-owned skills: offline checks, deterministic graders, model-backed opt-in comparison, changed-skill CI, and scheduled full-suite verification.
- A unified About/project overview explaining ACORN, OKF planning inheritance, local-first behavior, source/repository capabilities, skills, AI disclosure, privacy, and release scope.

## Out of scope

- Porting OKF's React, Vite, Tailwind, Radix, Zustand, D3, React Router, or Tauri shell. ACORN keeps Dioxus, its themes, graph/view state, IndexedDB/workspace model, and native host boundary.
- Maintaining a parallel browser deployment or separate planning-only desktop package.
- Editing `.wiki` phases, frontmatter, indexes, or `progress.md` from the Planning page. Waza and agents perform reviewed changes; the browser remains a read-only evidence and navigation surface in the first release.
- Arbitrary local filesystem authority, arbitrary shell execution, or exposing an agent runtime merely because a plan is open.
- Automatic plan execution when a node, phase, or copy command is selected.
- A guarantee that every historical/nonconforming `.wiki` can be parsed perfectly. The parser reports bounded diagnostics and preserves source access.
- Live synchronization of a Git repository checkout or commit/push from the browser. ACORN refreshes an immutable remote snapshot; local edits require the user's normal Git workflow.
- A replacement for the existing research Graph. Plan Network is a second projection over planning values, sharing presentation/interaction primitives where that keeps behavior clear.
- Public publication or redirection of the existing OKF Plan Browser URL. Publication decisions and redirects require a separate owner-approved release action.

# Reuse strategy

The migration imports behavior, fixtures, and conformance examples—not the OKF implementation stack. The detailed reuse and gap inventory is in [capability-map.md](capability-map.md); the user-facing and security/product contract is in [product-contract.md](product-contract.md); and the all-skill Waza workflow is in [skill-evaluation.md](skill-evaluation.md).

ACORN capabilities to reuse:

- `Workspace` file/session storage, 10,000-file/256 MiB bounds, multi-bucket provenance, selected content, stale validation, and browser persistence;
- GitHub and GitLab repository loading, branch/tag/commit pinning, progress, cancellation, private-token session storage, bounded retry, diagnostics, and remote snapshot refresh;
- existing local file/folder selection, drag/drop, path validation, supported-file filtering, file-tree and drawer behavior;
- Dioxus route shell, tab semantics, filters, cards/tables, search primitives, details drawer, keyboard/focus conventions, responsive themes, and standalone Desktop behavior;
- existing SVG graph interaction, pan/zoom, node list, minimap, accessible fallback, and graph budget concepts;
- existing ACORN skill bundle integrity/download behavior and Desktop native Save contract; and
- current `.agents/skills/planning` source, which is already installed in the ACORN repository and contains the canonical planning instructions, references, and validator.

Capabilities ACORN must add or generalize:

- portable plan/phase/Epic/frontmatter/source-document values and diagnostics, including source mode and immediate-parent project identity;
- YAML frontmatter plus Markdown section/phase/link parsing in Rust;
- deterministic plan edge extraction and portfolio projections;
- Markdown rendering with safe internal/external link and bounded asset resolution;
- planning-specific asset ingestion for PDF and Pikchr beside existing PNG/JPEG/WebP/SVG files;
- `.wiki` root detection and special icon/accent semantics in all loaded-folder trees;
- a multi-skill bundle/catalog and native save API in place of the singular ACORN-only pipeline; and
- Waza configuration, eval discovery, grader infrastructure, local/CI targets, and release evidence for all ACORN-owned skills.

# Architecture

1. **Portable values — `acorn_schema::planning`:** strict or diagnostic-tolerant plan metadata, phase status, package/tag values, source locations, plan links, and portfolio summaries. Public values use documented serde behavior; parser diagnostics do not silently coerce invalid statuses into valid ones.
2. **Parsing and projections — `acorn_schema::planning::{parser, projection}`:** frontmatter/Markdown parsing, index-order extraction, phase/dependency/reference extraction, adjacent document association, asset path resolution, plan/Epic classification, time estimate, search text, integrity warnings, and generic planning graph values. Parsing is pure over supplied text/paths and portable to WASM.
3. **WASM boundary — `acorn-wasm`:** bounded portfolio parsing/projection operations consume serialized workspace file descriptors and return owned planning values. The browser does not reimplement parsing in JavaScript.
4. **Browser state — `acorn-web`:** detect `.wiki` roots in existing buckets, derive Planning state from immutable files, persist only workspace source bytes/existing user preferences, and retain UI selection/filter state separately.
5. **Native boundary — `acorn-desktop`:** provide no new authority for plan viewing. Reuse existing selected folders and Save dialogs; generalize skill archive save to identify a selected, bundled skill.
6. **Skill tooling — repository scripts/CI:** package every declared ACORN-owned skill with deterministic bytes, hashes, provenance, and a catalog; run Waza without creating a runtime product dependency.

# Important decisions

- **Page terminology:** use **Overview** for the plan list and **Plan Network** for the graph. “Priorities” is not a separate tab, and “Dependency Graph” is narrower and misleading because the graph also contains references, Epic-child links, and cross-phase edges.
- **Priority authority:** when `.wiki/index.md` provides an ordered plan list, preserve that order as the primary queue. If unavailable or malformed, use a stable metadata fallback and display the corresponding warning rather than inventing hidden priority.
- **Graph semantics:** plan Network edges distinguish `dependency`, `reference`, `phase-reference`, and `epic-child`. The UI can filter each type and computes connected/blocked paths without mutating source files.
- **Read-only MVP:** plan/phase “execute” actions copy an agent command or open source; they do not change status, create commits, or invoke Waza from the product UI.
- **Special `.wiki` folders:** any path component exactly equal to `.wiki` is a planning root marker. It receives a distinct planning icon, accent text/badge, and accessible “Planning wiki” name in loaded trees and source pickers. This behavior is semantic, not merely a dark/color variant, and must remain visible in forced-colors/high-contrast modes.
- **Markdown safety:** render a supported CommonMark/GFM subset into typed Dioxus nodes; reject raw HTML, scripts, remote object frames, unsafe schemes, and traversal. Open external links safely. Link source documents and local assets through a relative-path resolver.
- **Assets:** image types already supported by the workspace remain in the initial asset path. PDF/Pikchr viewer support is explicitly added only for loaded `.wiki` assets with bounded size/count; no arbitrary executable or office attachment support is implied.
- **Remote loading:** existing ACORN GitHub/GitLab behavior remains authoritative. Do not import OKF's independent repository fetch, credential, CORS-proxy, archive parser, or Tauri request path into ACORN.
- **Project affinity:** the `.wiki` root's immediate parent is its project boundary. Plans in `project/.wiki/` may relate to research/source files only under `project/`; never infer a link to another loaded project or bucket merely because the plan title, package, path fragment or repository workspace is similar.
- **Source modes:** classify loaded roots as project collections with adjacent `.wiki`, standalone `.wiki` collections, or project collections with no `.wiki`. Keep the modes separate in source identity, filters and UI labels even when they coexist in one workspace. A standalone `.wiki` can render its own portfolio but has no RAD association. A no-wiki project collection renders research content but no Planning portfolio.
- **Multi-repository identity:** a plan ID includes the workspace bucket/repository identity, project root identity and normalized `.wiki` path. Display titles are not identifiers.
- **Skills source:** ACORN, Planning, and ACORN Dev remain separate canonical skill folders. ACORN's packaging script becomes a catalog packager; Planning stays in `.agents/skills/planning`, and the ACORN-specific development recipes plus consolidated code/Rust guidance stay in `.agents/skills/acorn-dev` to avoid generated source copies or competing instructions.
- **Skill plus rules:** the future deterministic code-enforcement layer belongs beside `acorn-dev` as AST rules, not as a fourth skill. PWB-10A defines the boundary, metadata, routing and test contract; ast-grep rules are introduced in a later bounded implementation phase when the rule catalog and supported language/runtime are frozen. Natural-language guidance remains for judgment; rules handle only repeatable structural cases such as prohibited syntax and deterministic API patterns.
- **Waza:** Waza is a development and CI tool, not a browser/Desktop runtime dependency. Model-backed evaluation remains opt-in; offline checks and deterministic grader tests are required gates.
- **OKF lineage:** About identifies the migrated planning behavior and source lineage, but ACORN remains the single project/product overview and release identity.

# Acceptance criteria

- A workspace loaded from a local folder or GitHub/GitLab URL recognizes every exact `.wiki` path as a special planning folder in the loaded tree, with a unique icon, distinct non-color-only label/accent, and an accessible name.
- With no planning roots loaded, every Planning tab's empty state points to Home. Home's **Try Sample Data** is the only sample loader: it replaces the workspace with the fictional research bucket, the bucket-root `.wiki` whose plans link to neighbouring sample projects (project with planning wiki), and `okf-sample-planning/.wiki` (standalone). All sample content is offline, bundled and synthetic.
- Plans from `project/.wiki` are associated only with RAD/research files below that same `project/` parent. A plan in one loaded project never auto-associates with a RAD file in another project, and loading a standalone `.wiki` or multiple folders without `.wiki` never fabricates a project-plan relationship.
- The UI distinguishes project-with-wiki, standalone-wiki, and no-wiki project-collection modes, including mixed workspaces containing more than one mode.
- A user can navigate from Portfolio to Planning, land on the leftmost Overview tab, select Overview/Phase Tracker/Plan Network/Search, and deep-link tab/plan/phase state without losing the existing research workspace.
- `.wiki/index.md`, folder-plan `index.md` entrypoints, adjacent Markdown, frontmatter, phases, links, tags, OS labels, packages, and assets produce stable, deterministic projections.
- Overview shows loaded source modes, portfolio warnings, Settings and the ranked plan list. It has no metrics tiles or distribution charts and no separate sample loader.
- The Overview list defaults to the root portfolio's explicit queue; the familiar ACORN sort/filter/view/reset controls live in **Settings**. Alternate sorting never reassigns the persistent visual identity of the authoritative top three plans, and filters do not promote replacement top-priority plans.
- When the explicit queue is unavailable, the documented stable fallback and warning are shown.
- Phase Tracker exposes planned, ready, in-progress, and blocked phases plus Epic coordination records; no completed phases are fabricated or retained from source order. Board columns collapse and expand; phase headers read priority flag, impact, then phase ID; with more than one wiki root, phase IDs carry a per-wiki colour with a legend.
- Plan Network exposes dependency/reference/Epic/phase edges, filters, keyboard node navigation, blocked-path emphasis, zoom/pan, reset, empty/error states, and a meaningful accessible text/list fallback.
- Search covers titles, descriptions, headings, phase bodies/titles, tags, packages, repositories, adjacent documents, and asset paths; case, regex errors, no-result, and large-result states are testable.
- Plan details resolve internal links, phase anchors, adjacent documents, Markdown code, images, PDF, and Pikchr safely; unsupported or missing links remain visible diagnostics rather than broken arbitrary navigation.
- Existing research Portfolio, Review, Graph, repository refresh, bucket persistence, and validation behavior remains unchanged.
- Skills navigation is named **Skills**, contains **ACORN**, **Planning**, and **ACORN Dev** tabs, and supports raw-definition and archive download with matching catalog/manifests/checksums; ACORN Dev additionally exposes its rule-manifest/version contract. `/skill` remains compatible during migration.
- ACORN Dev consolidates the applicable ACORN, `guidelines`, Rust best-practice/review, sorting, and ACORN-specific implementation guidance without contradictory duplicate rules; deterministic candidates are traceable to planned ast-grep rule IDs while judgment-heavy guidance remains prose.
- ACORN, Planning, and ACORN Dev package bytes are deterministic, bounded, link-complete, secret-free, and validated at build/release time.
- `waza` can check every declared skill, run deterministic/mock graders offline, run a selected model-backed eval suite on request, and compare baseline versus skill-assisted results without storing credentials.
- About presents one ACORN project overview: ACORN research tooling, planning portfolio capability, OKF planning lineage, local-first/privacy, supported local/remote sources, bundled skills, current release channels, and AI-use disclosure.
- Browser, desktop, keyboard, screen-reader, forced-colors, zoom, responsive, reduced-motion, no-JavaScript-fallback-where-applicable, offline local-data, and published bundle acceptance are recorded without treating static Dioxus/fixture evidence as native acceptance.
- Final `make lint`, focused/full tests, WASM checks, skill validation, Waza offline checks, help/docs consistency where applicable, generated-asset drift checks, planning-wiki validation, and `git diff --check` pass on a stable serialized worktree.

# Dependencies and coordination

- The [ACORN browser/Desktop umbrella](../acorn-browser-workspace/index.md) supplies the selected-workspace, routing, theme, repository, persistence, native Save, and final acceptance boundaries. Its broad acceptance is not a prerequisite for the source/parser/model phases.
- [Browser performance](../../refactors/browser-performance.md) owns current WASM/DOM performance evidence. Planning must use bounded, off-thread, lazy, and stable projection paths rather than duplicating that work.
- The existing [Research Graph](../browser-research-graph.md) and ACORN graph components supply presentation interaction patterns, not a schema or functional dependency on RAD nodes.
- [Workspace design system publication](../../refactors/published-workspace-design-system.md) consumes the finished Planning components. Planning uses existing ACORN tokens/components and does not wait for the public package.
- [Desktop Terminal](../desktop-terminal.md) remains separate. Planning copy commands must not depend on Terminal; if a future reviewed handoff is added, it requires explicit Terminal coordination.
- [SARIF check output](../../../docs/src/cli-reference/commands/check.md#sarif-output) is unrelated to planning portfolios. No analyzer result format is used to represent `.wiki` plans.
- The nearest schema, WASM, library, CLI/build, web UI, and desktop native phases have separate locks. No phase starts while its exact shared file is owned by another implementation.

# Validation strategy

- Start with fixtures copied or minimized from the OKF test/e2e corpus, then recast expected values through Rust types rather than retaining TypeScript helpers. Select or derive a bounded synthetic subset for the Home sample and verify that no private/real `.wiki` content enters it.
- Cover malformed YAML, unknown fields, malformed phase sections, mixed new/legacy phase syntax, coordination Epics, adjacent documents, `os:<name>` labels, Unicode headings, duplicate phase IDs, unresolved/ambiguous links, relative traversal, symlink-like paths, missing assets, and huge response/file limits.
- Prove deterministic projections: parsing the same bytes yields the same plan/edge/search/priority arrays and hashes.
- Pin one representative multi-repository `.wiki` fixture with a local root and simulated GitHub/GitLab snapshots.
- Unit-test pure Rust models/parsers/projections before UI integration; integration-test WASM and Dioxus components; smoke-test browser and Desktop route behavior.
- Use ACORN's existing browser smoke scripts and acceptance matrix style for file-tree `.wiki` visuals, keyboard tab semantics, drawer focus, graph interaction, responsive layout, and native skill Save.
- Run Waza's credential-free harness on every skill change and use opt-in model-backed trials only for a named skill and prompt set. Store summary results, not provider credentials or sensitive prompts.
- Validate generated skill bundles and manifests after every clean build; never trust a page-side checksum if the build script and source inventory disagree.
- The migration's final static-published artifact evidence cannot replace packaged Desktop evidence.

# Execution phases

## PWB-10A — Consolidate ACORN development guidance and define the future rule boundary

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: current ACORN skill inventory and always-on instruction review
- Exact write set: `.agents/skills/acorn-dev/`, `.agents/skills/guidelines/`, `.agents/skills/rust-best-practices/`, `.agents/skills/rust-review/`, `.agents/skills/sort/`, `AGENTS.md`, `.github/copilot-instructions.md` if present, focused skill-contract tests/docs
- Primary integration lock: ACORN development skill contract
- Outcome: Make `acorn-dev` the canonical code-oriented ACORN skill. Consolidate the applicable no-unsafe/no-`?`/no-early-return, deterministic ordering, functional/surgical-change, Rust idiom/API/error/test rules, review criteria, ACORN recipe routing, code-location guidance, feature/host portability and trust-boundary conventions. Remove contradictory duplicate instructions by turning older skills into thin redirects or explicitly scoped compatibility references, and update AGENTS activation/routing. Add the two design rules AGENTS.md does not yet state (prefer a trait or `impl` method over a free `fn` that operates on a local type; avoid thin wrapper functions), with their exceptions. Define a versioned mapping from each deterministic guidance rule, including every PWB-10B rule (no `?`, no early return, one-line `if` conditions, match arms and guards, `Err` arm last, prefer impl method, no wrapper fn), to a proposed ast-grep rule ID, severity, language, replacement/fix safety and focused fixture; natural-language judgment remains in the skill. Do not add an unqualified ast-grep dependency or claim rules run before their later implementation is accepted.
- Focused validation: Skill discovery/activation matrix, link completeness, missing/duplicate/conflicting rule audit, representative schema/CLI/analyzer/export/fix tasks, code-review routing, no lost ACORN-specific rule, and Waza/packager dry-run readiness for the consolidated folder
- Handoff: Freeze the canonical `acorn-dev` text and rule metadata contract, record any superseded skills, and make the Skills catalog and ast-grep implementation consume one authoritative development contract.

## PWB-10B — Implement the first ACORN Dev ast-grep rule set

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-10A accepted rule metadata; one pinned ast-grep runtime and its license/security posture
- Exact write set: `.agents/skills/acorn-dev/sgconfig.yml` (new), `.agents/skills/acorn-dev/rules/` (new), `.agents/skills/acorn-dev/tests/` (new), `tests/fixtures/acorn-dev-rules/` (new), `Makefile`, `.github/workflows/skills.yml`, `.agents/skills/acorn-dev/SKILL.md`
- Primary integration lock: deterministic ACORN code rules
- Outcome: Implement the first bounded Rust ast-grep rules for stable structural ACORN constraints: `unsafe`, bare `unwrap` outside tests, selected deterministic fixture/module/output patterns, and the six control-flow and shape rules below. AST rules cannot infer authorship or intent, so existing code is covered by an explicit legacy baseline or changed-lines mode, never by an implied claim. Each rule links to its ACORN Dev source rule ID, severity and rationale, declares supported language/version, and includes positive, negative, ambiguity, multiline and, where offered, safe-autofix cases. Package the rule set beside the skill without presenting it as another skill tab. Tested draft YAML, a fixture and the measured repository baseline for the six rules are in [ast-grep-rules.md](ast-grep-rules.md); start from those files.
  - **`no-question-mark`**: flag every `try_expression` (`?`) outside tests. Error on new or changed lines against the legacy baseline; no autofix, because the replacement depends on how each error is handled.
  - **`no-early-return`**: flag `return` expressions in functions and closures that are not the body's tail expression, including returns inside `if`, `match`, loops and `let … else`. Error on new or changed lines against the baseline; no autofix.
  - **`one-line-conditions`**: flag any of these that spans more than one line: an `if` condition (including `if let` chains and `else if`), a `while` condition, a `match` scrutinee, a match arm's pattern, a match arm's guard condition (`if …` after the pattern), or a match arm whose pattern, guard, `=>` and non-block expression body do not share one line. A block-bodied arm (`=> { … }`) is allowed, as the draft also allows `match`, `if`, loop, `unsafe` and `async` bodies, when its opening line stays on the arm's line. Fix by naming an intermediate value or moving the work into a block or method, so the line fits rustfmt's `max_width = 150` and `cargo fmt` never re-wraps it. Warning; no autofix.
  - **`err-arm-last`**: flag a `match` where an `Err(…)` arm is followed by a non-`Err` arm. Several `Err` arms keep their relative order, so error precedence is unchanged. Warning; no autofix, because moving arms past a wildcard or guarded arm can change which arm matches.
  - **`prefer-impl-method`**: report a free, non-test `fn` whose first parameter (`T`, `&T` or `&mut T`) names a struct or enum declared in the same file, as a candidate method or trait impl. Exclude trait-required free functions, `#[component]`, `#[wasm_bindgen]`, `#[tauri::command]`, `main` and test functions. Hint and report-only: it cannot see types declared in other files, and whether an inherent method or a trait fits is the skill's judgment.
  - **`no-wrapper-fn`**: report a non-test `fn` whose body is a single call or method call, optionally followed by `.into()`, and no other statement, as a likely wrapper. Exclude trait impls, attribute-marked boundary functions (`#[component]`, `#[wasm_bindgen]`, `#[tauri::command]`), public items documented as a stable re-export, and `const fn` constructors. Hint and report-only; whether the wrapper names a meaningful boundary stays in the prose.
- Focused validation: Run the pinned ast-grep parser/rule test runner on focused fixtures; verify no-crash/timeout, false-positive/false-negative examples (for the six rules above, at least a nested-closure return, a multiline `if let` chain, a wrapped guard, a rustfmt-wrapped arm body beside an allowed block arm, an `Err` arm before `_`, a same-file and cross-file first-parameter type, and an attribute-excluded wrapper), idempotent autofix where offered, rule-skill ID linkage, an accepted full-repository or explicit legacy baseline with per-rule finding counts for enabled rules, and no silent coverage claim for prose-only, report-only or changed-lines constraints
- Handoff: Record enabled, report-only and deferred rules, measured repository findings per rule, tool/version/checksum, and the exact command consumed by package, CI and Waza tooling.

## PWB-11 — Generalize the deterministic skill bundle catalog

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-10A canonical ACORN Dev skill; PWB-10B accepted deterministic rule set
- Exact write set: `scripts/package-acorn-skill.py` and/or `scripts/package-skills.py` (one frozen compatibility path), `crates/acorn-web/build.rs`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/release/manifest.rs`, associated manifest tests, targeted release contract/docs
- Primary integration lock: skill bundle catalog and release identity
- Outcome: Package ACORN from its current source, Planning from `.agents/skills/planning`, and ACORN Dev from `.agents/skills/acorn-dev` into one deterministic catalog with per-skill raw definitions, archives, file hashes, source revisions, compatibility and manifests. Preserve the existing `acorn-skill.zip` artifact and singular ACORN release hash through an explicit compatibility alias. No UI or native dialog change belongs in this phase.
- Focused validation: Deterministic clean/dirty builds, missing/extra/duplicate skill, symlink and invalid path, broken Markdown reference, stale staging, archive/catalog mismatch, release hash/manifest update, and no copied Planning source
- Handoff: Freeze the catalog schema and compatibility behavior for browser/Desktop consumers and make each declared skill selectable without adding product runtime dependencies.

## PWB-12 — Add the Skills page and native multi-skill Save

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-11 catalog
- Exact write set: `crates/acorn-web/src/skill.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-web/src/tests/` focused files, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`
- Primary integration lock: shared Skills page and native archive Save
- Outcome: Rename navigation/page to **Skills**, add **ACORN**, **Planning**, and **ACORN Dev** tabs, preserve `/skill` as a compatibility route, load the PWB-11 catalog, expose per-skill raw/archive/download/integrity details, and generalize Desktop Save to an explicit bundled-skill ID after verifying the selected archive and catalog hash.
- Focused validation: All three tabs, app/skill revision and file-hash mismatch states, raw/archive download, native Save/cancel/failure, old route, keyboard tab semantics, responsive layout, and current ACORN compatibility artifact
- Handoff: Record stable route and catalog API behavior; make Skills a consumer of the frozen package contract.

## PWB-13 — Establish Waza iteration for every ACORN-owned skill

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-11 catalog declaration; frozen [evaluation contract](skill-evaluation.md)
- Exact write set: `.waza.yaml` (new), `evals/skills/` (new), `Makefile`, `.github/workflows/skills.yml` (new), `CONTRIBUTING.md`, `crates/acorn-web/README.md`, selected skill folders and their new eval specs/tests only
- Primary integration lock: skill evaluation and CI
- Outcome: Discover a declared skill/eval matrix from repository data; port Planning's current Waza tasks/graders and add ACORN plus ACORN Dev coverage, including cases for consolidated Rust/ACORN guidance and deterministic-rule candidates; provide pinned `waza` offline check/spec/preflight, mock wiring, grader unit tests, changed-skill, full scheduled, interactive `skills-dev SKILL=…`, and opt-in baseline-vs-skill model-backed targets. Results preserve pass/fail, model/run metadata, task version and artifact receipts without credentials.
- Focused validation: `waza check`, `waza spec verify`, `waza preflight`, grader unit tests, mock runs, changed-skill selection, path/token secret scan, Planning, ACORN, and ACORN Dev offline suites, ast-grep rule-candidate fixtures, CI command dry run, documented opt-in model command; no model call is required for completion
- Handoff: Record the supported Waza version, task/grader conventions, result location, and minimum evidence. Publish a clear loop for human/agent iteration on any declared skill.

## PWB-14 — Publish one About overview and accept the migration

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-10A through PWB-13, with the implemented Plan Network; ABW browser/native acceptance availability for observed rows
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `README.md`, `ARCHITECTURE.md`, `docs/src/` focused workspace/skill pages, `crates/acorn-web/design-system/components.json`, `.wiki/features/planning-workspace/`, `.wiki/features/index.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: planning workspace release gate
- Outcome: Fold OKF planning-browser capability, source lineage, local-first model, supported GitHub/GitLab/local sources, Planning page, Skills tabs, Waza workflow, privacy, release limits, and AI disclosure into one ACORN About/project overview. Update architecture and acceptance records, run serialized gates and representative local/browser/Desktop/package sessions, verify the current public ACORN site/package build where authorized, and retire this plan only after durable docs/tests/release evidence replace it.
- Focused validation: Overview/Phase Tracker/Plan Network/Search/local and remote multi-bucket/browser/Desktop flows; Home sample with project and standalone wikis, Settings controls, top-three emphasis, `.wiki` folder icon/accent/accessibility; ACORN/Planning/ACORN Dev Skills downloads/native Save; ast-grep rule suite and skill-rule linkage; Waza offline suite; generated skill drift; `make lint`; `make test`; `make check-wasm`; `git diff --check`; planning validator; current documentation build/link and skill packaging checks
- Handoff: Record all accepted, unsupported, and deferred rows. Delete completed plan phases and retire all wiki references after the code, tests, catalog, About page, architecture, and acceptance evidence are durable.

## PWB-16 — Review and refactor the Planning Rust modules

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-10A through PWB-14, so the review covers the finished Planning page; starts only after no other phase is editing `crates/acorn-web/src/planning/`
- Exact write set: `crates/acorn-web/src/planning/` (`mod.rs`, `overview.rs`, `phases.rs`, `network.rs`, `sample.rs` and any module earlier phases add), `crates/acorn-web/src/tests/planning.rs`, `ARCHITECTURE.md` only if module boundaries change
- Primary integration lock: Planning web modules
- Outcome: Review every Planning Rust module against `AGENTS.md`, the guidelines, sort and rust-review skills: no `?` or early returns in new code, one-line conditions, sorted declarations, complete `///` docs, and typed values instead of string state, as `TabType` now does for the tab names. Refactor duplicated `Route::Planning` construction, string-typed selections, oversized `rsx!` bodies and modules whose size hides their structure, without changing routes, `ptab`/`pplan`/`pphase` values, saved tab settings, rendered markup contracts or behavior.
- Focused validation: `cargo nextest run --package acorn-web planning`; `cargo clippy -p acorn-web --all-targets --no-deps`; rustfmt on changed files; the Planning sections of `scripts/parity-smoke.mjs` and the Plan Network checks in `scripts/graph-smoke.mjs` pass unchanged.
- Handoff: Record any deliberate remaining exception in the owning module's docs and leave the Planning modules ready for this plan's retirement.
