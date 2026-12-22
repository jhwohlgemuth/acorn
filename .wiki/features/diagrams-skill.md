---
type: Plan
title: "Publish a diagrams skill for consistent Pikchr and Mermaid diagrams"
description: "Turn .agents/skills/pikchr-diagram into the fourth ACORN-maintained skill, diagrams, with one presentation standard for Pikchr and Mermaid, Waza tests, a browser Skills tab, workspace Mermaid rendering and a Desktop archive."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: medium
package: [acorn-web, acorn-desktop, skills]
tags: [feature, skills, waza, pikchr, mermaid, diagrams, browser, desktop]
status: ready
execution: phased
phase_budget_hours: 5
---

# Goal

Make the repository's Pikchr diagram skill a maintained, published skill named `diagrams` that produces Pikchr and Mermaid diagrams with one consistent presentation: the same palette, ink, typography, role labelling, sizing, captions and accessibility rules whichever technology draws the diagram. It sits on the same footing as ACORN, Planning and Praxis: declared in the packaged catalog, checked by an offline Waza suite, shown with its own tab, workflows and diagram on the browser workspace Skills page, and downloadable as a hash-checked archive from the web app and Desktop.

The owner asked for this plan on 2026-12-21 and widened it the same day to add Mermaid and LaTeX beside Pikchr, with consistent presentation across them as the goal. After the first version merged (PR 19), the owner dropped LaTeX and renamed the skill from `figures` to `diagrams` (2026-12-21). Phase IDs keep the FIG prefix: they are stable.

# Current evidence

Inspected at `a5e836d` (clean tree) on 2026-12-21.

- **Skill source (FIG-01 done, 2026-12-21).** `.agents/skills/diagrams/` holds a router `SKILL.md` (name `diagrams`, about 426 tokens by a chars/4 estimate, so no `.waza.yaml` override), `references/style.md` (technology-neutral presentation standard), `references/pikchr.md` (Pikchr mapping, structure, rendering and acceptance), `references/examples.md` (unchanged Pikchr examples plus a labelled ACORN workflow roles example), the unchanged `assets/workflow-map.pikchr` and `assets/workflow-map.svg`, and `agents/openai.yaml` (display name "Diagrams", default prompt `$diagrams`). `check_files` from `scripts/package-skills.py` accepts the folder. Rendering `workflow-map.pikchr` with `mdbook-pikchr` reproduces the committed SVG element for element; `mdbook-pikchr` draws only the first statement of CRLF source, which `pikchr.md` now records. `.claude/skills` points at `.agents/skills`, so the rename reaches Claude Code with no second copy.
- **ACORN-specific rules.** `SKILL.md` says every ACORN CLI action belongs to DEVELOPER and uses the Sponsor Highlights workflow as its visual reference. Those rules suit this repository but would mislead users who download the skill for other projects.
- **Token limit.** `.waza.yaml` limits `SKILL.md` to 500 tokens by default and overrides only Planning and Praxis (1,500 each); the diagrams router fits the default. Waza was not available to confirm with `waza check`.
- **Catalog.** `scripts/package-skills.py` `SKILLS` declares `acorn`, `planning` and `praxis` and writes `target/skills/catalog.json` plus `<id>/SKILL.md`, `<id>/<id>-skill.zip` and `<id>/manifest.json`. `check_files` rejects dot-paths and links that leave the bundle; the skill's current links stay inside it. `scripts/skills-eval.py` derives its skill list from `SKILLS` and expects `tests/skills/<id>/{eval,routing,mock}.yaml` plus `graders/test_*.py`. `scripts/tests/test_package_skills.py` asserts the three IDs.
- **Waza suites.** `tests/skills/praxis/` (two eval tasks, routing, unrelated, mock wiring, `graders/state.py` with `test_state.py`) is the closest model: executor `copilot-sdk`, `inject_skill_body: true`, a credential-free `mock` executor run. Waza v0.42.5 is not installed in this container.
- **Browser.** `crates/acorn-web/src/util/constants/skills.rs` has `SKILLS: [(&str, &str, &str, &str); 3]`, one `Guide` per skill (`ACORN_GUIDE`, `PLANNING_GUIDE`, `PRAXIS_GUIDE`), `Guide::find` and `Guide::fragment_skill` with the three IDs. A `Guide` can carry a `Diagram` (landscape and portrait Pikchr sources), which the Skills page already renders with `PikchrDiagram`; Planning uses it. `crates/acorn-web/build.rs` copies the three skills' generated files and watches their source folders. `assets/effects.js` `SKILL_IDS` must match the catalog exactly (`verifySkillCatalog` rejects a different count). `ui.rs` About copy, `src/skill/tests/mod.rs`, `assets/effects.test.mjs`, `scripts/planning-closeout-smoke.mjs` and the `acorn-web` README name three skills.
- **Desktop.** `crates/acorn-desktop/build.rs` copies three archives into `OUT_DIR`; `src/commands.rs` `save_skill_archive` matches three IDs. `release/contract.md`, the README and `acceptance/capability-matrix.md` and `abw-checklist.md` name three skills.
- **Catalog (FIG-02 done, 2026-12-21).** `scripts/package-skills.py` declares `diagrams` between `acorn` and `planning`; `target/skills/catalog.json` lists four skills and `target/skills/diagrams/` holds `SKILL.md`, `diagrams-skill.zip` (68,426 bytes, SHA-256 `8492510c37886d9e9962961ac148ad805f0eb6d65e7570e32bc09f1cfde1ba0e` from an uncommitted tree, so the committed hash will differ) and `manifest.json`. Declaring a fourth skill alone would have broken two consumers, so the owner widened FIG-02 (2026-12-21): `assets/effects.js` `SKILL_IDS` now lists `diagrams`, because `verifySkillCatalog` rejects a catalog whose count differs, and `scripts/skills-eval.py` skips a declared skill until `tests/skills/<id>/eval.yaml` exists, printing a notice, so skill CI keeps passing until FIG-03 adds the suite. `.github/workflows/skills.yml` and `.gitlab-ci.yml` `.skill-paths` watch `.agents/skills/diagrams/`. `package-skills.py` and `--check`, the script unit tests (one pre-existing Windows symlink-privilege error in `test_package_acorn_skill.py` aside) and `effects.test.mjs` pass. Desktop embeds only the three older archives until FIG-05; the browser has no Diagrams tab until FIG-04.
- **Mermaid in the workspace (FIG-10 done, 2026-12-21).** Plan Markdown now draws `mermaid` fences through `MermaidDiagram` in `src/planning/detail/render.rs` and `assets/mermaid.js`, which lazy-loads `assets/vendor/mermaid/mermaid.min.js` (an unchanged copy of `docs/mermaid.min.js`, Mermaid 11.6.0, 2,669,619 bytes; SHA-256 in `assets/NOTICE.md`; license in `assets/vendor/mermaid.LICENSE`) in strict security mode with the shared theme, one diagram at a time, as an `<img>` of the SVG with the source one disclosure away. Dark themes invert the finished image in CSS; the diagram CSS rules are shared with Pikchr. The loader adds 6 KB to every page. A Playwright capture at `/acorn/` of `rads-ontology-reasoning.md` drew all five Mermaid fences in light and dark themes with no page errors; the library was fetched once, only after that plan opened, and not for a plan without a Mermaid fence. `node --test` on `mermaid.test.mjs` and `pikchr.test.mjs`, `cargo nextest run -p acorn-web planning` (82 tests), clippy and `make web-pages` plus `make web-test-pages` at `/acorn` pass. The capture was not repeated at the root base path.
- **Mermaid today.** The mdBook uses `mdbook-mermaid` 0.17.0 (`docs/book.toml` `[preprocessor.mermaid]`) with a vendored `docs/mermaid.min.js` (Mermaid 11.6.0, 2.7 MB) and `docs/mermaid-init.js`. Plans already use `mermaid` fences (`.wiki/features/rads-ontology-reasoning.md`, `.wiki/refactors/blaze-development-pilot/development-loop.md`), but the browser plan detail (`crates/acorn-web/src/planning/detail/render.rs`) draws only `pikchr` fences and shows every other fence, Mermaid included, as a code block. `acorn-web` vendors no Mermaid. `.github/instructions/mermaid.instructions.md` is a Copilot-only guide to the Mermaid VS Code extension, with no ACORN style.
- **Mermaid reference (FIG-07 done, 2026-12-21).** `references/mermaid.md` maps every `style.md` value to Mermaid 11 (a first-line `%%{init}%%` block with the `base` theme, `fontFamily` set both at the top level and in `themeVariables`, one `classDef` per role with the badge colour as the border, role name first in HTML labels, solid and dashed links styled by index) and names `mmdc`, `mdbook-mermaid` and GitHub/GitLab Markdown with their limits. `assets/workflow-map.mmd` redraws the workflow map; `assets/workflow-map-mermaid.svg` (24 KB) is its Mermaid 11.6.0 render from `docs/mermaid.min.js` in headless Chromium under a host `dark` theme, which the init block overrides. Side by side with `workflow-map.svg` it uses the same ink, palette, sans-serif font and connector meaning. Found while rendering: Markdown-string labels clip bold text, a `themeVariables`-only font falls back to serif, and `linkStyle default` colours every arrowhead green; the reference avoids all three. Parity gaps Mermaid cannot close: automatic layout (one row, not the Pikchr rows), no role badge separate from the block, and no NEW oval (NEW is bold label text). GitHub and GitLab rendering of the init block was not checked, because that needs publishing a test page; FIG-06 or the owner should check it on a real page.
- **Pikchr in the browser.** `assets/pikchr.js` draws `pikchr` fences with the vendored WebAssembly build as an `<img>` of the SVG, inverts colours on dark themes and keeps the source one disclosure away (`PikchrDiagram`).
- **CI.** `.github/workflows/skills.yml`, `.github/workflows/acorn-web-pages.yml` and `.gitlab-ci.yml` (`.skill-paths`) list each skill's source folder in their path filters. `CONTRIBUTING.md` says "The three declared skills".

# Boundary and design

- **Name (owner decision, 2026-12-21).** The skill ID, folder and front-matter `name` become `diagrams` (`.agents/skills/diagrams/`); the tab label is "Diagrams". Invocation becomes `$diagrams` / `/diagrams`. No alias for `pikchr-diagram` is kept: it was never published.
- **Scope (owner decisions, 2026-12-21).** Pikchr and Mermaid, with consistent presentation as the goal. LaTeX was added and then dropped. `SKILL.md` becomes a short router: a technology-neutral presentation standard in `references/style.md`, then one reference per technology (`references/pikchr.md`, `references/mermaid.md`), so another diagram technology can later be added as its own reference. Math notation, quantitative plots and screenshot editing stay out of scope.
- **No Pikchr regression (owner requirement, 2026-12-21).** The rename and the new technologies must not weaken what the Pikchr skill does today. Every current rule moves, none is dropped or loosened: the process-description steps, the role and NEW callout rules, the palette and sizes, connector routing and layering, rendering and distribution, and the full visual-acceptance checklist. The ACORN role rules become a labelled example but keep their wording, and `examples.md`, `workflow-map.pikchr` and `workflow-map.svg` stay byte-for-byte unless a rule requires an edit. Trimming `SKILL.md` for the token limit means moving text into references, never deleting it. Shared values move to `style.md` only where they apply unchanged to Pikchr.
- **Choosing a technology.** Pikchr for laid-out process maps where placement matters (role badges, routed arrows, NEW callouts); Mermaid where the layout can be automatic or the destination renders Mermaid natively (sequence, state, class, Gantt, simple flowcharts, GitHub and GitLab Markdown). The router states this choice; a diagram is never drawn twice in two technologies except as a reference example.
- **One presentation standard.** `references/style.md` owns the values every technology uses: white background, body ink `0x183C43`, the four role block/badge fill pairs, solid `0x00662C` and dashed `0x506A70` connectors, Arial/Helvetica/sans-serif text, role text that never depends on colour alone, a caption that says how to read the diagram, alt text, a minimum legible size at the destination, and dark-theme behaviour. Each technology reference maps those values to its own syntax: explicit Pikchr attributes, and a Mermaid `%%{init}%%` block with the `base` theme, `themeVariables` and one `classDef` per role (Mermaid cannot draw separate role badges, so the role name leads the node label).
- **Shared reference diagram.** The Pikchr `assets/workflow-map.pikchr` stays the primary example. `assets/workflow-map.mmd` draws the same process in Mermaid to show the mapping. Both render with the same ink, palette and caption style.
- **Workspace rendering.** Plan Markdown in the browser draws `mermaid` fences with a lazy-loaded, vendored Mermaid that is fetched only when a page holds a Mermaid fence, in `securityLevel: "strict"` with the shared theme, shown as an `<img>` of the SVG like Pikchr, with the source one disclosure away.
- **Portable rules.** The ACORN role assignments (DEVELOPER for CLI actions, DEV / REVIEWER) and the Sponsor Highlights reference become a labelled worked example in `references/examples.md`. The general rule stays: name the real actor for each step.
- **Token budget.** Keep `SKILL.md` within the 500-token default if the router shape allows it; otherwise add a `.waza.yaml` override no larger than the Planning and Praxis ones.
- **Browser page.** A `DIAGRAMS_GUIDE` with categories Create, Revise, Render and Review, workflows that each copy one `$diagrams` prompt, the skill's commitments (editable source is the authority, roles labelled in text as well as colour, verify the rendered output) and a `Diagram` drawn from the skill's own `assets/workflow-map.pikchr`. The landscape source is that file; a portrait variant is added under `assets/` only if the landscape layout is unreadable in a narrow panel.
- **Packaging.** The manifest follows Planning and Praxis (`compatibility.agents`, no rubric). Nothing in the skill runs on install.
- **Out of scope.** LaTeX and math notation (dropped by the owner), other figure kinds (charts, raster illustrations, SVG authoring), a server-side renderer for any technology, Mermaid in Desktop-only views beyond the shared web UI, and changing the Planning diagram. The Copilot Mermaid instructions file stays as is; FIG-06 points it at the skill's style reference.

# Dependencies and acceptance

FIG-01 settled the name, folder and shared presentation standard that every later phase reads. FIG-07 added the Mermaid reference. FIG-02 declared the skill in the catalog, with the browser ID list and a CI gate that waits for the Waza suite. FIG-03 (Waza suite for Pikchr) and FIG-05 (Desktop archive) need FIG-02. FIG-09 extends the Waza suite to Mermaid. FIG-04 (Skills tab) needs the catalog and both references. FIG-10 drew Mermaid fences in the workspace. FIG-06 updates the repository pointers and runs the combined checks last.

The catalog edit in FIG-02 claims the Skill bundle and evaluation lock. FIG-04 edits `ui.rs` only in the About paragraph, so it does not need the browser Review and Format controls lock.

Acceptance: every rule of the former Pikchr skill is present and no weaker (FIG-01 inventory, kept in its PR description), and the Pikchr Waza tasks keep passing after the Mermaid additions; `make skills-check` and `make skills-test` pass with four skills, including Mermaid tasks; the reference diagram rendered by Pikchr and by Mermaid uses the same palette, ink, fonts and caption style when inspected side by side; the browser Skills page shows a Diagrams tab whose workflows copy `$diagrams` prompts, whose diagram renders, and whose download matches the catalog hash at `/` and `/acorn/`; plan Markdown in the workspace draws `pikchr` and `mermaid` fences in light and dark themes without fetching Mermaid on pages that have none; Desktop saves the same archive through `save_skill_archive`.

# Validation

Render each reference diagram with the renderer named in its reference and inspect the captures side by side. Run `python3 scripts/package-skills.py` and `--check`, `python3 -m unittest discover -s scripts/tests`, `make skill-test SKILL=diagrams` with Waza v0.42.5, `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `node crates/acorn-web/scripts/planning-closeout-smoke.mjs` at both base paths, `cargo check -p acorn-desktop` and the focused Desktop command tests, then inspect a capture of the Diagrams tab.

# Execution phases

## FIG-03 — Add the diagrams Waza suite

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `scripts/tests/test_skills_eval.py` (drop the diagrams exception from `test_every_declared_skill_except_diagrams_has_a_suite`), `tests/skills/diagrams/eval.yaml`, `tests/skills/diagrams/routing.yaml`, `tests/skills/diagrams/mock.yaml`, `tests/skills/diagrams/tasks/create-workflow.yaml`, `tests/skills/diagrams/tasks/revise-source.yaml`, `tests/skills/diagrams/tasks/routing.yaml`, `tests/skills/diagrams/tasks/unrelated.yaml`, `tests/skills/diagrams/tasks/mock-wiring.yaml`, `tests/skills/diagrams/graders/state.py`, `tests/skills/diagrams/graders/test_state.py`
- Primary integration lock: `tests/skills/diagrams/`
- Outcome: An offline suite modelled on Praxis: eval tasks that create a role-labelled workflow diagram and revise an existing `.pikchr` while keeping it the source of truth; a routing task and an unrelated task (a quantitative chart request must not route here); a credential-free mock-wiring task. The grader checks the produced `.pikchr` for named blocks, role badge text, palette colours, explicit-unit stroke thickness, arrows attached to anchors and, where asked, a NEW ellipse.
- Focused validation: `python3 -m unittest discover -s tests/skills/diagrams/graders -p 'test_*.py'`, then `make skill-test SKILL=diagrams` with Waza v0.42.5 (spec verify, preflight, mock run).
- Handoff: Record which graders pass on the mock run; model-backed runs (`make skill-test-real SKILL=diagrams`) stay owner-initiated.

## FIG-04 — Add the Diagrams tab to the browser Skills page

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/src/util/constants/skills.rs`, `crates/acorn-web/build.rs`, `crates/acorn-web/src/skill/tests/mod.rs`, `crates/acorn-web/src/ui.rs` (About skills paragraph only), `crates/acorn-web/scripts/planning-closeout-smoke.mjs`, `crates/acorn-web/README.md`, `.github/workflows/acorn-web-pages.yml`, `.agents/skills/diagrams/assets/workflow-map-portrait.pikchr` (only if needed)
- Primary integration lock: browser Skills route
- Outcome: `SKILLS` has four entries, `DIAGRAMS_GUIDE` supplies categories, workflows (including Mermaid prompts), `pikchr` and `mermaid` topics, commitments and the workflow-map diagram, `Guide::find` and `fragment_skill` know `diagrams`, and the tab downloads the hash-checked archive.
- Focused validation: `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `planning-closeout-smoke.mjs` at `/` and `/acorn/`, and a captured screenshot of the Diagrams tab in light and dark themes.
- Handoff: Record the capture paths.

## FIG-05 — Save the diagrams archive from Desktop

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/src/commands.rs` (`save_skill_archive`), `crates/acorn-web/scripts/desktop-chat-smoke.mjs` (skills section), `crates/acorn-desktop/release/contract.md`, `crates/acorn-desktop/README.md`
- Primary integration lock: Desktop skill archive command
- Outcome: Desktop embeds the diagrams archive and saves it after the same catalog hash check as the other three; release contract and README list four bundled skills.
- Focused validation: `cargo check -p acorn-desktop`, focused `cargo test -p acorn-desktop` command tests, and the skills section of `desktop-chat-smoke.mjs`.
- Handoff: Native Save acceptance stays under ABW; note it in `acceptance/capability-matrix.md` in FIG-06.

## FIG-06 — Update repository pointers and run the combined checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-04, FIG-05, FIG-09
- Exact write set: `AGENTS.md` (skills table), `ARCHITECTURE.md` (skills sentence), `.github/instructions/mermaid.instructions.md` (one pointer to `references/style.md`), `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, this plan and its index entries
- Primary integration lock: Skill bundle and evaluation
- Outcome: AGENTS.md routes diagram work (Pikchr, Mermaid) to `diagrams`, the Copilot Mermaid instructions point at the shared style, the acceptance documents list four skills, `make skills-check` and `make skills-test` pass, and this plan is retired.
- Focused validation: `make skills-check`, `make skills-test`, `python3 .agents/skills/planning/scripts/validate_wiki.py .`.
- Handoff: Retire the plan and remove its index, network and lane rows.

## FIG-09 — Extend the Waza suite to Mermaid

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-03
- Exact write set: `tests/skills/diagrams/eval.yaml`, `tests/skills/diagrams/routing.yaml`, `tests/skills/diagrams/tasks/mermaid-sequence.yaml` (new), `tests/skills/diagrams/tasks/choose-technology.yaml` (new), `tests/skills/diagrams/graders/state.py`, `tests/skills/diagrams/graders/test_state.py`
- Primary integration lock: `tests/skills/diagrams/`
- Outcome: Tasks that ask for a Mermaid sequence diagram and for a diagram where the skill must pick the technology. The grader checks Mermaid output for the init block, the shared palette and a `classDef` per role; the choose-technology task checks the chosen format.
- Focused validation: `python3 -m unittest discover -s tests/skills/diagrams/graders -p 'test_*.py'`, then `make skill-test SKILL=diagrams`.
- Handoff: Record grader coverage per technology.

