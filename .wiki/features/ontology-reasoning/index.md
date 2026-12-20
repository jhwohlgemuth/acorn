---
type: Plan
title: "Ontology, Reasoning, and Nanopublications"
code: E-ONT
description: "Coordinate graph representation, ontology-aligned inference, and immutable nanopublication evidence for RAD and non-RAD concepts."
created: "2026-12-09"
updated: "2026-12-19"
difficulty: mixed
impact: critical
package: [acorn-schema, acorn-lib, acorn-web, acorn-desktop]
tags: [feature, ontology, reasoning, rdf, nanopublication, knowledge-graph, provenance]
status: planned
execution: coordination
---

# Currency review — 2026-12-09

Scope: portable RAD graph and Turtle projection, normalized Dublin Core/RDF support, linked-data stack comparison, current browser Graph, dPID/nanopublication boundary, and logbook plans. ACORN currently emits a bounded RAD graph and RDF formats, but it does not import arbitrary concept documents, materialize ontology reasoning, verify nanopublication Trusty URIs, or publish nanopublications.

# Outcome

Bring research concepts that are not complete Research Activity records into one source-backed knowledge graph. Concepts may be asserted, linked, reasoned over, and exported without pretending they are RAD documents. Nanopublications carry small asserted claims plus provenance and publication information; ACORN preserves immutable identity and never converts graph proximity or model output into accepted fact.

# Child plans

- [Ontology-aligned knowledge concepts and nanopublications](../knowledge-graph-concepts.md) — Add bounded external concept input, ontology mapping, provenance-aware reasoning, nanopublication validation, and graph/report integration.
- [Research activity graph in the ACORN browser](../browser-research-graph.md) — Owns the existing validated-RAD visualization and Turtle baseline.
- [Add read-only dPID research-object support](../dpid-research-object-support.md) — Owns dPID identity/resolver boundaries and the explicit distinction from nanopublications.

# Coordination

The existing RAD graph remains a deterministic projection. The ontology child adds an ACORN-owned term/statement adapter instead of exposing a third-party RDF model as the public schema.

Reasoning order is:

1. preserve explicit input statements and named source/provenance;
2. apply only declared ontology relationships;
3. materialize bounded derived statements with a rule and premise trace;
4. attach confidence or review only at the consumer boundary; and
5. require explicit acceptance before a derived statement is promoted into RAD metadata.

Nanopublication identity is separate from graph assertion identity. A publication may be imported and verified as immutable evidence without authorizing ACORN to publish, endorse, or federate it.

# Dependencies and boundaries

- Public concepts use absolute, allowlisted predicate/class IRIs and bounded RDF input.
- No remote ontology or JSON-LD context is fetched during parsing.
- Agent/model suggestions may propose mappings or explanations, but never create accepted ontology triples directly.
- The graph may show mixed RAD, concept, and nanopublication nodes when their evidence type is explicit.
- dPID, DID, CID, RDF-star, signatures, and nanopublication publication are distinct capabilities; this Epic does not claim them interchangeably.
- Browser graph consumers remain read-only and receive precomputed projections.

# Acceptance

Retire this Epic when every child has durable code/test/documentation evidence and the graph can distinguish explicit RAD relations, imported concepts, inferred statements, nanopublication assertions, and human-reviewed promotions without collapsing their provenance.

