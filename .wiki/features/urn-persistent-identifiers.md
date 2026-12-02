---
type: Plan
title: Make URNs first-class persistent identifiers
description: Add portable RFC 8141 URN parsing, normalization, validation, discovery, and browser/WebMCP support while preserving ACORN's existing graph URNs and local-only trust boundary.
created: "2026-12-02"
updated: "2026-12-02"
difficulty: medium
impact: high
package: [acorn-schema, acorn-macros, acorn-wasm, acorn-web, acorn-lib]
tags: [feature, pid, urn, rfc-8141, validation, wasm, webmcp, browser]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Make a generic Uniform Resource Name a first-class ACORN PID: a public `URN` type and `PID::URN` classification that participate in portable parsing, normalization, validation, discovery, typed RAD identifiers, WASM, WebMCP, and the browser's Discover and Inspect tools.

The implementation must include ACORN's existing URN use rather than creating a parallel interpretation. The research graph currently emits stable `urn:acorn:graph:*` node and predicate IRIs, and both browser syntax highlighters already recognize the `urn:` scheme. Those values must round-trip through the new generic PID path without changing graph identity or Turtle output.

# Currency review — 2026-12-02

Scope: current working tree at `a16eafd2`, including pre-existing uncommitted browser and graph work; `crates/acorn-schema/src/pid/`, typed RAD identifiers and graph projection, identifier validation, `acorn-wasm` discovery/inspection and WebMCP adapter, `acorn-web` identifier tools, native reviewed resolution, gather discovery, PID documentation, and the active PID, graph, browser, dPID, WebMCP, dependency, and execution plans. CodeGraph was consulted before focused source inspection. No source, WASM, browser, or network test was executed during planning.

The portfolio was reviewed on 2026-12-01, so a new portfolio-wide currency review is not due. This plan adds one executable entry and reconciles the affected feature index, root index, dependency network, and ready-phase inventory.

# Current evidence

- `crates/acorn-schema/src/pid/mod.rs` exposes `PersistentIdentifier`, `PersistentIdentifierParse`, `Identifier`, and a public `PID` enum with twelve discoverable persistent-identifier kinds plus URL discovery. It has no generic URN module, type, enum variant, conversion, discovery branch, or identity rule.
- ISBN parsing already accepts `urn:isbn:...`, and DataCite already contains `RelatedIdentifierType::Urn`. The RAD-to-DataCite crosswalk also labels patent identifiers as DataCite `URN` values because DataCite has no patent identifier type. These established specialized/vocabulary behaviors must not be silently reclassified or broken by generic URN validation.
- `TypedIdentifier` dispatches declared schemes through `PID`, but `scheme: "URN"` currently becomes `PID::Unknown` and receives only nonempty validation. The HTTP(S)-only `rules::uri` validator intentionally rejects URNs, so generic URN support needs a separate `rules::urn` contract rather than widening URL-bearing fields.
- The portable research graph emits node IRIs as `urn:acorn:graph:node:<kind>:<hex>` and predicate/class IRIs under `urn:acorn:graph:*`. `acorn-web/assets/syntax.js` and `acorn-web/editor/editor.js` already highlight `urn:`. These are syntax-level uses of an unregistered `acorn` namespace, not evidence of an IANA namespace registration or a resolver.
- `acorn-wasm` discovery and inspection consume the core `Identifier` API, but their TypeScript `IdentifierKind` union and WebMCP `IDENTIFIER_KINDS` allowlist omit `urn`. `acorn-web` builds its Inspect kind selector from a manual PID match that also omits URN.
- Browser and WebMCP inspection explicitly avoid resolution. The desktop reviewed resolver supports provider-backed DOI, arXiv, Handle, ISNI, ORCID, RAiD, ROR, and SWHID values and excludes generic URNs; that exclusion is the correct initial trust boundary.
- Gather persists discoveries and only lets selected project-like kinds create or merge candidates. A generic URN can name any resource, so discovery should retain it as evidence without automatically treating it as a project identity or attempting resolution.
- [RFC 8141](https://www.rfc-editor.org/rfc/rfc8141.html) defines the generic URN grammar, optional r/q/f components, and equivalence rules. Scheme and namespace identifiers are case-insensitive; NSS case is preserved unless a namespace says otherwise; percent triplets are not decoded; and optional components are ignored for generic URN equivalence. The RFC also states that syntax alone does not establish namespace registration or valid assignment. The [IANA URN namespace registry](https://www.iana.org/assignments/urn-namespaces) is live external state and is not currently embedded in ACORN.

# Boundaries

- Add generic URN support to the existing PID architecture; do not add a new top-level RAD metadata field. Authored URNs use the existing `TypedIdentifier` and `TypedRelatedResource` structures.
- Validate RFC 8141 generic syntax offline. Do not claim that a namespace is registered, that the NSS satisfies namespace-specific rules, that an identifier was assigned, or that it resolves.
- Do not embed or periodically fetch the IANA registry. Registry-aware or namespace-specific validation requires a separate plan with an update and trust policy.
- Do not add a generic URN resolver, guess HTTP resolvers, or send URNs over the network. Native reviewed resolution continues to report generic URNs as unsupported/local-only.
- Do not construct URNs by prefixing native identifiers. RFC 8141 requires namespace-specific encoding rules. Existing specialized parsing, including `urn:isbn:...`, keeps precedence when a concrete PID parser recognizes the value.
- Do not rename or regenerate `urn:acorn:graph:*` IRIs. The new parser accepts their generic syntax and the UI explains that ACORN does not verify `acorn` as a registered NID.
- Do not reinterpret DataCite's `RelatedIdentifierType::Urn` vocabulary as proof that every existing value is RFC 8141 syntax. In particular, preserve the existing patent crosswalk and its approximation warning. Generic URN validation applies when ACORN's own PID or typed-identifier contract declares `URN`.

# Decisions

- Model the public type as `URN`, matching ACORN's established acronym style (`ARK`, `DOI`, `ISBN`, `ISNI`, `ORCID`). Keep it portable under the existing alloc-only `acorn-schema` feature set and reuse the existing dependency-free/`fluent-uri` URI primitives; add no dependency or manifest change.
- Parse the RFC 8141 assigned name and optional r-, q-, and f-components. `Display` preserves the complete normalized URN. Generic normalization lowercases the `urn` scheme and NID, uppercases hexadecimal digits in percent triplets, preserves NSS case, never percent-decodes, and preserves optional-component text.
- Define the generic identity/equivalence key from the normalized assigned-name portion only. It ignores r/q/f components as RFC 8141 requires, while retaining them in the displayed/evidence value.
- `PersistentIdentifier::schema_uri()` returns `urn`; `identifier()` returns the normalized assigned name after the scheme; `prefix()` returns the NID; `suffix()` returns the NSS; and `url()` remains empty because a URN is not inherently a locator.
- `PID::URN` is discoverable and supported by browser/WASM inspection, but `is_project_identifier()` remains false. Gather retains it in reports and discovery history without creating or merging a project candidate from generic syntax alone.
- Specific supported PID parsers run before generic URN fallback. A valid `urn:isbn:...` remains an ISBN; generic URN discovery suppresses a duplicate when a concrete parser already owns the same input.
- A syntactically accepted URN uses the existing `valid` inspection status, but result copy and documentation explicitly define that status as local syntax/normalization only, not namespace registration, assignment, existence, or resolution.

# Dependencies and coordination

- URN-01 and URN-02 own the **Schema roots** lock and must not overlap PID-01/02/03/08, dPID schema integration, or another PID/standards root change. The checksum/proof work does not block URN semantics, but shared `pid/mod.rs`, validation, and fixtures serialize.
- URN-03 follows URN-01/02 because its public TypeScript and WebMCP allowlists must describe the landed Rust wire contract. Coordinate its adapter files with WME evaluation work and any `acorn-wasm` binding owner.
- URN-04 follows URN-03 and coordinates `acorn-web` UI/smoke files with ABW, GPH, BWP, and FMT. `ui.rs`, `parity-smoke.mjs`, and related browser files are already dirty in the planning baseline; execution must rebaseline and preserve those changes rather than assuming an exclusive clean tree.
- GPH-07 remains a combined-source/browser acceptance phase. URN-04 adds focused regression coverage for existing graph URNs but does not reopen the graph implementation or satisfy GPH-07's external acceptance matrix.
- URN-05 runs after every implementation slice and owns the final documentation and broad validation handoff. No phase requires network access or external namespace registration.

# Validation

- Use RFC 8141 examples plus adversarial NID length, leading/trailing hyphen, empty NSS, malformed percent triplet, non-ASCII, stray `?`, optional-component ordering, punctuation-boundary, case, and equivalence vectors.
- Preserve specific-parser precedence with `urn:isbn:0451450523`, and cover generic registered examples such as `urn:nbn:de:bvb:19-146642`, `urn:uuid:...`, optional components, and current `urn:acorn:graph:*` IRIs.
- Run focused schema, validation, RAD graph, gather, WASM, WebMCP, browser operation, and smoke tests after their owning phases. Finish with alloc-only, WASM, lint, full test, docs, and wiki validation gates.
- Keep validation claims separate: source/test presence is not a passing run, local syntax is not registry validation, and a passing parse is not resolution evidence.

# Acceptance criteria

1. `acorn_schema::pid::URN` and `PID::URN` are documented public APIs with parsing, formatting, component access, discovery, serialization, conversion, and RFC 8141 generic equivalence behavior under alloc-only and WASM builds.
2. Generic normalization changes only scheme/NID case and percent-triplet hexadecimal case; it never decodes percent escapes or lowercases the NSS. Identity ignores r/q/f components while displayed evidence retains them.
3. Concrete PID precedence is deterministic: `urn:isbn:...` remains ISBN, generic URN discovery emits no duplicate, and malformed URN-shaped text is not downgraded to an ordinary URL or accepted as an unknown valid PID.
4. `rules::urn`, `#[validate(urn)]`, and `TypedIdentifier { scheme: Some("URN"), ... }` reject malformed values and accept generic syntax without widening HTTP(S)-only fields. Existing DataCite patent crosswalk behavior and warning remain intact.
5. Gather reports and discovery history retain normalized URNs without resolving them or using them as project-candidate identity. Existing provider-backed PID resolution behavior is unchanged.
6. WASM, generated TypeScript declarations, WebMCP schemas/results, browser Inspect/Discover, filtering, drill-in, examples, and focused smokes include `urn`. Copy explains that acceptance is syntactic and local-only.
7. Existing `urn:acorn:graph:*` node, class, and predicate IRIs remain byte-stable and round-trip through Inspect/Discover. Browser syntax highlighting continues to recognize `urn:` without a duplicate grammar.
8. PID lifecycle, schema, browser/WebMCP, standards, and gather documentation name URN and clearly separate syntax, namespace registration, assignment, resolution, and graph-internal use.
9. Focused tests, `cargo check -p acorn-schema --no-default-features --features alloc`, `make check-wasm`, `make lint`, `make test`, browser/WASM gates, docs, and wiki validation pass before the plan is retired.

# Execution phases

## URN-01 — Add the portable URN type and PID classification

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; claim the Schema roots lock and rebaseline shared PID files against any active PID work
- Exact write set: `crates/acorn-schema/src/pid/urn/mod.rs` (new), `crates/acorn-schema/src/pid/urn/tests.rs` (new), `crates/acorn-schema/src/pid/mod.rs`, `crates/acorn-schema/src/pid/tests.rs`, `tests/fixtures/gather/all-supported-pids.txt`
- Primary integration lock: Schema roots
- Outcome: Implement the portable public `URN` type and register `PID::URN` across conversion, normalization, discovery, serialization, inspection support, and identity. Freeze RFC 8141 syntax/equivalence behavior, concrete-parser precedence, duplicate suppression, local-only/project-identity policy, and current graph-URN round trips with tests and the shared discovery fixture.
- Focused validation: `cargo nextest run -p acorn-schema pid::urn`; `cargo nextest run -p acorn-schema pid::tests`; `cargo check -p acorn-schema --no-default-features --features alloc`.
- Handoff: Remove URN-01 after recording the public component/normalization/equivalence contract and exact fixture count. Mark URN-02 ready; do not infer registry validity or resolution from the passing parser tests.

## URN-02 — Integrate URN validation and typed RAD identifiers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URN-01
- Exact write set: `crates/acorn-macros/src/lib.rs`, `crates/acorn-schema/src/validation/mod.rs`, `crates/acorn-schema/src/validation/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-schema/src/standard/rads/tests/graph.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`
- Primary integration lock: Schema roots
- Outcome: Add `rules::urn` and `#[validate(urn)]`, dispatch declared RAD `URN` schemes to that rule, and carry typed URN identities through the deterministic graph projection. Preserve HTTP(S)-only URI fields, custom schemes, DataCite patent approximation, and existing graph bytes. Add regressions proving `urn:acorn:graph:*` syntax round-trips without claiming NID registration.
- Focused validation: `cargo nextest run -p acorn-macros`; `cargo nextest run -p acorn-schema validation::tests`; `cargo nextest run -p acorn-schema standard::rads::tests`; focused RAD-to-DataCite patent crosswalk tests; alloc-only schema check.
- Handoff: Remove URN-02 after the typed-identifier and graph contracts pass. Release the Schema roots lock and mark URN-03 ready.

## URN-03 — Expose URNs through WASM and WebMCP

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URN-02
- Exact write set: `crates/acorn-wasm/src/lib.rs`, `crates/acorn-wasm/src/tests.rs`, `crates/acorn-wasm/web/webmcp.js`, `crates/acorn-wasm/web/webmcp.d.ts`, `crates/acorn-wasm/web/webmcp.test.mjs`
- Primary integration lock: acorn-wasm public bindings
- Outcome: Add `urn` to the generated/public identifier-kind union, Rust discovery and inspection fixtures, WebMCP input schema and result validation, and adapter tests. Preserve the existing input/result limits, deterministic candidate order, no-network annotations, and syntax-only semantics.
- Focused validation: `cargo nextest run -p acorn-wasm`; `node --test crates/acorn-wasm/web/webmcp.test.mjs`; `cargo check -p acorn-wasm --target wasm32-unknown-unknown` when the target is installed.
- Handoff: Remove URN-03 after Rust, declaration, adapter, and schema allowlists agree byte-for-byte on `urn`. Mark URN-04 ready.

## URN-04 — Complete browser and gather behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URN-03; rebaseline the dirty browser files and coordinate ABW/GPH ownership before editing
- Exact write set: `crates/acorn-lib/src/analyzer/host/discovery/tests/mod.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/tests/operations_wasm.rs`, `crates/acorn-web/src/host/intake/resolve.rs`, `crates/acorn-web/src/host/intake/resolve/tests.rs`, `crates/acorn-web/assets/examples/discovery.txt`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/scripts/graph-smoke.mjs`
- Primary integration lock: browser identifier presentation
- Outcome: Offer URN in the Inspect selector, include generic and graph URNs in browser examples and focused smoke coverage, preserve filters/drill-in, and state that generic URNs are local-only and excluded from reviewed resolution. Extend gather characterization to retain URNs without project-candidate creation or network resolution. Verify the existing syntax grammars already cover `urn:` and leave them unchanged.
- Focused validation: focused `acorn-lib` discovery tests; `cargo nextest run -p acorn-web operations`; `cargo nextest run -p acorn-web host::intake::resolve`; `make web-test-wasm`; focused parity and graph smoke at root and `/acorn/` base paths.
- Handoff: Remove URN-04 after recording browser, graph, and gather behavior. Any unrelated dirty-tree or broader GPH/ABW acceptance defect becomes a bounded repair phase rather than expanding this slice.

## URN-05 — Publish the contract and run integration gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URN-01, URN-02, URN-03, and URN-04 removed after passing focused validation
- Exact write set: `docs/src/concepts/persistent-identifiers.md`, `docs/src/concepts/standards.md`, `docs/src/packages/acorn-schema.md`, `docs/src/packages/acorn-web.md`, `docs/src/cli-reference/commands/gather.md`, `crates/acorn-web/README.md`, `.wiki/features/urn-persistent-identifiers.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: PID documentation and final validation
- Outcome: Document the first-class URN API and lifecycle, the syntax/registration/assignment/resolution distinctions, specific-parser precedence, local-only gather and browser behavior, and the status of `urn:acorn:graph:*`. Run the broad repository gates and retire this plan only when every acceptance criterion has durable code, test, and documentation evidence.
- Focused validation: focused PID/validation/gather/WASM/WebMCP/browser suites; `cargo doc --workspace --no-deps`; `cargo check -p acorn-schema --no-default-features --features alloc`; `make check-wasm`; `make lint`; `make test`; `make web-test-wasm`; `python .agents/skills/planning/scripts/validate_wiki.py .`; `git diff --check -- .wiki`.
- Handoff: Delete this plan and remove every index, dependency-network, and execution-lane entry after all gates pass. Preserve only the durable URN contract in public docs, code, and tests.
