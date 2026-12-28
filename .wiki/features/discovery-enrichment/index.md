---
type: Plan
title: "Discovery and Enrichment"
code: E-DEN
description: "Coordinate deterministic discovery and reviewed enrichment so ACORN resolves as much RAD evidence as possible without an agent and uses agents for bounded ambiguity."
created: "2026-12-09"
updated: "2026-12-27"
difficulty: mixed
impact: critical
package: [acorn-schema, acorn-lib, acorn-cli, acorn-desktop]
tags: [feature, enrichment, inference, accessibility, provenance, media]
status: ready
execution: coordination
---

# Currency review — 2026-12-09

Scope: current gather extraction, provider enrichment, candidate admission, browser/desktop review, media schema, model acquisition, and FastEmbed 7.8.2 capabilities. The current repository supports deterministic discovery, structured provider enrichment, reviewed fixes, and partial candidate drafts, but it has no unified enrichment capability planner, image-similarity index, or automated caption generation. Source and documentation inspection establish the boundary; no new model download or quality run was performed.

# Outcome

Coordinate discovery and enrichment so deterministic local and provider-backed operations do as much as possible without an agent. Agents become an explicit enhancement for unresolved ambiguity, bounded extraction, semantic comparison, and reviewed proposal composition—not a substitute for identifiers, parsers, provider APIs, source evidence, or validation.

This Epic contains no executable work. Each child plan must preserve authored values, retain source/provider/model provenance, respect offline policy, distinguish deterministic facts from scored proposals, and require explicit acceptance before a proposal changes a RAD.

# Child plans

- [Compose automatic RAD enrichment with optional agents](../automatic-rad-enrichment.md) — Orchestrate deterministic/provider enrichment first and use agents only for bounded unresolved fields.
- [Complete structured research-activity enrichment](../../refactors/core/research-activity-enrichment-integration.md) — Merge provider and logbook evidence into typed RAD fields with deterministic identities and conflict behavior.
- [Automated image caption enrichment](../automated-caption-enrichment.md) — Define caption and alternative-text semantics, qualify a generation route, resolve bounded local images, and add reviewed proposals.
- [Visual media similarity](../visual-media-similarity.md) — Rank related project images and expose duplicate evidence without deleting, selecting, or rewriting media.

# FastEmbed exploration

[FastEmbed capability exploration](fastembed-applications.md) is supporting evidence for the [visual media similarity plan](../visual-media-similarity.md), not an executable plan itself. FastEmbed is not a caption generator. Its strongest ACORN candidates are:

- visual and semantic similarity discovery for project images, with duplicate evidence as a labeled subset;
- retrieval of approved caption or alternative-text candidates from a controlled corpus;
- clustering related media for review;
- paired image/text search for media discovery;
- reranking structured-provider or vocabulary candidates; and
- semantic search over normalized RAD text.

None of these uses is authorized merely by this Epic. A concrete consumer must become a separate executable plan with a measured corpus, target metric, exact model assets, privacy boundary, and mergeable outcome. FastEmbed similarity work does not gate deterministic RAD enrichment or initial caption generation.

# Current coordination

The existing `ImageObject.caption` field is required when an image object is supplied and is limited to 100 characters. Browser rendering and exports currently consume this field as visible caption and, in the browser, as image alternative text. A generated sentence therefore must not silently occupy the authored caption field unless the selected product contract accepts that semantic coupling.

Existing enrichment in `acorn-lib` is a provider pipeline for structured metadata and reviewed workflow decisions. Gather extraction remains deterministic before inference is considered. New enrichment capabilities should reuse review, validation, provenance, offline, cancellation, and native-save contracts without expanding the portable `Provider` enum until a concrete second consumer proves that abstraction.

Model acquisition currently owns identity-safe Hugging Face/OCI artifacts, while sidecar planning owns managed inference process contracts. Caption runtime qualification may consume those boundaries, but it must not block model acquisition's existing work or infer that FastEmbed assets are GGUF models.

Agents are optional capability enhancers:

1. parsers, identifiers, schemas, controlled vocabularies, local indexes, and trusted provider APIs run first;
2. deterministic candidates and conflicts retain source evidence;
3. an available agent may classify unresolved candidates, propose extraction mappings, compare related media, or synthesize a review explanation;
4. agent text never upgrades a proposal into an accepted fact; and
5. every agent-capable path has a deterministic/manual fallback and a no-agent fixture test.

# Dependencies and boundaries

- Automatic and structured enrichment both wait for [the RADS field changes](../../refactors/core/rads-schema-fields.md) to finish at RSF-17. Captions and image similarity don't use those fields and can proceed.
- FastEmbed and other multimodal runtimes are native-only unless a later plan proves a safe server boundary; do not add them to `acorn-wasm` or portable schema crates.
- A deterministic enrichment path must work without any configured agent, external model, or credentialed inference endpoint.
- A browser page may display reviewed caption and alternative-text metadata, but it must not load native ONNX or model weights.
- Network-loaded images require the same origin, redirect, credential, SSRF, byte, decode, and offline policy as other ACORN network inputs.
- Model output and proposed text remain `Untrusted` until validated into a bounded caption proposal and accepted by the user.
- Authored values win. Rejected, stale, unavailable, or failed generation never erases existing text.
- Generated values record the selected model or provider, source image identity, and accepted field-level provenance.

# Acceptance

Retire this Epic only when every retained child plan is retired or transferred to another Epic, deterministic discovery/enrichment has durable review and provenance contracts, and every remaining agent or FastEmbed capability has documented fallback, privacy, runtime, and quality boundaries.
