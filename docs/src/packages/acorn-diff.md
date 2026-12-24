# Portable diffs

`acorn-diff` provides deterministic, in-memory diff primitives without depending on other ACORN crates or host services.

Its default `std` feature supports native applications. Disable default features and enable `alloc` for portable and WebAssembly-compatible consumers:

```toml
[dependencies]
acorn-diff = { version = "0.9.0", default-features = false, features = ["alloc"] }
```

## Entry points

| Task | Bounded | Unbounded convenience |
|---|---|---|
| Unified text diff | `UnifiedDiffOptions::diff`, or `write` for any `core::fmt::Write` sink | `unified_diff` |
| RFC 6902 patch between two `serde_json::Value` instances | `JsonDiffOptions::diff` | `DiffValue::diff` |

Use the bounded methods for input you do not control. Every first-party ACORN caller does.

## Limits

Each limit is an inclusive ceiling with a `with_*` setter. A zero limit rejects any work that needs the resource. An exceeded limit returns `DiffError::LimitExceeded`, which names the `Limit` and its maximum, and no partial value. `UnifiedDiffOptions::write` may leave a truncated prefix in the sink, but never more than the output ceiling.

| Limit | Applies to | Default |
|---|---|---:|
| `InputBytes` | Each unified input | 16 MiB |
| `Lines` | Each unified input | 20,000 |
| `OutputBytes` | Unified text, or the compact serialized patch | 64 MiB |
| `Depth` | Each JSON document; a scalar root has depth 1 | 128 |
| `Nodes` | Each JSON document | 1,000,000 |
| `Operations` | Emitted JSON Patch operations | 100,000 |
| `AlignmentWork` | One array under the sequence strategy | 1,000,000 |

The line ceiling is what bounds unified alignment time, which grows quadratically when many edits interleave. Measure before you raise it.

## Unified output

Only `\n` ends a line, as in LF-based patch tools. `\r\n` stays intact and a lone `\r` is ordinary content. A final line without `\n` is followed by `\ No newline at end of file`, unless `MissingNewlineHint::Omit` is set.

Labels are escaped onto one line, so they cannot forge headers. Changed content is written byte for byte to keep the patch applicable, which means it is **not safe to print to a terminal**. ACORN's native commands escape it with `acorn_host::terminal::stdout_text`, and only when standard output is a terminal.

## JSON Patch

Generated patches use deterministic object-key ordering and the `add`, `remove`, and `replace` operation subset. `Operation` has validated constructors for all six operation shapes and the accessors `path`, `source` (the RFC 6902 `from` member) and `value`. `JsonPatch` is a collection of operations: build it with `from_operations` or `collect`, inspect it with `len` and `iter`, and consume it with `into_operations`. The `Rfc6902` trait remains as a compatibility alias for the constructors.

`ArrayDiffStrategy` selects how arrays are compared:

- `Positional`, the default, compares elements that share an index. An insertion at the front replaces every later element.
- `Sequence` aligns elements first, so the same insertion is one `add`. Aligning `n` and `m` elements, after trimming their common prefix and suffix, costs `(n + m)²` work units. An array that exceeds `AlignmentWork` is compared positionally instead of failing. Moves and copies are never inferred.

## Measured cost

These release-profile timings come from one x86-64 Windows workstation on 2026-12-24. Use them to compare cases, not as targets. Heap figures come from the separate `allocations` benchmark, because its profiling allocator slows every allocation.

| Case at 4,096 elements or lines | Time | Output | Heap blocks | Peak heap |
|---|---:|---:|---:|---:|
| Object, one field changed | 2.0 ms | 1 operation | 784 | 117 kB |
| Array append, positional | 70 µs | 1 operation | 27 | 131 kB |
| Array front insertion, positional | 1.2 ms | 4,097 operations | 8,230 | 544 kB |
| Array front insertion, sequence | 88 µs | 1 operation | 30 | 131 kB |
| Unified, one changed line | 0.82 ms | 162 bytes | 62 | 426 kB |

Two cases probe the limits:

- Two arrays of 500 elements with nothing in common use the whole default `AlignmentWork` budget and take 4.9 ms.
- Two texts that repeat many of the same lines in different orders are the slow case for unified output: 0.71 s at 5,000 lines, and about 12 s at the 20,000-line ceiling. Set a lower `max_lines` where a caller must stay responsive.

The `diff` fuzz target checks that limits are inclusive, that JSON patches apply through an independent RFC 6902 implementation, that unified diffs rebuild the revised text, and that no input panics. A 60-second run executed 516,691 inputs without a failure. To repeat these measurements:

```bash
cargo bench -p acorn-diff --bench diff
cargo bench -p acorn-diff --bench allocations
cargo +nightly fuzz run --fuzz-dir fuzz diff -- -max_total_time=60
```

## ACORN integration

ACORN-specific format detection and canonicalization live in `acorn::analyzer::diff`. Without `--method`, the [`acorn diff BEFORE AFTER`](../cli-reference/commands/diff.md) command compares files in the same metadata standard and can emit unified output or JSON Patch. `SemanticDiff::compare` applies the default limits and returns `SemanticDiffError::Limit` instead of falling back to a raw text diff. The command's separate `--method` mode uses the portable `acorn_core::similarity::compare` facade; it does not change the `acorn-diff` package API.
