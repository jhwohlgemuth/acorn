# Planning product contract

Frozen by PWB-01 on 2026-12-11. The source-mode, `.wiki` recognition, edge vocabulary, priority and fallback rules below are implemented by `acorn_schema::planning`; UI phases consume them rather than re-deriving them.

## Information architecture

ACORN navigation remains a single Workspace shell:

1. Home
2. Portfolio
3. **Planning**
4. Review
5. Format / Discover / Inspect / Compare / Convert
6. Analyze tools
7. Application pages, including **Skills** and About

The Planning route is immediately after Portfolio because both summarize loaded content, but they represent different domains: Portfolio summarizes validated research activities; Planning summarizes `.wiki` plans. A shared workspace can contain either or both. One route must never reinterpret a planning Markdown file as a research activity.

Planning-to-research association is project-local. For a path shaped `project/.wiki/...`, plan documents and assets may be connected only to RAD/research source files beneath the same `project/` parent. The UI must not infer a relationship across sibling project folders, repository buckets, or similarly named packages. Classify each loaded source as one of: **project with wiki**, **standalone `.wiki`**, or **project without `.wiki`**. A mixed workspace may contain all three, but their scopes remain separate and are labeled explicitly.

## Planning page

The Planning page has one tab list and a single persisted active-tab query parameter. **Overview** is the leftmost and default tab:

- **Overview**
- **Phase Tracker**
- **Plan Network**
- **Search**

There is no separate Priorities tab. Tab semantics reuse ACORN's existing shared `Tabs` component: roving focus, arrow keys, Home, End, `aria-selected`, and `aria-controls`. Narrow screens use a horizontally scrollable tab list without hiding a tab behind an unlabeled menu. A route without a valid Planning tab selection opens Overview.

### Overview

Overview shows loaded source modes, portfolio warnings, Settings and the ordered plan list. It has no metrics dashboard: phase and plan counts, distributions and effort totals are not repeated above the list. When no project-with-wiki or standalone-wiki root is loaded, every Planning tab shows the same empty state, which points to Home and offers no loader of its own.

Home's **Try Sample Data** is the only sample entry point. It replaces the workspace with the bundled fictional research bucket, which carries two synthetic OKF planning wikis: a bucket-root `.wiki` whose plans link to the neighbouring sample project records, so Planning relates them to those projects (project with planning wiki), and `okf-sample-planning/.wiki`, a standalone wiki attached to no project. The sample never fetches the network or stores credentials, and loading other files replaces it through the normal local/GitHub/GitLab path.

The list's default and reset rank is `.wiki/index.md`'s explicit executable-plan table/link order when ACORN can parse and resolve it. The page shows that priority source. If no reliable index order exists, use a documented deterministic fallback: active/blocked phase urgency, plan-level priority, impact, title, repository ID, then source path, and show a warning that fallback ordering is active.

Place the familiar ACORN workspace sort, filter, search, view and reset controls inside a clearly labeled **Settings** section on Overview. Settings may be expanded by default on wide screens but must remain a standard collapsible section, preserve user choice in session/UI preferences, and not hide active filter state. Controls include:

- sort by priority/source order, title, status, impact, difficulty, remaining work, or phase counts;
- ascending/descending and list/card view;
- plan/Epic kind;
- plan status and phase status;
- priority, impact and difficulty;
- package and tags, including canonical `os:<name>` labels;
- repository/bucket;
- parse-warning state; and
- quick text/regex search.

Rows/cards show title, description, repository, status, phase counts, next phase, remaining-time estimate, impact, difficulty, tags/packages, source warning, and priority position from the authoritative index. Selecting one opens the plan detail panel and updates deep-link state. Related research activity/source controls enumerate only files from the same immediate project parent. Standalone wiki rows show no related RAD list; no-wiki project sources do not create a synthetic plan row.
The first three plans in authoritative source priority receive a persistent “Top priority” visual treatment: stronger card/row outline, rank marker, heading emphasis, and optional compact action/summary density. The identity and rank markers are calculated before user sorting or filtering. Alternate sorts may move the plans within the visible list but must not transfer or recompute the top-three emphasis. Filtering a top plan out removes it from view; another plan is not promoted into its visual rank. The treatment includes rank text/semantics and remains distinguishable under forced colors, grayscale and keyboard focus.

### Phase Tracker

Statuses are:

- Planned
- Ready
- In Progress
- Waiting on Validation
- Blocked

Show board and simple/list modes. Coordination Epics appear separately because they do not have executable phase estimates. Cards expose phase ID/title, plan, plan and phase statuses, source order, prerequisites, write set, primary lock, estimated work, and focused-validation summary. Selecting a card focuses its plan/phase anchor in the detail panel.

Each board column is a native disclosure, open by default, so a status can be collapsed to its header and count; the open state is not persisted. In both card and list items the header reads priority, impact, then phase ID. A phase whose plan is one of its root's authoritative top three shows a flag in that rank's medal colour; the rank number appears only in its tooltip and text alternative. Status is already conveyed by the column and status text, so phase IDs do not repeat it in color. When more than one wiki root is loaded, each root receives a color from a fixed eight-color palette in queue order, phase IDs use their root's color, and a legend names each root beside its swatch. A single root leaves phase IDs neutral.

The page does not allow drag/drop to change source status. Status is source truth in `.wiki` Markdown; the UI is read-only.

### Plan Network

Use **Plan Network**, not “Dependency Graph.” The latter omits reference, Epic-child, and phase-reference relationships.

Edge kinds:

- `dependency` — text under Dependencies/Prerequisites/Blocked-by or an explicit prerequisite reference;
- `reference` — ordinary internal plan link;
- `phase-reference` — uniquely owned phase ID referenced from another plan; and
- `epic-child` — an executable plan linked from a coordination Epic.

The tab supports plan/Epic/status/repository/tag filters, edge-type filters, plan text search, blocked-path highlighting, selected-node neighborhoods at 0/1/2 hops, deterministic layout modes by dependency layer, repository, status, and OS label, and node preview/detail. Plan-to-plan edges remain governed by planning source links across their own documented scope. If RAD nodes are offered in a combined optional layer, show only same-project `project/.wiki` to `project/...` relationships; standalone `.wiki` and no-wiki project sources cannot create RAD edges. Keyboard users receive the equivalent ordered node/list view and explicit connection details. A graph with unresolved/cyclic links still renders valid nodes and lists diagnostics.

### Search

Search is across:

- frontmatter title/description;
- status/priority/impact/difficulty;
- tags/packages/OS labels;
- section headings and prose;
- phase IDs/titles/bodies;
- adjacent Markdown document text;
- repository/bucket and `.wiki` path; and
- asset relative paths and recognized extensions.

Search supports case-sensitive and regex modes, displays snippets around matches, allows document/asset/type filters, and reports regex errors without changing the loaded workspace. `+` term combination follows current OKF behavior only if usability validation confirms the interaction; otherwise use the existing ACORN SearchPattern contract and document it.

## Plan detail

The detail drawer/panel includes:

- title, description, source repository and normalized path/revision;
- kind, plan status, impact, difficulty, packages, tags/OS labels;
- remaining active work estimate;
- phase list and status;
- rendered Markdown sections;
- linked/child plans;
- adjacent Markdown documents;
- assets;
- parse/integrity warnings; and
- copyable agent commands and an open raw source action.

Internal links resolve relative to the source document. Plan links may target a plan, phase anchor, adjacent Markdown document, or plan-local asset. Do not silently route unresolved links to the public web. External `http`/`https` links use safe target/relationship behavior; other schemes are displayed as unsupported unless a narrow ACORN contract already exists.

The raw Markdown source is always available. Rich rendering supports a CommonMark/GFM subset, code blocks, tables, task-list-like content, headings, emphasis, links and images. Raw HTML, `<script>`, event handlers, external styles, forms, iframes and unsafe URLs are not rendered.

## Source mode and `.wiki` folder semantics

A directory is a planning wiki root only when a path component is exactly `.wiki`. Names like `.wiki-backup`, `wiki`, or `planning.wiki` do not receive this treatment unless another documented source marker identifies them.

Determine source mode from the loaded root and path, not from plan title or metadata:

- **Project with wiki:** the source is/contains `project/.wiki`. Plans belong to `project/`; only research/RAD files below that project may appear in related activity/source panels, package relationships or combined graph projections.
- **Standalone `.wiki`:** the selected root is a `.wiki` directory or a collection whose members are `.wiki` roots without adjacent project content. Render the planning portfolio normally, but show “Standalone planning wiki” and no RAD association. A standalone wiki never scans sibling buckets to invent project affinity.
- **Project without `.wiki`:** the source contains research/project files but no exact `.wiki` root. Keep it in research Portfolio/Review workflows and show no plans for that source. Its RAD files are not eligible to attach to a standalone `.wiki` elsewhere in the workspace.

A collection is evaluated member-by-member. If a selected parent contains two project folders, one with `.wiki`, and a RAD-only folder, the first retains its local association while the second remains a no-wiki research source. Do not flatten all paths into one global project namespace.

Every planning root in the loaded tree:

- uses a distinct planning icon rather than the normal folder icon;
- displays a “Planning wiki” badge/accessible text;
- uses a distinct accent font/color treatment that is still intelligible in forced-colors and grayscale modes;
- has a stable `data-planning-wiki`/semantic hook for tests;
- retains the normal expand/collapse keyboard behavior; and
- may link directly to the Planning page scoped to that bucket.

The unique icon and accent may be theme-aware, but color never carries the meaning alone. This applies to local folder trees, remote bucket trees, detail/source trees, and any future native source picker summary. The parent/root tree also labels the source mode, and detail/graph views show the project association or explicitly state that the planning source is standalone.

## Skills page

The sidebar label and route become **Skills**. The route has three tabs:

- **ACORN** — the ACORN research-workflow skill currently bundled;
- **Planning** — the repository's `.agents/skills/planning` bundle, including references, scripts and agent metadata; and
- **ACORN Dev** — the canonical ACORN code-development skill, including consolidated code/Rust guidance, ACORN recipes, review criteria, and references to the future ast-grep rule catalog.

Each tab displays version/revision, source provenance, included-file manifest, compatibility, raw `SKILL.md`, checksums, folder/ZIP download, and Desktop Save state. The ACORN Dev tab additionally lists the bundled ast-grep rule manifest, supported languages, rule/prose mapping and tool version without exposing the rules as a fourth skill. The page explains that downloaded skills are user-managed and do not update automatically outside the installed ACORN application; installing a skill does not silently install or run an ast-grep binary.

Preserve `/skill` as a route alias to Skills/ACORN while updating internal links and release docs to `/skills`. The existing singular `acorn-skill.zip` name remains available through a compatibility path during migration; a skill catalog identifies canonical per-skill archives.

## About page

ACORN About becomes a single project overview. It should explain:

- ACORN's research metadata, validation, analysis, format, graph, export and browser/Desktop capabilities;
- the Planning workspace and `.wiki` local/remote capability;
- lineage from OKF Plan Browser's planning behavior and skill, without implying the old frontend is embedded;
- local-first/privacy, no telemetry, explicit remote/agent consent, and credential scope;
- GitHub/GitLab/local-folder sources and pinned revisions;
- the ACORN, Planning, and ACORN Dev skills, the future skill-plus-ast-grep-rule development model, Waza-based iteration, and user responsibility to review generated instructions/code;
- supported browser/Desktop channels and current deferrals; and
- maintainer, license, source, release, AI-use disclosure and contribution links.

Do not preserve a second “About OKF Plan Browser” page or duplicate project/technology lists. Merge relevant facts and remove obsolete React/Tailwind/Tauri technology claims.

## State and persistence

- Parse/projection values are derived from immutable workspace file bytes and are not separately persisted.
- The selected Planning tab, filters, sort, graph mode/state, selected plan and open document may use ACORN's existing URL/session preference mechanisms.
- Dragged graph positions or local UI selection do not modify `.wiki` files.
- Remote credentials remain session-scoped and provider/host scoped.
- Refresh replaces only the selected bucket's workspace files after all requested `.wiki` content succeeds, or reports partial/unavailable files according to existing ACORN policy.
- Clearing workspace data removes source content and derived Planning state; it must not delete a user-managed local clone or downloaded skill folder.

## Read-only and agent boundary

Plan cards may offer copy commands such as “Create/update a plan,” “Execute phase,” or “Review portfolio.” Copying a command is not execution. Desktop Oakley, Terminal, Waza, or another agent surface requires its own explicit consent and review contract before acting. The Planning page never sends plan contents automatically.
