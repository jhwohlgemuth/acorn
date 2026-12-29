---
type: Plan
title: "Ontology-aligned knowledge concepts and nanopublications"
description: "Import bounded non-RAD concepts, apply traceable ontology reasoning, and preserve verified nanopublication evidence in the ACORN graph."
created: "2026-12-09"
updated: "2026-12-28"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-web, acorn-cli]
tags: [feature, rdf, ontology, reasoning, nanopublication, provenance, graph]
status: ready
execution: phased
phase_budget_hours: 5
---

# Current evidence

Reviewed 2026-12-28 at `c8f0f3946`.

- The [knowledge graph public contract](../../crates/acorn-schema/src/knowledge/contract.md) (version 1) is frozen. `acorn_schema::knowledge` implements its portable concept, statement, evidence and rule values under the `alloc` feature. `cargo nextest run -p acorn-schema knowledge` passed 29 tests on 2026-12-28.
- Decoding checks each value on its own and a `Materialization` as a whole, and rejects duplicate IDs, role conflicts, missing premises and ungrounded proofs. Checks for unknown or stale rules (U12) need the active rules, so ORN-04 and RDO-06 call `Materialization::check_rules`.
- The [RADS v1 plan](rads-ontology-reasoning.md) owns the portable evaluator and the RAD workflow. This plan owns the external graph adapter, nanopublication parsing and verification, and the mixed graph view. The adapter doesn't read RAD, so the RADS field names completed on 2026-12-28 leave ORN-03 to ORN-05 unchanged. They reach this plan through the RADS projection that ORN-06 displays.
- `acorn_lib::io::knowledge` and `tests/fixtures/knowledge/` don't exist yet. Sophia 0.9 and `oxixml-rdfxml` are workspace dependencies that only `acorn-schema` uses, for its `standard/rdf` codecs and parser tests, so ORN-03 adds Sophia to `acorn-lib`. The [RDF stack comparison](../_assets/linked-data-rdf-stack-comparison.md) predates that use, but its recommendation still holds.
- The contract ends with open owner questions on cross-scope joins, same-fact grouping, RAD digests and the initial bounds.

# Goal

Represent a bounded concept document or nanopublication beside RAD without forcing it into a Research Activity. Preserve explicit assertion, provenance, publication information, source digest, ontology mapping, and optional rule-derived statements.

# Decisions

- ACORN owns its public concept, statement, provenance, and materialization types; third-party RDF terms stay behind an adapter.
- Imported RDF is local/bounded and uses absolute IRIs, known datatypes, explicit graph roles, and no remote context/vocabulary fetch.
- Reuse the RDO-06 evaluator with an explicit allowlist per input profile. Preserve source and graph boundaries. Loading an external document never enables additional rules for the default RADS pass.
- Use one scoped `Statement` identity for the same fact across explanations. An `AssertedStatement` carries source evidence. A `DerivedStatement` carries a rule, version and ordered premise IDs. Use `MaterializedStatement` to collect supports, including multiple proofs and simultaneous direct evidence. Recompute support on source replacement.
- [Proposal typestate](rads-ontology-reasoning.md#assertion-lifecycle) belongs to the RDO host workflow. Portable values, validated imports and verified nanopublications confer no permission to edit RAD.
- Nanopublication imports preserve assertion, provenance, and publication-info graphs; Trusty URI verification is explicit and never inferred from any unrelated hash.
- Agent proposals may suggest concept mappings but remain `Untrusted` and require review.
- The contract selects Sophia (workspace 0.9 line) behind a private `acorn_lib::io::knowledge` adapter, keeps the existing `oxixml-rdfxml` path for RDF/XML and ACORN's inline-context JSON-LD codec, and forbids any RDF crate type in a public signature.
- Statement identity is `urn:acorn:statement:<sha256>` over the contract tag, dataset, graph, subject, predicate and object. It excludes source digests, so replacing a source keeps IDs and recomputes supports only. Unknown terms follow the contract's U1–U18 table.

# Execution phases

## ORN-03 — Import bounded non-RAD RDF

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; build on the portable values in `acorn_schema::knowledge`
- Exact write set: `crates/acorn-lib/src/io/knowledge/mod.rs` (new), `crates/acorn-lib/src/io/knowledge/import/mod.rs` (new), `crates/acorn-lib/src/io/knowledge/import/tests.rs` (new), `crates/acorn-lib/src/io/mod.rs`, `crates/acorn-lib/Cargo.toml` (workspace `sophia` dependency), `tests/fixtures/knowledge/concepts.ttl` (new), `tests/fixtures/knowledge/concepts.jsonld` (new), `tests/fixtures/knowledge/invalid-relative-iri.ttl` (new)
- Primary integration lock: linked-data adapter
- Outcome: Decode bounded local Turtle, RDF/XML, and existing JSON-LD/RDF JSON representations into ACORN-owned statements. Reject remote contexts, unsupported graph roles, oversized input, blank-node ambiguity, and unsafe literal behavior.
- Focused validation: Independent parser parity, malformed input, mixed named/default graphs, unknown predicate retention, no-network proof, and deterministic source digests.
- Handoff: Freeze import behavior for ORN-05 and for ORN-04 once the shared evaluator is available.

## ORN-04 — Adapt imported statements to the shared evaluator

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-03 and the shared evaluator from RDO-06
- Exact write set: `crates/acorn-lib/src/io/knowledge/mod.rs`, `crates/acorn-lib/src/io/knowledge/reasoning/mod.rs` (new), `crates/acorn-lib/src/io/knowledge/reasoning/tests.rs` (new), `tests/fixtures/knowledge/ontology.ttl` (new), `tests/fixtures/knowledge/reasoning.json` (new)
- Primary integration lock: ontology reasoning
- Outcome: Under the analysis feature, map imported statements and allowed rules into the shared evaluator. Preserve named graph scope, reject unauthorized cross-graph joins and expose the resulting premise and rule IDs. Keep the local RADS profile isolated from imported rule declarations.
- Focused validation: Positive entailment, cycles, missing premise, duplicate derivation, conflicting domain/range, unknown rule, iteration/statement limits, and replay stability.
- Handoff: Freeze deterministic materialization and provenance traces.

## ORN-05 — Verify nanopublication graphs

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-03
- Exact write set: `crates/acorn-lib/src/io/knowledge/mod.rs`, `crates/acorn-lib/src/io/knowledge/nanopublication/mod.rs` (new), `crates/acorn-lib/src/io/knowledge/nanopublication/tests.rs` (new), `tests/fixtures/knowledge/nanopublication.trig`, `tests/fixtures/knowledge/invalid-nanopublication.trig`
- Primary integration lock: nanopublication identity
- Outcome: Import the assertion, provenance, and publication-info graph roles; validate their required linkage and source evidence; preserve the named nanopublication identity. Qualify Trusty URI verification or keep it explicitly unavailable—never mark a plain digest or HTTP URL as verified.
- Focused validation: Valid/invalid graph roles, missing provenance, mismatched publication link, canonicalization boundary, wrong Trusty URI, unsupported signature, and replay.
- Handoff: Freeze the distinction between imported, verified, and publication-capable nanopublications. Publication remains outside this plan unless separately authorized.

## ORN-06 — Project mixed concepts into the graph

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-04, ORN-05 and RDO-24
- Exact write set: `crates/acorn-schema/src/knowledge/view/mod.rs`, `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/assets/app.css`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Extend the read-only graph with imported concept and nanopublication evidence. Extend the RDO-23 `GraphView` with distinct node and edge kinds for imported concepts and nanopublication graph roles, and reuse the RDO-19 evidence controls once they exist. Keep imported facts out of the asserted metric edge set and the direct RAD export. Coordinate shared files with RDO-18 through RDO-20 and RDO-23 through RDO-26.
- Focused validation: Mixed graph counts, source navigation, inference trace, graph omission rules, Turtle/RDF parse, accessibility list parity, bounded large fixtures, `make design-check`, and the Pages build and browser tests that `AGENTS.md` requires.
- Handoff: Freeze the mixed graph view and make ORN-07 eligible.

## ORN-07 — Wire CLI review and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-06 and the existing reviewed-draft/native Save boundaries
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/export/mod.rs`, `CommandLineHelp.md`, `docs/src/concepts/knowledge-graph.md` (new), `docs/src/concepts/README.md`, `docs/src/SUMMARY.md`, `.wiki/features/ontology-reasoning/index.md`, `.wiki/features/knowledge-graph-concepts.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: knowledge graph release gate
- Outcome: Let users inspect and report explicitly imported concepts and nanopublication evidence, show inferred premises and optionally propose explicit RAD links. Respect `--skip ontology` on applicable inference paths. Leave the local default, provider consent and RAD Turtle contract with the RADS child.
- Focused validation: CLI fixtures, review/cancel/save behavior, no-network parsing, `make check-wasm`, focused/full tests, docs, wiki validation, and dependency audit.
- Handoff: Preserve durable ontology and nanopublication documentation, then retire this plan and remove its portfolio entries.
