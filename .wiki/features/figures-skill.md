---
type: Plan
title: "Publish a figures skill for consistent Pikchr, Mermaid and LaTeX figures"
description: "Turn .agents/skills/pikchr-diagram into the fourth ACORN-maintained skill, figures, with one presentation standard for Pikchr, Mermaid and LaTeX, Waza tests, a browser Skills tab, workspace rendering and a Desktop archive."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: medium
package: [acorn-web, acorn-desktop, skills]
tags: [feature, skills, waza, pikchr, mermaid, latex, katex, figures, browser, desktop]
status: ready
execution: phased
phase_budget_hours: 5
---

# Goal

Make the repository's Pikchr diagram skill a maintained, published skill named `figures` that produces Pikchr diagrams, Mermaid diagrams and LaTeX math with one consistent presentation: the same palette, ink, typography, role labelling, sizing, captions and accessibility rules whichever technology draws the figure. It sits on the same footing as ACORN, Planning and Praxis: declared in the packaged catalog, checked by an offline Waza suite, shown with its own tab, workflows and diagram on the browser workspace Skills page, and downloadable as a hash-checked archive from the web app and Desktop.

The owner asked for this plan on 2026-12-21 and widened it the same day to add Mermaid and LaTeX beside Pikchr, with consistent presentation across them as the goal.

# Current evidence

Inspected at `a5e836d` (clean tree) on 2026-12-21.

- **Skill source.** `.agents/skills/pikchr-diagram/` holds `SKILL.md` (name `pikchr-diagram`, 1,240 words), `references/examples.md`, `assets/workflow-map.pikchr`, `assets/workflow-map.svg` and `agents/openai.yaml` (display name "Pikchr Diagrams", default prompt `$pikchr-diagram`). `.claude/skills` is a symlink to `.agents/skills`, so a rename reaches Claude Code with no second copy. No other file names `pikchr-diagram`. It was added in `0621854`.
- **ACORN-specific rules.** `SKILL.md` says every ACORN CLI action belongs to DEVELOPER and uses the Sponsor Highlights workflow as its visual reference. Those rules suit this repository but would mislead users who download the skill for other projects.
- **Token limit.** `.waza.yaml` limits `SKILL.md` to 500 tokens by default and overrides only Planning and Praxis (1,500 each). At 1,240 words the current `SKILL.md` would fail `waza check` without trimming or an override.
- **Catalog.** `scripts/package-skills.py` `SKILLS` declares `acorn`, `planning` and `praxis` and writes `target/skills/catalog.json` plus `<id>/SKILL.md`, `<id>/<id>-skill.zip` and `<id>/manifest.json`. `check_files` rejects dot-paths and links that leave the bundle; the skill's current links stay inside it. `scripts/skills-eval.py` derives its skill list from `SKILLS` and expects `tests/skills/<id>/{eval,routing,mock}.yaml` plus `graders/test_*.py`. `scripts/tests/test_package_skills.py` asserts the three IDs.
- **Waza suites.** `tests/skills/praxis/` (two eval tasks, routing, unrelated, mock wiring, `graders/state.py` with `test_state.py`) is the closest model: executor `copilot-sdk`, `inject_skill_body: true`, a credential-free `mock` executor run. Waza v0.42.5 is not installed in this container.
- **Browser.** `crates/acorn-web/src/util/constants/skills.rs` has `SKILLS: [(&str, &str, &str, &str); 3]`, one `Guide` per skill (`ACORN_GUIDE`, `PLANNING_GUIDE`, `PRAXIS_GUIDE`), `Guide::find` and `Guide::fragment_skill` with the three IDs. A `Guide` can carry a `Diagram` (landscape and portrait Pikchr sources), which the Skills page already renders with `PikchrDiagram`; Planning uses it. `crates/acorn-web/build.rs` copies the three skills' generated files and watches their source folders. `assets/effects.js` `SKILL_IDS` must match the catalog exactly (`verifySkillCatalog` rejects a different count). `ui.rs` About copy, `src/skill/tests/mod.rs`, `assets/effects.test.mjs`, `scripts/planning-closeout-smoke.mjs` and the `acorn-web` README name three skills.
- **Desktop.** `crates/acorn-desktop/build.rs` copies three archives into `OUT_DIR`; `src/commands.rs` `save_skill_archive` matches three IDs. `release/contract.md`, the README and `acceptance/capability-matrix.md` and `abw-checklist.md` name three skills.
- **Mermaid today.** The mdBook uses `mdbook-mermaid` 0.17.0 (`docs/book.toml` `[preprocessor.mermaid]`) with a vendored `docs/mermaid.min.js` (Mermaid 11.6.0, 2.7 MB) and `docs/mermaid-init.js`. Plans already use `mermaid` fences (`.wiki/features/rads-ontology-reasoning.md`, `.wiki/refactors/blaze-development-pilot/development-loop.md`), but the browser plan detail (`crates/acorn-web/src/planning/detail/render.rs`) draws only `pikchr` fences and shows every other fence, Mermaid included, as a code block. `acorn-web` vendors no Mermaid. `.github/instructions/mermaid.instructions.md` is a Copilot-only guide to the Mermaid VS Code extension, with no ACORN style.
- **LaTeX today.** `acorn-web` vendors KaTeX 0.19.1 (`assets/vendor/katex.min.js`), lazy-loaded by `assets/complexity-math.js` and rendered as MathML for Big-O expressions only (`acorn-core` `big_o/latex.rs` produces the LaTeX). The mdBook sets `mathjax-support = true`. Plan Markdown has no math rendering.
- **Pikchr in the browser.** `assets/pikchr.js` draws `pikchr` fences with the vendored WebAssembly build as an `<img>` of the SVG, inverts colours on dark themes and keeps the source one disclosure away (`PikchrDiagram`).
- **CI.** `.github/workflows/skills.yml`, `.github/workflows/acorn-web-pages.yml` and `.gitlab-ci.yml` (`.skill-paths`) list each skill's source folder in their path filters. `CONTRIBUTING.md` says "The three declared skills".

# Boundary and design

- **Name.** The skill ID, folder and front-matter `name` become `figures` (`.agents/skills/figures/`); the tab label is "Figures". Invocation becomes `$figures` / `/figures`. No alias for `pikchr-diagram` is kept: it was never published.
- **Scope (owner decisions, 2026-12-21).** The owner first chose Pikchr only with room to grow, then widened the scope to Pikchr, Mermaid and LaTeX with consistent presentation as the goal. `SKILL.md` becomes a short router: a technology-neutral presentation standard in `references/style.md`, then one reference per technology (`references/pikchr.md`, `references/mermaid.md`, `references/latex.md`). Quantitative plots and screenshot editing stay out of scope.
- **No Pikchr regression (owner requirement, 2026-12-21).** The rename and the new technologies must not weaken what the Pikchr skill does today. Every current rule moves, none is dropped or loosened: the process-description steps, the role and NEW callout rules, the palette and sizes, connector routing and layering, rendering and distribution, and the full visual-acceptance checklist. The ACORN role rules become a labelled example but keep their wording, and `examples.md`, `workflow-map.pikchr` and `workflow-map.svg` stay byte-for-byte unless a rule requires an edit. Trimming `SKILL.md` for the token limit means moving text into references, never deleting it. Shared values move to `style.md` only where they apply unchanged to Pikchr.
- **Choosing a technology.** Pikchr for laid-out process maps where placement matters (role badges, routed arrows, NEW callouts); Mermaid where the layout can be automatic or the destination renders Mermaid natively (sequence, state, class, Gantt, simple flowcharts, GitHub and GitLab Markdown); LaTeX for mathematical notation. The router states this choice; a figure is never drawn twice in two technologies except as a reference example.
- **One presentation standard.** `references/style.md` owns the values every technology uses: white background, body ink `0x183C43`, the four role block/badge fill pairs, solid `0x00662C` and dashed `0x506A70` connectors, Arial/Helvetica/sans-serif text, role text that never depends on colour alone, a caption that says how to read the figure, alt text, a minimum legible size at the destination, and dark-theme behaviour. Each technology reference maps those values to its own syntax: explicit Pikchr attributes; a Mermaid `%%{init}%%` block with the `base` theme, `themeVariables` and one `classDef` per role (Mermaid cannot draw separate role badges, so the role name leads the node label); and LaTeX through KaTeX options and a `\color` value equal to the body ink.
- **LaTeX meaning (recommended, pending owner confirmation).** LaTeX means math notation (inline and display equations) in the subset KaTeX renders, which the mdBook's MathJax also renders. TikZ and other full-LaTeX diagram packages need a TeX installation that neither the browser nor the book has, so they stay out of scope.
- **Shared reference figure.** The Pikchr `assets/workflow-map.pikchr` stays the primary example. `assets/workflow-map.mmd` draws the same process in Mermaid to show the mapping, and `assets/equations.tex` holds a short set of display equations. All three render with the same ink, palette and caption style.
- **Workspace rendering.** Plan Markdown in the browser draws `mermaid` fences with a lazy-loaded, vendored Mermaid that is fetched only when a page holds a Mermaid fence, in `securityLevel: "strict"` with the shared theme, shown as an `<img>` of the SVG like Pikchr, with the source one disclosure away. Plan Markdown draws `math` and `latex` fences with the vendored KaTeX (MathML output, `trust: false`). Inline `$…$` math is not parsed: dollar signs are common in plan text.
- **Portable rules.** The ACORN role assignments (DEVELOPER for CLI actions, DEV / REVIEWER) and the Sponsor Highlights reference become a labelled worked example in `references/examples.md`. The general rule stays: name the real actor for each step.
- **Token budget.** Keep `SKILL.md` within the 500-token default if the router shape allows it; otherwise add a `.waza.yaml` override no larger than the Planning and Praxis ones.
- **Browser page.** A `FIGURES_GUIDE` with categories Create, Revise, Render and Review, workflows that each copy one `$figures` prompt, the skill's commitments (editable source is the authority, roles labelled in text as well as colour, verify the rendered output) and a `Diagram` drawn from the skill's own `assets/workflow-map.pikchr`. The landscape source is that file; a portrait variant is added under `assets/` only if the landscape layout is unreadable in a narrow panel.
- **Packaging.** The manifest follows Planning and Praxis (`compatibility.agents`, no rubric). Nothing in the skill runs on install.
- **Out of scope.** Other figure kinds (charts, raster illustrations, SVG authoring), TikZ, a server-side renderer for any technology, inline `$…$` math, Mermaid in Desktop-only views beyond the shared web UI, and changing the Planning diagram. The Copilot Mermaid instructions file stays as is; FIG-06 points it at the skill's style reference.

# Dependencies and acceptance

FIG-01 settles the name, folder and shared presentation standard that every later phase reads. FIG-07 (Mermaid reference) and FIG-08 (LaTeX reference) follow it and can run in parallel with FIG-02, which declares the skill in the catalog. FIG-03 (Waza suite for Pikchr) and FIG-05 (Desktop archive) need FIG-02. FIG-09 extends the Waza suite to Mermaid and LaTeX. FIG-04 (Skills tab) needs the catalog and all three references. FIG-10 (Mermaid fences) and FIG-11 (math fences) in the workspace both edit plan Markdown rendering, so they serialize. FIG-06 updates the repository pointers and runs the combined checks last.

The catalog edit in FIG-02 claims the Skill bundle and evaluation lock. FIG-04 edits `ui.rs` only in the About paragraph, so it does not need the browser Review and Format controls lock.

Acceptance: every rule of the current Pikchr skill is present and no weaker (FIG-01 inventory), and the Pikchr Waza tasks keep passing after the Mermaid and LaTeX additions; `make skills-check` and `make skills-test` pass with four skills, including Mermaid and LaTeX tasks; the reference figure rendered by Pikchr and by Mermaid uses the same palette, ink, fonts and caption style when inspected side by side, and the equations use the same ink and font size; the browser Skills page shows a Figures tab whose workflows copy `$figures` prompts, whose diagram renders, and whose download matches the catalog hash at `/` and `/acorn/`; plan Markdown in the workspace draws `pikchr`, `mermaid` and `math` fences in light and dark themes without fetching Mermaid on pages that have none; Desktop saves the same archive through `save_skill_archive`.

# Validation

Render each reference figure with the renderer named in its reference and inspect the captures side by side. Run `python3 scripts/package-skills.py` and `--check`, `python3 -m unittest discover -s scripts/tests`, `make skill-test SKILL=figures` with Waza v0.42.5, `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `node crates/acorn-web/scripts/planning-closeout-smoke.mjs` at both base paths, `cargo check -p acorn-desktop` and the focused Desktop command tests, then inspect a capture of the Figures tab.

# Execution phases

## FIG-01 — Rename and restructure the skill as figures

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `git mv .agents/skills/pikchr-diagram .agents/skills/figures`; `.agents/skills/figures/SKILL.md`, `.agents/skills/figures/references/style.md` (new), `.agents/skills/figures/references/pikchr.md` (new), `.agents/skills/figures/references/examples.md`, `.agents/skills/figures/agents/openai.yaml`, `.waza.yaml` (only if an override is needed)
- Primary integration lock: figures skill source
- Outcome: The skill is named `figures`; `SKILL.md` routes by technology; the technology-neutral presentation standard (palette, ink, typography, roles, captions, alt text, sizes, dark theme) lives in `references/style.md` and the Pikchr mapping, structure, rendering and acceptance rules in `references/pikchr.md`; ACORN-only role rules live in a labelled example; every relative link resolves inside the folder.
- Focused validation: a rule inventory listing every instruction in the current `pikchr-diagram/SKILL.md` and where it now lives, with none missing or weakened; `waza check .agents/skills/figures` (or, without Waza, a token count of `SKILL.md` and `check_files` from `scripts/package-skills.py` on the folder); render `assets/workflow-map.pikchr` and each example block and confirm the SVGs match the current ones.
- Handoff: Keep the rule inventory in the PR description; record the final description and token count; FIG-02, FIG-07 and FIG-08 become ready.

## FIG-02 — Declare figures in the skill catalog

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-01
- Exact write set: `scripts/package-skills.py`, `scripts/tests/test_package_skills.py`, `scripts/tests/test_skills_eval.py`, `.github/workflows/skills.yml`, `.gitlab-ci.yml` (`.skill-paths`), `CONTRIBUTING.md` (agent skill evaluations)
- Primary integration lock: Skill bundle and evaluation
- Outcome: `target/skills/` contains a deterministic `figures/` definition, archive and manifest, `catalog.json` lists four skills in order, and skill CI runs when the figures folder changes.
- Focused validation: `python3 scripts/package-skills.py`, `python3 scripts/package-skills.py --check`, `python3 -m unittest discover -s scripts/tests -p 'test_*.py'`.
- Handoff: Record the archive size and hash; FIG-03, FIG-04 and FIG-05 become ready.

## FIG-03 — Add the figures Waza suite

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-02
- Exact write set: `tests/skills/figures/eval.yaml`, `tests/skills/figures/routing.yaml`, `tests/skills/figures/mock.yaml`, `tests/skills/figures/tasks/create-workflow.yaml`, `tests/skills/figures/tasks/revise-source.yaml`, `tests/skills/figures/tasks/routing.yaml`, `tests/skills/figures/tasks/unrelated.yaml`, `tests/skills/figures/tasks/mock-wiring.yaml`, `tests/skills/figures/graders/state.py`, `tests/skills/figures/graders/test_state.py`
- Primary integration lock: `tests/skills/figures/`
- Outcome: An offline suite modelled on Praxis: eval tasks that create a role-labelled workflow diagram and revise an existing `.pikchr` while keeping it the source of truth; a routing task and an unrelated task (a quantitative chart request must not route here); a credential-free mock-wiring task. The grader checks the produced `.pikchr` for named blocks, role badge text, palette colours, explicit-unit stroke thickness, arrows attached to anchors and, where asked, a NEW ellipse.
- Focused validation: `python3 -m unittest discover -s tests/skills/figures/graders -p 'test_*.py'`, then `make skill-test SKILL=figures` with Waza v0.42.5 (spec verify, preflight, mock run).
- Handoff: Record which graders pass on the mock run; model-backed runs (`make skill-test-real SKILL=figures`) stay owner-initiated.

## FIG-04 — Add the Figures tab to the browser Skills page

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-02, FIG-07, FIG-08
- Exact write set: `crates/acorn-web/src/util/constants/skills.rs`, `crates/acorn-web/build.rs`, `crates/acorn-web/src/skill/tests/mod.rs`, `crates/acorn-web/src/ui.rs` (About skills paragraph only), `crates/acorn-web/assets/effects.js` (`SKILL_IDS`), `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/scripts/planning-closeout-smoke.mjs`, `crates/acorn-web/README.md`, `.github/workflows/acorn-web-pages.yml`, `.agents/skills/figures/assets/workflow-map-portrait.pikchr` (only if needed)
- Primary integration lock: browser Skills route
- Outcome: `SKILLS` has four entries, `FIGURES_GUIDE` supplies categories, workflows (including Mermaid and LaTeX prompts), `pikchr`, `mermaid` and `latex` topics, commitments and the workflow-map diagram, `Guide::find` and `fragment_skill` know `figures`, and the tab downloads the hash-checked archive.
- Focused validation: `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `planning-closeout-smoke.mjs` at `/` and `/acorn/`, and a captured screenshot of the Figures tab in light and dark themes.
- Handoff: Record the capture paths.

## FIG-05 — Save the figures archive from Desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-02
- Exact write set: `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/src/commands.rs` (`save_skill_archive`), `crates/acorn-web/scripts/desktop-chat-smoke.mjs` (skills section), `crates/acorn-desktop/release/contract.md`, `crates/acorn-desktop/README.md`
- Primary integration lock: Desktop skill archive command
- Outcome: Desktop embeds the figures archive and saves it after the same catalog hash check as the other three; release contract and README list four bundled skills.
- Focused validation: `cargo check -p acorn-desktop`, focused `cargo test -p acorn-desktop` command tests, and the skills section of `desktop-chat-smoke.mjs`.
- Handoff: Native Save acceptance stays under ABW; note it in `acceptance/capability-matrix.md` in FIG-06.

## FIG-06 — Update repository pointers and run the combined checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-04, FIG-05, FIG-09, FIG-10, FIG-11
- Exact write set: `AGENTS.md` (skills table), `ARCHITECTURE.md` (skills sentence), `.github/instructions/mermaid.instructions.md` (one pointer to `references/style.md`), `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, this plan and its index entries
- Primary integration lock: Skill bundle and evaluation
- Outcome: AGENTS.md routes figure work (Pikchr, Mermaid, LaTeX) to `figures`, the Copilot Mermaid instructions point at the shared style, the acceptance documents list four skills, `make skills-check` and `make skills-test` pass, and this plan is retired.
- Focused validation: `make skills-check`, `make skills-test`, `python3 .agents/skills/planning/scripts/validate_wiki.py .`.
- Handoff: Retire the plan and remove its index, network and lane rows.

## FIG-07 — Add the Mermaid reference

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-01
- Exact write set: `.agents/skills/figures/references/mermaid.md` (new), `.agents/skills/figures/assets/workflow-map.mmd` (new), `.agents/skills/figures/assets/workflow-map-mermaid.svg` (new), `.agents/skills/figures/SKILL.md` (router line only)
- Primary integration lock: figures skill source
- Outcome: A Mermaid reference that maps every `style.md` value to Mermaid 11 syntax (an `%%{init}%%` block with the `base` theme and `themeVariables`, one `classDef` per role, role name first in each label, solid and dashed link styles), says when to prefer Mermaid over Pikchr, names portable renderers (mermaid-cli, `mdbook-mermaid`, GitHub and GitLab Markdown) and their limits, and redraws the reference workflow map in Mermaid.
- Focused validation: render `workflow-map.mmd` with the Mermaid 11.6.0 build in `docs/mermaid.min.js` in headless Chromium and inspect it next to `workflow-map.svg` for palette, ink, font and caption parity; check that GitHub's Mermaid renders it without the init block failing.
- Handoff: Record the parity gaps Mermaid cannot close (no separate role badges, automatic layout); FIG-09 and FIG-10 use this reference.

## FIG-08 — Add the LaTeX math reference

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-01
- Exact write set: `.agents/skills/figures/references/latex.md` (new), `.agents/skills/figures/assets/equations.tex` (new), `.agents/skills/figures/SKILL.md` (router line only)
- Primary integration lock: figures skill source
- Outcome: A LaTeX reference for math notation in the subset that both KaTeX and MathJax render: inline versus display use, `math` fences for Markdown destinations, the body-ink colour and size relative to surrounding text, numbering and captions, plain-text alt text, and how to check unsupported commands. `equations.tex` holds a short set of display equations that exercise it.
- Focused validation: render every equation in `equations.tex` with `crates/acorn-web/assets/vendor/katex.min.js` (`throwOnError: true`) in Node, and through the mdBook's MathJax in `make book`, and inspect both.
- Handoff: Record the supported-command list; FIG-09 and FIG-11 use this reference.

## FIG-09 — Extend the Waza suite to Mermaid and LaTeX

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-03, FIG-07, FIG-08
- Exact write set: `tests/skills/figures/eval.yaml`, `tests/skills/figures/routing.yaml`, `tests/skills/figures/tasks/mermaid-sequence.yaml` (new), `tests/skills/figures/tasks/latex-equation.yaml` (new), `tests/skills/figures/tasks/choose-technology.yaml` (new), `tests/skills/figures/graders/state.py`, `tests/skills/figures/graders/test_state.py`
- Primary integration lock: `tests/skills/figures/`
- Outcome: Tasks that ask for a Mermaid sequence diagram, a display equation, and a figure where the skill must pick the technology. The grader checks Mermaid output for the init block, the shared palette and a `classDef` per role, and LaTeX output for supported commands only and a caption; the choose-technology task checks the chosen format.
- Focused validation: `python3 -m unittest discover -s tests/skills/figures/graders -p 'test_*.py'`, then `make skill-test SKILL=figures`.
- Handoff: Record grader coverage per technology.

## FIG-10 — Draw Mermaid fences in workspace plan Markdown

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-07
- Exact write set: `crates/acorn-web/assets/vendor/mermaid/mermaid.min.js` (new, copied from the pinned release), `crates/acorn-web/assets/vendor/mermaid.LICENSE` (new), `crates/acorn-web/assets/NOTICE.md`, `crates/acorn-web/assets/mermaid.js` (new), `crates/acorn-web/assets/mermaid.test.mjs` (new), `crates/acorn-web/src/planning/detail/render.rs`, `crates/acorn-web/src/main.rs` (script tag), `crates/acorn-web/assets/app.css` (figure rules shared with Pikchr), `Makefile` (web asset test list)
- Primary integration lock: plan Markdown fence rendering
- Outcome: A `mermaid` fence in plan Markdown renders through a `MermaidDiagram` component that mirrors `PikchrDiagram`: lazy-loaded vendored Mermaid in strict security mode with the shared theme, an `<img>` of the SVG, a status line on error and the source one disclosure away. Pages without a Mermaid fence never fetch it.
- Focused validation: `node --test crates/acorn-web/assets/mermaid.test.mjs`, focused `cargo test -p acorn-web planning::detail`, and a Playwright capture of `rads-ontology-reasoning.md` in light and dark themes with a network log showing Mermaid is fetched only there.
- Handoff: Record the added asset size; FIG-11 takes the same lock next.

## FIG-11 — Draw math fences in workspace plan Markdown

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: FIG-08, FIG-10
- Exact write set: `crates/acorn-web/assets/complexity-math.js` (generalize the lazy KaTeX loader), `crates/acorn-web/scripts/complexity-math.test.mjs`, `crates/acorn-web/src/planning/detail/render.rs`, `crates/acorn-web/assets/app.css` (math figure rules)
- Primary integration lock: plan Markdown fence rendering
- Outcome: `math` and `latex` fences render as display math through the existing vendored KaTeX (MathML output, `trust: false`, shared ink), in the same figure frame, caption and source disclosure as Pikchr and Mermaid; a KaTeX error falls back to the source with a status line. Big-O rendering is unchanged.
- Focused validation: `node --test crates/acorn-web/scripts/complexity-math.test.mjs`, focused `cargo test -p acorn-web planning::detail`, the Big-O page smoke, and a capture of a plan with all three fence kinds side by side in light and dark themes.
- Handoff: Record the side-by-side capture; FIG-06 becomes ready once FIG-04, FIG-05 and FIG-09 are done.
