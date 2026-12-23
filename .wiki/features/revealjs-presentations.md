---
type: Plan
title: Create RevealJS presentations from projects, plans and Epics
description: Turn one or more research activities, a plan or an Epic into a self-contained RevealJS deck through a portable deck model and a collection of slide templates.
created: "2026-12-22"
updated: "2026-12-22"
difficulty: high
impact: medium
package: [acorn-export, acorn-web, acorn-cli, acorn-desktop]
tags: [feature, presentation, revealjs, export, planning, templates, accessibility]
status: ready
priority: high
execution: phased
phase_budget_hours: 5
---

# Outcome

A person selects one project, several projects, a plan or an Epic, picks a slide template and a theme, and gets one HTML file that presents offline in a current browser. Browser and CLI produce the same deck from the same input.

The owner settled the [open decisions](#owner-decisions) on 2026-12-22. DCK-01 is `ready`. The owner made this plan the top priority the same day. Neither step authorizes implementation.

# Terms

"Presentation", "template" and "slideshow" already mean other things in this repository, so code and UI use these names:

| Term | Meaning here | Existing use to avoid |
| --- | --- | --- |
| Deck | The format-neutral model: ordered slides, blocks, images and notes | `crates/acorn-web/src/presentation/` formats operation results |
| Slide template | Which content becomes which slides, in what order and layout | `crates/acorn-web/src/templates.rs` holds RADS starter projects; `crates/acorn-cli/src/template/` renders fact sheets; PowerPoint uses a reference deck |
| Deck theme | Colours, type and spacing, chosen separately from the slide template | Workspace themes in `app.css` |
| Presentation | The word people see on buttons and in help | `slideshow.rs` shows images and plan assets full screen |

# Current evidence — 2026-12-22

Inspected at `a460975c` with the existing uncommitted changes. No product code was changed or tested.

- No plan, Epic or source file covers RevealJS or HTML slides.
- PowerPoint export (`crates/acorn-lib/src/io/export/powerpoint.rs`) fills a reference deck supplied by the user. It is native only and does not cover plans. `ExportContext` in `crates/acorn-lib/src/io/export/rads.rs` shows which RAD fields a slide needs, but `acorn-web` may not depend on `acorn-lib`.
- The browser Export page (`crates/acorn-web/src/host/export.rs`) prepares native exports through the Desktop companion. It is not a browser-only path.
- Plans and Epics are already portable: `acorn_schema::planning` has `Portfolio::new`, `Portfolio::epic_children`, `Plan::sections`, `Plan::phases`, `Plan::next_phase` and estimates. The CLI has no command that loads a `.wiki`.
- Markdown parsing into typed nodes exists only in the browser binary (`crates/acorn-web/src/planning/detail/markdown.rs`), using `pulldown-cmark`. It keeps raw HTML as text and classifies unsafe links.
- `Workspace::document_image` in `crates/acorn-web/src/media.rs` returns an activity's loaded PNG, JPEG or WebP image as data, without fetching it.
- `window.acornDownload` in `crates/acorn-web/assets/effects.js` has no `text/html` type. On Desktop it calls `save_text`, which rejects content over 2 MiB (`crates/acorn-desktop/src/commands.rs`).
- Vendored browser libraries live in `crates/acorn-web/assets/vendor/` with a license file, a hash in `assets/NOTICE.md` and a license link in `main.rs`. Mermaid is loaded only when needed.
- Plan details already draw `pikchr` and `mermaid` fences with vendored renderers (`crates/acorn-web/assets/pikchr.js` and `mermaid.js`). Each drawing is a temporary `blob:` image; nothing saves it.
- `Workspace` already saves a 3D render beside its project record and lists it in `meta.media` (`crates/acorn-web/src/media.rs`). A folder plan owns every viewable file under its folder (`crates/acorn-schema/src/planning/plan.rs`); a single-file plan owns none. `.pikchr` files load only inside `.wiki`.
- [E-CRB](../refactors/crate-boundary-architecture.md) already assigns templates and renderers that return artifact bytes to a planned `acorn-export` crate. That crate does not exist yet.

## RevealJS qualification

The npm package `reveal.js@6.0.2` (current `latest`, MIT, no runtime dependencies) was unpacked outside the repository. A three-slide deck with inlined scripts was opened from `file://` with Playwright 1.65.0.

| Check | Result |
| --- | --- |
| Size | `reveal.js` 119 KB, `reveal.css` 54 KB and the notes plugin 68 KB. The whole deck was 242 KB. |
| Offline single file | Initialized and navigated in Chromium and Firefox with no external request |
| Escaped `<script>` in a title | Stayed text in both browsers |
| Print | `?print-pdf` in Chromium gave three PDF pages for three slides |
| Speaker view from `file://` | Showed notes in both browsers, although the [RevealJS documentation](https://revealjs.com/speaker-view/) says it needs a local server |
| Speaker view with a hash-only Content Security Policy (CSP) | Failed until the policy also allowed the hash of the plugin's own popup script and `frame-src 'self' file:` for its slide previews; then it worked in both |

These checks ran before WebKit was installed, so WebKit is tested only for the drawings below. RevealJS prints fragments on separate pages by default and documents PDF export for Chrome and Chromium only. Its stock themes with embedded fonts are about 575 KB, so this plan writes small ACORN themes instead.

## Diagram qualification

The `workflow-map` Mermaid and Pikchr sources of the diagrams skill were drawn with the repository's vendored renderers and placed in a deck as `data:` SVG images, in Chromium, Firefox and WebKit.

| Check | Result |
| --- | --- |
| Pikchr SVG | Loaded in all three browsers, with the same bytes from each |
| Mermaid SVG as returned | Broken image in all three. Labels with line breaks contain `<br>`, which is not valid in a standalone SVG. |
| Mermaid SVG parsed as HTML, given its `viewBox` size and serialized as XML | Loaded at 2101 by 294 in all three; label text also reached the Chromium PDF |
| Repeat Mermaid drawing | Same bytes within one browser, different bytes between browsers |

`mermaid.js` in plan details had the same defect. It was fixed on 2026-12-22: `mermaidImage` rewrites the SVG, a drawing that does not load is reported as an error, and `scripts/mermaid-smoke.mjs` covers it in Chromium, Firefox and WebKit. DCK-15 reuses that function for decks.

# Owner decisions

Decided on 2026-12-22.

| # | Decision | Consequence |
| --- | --- | --- |
| 1 | Browser first, then CLI | DCK-07 and DCK-08 precede DCK-09 and DCK-10. |
| 2 | No user-supplied slide templates in the first version | The template file format stays internal. DCK-13 adds user files after the first version is accepted. |
| 3 | Create the `acorn-export` crate now, coordinated with existing plans and Epics | DCK-01 creates it with new deck code only. [Crate coordination](#crate-coordination) sets the limits. |
| 4 | Include speaker notes by default | The dialog and CLI can leave them out and warn that recipients can read them. |
| 5 | `acorn export <PATH> --format revealjs --template <ID>` | No separate presentation command. |
| 6 | Draw Pikchr and Mermaid before RevealJS, and add the drawings to the project or plan they came from | [Diagrams](#diagrams) sets the rules. DCK-14 to DCK-17 do the work. |

## Crate coordination

- **[E-CRB](../refactors/crate-boundary-architecture.md):** DCK is its child plan for creating `acorn-export`. The crate returns bytes or text and follows the Epic's boundary rules. It gets no `wasm-bindgen` or `acorn-lib` dependency and no re-exports.
- **Existing exports stay where they are.** `ExportContext`, PowerPoint, PDF, charts and report HTML remain in `acorn-lib` and `acorn-cli`. Moving any of them needs its own extraction plan under E-CRB. DCK-02 reads `ResearchActivity` directly and does not copy or move `ExportContext`.
- **[MUD](../refactors/maud-rendering/index.md):** its report, fact sheet and SVG renderers do not move into this crate, and the deck renderer does not use Maud. MUD-01, MUD-02 and MUD-04 share the Workspace graph lock with DCK-01.
- **Workspace graph lock:** DCK-01, DCK-05, DCK-07 and DCK-09 change manifests or `Cargo.lock`. Run each one alone against MUD-01/02/04, [ASV](assistant-service-hosting.md) crate creation, [CMD](../refactors/command-macro-convergence.md), [VMS](visual-media-similarity.md) and [AUD](../refactors/workspace-dependency-audit.md) phases that hold the lock.
- **Browser files:** DCK-15 serializes `main.rs` with MTH, and DCK-08 serializes `workspace.rs` with BWA repairs. The drone image selector in `media.rs`, `workspace.rs` and `details.rs` landed on 2026-12-22. DCK-07 serializes `effects.js` with the [BWP](../refactors/browser-performance.md) service-worker phase and [FBQ](../testing/frontend-build-quality.md), and `main.rs` with [MTH](../refactors/modular-app-themes/index.md).

# Design

## Pipeline

1. **Source:** `ResearchActivity` values with their images, or a `Plan` or Epic with its `Portfolio`.
2. **Content:** a projection turns the source into typed content, such as title, mission, phases and child plans.
3. **Diagrams:** the host draws each Pikchr or Mermaid source to SVG, or reuses a current saved drawing, and adds it to its project or plan.
4. **Deck:** a slide template arranges that content into slides and splits long content.
5. **HTML:** the RevealJS renderer writes the deck with a theme and the RevealJS files passed to it.
6. **Host:** the browser downloads the text, Desktop saves it through a native dialog, and the CLI writes a file.

Steps 2, 4 and 5 live in `acorn-export` under a `deck` module, with the diagram requests and checks for step 3. They are pure, portable and deterministic: the same input gives the same bytes, and any date comes from the caller. The crate reads no files, makes no requests and never opens a browser.

The renderer receives RevealJS as arguments. An `embed` feature supplies the vendored files to the CLI. The browser loads them as static assets only when someone creates a presentation, so they do not enlarge the WASM file.

Plan headings vary: 53 of the 70 phased plans have no `Outcome` heading, and 50 files use `Goal`. The projection accepts `Goal` as `Outcome`, matches the planning skill's [standard headings](../../.agents/skills/planning/references/plans.md#executable-plan-body) and close variants such as `Risks and mitigations`, and falls back to the plan's description when neither outcome heading exists. A missing section omits its slide.

## Diagrams

RevealJS never receives diagram source, and no deck contains a diagram renderer.

- **Sources:** `pikchr` and `mermaid` fences in the text of a plan, an Epic or a project, and `.pikchr` files owned by a selected plan. Only diagrams in content the slide template uses are drawn.
- **Request:** the projection returns one request for each diagram: language, source, caption, owner and target path. The deck builder accepts only finished drawings, so a missing one cannot pass through as source.
- **Drawing:** the browser uses its vendored renderers through one function shared with plan details. The CLI runs the same renderers in the headless browser that PDF export uses, with networking off.
- **Repair and checks:** every Mermaid SVG is rewritten as valid XML with an explicit size. An SVG with a script, event handler, external reference or excessive size is refused. Decks show drawings only as images with alternative text.
- **Colours:** drawings use the light palette of the [diagram style](../../.agents/skills/diagrams/references/style.md) on a white panel in every deck theme, so one saved file serves all of them.
- **Failure:** a diagram that cannot be drawn is left out. The slide says so, the report names the diagram and error, and the CLI prints a warning.

Each drawing is added to the project or plan that holds its source, and a child plan's drawing goes to the child:

| Owner | Saved as | How it is associated |
| --- | --- | --- |
| Folder plan or Epic | `_assets/diagrams/<name>.svg` in its folder | Already listed as a plan asset |
| Single-file plan or Epic | `.wiki/_assets/diagrams/<plan path without .md>/<name>.svg` | DCK-16 makes this folder belong to the plan. The validator allows assets only in a folder plan or the wiki root. |
| Project | `diagram-<name>.svg` beside its record | Appended to `meta.media` with its caption, after existing images, so the lead image stays |

- `<name>` comes from the `.pikchr` file name, or from the nearest heading and the fence's position.
- Each file records a hash of its source, renderer version and settings. A matching file is reused, so exporting twice changes nothing and both hosts can produce the same deck.
- A changed source replaces only a file that carries this record. A file without it belongs to someone else: it is kept and the drawing gets another name.
- Diagram sources, plan Markdown and existing media entries are not changed.
- The browser adds drawings to the workspace copy, like other workspace edits; it does not write to the original folder or repository. The CLI writes beside the source. Dry runs write nothing. Remote or read-only sources still get the drawing in the deck, and the report says it was not saved.
- The dialog and CLI list the files that will be added or replaced before or as they write them.

## What becomes slides

| Source | Slides | Left out by default |
| --- | --- | --- |
| One project | Title with subtitle, status and authored image; mission; challenge; approach; impact; achievements and capabilities when present; research focus and areas; partners and funders; contact | Logbook, identifiers and compute details; an option adds recent logbook updates |
| Several projects | Collection title; contents; then for each project one title slide and one summary of mission and impact; closing contacts | Full approach and capabilities, available through a longer template |
| Plan | Title with status, impact and remaining hours; outcome; remaining phases by status; next phase with its outcome and prerequisites; blockers; risks and acceptance criteria when those sections exist | Exact write sets, integration locks and validation commands |
| Epic | Title; shared outcome; child plans with status and remaining hours; next phase for each child; blocked work; coordination notes | Child plan bodies; an option adds one summary slide for each child |

Completed phases are pruned from plans, so plan and Epic decks show remaining work, not progress. Their slides say "Remaining work". Epic hours are the sum of the child estimates, with unknown estimates counted separately. Proposed children are labelled and left out of the total.

Rules for every source:

- Long content continues on another slide titled "(2 of 3)". Text is never shortened silently, and anything left out appears in the result report.
- A project with a `draft` flag or a classification above unclassified shows that label on every slide. This is a label, not an access control or an approval to share.
- Missing optional fields omit their slide. Missing required content stops with a named error.
- Slides follow one linear order. RevealJS vertical stacks are not used because they hide content from people moving linearly.

## Slide templates

A slide template is a JSON data file with an `id`, `title`, `description`, the source kinds it accepts, a default theme and an ordered list of slide rules. Each rule names the content, a layout, an item limit and whether overflow continues or goes to notes. Templates contain no HTML, CSS, scripts, expressions or paths.

Layouts are a fixed set in Rust: title, section, statement, list, two columns, image with text, table, facts and closing.

| Built-in template | Sources | Use |
| --- | --- | --- |
| Project brief | One project | Default; about 8 to 10 slides |
| Project highlights | One or several projects | One summary slide for each project |
| Portfolio review | Several projects | Contents, project sections and contacts |
| Plan review | Plan | Outcome, remaining phases, blockers and next step |
| Epic overview | Epic | Shared outcome, child plan status and blocked work |

The picker lists only templates that accept the selected source and starts on that source's default. Naming an incompatible template in the CLI is an error that lists the valid ones.

## Entry points

- **Browser, projects:** a "Create presentation" button in Portfolio Batch Actions, and one in the project details drawer. Only validated activities can be included, matching the Export page.
- **Browser, plans and Epics:** a "Create presentation" button in the plan details drawer.
- **Dialog:** source list with checkboxes and reorder buttons, template, theme, a notes option, the slide outline, warnings and "Download presentation". It has no live preview at first. An opened `blob:` page would run in ACORN's own origin, and the Desktop CSP blocks frames.
- **CLI:** `acorn export <PATH> --format revealjs --template <ID> --theme <ID> --no-notes`. `--combine` makes one deck from several projects. A Markdown path under a `.wiki` folder selects a plan or Epic.

## Output

- One UTF-8 `.html` file with styles, scripts and images inside it. There is no folder or ZIP output at first.
- PNG, JPEG and WebP images as data URLs, up to 16 MiB for the whole file. A missing image leaves a labelled placeholder and a warning; the exporter never downloads it. SVG is accepted only for drawings made under [Diagrams](#diagrams); authored SVG images wait for a later plan.
- Speaker notes hold content moved off a slide and the source path. The dialog and CLI help say that recipients can read them.
- Printing uses RevealJS `?print-pdf` in Chrome or Chromium, with one page for each slide where content fits. Direct PDF export is not included.

## Trust and safety

- Titles, prose, Markdown, links and paths are data. One private HTML writer escapes text and attributes; no function accepts raw HTML from a source. Raw HTML in Markdown stays visible text.
- Links allow only `http`, `https` and `mailto`. Images allow only checked raster data and checked diagram SVG.
- The file carries a CSP with `default-src 'none'`, script hashes, inline styles, `data:` images and the two speaker-view allowances found above. Hashes are fixed for the pinned version and checked by a test.
- The RevealJS Markdown, highlight, math, search and zoom plugins are not shipped.
- [MUD](../refactors/maud-rendering/index.md) may later replace the private writer. This plan does not wait for it or add Maud.

## Vendoring

`crates/acorn-export/assets/reveal/` holds unchanged copies of `reveal.js`, `reveal.css`, `reset.css`, `plugin/notes.js` and `LICENSE` from the 6.0.2 npm package, with SHA-256 values in an adjacent `NOTICE.md`. Every deck keeps the MIT copyright and permission notice as a comment. The browser build stages these files into its generated assets and lists the license on the page, as it does for other libraries.

## Accessibility and themes

- Three deck themes to start: ACORN Dark, ACORN Light and USWDS. They use system fonts and WCAG 2.2 AA contrast. Retro and Grid wait for the [theme packages](../refactors/modular-app-themes/index.md).
- Each deck has a document language and title, one heading per slide, real lists and tables, alternative text, visible focus and labelled controls. RevealJS announces slide changes through an `aria-live` region.
- Decks have no autoplay, fragments or slide transitions. Status is never shown by colour alone.
- Text stays at or above a fixed minimum size; overflow continues on another slide. RevealJS switches to a scrolling view on narrow screens.

# Related plans

- [Database-backed artifacts](database-backed-artifact-generation.md) can pass a resolved activity to the same projection. Neither plan waits for the other.
- [Grouped report separators](grouped-report-separators.md) covers PDF reports and shares only the CLI export files.
- [PowerPoint visual regression](../testing/powerpoint-report-visual-regression.md) stays separate; PowerPoint export does not change.
- [Browser Workspace](acorn-browser-workspace/index.md) owns general Desktop acceptance. DCK-11 covers only saving a deck.
- [Browser performance](../refactors/browser-performance.md) supplies the WASM size baseline for DCK-07.

# Acceptance criteria

- Each source kind produces a deck with every built-in template that accepts it, in the browser and the CLI, with identical bytes for identical input, options and saved drawings.
- A deck opens from disk with networking disabled in Chromium, Firefox and WebKit, with no console error or external request.
- Hostile text in every projected field, link, image reference and Markdown section adds no element, attribute, script or request.
- Every Pikchr and Mermaid diagram used in a deck appears as a drawing. No deck contains diagram source or a diagram renderer.
- Each drawing is saved with the project or plan that holds its source, appears among its images or assets, and is not duplicated or changed by a second export.
- No content is lost without an entry in the result report.
- Keyboard navigation, reading order, headings, alternative text and contrast pass automated checks.
- `make check-wasm` covers `acorn-export`, and the browser build still has one WASM file with no RevealJS code in it.
- The RevealJS license and hashes ship with the source, the browser build and every deck.

# Risks

| Risk | Response |
| --- | --- |
| Dense plan prose makes poor slides | Templates select named sections and phase fields; the outline shows the result before download |
| A shared deck exposes notes or internal plan detail | State it beside the notes option; omit paths and notes together when notes are off |
| A RevealJS update breaks the CSP or speaker view | Pin the version and hashes; DCK-06 runs the browser matrix before an update lands |
| Creating a presentation changes project and plan files | List the files first, replace only marked drawings, write nothing on a dry run |
| Mermaid output differs between browsers | Reuse a saved drawing while its source hash matches |
| An SVG listed in project media reaches exporters that expect raster images | DCK-16 and DCK-17 check PDF and PowerPoint export of an updated project |
| Embedded renderers enlarge the CLI by about 3 MB | Record the binary size in DCK-17 and return to the owner if it grows more |
| Large images exceed limits | Check the size before rendering and name the largest images |
| Another agent edits the same browser files | Recheck `workspace.rs`, `panel.rs`, `details.rs` and `app.css` before DCK-08 |

# Non-goals

- Editing slides in ACORN, importing decks, PowerPoint conversion or hosting presentations.
- Generated or rewritten slide text from a model.
- Scripts, remote fonts, embedded video or arbitrary CSS in slide templates.
- A one-command PDF, live collaboration or remote speaker control.

# Execution phases

The 17 phases total at most 85 active hours. They are listed in working order; IDs stay stable, so DCK-14 to DCK-17 appear between earlier numbers. The browser feature is complete at DCK-08 and the CLI at DCK-17.

## DCK-01 — Create the portable deck crate and model

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; take the Workspace graph lock and recheck the [crate coordination](#crate-coordination)
- Exact write set: `Cargo.toml`, `Cargo.lock`, `Makefile`, `.gitlab-ci.yml`, `scripts/publish-crates.sh`, `ARCHITECTURE.md`, `docs/src/packages/rust-crates.md`, `crates/acorn-export/Cargo.toml`, `crates/acorn-export/README.md`, `crates/acorn-export/src/lib.rs`, `crates/acorn-export/src/deck/mod.rs`, `crates/acorn-export/src/deck/tests.rs`
- Primary integration lock: Workspace graph
- Outcome: `acorn-export` builds for native and WASM targets and owns validated deck, slide, block, image, note and report types.
- Focused validation: `cargo nextest run -p acorn-export deck`; `make check-wasm`; `make check-release-crates`.
- Handoff: Record the public types and size limits. DCK-02 and DCK-03 follow.

## DCK-02 — Project research activities into deck content

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-01
- Exact write set: `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-export/src/deck/activity/tests.rs`, `crates/acorn-export/src/deck/mod.rs`
- Primary integration lock: deck content contract
- Outcome: One or several activities become ordered content with images, labels and a report of omitted fields.
- Focused validation: `cargo nextest run -p acorn-export activity` with minimal, full, draft, classified, missing-image and multi-project cases.
- Handoff: List the projected RAD fields for the documentation.

## DCK-03 — Project plans and Epics into deck content

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-01; serialize `deck/mod.rs` with DCK-02
- Exact write set: `crates/acorn-export/src/deck/planning/mod.rs`, `crates/acorn-export/src/deck/planning/tests.rs`, `crates/acorn-export/src/deck/markdown/mod.rs`, `crates/acorn-export/src/deck/markdown/tests.rs`, `crates/acorn-export/src/deck/mod.rs`
- Primary integration lock: deck content contract
- Outcome: A plan or an Epic with its children becomes ordered content, and Markdown becomes typed blocks without raw HTML or unsafe links.
- Focused validation: `cargo nextest run -p acorn-export planning markdown` with blocked, proposed, unestimated, childless, `Goal`-headed, no-outcome and hostile-Markdown cases.
- Handoff: Note whether the browser's Markdown nodes can later use this parser. Do not migrate them here.

## DCK-14 — Define diagram requests and checked drawings

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-02 and DCK-03
- Exact write set: `crates/acorn-export/src/deck/diagram/mod.rs`, `crates/acorn-export/src/deck/diagram/tests.rs`, `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-export/src/deck/planning/mod.rs`, `crates/acorn-export/src/deck/mod.rs`
- Primary integration lock: deck content contract
- Outcome: Projections return diagram requests with owners and target paths. The deck accepts only checked SVG drawings, and the source hash decides reuse, replacement or a new name.
- Focused validation: `cargo nextest run -p acorn-export diagram` for both languages, both plan layouts, projects, name collisions, unmarked files, stale hashes, hostile SVG and an undrawn request.
- Handoff: Freeze the request, file marker and target path rules. DCK-04 and DCK-15 follow.

## DCK-04 — Define slide templates and the built-in collection

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-14
- Exact write set: `crates/acorn-export/src/deck/template/mod.rs`, `crates/acorn-export/src/deck/template/tests.rs`, `crates/acorn-export/src/deck/mod.rs`, `crates/acorn-export/assets/slide-templates/project-brief.json`, `crates/acorn-export/assets/slide-templates/project-highlights.json`, `crates/acorn-export/assets/slide-templates/portfolio-review.json`, `crates/acorn-export/assets/slide-templates/plan-review.json`, `crates/acorn-export/assets/slide-templates/epic-overview.json`
- Primary integration lock: slide template contract
- Outcome: The five templates load strictly, accept only their source kinds and split long content into a complete deck.
- Focused validation: `cargo nextest run -p acorn-export template`, including a property test that every content item is on a slide, in notes or in the report.
- Handoff: Freeze template IDs. DCK-05 follows.

## DCK-05 — Render a deck as one RevealJS file

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-04
- Exact write set: `crates/acorn-export/Cargo.toml`, `crates/acorn-export/src/deck/mod.rs`, `crates/acorn-export/src/deck/reveal/mod.rs`, `crates/acorn-export/src/deck/reveal/tests.rs`, `crates/acorn-export/assets/reveal/reveal.js`, `crates/acorn-export/assets/reveal/reveal.css`, `crates/acorn-export/assets/reveal/reset.css`, `crates/acorn-export/assets/reveal/notes.js`, `crates/acorn-export/assets/reveal/LICENSE`, `crates/acorn-export/assets/reveal/NOTICE.md`, `crates/acorn-export/assets/themes/base.css`, `crates/acorn-export/assets/themes/dark.css`, `crates/acorn-export/assets/themes/light.css`, `crates/acorn-export/assets/themes/uswds.css`
- Primary integration lock: deck HTML renderer
- Outcome: Any deck renders to deterministic, escaped HTML with a pinned runtime, CSP, notice, theme and optional notes.
- Focused validation: `cargo nextest run -p acorn-export reveal` for escaping, hashes, size limits, notes on and off, and repeat rendering; `make check-wasm`.
- Handoff: Record vendored hashes and the CSP. DCK-06 accepts the output.

## DCK-06 — Accept rendered decks in browsers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-05; Playwright Chromium, Firefox and WebKit installed
- Exact write set: `crates/acorn-export/examples/render_deck.rs`, `crates/acorn-web/scripts/deck-smoke.mjs`, `Makefile`
- Primary integration lock: CI/build
- Outcome: Example decks for all source kinds pass offline, navigation, hostile-content, speaker-view, narrow-screen, diagram image, contrast and Chromium print checks.
- Focused validation: Run the new deck smoke target. Record any WebKit limit instead of skipping it.
- Handoff: Repair defects as new phases. DCK-15 follows; it may also start after DCK-14.

## DCK-15 — Share one browser drawing step

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-14; serialize `main.rs` with MTH
- Exact write set: `crates/acorn-web/assets/diagram.js`, `crates/acorn-web/assets/diagram.test.mjs`, `crates/acorn-web/assets/pikchr.js`, `crates/acorn-web/assets/pikchr.test.mjs`, `crates/acorn-web/assets/mermaid.js`, `crates/acorn-web/assets/mermaid.test.mjs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/scripts/mermaid-smoke.mjs`
- Primary integration lock: browser diagram rendering
- Outcome: Plan details and decks draw through one function that returns valid, sized SVG or an error, reusing `mermaidImage` for Mermaid.
- Focused validation: The three asset tests; `mermaid-smoke.mjs`, extended with Pikchr and both `workflow-map` sources, loads the drawings as images in Chromium, Firefox and WebKit with a non-zero size; the web build and browser tests that `AGENTS.md` requires.
- Handoff: Record renderer versions and settings for the source hash. DCK-16 follows.

## DCK-16 — Add drawings to projects and plans in the workspace

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-15
- Exact write set: `crates/acorn-web/src/media.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/src/tests/media.rs`, `crates/acorn-web/src/tests/planning.rs`, `crates/acorn-schema/src/planning/plan.rs`, `crates/acorn-schema/src/planning/tests/mod.rs`
- Primary integration lock: workspace media and plan assets
- Outcome: One workspace update saves drawings with their owners, appends project media entries and associates `.wiki/_assets/diagrams/<plan path without .md>/` with its single-file plan.
- Focused validation: `cargo nextest run -p acorn-web media planning` and `cargo nextest run -p acorn-schema planning` for repeat saves, changed sources, unmarked files, lead image order, workspace limits and both plan layouts; validate the updated record.
- Handoff: Record how an updated project behaves in PDF and PowerPoint export. DCK-07 uses this update.

## DCK-07 — Load RevealJS and download decks in the browser

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-06 and DCK-16
- Exact write set: `Cargo.lock`, `crates/acorn-web/Cargo.toml`, `crates/acorn-web/scripts/stage-assets.py`, `crates/acorn-web/scripts/check-package.mjs`, `crates/acorn-web/assets/NOTICE.md`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/assets/scripts/load-deck-runtime.js`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/deck/mod.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/src/tests/deck.rs`
- Primary integration lock: browser asset pipeline
- Outcome: The browser draws and saves diagrams, builds a deck from workspace projects, plans and loaded images, fetches the runtime once from its own origin and downloads HTML.
- Focused validation: `cargo nextest run -p acorn-web deck`; `make web-check`; the build and browser-test steps of `make web-pages-check` without `web-stop`, as `AGENTS.md` describes; compare WASM size with the baseline.
- Handoff: Record the WASM size change. Return to the owner if it exceeds 100 KB compressed.

## DCK-08 — Add the presentation dialog and entry points

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-07; no concurrent edits to the listed UI files
- Exact write set: `crates/acorn-web/src/deck/mod.rs`, `crates/acorn-web/src/deck/dialog.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/planning/detail/panel.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/deck-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: browser workspace UI
- Outcome: People can create a presentation from Portfolio, project details and plan details with a keyboard-accessible dialog.
- Focused validation: Deck smoke coverage of all three entry points, reordering, incompatible templates, notes, the list of drawings to be saved, focus return and all workspace themes; the same web build and browser tests as DCK-07.
- Handoff: The browser feature is usable. DCK-09 and DCK-11 may follow.

## DCK-09 — Export project decks from the CLI

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-08; serialize export files with SEP and MUD
- Exact write set: `Cargo.lock`, `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/export/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/tests.rs`, `crates/acorn-cli/tests/registry/export.rs`, `CommandLineHelp.md`
- Primary integration lock: CLI syntax and generated help
- Outcome: `acorn export --format revealjs` writes one deck per project, or one combined deck, with bounded local images, current saved drawings and dry-run support. Other diagrams are reported as not drawn until DCK-17.
- Focused validation: `cargo nextest run -p acorn-cli revealjs`; the registry export tests; `make help-cli`.
- Handoff: Confirm a CLI deck matches the browser's bytes for a shared fixture.

## DCK-10 — Export plan and Epic decks from the CLI

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-09
- Exact write set: `crates/acorn-cli/src/commands/export/revealjs/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/wiki.rs`, `crates/acorn-cli/src/commands/export/revealjs/tests.rs`, `crates/acorn-cli/tests/registry/export.rs`
- Primary integration lock: CLI wiki source loading
- Outcome: A plan or Epic path under `.wiki` loads its wiki within the existing document limit and exports a deck.
- Focused validation: `cargo nextest run -p acorn-cli revealjs` with a file plan, folder plan, Epic, missing plan, oversized document and symlink case.
- Handoff: The loader stays private to export until another command needs it.

## DCK-17 — Draw and save diagrams from the CLI

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-10 and DCK-16
- Exact write set: `crates/acorn-cli/src/commands/export/revealjs/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/diagram.rs`, `crates/acorn-cli/src/commands/export/revealjs/tests.rs`, `crates/acorn-cli/tests/registry/export.rs`, `crates/acorn-cli/assets/diagrams/diagram.js`, `crates/acorn-cli/assets/diagrams/mermaid.min.js`, `crates/acorn-cli/assets/diagrams/mermaid.LICENSE`, `crates/acorn-cli/assets/diagrams/pikchr.js`, `crates/acorn-cli/assets/diagrams/pikchr.wasm`, `crates/acorn-cli/assets/diagrams/pikchr.LICENSE`, `crates/acorn-cli/assets/diagrams/NOTICE.md`
- Primary integration lock: CLI export
- Outcome: The CLI draws missing or stale diagrams in the PDF export browser with networking off, writes them beside their source, updates project media and embeds them.
- Focused validation: `cargo nextest run -p acorn-cli revealjs` for reuse, stale, dry-run, read-only, invalid-diagram and no-browser cases; a test that the renderer files match the browser's copies; PDF and PowerPoint export of an updated project.
- Handoff: Record the binary size change. Without a browser, current saved drawings still work and the others are reported. DCK-12 follows.

## DCK-11 — Save large decks from Desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-08
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/tests.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/effects.test.mjs`
- Primary integration lock: Desktop save command
- Outcome: Desktop saves a deck of up to 16 MiB through the native dialog; other text saves keep the 2 MiB limit.
- Focused validation: `cargo nextest run -p acorn-desktop commands` for limits, names and cancellation, then one observed native save.
- Handoff: Recheck the existing command permissions and test path before editing. Record native acceptance per operating system.

## DCK-12 — Document and accept the feature

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-08, DCK-11 and DCK-17
- Exact write set: `README.md`, `ARCHITECTURE.md`, `docs/src/SUMMARY.md`, `docs/src/concepts/presentations.md`, `docs/src/cli-reference/commands/export.md`, `crates/acorn-cli/assets/skills/acorn/references/browser.md`, `crates/acorn-cli/assets/skills/acorn/references/cli.md`
- Primary integration lock: documentation generation
- Outcome: People can find the sources, templates, printing steps, notes warning, saved drawings and limits, and all acceptance criteria have recorded evidence.
- Focused validation: `make lint`, `make test`, `make check-wasm` and the documentation build.
- Handoff: This completes the first version. DCK-13 is the only later phase.

## DCK-13 — Accept user-supplied slide templates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DCK-12
- Exact write set: `crates/acorn-export/src/deck/template/mod.rs`, `crates/acorn-export/src/deck/template/tests.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/tests.rs`, `crates/acorn-web/src/deck/dialog.rs`, `docs/src/concepts/presentations.md`, `CommandLineHelp.md`
- Primary integration lock: slide template contract
- Outcome: A person can use a local, versioned JSON slide template in the CLI or the dialog under the same strict rules as the built-in ones.
- Focused validation: Reject unknown fields, versions, layouts, duplicate IDs, oversized files and incompatible sources; render one valid custom template in both hosts.
- Handoff: Custom themes and logos need a separate decision.
