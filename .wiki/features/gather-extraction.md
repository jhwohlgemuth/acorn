---
okf_version: "0.1"
type: Plan
title: Deterministic and assisted gather extraction
description: Add bounded CSS extraction to gather, then an explicitly selected typed inference fallback for unresolved required fields.
created: "2026-10-03"
updated: "2026-12-17"
difficulty: high
impact: high
package: [workspace, acorn-lib, acorn-cli, acorn-tui]
tags: [feature, gather, scraping, html, css, inference, provenance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-17

GAT-02, GAT-03, GAT-06 and GAT-07 landed on 2026-12-17 without manifest or lockfile changes. GAT-04 is ready; GAT-08 waits on GAT-04.

# Goal

Give `acorn gather` one extraction pipeline with two ordered modes:

1. bounded HTTP fetching and deterministic CSS-to-RAD field extraction; and
2. an opt-in inference proposal only for required fields that deterministic extraction did not resolve.

Both modes feed the existing validated candidate boundary. Deterministic values remain authoritative, inferred values remain attributable proposals, and omission of `--inference` guarantees that no model is called.

# Current evidence

- Selector contract and DOM extraction (`io/gather/extraction.rs`): `SelectorRequest` parsing and normalization as before, plus the `scrape`-gated `Extractor`, which compiles every CSS selector before reading a document, rejects documents over 8 MiB (`MAX_DOCUMENT_BYTES`), and feeds descendant text (concatenated text nodes) or typed attribute values into normalization in request order. Tests in `io/gather/tests.rs` use `tests/fixtures/gather/extraction.html`.
- Bounded fetching (`io/gather/fetch.rs`): `Fetcher::fetch_all` rejects offline use, empty or oversized source lists, non-HTTP(S) URLs and embedded credentials before I/O. It retrieves with a dedicated `FetchPolicy::concurrency` (default 4) in source order, resolves every hop, rejects non-public addresses unless `Destinations::AllowPrivate`, and pins the connection to the checked addresses. A system proxy, when configured, still resolves the host itself. It follows at most 5 redirects manually and retries transport errors, timeouts, 408, 429 and 5xx at most twice with the shared backoff. It sends no credentials or cookies and asks for `identity` encoding, so content-encoded responses are rejected and nothing is decompressed. It accepts only `text/html` or `application/xhtml+xml` in UTF-8 within 8 MiB. `FetchedDocument` records the source and final URI, redirects, attempts, retrieval time, status, media type, `ETag` and `Last-Modified`.
- Inference contract (`io/gather/inference.rs`): strict camelCase version 1 `InferenceRequest` and `InferenceResponse` DTOs with `deny_unknown_fields` and `validator` limits. `InferenceRequest::fingerprint` (SHA-256 over the serialized request) is the cache and response identity. Responses must echo the fingerprint and provider, propose only requested distinct fields, respect scalar cardinality and the 16 KiB value limit, and carry either proposals or a refusal. Proposal and refusal text is `Untrusted`, and parse errors report counts only. `ProviderAdapter<T: InferenceTransport>` is the single concrete adapter. It checks the request, identity and capability before calling the transport, then maps cancellation, timeout, provider failure, oversize, malformed and refusal to the redacted `InferenceError`. No registry exists, and tests use a fake transport.
- The existing gather command accepts files, directories, URLs, and text and performs identifier discovery; it does not yet expose the new HTML field-mapping contract.
- ACORN has shared HTTP and offline policy. The global `--threads` setting controls Rayon CPU work and is not a network-concurrency contract.
- `Sidecar` and `ModelKitManifest` provide useful concrete adapter patterns but do not establish a uniform structured-extraction provider registry.
- TUI gather duplicates loading, discovery, persistence, and offline behavior that already exists in shared source and record APIs.
- The implemented Rhai boundary does not authorize remote script access and is not part of this feature.

# Project code boundaries

- **Update:** focused gather and discovery modules, shared HTTP-policy integration, CLI/TUI gather composition, workspace and `acorn-lib` feature wiring, documentation, and generated help when syntax changes.
- **Extend:** `crates/acorn-lib/src/io/gather/{mod,extraction,fetch,inference}.rs`, with dedicated fixtures under `tests/fixtures/gather/`. Keep DOM values local to synchronous extraction. The selector contract has a lightweight integration test at `crates/acorn-lib/tests/gather_extraction.rs`.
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

## GAT-04 — Add CLI scraping composition

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (bounded fetching and DOM extraction are on the tree)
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

## GAT-08 — Enforce deterministic-first fallback ordering

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: GAT-04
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
