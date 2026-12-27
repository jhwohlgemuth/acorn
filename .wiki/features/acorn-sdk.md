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
- **The crate is documented.** The book has [App and image SDK](../../docs/src/packages/acorn-sdk.md), linked from the package pages and the root `README.md`.
- **The release list includes the crate.** `scripts/publish-crates.sh` publishes `acorn-sdk` after `acorn-host` and before `acorn-export`, which needs it. CI runs that script for every version tag, so the first release that contains this work publishes the logos. The owner will test the branch and tag that release (2026-12-27).
- **Diagram and math libraries have one crate copy.** `acorn-export` holds `diagram.js`, Mermaid, Pikchr and the KaTeX script. `acorn-cli` reads them through its `embed` feature, and `crates/acorn-web/build.rs` copies them for the browser. A test ties the renderer names that saved drawings are hashed with to the files, and the release package check finds each diagram renderer and compares the ones the bundler does not minify with their sources.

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
13. **`acorn-export` owns the diagram and math libraries** (owner, 2026-12-26), not the SDK. It already holds the presentation libraries, `acorn-cli` depends on it, and the browser build already takes files from it. In the SDK, every app that wants a logo would download about 3 MB of JavaScript. The docs keep `docs/mermaid.min.js`, which `mdbook-mermaid` installs.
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
| Startup changes collide with CLI-09 and CLI-10 | This plan leaves `main.rs` alone; the CLI adopts the logging code after that plan extracts startup |

# Related plans

- [Establish the CLI composition boundary](../refactors/core/cli-composition-boundary.md) owns `acorn-cli` startup and exit handling. Its CLI-09 and CLI-10 can use this crate, but do not wait for it.
- [Create RevealJS presentations](revealjs-presentations.md) added the `ornl` theme, which now takes its images from the SDK.
- [Publish the ACORN workspace design system](../refactors/published-workspace-design-system.md) covers browser apps and owns the LEAF package, which copies the acorn and leaf.

# Handoff

SDK-01 to SDK-08 were carried out on 2026-12-26 on `feat/acorn-sdk`, from baseline `d34183123cddda0d7e0581cf345e8388afe5f2b3` (commit `d9e80f7a`). On 2026-12-27, SDK-10 merged `main` at `10df05ad` as `409b0d67` without a conflict: the two sides had changed no file in common. SDK-11 followed as `ea970d63`. The branch is not pushed.

Before the release: 0.9.0 is already on crates.io, so run `make release-version` with a new version first. The tag then publishes `acorn-sdk` and `acorn-export` for the first time.

## Results

| Check | Result |
| --- | --- |
| `acorn` help, version and completions for six shells, before and after | Identical bytes |
| Fact sheet, 300 dpi | Identical pixels |
| Updates report, 300 dpi | Differs only at the edges of the footer logo; no difference seen at 900 dpi |
| 68 decks, before and after | The 17 ORNL decks are 868 bytes smaller; the first slides of each, up to four, have identical pixels. The rest keep their size |
| `deck-smoke.mjs` in Chromium, Firefox and WebKit | Passed |
| Browser WASM, three builds in one folder | **Over the limit by about half a kilobyte.** `main` 14,954,165 bytes; merged 14,955,717 (+1,552); with SDK-11 14,955,758 (+41). The limit is 1 KB. The increase is the code that recolors and labels a drawing. Sizes from different folders differ by over 11 KB, so compare only builds from one folder |
| Diagram and math libraries served by the browser, before and after SDK-11 | Identical bytes |
| Plan with a Mermaid and a Pikchr diagram, exported by `acorn` after SDK-11 | Both drawn. No export was made just before; the renderers and the drawing code have the same bytes as before |
| Web build and browser tests from `AGENTS.md`, `make web-test-engines`, `make web-lint`, `make design-check` | Passed on the final code |
| `docs/src/_assets/acorn.svg` and `leaf.svg`, and the LEAF package | Unchanged, so the banners were not viewed again |
| Workspace Clippy with all features, `make check-wasm`, `make cli-starter-check`, image and release list checks, `cargo shear`, `make rubric-check` | Passed on the final code |
| Workspace tests, final code | 4,640 run, 44 skipped. 4,638 passed; two reached the 120-second limit while a release build was running, and passed when repeated alone |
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

## SDK-09 — Publish the first release

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: the branch is on `main`, and the owner has tested it and tags the release. The tag publishes the crate and the logos
- Exact write set: the version bump from `make release-version`, `CHANGELOG.md`, the version tag, and the crates.io release that CI makes from it
- Primary integration lock: release publication
- Outcome: `acorn-sdk` is on crates.io with the other ACORN crates, and an app outside this repository builds against it.
- Focused validation: `make book`; docs.rs renders every feature; an app in an empty folder builds the starter against the published version
- Handoff: Record the version. Retire this plan.
