---
type: Plan
title: "Bound and extend portable diff operations"
description: "Add deterministic resource limits, safe output boundaries, complete patch construction, configurable unified rendering, and bounded sequence-aware array diffs."
created: "2026-09-30"
updated: "2026-12-17"
difficulty: high
impact: high
package: [workspace, acorn-diff, acorn-lib, acorn-cli]
tags: [refactor, diff, security, performance, portability, api]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-diff/src/lib.rs and json_patch/`, `benches/diff.rs`, `diff tests`, `docs/src/packages/acorn-diff.md`; overlapping history through `b8579271` and the existing uncommitted tree. Portable deterministic diff/patch and benchmark surfaces exist; typed resource budgets, richer patch/sequence APIs and resource-failure tests remain distinct work. Existing generic test success is not evidence for absent limits. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Implemented contract — 2026-12-17

DIF-02 to DIF-05, DIF-08, DIF-09 and DIF-10 landed on branch `claude/project-thread-6tjjg4` (PR 9, commits `344bbf5`..`9e56455`), with INV-13's apply-oracle tests (`71482db`). Later phases build on this contract:

- `DiffError::{LimitExceeded { limit, maximum }, Sink}` and `Limit::{AlignmentWork, Depth, InputBytes, Lines, Nodes, Operations, OutputBytes}` are `#[non_exhaustive]`. Every limit is an inclusive ceiling; zero rejects any work that needs the resource.
- `JsonDiffOptions` (const `with_*` setters; no `bon`, so the crate manifest is untouched) defaults to depth 128 (a scalar root has depth 1), 1,000,000 values per document, 100,000 operations, 64 MiB of compact serialized patch including the enclosing `[]`, 1,000,000 alignment-work units and `ArrayDiffStrategy::Positional`. `ArrayDiffStrategy::Sequence` (DIF-10) runs `similar`'s raw Myers over `Value` equality, merges delete/insert runs with `Replace`, and translates them with one target cursor, recursing into paired elements. It aligns an array only when `(n + m)²`, after trimming the common prefix and suffix, fits `max_alignment_work`; otherwise that array is compared positionally. A 4096-element front insertion becomes one `add`.
- `JsonDiffOptions::diff(before, after)` preflights both documents iteratively, then counts visited pairs, operations and exact serialized bytes as each operation is emitted. `DiffValue::diff` stays unbounded and shares the traversal.
- `UnifiedDiffOptions` defaults to 16 MiB and 20,000 lines per input, 64 MiB of output, three context lines and `MissingNewlineHint::Show`. `write` streams to any `core::fmt::Write` sink and never forwards bytes past the ceiling; `diff` returns a `String`. `unified_diff` stays unbounded.
- The 20,000-line default (chosen by Jason on 2026-12-17; worst case about 4 s) is deliberate: `similar`'s line alignment is quadratic on interleaved edits, measured at about 4 s for 20,000 lines and 417 s for 200,000 lines (x86_64 Linux container, release). Byte and line limits are the only deterministic bound on that work; DIF-06 and DIF-07 should not raise them without a new measurement.
- Unified labels are escaped onto one line (`\\`, `\t`, `\n`, `\r`, `\xHH` for other C0 and DEL, `\u{HH}` for C1). Changed content stays raw, so terminal escaping remains DIF-07's host-side job.
- `Operation` has inherent constructors plus `path`, `source` (the RFC 6902 `from` member) and `value`; `JsonPatch` has `from_operations`, `into_operations`, `len`, `iter`, owned and borrowed `IntoIterator`, `FromIterator` and `Extend`. `Rfc6902` delegates to the inherent constructors and is kept; deprecate it in a later release.
- Lone-CR finding (INV-13, `71482db`): `similar::TextDiff::from_lines` treats a lone `\r` as a line terminator, so `unified_diff("a\rb\n", …)` renders ` a\r-b` on one physical line, which LF-only tools such as `patch` cannot apply. `test_lone_carriage_return_is_a_line_break` pins the current output, and DIF-13 owns the fix.
- Validation on `71482db`: `cargo test -p acorn-diff` (54 unit, 5 doc) under default, `--no-default-features --features alloc` and `serde_json/preserve_order`; `cargo clippy -p acorn-diff --no-deps --all-targets` and `cargo fmt -p acorn-diff --check` clean; `cargo check -p acorn-diff --no-default-features --features alloc --target wasm32-unknown-unknown`; `make rubric-check` with `RUBRIC_BASE=origin/main` reported no findings. Workspace `make lint`, `make test` and the fuzz target (DIF-11) were not run.

# Goal

Keep `acorn-diff` pure, alloc-only, and deterministic while making its cost and output trust boundaries explicit. Add bounded entry points for untrusted inputs, complete the public output-oriented patch API, support configurable sink-based unified rendering, and offer sequence-aware arrays without changing the positional V1 default.

# Project code boundaries

- **Update:** `crates/acorn-diff/Cargo.toml`; `crates/acorn-diff/src/{lib.rs,json_patch/mod.rs,json_patch/tests.rs,unified/mod.rs,unified/tests.rs}`; `crates/acorn-cli/src/commands/diff/{mod.rs,tests.rs}`; `crates/acorn-lib/src/analyzer/diff/{mod.rs,tests.rs}`; `crates/acorn-lib/src/analyzer/fix/{preview.rs,tests.rs}`; `docs/src/packages/acorn-diff.md`; and focused `Makefile` or portability-script wiring only when required by the benchmark and feature matrix.
- **Create:** `fuzz/fuzz_targets/diff.rs` with its `fuzz/corpus/diff/` seeds.
- **Shared build files:** DIF-11 edits `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, and `.gitlab-ci.yml` under the CI/build lock, and serializes with INV-12 on `fuzz/Cargo.toml`. No remaining phase edits the workspace manifests or `Cargo.lock`.
- **Delete:** None. Retain the current convenience functions and positional array behavior as compatibility defaults.

# Dependencies and ordering

The crate boundary, alloc/WASM matrix, pointer conformance coverage, package documentation, and low-cost allocation fixes are implemented prerequisites. No external plan blocks the portable core work.

Land the work in this order: bounded error/options contracts, JSON and unified bounded entry points, first-party consumer migration, header and terminal-output handling, patch-container ergonomics, sink-based rendering, then sequence-aware arrays. Sequence alignment must consume the established work limits rather than introduce an unbounded alternate path.

The crate manifest and CI/build entry points are single-writer locks. Changes to `analyzer::fix` serialize with inference work; changes to the CLI diff command remain a leaf and must not take the shared CLI argument or generated-help lock unless its syntax changes.

# Current evidence

- `DiffValue::diff` recursively traverses supplied `serde_json::Value` instances and returns an infallible owned patch with no depth, visited-node, operation, or output ceiling.
- `unified_diff` invokes the default Myers line algorithm with no input or output bound and always allocates the complete output `String`.
- The native `acorn diff` command validates regular files but reads both completely before comparison. Fix previews also retain complete original and proposed documents.
- Unified labels and changed content are emitted verbatim. Newlines or control characters in a label can forge patch headers, while raw changed content is not safe for direct terminal rendering.
- `JsonPatch` exposes only `is_empty` and borrowed operations. The public constructors create individual operations, but consumers cannot assemble or consume a patch without serializing it.
- Arrays are compared by shared index. This is deterministic and correct, but a front insertion can replace every shared element and append one value even though one indexed add would express the change.
- `crates/acorn-diff/benches/diff.rs` (Criterion 0.8.2, `[[bench]] harness = false`) measures one-field object changes, array append, array front insertion, and one changed line in repetitive text, each at 16, 256, and 4096 elements. Each benchmark ID records the patch's operation count and serialized bytes, or the unified output bytes. Baseline on November 26, aarch64 macOS, release profile, 1 s warm-up and 2 s measurement:

  | Case | 16 | 256 | 4096 |
  |---|---|---|---|
  | Object, one field changed | 2.9 µs; 1 op, 51 B | 69 µs; 1 op, 51 B | 1.7 ms; 1 op, 51 B |
  | Array append | 0.11 µs; 1 op, 37 B | 0.68 µs; 1 op, 38 B | 10 µs; 1 op, 39 B |
  | Array front insert | 1.3 µs; 17 ops, 673 B | 19 µs; 257 ops, 10,825 B | 339 µs; 4,097 ops, 182,137 B |
  | Unified, one line changed | 2.8 µs; 156 B | 37 µs; 160 B | 591 µs; 162 B |

  Front insertion grows the patch linearly, at about 44 bytes per element. That supports a default operation limit and the sequence strategy. Object time grows faster than size: about 24 times per 16-fold increase. Allocation count and peak bytes are not measured yet, because `unsafe_code = "forbid"` rules out a hand-written counting allocator. DIF-11 owns adding them.

# Recommendation

## Priority (difficulty ascending, then impact descending)

| Order | Recommendation | Difficulty | Impact |
|---:|---|---|---|
| 1 | Escape unified header labels and sanitize host-owned terminal presentation. | Medium | High |
| 2 | Complete patch construction, access, and owned/borrowed iteration APIs. | Medium | Medium |
| 3 | Add configurable `core::fmt::Write`-based unified rendering. | Medium | Medium |
| 4 | Bound input, traversal, operation, alignment, and output work with typed errors. | High | High |
| 5 | Add an opt-in, bounded sequence-aware array strategy with positional fallback. | High | Medium |

Implementation follows the dependency order below rather than this assessment order: the shared limit contract must exist before first-party output handling and sequence alignment can consume it safely.

## Bounded portable operations

Add a public `DiffError`, `JsonDiffOptions`, and `UnifiedDiffOptions`. JSON options bound traversal depth, visited nodes, emitted operations, and sequence-alignment work. Unified options bound input bytes, line count, and output bytes while configuring context radius and the missing-newline hint. Limits are deterministic under both `std` and alloc-only builds; do not use a clock-only timeout as the portable safety contract.

Add fallible bounded methods alongside the compatibility helpers. Migrate every first-party CLI, semantic adapter, and fix-preview caller to the bounded entry points. File consumers must enforce the byte limit before allocating the complete file; canonicalized values must remain subject to node, depth, operation, and output limits after parsing.

Preflight JSON values iteratively before recursive comparison so excessive programmatically constructed nesting returns `DiffError` before `Value::PartialEq` or traversal can exhaust the stack. Treat zero limits as rejecting non-empty work rather than silently substituting defaults.

## Output and API boundaries

Encode unified header labels onto one physical line by escaping backslash, CR, LF, C0 controls, escape, and DEL with deterministic printable sequences. Preserve ordinary Unicode. Keep changed content byte-for-byte raw in machine output and document that raw patches are not terminal-safe. Host renderers escape control characters only when writing human output to a terminal; redirected `acorn diff` output remains a valid raw patch.

Add inherent constructors and accessors to `Operation`, plus `JsonPatch::from_operations`, `JsonPatch::into_operations`, `JsonPatch::len`, borrowed iteration, and owned iteration. If `Rfc6902` is already part of a released API, retain it as a delegating compatibility trait and deprecate it in a later semver-compatible release rather than removing it here.

Add a `core::fmt::Write`-based unified renderer using `UnifiedDiffOptions`; retain `unified_diff` as the default three-context-line `String` convenience wrapper. The bounded writer counts emitted bytes before forwarding each segment and returns `DiffError` without producing bytes beyond the configured ceiling.

## Sequence-aware arrays

Add `ArrayDiffStrategy::{Positional, Sequence}` to JSON options and keep `Positional` as the default. The sequence strategy uses the existing portable `similar` dependency over `serde_json::Value` equality and hashing, emits only add/remove/replace operations, and never infers move or copy.

Translate the aligned edit script with one current target index: equal elements recurse semantically, deletions remove at the current index without advancing it, and insertions add at the current index and advance it. When the configured alignment-work ceiling is exceeded, deterministically fall back to positional comparison. Test repeated equal values and mixed insert/delete runs explicitly because their index bookkeeping is the highest-risk part of the change.

# Validation

1. Add boundary tests at, below, and above every byte, line, depth, node, operation, output, and array-alignment limit under `std` and alloc-only builds.
2. Prove that limit failures emit no partial returned patch and that sink writers never exceed their output ceiling.
3. Test header labels containing backslash, tab, CR, LF, escape, NUL, DEL, Unicode, and their literal escaped spellings; verify redirected machine output remains applicable.
4. Test patch construction, borrowed/owned iteration, inherent constructors, and compatibility-trait parity for all six RFC 6902 shapes.
5. Continue applying generated positional and sequence patches through the independent `json-patch` oracle, including front/middle/end insertions, removals, repeated values, nested arrays, and fallback boundaries.
6. Benchmark one-field object changes, array append, array front insertion, repetitive multiline text, and maximum accepted inputs. Record allocation count, peak bytes, output size, and elapsed time before changing defaults.
7. Run `cargo test -p acorn-diff` with default, alloc-only, and `serde_json/preserve_order` features; Clippy and rustdoc tests; native and WASM portability checks; focused CLI/analyzer tests; `make lint`; and `make test`.

# Acceptance criteria

- Every first-party diff path uses explicit deterministic limits before processing untrusted or repository-controlled content.
- Excessive input, traversal, output, or alignment work returns a typed error without panic, stack exhaustion, or over-limit output.
- Unified headers remain one physical line, machine output preserves changed content, and terminal presentation cannot execute embedded control sequences.
- Public operations can be assembled into, inspected through, and consumed from `JsonPatch` without a serialization round trip.
- Existing convenience APIs retain three context lines, missing-newline hints, deterministic object ordering, and positional array output.
- Sequence-aware arrays produce valid deterministic patches and fall back to positional behavior at the configured work ceiling.
- The normal and alloc-only dependency graphs remain free of ACORN and host-service dependencies and continue to compile for `wasm32-unknown-unknown`.

# Risks and mitigations

| Risk | Impact | Mitigation |
|---|---|---|
| Limits reject previously accepted large local files. | High | Keep compatibility helpers, expose exact limit diagnostics, and migrate first-party callers with documented policy. |
| Terminal sanitization corrupts machine-readable patches. | High | Sanitize only host-owned terminal presentation; preserve redirected/raw output and test both paths. |
| Sequence edits apply at the wrong shifted index. | High | Use one documented target cursor and verify every generated patch with the independent oracle. |
| Option types expand a deliberately small API. | Medium | Keep one options type per algorithm and retain the current convenience wrappers. |
| Benchmark or feature wiring collides with active CI work. | Medium | Land leaf code first and serialize manifest, Makefile, and CI changes through their existing locks. |

# Related plans

- [Crate boundary architecture](crate-boundary-architecture.md)

# Execution phases

## DIF-06 — Migrate library and fix-preview consumers

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none remaining
- Exact write set: `crates/acorn-lib/src/analyzer/diff/mod.rs`, `crates/acorn-lib/src/analyzer/fix/preview.rs`, `crates/acorn-lib/src/analyzer/diff/tests.rs`, `crates/acorn-lib/src/analyzer/fix/tests.rs`
- Primary integration lock: analyzer diff integration
- Outcome: Use explicit bounded entry points for semantic adapters and fix previews.
- Focused validation: Run analyzer semantic/fix tests for accepted and rejected limits.
- Handoff: Remove DIF-06 and record first-party limit policy.

## DIF-07 — Bound CLI file and terminal output handling

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DIF-06
- Exact write set: `crates/acorn-cli/src/commands/diff/mod.rs`, `crates/acorn-cli/src/commands/diff/tests.rs`
- Primary integration lock: CLI diff command
- Outcome: Enforce byte limits before allocation and sanitize only human terminal presentation.
- Focused validation: Test files, redirects, terminals, oversize input, raw patch applicability, and exits.
- Handoff: Remove DIF-07 and preserve raw-versus-terminal behavior.

## DIF-13 — Treat only LF as a unified line terminator

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-diff/src/unified/mod.rs`, `crates/acorn-diff/src/unified/tests.rs`
- Primary integration lock: acorn-diff public API
- Outcome: Split inputs only after `\n` (keeping `\r\n` intact), for example with `TextDiffConfig::diff_slices` over `split_inclusive('\n')`, and render a final line that ends in a lone `\r` with the missing-newline hint instead of gluing it to the next line.
- Focused validation: Replace `test_lone_carriage_return_is_a_line_break` with the fixed output and add lone `\r` back to the INV-13 apply-oracle line generator.
- Handoff: Remove DIF-13.

## DIF-11 — Run fuzz, benchmark, and portability gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DIF-07, DIF-13
- Exact write set: `crates/acorn-diff/benches/diff.rs`, `fuzz/Cargo.toml`, `fuzz/Cargo.lock`, `fuzz/fuzz_targets/diff.rs` (new), `fuzz/corpus/diff/` (new), `.gitlab-ci.yml`, `docs/src/packages/acorn-diff.md`
- Primary integration lock: CI build entry points
- Outcome: Measure limits/sequence behavior and prove normal, alloc-only, preserve-order, and WASM compatibility.
  - Extend the existing benchmark with the bounded and sequence-strategy cases, and compare them against the baseline in Current evidence.
  - Add allocation count and peak bytes with a dev-only profiler that needs no `unsafe` in ACORN code. If that adds a dev-dependency, split it into its own phase under the workspace manifest lock.
  - Add `acorn-diff` as a dependency of the separate `acorn-fuzz` workspace, which changes `fuzz/Cargo.lock`.
  - Register the `diff` target with a `[[bin]]` entry like the existing three.
  - Add the target to `fuzz-smoke`, with the same 5-second, 2048 MB, and 5-second-timeout limits as the existing targets.
  - `fuzz/Cargo.toml` is shared with [INV-12](../testing/invariant-verification.md#inv-12--add-codec-and-big-o-parse-fuzz-targets), so whichever phase runs second rebases onto the other's entries.
- Focused validation: Run bounded fuzz seeds, including `cargo +nightly fuzz run --fuzz-dir fuzz diff -- -max_total_time=60`, then benchmarks, crate tests, clippy, rustdoc, and WASM checks. Lint the CI configuration.
- Handoff: Remove DIF-11 and retain measured defaults and regression seeds.

## DIF-12 — Document and retire diff hardening

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DIF-11
- Exact write set: `docs/src/packages/acorn-diff.md`, `.wiki/index.md`, `.wiki/refactors/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `.wiki/refactors/acorn-diff-resource-and-api-hardening.md`
- Primary integration lock: diff documentation
- Outcome: Document limits, raw output, patch API, array strategies, and remove the completed plan.
- Focused validation: Run package docs, focused consumers, `make lint`, `make test`, and wiki validation.
- Handoff: Delete this plan and every index, network, and lane entry.
