---
type: Plan
title: Make URNs first-class persistent identifiers
description: Add portable RFC 8141 URN parsing, normalization, validation, discovery, and browser/WebMCP support while preserving ACORN's existing graph URNs and local-only trust boundary.
created: "2026-12-02"
updated: "2026-12-05"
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

- `crates/acorn-schema/src/pid/urn/` now exposes a portable public `URN` with RFC 8141 generic syntax, assigned-name/component access, complete display, case and percent-triplet normalization, syntax-only serde/schema support, and assigned-name equivalence that ignores r/q/f components. `PID::URN` participates in conversion, normalization, discovery, serialization, inspection support, and identity without becoming a project identifier or locator.
- Schema discovery now covers fourteen supported kinds in the shared four-paragraph fixture. Specific-parser precedence keeps `urn:isbn:0451450523` as ISBN and suppresses the duplicate generic URN; `urn:acorn:graph:*` values round-trip unchanged. Seven focused URN tests, twenty-four PID integration tests, the alloc-only schema check, and focused all-target schema Clippy passed on 2026-12-02; Clippy emitted only Windows incremental-cache hard-link fallback warnings.
- ISBN parsing already accepts `urn:isbn:...`, and DataCite already contains `RelatedIdentifierType::Urn`. The RAD-to-DataCite crosswalk also labels patent identifiers as DataCite `URN` values because DataCite has no patent identifier type. These established specialized/vocabulary behaviors must not be silently reclassified or broken by generic URN validation.
- `rules::urn` and `#[validate(urn)]` now delegate to the canonical generic parser, and declared `TypedIdentifier` URN schemes use that rule while custom schemes and HTTP(S)-only fields retain their prior contracts. Equivalent complete URNs share deterministic graph identity by assigned name, including existing `urn:acorn:graph:*` values. Macro, validation, RAD, graph, patent-crosswalk and alloc-only gates passed on 2026-12-04.
- The portable research graph emits node IRIs as `urn:acorn:graph:node:<kind>:<hex>` and predicate/class IRIs under `urn:acorn:graph:*`. `acorn-web/assets/syntax.js` and `acorn-web/editor/editor.js` already highlight `urn:`. These are syntax-level uses of an unregistered `acorn` namespace, not evidence of an IANA namespace registration or a resolver.
- `acorn-wasm` discovery and inspection expose `urn` in the generated `IdentifierKind` union, `webmcp.d.ts`, and the WebMCP `IDENTIFIER_KINDS` input/result allowlist, with unchanged limits, no-network annotations, and syntax-only `valid` semantics. Rust tests cover explicit and inferred generic URNs, invalid URNs, and ISBN-before-URN precedence in inspection and discovery; adapter tests cover URN schema, inspection, and discovery results. `cargo nextest run -p acorn-wasm` (46 passed), `node --test crates/acorn-wasm/web/webmcp.test.mjs` (28 passed), the wasm32 check, and focused all-target Clippy passed on 2026-12-04.
- The browser Inspect selector offers URN; the Discover example includes generic and graph URNs; Discover and reviewed resolution say URNs stay local and are never sent for resolution. Reviewed resolution drops DOI or Handle matches that sit inside a URN (`urn:doi:`, `urn:hdl:`). Gather keeps discovered URNs without creating project candidates or resolving them. On 2026-12-05, `make lint test`, the resolve tests (8/8), acorn-schema (636/636), `cargo nextest run -p acorn-lib --features analysis discovery` (59/59, including the URN gather test), `make web-test-wasm` (16 operation tests plus 1 template test) and the root-path parity smoke (60 checks) passed against a fresh release bundle. The parity smoke covers URN Inspect/Discover, filtering and graph-URN drill-in. A probe of the graph page's Turtle export found graph class, node and predicate URN IRIs. Smoke fixtures clear the CodeMirror editor before each `fill()` because one large replace-all edit stalls Chromium layout, and they normalize the sample's CRLF line endings when loading it.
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

- The Schema roots lock is released. Future PID/standards root work does not overlap the remaining URN phases.
- URN-04AB coordinates `graph-smoke.mjs` with GPH and ABW, and must keep any concurrent browser changes intact.
- GPH-07 remains a combined-source/browser acceptance phase. URN-04AB restores the graph smoke's regression coverage for existing graph URNs but does not reopen the graph implementation or satisfy GPH-07's external acceptance matrix.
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

## URN-04AB — Repair stale graph smoke assertions

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/scripts/graph-smoke.mjs`, `.wiki/features/urn-persistent-identifiers.md`, `progress.md`
- Primary integration lock: browser graph fixture
- Outcome: Bring `graph-smoke.mjs` in line with the committed graph UI so it reaches its Turtle URN assertions. The Focus radius locator already targets `NumberStepper`'s desktop `number-plain` input. Next, decide whether the USWDS building-icon size assertion (4.3 px against a 5–25 px range) is stale because the larger bundled sample shrinks the fitted graph, or a real icon regression. Then fix any later stale assertions, each in its own bounded step.
- Focused validation: `node crates/acorn-web/scripts/graph-smoke.mjs target/dx/acorn-web/release/web/public ""` against the release bundle, then again at the `/acorn` base path.
- Handoff: Remove URN-04AB after the graph smoke passes, including its `urn:acorn:graph:class|node|predicate` Turtle assertions.

## URN-05 — Publish the contract and run integration gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URN-04AB removed after the graph smoke passes
- Exact write set: `docs/src/concepts/persistent-identifiers.md`, `docs/src/concepts/standards.md`, `docs/src/packages/acorn-schema.md`, `docs/src/packages/acorn-web.md`, `docs/src/cli-reference/commands/gather.md`, `crates/acorn-web/README.md`, `.wiki/features/urn-persistent-identifiers.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: PID documentation and final validation
- Outcome: Document the first-class URN API and lifecycle, the syntax/registration/assignment/resolution distinctions, specific-parser precedence, local-only gather and browser behavior, and the status of `urn:acorn:graph:*`. Run the broad repository gates and retire this plan only when every acceptance criterion has durable code, test, and documentation evidence.
- Focused validation: focused PID/validation/gather/WASM/WebMCP/browser suites; the parity smoke at the `/acorn` base path; `cargo doc --workspace --no-deps`; `cargo check -p acorn-schema --no-default-features --features alloc`; `make check-wasm`; `make lint`; `make test`; `make web-test-wasm`; `python .agents/skills/planning/scripts/validate_wiki.py .`; `git diff --check -- .wiki`.
- Handoff: Delete this plan and remove every index, dependency-network, and execution-lane entry after all gates pass. Preserve only the durable URN contract in public docs, code, and tests.
