# Praxis rubric

Rubric version: **1** (2026-12-14). Bump the version when a rule ID, enforcement or severity changes; never reuse a retired ID.

Each rule has one stable `PRX-*` ID. **Enforced by** names the tool that checks it: `ast-grep:<id>` is a rule in [`rubric/`](../rubric/) (run with `make rubric-check`), `rustc`/`clippy` are workspace lints, and `prose` means it is judgment, checked only in review. The ast-grep rules cannot infer authorship or intent: `error` findings fail only on changed lines, and full scans compare against the per-rule [legacy baseline](../baseline.json).

Severity is the ast-grep severity. `hint` rules are report-only candidates; they never fail a check.

## Safety and errors

| ID | Rule | Enforced by | Severity | Autofix | Fixture |
| --- | --- | --- | --- | --- | --- |
| PRX-SAFE-01 | No `unsafe` | `rustc:unsafe_code` (forbid), `ast-grep:no-unsafe` | error | no | `no-unsafe` |
| PRX-ERR-01 | No `?` operator | `ast-grep:no-question-mark` | error | no | `no-question-mark` |
| PRX-ERR-02 | No bare `.unwrap()` outside tests | `clippy:unwrap_used`, `ast-grep:no-bare-unwrap` | warning | no | `no-bare-unwrap` |
| PRX-ERR-03 | Errors use `color-eyre`; user-facing JSON entry points use `eserde::json::from_str` | prose | — | — | — |

## Control flow and shape

| ID | Rule | Enforced by | Severity | Autofix | Fixture |
| --- | --- | --- | --- | --- | --- |
| PRX-FLOW-01 | No early returns | `ast-grep:no-early-return` | error | no | `no-early-return` |
| PRX-FLOW-02 | One-line conditions, scrutinees, guards and arms | `ast-grep:one-line-conditions` | warning | no | `one-line-conditions` |
| PRX-FLOW-03 | `Err` arms last | `ast-grep:err-arm-last` | warning | no | `err-arm-last` |
| PRX-SHAPE-01 | Prefer a method or trait impl over a free function on a local type | `ast-grep:prefer-impl-method` | hint | no | `prefer-impl-method` |
| PRX-SHAPE-02 | No thin wrapper functions | `ast-grep:no-wrapper-fn` | hint | no | `no-wrapper-fn` |

## Rust (from guidelines)

| ID | Rule | Enforced by | Severity | Autofix | Fixture |
| --- | --- | --- | --- | --- | --- |
| PRX-RUST-01 | Import at the top of the file | prose | — | — | — |
| PRX-RUST-02 | Avoid `mut` | prose | — | — | — |
| PRX-RUST-03 | Iterators and combinators over loops | prose | — | — | — |
| PRX-RUST-04 | Types carry state, not flags or sentinels | prose | — | — | — |
| PRX-RUST-05 | `core` before `std` | prose | — | — | — |
| PRX-RUST-06 | Named exit codes (`exitcode`) | `ast-grep:exit-code-literal` | warning | no | `exit-code-literal` |
| PRX-RUST-07 | Functional style | prose | — | — | — |

## Sorting

| ID | Rule | Enforced by | Severity | Autofix | Fixture |
| --- | --- | --- | --- | --- | --- |
| PRX-SORT-01 | Case-insensitive alphabetical order | prose | — | — | — |
| PRX-SORT-02 | Keep behavior-bearing order | prose | — | — | — |
| PRX-SORT-03 | Docs and attributes move with their item | prose | — | — | — |
| PRX-SORT-04 | Group like constructs | prose | — | — | — |
| PRX-SORT-05 | Rust group order | prose | — | — | — |
| PRX-SORT-06 | `impl` blocks by target type | prose | — | — | — |
| PRX-SORT-07 | `#[cfg(test)] mod tests;` is the module's last item | `ast-grep:test-module-last` | warning | no | `test-module-last` |
| PRX-SORT-08 | `test_*` names, alphabetical, no blank lines, `proptest!` first | prose | — | — | — |

## Repository conventions

| ID | Rule | Enforced by | Severity | Autofix | Fixture |
| --- | --- | --- | --- | --- | --- |
| PRX-DOC-01 | `///` docs on every public item; intra-doc links resolve | `rustc:missing_docs`, `rustdoc:broken_intra_doc_links` | — | — | — |
| PRX-TEST-01 | Dedicated test files over inline test bodies | prose | — | — | — |
| PRX-OUT-01 | CLI status uses `Label::*()` with `tracing`, never `println!`/`dbg!` | `ast-grep:no-println` | hint | no | `no-println` |
| PRX-NET-01 | Network code respects `offline` and uses `acorn-lib` I/O | prose | — | — | — |
| PRX-PORT-01 | Host-only code is feature-gated; `make check-wasm` passes | `make check-wasm` | — | — | — |
| PRX-TRUST-01 | `Untrusted` leaves only via `verify`, a rendering view or an `#[expect]`-annotated `into_unreviewed`/`as_unreviewed` | `clippy:disallowed_methods` | — | — | — |
| PRX-SCHEMA-01 | Public structs use `deny_unknown_fields`, `#[validate(...)]` and `#[validate(nested)]` where they apply | prose | — | — | — |

## Not enforced by tools

Everything in [rust.md](rust.md) after "From guidelines" is judgment and has no rule ID: review it with [review.md](review.md).
