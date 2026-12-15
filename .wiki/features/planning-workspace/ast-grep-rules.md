# ACORN Dev ast-grep rule drafts

Draft rules for [PWB-10B](index.md#pwb-10b--implement-the-first-acorn-dev-ast-grep-rule-set). PWB-10A owns the final rule IDs and the `ACD-*` source-rule names used in each `note`; PWB-10B moves these files under `.agents/skills/acorn-dev/` and writes their `ast-grep test` cases.

## Evidence

Drafted 2026-12-14 and run with `@ast-grep/cli` 0.51.4 (tree-sitter Rust) from a scratch project, not from the repository. The tool is not yet pinned; pinning it and recording its license and checksum is still a PWB-10B prerequisite.

- **Fixture:** every rule produced exactly the expected findings on the [fixture](#fixture) below.
- **Repository scan (uncommitted tree on `02150d63`, `crates/`, files under `tests/` and `tests.rs` excluded):**

| Rule | Severity | Findings | Files |
| --- | --- | ---: | ---: |
| `no-question-mark` | error | 127 | 25 |
| `no-early-return` | error | 101 | 31 |
| `one-line-conditions` | warning | 1,898 | 356 |
| `err-arm-last` | warning | 189 | 60 |
| `prefer-impl-method` | hint | 88 | 49 |
| `no-wrapper-fn` | hint | 69 | 44 |

These counts are the starting legacy baseline. `one-line-conditions` findings are mostly rustfmt-wrapped arm bodies: method chains and multi-line call arguments after `=>` (about 1,690), then multi-line or-patterns and guards (about 130), `match` scrutinees (55) and `if` conditions (29). Because the rules flag existing code this widely, the error-level rules can only gate new or changed lines until the baseline is paid down.

## Decisions for PWB-10A

- **Long or-patterns:** an arm such as `| A | B | C …` that is longer than `max_width = 150` cannot fit on one line, so rustfmt wraps it. Either exempt or-patterns that fit no other way, or require a `matches!` helper or a method on the enum.
- **Block-like arm bodies:** the draft treats `match`, `if`, loop, `unsafe` and `async` bodies like a `{ … }` block, allowed when their header stays on the arm's line. Closures and call arguments are not exempt.
- **Thin method wrappers:** `no-wrapper-fn` also reports a function whose body is one method call on a parameter, such as `text.len()`. Keep that, or require at least one forwarded argument.

## Shared utilities

`utils/boundary-fn.yml` excludes `main` and functions marked as framework or test entry points. Attributes are preceding siblings in tree-sitter Rust, so the rule walks back over attributes and comments.

```yaml
id: boundary-fn
language: rust
rule:
  kind: function_item
  any:
    - has: { field: name, regex: '^main$' }
    - follows:
        kind: attribute_item
        regex: '\b(component|wasm_bindgen|tauri::command|test|tokio::test|rstest)\b'
        stopBy: { not: { any: [{ kind: attribute_item }, { kind: line_comment }, { kind: block_comment }] } }
```

`utils/err-arm.yml` matches an arm whose pattern is `Err(…)` or `Result::Err(…)`. `match_arm_leading_pipes = "Always"` makes each pattern an `or_pattern`, so both shapes are covered.

```yaml
id: err-arm
language: rust
rule:
  kind: match_arm
  has:
    field: pattern
    any:
      - has: { kind: tuple_struct_pattern, has: { field: type, regex: '(^|::)Err$' } }
      - has: { kind: or_pattern, has: { kind: tuple_struct_pattern, has: { field: type, regex: '(^|::)Err$' } } }
```

## Rules

### `no-question-mark`

```yaml
id: no-question-mark
language: rust
severity: error
message: Handle this error explicitly instead of propagating it with `?`.
note: ACORN Dev rule ACD-ERR-01. Match on the Result or Option, or use a combinator such as map_err, and_then or unwrap_or_else.
rule:
  kind: try_expression
ignores: ['**/tests/**', '**/tests.rs', '**/benches/**']
```

### `no-early-return`

A `return` is allowed only as the last statement or tail expression of a function or closure body. Returns inside `if`, `match`, loops and `let … else` are flagged.

```yaml
id: no-early-return
language: rust
severity: error
message: Avoid early returns; let the function flow to its tail expression.
note: ACORN Dev rule ACD-FLOW-01. Restructure with if/else, match or combinators so the result is the body's final expression.
utils:
  callable-body:
    kind: block
    inside:
      any: [{ kind: function_item }, { kind: closure_expression }]
      field: body
  last-in-body:
    all:
      - nthChild: { position: 1, reverse: true }
      - inside: { matches: callable-body }
rule:
  kind: return_expression
  not:
    any:
      - matches: last-in-body
      - inside: { kind: expression_statement, matches: last-in-body }
ignores: ['**/tests/**', '**/tests.rs', '**/benches/**']
```

### `one-line-conditions`

Multi-line detection is a `regex: '\n'` on the node's text. The arm alternative flags a multi-line non-block body, or a body that starts on the line after `=>`.

```yaml
id: one-line-conditions
language: rust
severity: warning
message: Keep this condition, scrutinee, guard or match arm on one line; name an intermediate value instead.
note: ACORN Dev rule ACD-FLOW-02. A block-bodied arm (`=> {`) is allowed. Keep lines within rustfmt's max_width = 150.
rule:
  any:
    - { kind: if_expression, has: { field: condition, regex: '\n' } }
    - { kind: while_expression, has: { field: condition, regex: '\n' } }
    - { kind: match_expression, has: { field: value, regex: '\n' } }
    - { kind: match_pattern, regex: '\n' }
    - kind: match_arm
      not: { has: { field: value, any: [{ kind: block }, { kind: match_expression }, { kind: if_expression }, { kind: loop_expression }, { kind: for_expression }, { kind: while_expression }, { kind: unsafe_block }, { kind: async_block }] } }
      any:
        - has: { field: value, regex: '\n' }
        - regex: '=>[ \t]*\r?\n'
```

### `err-arm-last`

```yaml
id: err-arm-last
language: rust
severity: warning
message: Put `Err` arms after every other arm except a final wildcard.
note: ACORN Dev rule ACD-FLOW-03. Keep several Err arms in their current relative order so error precedence is unchanged.
rule:
  matches: err-arm
  precedes:
    kind: match_arm
    stopBy: end
    not:
      any:
        - matches: err-arm
        - has: { field: pattern, regex: '^\|?\s*_$' }
```

### `prefer-impl-method`

`$T` is captured from the first parameter's type and must name a `struct` or `enum` declared in the same file. Generic wrappers such as `Signal<T>`, and types declared in other files, are not seen.

```yaml
id: prefer-impl-method
language: rust
severity: hint
message: This free function takes a type declared in this file first; consider a method or trait impl on that type.
note: ACORN Dev rule ACD-SHAPE-01. Report-only candidate; types declared in other files are not seen.
rule:
  all:
    - kind: function_item
    - not: { inside: { any: [{ kind: impl_item }, { kind: trait_item }], stopBy: end } }
    - not: { matches: boundary-fn }
    - has:
        field: parameters
        has:
          kind: parameter
          nthChild: 1
          has:
            field: type
            any:
              - { kind: type_identifier, pattern: $T }
              - { kind: reference_type, has: { field: type, kind: type_identifier, pattern: $T } }
    - inside:
        kind: source_file
        stopBy: end
        has:
          any: [{ kind: struct_item }, { kind: enum_item }]
          has: { field: name, pattern: $T }
ignores: ['**/tests/**', '**/tests.rs', '**/benches/**']
```

### `no-wrapper-fn`

Arguments are matched by text, because `has` also visits the unnamed `(`, `,` and `)` tokens, which defeats a pure node rule. A body containing `;` is never a wrapper, so a wrapper that ends in a statement is not reported.

```yaml
id: no-wrapper-fn
language: rust
severity: hint
message: This function only forwards its arguments to another call; call the target directly unless the wrapper names a real boundary.
note: "ACORN Dev rule ACD-SHAPE-02. Report-only candidate; suppress a deliberate boundary with an ast-grep-ignore comment naming no-wrapper-fn."
utils:
  forwarding-call:
    kind: call_expression
    all:
      - has:
          field: function
          any:
            - kind: identifier
            - kind: scoped_identifier
            - { kind: field_expression, has: { field: value, regex: '^[a-z_][A-Za-z0-9_]*$' } }
      - has: { field: arguments, regex: '^\(\s*(&\s*(mut\s+)?)?[a-z_][A-Za-z0-9_]*(\s*,\s*(&\s*(mut\s+)?)?[a-z_][A-Za-z0-9_]*)*\s*,?\s*\)$|^\(\s*\)$' }
  forwarding-tail:
    any:
      - matches: forwarding-call
      - kind: call_expression
        all:
          - has: { field: arguments, regex: '^\(\s*\)$' }
          - has: { field: function, kind: field_expression, all: [{ has: { field: field, regex: '^into$' } }, { has: { field: value, matches: forwarding-call } }] }
rule:
  all:
    - kind: function_item
    - not: { matches: boundary-fn }
    - not: { inside: { kind: impl_item, has: { field: trait, regex: '.' }, stopBy: end } }
    - not: { has: { kind: function_modifiers, regex: '\bconst\b' } }
    - has:
        field: body
        kind: block
        regex: '^\{[^;]*\}$'
        has: { matches: forwarding-tail }
ignores: ['**/tests/**', '**/tests.rs', '**/benches/**']
```

## Fixture

```rust
struct Widget { size: u8 }
enum Mode { A, B }
fn q(x: Result<u8, E>) -> Result<u8, E> { let v = x?; Ok(v) }
fn early(x: u8) -> u8 { if x > 1 { return 0; } x }
fn tail(x: u8) -> u8 { return x; }
fn tail2(x: u8) -> u8 { let y = x; return y }
fn closure() { let f = |x: u8| { if x > 0 { return 1; } 2 }; }
fn letelse(x: Option<u8>) -> u8 { let Some(v) = x else { return 0 }; v }
fn cond(a: bool, b: bool) -> u8 {
    if a
        && b
    {
        1
    } else if let Some(x) = Some(1)
        && b
    {
        x
    } else { 0 }
}
fn scrut(a: Option<u8>) -> u8 {
    match a
        .map(|v| v + 1)
    {
        | Some(1) => 1,
        | Some(x)
            if x > 3
                && x < 9 => x,
        | Some(2) => {
            2
        }
        | Some(3) =>
            3,
        | _ => 0,
    }
}
fn errs(r: Result<u8, u8>) -> u8 {
    match r {
        | Err(e) if e > 1 => e,
        | Err(e) => e,
        | Ok(v) => v,
    }
}
fn errs_ok(r: Result<u8, u8>) -> u8 {
    match r {
        | Ok(v) => v,
        | Err(1) => 1,
        | Err(e) => e,
    }
}
fn errs_wild(r: Result<u8, u8>) -> u8 {
    match r {
        | Err(1) => 1,
        | _ => 0,
    }
}
fn grow(widget: &Widget) -> u8 { widget.size }
fn grow_mut(widget: &mut Widget) { widget.size += 1; }
fn by_mode(mode: Mode) -> u8 { 0 }
fn foreign(text: &String) -> usize { text.len() }
#[component]
fn Card(widget: Widget) -> Element { todo!() }
fn main() {}
impl Widget { fn size(&self) -> u8 { self.size } fn helper(widget: &Widget) -> u8 { widget.size } }
fn wrap(x: u8) -> u8 { inner(x) }
fn wrap_into(x: u8) -> u64 { inner(x).into() }
fn wrap_path(x: &u8) -> u8 { crate::util::inner(x) }
fn wrap_method(w: &Widget) -> u8 { w.compute() }
fn not_wrap(x: u8) -> u8 { inner(x + 1) }
fn chain(xs: &[u8]) -> Vec<u8> { xs.iter().map(|x| x + 1).collect() }
const fn new_wrap(x: u8) -> Widget { make(x) }
impl From<u8> for Widget { fn from(x: u8) -> Self { make(x) } }
#[wasm_bindgen]
pub fn exported(x: u8) -> u8 { inner(x) }
```

Expected findings: `no-question-mark` line 3; `no-early-return` lines 4, 7 and 8 (not the tail returns on lines 5 and 6); `one-line-conditions` lines 10, 14, 21, 25 and 31 (not the block arm on line 28); `err-arm-last` lines 38 and 39 (not `errs_ok` or the wildcard case); `prefer-impl-method` lines 56, 57, 58 and 67 (not `foreign`, the `#[component]` or the `impl` helper); `no-wrapper-fn` lines 59 and 64 to 67 (not `not_wrap`, `chain`, the `const fn`, the `From` impl or the `#[wasm_bindgen]` export).
