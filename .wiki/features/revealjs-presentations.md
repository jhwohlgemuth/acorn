---
type: Plan
title: Create RevealJS presentations from projects, plans and Epics
description: Turn one or more research activities, a plan or an Epic into a self-contained RevealJS deck through a portable deck model and a collection of slide templates.
created: "2026-12-22"
updated: "2026-12-23"
difficulty: high
impact: medium
package: [acorn-export, acorn-cli, acorn-lib, acorn-desktop]
tags: [feature, presentation, revealjs, export, planning, templates, accessibility]
status: ready
priority: high
execution: phased
phase_budget_hours: 5
---

# Outcome

A person turns projects, a plan or an Epic into one HTML presentation that works offline, from the browser, Desktop or CLI. That part is implemented. The remaining work is one observed Desktop save and a RevealJS OCI artifact that ACORN can load, published on GitLab first and on Savannah later.

# Current evidence — 2026-12-23

Implemented on top of `cca3b1bf`, uncommitted. The [presentations guide](../../docs/src/concepts/presentations.md) describes the behaviour, the [CLI reference](../../docs/src/cli-reference/commands/export.md) the options, and `ARCHITECTURE.md` the crate.

- `crates/acorn-export` has the deck model, project, plan and Epic projections, six slide templates including `research-highlight`, diagram requests and checks, and the RevealJS renderer. RevealJS 6.0.2 is unchanged in `assets/vendor/revealjs/` with SHA-256 values that the renderer checks. The crate passes `make check-wasm`.
- `make deck-test` opens every rendered deck with networking off: 306 slides in Chromium, and 102 each in Firefox and WebKit.
- The browser dialog opens from Portfolio, project details and plan details. `scripts/presentation-smoke.mjs` passes in Chromium, Firefox and WebKit, and every step of `make web-test-pages` passes.
- `acorn export --format revealjs` draws missing diagrams in the Chromium that PDF reports use and saves each one with its project or plan. A second export reuses them.
- Measured with gzip -9 before the release optimizer, the browser WASM grew from 5,139,002 to 5,264,784 bytes: 125,782 bytes, or 2.4%. The owner accepted this on 2026-12-23, although it is above the plan's 100 KB limit. RevealJS stays outside the WASM file; `scripts/check-package.mjs` checks this.
- Desktop accepts `.html` saves up to 16 MiB and keeps 2 MiB for other text. The limit has a unit test; nobody has observed a native save.
- The CLI embeds about 3.0 MB of RevealJS, Mermaid and Pikchr files. The change in release binary size was not measured.

# Owner decisions

Decided on 2026-12-22.

| # | Decision | Consequence |
| --- | --- | --- |
| 1 | Browser first, then CLI | Both are implemented. |
| 2 | No user-supplied slide templates in the first version | User files were added after the built-in templates; both hosts accept a JSON template. |
| 3 | Create the `acorn-export` crate now, coordinated with existing plans and Epics | `acorn-export` holds new deck code only. [Crate boundaries](../refactors/crate-boundary-architecture.md) sets its limits. |
| 4 | Include speaker notes by default | The dialog and CLI can leave them out and warn that recipients can read them. |
| 5 | `acorn export <PATH> --format revealjs --template <ID>` | No separate presentation command. |
| 6 | Draw Pikchr and Mermaid before RevealJS, and add the drawings to the project or plan they came from | Implemented in both hosts; see the [guide](../../docs/src/concepts/presentations.md). |
| 7 | Include a slide template that approximates the PowerPoint research highlight | `research-highlight` follows `tests/fixtures/data/highlight/reference.pptx`. The template itself carries no logos; the `ornl` theme adds the ORNL and DOE logos to any template. |
| 8 | Publish RevealJS as an OCI artifact that ACORN can load, on GitLab first and savannah.ornl.gov later | DCK-18 publishes to the GitLab container registry and DCK-19 adds Savannah. Both follow the first version. |
| 9 | Draw CLI diagrams in the Chromium that PDF reports use | The CLI reuses `initialize_page` in `acorn-lib` with its `--chrome-path`, cache and offline rules. It adds no second browser. |
| 10 | Add an `ornl` theme with the ORNL brand colors, and the header, footer and logos of the AI Expo poster | It uses the palette `acorn-lib` records and copies of the ORNL and DOE logos the CLI ships. |

# Related plans

- [E-CRB](../refactors/crate-boundary-architecture.md): PowerPoint, PDF, chart and report code stays where it is until an extraction plan covers it.
- [MUD](../refactors/maud-rendering/index.md) may later replace the private HTML writer.
- [Browser Workspace](acorn-browser-workspace/index.md) owns general Desktop acceptance. DCK-11 covers only saving a presentation.

# Acceptance criteria

- A person saves a presentation larger than 2 MiB from Desktop and opens it.
- A presentation made from the OCI artifact has the same bytes as one made from the embedded files.
- A wrong digest, a missing or extra file, or another RevealJS version is refused before any presentation is written.
- `--offline` uses only a cached artifact.

# Risks

| Risk | Response |
| --- | --- |
| A RevealJS update breaks the Content Security Policy or speaker view | Pin the version and hashes; run `make deck-test` in all three browsers before an update lands |
| The artifact and the embedded copy drift apart | Build both from `crates/acorn-export/assets/vendor/revealjs/` and compare hashes in the publish job |
| A published artifact cannot be withdrawn cleanly | Publish by version and digest, and only after the owner authorizes the push |

# Non-goals

- Editing slides in ACORN, importing decks, PowerPoint conversion or hosting presentations.
- Scripts, remote fonts, embedded video or arbitrary CSS in slide templates.
- Custom themes and logos of organizations other than ORNL and DOE, which need a separate owner decision.

# Execution phases

## DCK-11 — Save large decks from Desktop

- Status: waiting-on-validation
- Budget: 1 active hour maximum
- Prerequisites: A person at a Desktop build with a presentation larger than 2 MiB
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`
- Primary integration lock: Desktop save command
- Outcome: The implemented 16 MiB limit for `.html` saves is accepted through the native dialog.
- Focused validation: One observed save, one cancelled save, and the saved file opens and presents.
- Handoff: Record acceptance for each operating system. Repair any defect as a new phase.

## DCK-18 — Publish and load RevealJS from the GitLab registry

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: None to build and test it against a disposable local registry. The owner authorizes the first push. Follow the `publish-design-system` job in `.gitlab/ci/design-system.yml`, which already copies an OCI image to the project's container registry
- Exact write set: `Makefile`, `.gitlab-ci.yml`, `.gitlab/ci/reveal.yml`, `scripts/publish-reveal.sh`, `crates/acorn-lib/src/io/oci.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/mod.rs`, `crates/acorn-cli/src/commands/export/revealjs/tests.rs`, `docs/src/concepts/presentations.md`, `CommandLineHelp.md`
- Primary integration lock: OCI artifact contract
- Outcome: A manual GitLab job publishes the pinned RevealJS files, license and hashes as one versioned OCI artifact in the project's container registry. `acorn export --format revealjs` can load it by reference instead of using the embedded copy.
- Focused validation: Push to and pull from a disposable local registry; refuse a wrong digest, missing or extra file, unpinned RevealJS version and oversized layer; with `--offline`, use only a cached copy; a deck made from the artifact has the same bytes as one from the embedded files.
- Handoff: Record the published reference and digest. The embedded copy stays the default. No phase may push without the owner's authorization.

## DCK-19 — Publish the RevealJS artifact to Savannah

- Status: planned
- Budget: 2 active hours maximum
- Prerequisites: DCK-18 accepted on GitLab; owner authorization and Savannah credentials
- Exact write set: `Makefile`, `scripts/publish-reveal.sh`, `docs/src/concepts/presentations.md`
- Primary integration lock: OCI artifact contract
- Outcome: The accepted artifact is copied by digest to `savannah.ornl.gov/research-enablement`, and ACORN loads it from there.
- Focused validation: The digest matches GitLab's, and an anonymous or documented login pull produces the same deck.
- Handoff: Follow the `acorn-push-savannah` conventions in the `Makefile`.
