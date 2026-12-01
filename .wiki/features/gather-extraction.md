---
okf_version: "0.1"
type: Plan
title: Deterministic and assisted gather extraction
description: Add bounded CSS extraction to gather, then an explicitly selected typed inference fallback for unresolved required fields.
created: "2026-10-03"
updated: "2026-12-01"
difficulty: high
impact: high
package: [workspace, acorn-lib, acorn-cli, acorn-tui]
tags: [feature, gather, scraping, html, css, inference, provenance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-lib/src/io/gather/extraction.rs`, `crates/acorn-lib/tests/gather_extraction.rs`, `tests/fixtures/gather/`, `Cargo manifests`; overlapping history through `b8579271` and the existing uncommitted tree. Typed selector requests and pure normalization exist; the HTML/CSS parser and bounded transport/composition remain. A dirty manifest is not an active ownership lock: GAT-00 may claim Workspace graph for dependency/MSRV/license qualification now, without waiting for ABW manual acceptance. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Give `acorn gather` one extraction pipeline with two ordered modes:

1. bounded HTTP fetching and deterministic CSS-to-RAD field extraction; and
2. an opt-in inference proposal only for required fields that deterministic extraction did not resolve.

Both modes feed the existing validated candidate boundary. Deterministic values remain authoritative, inferred values remain attributable proposals, and omission of `--inference` guarantees that no model is called.

# Current evidence

- November 28 GAT-01 and the pure normalization portion of GAT-02 are implemented in `io/gather/extraction.rs`. Immutable mappings validate destination fields, split the first `=`, preserve CSS, separate attribute selection, and reject duplicate destinations. Supplied match normalization preserves first-match provenance, collapses Unicode whitespace, drops empties, deduplicates, rejects ambiguous scalars, and reports missing required values. `tests/gather_extraction.rs` exercises the same source without enabling host analysis. CSS compilation, DOM extraction, fetching and CLI/TUI integration remain unimplemented.
- GAT-00 is a newly identified prerequisite: the current library has no direct HTML/CSS parser dependency and no independent scraping/inference capability features. The ABW implementation lock is released; claim Workspace graph before editing manifests/lockfile. The phase write sets below supersede the obsolete `src/scrape`/`src/inference` paths.

- The existing gather command accepts files, directories, URLs, and text and performs identifier discovery; it does not yet expose the new HTML field-mapping contract.
- ACORN has shared HTTP and offline policy. The global `--threads` setting controls Rayon CPU work and is not a network-concurrency contract.
- `Sidecar` and `ModelKitManifest` provide useful concrete adapter patterns but do not establish a uniform structured-extraction provider registry.
- TUI gather duplicates loading, discovery, persistence, and offline behavior that already exists in shared source and record APIs.
- The implemented Rhai boundary does not authorize remote script access and is not part of this feature.

# Project code boundaries

- **Update:** focused gather and discovery modules, shared HTTP-policy integration, CLI/TUI gather composition, workspace and `acorn-lib` feature wiring, documentation, and generated help when syntax changes.
- **Create:** `crates/acorn-lib/src/io/gather/{mod,extraction,fetch,inference}.rs`, with dedicated fixtures under `tests/fixtures/gather/`. Register the module in `io/mod.rs`; feature/dependency wiring belongs to GAT-00. The selector contract has a lightweight integration test at `crates/acorn-lib/tests/gather_extraction.rs`.
- **Delete:** TUI-local loading, HTTP, and persistence paths after parity tests prove it consumes the shared pipeline. Do not delete deterministic values when inference is enabled.

# Dependencies

The deterministic slice consumes the existing HTTP/offline and source-document boundaries. The inference slice starts only after the deterministic request, validation, and provenance contracts pass. Provider selection must honor the active sidecar integration lock and treat the implemented ACP and MCP contracts as read-only.

# Decisions

## Deterministic extraction

- Add `--scrape` and repeatable `--selector FIELD=CSS` arguments. Split on the first `=` so valid CSS may contain colons and equals signs.
- Validate `FIELD` before fetching. The first typed contract supports `title`, `subtitle`, and `sections.{achievement,approach,capabilities,challenge,impact,mission}`; structured entities, identifiers and controlled vocabularies require validated adapters before expanding the field set.
- Mapping syntax splits only the first `=` and trims surrounding field/CSS whitespace. Preserve CSS internals. Typed attribute selection stays separate from CSS syntax. Default mappings are optional descendant text; requiredness is explicit.
- Preserve document order, normalize Unicode whitespace to single spaces, omit empty values, and deduplicate exact normalized values retaining the first match's provenance. Scalar fields reject multiple distinct values. A missing required field is unresolved, never an instruction to bypass a transport or validation error. Duplicate destination mappings are rejected; CSS selector lists handle multiple matches. GAT-02 compiles all CSS before I/O and implements these value rules.
- Parse the original response. Sanitization is unnecessary because this slice neither trusts markup for rendering nor sends it to a model.
- Use a scraping-specific asynchronous concurrency limit. Bound response bytes, decompression, accepted media and encodings, redirects, destinations, timeouts, retries, private/link-local addresses, credential forwarding, and cache metadata.
- Record source URI, final URI, retrieval time, selector mapping, and each extracted value's provenance.

## Assisted extraction

- Define owned, versioned `InferenceRequest` and `InferenceResponse` DTOs before adding a provider. Include source provenance, requested schema, provider/model identity, prompt/template revision, parameters, limits, and cancellation context.
- Implement one explicit typed adapter. Add a registry only after a second implementation proves the same request, response, error, cancellation, and capability contract.
- Run inference only when `--inference PROVIDER` is present and deterministic extraction reports a required field missing.
- Keep deterministic values and proposals separate until schema and domain validation succeed. A rejected proposal cannot modify the candidate.
- Cache identity includes every behavior-affecting input and excludes credentials and sensitive content from metadata and diagnostics.

## Interface parity

The CLI and TUI call the same source, extraction, discovery, validation, persistence, HTTP, and offline services. TUI work runs off the event loop and does not retain a direct `reqwest` dependency after migration.

# Implementation sequence

1. Land the normalized selector request, pure extraction rules, fixtures, and validation tests.
2. Add bounded fetching and CLI composition, then migrate TUI gather to the shared pipeline.
3. Freeze the typed inference request/response contract and implement one fake-backed provider adapter.
4. Integrate explicit inference after deterministic extraction, add provenance and cache tests, and document the combined ordering.

Each step must pass before the next begins. The inference slice cannot weaken a deterministic transport or validation failure into a model fallback.

# Validation

- Test selector syntax, CSS containing colons and equals signs, zero/one/many matches, attribute extraction, normalization, stable ordering, and candidate validation.
- Test offline rejection, redirect and SSRF policy, oversized and decompression-bomb responses, content types, timeouts, credential stripping, and bounded concurrency with a local fake server.
- Contract-test malformed and oversized model output, cancellation, timeout, provider failure, cache identity, provenance, and deterministic merge ordering through a fake provider.
- Prove no provider call occurs without `--inference`, rejected proposals do not mutate deterministic candidates, and CLI/TUI local and remote behavior agrees.
- Run scrape-only, inference-only, combined, default, no-default, all-feature, and WASM checks; inspect feature trees; then run lint, focused tests, the full suite, help generation, and dependency/license checks.

# Acceptance criteria

- `acorn gather URL... --scrape --selector FIELD=CSS` produces deterministically ordered, validated candidates under explicit transport limits.
- Selector and field errors fail before any fetch; offline, redirect, SSRF, size, credential, and content-type policy fail closed.
- `--inference PROVIDER` invokes one explicit typed provider only for unresolved required fields after deterministic extraction.
- Accepted inferred values retain provider, model/revision, settings, schema, prompt/template revision, source, and response provenance.
- Deterministic values always win; rejected or unavailable inference never changes them.
- CLI and TUI share loading, extraction, discovery, persistence, HTTP, and offline behavior without blocking the TUI event loop.
- Scraping and provider dependencies remain absent unless their independent capabilities are enabled.
- No Rhai hook, generic sidecar registry, remote script access, workflow hook, or automatic model selection is introduced.

# Execution phases

## GAT-00 — Wire optional extraction dependencies

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: claim the Workspace graph lock; verify dependency/MSRV/license compatibility before adoption.
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/gather/mod.rs`
- Primary integration lock: Workspace graph
- Outcome: Add an optional HTML/CSS parser behind an independent scraping capability, retaining selector contracts using existing dependencies under analysis and excluding parser dependencies from default/portable builds. Reconcile downstream CLI feature activation in a separate bounded phase if needed.
- Parser candidate: `scraper` 0.29.0 exposes `Html::parse_document`, `Selector::parse`, ordered element selection, attributes and descendant text in its [primary documentation](https://docs.rs/scraper/0.29.0/scraper/). Its [feature documentation](https://docs.rs/crate/scraper/0.29.0/features) shows default `errors` and CLI `main`; disable defaults for a library-only dependency. These APIs/features were inspected November 28; compilation, MSRV and license acceptance remain unverified. Keep the DOM local to synchronous extraction and return owned values before async/TUI composition.
- Focused validation: Feature-tree checks, parser smoke, default/no-default and WASM compilation, dependency/license checks.
- Handoff: Release the manifest lock and make GAT-02 ready against the accepted selector contract.

## GAT-02 — Implement pure deterministic extraction

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-00; accepted selector and normalization contract
- Exact write set: `crates/acorn-lib/src/io/gather/extraction.rs`, `tests/fixtures/gather/extraction.html`
- Primary integration lock: gather extraction service
- Outcome: Compile every CSS selector before I/O; extract descendant text or attributes from supplied HTML and feed the existing normalization/provenance contract. No transport or inference. The pure normalization portion is implemented; this phase retains DOM extraction and fixture acceptance.
- Focused validation: Run zero/one/many, attribute, Unicode, malformed markup, duplicate, and required-field tests.
- Handoff: Remove GAT-02 and freeze deterministic results.

## GAT-03 — Add bounded asynchronous fetching

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-02
- Exact write set: `crates/acorn-lib/src/io/gather/fetch.rs`
- Primary integration lock: gather transport
- Outcome: Enforce dedicated concurrency, bytes, decompression, media, redirects, destinations, retries, timeouts, and cache provenance.
- Focused validation: Run local-server tests for every limit, redirect, private address, encoding, and offline rejection.
- Handoff: Remove GAT-03 and expose fetched original responses to extraction.

## GAT-04 — Add CLI scraping composition

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-03
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/gather/mod.rs`, `CommandLineHelp.md`, `crates/acorn-cli/src/commands/gather/tests/mod.rs`
- Primary integration lock: CLI syntax and generated help
- Outcome: Add explicit scrape/selectors and compose fetching, extraction, discovery, validation, and persistence.
- Focused validation: Run parser, command, offline, transport-failure, deterministic-output, and help tests.
- Handoff: Remove GAT-04 and freeze CLI behavior.

## GAT-05 — Migrate TUI gather to the shared pipeline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-04
- Exact write set: `crates/acorn-tui/src/screens/gather.rs`, `crates/acorn-tui/src/screens/gather/tests.rs`
- Primary integration lock: TUI gather screen
- Outcome: Reuse shared source/extraction/discovery/persistence off the event loop and remove direct HTTP ownership.
- Focused validation: Test responsiveness, cancellation, offline behavior, persistence, and CLI/TUI parity.
- Handoff: Remove GAT-05 and record the single shared service boundary.

## GAT-06 — Freeze typed inference DTOs

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-02
- Exact write set: `crates/acorn-lib/src/io/gather/inference.rs`
- Primary integration lock: gather inference contract
- Outcome: Define versioned requests/responses with source, schema, provider/model, prompt, limits, cancellation, and provenance.
- Focused validation: Run strict serde, identity, limit, unknown-field, and fingerprint tests.
- Handoff: Remove GAT-06 and expose the provider-neutral contract.

## GAT-07 — Implement one fake-backed provider adapter

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-06
- Exact write set: `crates/acorn-lib/src/io/gather/inference.rs`
- Primary integration lock: gather inference contract
- Outcome: Prove request, response, error, cancellation, and capability behavior without a registry.
- Focused validation: Test success, refusal, malformed, timeout, cancellation, oversize, and redacted diagnostics.
- Handoff: Remove GAT-07 and retain the concrete adapter boundary.

## GAT-08 — Enforce deterministic-first fallback ordering

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-04, GAT-07
- Exact write set: `crates/acorn-lib/src/io/gather/mod.rs`
- Primary integration lock: gather extraction service
- Outcome: Invoke explicit inference only for unresolved required fields and never on deterministic transport/validation failure.
- Focused validation: Run complete, missing, failed-fetch, failed-validation, unavailable-provider, and offline cases.
- Handoff: Remove GAT-08 and freeze fallback semantics.

## GAT-09 — Validate proposals and cache identity

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-08
- Exact write set: `crates/acorn-lib/src/io/gather/mod.rs`
- Primary integration lock: gather extraction service
- Outcome: Keep proposals separate until schema/domain validation and key cache entries by every behavior-affecting input.
- Focused validation: Test rejected proposals, deterministic precedence, credential exclusion, stale fingerprints, and cache replay.
- Handoff: Remove GAT-09 and expose validated candidate merges.

## GAT-10 — Document the combined pipeline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-05, GAT-09
- Exact write set: `docs/src/cli-reference/commands/gather.md`, `docs/src/cli-reference/commands/tui.md`, `CommandLineHelp.md`
- Primary integration lock: gather documentation
- Outcome: Document selector rules, transport limits, provenance, explicit inference, precedence, cache, and failure behavior.
- Focused validation: Run docs/help generation and example commands offline.
- Handoff: Remove GAT-10 and preserve the public contract.

## GAT-11 — Run full gates and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-10
- Exact write set: `.wiki/features/gather-extraction.md`, `.wiki/index.md`, `.wiki/features/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: gather acceptance
- Outcome: Complete feature/portable/full validation and remove the plan.
- Focused validation: Run focused CLI/TUI/library tests, portability, `make lint`, `make test`, `make doc`, and wiki validation.
- Handoff: Delete this plan and every index, network, and lane entry.
