# OKF planning capability map for ACORN

This map distinguishes migrated behavior from implementation code. The OKF Plan Browser source is evidence for user-visible behavior and tests; ACORN implementations must use ACORN's Rust/Dioxus/host contracts.

## Summary

| OKF capability | OKF implementation evidence | ACORN capability available now | Import/recast required | Disposition |
| --- | --- | --- | --- | --- |
| Multiple local `.wiki` folders | File System Access/drag-drop ingestion, persisted handles, merge/replacement store | Bounded local file/folder/drop selection plus one persistent workspace and multiple named buckets | Detect `.wiki` roots, preserve bucket and immediate-parent project identity, classify standalone/project-with-wiki/no-wiki sources, and allow plan-to-RAD association only inside the same parent project | Recast |
| GitHub/GitLab remote wiki | `src/lib/remoteWiki.ts`, GitHub/GitLab API/archive traversal, token and CORS handling | ACORN remote loader, branch/tag/commit, cancellation, retries, progress, token session storage, provenance, multi-bucket refresh | Do not port OKF network code; feed only `.wiki` bytes into ACORN's parser and make `.wiki`-specific diagnostics | Rejected (transport); reuse ACORN loader |
| YAML frontmatter | `frontmatter.ts`, `wikiParser.ts` | YAML/JSON codecs exist for other schemas | Add planning-specific portable values, validation, unknown-field and diagnostic handling | Recast |
| Plan/Epic model | `types/wiki.ts`, `planKind.ts` | No planning domain values | Add plan, Epic coordination, phase, link, source, warning, and portfolio projections in Rust | Recast |
| Markdown phases and sections | `wikiParser.ts`, phase/list parsers | Markdown source/editor support, no planning parser | Add pure Markdown section/phase parsing and malformed-source diagnostics | Recast |
| Portfolio overview | table, summary/phase counts, filters, status, tags, package/repo sorting | Strong Portfolio route, dashboard tiles/charts, search/filter/table/card primitives | Add a default **Overview** tab with the prioritized plan list, Settings controls, and persistent visual emphasis for the authoritative top three; no metrics dashboard | Recast |
| Phase Tracker | Kanban/list, phase status and sorting | Cards/tabs/result controls | Add planning-specific board/list; reuse accessibility/theme patterns | Recast |
| Dependency Graph | D3 node/edge/link, neighborhoods, layouts, preview/detail | ACORN SVG graph, pan/zoom/list/minimap/bounded diagram | Recast plan edges into ACORN graph interactions; add Plan Network naming and planning edge types; use only the Graph page's force-directed layout, without column layouts | Recast as Plan Network |
| Full-text Search | Plan/section/phase/metadata/asset search and snippets | `SearchPattern`, Portfolio/file search | Build a derived planning search index in Rust/WASM and add route-specific result/snippet UX | Recast |
| Detail panel | Plan metadata, sections, phases, linked plans, adjacent docs/assets | Shared drawer; plan detail implemented in `planning::detail` (2026-12-13) | Chromium smoke, asset, zoom and emulated forced-colors acceptance recorded (2026-12-14); assistive-technology and cross-engine rows remain in PWB-14 | Recast |
| Markdown rendering | React Markdown, GFM, highlighting, Pikchr | Typed `pulldown-cmark` node renderer with raw-source toggle and HTML as text (2026-12-13); Pikchr shows source | Pikchr drawing remains out of scope | Recast |
| Image/PDF/Pikchr assets | `AssetViewer`, Pikchr WASM, embedded demo assets | Images and SVG supported in workspace; existing diagram skill conventions, no plan asset viewer | Extend `.wiki` assets only with bounded PDF/Pikchr support and path resolution; do not import a frontend framework | Recast (bounded) |
| One-click refresh | Local reselection and remote re-fetch per source | Existing bucket add/refresh, progress/cancel/provenance | Add planning-root refresh and deterministic re-projection, not a second refresh stack | Reused (ACORN refresh) |
| Plan deep links | Query selection and fragment anchors | Dioxus route/query support and file drawer | Add stable plan ID/phase anchor/tab parameters | Recast |
| Demo/tour | Embedded synthetic gallery and walkthrough | Sample workspace and route tour infrastructure | Bundle a project-attached `.wiki` in the Home sample bucket and a standalone `okf-sample-planning/.wiki` beside it, both loaded by Home's **Try Sample Data**; Planning has no separate loader, and the tour infrastructure is reused without duplicating state | Recast |
| Planning Skill page | Raw skill, ZIP, OpenCode catalog, prompts/downloads | Singular ACORN skill definition/archive with integrity and native Save; separate project-local `acorn-dev`, coding guidelines, Rust and sort skills exist | Generalize to Skills catalog with ACORN, Planning and ACORN Dev tabs; consolidate overlapping code guidance into ACORN Dev with a future ast-grep rule boundary | Recast |
| About | OKF/skill/local-first/technology/project explanation | ACORN About with privacy/AI/release/skill sections | Merge information into one ACORN project overview and remove OKF-specific technology identity | Recast (merged) |
| Desktop | Tauri local folder/assets/remote transport/credentials | ACORN Tauri host, selected-root, native dialogs, Save, releases | Reuse ACORN host; only generalize selected skill Save | Reused (ACORN host) |
| Waza iteration | `.waza.yaml`, eval tasks, graders, pinned CI, baseline-vs-skill runs | No Waza project configuration currently visible | Add all-skill Waza contract, ACORN/Planning/ACORN Dev evals, rule-candidate fixtures, offline CI and opt-in model runs | Recast |

Dispositions were frozen by PWB-01 on 2026-12-11: **Reused** means the existing ACORN capability is used unchanged; **Recast** means the OKF behavior is reimplemented in ACORN's Rust/Dioxus/host contracts with no copied OKF code; **Rejected** means the OKF implementation is not imported. No OKF capability is deferred beyond the phases that already own it.

OKF behaviors deliberately not carried forward: OKF's `isWikiFolderName` also accepted a folder named `wiki`; ACORN accepts only an exact `.wiki` path component. OKF capped phase IDs at `[A-Z][A-Z0-9]*-\d+`, which collapses suffix IDs such as `PWB-10A` into `PWB-10`; ACORN accepts one optional uppercase suffix letter. OKF coerced legacy bare OS tags in place; ACORN keeps authored tags and derives canonical `os:<name>` labels beside them. OKF mapped `difficulty: low`/`high` onto `easy`/`hard`; ACORN keeps `low`/`medium`/`high` (the vocabulary of its own `.wiki`) and accepts `easy`/`hard` as documented aliases, plus `mixed` and `not-assessed` as real values.

## Rejected direct ports

- React/Zustand state and persistence: ACORN signals, `Workspace`, IndexedDB, and URL state remain authoritative.
- D3: use ACORN's bounded SVG graph and Rust projections unless a measured gap proves an isolated dependency necessary.
- TypeScript YAML/Markdown parsing: implement pure Rust parsing/projection at the WASM boundary.
- OKF remote transport/CORS proxy/native request: ACORN's GitHub/GitLab loader, token lifecycle, and diagnostics are more capable and already integrated with workspace provenance.
- Separate OKF Tauri credential and file APIs: use ACORN's host boundary and selected-root policy.
- A planning-specific browser database: do not store parsed plan copies that can drift from source bytes. Persist UI preferences and existing workspace files only.
- A separate About/Install/site identity: planning becomes a capability of ACORN Research Intelligence.

## Missing or incomplete ACORN capability review

Add one planning-specific read model for portfolio aggregates and ranked-plan identity. It should be pure and deterministic so totals exposed through the WASM adapter and the first three authoritative priorities do not depend on transient UI sort/filter state. The browser Overview does not render these totals as a dashboard.

### 1. Planning domain model

Missing: plan/Epic kind, frontmatter schema, phase values, link kinds, parse warnings, adjacent documents, portfolio order, and source identities. This belongs in `acorn-schema` as portable values, not in Dioxus view types.

### 2. Markdown portfolio parser

Missing: pure parser for frontmatter, body sections, status syntax variants, numbered/list phases, explicit phase references, internal links, Epics, and index priority order. This belongs in `acorn-lib` and must match fixtures from the planning skill contract. The parser must preserve authoritative priority identity separately from any UI sort because Overview's top-three emphasis survives alternate sorting.

### 3. Rich, safe Markdown detail

Incomplete: ACORN supports source/editor Markdown but does not render a plan body as safe application content. Add a typed renderer in the web crate using an ACORN-owned grammar boundary. Raw source remains available on every render path; raw HTML is not trusted.

### 4. Generic graph projection

Incomplete: the existing research graph already has interaction/UI patterns but domain node types are RAD-specific. Planning work needs a generic planning graph projection and a thin reusable visual contract; do not force Plan values into RAD `GraphNodeKind`. If a combined view is later introduced, edges between a plan and RAD node require the same immediate parent project identity; standalone plans and no-wiki RAD collections remain disconnected and visibly scoped.

### 5. `.wiki` semantics in the file tree

Missing: folder recognition and project-boundary identity. A path component equal to `.wiki` must become a `planning-wiki` presentation token with a dedicated icon, visible “Planning wiki” label/badge, source-mode label and non-color semantics. Its immediate parent becomes the project-affinity root for plan/RAD connections. The normal folder icon cannot be the sole presentation, and no plan may be attached to RAD content outside that parent or to a no-wiki/standalone source merely because both are loaded together.

### 6. Plan asset support

Partial: PNG/JPEG/WebP/SVG are accepted today. PDF and Pikchr are used by OKF fixtures but not accepted by the normal ACORN workspace. Add only explicit, bounded `.wiki` asset ingestion/rendering, not a global attachment expansion.

### 7. Multi-skill release catalog

Partial: ACORN packages one deterministic `SKILL.md` ZIP and native Save. Generalize source discovery, per-skill manifest/hash, catalog, release metadata, browser loading, and native Save while keeping the singular ACORN artifact compatible for existing consumers. ACORN Dev additionally carries a rule manifest and deterministic ast-grep files beside, but subordinate to, its skill definition.

### 8. Consolidated development skill and deterministic rules

Partial: ACORN has a focused `acorn-dev` recipe skill plus separate `guidelines`, `rust-best-practices`, `rust-review`, and `sort` guidance. Agents can receive overlapping or contradictory code instructions, and there is no deterministic ast-grep rule inventory. Consolidate applicable behavior under `acorn-dev`, preserve narrowly scoped compatibility redirects where agents still expect old skill names, and define a proposed-rule manifest. Skill prose handles judgment; ast-grep rules later enforce only stable structural cases with tests and safe fix metadata. Rule creation is explicitly separate from the initial consolidation so the plan does not assume an unsupported language runtime or path.

### 9. Waza skill iteration

Missing: ACORN has the Planning skill/validator but no repository-level `.waza.yaml`, eval matrix, graders, changed-skill CI, or offline/model target split. Add this as a repository development system, not as a product runtime feature, with ACORN, Planning, and ACORN Dev coverage.

## Parity evidence to port from OKF

The following OKF test concerns become ACORN acceptance fixtures:

- frontmatter validation and unknown/invalid enum handling;
- phase extraction, status normalization, list phases, stable phase IDs and cross-references;
- link/path/anchor resolution, including Windows paths and Unicode headings;
- plan/Epic classification and status derivation;
- time estimates with explicit `Remaining`/`Budget`/fallback precedence;
- graph edges, cycle-free display behavior, blocked paths, neighborhoods and filters;
- remote limits, file/byte/archive ceilings, GitHub/GitLab URL parsing and rate/error diagnostics;
- portfolio integrity, duplicate identity, malformed/missing source handling;
- safe assets, PDF/images/Pikchr, and adjacent document links;
- Waza grader state preservation, pruning, blocked-work retention, resume behavior, draft/evidence review, and unrelated-request rejection.
