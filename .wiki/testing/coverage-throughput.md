---
okf_version: "0.1"
type: Plan
title: Speed up the local test and coverage loop
description: Remove forced rebuilds, fixture-crate scope, and unbounded sleep-bound test time from `make cover` and `make test` so iteration uses incremental scoped runs.
created: "2026-10-14"
updated: "2026-12-16"
difficulty: medium
impact: medium
package: [acorn-lib, acorn-cli, acorn-cmd]
tags: [testing, coverage, tarpaulin, nextest, developer-workflow, throughput]
status: in-progress
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `Makefile cover/cover-cli/cover-lib`, `Cargo coverage profile`, `CI coverage job`, `nextest configuration inventory`; overlapping history through `b8579271` and the existing uncommitted tree. All three coverage targets still use --force-clean. No checked-in nextest timeout policy or measured incremental-coverage handoff closes COVT-01 onward. Current full-suite test success supplies correctness evidence only, not throughput improvement. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Measured evidence — 2026-12-16

All timings in this plan come from a Claude Code cloud container (4 vCPU, 15 GiB RAM, roughly 60 GiB writable disk, Rust 1.100.1, cargo-tarpaulin 0.38.1, cargo-nextest 0.9.114) at `4708c85`, not from a developer workstation. Treat them as relative before/after numbers; absolute times on a laptop will differ.

- `make cover-lib` covers almost nothing: `acorn-lib` defaults to `std` only, so `-p acorn-lib` builds 4 test binaries, runs 12 tests, and reports 41/20614 lines (0.20%) across 202 files. It is a cheap smoke check of the tarpaulin toolchain, not a meaningful library coverage number.
- `.config/nextest.toml` exists (trybuild test group only); it has no timeout or slow-test policy.
- Baseline full `make cover` (with `--force-clean`) did not finish on this machine: after 33m14s wall clock it failed with `No space left on device` because `target/coverage` reached 55 GB (42 GB of build output, 13 GB incremental). Single instrumented test binaries are 1.5–1.9 GB each with `debug = 1`. The plain `cargo build --profile coverage` of the CLI that `make cover` runs first took 11m53s of that.
- COVT-01 (forced clean removed, `make cover-clean` keeps it): `make cover-lib` cold 220 s (241 s before, with `--force-clean`), warm 3 s, after touching `crates/acorn-lib/src/lib.rs` 4 s. The warm lcov file is byte-identical to the baseline lcov (same 202 files, same 41/20614 lines).
- COVT-04 (`[profile.coverage]` `debug = 0` and dependency `opt-level = 0`; `COVER_ARGS` passes `--rustflags=-Cdebuginfo=0`): `cargo tarpaulin --print-rust-flags` shows tarpaulin adds `-Cdebuginfo=2` to every crate unless `--rustflags` sets debuginfo, which is why the profile's `debug = 1` never limited artifact size. A scoped `-p acorn-core` probe went from 237 s and 3.1 GB (tarpaulin defaults) to 144 s and 1.0 GB without DWARF, then 43 s and 1.1 GB with unoptimized dependencies. All three lcov files list the same 158 files and 8421 lines with the same hit/miss state on every line; only execution counts differ between runs. Test runtime rose from 2.2 s to 4.1 s in that probe.
- Full `make cover` with COVT-01 and COVT-04 now finishes: cold 19m02s (CLI prebuild 5m19s, instrumented build 8m34s, tests about 5 min), 23 GB under `target/coverage`, 3970 passed, 0 failed, 48 ignored, 62.94% (29798/47342 lines, 386 files). Warm rerun 4m31s; it differed by 3 covered lines (29801), from nondeterministic test paths. `make check-dependencies` passes.
- COVT-02 (`make cover` adds `COVER_SCOPE`: `--workspace --exclude acorn-downstream-host-fixture --exclude xtask` plus `--exclude-files` for their sources; `make cover-all` keeps the unscoped run): warm scoped 4m32s, 380 files, 29388/46384 lines (63.36%); warm `cover-all` 4m34s, 386 files, 29802/47342 (62.95%). The 6 dropped files are `xtask` and the fixture: 958 lines, 410 covered, 33 `xtask` tests. Product-crate lines match line for line except 4 lines in `crates/acorn-cli/src/commands/infer/mod.rs`, within the run-to-run variation seen between two identical full runs. Scoping saves little time because those members are small; its value is that the default report measures product code. GitLab CI's `coverage` job calls `make cover`, so CI now reports the scoped number.
- COVT-03 (`.config/nextest.toml` `slow-timeout = { period = "30s", terminate-after = 4 }`; Makefile `SLOW_TESTS` filter with `make test-quick` and `make test-slow`): `make test` runs 3970 tests in 42 s of test time (52 s wall clock), all passing. Eight tests took 3 s or more: two `acorn-schema` vocabulary fixture tests (13.0 s and 3.1 s, CPU-bound), the `acorn-core` trybuild `untrusted_ui` case (7.3 s), `acorn-host` `test_version_probe_timeout` (5.0 s), two `acorn-lib` MCP client cancellation tests (4.0 s and 3.3 s), an `acorn-lib` normalization property test (3.8 s), and an MCP analysis-service test (3.4 s). `make test-quick` runs the other 3962 in 26 s (36 s wall clock); `make test-slow` runs the 8 in 16 s. `make test` still runs all of them. No test source changed: the sleeps listed above do not dominate suite time. `make test` and `make test-all` now pass `CARGO_BIN_EXE_acorn`, because without it 3 `acorn-cli::check` tests fail to locate the CLI (as the existing `CLI_TEST_BIN` comment describes). `make test-all` runs 4018 tests in 49 s; 38 ignored tests fail on this machine because they need blocked hosts (code.ornl.gov, api.citeas.org, GitHub/GitLab APIs) or a desktop credential store or real host companions, and none hit the timeout. The longest test in either run took 12.6 s, well under the 2-minute limit.

# Goal

Make the local verification loop fast enough to run after every change. Coverage is a developer-feedback tool; today a single `make cover` is dominated by a forced clean rebuild of the whole workspace, so developers either skip it or scope it informally.

# Current evidence

November 12 targeted currency check at `6c2a51b8`: the forced-clean recipes and missing nextest configuration remain; the workspace now has 17 members and GitLab CI runs coverage. Historical suite/package counts below have been removed where not remeasured. The separate [Blaze pilot](../refactors/blaze-development-pilot/index.md) evaluates native incremental builds and does not replace this plan's tarpaulin or slow-test work.

- Resolved by COVT-01: `cover`, `cover-cli`, and `cover-lib` no longer pass `--force-clean`; `make cover-clean` keeps the clean-stage run.
- The workspace has 17 members, including heavy optional dependencies (`duckdb`, `chromiumoxide`, `tonic`, `lychee-lib`) owned by `acorn-cli`, `acorn-lib`, `acorn-schema`, and `acorn-server`.
- Resolved by COVT-02: default `make cover` excludes `tests/downstream-host` and `xtask`; `make cover-all` still runs their tests.
- Resolved by COVT-03 (measured, see above): wall-clock-bound tests were expected to dominate once rebuilds were removed, but the whole suite takes 42 s. Original list: `crates/acorn-cmd/tests/execution.rs` sleeps 700ms and 75ms, `crates/acorn-lib/src/io/mcp/tests/client.rs` has 30-second retry sleeps, `crates/acorn-cli/src/commands/download/tests/mod.rs` polls with 150ms sleeps, and `crates/acorn-lib/src/io/api/webhooks/mod.rs` polls at 10ms.
- Resolved by COVT-04: the coverage profile no longer inherits optimized dependency codegen or DWARF.
- Resolved by COVT-03: `.config/nextest.toml` sets a per-test timeout.
- `.gitlab-ci.yml` has a `coverage` job calling `make cover` for merge requests and the default branch. Changes to this shared target therefore affect both local and CI coverage; preserve its reporting contract and inspect resulting lcov file totals.
- Earlier `cargo tarpaulin --help` inspection reports `-j, --jobs <N>` defaults to the CPU count; concurrency tuning still requires measurement. Tarpaulin does not run doctests unless `--doc` is passed, so doctests are not part of `make cover`; `make doctest` is already separate.
- Tarpaulin supplies its own `--test-threads` unless `--implicit-test-threads` is passed. Whether that helps is an empirical question, not an assumption.

# Project code boundaries

- **Update:** `Makefile` coverage and test targets; `.config/nextest.toml`; `[profile.coverage]` in the root `Cargo.toml`; `AGENTS.md` inner-loop guidance.
- **Create:** `.config/nextest.toml` and a named slow-test gate target.
- **Delete:** none. No test may be removed or silently skipped to gain time.

# Dependencies

Independent of every feature and refactor plan; it owns only developer-workflow surfaces. It shares the `CI/build` lock and the workspace graph lock, so it must not run concurrently with Podman migration, runner-pool, PID verification, or export fuzzing phases that own `Makefile` or `.gitlab-ci.yml`. Test-source edits in EXP-03 must observe the exact write sets of any concurrent CLI or MCP phase touching the same test modules.

# Work

1. Remove the forced clean stage from the default coverage targets and keep the clean build available under an explicit target.
2. Scope default coverage to product crates and document the scoped inner loop.
3. Give every sleep- or network-bound test a bounded timeout and a named slow gate, so no test can consume minutes silently.
4. Stop paying optimized codegen for dependencies in the coverage profile, provided line mapping is unchanged.

# Validation

- Record cold and warm wall clock and compile time for the coverage target before and after each phase; a phase that does not reduce a measured number is reverted rather than kept.
- Compare lcov line and file totals before and after scoping so any coverage reduction is recorded, not concealed.
- Run `make test` and `make test-all` after every test-source change and confirm no test silently stops running by default.
- Run `make check-dependencies` after any manifest or profile change.

# Acceptance criteria

- A second consecutive `make cover` run reuses instrumented artifacts instead of rebuilding the workspace.
- The default local coverage target excludes fixture-only members while an unscoped full-workspace run remains available.
- No test is skipped by default without a named gate that runs it.
- Coverage line mapping is unchanged by profile tuning.
- The recommended inner loop is documented where developers already look.
- The measured before/after wall clock and recommended inner loop are recorded in durable developer documentation before this plan is retired.

# Out of scope

Splitting `acorn-lib` is a package-ownership decision owned by the [crate boundary architecture](../refactors/crate-boundary-architecture.md) coordination record, not a test-throughput change; its performance effect needs measurement. Adding new CI coverage thresholds is outside this plan. Preserve the existing CI coverage job and reporting when changing shared Make targets.

# Execution phases

## COVT-05 — Publish the measured loop and retire

- Status: in-progress
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `docs/src/learn/developer.md`, `.wiki/testing/coverage-throughput.md`, `.wiki/testing/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: developer verification guidance
- Outcome: Publish cold/warm measurements, coverage scope and line-mapping evidence, the named slow gate, and the recommended inner loop; retire this plan.
- Focused validation: Run the full local loop once, verify the documented targets and links, and validate the wiki.
- Handoff: Delete this plan and its index, network, and lane entries after measurements survive in developer documentation.
