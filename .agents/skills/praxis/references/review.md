# Reviewing ACORN Rust

What to look for when reviewing ACORN Rust code, in priority order. The first two groups are where real bugs live. Cite ACORN rule IDs from the [rule catalog](rubric.md) where one applies, and let `make rubric-check` find the structural ones (`PRX-ERR-01`, `PRX-FLOW-*`, `PRX-SHAPE-*` and others marked ast-grep) before you read.

## Correctness and soundness

- Any `unsafe` at all (PRX-SAFE-01).
- Panics on reachable paths: `unwrap()`, `expect()`, indexing, `as` casts that wrap, or integer overflow, wherever input from outside can reach them (PRX-ERR-02).
- Trait contracts: a hand-written `Ord` with a derived `PartialEq`, or `Hash` that disagrees with `Eq`. These silently corrupt `BTreeMap`, `HashMap`, `sort` and `dedup`.
- Lock hazards: a `MutexGuard` held across `.await` or returned to a caller, user closures called under a lock, or a poisoned lock recovered with `into_inner`.
- Destructors that panic, block or can fail.
- Trust boundary: model output or fix text leaving `Untrusted` other than through `verify`, a rendering view or an `#[expect]`-annotated `into_unreviewed`/`as_unreviewed` (see [conventions.md](conventions.md#untrusted-model-output)).

## Error handling

- New `?` or early returns (PRX-ERR-01, PRX-FLOW-01).
- Errors that lose information: `map_err(|_| ...)`, or messages without the path, line or value that failed.
- Errors callers can't use: a library's public error that is `()` or `String`, or an error enum without `Display` and `std::error::Error`.
- Panics used for expected failures, or `catch_unwind` used as control flow.
- User-facing JSON entry points not using `eserde::json::from_str` (see [errors.md](errors.md#eserde-multi-error-deserialization)).

## API design

Strict for library crates.

- Parameters: `&String`, `&Vec<T>` or `&Box<T>` instead of `&str`, `&[T]` or `&T`; a `bool` parameter in a public signature; ownership taken and then cloned, or a borrow cloned internally to get ownership.
- Visibility: public fields that should be private, `Rc`, `RefCell` or `Arc` in public signatures, or third-party types leaking into the API.
- Missing standard traits: `Debug` on public types, `Display` on errors, `Default` next to a zero-argument `new()`, and `FromStr` instead of an ad-hoc `from_str` method.
- Naming: `get_` prefixes on getters, `as_`/`to_`/`into_` that don't match their cost and ownership, and `Manager`/`Service`/`Util` names.
- Shape: free functions that should be methods (PRX-SHAPE-01) and thin wrappers (PRX-SHAPE-02).
- Evolution: public enums or structs crossing crate boundaries that should be `#[non_exhaustive]`, or traits that should be sealed.
- Public structs missing `#[serde(deny_unknown_fields)]`, `#[validate(...)]` or `#[validate(nested)]` where they apply.

## Idiom and clarity

- Clones that exist only to satisfy the borrow checker.
- Check-then-unwrap (`if x.is_some() { x.unwrap() }`), and `match` where a combinator is clearer, or the reverse.
- String building with `+`, hand loops that are clearer as iterators, or iterator chains long enough to need a name (PRX-RUST-03).
- Multi-line conditions, scrutinees, guards or arms (PRX-FLOW-02) and misplaced `Err` arms (PRX-FLOW-03).
- `HashMap` iteration order leaking into output or tests.
- `#![deny(warnings)]` in source, `#[allow]` without a reason, and glob imports of external crates.
- Declaration order that breaks the [sorting rules](sort.md) within the changed scope.

## Documentation and tests

- Public items without `///` docs, and docs that restate the name.
- Missing `# Errors` or `# Panics` sections where they apply.
- Logic with no tests, tests that only restate constants, or inline test bodies where a dedicated test file belongs.

## Attribution

Adapted from the BeautifulRust `rust-review` skill (<https://github.com/morganlinton/BeautifulRust>, MIT; see [BeautifulRust-LICENSE](../../BeautifulRust-LICENSE)), edited to follow ACORN's rules.
