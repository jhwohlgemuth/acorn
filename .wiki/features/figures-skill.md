---
type: Plan
title: "Publish the Pikchr diagram skill as the ACORN figures skill"
description: "Rename .agents/skills/pikchr-diagram to figures and ship it as the fourth ACORN-maintained skill, with Waza tests, catalog packaging, a browser Skills tab and a Desktop archive."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: medium
impact: medium
package: [acorn-web, acorn-desktop, skills]
tags: [feature, skills, waza, pikchr, figures, browser, desktop]
status: ready
execution: phased
phase_budget_hours: 5
---

# Goal

Make the repository's Pikchr diagram skill a maintained, published skill named `figures`, on the same footing as ACORN, Planning and Praxis: declared in the packaged catalog, checked by an offline Waza suite, shown with its own tab, workflows and diagram on the browser workspace Skills page, and downloadable as a hash-checked archive from the web app and Desktop.

The owner asked for this plan on 2026-12-21.

# Current evidence

Inspected at `a5e836d` (clean tree) on 2026-12-21.

- **Skill source.** `.agents/skills/pikchr-diagram/` holds `SKILL.md` (name `pikchr-diagram`, 1,240 words), `references/examples.md`, `assets/workflow-map.pikchr`, `assets/workflow-map.svg` and `agents/openai.yaml` (display name "Pikchr Diagrams", default prompt `$pikchr-diagram`). `.claude/skills` is a symlink to `.agents/skills`, so a rename reaches Claude Code with no second copy. No other file names `pikchr-diagram`. It was added in `0621854`.
- **ACORN-specific rules.** `SKILL.md` says every ACORN CLI action belongs to DEVELOPER and uses the Sponsor Highlights workflow as its visual reference. Those rules suit this repository but would mislead users who download the skill for other projects.
- **Token limit.** `.waza.yaml` limits `SKILL.md` to 500 tokens by default and overrides only Planning and Praxis (1,500 each). At 1,240 words the current `SKILL.md` would fail `waza check` without trimming or an override.
- **Catalog.** `scripts/package-skills.py` `SKILLS` declares `acorn`, `planning` and `praxis` and writes `target/skills/catalog.json` plus `<id>/SKILL.md`, `<id>/<id>-skill.zip` and `<id>/manifest.json`. `check_files` rejects dot-paths and links that leave the bundle; the skill's current links stay inside it. `scripts/skills-eval.py` derives its skill list from `SKILLS` and expects `tests/skills/<id>/{eval,routing,mock}.yaml` plus `graders/test_*.py`. `scripts/tests/test_package_skills.py` asserts the three IDs.
- **Waza suites.** `tests/skills/praxis/` (two eval tasks, routing, unrelated, mock wiring, `graders/state.py` with `test_state.py`) is the closest model: executor `copilot-sdk`, `inject_skill_body: true`, a credential-free `mock` executor run. Waza v0.42.5 is not installed in this container.
- **Browser.** `crates/acorn-web/src/util/constants/skills.rs` has `SKILLS: [(&str, &str, &str, &str); 3]`, one `Guide` per skill (`ACORN_GUIDE`, `PLANNING_GUIDE`, `PRAXIS_GUIDE`), `Guide::find` and `Guide::fragment_skill` with the three IDs. A `Guide` can carry a `Diagram` (landscape and portrait Pikchr sources), which the Skills page already renders with `PikchrDiagram`; Planning uses it. `crates/acorn-web/build.rs` copies the three skills' generated files and watches their source folders. `assets/effects.js` `SKILL_IDS` must match the catalog exactly (`verifySkillCatalog` rejects a different count). `ui.rs` About copy, `src/skill/tests/mod.rs`, `assets/effects.test.mjs`, `scripts/planning-closeout-smoke.mjs` and the `acorn-web` README name three skills.
- **Desktop.** `crates/acorn-desktop/build.rs` copies three archives into `OUT_DIR`; `src/commands.rs` `save_skill_archive` matches three IDs. `release/contract.md`, the README and `acceptance/capability-matrix.md` and `abw-checklist.md` name three skills.
- **CI.** `.github/workflows/skills.yml`, `.github/workflows/acorn-web-pages.yml` and `.gitlab-ci.yml` (`.skill-paths`) list each skill's source folder in their path filters. `CONTRIBUTING.md` says "The three declared skills".

# Boundary and design

- **Name.** The skill ID, folder and front-matter `name` become `figures` (`.agents/skills/figures/`); the tab label is "Figures". Invocation becomes `$figures` / `/figures`. No alias for `pikchr-diagram` is kept: it was never published.
- **Scope (recommended, pending owner confirmation).** `figures` covers editable Pikchr process diagrams only, as today. `SKILL.md` becomes a short router, and the Pikchr style, structure, rendering and acceptance rules move to `references/pikchr.md`, so another figure kind can later be added as its own reference without reworking the skill. Quantitative plots and screenshot editing stay out of scope.
- **Portable rules.** The ACORN role assignments (DEVELOPER for CLI actions, DEV / REVIEWER) and the Sponsor Highlights reference become a labelled worked example in `references/examples.md`. The general rule stays: name the real actor for each step.
- **Token budget.** Keep `SKILL.md` within the 500-token default if the router shape allows it; otherwise add a `.waza.yaml` override no larger than the Planning and Praxis ones.
- **Browser page.** A `FIGURES_GUIDE` with categories Create, Revise, Render and Review, workflows that each copy one `$figures` prompt, the skill's commitments (editable source is the authority, roles labelled in text as well as colour, verify the rendered output) and a `Diagram` drawn from the skill's own `assets/workflow-map.pikchr`. The landscape source is that file; a portrait variant is added under `assets/` only if the landscape layout is unreadable in a narrow panel.
- **Packaging.** The manifest follows Planning and Praxis (`compatibility.agents`, no rubric). Nothing in the skill runs on install.
- **Out of scope.** New figure kinds (charts, raster illustrations, SVG authoring), a server-side Pikchr renderer, and changing the Planning diagram.

# Dependencies and acceptance

FIG-01 settles the name and folder that every later phase reads. FIG-02 declares it in the catalog, which Waza (FIG-03), the browser (FIG-04) and Desktop (FIG-05) consume, so those three can then proceed in parallel. FIG-06 updates the repository pointers and runs the combined checks last.

The catalog edit in FIG-02 claims the Skill bundle and evaluation lock. FIG-04 edits `ui.rs` only in the About paragraph, so it does not need the browser Review and Format controls lock.

Acceptance: `make skills-check` and `make skills-test` pass with four skills; the browser Skills page shows a Figures tab whose workflows copy `$figures` prompts, whose diagram renders, and whose download matches the catalog hash at `/` and `/acorn/`; Desktop saves the same archive through `save_skill_archive`.

# Validation

Run `python3 scripts/package-skills.py` and `--check`, `python3 -m unittest discover -s scripts/tests`, `make skill-test SKILL=figures` with Waza v0.42.5, `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `node crates/acorn-web/scripts/planning-closeout-smoke.mjs` at both base paths, `cargo check -p acorn-desktop` and the focused Desktop command tests, then inspect a capture of the Figures tab.

# Execution phases

## FIG-01 — Rename and restructure the skill as figures

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `git mv .agents/skills/pikchr-diagram .agents/skills/figures`; `.agents/skills/figures/SKILL.md`, `.agents/skills/figures/references/pikchr.md` (new), `.agents/skills/figures/references/examples.md`, `.agents/skills/figures/agents/openai.yaml`, `.waza.yaml` (only if an override is needed)
- Primary integration lock: figures skill source
- Outcome: The skill is named `figures`, `SKILL.md` routes to `references/pikchr.md` and the examples, ACORN-only role rules live in a labelled example, and every relative link resolves inside the folder.
- Focused validation: `waza check .agents/skills/figures` (or, without Waza, a token count of `SKILL.md` and `check_files` from `scripts/package-skills.py` on the folder); render `assets/workflow-map.pikchr` and each example block and confirm the SVGs match the current ones.
- Handoff: Record the final description and token count; FIG-02 becomes ready.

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
- Prerequisites: FIG-02
- Exact write set: `crates/acorn-web/src/util/constants/skills.rs`, `crates/acorn-web/build.rs`, `crates/acorn-web/src/skill/tests/mod.rs`, `crates/acorn-web/src/ui.rs` (About skills paragraph only), `crates/acorn-web/assets/effects.js` (`SKILL_IDS`), `crates/acorn-web/assets/effects.test.mjs`, `crates/acorn-web/scripts/planning-closeout-smoke.mjs`, `crates/acorn-web/README.md`, `.github/workflows/acorn-web-pages.yml`, `.agents/skills/figures/assets/workflow-map-portrait.pikchr` (only if needed)
- Primary integration lock: browser Skills route
- Outcome: `SKILLS` has four entries, `FIGURES_GUIDE` supplies categories, workflows, commitments and the workflow-map diagram, `Guide::find` and `fragment_skill` know `figures`, and the tab downloads the hash-checked archive.
- Focused validation: `cargo test -p acorn-web skill`, `node --test crates/acorn-web/assets/effects.test.mjs`, `planning-closeout-smoke.mjs` at `/` and `/acorn/`, and a captured screenshot of the Figures tab in light and dark themes.
- Handoff: Record the capture paths; FIG-06 needs FIG-04 and FIG-05.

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
- Prerequisites: FIG-03, FIG-04, FIG-05
- Exact write set: `AGENTS.md` (skills table), `ARCHITECTURE.md` (skills sentence), `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, this plan and its index entries
- Primary integration lock: Skill bundle and evaluation
- Outcome: AGENTS.md routes diagram work to `figures`, the acceptance documents list four skills, `make skills-check` and `make skills-test` pass, and this plan is retired.
- Focused validation: `make skills-check`, `make skills-test`, `python3 .agents/skills/planning/scripts/validate_wiki.py .`.
- Handoff: Retire the plan and remove its index, network and lane rows.
