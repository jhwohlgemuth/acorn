# AGENTS.md

ACORN (Accessible Content Optimization for Research Needs) is a Rust CLI and library for maintaining and validating research activity data (RAD). This file holds always-on rules and pointers; load detailed guidance only when a task needs it.

## Skills

| When | Use |
| --- | --- |
| `.wiki` plans are created, reviewed, updated, executed, pruned, or retired | **Required:** [planning](./.agents/skills/planning/SKILL.md) |
| A process, workflow or architecture diagram is drawn, revised or rendered in Pikchr or Mermaid | **Required:** [diagrams](./.agents/skills/diagrams/SKILL.md), reading its shared style and the chosen technology's reference |
| Any Rust is written, changed or reviewed; declaration order; ACORN recipes (schema fields, CLI commands, analyzers, export, tests, debugging, unwrap fixes, eserde, logging, feature flags); ast-grep rules | **Required:** [praxis](./.agents/skills/praxis/SKILL.md), loading only the reference it routes to |

`praxis` is the single code-oriented skill. Its Rust and review references adapt parts of [BeautifulRust](https://github.com/morganlinton/BeautifulRust/tree/main/skills) under its [MIT license](./.agents/skills/praxis/BeautifulRust-LICENSE); the former `rust-best-practices` and `rust-review` skills were removed and `sort` became its sorting reference (`/praxis sort`). Do not apply BeautifulRust's suggested lint configuration. Rule IDs (`PRX-*`) are in its [rule catalog](./.agents/skills/praxis/references/rubric.md).

## Context discipline

- Do not read `.wiki/progress.md` unless resuming planned work or a draft; then read only its relevant section.
- Read the specific plan, module, or reference a task needs. Avoid repository-wide scans and full-file dumps when a focused read suffices.
- Start a fresh session for unrelated work; carry state through `.wiki/progress.md` checkpoints rather than conversation history.

## Working style

- State assumptions and tradeoffs; stop and ask when ambiguity would materially change the result.
- Make the smallest scoped change that solves the request; avoid speculative abstractions and unrelated cleanup.
- Prefer immutable, composable and side-effect-free transformations when they make the code clearer.
- Define observable success criteria and run focused checks that verify them.

## Banner assets

- Before creating or editing an ACORN banner, read the [banner asset guide](./docs/src/_assets/README.md).
- Treat `docs/src/_assets/` as the source of truth, except for `acorn.svg` and `leaf.svg`; do not hand-edit staged files under `crates/acorn-web/assets/generated/`.
- Shared images (acorn, leaf, ORNL and DOE logos) have one source, `crates/acorn-sdk/assets/`. Rust code reads them from `acorn_sdk::assets`; never add another copy. After changing one, run `make brand-images`; `make brand-images-check` rejects changed copies and duplicates.
- Keep one shared `acorn.svg` and one shared `leaf.svg`. Compose them into every banner with relative references, keep `a`, `c`, the complete `r`, and `n` independently addressable, and keep the USWDS flag isolated in its theme folder.
- Preserve each banner's canvas, relative references, source-order layering, and pixel alignment unless the requested design change requires otherwise. Update the focused acceptance assertions whenever an intentional placement or composition change alters their contract.

## Rules

- No `unsafe` (`unsafe_code = "forbid"`).
- No `?` operators in new Rust code.
- No early returns in new code.
- Keep `if`/`while` conditions, `match` scrutinees, match guards and non-block match arms on one line (wrapped `|` alternatives excepted); use named intermediate values for longer expressions. Put `Err` arms last while preserving error precedence.
- Follow the `praxis` [sorting reference](./.agents/skills/praxis/references/rust.md#sorting) for declaration order and spacing within the changed scope.
- Prefer a method on a type, or a trait impl, over a free function whose first parameter is a type the crate declares; avoid thin wrapper functions that only forward their arguments. Exceptions are listed in the `praxis` [Rust reference](./.agents/skills/praxis/references/rust.md#control-flow-and-shape).
- No new `error`-severity findings from `make rubric-check` (Praxis ast-grep rules) on changed lines.
- Prefer dedicated test files over inline test bodies beside production code. Declare `#[cfg(test)] mod tests;` at the end of the subject module; sort independent `test_` functions alphabetically without blank lines between them.
- A module with a dedicated test submodule uses `name/mod.rs` plus `name/tests.rs` (or `name/tests/mod.rs`), never `name.rs` plus `name/tests.rs`.
- Every public item has `///` docs (`missing_docs = "deny"`); intra-doc links must resolve.
- No bare `.unwrap()` in production code (`unwrap_used = "warn"`; allowed in tests). See `praxis` errors reference.
- No new warnings from `cargo clippy --workspace --no-deps --all-targets`; code is `cargo fmt` clean.
- Errors use `color-eyre`; user-facing JSON entry points use `eserde::json::from_str`.
- Model output and fix proposal text are `Untrusted`; leave them only via `verify`, a rendering view such as `terminal()`, or an `#[expect]`-annotated `into_unreviewed`/`as_unreviewed`. See `ARCHITECTURE.md` (Inference trust boundary).
- New public structs use `#[serde(deny_unknown_fields)]` where appropriate, `#[validate(...)]` attributes, and `#[validate(nested)]` on nested fields.
- CLI status output uses `Label::*()` from `acorn_host::terminal` with `tracing`, never bare `println!`.
- Network code respects the `offline` flag and uses `acorn-lib` I/O utilities.
- Host-only code is feature-gated (`std`, `net`, and others in `crates/acorn-lib/Cargo.toml`); keep `make check-wasm` passing.
- After changing browser workspace files (anything under `crates/acorn-web/`, including `assets/`, `geospatial/` and `scripts/`), run the build and browser-test steps of `make web-pages-check`: `MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" make web-pages WEB_BASE_PATH=/acorn`, then the same for `make web-test-pages`. Skip its first step, `web-stop`, which stops the user's local web servers; run `web-pages-check` itself only when asked. A smoke failure that appears only some of the time is a race to fix, not a run to repeat.
- A browser workspace UI change (markup, styles, themes, states, keyboard behavior or artwork) also changes Storybook and the published LEAF design system. Update them in the same change by following [When the workspace UI changes](./crates/acorn-web/design-system/README.md#when-the-workspace-ui-changes), then run `make design-check`. It does not detect specimen markup or recipe text that no longer matches the app.
- Update `ARCHITECTURE.md` for structural changes, `README.md` for user-facing features, and this file when a new always-on rule emerges.

## Commands

```bash
make lint          # format and lint
make test          # cargo nextest run
make test-all      # include ignored tests
make cover         # tarpaulin coverage; warm runs reuse target/coverage (make cover-clean rebuilds from scratch)
make check-wasm    # portable acorn-lib check (needs wasm32-unknown-unknown)
make deck-design   # live before/after view of slide templates and themes (deck-design-once for one pass)
make help-cli      # regenerate CommandLineHelp.md after CLI changes
make help          # list all make targets
```

Focused tests: `cargo nextest run --package <crate> <filter>`. Run from source with `cargo run --bin acorn -- <args>`.

## Concurrent implementation

When multiple implementations share a working tree:

- Declare and stay within each assignment's exact write set; do not edit files owned by concurrent work without explicit coordination.
- Do not run workspace-wide formatting while another implementation is editing.
- Run focused tests independently. Serialize final `make lint`, `make test`, and portability gates through one agent after all implementations are stable.
- If a concurrent change temporarily breaks compilation, wait or coordinate with its owner instead of patching their files.
- Respect dependencies and exclusive locks in [.wiki/parallel-execution.md](.wiki/parallel-execution.md).

## Ask before

Stop and ask when requirements are ambiguous, a change would restructure command flow, a trade-off affects performance or memory, a schema change may break compatibility, or required test fixtures do not exist.

## Planning wiki

[.wiki/index.md](.wiki/index.md) is the entry point for refactor, fix, migration, and implementation plans. Before implementing planned work, verify the plan's evidence against current code. The planning skill defines plan metadata, phase rules, pruning, and retirement.

## Workspace

Crates live in `crates/`: `acorn-cli`, `acorn-cmd`, `acorn-core`, `acorn-host`, `acorn-lib`, `acorn-analysis`, `acorn-assistant`, `acorn-diff`, `acorn-export`, `acorn-macros`, `acorn-schema`, `acorn-sdk`, `acorn-service`, `acorn-server`, `acorn-daemon`, `acorn-desktop`, `acorn-tui`, `acorn-wasm`, and `acorn-web`. Each crate's `Cargo.toml` `description` states its purpose; [ARCHITECTURE.md](ARCHITECTURE.md) explains boundaries.

- Repository: https://code.ornl.gov/research-enablement/acorn
- Browser workspace: https://acorn.ornl.gov; documentation: https://acorn.ornl.gov/docs/
- License: MIT; version in `[workspace.package].version` of `Cargo.toml`; Rust edition 2021 (set per crate); minimum Rust in `rust-version`.
