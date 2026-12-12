---
okf_version: "0.1"
type: Plan
title: Integrate planning portfolios into the ACORN Browser Workspace
description: Migrate the useful OKF Plan Browser capability into ACORN web/Desktop as a native Planning page, a multi-skill catalog, and a Waza-backed skill development workflow.
created: "2026-12-10"
updated: "2026-12-11"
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

- **Placement correction:** the plan originally placed the parser in `acorn-lib::io`. That module only builds with the host `analysis` feature and `acorn-wasm` does not depend on `acorn-lib` (`crates/acorn-lib/src/lib.rs`, `crates/acorn-wasm/Cargo.toml`), so it could not serve PWB-04. Values, parser and projections therefore live in the allocation-gated `acorn_schema::planning` folder module (`values`, `types`, `document`, `frontmatter`, `phase`, `link`, `plan`, `portfolio`, `path`, `projection`; each under 500 lines), beside the crate's other pure codecs; [ARCHITECTURE.md](../../../ARCHITECTURE.md) records the boundary.
- **Values:** strict serde/JSON Schema types (`deny_unknown_fields`) for statuses, plan/Epic kind, phases (held directly on `Plan::phases`), links and resolved targets (including `LinkTarget::Epic`), edges (`Edges`), rankings, source modes and workspace-file input, without `Plan`/`Planning` name prefixes. `Difficulty`, `Impact` and `Priority` share one `Level` (`low`/`medium`/`high`) and add only their own values; `difficulty` keeps `easy`/`hard` aliases. Plan front matter is `agent::FrontMatter`, extended with optional typed plan fields, and is split with the shared `frontmatter_and_body`/`MimeType` path. Shared review follow-through (2026-12-11): diagnostics are `acorn_core::Diagnostic` (also replacing `CodecDiagnostic`), budgets are `acorn_core::time::Hours`, assets are `MimeType` values (new `Pikchr` variant), operating systems are the unified `acorn_schema::infrastructure::Platform` (re-exported by `acorn-lib`, MCP Bundle serde names unchanged), and buckets are the portable `acorn_schema::bucket` identity re-exported by `acorn-lib`. Authored tags stay unchanged; `Plan::platforms` is derived beside them.
- **Parser:** `Portfolio::new(&[WorkspaceFile])` is pure and deterministic regardless of input order. It normalizes BOM/CRLF, rejects traversal/absolute/drive paths, enforces 10,000-file/256 MiB portfolio and 2 MiB per-document bounds, recognizes only an exact `.wiki` component, classifies project-with-wiki/standalone-wiki/project-without-wiki per member, ignores fenced examples, accepts suffix phase IDs such as `PWB-10A`, legacy `Phase N`/numbered list phases, `Remaining`→`Budget`→`phase_budget_hours` estimates, folder plans with adjacent documents and PDF/Pikchr/image assets, and resolves links to plan, document, asset, project, external, unresolved or unsafe targets. Invalid metadata becomes located diagnostics rather than coerced values.
- **Projections:** Plan Network edges (`dependency`, `reference`, `phase-reference`, `epic-child`) never cross a wiki root; ranking preserves the root index `| Order | Plan |` table and appends unlisted plans by the documented fallback (phase urgency, priority, impact, title, path) with a `priority-fallback` warning when no table resolves; `PortfolioSummary::new` provides dashboard totals; `is_related`/`project_source` allow plan-to-research association only inside the `.wiki` parent's own project.
- **Fixtures:** `tests/fixtures/planning/` holds the synthetic minimized corpus (project-with-wiki, standalone, no-wiki, mixed and malformed buckets) recast from the OKF parser, phase, priority, time, link and integrity test concerns; its README maps each case.
- **Validation (2026-12-11, uncommitted tree on `aa52573e`):** `cargo nextest run --package acorn-schema planning` passed 34 tests, including a snapshot, input-order determinism and a parse of this repository's own `.wiki` (all 65 `type: Plan` entrypoints, including CRLF working-tree files, with no YAML errors); the full `acorn-schema` suite passed 682 tests; `acorn-schema` Clippy added no warnings; `acorn-schema` `core`/`alloc`/`wasm` and `acorn-wasm` checks passed for `wasm32-unknown-unknown`. OKF parity was reviewed by inspecting its current parser and tests at `541e59c`, not by executing them against the ACORN fixtures. After the Hunk review restructure the planning suite has 35 tests (Epic link targets, platform tags, `Validate` on `Plan`/`Phase`, viewable assets added; the snapshot was re-accepted after review).

# Goal

Make ACORN Browser Workspace the single local-first web and Desktop home for research tools and `.wiki` planning portfolios. A user should be able to load a local project or GitHub/GitLab repository once, then inspect research activities and its planning portfolio through the same selected workspace, source provenance, credential, refresh, file-tree, storage, search, drawer, graph, theme, accessibility, and native host infrastructure, while preserving project boundaries: a plan portfolio is related only to RAD/research source content under the same parent project root adjacent to that `.wiki` directory.

The Planning capability appears directly below **Portfolio** in the Workspace navigation. It is a page with four tabs, with **Overview** first and selected by default:

1. **Overview** — portfolio dashboard metrics plus the ordered list of plans and Epics;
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
- Overview dashboard and prioritized plan list, Phase Tracker, Plan Network, Search, and accessible plan/document detail surfaces.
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

- **Page terminology:** use **Overview** for the dashboard and plan list and **Plan Network** for the graph. “Priorities” is not a separate tab, and “Dependency Graph” is narrower and misleading because the graph also contains references, Epic-child links, and cross-phase edges.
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
- With no planning roots loaded, Overview offers a clearly labeled sample-data action; the synthetic OKF planning fixture is marked as sample data, is offline/bundled, has an explicit remove/reset path, and cannot silently replace an existing research or project wiki workspace.
- Plans from `project/.wiki` are associated only with RAD/research files below that same `project/` parent. A plan in one loaded project never auto-associates with a RAD file in another project, and loading a standalone `.wiki` or multiple folders without `.wiki` never fabricates a project-plan relationship.
- The UI distinguishes project-with-wiki, standalone-wiki, and no-wiki project-collection modes, including mixed workspaces containing more than one mode.
- A user can navigate from Portfolio to Planning, land on the leftmost Overview tab, select Overview/Phase Tracker/Plan Network/Search, and deep-link tab/plan/phase state without losing the existing research workspace.
- `.wiki/index.md`, folder-plan `index.md` entrypoints, adjacent Markdown, frontmatter, phases, links, tags, OS labels, packages, and assets produce stable, deterministic projections.
- Overview visualizes phase-status counts, plan/Epic and status distributions, ready/in-progress/blocked/waiting work, impact/difficulty, source coverage, warnings, and estimated effort with equivalent accessible text. When no planning roots are loaded, its empty state offers a prominent **Load sample OKF planning wiki data** button that loads only an explicitly bundled, synthetic planning fixture and never changes the persisted research workspace without consent.
- The Overview list defaults to the root portfolio's explicit queue; the familiar ACORN sort/filter/view/reset controls live in **Settings**. Alternate sorting never reassigns the persistent visual identity of the authoritative top three plans, and filters do not promote replacement top-priority plans.
- When the explicit queue is unavailable, the documented stable fallback and warning are shown.
- Phase Tracker exposes planned, ready, in-progress, waiting-on-validation, and blocked phases plus Epic coordination records; no completed phases are fabricated or retained from source order.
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

- Start with fixtures copied or minimized from the OKF test/e2e corpus, then recast expected values through Rust types rather than retaining TypeScript helpers. Select or derive a bounded synthetic subset as the bundled empty-Overview sample and verify that no private/real `.wiki` content enters it.
- Cover malformed YAML, unknown fields, malformed phase sections, mixed new/legacy phase syntax, coordination Epics, adjacent documents, `os:<name>` labels, Unicode headings, duplicate phase IDs, unresolved/ambiguous links, relative traversal, symlink-like paths, missing assets, and huge response/file limits.
- Prove deterministic projections: parsing the same bytes yields the same plan/edge/search/priority arrays and hashes.
- Pin one representative multi-repository `.wiki` fixture with a local root and simulated GitHub/GitLab snapshots.
- Unit-test pure Rust models/parsers/projections before UI integration; integration-test WASM and Dioxus components; smoke-test browser and Desktop route behavior.
- Use ACORN's existing browser smoke scripts and acceptance matrix style for file-tree `.wiki` visuals, keyboard tab semantics, drawer focus, graph interaction, responsive layout, and native skill Save.
- Run Waza's credential-free harness on every skill change and use opt-in model-backed trials only for a named skill and prompt set. Store summary results, not provider credentials or sensitive prompts.
- Validate generated skill bundles and manifests after every clean build; never trust a page-side checksum if the build script and source inventory disagree.
- The migration's final static-published artifact evidence cannot replace packaged Desktop evidence.

# Execution phases

## PWB-04 — Expose bounded planning operations to the workspace runtime

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; consumes the implemented `acorn_schema::planning` parser and projections
- Exact write set: `crates/acorn-wasm/src/` planning leaf (new), `crates/acorn-wasm/src/lib.rs`, `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/tests/workspace.rs`, `crates/acorn-web/src/tests/planning.rs` (new)
- Primary integration lock: acorn-wasm public bindings
- Outcome: Add a bounded serialized planning request/result adapter over `acorn_schema::planning::Portfolio::new` and workspace projection for multiple buckets. Preserve `.wiki` root, immediate parent project, source mode and source identity; associate plan paths with bucket provenance and only same-parent RAD/source files; cap project/file/asset/search work; and recompute deterministically from existing immutable workspace files rather than storing a second editable portfolio copy.
- Focused validation: WASM request/response round trips, multi-bucket identity, same-parent association and negative cross-project/no-wiki/standalone cases, worker fallback if applicable, empty/unreadable/malformed source, 10,000-file/256 MiB bound behavior, `cargo test -p acorn-web`, and `cargo check -p acorn-wasm --target wasm32-unknown-unknown`
- Handoff: Record the stable browser projection API and make route/file-tree/UI phases independent of parser internals.

## PWB-05 — Classify `.wiki` source modes and project-local associations

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-04; existing repository loader and file-tree behavior
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/workspace.rs`, `crates/acorn-web/assets/remote.test.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`
- Primary integration lock: workspace file-tree and source loading
- Outcome: Detect exact `.wiki` path components in local and remote sources; classify each loaded member as project with wiki, standalone wiki, or project without wiki; retain the `.wiki` immediate parent as the only allowed RAD/project-association root; show a unique planning icon, source-mode text and a distinct accessible label/accent in every loaded-tree directory; surface `.wiki` folder counts/source state; retain Markdown and existing image bytes; and qualify bounded PDF/Pikchr planning-asset path ingestion without broadening unrelated workspace formats. Never attach a plan to RAD/source files outside the same parent, and never attach a standalone wiki to a no-wiki project merely because both are loaded.
- Focused validation: Local folder/drop and GitHub/GitLab project-with-wiki, standalone-wiki, no-wiki and mixed-mode fixtures; same-parent RAD association and cross-project/standalone negative cases; `.wiki-other` negative case; hidden/file-path normalization; icon/name in light/dark/high-contrast; 200% zoom; tree keyboard semantics; no credential/source regressions; remote size/cancellation tests
- Handoff: Freeze `.wiki` recognition, source-mode classification, project-local RAD affinity and visual semantics before any Planning page claim depends on it.

## PWB-06 — Add the Planning route and Overview tab

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-05
- Exact write set: `crates/acorn-web/src/planning/mod.rs` (new), `crates/acorn-web/src/planning/overview.rs` (new), `crates/acorn-web/src/planning/sample.rs` (new), `crates/acorn-web/assets/examples/planning/` (new bounded synthetic `.wiki`), `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/planning.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`
- Primary integration lock: shared workspace page and route
- Outcome: Add **Planning** immediately below **Portfolio** and a reusable Planning shell whose leftmost **Overview** tab is selected by default. When no plan source is loaded, Overview renders a prominent **Load sample OKF planning wiki data** action backed by a bundled synthetic fixture and a reviewed load/remove flow. The page labels project-with-wiki, standalone-wiki and no-wiki members explicitly; Overview never combines unrelated project-plan relationships merely because a workspace contains multiple buckets. Render a bounded dashboard with at least phase counts by status, plan/Epic counts and status distribution, blocked/ready work, repository/package coverage, impact/difficulty distribution, and estimated active work. Below the dashboard, render the plan list in explicit `.wiki/index.md` priority order by default and add the normal ACORN sort/filter controls inside a collapsed-or-expanded **Settings** section. The top three plans from authoritative source priority always retain an extra visual treatment across every alternate sort/filter mode unless a plan is excluded from the filtered result; their visual rank is not reassigned after sorting. Show Plan/Epic state, next phase, counts, source provenance and warnings, and open detail without discarding research selection.
- Focused validation: Default leftmost tab and deep-link fallback, dashboard totals versus source fixtures, explicit/fallback ordering, every sort/filter/reset control in Settings, top-three emphasis independent of alternate sorting and non-color accessibility, mixed source-mode labels, same-parent relations and cross-project negatives, multi-repo labels, Epic treatment, malformed warning states, empty-state **Load sample OKF planning wiki data** button/load/label/remove behavior and no-silent-replacement review path, keyboard/mobile, `cargo test -p acorn-web`
- Handoff: Freeze tab URLs, dashboard metrics, Settings controls, stable authoritative top-three identity and the empty-state sample-data action; retain shared row/drawer semantics for later tabs.

## PWB-07 — Add the Phase Tracker tab

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-06
- Exact write set: `crates/acorn-web/src/planning/phases.rs` (new), `crates/acorn-web/src/planning/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/planning.rs`
- Primary integration lock: planning phase projection UI
- Outcome: Add a board/list Phase Tracker with planned, ready, in-progress, waiting-on-validation, and blocked columns; separate Epic coordination overview; phase status, plan status, write set, lock, budget/time estimate, prerequisites, validation and handoff summaries; stable source/priority/impact/phase/plan sorting; and plan/phase deep links.
- Focused validation: Column ordering, sort/reverse, status mismatch display, missing estimate/lock/write-set warning, blocked/ready transitions as source changes, empty plan, accessibility of cards/list and controls, focused web tests
- Handoff: Preserve all phase bytes as read-only source evidence; no UI operation may edit a source file or `progress.md`.

## PWB-08 — Add the Plan Network tab

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-06; implemented `acorn_schema::planning::projection::edges`
- Exact write set: `crates/acorn-web/src/planning/network.rs` (new), `crates/acorn-web/src/planning/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/planning.rs`, `crates/acorn-web/assets/effects.js` and graph script files only where an existing shared interaction hook is proven reusable
- Primary integration lock: browser graph presentation
- Outcome: Implement **Plan Network**, reusing ACORN's bounded SVG, pan/zoom, minimap/list/focus patterns. Distinguish dependency, reference, phase-reference, and Epic-child edges; keep project-local scopes visible and do not infer plan/RAD edges across buckets or beyond a `.wiki` root's immediate project parent; offer force-like deterministic layout, dependency layers, repository, status, and OS grouping; emphasize blocked paths and selected neighborhoods; and provide full keyboard/list fallback.
- Focused validation: Cycles, duplicate edges, missing targets, external links, same-parent project associations, cross-project/standalone/no-wiki negative cases, 0/1/2-hop filtering, blocked path, 1,500-node/3,000-edge caps or updated measured limits, deterministic layout, pan/zoom/reset, reduced motion, screen-reader node/edge description, responsive/forced-colors behavior
- Handoff: Freeze graph labels and source edge semantics for Search/detail navigation and WDS catalog updates.

## PWB-09 — Add Planning Search

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-06
- Exact write set: `crates/acorn-web/src/planning/search.rs` (new), `crates/acorn-web/src/planning/mod.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/planning.rs`
- Primary integration lock: planning search surface
- Outcome: Add case/regex full-text search across plan fields, headings, phases, sections, adjacent documents, tags, packages, repositories and asset paths. Show source-specific snippets, extension/type filters, result counts, regex errors, no-result and large-result states, and stable plan/phase deep links.
- Focused validation: Regex failure, huge query/result, Unicode, duplicate term, multi-bucket identity, empty/malformed portfolio, snippets and path filters, keyboard/mobile controls, focused web tests
- Handoff: Freeze result ordering, deep-link payload and warning semantics for the detail surface.

## PWB-10 — Add safe plan detail, Markdown, and `.wiki` assets

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-09; PWB-05 asset/root semantics
- Exact write set: `crates/acorn-web/src/planning/detail.rs` (new), `crates/acorn-web/src/planning/mod.rs`, `crates/acorn-web/src/details.rs` only for shared drawer registration if required, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/planning.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`
- Primary integration lock: planning document and asset surface
- Outcome: Add an accessible plan drawer/detail, typed Markdown renderer, internal plan/phase/adjacent-document links, safe external links, raw-source fallback, image/PDF/Pikchr assets, parse warnings, linked/Epic children, and copyable source-specific agent commands. The viewer remains read-only.
- Focused validation: Malformed URL, traversal, duplicate/missing anchor, adjacent document, cross-bucket link, HTML/script rejection, image/PDF/Pikchr bounds/cancel, focus trap/return, copy command, forced-colors/zoom, offline local planning; `cargo test -p acorn-web`
- Handoff: Freeze the read-only product workflow and content-safety fallbacks before skill/About integration.

## PWB-10A — Consolidate ACORN development guidance and define the future rule boundary

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: current ACORN skill inventory and always-on instruction review
- Exact write set: `.agents/skills/acorn-dev/`, `.agents/skills/guidelines/`, `.agents/skills/rust-best-practices/`, `.agents/skills/rust-review/`, `.agents/skills/sort/`, `AGENTS.md`, `.github/copilot-instructions.md` if present, focused skill-contract tests/docs
- Primary integration lock: ACORN development skill contract
- Outcome: Make `acorn-dev` the canonical code-oriented ACORN skill. Consolidate the applicable no-unsafe/no-`?`/no-early-return, deterministic ordering, functional/surgical-change, Rust idiom/API/error/test rules, review criteria, ACORN recipe routing, code-location guidance, feature/host portability and trust-boundary conventions. Remove contradictory duplicate instructions by turning older skills into thin redirects or explicitly scoped compatibility references, and update AGENTS activation/routing. Define a versioned mapping from each deterministic guidance rule to a proposed ast-grep rule ID, severity, language, replacement/fix safety and focused fixture; natural-language judgment remains in the skill. Do not add an unqualified ast-grep dependency or claim rules run before their later implementation is accepted.
- Focused validation: Skill discovery/activation matrix, link completeness, missing/duplicate/conflicting rule audit, representative schema/CLI/analyzer/export/fix tasks, code-review routing, no lost ACORN-specific rule, and Waza/packager dry-run readiness for the consolidated folder
- Handoff: Freeze the canonical `acorn-dev` text and rule metadata contract, record any superseded skills, and make the Skills catalog and ast-grep implementation consume one authoritative development contract.

## PWB-10B — Implement the first ACORN Dev ast-grep rule set

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PWB-10A accepted rule metadata; one pinned ast-grep runtime and its license/security posture
- Exact write set: `.agents/skills/acorn-dev/sgconfig.yml` (new), `.agents/skills/acorn-dev/rules/` (new), `.agents/skills/acorn-dev/tests/` (new), `tests/fixtures/acorn-dev-rules/` (new), `Makefile`, `.github/workflows/skills.yml`, `.agents/skills/acorn-dev/SKILL.md`
- Primary integration lock: deterministic ACORN code rules
- Outcome: Implement the first bounded ast-grep rules for stable structural ACORN constraints such as `unsafe`, bare `unwrap` outside tests, and selected deterministic fixture/module/output patterns. Represent `?` in new Rust and forbidden `return`/early-exit patterns as report-only or changed-lines candidates until a trustworthy new-code/allowlist baseline exists; do not pretend an AST rule can infer authorship or intent. Each rule links to the ACORN Dev source rule ID, severity and rationale, declares supported language/version, and includes positive, negative, ambiguity, multiline and safe-autofix cases. Unsafe or judgment-heavy rules remain report-only or prose-only. Package the rule set beside the skill without presenting it as another skill tab.
- Focused validation: Run the pinned ast-grep parser/rule test runner on focused fixtures; verify no-crash/timeout, false-positive/false-negative examples, idempotent autofix, rule-skill ID linkage, an accepted full-repository or explicit legacy baseline for enabled rules, and no silent coverage claim for prose-only or changed-lines constraints
- Handoff: Record enabled, report-only and deferred rules, measured repository findings, tool/version/checksum, and the exact command consumed by package, CI and Waza tooling.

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
- Prerequisites: PWB-06 through PWB-13, including PWB-10A/PWB-10B; ABW browser/native acceptance availability for observed rows
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `README.md`, `ARCHITECTURE.md`, `docs/src/` focused workspace/skill pages, `crates/acorn-web/design-system/components.json`, `.wiki/features/planning-workspace/`, `.wiki/features/index.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: planning workspace release gate
- Outcome: Fold OKF planning-browser capability, source lineage, local-first model, supported GitHub/GitLab/local sources, Planning page, Skills tabs, Waza workflow, privacy, release limits, and AI disclosure into one ACORN About/project overview. Update architecture and acceptance records, run serialized gates and representative local/browser/Desktop/package sessions, verify the current public ACORN site/package build where authorized, and retire this plan only after durable docs/tests/release evidence replace it.
- Focused validation: Overview/Phase Tracker/Plan Network/Search/local and remote multi-bucket/browser/Desktop flows; empty Overview sample-data load/remove, dashboard totals, Settings controls, top-three emphasis, `.wiki` folder icon/accent/accessibility; ACORN/Planning/ACORN Dev Skills downloads/native Save; ast-grep rule suite and skill-rule linkage; Waza offline suite; generated skill drift; `make lint`; `make test`; `make check-wasm`; `git diff --check`; planning validator; current documentation build/link and skill packaging checks
- Handoff: Record all accepted, unsupported, and deferred rows. Delete completed plan phases and retire all wiki references after the code, tests, catalog, About page, architecture, and acceptance evidence are durable.

## PWB-15 — Converge service and analysis diagnostics on the shared core type

- Status: planned
- Budget: 4 active hours maximum
- Prerequisites: none; `acorn_core::Diagnostic` and `acorn_core::Severity` exist and already replace `CodecDiagnostic` and planning diagnostics
- Exact write set: `crates/acorn-service/src/model.rs`, `crates/acorn-service/src/service.rs`, `crates/acorn-service/src/tests/`, `crates/acorn-analysis/src/` check severity types, `crates/acorn-server/src/grpc/mod.rs`, `crates/acorn-wasm/src/tests.rs`, `ARCHITECTURE.md`
- Primary integration lock: acorn-service JSON contract
- Outcome: Decide whether `acorn_service::model::Diagnostic` (camelCase `category`/`code`/`message`/`path`/`severity`) can wrap or embed `acorn_core::Diagnostic` and whether `CheckSeverity` can become `acorn_core::Severity`, without changing serialized service, gRPC, SARIF or WASM output. Converge only where the wire contract is preserved; record any deliberate divergence. `FixDiagnostic`, `FixPreviewDiagnostic` and `ScriptSafeDiagnostic` in `acorn-lib` are in scope only for an equivalence review.
- Focused validation: service, server and WASM JSON snapshot/round-trip tests unchanged; `cargo nextest run --package acorn-service --package acorn-server --package acorn-wasm`; SARIF export tests; `make check-wasm`
- Handoff: Name the single diagnostic type each layer uses and the conversion points that remain.
