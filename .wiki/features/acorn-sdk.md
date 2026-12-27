---
type: Plan
title: "Create an SDK with one copy of each ACORN image"
description: "Publish acorn-sdk, a crate that owns the shared brand images and gives new command-line apps their utilities, and make the ACORN skill build apps with it."
difficulty: medium
impact: high
priority: high
package: [acorn-sdk, acorn-cli, acorn-export, acorn-web, docs]
tags: [feature, sdk, brand, svg, assets, cli, skill, crates-io]
status: blocked
created: "2026-12-23"
updated: "2026-12-27"
execution: phased
phase_budget_hours: 5
---

# Outcome

Every shared ACORN and ORNL image has one source, `acorn-sdk`, and a check stops new copies from appearing. Someone starting a command-line app adds the same crate for ACORN's images, terminal style and startup code, and an agent using the ACORN skill builds that app from a starter that CI compiles.

# Current evidence

Checked on 2026-12-26 on `feat/acorn-sdk`, and the documentation on 2026-12-27.

- **The crate exists.** [`acorn-sdk`](../../crates/acorn-sdk/README.md) has the optional features `args`, `assets`, `logging` and `terminal`, and none is on by default. `assets` depends only on `acorn-core` and compiles for `wasm32-unknown-unknown`.
- **Each shared image has one source.** The files are in `crates/acorn-sdk/assets/`. `scripts/sync-brand-images.py` writes the two copies that the docs need, and `make brand-images-check` rejects a changed copy or a new duplicate. It compares the shapes of SVG files, but finds other images only when their bytes match.
- **ACORN uses the crate.** `acorn-export` and `acorn-cli` have no logo files. `acorn` takes its help style and pipe helpers from the SDK. Its `main.rs` still has its own logging and exit handling.
- **The starter is compiled.** `tests/cli-starter` is the source of the skill's starter guide. `make cli-starter-check` and the CI job `test-cli-starter` check both.
- **`acorn skill` writes the whole skill,** including every file that `SKILL.md` links to.
- **The crate is documented.** The book has [App and image SDK](../../docs/src/packages/acorn-sdk.md), linked from the package pages and the root `README.md`. A note on the page says that the crate is not on crates.io yet.
- **The release list includes the crate.** `scripts/publish-crates.sh` publishes `acorn-sdk` after `acorn-host` and before `acorn-export`, which needs it. CI runs that script for every version tag, so the first release that contains this work publishes the logos. The owner has not approved that (2026-12-27): do not tag a release with this work in it until SDK-09's approval is given.
- **Diagram and math libraries still have copies.** `acorn-cli` and `acorn-web` each hold `diagram.js`, Mermaid (2.7 MB) and Pikchr (122 KB), and a test in `acorn-cli` fails when they differ. The KaTeX script (273 KB) is in both `acorn-export` and `acorn-web`, under two names, and no check compares them.

# Decisions

1. **The name is `acorn-sdk`** (owner, 2026-12-23). The images serve reports, presentations, the browser and the docs, not only command-line apps. The name was free on crates.io that day.
2. **`acorn-sdk` owns the shared images.** A published crate cannot read files outside its folder, so the source has to be inside one. Crates read images from the SDK and keep none of their own.
3. **One drawing, many colors.** The SDK keeps one leaf and one ORNL logo path. The DOE logo is an image, not a drawing, so it has a large file for print and a small one for presentations; the small one is visibly blurred in print. A method returns an SVG with the requested fill and label, instead of a file for each color.
4. **Copies are allowed only where a file must exist.** Docs banners load `leaf.svg` by relative path, including on GitLab, and the LEAF package ships its images. A script writes those copies from the SDK, and a check fails on a changed copy or a new duplicate. Oakley poses and USWDS icons keep their present sources, because only the browser uses them.
5. **One crate with optional parts.** The default is no features. `assets` is portable and only holds bytes; `args`, `logging` and `terminal` are for native apps. The browser and an app that needs one logo do not compile `clap`.
6. **Reuse, do not wrap.** The SDK re-exports `acorn_host::terminal::Label`. It does not repeat `acorn-cmd`, `acorn-schema` or `acorn-diff`; the guide keeps pointing to them.
7. **Apps keep their own identity.** The app name, the `<APP>_LOG_LEVEL` variable and the primary color are arguments. Nothing in the SDK says `acorn` in an app's output.
8. **Images are named constants.** Each has bytes, a `MimeType` and alternative text, so a missing image is a build error.
9. **No fonts and no report artwork.** The Aptos files in `acorn-cli` need a license review before anyone else redistributes them. Fact-sheet headers and the 1 MB report banner belong to ACORN's reports.
10. **Logos carry terms.** `NOTICE.md` and the `assets` docs say that the MIT license covers the code, not the use of the ORNL and DOE logos.
11. **The starter has one source.** A small app in the repository is compiled and tested in CI, and `cli-starter.md` is generated from it. A check fails when they differ.
12. **No generator command.** The skill and starter already cover creation. `acorn create cli` would be a separate proposal if people ask for it.
13. **`acorn-export` owns the diagram and math libraries** (owner, 2026-12-26), not the SDK. It already holds the presentation libraries, `acorn-cli` depends on it, and `stage-assets.py` already copies its files for the browser. In the SDK, every app that wants a logo would download about 3 MB of JavaScript. The docs keep `docs/mermaid.min.js`, which `mdbook-mermaid` installs.
14. **An asset joins the SDK only when it is shared, small and free to redistribute.** Shared means that two or more crates, or apps built on ACORN, need it.

# Acceptance criteria

- The leaf and ORNL logo each have one source file, and the DOE logo has one for each of its two sizes. The duplicate check passes, and fails when one of today's copies is put back.
- Reports, fact sheets, presentations, banners and the browser look the same as before. Decks and the browser bundle do not grow by more than 1 KB.
- `cargo add acorn-sdk --features args,logging,terminal` is enough for the starter's startup code; its `main.rs` and `cli.rs` hold only what is specific to the app.
- The `assets` feature builds for `wasm32-unknown-unknown` and adds no dependency beyond `acorn-core`.
- `acorn --help`, `acorn --version`, and completions are byte-for-byte unchanged after `acorn-cli` adopts the crate. Exported reports look the same: their green logo now comes from the white drawing, so its bytes differ.
- The compiled starter passes the guide's quality gates, and the published guide matches it.
- `acorn skill` writes every file that `SKILL.md` links to.
- An agent given only the ACORN skill and a one-paragraph request produces an app that passes the existing `new-cli` graders and depends on the SDK.
- `diagram.js`, Mermaid, Pikchr and the KaTeX script each have one tracked source among the crates, and diagrams and formulas look the same in the browser and in exported presentations.

# Risks

| Risk | Response |
| --- | --- |
| Public API grows with every `acorn` option | Add an item only when both `acorn-cli` and the starter use it |
| Logos appear in apps that should not carry them | `assets` is off by default and the starter does not enable it; the guide asks first |
| The crate and skill versions drift | They are released together; the starter check reads the workspace version |
| A recolored SVG differs from the original | Compare each result with today's file by rendering both, not only by text |
| Moving the source breaks banner links | Docs keep the same file names; the banner acceptance tests run unchanged |
| Work collides with the dashboard plan running at the same time | Each plan has its own files; see [Parallel run](#parallel-run) |
| Startup changes collide with CLI-09 and CLI-10 | This plan leaves `main.rs` alone; the CLI adopts the logging code after that plan extracts startup |
| Moving `diagram.js` out of `acorn-web` drops it from linting | SDK-11 adds its new path to the lint and format targets |
| The release bundler rewrites or renames a staged library | SDK-11 runs the web build and browser tests, and compares the served files with their sources |

# Parallel run

This plan and the dashboard plan are carried out at the same time by two agents, each on its own machine. Follow the [shared rules](../parallel-execution.md#sdk-and-dashboard-parallel-run) for setup, file ownership and handoffs.

- Work on `feat/acorn-sdk`. In the browser workspace, this branch changes only `assets/NOTICE.md` and `src/util/constants/skills.rs`.
- The dashboard is expected to land on `main` first. SDK-10 then merges `main` into this branch and checks the combined code before SDK-09 publishes.

# Related plans

- [Establish the CLI composition boundary](../refactors/core/cli-composition-boundary.md) owns `acorn-cli` startup and exit handling. Its CLI-09 and CLI-10 can use this crate, but do not wait for it.
- [Create RevealJS presentations](revealjs-presentations.md) added the `ornl` theme, which now takes its images from the SDK.
- [Publish the ACORN workspace design system](../refactors/published-workspace-design-system.md) covers browser apps and owns the LEAF package, which copies the acorn and leaf.

# Handoff

SDK-01 to SDK-08 were carried out on 2026-12-26 on `feat/acorn-sdk`, from baseline `d34183123cddda0d7e0581cf345e8388afe5f2b3`. The documentation of SDK-09 followed on 2026-12-27. The work is committed on that branch and not pushed. The owner chose to wait for the dashboard work instead of landing this branch first (2026-12-27).

## Results

| Check | Result |
| --- | --- |
| `acorn` help, version and completions for six shells, before and after | Identical bytes |
| Fact sheet, 300 dpi | Identical pixels |
| Updates report, 300 dpi | Differs only at the edges of the footer logo; no difference seen at 900 dpi |
| 68 decks, before and after | The 17 ORNL decks are 868 bytes smaller; the first slides of each, up to four, have identical pixels. The rest keep their size |
| `deck-smoke.mjs` in Chromium, Firefox and WebKit | Passed |
| Browser WASM | **Over the limit.** 14,795,418 bytes, 1,333 more than the build made earlier that day (14,794,085), and the limit is 1 KB. It is not certain which code that earlier build came from. SDK-10 measures again |
| Web build and browser tests from `AGENTS.md`, `make design-check`, banner tests | Passed. One line of deck code changed afterwards; the rebuilt app passed `presentation-smoke.mjs`, and the other browser tests were not repeated |
| `docs/src/_assets/acorn.svg` and `leaf.svg`, and the LEAF package | Unchanged, so the banners were not viewed again |
| Workspace Clippy with all features, `make check-wasm`, `cargo shear`, release list | Passed |
| Workspace tests | 4,592 passed, 44 skipped. One `acorn-sdk` test changed afterwards, and its 18 tests passed again |
| Twelve deliberate faults in `acorn-sdk` | Four were missed at first; the tests were strengthened and now catch all twelve |
| Starter extracted from the published guide to an empty folder | Format, Clippy and tests passed |

The package holds 16 files and about 145 KB compressed. The starter guide went from 329 to 298 lines.

## Choices that differ from the first plan

- The white and green ORNL logos are the same drawing at a different position, with one curve split in two. One file serves both, so reports look the same but their bytes changed.
- The DOE logo keeps two sizes, because the small one is visibly blurred in print.
- Labels hold color codes that `tracing-subscriber` would print as text. `logging::run` writes through `anstream`, which removes color for pipes and `NO_COLOR`, and failure messages are escaped first.
- Files were changed outside the phases' lists: the root `Cargo.toml` leaves `tests/cli-starter` out of the workspace, and `make release-version` rebuilds the starter guide.

## Agent run

An agent that had only the skill and the `new-cli` task built a working app, `fern`, on the SDK. It passed the grader, Clippy with warnings denied and its own tests. It could not run the Praxis scan, because it did not have that skill. The guide now covers what it had to work out:

- `eserde::json::from_str` reads one value and ignores any text after it
- where `clap` lists its own options, and that it exits with 2 for bad arguments
- that each command's own help shows the example
- what belongs in `.gitignore`

It also reported that the guide does not say what to do when `acorn-sdk` is not on crates.io. SDK-09 ends that by publishing it; until then, the starter builds only with the patch in `tests/cli-starter/.cargo/config.toml`.

## For other plans

- CLI-09 can adopt `acorn_sdk::logging::run` for logging and exit codes. It also changes how messages are escaped, so compare log output first.

# Execution phases

## SDK-10 — Merge the landed dashboard work into the SDK branch

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: the dashboard work has landed on `main`
- Exact write set: the merge commit on `feat/acorn-sdk`, `.wiki/features/acorn-sdk.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/parallel-execution.md`, `.wiki/plan-network.md`, `.wiki/progress.md`
- Primary integration lock: Workspace graph
- Outcome: The SDK branch holds both plans' work, builds, and passes the checks of both.
- Focused validation: the [merge steps](../parallel-execution.md#merge-steps); `make lint`, `make test`, `make check-wasm`, `make design-check`, the duplicate image and starter checks, `bash scripts/publish-crates.sh --check`, and the web build and browser tests in `AGENTS.md`
- Handoff: Record both commits, any conflict and its cause, and the WASM size before and after the merge. SDK-09 then waits only for owner approval, and SDK-11 becomes ready.

## SDK-09 — Publish the first release

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: SDK-10, owner approval to publish the crate and logos on crates.io (asked on 2026-12-27; not given yet)
- Exact write set: the version bump and `CHANGELOG.md` from the release targets in the `Makefile`, `docs/src/packages/acorn-sdk.md`, the version tag, and the crates.io release that CI makes from it
- Primary integration lock: release publication
- Outcome: `acorn-sdk` is on crates.io with the other ACORN crates, and its documentation page no longer says that it is unpublished.
- Focused validation: `make book`; docs.rs renders every feature; an app in an empty folder builds the starter against the published version
- Handoff: Record the version. Retire this plan if SDK-11 is also done.

## SDK-11 — Keep one copy of the diagram and math libraries

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: SDK-10. It does not wait for SDK-09
- Exact write set: `crates/acorn-export/assets/diagram.js`, `crates/acorn-export/assets/vendor/{mermaid,pikchr}/`, `crates/acorn-export/assets/vendor/NOTICE.md`, `crates/acorn-export/src/deck/reveal/{mod,tests}.rs`; `crates/acorn-cli/src/commands/export/revealjs/{diagram,tests}.rs`; `crates/acorn-web/src/main.rs`, `crates/acorn-web/scripts/{stage-assets.py,check-package.mjs,mermaid-smoke.mjs,complexity-math.test.mjs}`, `crates/acorn-web/assets/{diagram.test.mjs,NOTICE.md}`, `crates/acorn-web/README.md`; `Makefile`, `ARCHITECTURE.md`. Delete `crates/acorn-cli/assets/{diagram.js,vendor/}`, `crates/acorn-web/assets/diagram.js` and `crates/acorn-web/assets/vendor/{mermaid/,mermaid.LICENSE,pikchr/,katex.min.js}`
- Primary integration lock: browser dashboard
- Outcome: `acorn-export` holds the only crate copy of `diagram.js`, Mermaid, Pikchr and the KaTeX script; the CLI reads them from it and the browser build stages them.
- Focused validation: `cargo nextest run -p acorn-export -p acorn-cli deck revealjs`; `make check-wasm`; `make web-lint`; the web build and browser tests in `AGENTS.md`; `mermaid-smoke.mjs`; a presentation with a Mermaid and a Pikchr diagram, exported before and after, with identical drawings; the browser WASM and the `acorn` binary do not grow by more than 1 KB
- Handoff: Record the sizes before and after, and whether the staged files kept their hashes. Retire this plan if SDK-09 is also done.
