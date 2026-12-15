# Sorting

Formerly the standalone `sort` skill. Load it directly with `/praxis sort`. Rule IDs are `PRX-SORT-*` in the [rule catalog](rubric.md#sorting).

Apply deterministic ordering only within the scope of the requested change. Preserve comments, attributes, visibility, and implementation bodies while reordering.

## Alphabetic sorting

- **PRX-SORT-01:** Sort by the relevant identifier using case-insensitive lexical order unless the language or repository convention requires another order.
- **PRX-SORT-02:** Sort only constructs whose source order does not carry behavior, dependency, or explanatory meaning. Preserve intentional semantic ordering, such as match arms whose order determines behavior, ordered pipeline stages, protocol fields, or examples that build on one another.
- **PRX-SORT-03:** Keep a declaration's documentation comments, attributes, and attached conditional-compilation attributes with that declaration.

## Construct grouping

**PRX-SORT-04:** Group like constructs together before sorting alphabetically:

- Imports: do not edit them; `rustfmt` sorts them.
- Constants, type aliases, traits, enums, structs, implementations, free functions, and tests: keep each kind contiguous when reorganizing a file.
- Tests: group tests with their subject module or feature; sort independent tests alphabetically by name.
- `impl` blocks: group by implemented target type, as below.

Do not create empty narrative sections or extra blank lines solely to sort code. Preserve the file's existing spacing style.

## Rust group order

**PRX-SORT-05:** Order the groups as follows, each sorted alphabetically by its identifier:

0. Imports (always at the top of the file, sorted by rustfmt)
1. Constants
2. Type aliases
3. Traits
4. Enums
5. Structs
6. Implementations
7. Free functions
8. Tests

Add one blank line after imports and before tests. Do not add extra blank lines between other groups.

## Rust implementations

**PRX-SORT-06:** Sort top-level `impl` blocks alphabetically by their implemented target type:

- `impl Foo` sorts under `Foo`.
- `impl Bar for Foo` also sorts under `Foo`, not under `Bar`.
- Group every implementation for the same target type together.
- Within a target-type group, sort by the complete `impl` header as a deterministic tie-breaker.
- Keep preceding attributes, such as `#[cfg(...)]`, attached to the implementation block they modify.

For example, order these blocks by `Document`:

```rust
impl Document { ... }
impl From<Input> for Document { ... }
impl MarkdownSupport for Document { ... }
```

## Test modules

- **PRX-SORT-07:** Declare `#[cfg(test)] mod tests;` as the last item of the subject module, preceded by one blank line.
- **PRX-SORT-08:** Name test functions `test_*`, sort them alphabetically within the `tests` module, and put no blank lines between them. `proptest!` blocks come first, directly before the other test functions.
