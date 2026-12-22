---
type: Plan
title: Research activity graph in the ACORN browser
description: Add an accessible, interactive Graph page over validated RAD connections with a portable linked-data projection and Turtle export.
created: "2026-11-25"
updated: "2026-12-21"
difficulty: high
impact: high
package: [acorn-web, acorn-schema]
tags: [feature, browser, research-activity, graph, rdf, turtle, accessibility]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/tests/research_graph.rs`, `crates/acorn-web/src/session.rs`, `crates/acorn-schema/src/standard/rads/graph.rs`, `graph-smoke.mjs`; overlapping history through `b8579271` and the existing uncommitted tree. Graph, Turtle and per-file bucket provenance are implemented, including the repeated-project-identifier regression. ABW-63/64 are satisfied implementation prerequisites. GPH-07 retains the combined-source/browser/accessibility acceptance matrix with RIX-02; no missing Graph-page implementation remains. Source/fixture inspection is distinguished from executed checks in the root portfolio review. On 2026-12-21 the owner decided the Graph page will derive from the RADS projection ([RDO-23 to RDO-26](rads-ontology-reasoning.md)); GPH-07 accepts the current graph, and RDO-24 reruns `graph-smoke.mjs` on the new model.

# Outcome

People can open `/graph` beside Portfolio, explore how loaded research activities connect to projects, organizations, contributors, identifiers, and explicitly related activities, and inspect the RAD source behind every connection. The graph is a view of the same validated, bounded workspace as Portfolio. A downloadable Turtle representation expresses the supported relations using documented RDF terms; the visualization and RDF output consume one deterministic graph projection.

The [OKF Plan Browser Graph](https://www.jasonwohlgemuth.com/okf-plan-browser/graph) is the interaction reference: a searchable network, typed/color-coded nodes and edges, filters, focus/neighbor exploration, selected-node details, fit/zoom/reset, and an equivalent navigable list. ACORN uses research relationships and its existing shell, theme, and data permissions. The public route's HTML and bundled GraphPage source were inspected on 2026-11-25; its live rendered page could not be observed in the available browser host. Recheck responsive visual details before UI acceptance, without making them a semantic dependency.

# Current evidence

The portable RAD graph and deterministic Turtle producer are implemented in `crates/acorn-schema/src/standard/rads/{graph,graph_rdf}.rs`. The browser Graph page projects validated workspace activities through `Workspace::provenance(file)`, preserving each bucket's identity; the repeated-identifier regression is in `crates/acorn-web/src/tests/research_graph.rs`.

The [RAD graph profile](browser-research-graph-profile.md), [workspace guide](../../crates/acorn-web/README.md), schema tests and `scripts/graph-smoke.mjs` preserve accepted graph semantics, bounds, source navigation and earlier root/subpath browser evidence. ABW-63/64 implementation is complete. GPH-07 retains the integrated combined-source matrix with RIX-02, including hosted providers, browser engines and accessibility; no new live acceptance was performed in this review.

# Dependencies and boundaries

- The initial local/single-bucket graph can follow the accepted `ResearchIndex` projection; final multi-bucket identity and source behavior consume [verified ABW-63/64 and remaining RIX-02](acorn-browser-workspace/research-index/index.md#rix-02--accept-multiple-bucket-index-behavior). Do not make the first local graph wait for hosted private-provider acceptance [RIX-01](acorn-browser-workspace/research-index/index.md#rix-01--accept-the-initial-research-activity-index-capability). The final acceptance phase waits for the combined-source contract so duplicate paths across buckets cannot collide.
- Coordinate shared `acorn-web` UI/styles/assets with ABW, USW, BWP, and ACK owners; schema roots with schema/standards owners. Use a bounded, dependency-free SVG diagram driven by the same accessible list model; inspect the reference GraphPage's interaction details without importing its D3/React bundle.
- The Graph page is read-only. Turtle is an export of **supported graph relations**, not a lossless serialization of every RAD field or a claim that arbitrary Turtle can be imported as RAD. Import, round-trip fidelity, named graphs, and external RDF federation require separate evidence and plans.

# Acceptance criteria

1. With bundled sample RADs, `/graph` shows typed nodes and directed, labeled connections; selecting a node shows its direct relations, source activity/file, and an in-app route to Portfolio details. Explicit cross-activity links are visually distinct from shared entity membership.
2. Search, entity/edge filters, focus radius, fit/zoom/reset, and URL-restorable selection work on desktop and narrow screens. Empty, oversized, malformed/invalid, missing-target, and deleted-workspace states explain what happened without stale nodes.
3. A keyboard and screen-reader user can reach every result through a semantic node/relationship list and selected-node panel; colors are supplemented by text, focus is visible, reduced motion is respected, and no canvas interaction is required to open details.
4. A stable Turtle download contains only documented, source-backed relations, parses under an independent RDF parser, and has the same entity/edge counts as the graph projection after applying its documented omission rules. Local data stays local; navigation or export causes no remote fetch.
5. Focused Rust/WASM and browser checks pass at root and `/acorn/` base paths, with a bounded large-fixture performance check and no new workspace Clippy warnings.

# Execution phases

## GPH-07 — Accept the combined-source graph

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: verified multi-bucket state and controls plus RIX-02 combined-source acceptance
- Exact write set: `crates/acorn-web/scripts/graph-smoke.mjs`, `crates/acorn-web/src/tests/graph.rs`, `README.md`, `ARCHITECTURE.md`
- Primary integration lock: browser acceptance and documentation
- Outcome: Verify local plus multiple source buckets, same relative path across sources, replacement/removal, large graph limits, accessibility, reduced motion, and static-host deployment; document the graph and linked-data scope.
- Focused validation: Focused Rust tests, graph browser smoke at root and `/acorn/`, `make web-check`, `cargo clippy --workspace --no-deps --all-targets`, `cargo fmt --check`, and `make check-wasm` when its target is installed.
- Handoff: Durable acceptance evidence in tests/docs; retire this plan and its index/network/lane entries once all criteria hold.
