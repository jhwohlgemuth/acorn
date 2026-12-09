---
type: Plan
title: "Ontology-aligned knowledge concepts and nanopublications"
description: "Import bounded non-RAD concepts, apply traceable ontology reasoning, and preserve verified nanopublication evidence in the ACORN graph."
created: "2026-12-09"
updated: "2026-12-09"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-web, acorn-cli]
tags: [feature, rdf, ontology, reasoning, nanopublication, provenance, graph]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: `acorn-schema` RAD graph and RDF/Turtle support, Dublin Core normalized graph, linked-data stack comparison, browser graph profile, dPID distinction, and existing logbook related-resource boundaries. ACORN has RDF terms/codecs and a RAD graph but no owned external-concept model, ontology rule contract, nanopublication parser/verifier, or mixed-concept graph projection.

# Goal

Represent a bounded concept document or nanopublication beside RAD without forcing it into a Research Activity. Preserve explicit assertion, provenance, publication information, source digest, ontology mapping, and optional rule-derived statements.

# Decisions

- ACORN owns its public concept, statement, provenance, and materialization types; third-party RDF terms stay behind an adapter.
- Imported RDF is local/bounded and uses absolute IRIs, known datatypes, explicit graph roles, and no remote context/vocabulary fetch.
- Ontology reasoning begins with a small allowlisted rule set such as `rdfs:subClassOf`, `rdfs:subPropertyOf`, `rdfs:domain`, and `rdfs:range`; broader OWL entailment requires later evidence.
- Every inferred triple records the rule and exact premise statement IDs.
- Nanopublication imports preserve assertion, provenance, and publication-info graphs; Trusty URI verification is explicit and never inferred from any unrelated hash.
- Agent proposals may suggest concept mappings but remain `Untrusted` and require review.

# Execution phases

## ORN-01 — Freeze the concept and ontology contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; use the existing RDF stack comparison as current evidence
- Exact write set: `crates/acorn-schema/src/knowledge/contract.md` (new), `.wiki/features/knowledge-graph-concepts.md`
- Primary integration lock: knowledge graph public contract
- Outcome: Define owned `Concept`, `Statement`, `Evidence`, `OntologyRule`, and `MaterializedStatement` values; state allowed IRI, literal, named-graph, source-digest, and unknown-extension behavior. Select Sophia or an equivalent adapter boundary without exposing it publicly.
- Focused validation: Review contract examples for RAD, organization, event, ontology class, explicit RDF edge, and nanopublication graph roles; identify all required unknown-term behavior.
- Handoff: Freeze the bounded public contract and make ORN-02 eligible.

## ORN-02 — Add portable concept and rule values

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-01
- Exact write set: `crates/acorn-schema/src/knowledge/mod.rs` (new), `crates/acorn-schema/src/knowledge/concept.rs` (new), `crates/acorn-schema/src/knowledge/rule.rs` (new), `crates/acorn-schema/src/lib.rs`, `crates/acorn-schema/src/knowledge/tests/mod.rs` (new)
- Primary integration lock: schema roots
- Outcome: Add strict, serializable concept, statement, rule, and materialization types with absolute-IRI and source/provenance validation.
- Focused validation: Serde/JSON Schema, malformed IRI, relative reference, datatype, bound, duplicate statement, provenance, and round-trip tests.
- Handoff: Freeze portable values and make ORN-03 eligible.

## ORN-03 — Import bounded non-RAD RDF

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-02
- Exact write set: `crates/acorn-lib/src/io/knowledge/mod.rs` (new), `crates/acorn-lib/src/io/knowledge/import.rs` (new), `crates/acorn-lib/src/io/knowledge/import/tests.rs` (new), `crates/acorn-lib/src/io/mod.rs`, `tests/fixtures/knowledge/concepts.ttl` (new), `tests/fixtures/knowledge/concepts.jsonld` (new), `tests/fixtures/knowledge/invalid-relative-iri.ttl` (new)
- Primary integration lock: linked-data adapter
- Outcome: Decode bounded local Turtle, RDF/XML, and existing JSON-LD/RDF JSON representations into ACORN-owned statements. Reject remote contexts, unsupported graph roles, oversized input, blank-node ambiguity, and unsafe literal behavior.
- Focused validation: Independent parser parity, malformed input, mixed named/default graphs, unknown predicate retention, no-network proof, and deterministic source digests.
- Handoff: Freeze import behavior and make ORN-04 eligible.

## ORN-04 — Materialize traceable ontology rules

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-03
- Exact write set: `crates/acorn-lib/src/io/knowledge/reasoning.rs` (new), `crates/acorn-lib/src/io/knowledge/reasoning/tests.rs` (new), `tests/fixtures/knowledge/ontology.ttl` (new), `tests/fixtures/knowledge/reasoning.json` (new)
- Primary integration lock: ontology reasoning
- Outcome: Apply a bounded allowlist of ontology rules, preserve explicit statements, deduplicate inferred statements, record exact premise/rule IDs, and terminate within fixed iteration/node ceilings.
- Focused validation: Positive entailment, cycles, missing premise, duplicate derivation, conflicting domain/range, unknown rule, iteration/statement limits, and replay stability.
- Handoff: Freeze deterministic materialization and provenance traces.

## ORN-05 — Verify nanopublication graphs

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-03
- Exact write set: `crates/acorn-lib/src/io/knowledge/nanopublication.rs` (new), `crates/acorn-lib/src/io/knowledge/nanopublication/tests.rs` (new), pinned nanopublication fixtures
- Primary integration lock: nanopublication identity
- Outcome: Import the assertion, provenance, and publication-info graph roles; validate their required linkage and source evidence; preserve the named nanopublication identity. Qualify Trusty URI verification or keep it explicitly unavailable—never mark a plain digest or HTTP URL as verified.
- Focused validation: Valid/invalid graph roles, missing provenance, mismatched publication link, canonicalization boundary, wrong Trusty URI, unsupported signature, and replay.
- Handoff: Freeze the distinction between imported, verified, and publication-capable nanopublications. Publication remains outside this plan unless separately authorized.

## ORN-06 — Project mixed concepts into the graph

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-04 and ORN-05; GPH-07 evidence remains independent
- Exact write set: `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/assets/app.css`
- Primary integration lock: mixed knowledge graph projection
- Outcome: Add explicit RAD, concept, ontology, inferred, and nanopublication node/edge kinds; show evidence/source distinctions in the graph and export only the approved RDF profile. Keep browser rendering read-only.
- Focused validation: Mixed graph counts, source navigation, inference trace, graph omission rules, Turtle/RDF parse, accessibility list parity, and bounded large fixtures.
- Handoff: Freeze the mixed graph view and make ORN-07 eligible.

## ORN-07 — Wire CLI review and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ORN-06 and the existing reviewed-draft/native Save boundaries
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/export/mod.rs`, `CommandLineHelp.md`, `docs/src/concepts/knowledge-graph.md` (new), `docs/src/concepts/README.md`, `docs/src/SUMMARY.md`, `.wiki/features/ontology-reasoning/index.md`, `.wiki/features/knowledge-graph-concepts.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: knowledge graph release gate
- Outcome: Let users inspect/import/report bounded concepts and nanopublication evidence, show inferred premises, and optionally propose explicit RAD links without automatic promotion.
- Focused validation: CLI fixtures, review/cancel/save behavior, no-network parsing, `make check-wasm`, focused/full tests, docs, wiki validation, and dependency audit.
- Handoff: Preserve durable ontology and nanopublication documentation, then retire this plan and remove its portfolio entries.
