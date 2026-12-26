---
type: Plan
title: "Create an SDK with one copy of each ACORN image"
description: "Publish acorn-sdk, a crate that owns the shared brand images and gives new command-line apps their utilities, and make the ACORN skill build apps with it."
difficulty: medium
impact: high
priority: high
package: [acorn-sdk, acorn-cli, acorn-export, acorn-web, docs]
tags: [feature, sdk, brand, svg, assets, cli, skill, crates-io]
status: ready
created: "2026-12-23"
updated: "2026-12-26"
execution: phased
phase_budget_hours: 5
---

# Outcome

Every shared ACORN and ORNL image has one source, `acorn-sdk`, and a check stops new copies from appearing. Someone starting a command-line app adds the same crate for ACORN's images, terminal style and startup code, and an agent using the ACORN skill builds that app from a starter that CI compiles.

# Current evidence

Checked on 2026-12-23 against the working tree on `7a80d9ec`.

- **Guidance exists, code does not.** The skill's [New CLI apps](../../crates/acorn-cli/assets/skills/acorn/references/new-cli.md) guide records the design decisions, and its [starter](../../crates/acorn-cli/assets/skills/acorn/references/cli-starter.md) is a full app, `sprout`. Every new app copies about 60 lines of colors, logging, completions and exit handling from it.
- **The starter is not compiled.** The guide says it builds as written, but no test, Make target or CI job extracts and builds it. `tests/skills/acorn/graders/` checks what an agent wrote, not the starter.
- **`acorn skill` leaves the guide out.** [The command](../../crates/acorn-cli/src/commands/skill/mod.rs) writes only `SKILL.md`, whose links to `references/` then point at missing files. Archives built by `scripts/package-skills.py` are separate.
- **The utilities are private to the binary.** Help colors (`STYLES`) are in `crates/acorn-cli/src/cli/mod.rs`, logging and exit codes in `src/main.rs`, and pipe helpers in `src/io/mod.rs`. `acorn-cli` is a binary, so other crates cannot use them. `Label` is already public in `acorn-host` with the `terminal` feature.
- **The leaf is stored four times.** The files hold the same path (same hash) and differ only in fill color and metadata. See the table.
- **Some copies are already controlled.** `crates/acorn-web/design-system/build.mjs` writes the images in the LEAF package from their sources, and `make design-check` fails when they differ. The browser stages its images the same way into the ignored `assets/generated/`. A package must hold its own files, so these copies stay.

Shared images on 2026-12-23, found by hashing every tracked and untracked image:

| Image | Files | Controlled |
| --- | --- | --- |
| Leaf | `acorn-cli/assets/images/logo_leaf.svg`, `acorn-export/assets/brands/ornl/leaf.svg`, `docs/src/_assets/leaf.svg`, `design-system/assets/leaf.svg` | The export copy by a test, the design system copy by `make design-check`; the CLI and docs files by nothing |
| ORNL logo, white | `acorn-cli/assets/images/logo_ornl_white.svg`, `acorn-export/assets/brands/ornl/logo.svg` | By a test |
| DOE logo, white | `acorn-cli/assets/images/logo_doe_white.png` (1350 px wide), `acorn-export/assets/brands/doe/logo.png` (335 px) | No |
| Acorn, pixel acorn, banners, app icons, flag | `docs/src/_assets/`, `design-system/assets/` | By `make design-check` |
| Oakley poses, USWDS icons | `acorn-web`, `design-system/assets/` | By `make design-check` |

- **The browser reads the docs files** (checked 2026-12-26). `acorn-web/build.rs`, `scripts/stage-assets.py` and `design-system/build.mjs` all take the acorn and leaf from `docs/src/_assets/`. Once those two files are checked copies of the SDK's, the browser and LEAF copies follow without changing any of the three.
- **Release tooling is ready for another crate.** `scripts/publish-crates.sh` lists crates in dependency order, and `cargo xtask check-release-crates` checks the list.

# Decisions

1. **The name is `acorn-sdk`** (owner, 2026-12-23). The images serve reports, presentations, the browser and the docs, not only command-line apps. The name was free on crates.io that day.
2. **`acorn-sdk` owns the shared images.** A published crate cannot read files outside its folder, so the source has to be inside one. Crates read images from the SDK and keep none of their own.
3. **One drawing, many colors.** The SDK keeps one leaf and one ORNL logo path where the drawings match. A method returns an SVG with the requested fill and label, instead of a file for each color.
4. **Copies are allowed only where a file must exist.** Docs banners load `leaf.svg` by relative path, including on GitLab, and the LEAF package ships its images. A script writes those copies from the SDK, and a check fails on a changed copy or a new duplicate. Oakley poses and USWDS icons keep their present sources, because only the browser uses them.
5. **One crate with optional parts.** The default is no features. `assets` is portable and only holds bytes; `args`, `logging` and `terminal` are for native apps. The browser and an app that needs one logo do not compile `clap`.
6. **Reuse, do not wrap.** The SDK re-exports `acorn_host::terminal::Label`. It does not repeat `acorn-cmd`, `acorn-schema` or `acorn-diff`; the guide keeps pointing to them.
7. **Apps keep their own identity.** The app name, the `<APP>_LOG_LEVEL` variable and the primary color are arguments. Nothing in the SDK says `acorn` in an app's output.
8. **Images are named constants.** Each has bytes, a `MimeType` and alternative text, so a missing image is a build error.
9. **No fonts and no report artwork.** The Aptos files in `acorn-cli` need a license review before anyone else redistributes them. Fact-sheet headers and the 1 MB report banner belong to ACORN's reports.
10. **Logos carry terms.** `NOTICE.md` and the `assets` docs say that the MIT license covers the code, not the use of the ORNL and DOE logos.
11. **The starter has one source.** A small app in the repository is compiled and tested in CI, and `cli-starter.md` is generated from it. A check fails when they differ.
12. **No generator command.** The skill and starter already cover creation. `acorn create cli` would be a separate proposal if people ask for it.

# Acceptance criteria

- The leaf, ORNL logo and DOE logo each have one source file. The duplicate check passes, and fails when one of today's copies is put back.
- Reports, fact sheets, presentations, banners and the browser look the same as before. Decks and the browser bundle do not grow by more than 1 KB.
- `cargo add acorn-sdk --features args,logging,terminal` is enough for the starter's startup code; its `main.rs` and `cli.rs` hold only what is specific to the app.
- The `assets` feature builds for `wasm32-unknown-unknown` and adds no dependency beyond `acorn-core`.
- `acorn --help`, `acorn --version`, completions and exported reports are byte-for-byte unchanged after `acorn-cli` adopts the crate.
- The compiled starter passes the guide's quality gates, and the published guide matches it.
- `acorn skill` writes every file that `SKILL.md` links to.
- An agent given only the ACORN skill and a one-paragraph request produces an app that passes the existing `new-cli` graders and depends on the SDK.

# Risks

| Risk | Response |
| --- | --- |
| Public API grows with every `acorn` option | Add an item only when both `acorn-cli` and the starter use it |
| Logos appear in apps that should not carry them | `assets` is off by default and the starter does not enable it; the guide asks first |
| The crate and skill versions drift | They are released together; the starter check reads the workspace version |
| A recolored SVG differs from the original | Compare each result with today's file by rendering both, not only by text |
| Moving the source breaks banner links | Docs keep the same file names; the banner acceptance tests run unchanged |
| Work collides with the dashboard plan running at the same time | Each plan has its own files; see [Parallel run](#parallel-run) |
| Startup changes collide with CLI-09 and CLI-10 | SDK-06 does not touch `main.rs`; the CLI adopts the logging code after that plan extracts startup |

# Parallel run

This plan and the dashboard plan are carried out at the same time by two agents, each on its own machine. Follow the [shared rules](../parallel-execution.md#sdk-and-dashboard-parallel-run) for setup, file ownership and handoffs.

- Work on `feat/acorn-sdk`. SDK-01 to SDK-08 need nothing from the dashboard.
- Leave the browser workspace alone, except for `assets/NOTICE.md` in SDK-03 and `src/util/constants/skills.rs` in SDK-08.
- The dashboard is expected to land on `main` first. SDK-10 then merges `main` into this branch and checks the combined code before SDK-09 publishes.

# Related plans

- [Establish the CLI composition boundary](../refactors/core/cli-composition-boundary.md) owns `acorn-cli` startup and exit handling. Its CLI-09 and CLI-10 can use this crate, but do not wait for it.
- [Create RevealJS presentations](revealjs-presentations.md) owns the brand images that SDK-02 replaces.
- [Publish the ACORN workspace design system](../refactors/published-workspace-design-system.md) covers browser apps and owns the LEAF package that SDK-03 feeds.

# Execution phases

## SDK-01 — Create the crate and its shared images

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-sdk/Cargo.toml`, `crates/acorn-sdk/README.md`, `crates/acorn-sdk/src/lib.rs`, `crates/acorn-sdk/src/assets/mod.rs`, `crates/acorn-sdk/src/assets/tests.rs`, `crates/acorn-sdk/assets/`, `scripts/publish-crates.sh`, `Makefile`, `.gitlab-ci.yml`, `ARCHITECTURE.md`, `AGENTS.md`
- Primary integration lock: Workspace graph
- Outcome: The portable `assets` feature holds one acorn, leaf, ORNL logo and DOE logo, with a color method, alternative text and a notice about the logos.
- Focused validation: `cargo nextest run --package acorn-sdk --features assets`; the same feature with `cargo check --target wasm32-unknown-unknown`; recolored images render the same as the files they replace; `bash scripts/publish-crates.sh --check`; `cargo package --list` holds only intended files
- Handoff: Record the packaged size and which ORNL logo drawings match. SDK-02 and SDK-04 become ready.

## SDK-02 — Remove the copies in the CLI and presentations

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-01
- Exact write set: `crates/acorn-export/Cargo.toml`, `crates/acorn-export/src/util/constants/mod.rs`, `crates/acorn-export/src/deck/reveal/mod.rs`, `crates/acorn-export/src/deck/reveal/tests.rs`, `crates/acorn-export/assets/brands/`, `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/assets.rs`, `crates/acorn-cli/src/template/mod.rs`, `crates/acorn-cli/src/template/tests/mod.rs`, `crates/acorn-cli/src/commands/export/html.rs`, `crates/acorn-cli/assets/images/`, `scripts/publish-crates.sh`, `Cargo.lock`
- Primary integration lock: Export dispatch
- Outcome: Reports, fact sheets and the `ornl` presentation theme read their logos from the SDK, and both crates delete their files.
- Focused validation: report and fact-sheet snapshots; `crates/acorn-web/scripts/deck-smoke.mjs` on the ORNL decks in every engine; deck and browser sizes before and after; `make check-wasm`. Use the small DOE logo in decks
- Handoff: Record sizes and the release order, which now puts the SDK before `acorn-export`.

## SDK-03 — Generate the copies in docs and the design system

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-02
- Exact write set: `scripts/sync-brand-images.py`, `scripts/tests/test_sync_brand_images.py`, `docs/src/_assets/acorn.svg`, `docs/src/_assets/leaf.svg`, `docs/src/_assets/README.md`, `crates/acorn-web/assets/NOTICE.md`, `AGENTS.md`, `Makefile`, `.gitlab-ci.yml`
- Primary integration lock: CI/build
- Outcome: Docs and the LEAF package hold only generated copies, and a check rejects any other duplicate image.
- Focused validation: the script writes the docs acorn and leaf byte for byte as they are today, so no LEAF file changes; the check fails on an edited copy and on each file that SDK-02 removed; `make design-check`; banner acceptance tests; the web build and browser tests in `AGENTS.md`; banners viewed in every theme
- Handoff: Replace the banner rule in `AGENTS.md` that names `docs/src/_assets/` as the source for these two files.

## SDK-04 — Add terminal and logging utilities

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-01
- Exact write set: `crates/acorn-sdk/Cargo.toml`, `crates/acorn-sdk/src/lib.rs`, `crates/acorn-sdk/src/logging/mod.rs`, `crates/acorn-sdk/src/logging/tests.rs`, `crates/acorn-sdk/src/terminal/mod.rs`, `crates/acorn-sdk/src/terminal/tests.rs`, `Cargo.lock`
- Primary integration lock: Workspace graph
- Outcome: Apps get `Label`, pipe helpers, logging to standard error with their own level variable, and a runner that turns a result into a named exit code.
- Focused validation: a test program shows that results stay on standard output with `-vv`, the level variable overrides the flag, `NO_COLOR` is honored, and failure exits with `exitcode::SOFTWARE`
- Handoff: Freeze the names that SDK-05 and SDK-06 use.

## SDK-05 — Add shared arguments

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-04
- Exact write set: `crates/acorn-sdk/Cargo.toml`, `crates/acorn-sdk/src/lib.rs`, `crates/acorn-sdk/src/args/mod.rs`, `crates/acorn-sdk/src/args/tests.rs`, `Cargo.lock`
- Primary integration lock: Workspace graph
- Outcome: Apps can flatten the help style, verbosity, output format, completions, dry-run and offline options they need, and none they do not.
- Focused validation: help snapshots for an app that uses all of them and one that uses only the style; parse tests; completions for every shell
- Handoff: SDK-06 and SDK-07 become ready.

## SDK-06 — Use the SDK utilities in the acorn command

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-02, SDK-05
- Exact write set: `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/io/mod.rs`, `Cargo.lock`
- Primary integration lock: CLI contract
- Outcome: `acorn` takes its help style and pipe helpers from the SDK, and its own duplicates are gone.
- Focused validation: help, version and completion output compared before and after; `cargo nextest run --package acorn-cli`
- Handoff: Tell CLI-09 which logging and exit code it can adopt. Leave `main.rs` alone.

## SDK-07 — Compile the starter and generate its guide

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-05
- Exact write set: `tests/cli-starter/`, `scripts/build-cli-starter.py`, `scripts/tests/test_build_cli_starter.py`, `crates/acorn-cli/assets/skills/acorn/references/cli-starter.md`, `Makefile`, `.gitlab-ci.yml`
- Primary integration lock: CI/build
- Outcome: `sprout` uses the SDK, builds as its own workspace in CI, and is the source of the published starter.
- Focused validation: format, Clippy with warnings denied, and tests on `tests/cli-starter`; the generator's check mode fails on a changed file; the generated Markdown, extracted to an empty folder, builds
- Handoff: Record how many lines the starter lost.

## SDK-08 — Teach the skill to use the SDK

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-07
- Exact write set: `crates/acorn-cli/assets/skills/acorn/SKILL.md`, `crates/acorn-cli/assets/skills/acorn/references/new-cli.md`, `crates/acorn-cli/src/commands/skill/mod.rs`, `crates/acorn-cli/src/commands/skill/tests.rs`, `docs/src/cli-reference/commands/skill.md`, `crates/acorn-web/src/util/constants/skills.rs`, `tests/skills/acorn/`
- Primary integration lock: Skill bundle and evaluation
- Outcome: The guide starts from the SDK, explains when logos are allowed, and `acorn skill` installs every file the skill links to.
- Focused validation: a test follows each link in the written `SKILL.md`; skill package tests; `new-cli` graders accept an SDK app and still reject one without it; one recorded agent run from a short request
- Handoff: Record the agent run and any guidance that it needed but did not find.

## SDK-10 — Merge the landed dashboard work into the SDK branch

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-03, SDK-06, SDK-08, and the dashboard work has landed on `main`
- Exact write set: the merge commit on `feat/acorn-sdk`, `.wiki/features/acorn-sdk.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/parallel-execution.md`, `.wiki/plan-network.md`, `.wiki/progress.md`
- Primary integration lock: Workspace graph
- Outcome: The SDK branch holds both plans' work, builds, and passes the checks of both.
- Focused validation: the [merge steps](../parallel-execution.md#merge-steps); `make lint`, `make test`, `make check-wasm`, `make design-check`, the duplicate image and starter checks, `bash scripts/publish-crates.sh --check`, and the web build and browser tests in `AGENTS.md`
- Handoff: Record both commits, any conflict and its cause, and the WASM size before and after the merge. SDK-09 then waits only for owner approval.

## SDK-09 — Document and publish the first release

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SDK-10, owner approval to publish the crate and logos on crates.io
- Exact write set: `README.md`, `CHANGELOG.md`, `docs/src/SUMMARY.md`, `docs/src/concepts/sdk.md`, crates.io release of `acorn-sdk`
- Primary integration lock: release publication
- Outcome: `acorn-sdk` is on crates.io with the other ACORN crates, and the documentation shows how to start an app with it.
- Focused validation: `make book`; docs.rs renders every feature; an app in an empty folder builds the starter against the published version
- Handoff: Record the version and retire this plan.
