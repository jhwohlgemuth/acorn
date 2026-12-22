---
type: Plan
title: "Ontology, Reasoning, and Nanopublications"
code: E-ONT
description: "Coordinate default local RADS v1 reasoning, source-backed graph views, explicit review before writes, bounded concept import and immutable nanopublication evidence."
created: "2026-12-09"
updated: "2026-12-21"
difficulty: mixed
impact: critical
package: [acorn-schema, acorn-analysis, acorn-lib, acorn-cli, acorn-service, acorn-wasm, acorn-web, acorn-desktop]
tags: [feature, ontology, reasoning, rdf, nanopublication, knowledge-graph, provenance]
status: ready
execution: coordination
---

# Currency review — 2026-12-19

The PR includes a tested [RADS v1 ontology](../../../docs/src/_assets/ontology/rads.owl) and four reference checks under `make ontology`. The [offline discovery evaluation](../rads-ontology-reasoning.md#offline-discovery-evaluation) verified three provider lookups and the nine chain descriptors. Generic extraction stays outside automatic enrichment. The browser emits a source-backed graph using its own terms. Portable entailment, default CLI checks, reviewed inference proposals and evidence views remain product work. External concept import and nanopublication verification have separate acceptance criteria.

# Outcome

Let authors inspect how RAD records, external research concepts and nanopublications connect. Give each derived answer a reproducible path back to source assertions. Keep each evidence type identifiable through display, review and export.

# Child plans

- [RADS v1 reasoning across docs, CLI and the workspace graph](../rads-ontology-reasoning.md) — Own the field crosswalk, reference guide, portable evaluator, default CLI behavior, browser overlay and parity gates.
- [Ontology-aligned knowledge concepts and nanopublications](../knowledge-graph-concepts.md) — Add bounded external concept input, ontology mapping, provenance-aware reasoning, nanopublication validation, and graph/report integration.
- [Research activity graph in the ACORN browser](../browser-research-graph.md) — Owns the existing validated-RAD visualization and Turtle baseline.
- [Add read-only dPID research-object support](../dpid-research-object-support.md) — Owns dPID identity/resolver boundaries and the explicit distinction from nanopublications.

# Coordination

Start with the [RDO diagrams and worked questions](../rads-ontology-reasoning.md#how-to-read-the-graph). The shared Rust projection emits asserted facts and indexes local evidence. Use `make ontology-projection` for the reference inference and validation check.

The planned CLI rollout will run local RADS v1 reasoning by default on applicable check, format, gather and direct RAD Turtle export paths. Support `--skip ontology` or `-S ontology` to opt out. Keep network enrichment opt-in and require explicit review for any promotion. The Graph page and its Turtle derive from the RADS projection (RDO-23 to RDO-26); the legacy `urn:acorn:graph:` vocabulary is retired after one release, and metrics use only asserted edges.

ORN-01/02 own portable statement and evidence types. RDO-06 owns the shared bounded evaluator in `acorn-analysis`. ORN-04 adapts imported graphs to it. Neither external RDF import nor nanopublication verification gates the local RADS path. Serialize edits to the same Graph and CLI files.

## Assertion lifecycle

Keep statement evidence and permission to edit a record separate. ORN-01/02 define source-backed assertions and rule-backed derivations. The same statement can have both kinds of support. Preserve its identity and both explanations.

Use Rust typestate for the [review and write path](../rads-ontology-reasoning.md#assertion-lifecycle) in RDO-13/14. Only explicit approval followed by a fresh source check can authorize a write. Serialized decisions and browser views carry evidence and status only. Keep workflow states out of RADS v1 and the rule evaluator.

Apply these steps in order.

1. Preserve explicit statements and their source graphs.
2. Apply only declared ontology relationships.
3. Bound derivations and record the rule and premises behind each one.
4. Present evidence and eligible changes for review.
5. Save only a reviewed value whose source still matches. Project the saved RAD again to obtain a new assertion.

Nanopublication identity is separate from graph assertion identity. A publication may be imported and verified as immutable evidence without authorizing ACORN to publish, endorse, or federate it.

# Dependencies and boundaries

- Public concepts use absolute, allowlisted predicate/class IRIs and bounded RDF input.
- No remote ontology or JSON-LD context is fetched during parsing.
- Agent/model suggestions may propose mappings or explanations, but never create accepted ontology triples directly.
- The graph may show mixed RAD, concept, and nanopublication nodes when their evidence type is explicit.
- dPID, DID, CID, RDF-star, signatures, and nanopublication publication are distinct capabilities; this Epic does not claim them interchangeably.
- Browser graph consumers remain read-only and receive precomputed projections.

# Acceptance

Retire this Epic when every child has durable code, test and documentation evidence. Require native and WASM agreement for the supported v1 rules, demonstrated default and skipped CLI behavior, and a graph that distinguishes explicit RAD relations, imported concepts, inferred statements, nanopublication assertions and human-reviewed promotions. Require compile-fail coverage for bypassed review and runtime evidence that stale or replayed decisions cannot change a RAD.

