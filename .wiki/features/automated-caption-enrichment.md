---
type: Plan
title: "Automated image caption enrichment"
description: "Generate bounded caption and alternative-text proposals from explicitly selected RAD images and integrate only reviewed values."
created: "2026-12-09"
updated: "2026-12-09"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-cli, acorn-host, acorn-desktop]
tags: [feature, caption, accessibility, inference, vision, media, provenance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: `crates/acorn-schema/src/types.rs`, research-activity media fields and export helpers, `crates/acorn-web/src/media.rs`, the provider-neutral enrichment workflow, ACP inference configuration, model acquisition and sidecar boundaries, and FastEmbed 7.8.2 documentation. `ImageObject.caption` is an authored 100-character string. RAD export and web rendering consume it, and the browser reuses it as image alternative text. No automated image caption route, separate alternative-text field, multimodal native adapter, or model-quality acceptance exists. FastEmbed produces embeddings and reranking scores, not open-ended captions.

# Goal

Let a user explicitly request a description for one bounded image attached to a Research Activity, review a proposed caption or alternative-text value, and accept it into a validated draft. Existing authored values remain unchanged unless the user explicitly accepts a replacement. Offline and unavailable-model behavior is explicit; generated output never becomes an automatic write.

# Current evidence and boundaries

- `ImageObject` contains required `caption`, optional content size, content URL, width, and height. It has no separate image description or alternative-text field.
- Browser carousel slides currently use caption text for both visible `figcaption` and `alt`. This coupling is not an adequate accessibility model for automatically generated prose.
- Existing enrichment returns immutable proposals and field-level provenance through a reviewed workflow. It currently targets structured provider evidence and has a closed portable provider enum.
- Desktop Save and reviewed-copy boundaries are implemented and remain the correct effect boundary for accepted media metadata.
- FastEmbed supports text/image embeddings, sparse embeddings, multimodal embeddings, and reranking. None of those APIs generates a caption. Its image APIs can compare images and retrieve semantically paired text but cannot create arbitrary descriptions.
- Existing ACP/OpenAI-compatible inference can carry model output through ACORN's `Untrusted` boundary. A supported image attachment contract and end-to-end vision behavior still require qualification.
- Model downloads must remain explicit. Runtime model identity, digest, cache, license, memory, platform, and offline behavior are product decisions, not incidental details of an import.

# Decisions

1. A visible caption and accessibility-oriented alternative text are separate fields. CAP-01 freezes their semantics before any generation adapter writes data.
2. Generation fills an absent field by default. Replacement of authored text requires an explicit replace action and remains a separately reviewed proposal.
3. The first milestone supports one explicitly selected local image and one configured provider/runtime. It does not add batch captioning, arbitrary URLs, browser-side weights, or provider auto-selection.
4. Images must be resolved relative to the RAD source, bounded before decoding, and decoded only through supported native image readers. Remote loading is excluded from the first milestone.
5. Model output is `Untrusted`. ACORN validates language-independent shape, trimming, length, source fingerprint, and model identity; users retain content and accessibility judgment.
6. FastEmbed may be used to retrieve or rerank approved caption candidates in a later extension. It is not the initial open-ended caption generator.
7. Existing `--enrich` provider semantics remain unchanged. Caption generation uses a separately named command option or workflow capability.

# Dependencies

- CAP-01 requires an owner-approved caption/alternative-text schema contract because this is a public RAD schema change.
- The selected generation adapter must consume an existing reviewed inference, model acquisition, or sidecar boundary rather than introduce a second general model registry.
- CAP-03 follows the image-resolution contract and may share fixtures, but not ownership, with export and browser media resolution.
- CAP-05 depends on the existing reviewed-draft and native Save contracts. It does not require assistant chat or WebMCP to claim a captioning UI.
- Portable schema and serialization work remains WASM-safe. Native image decoding and inference are feature-gated out of WASM.
- A final FastEmbed retrieval extension, if pursued, becomes a separate child plan under the [Discovery and Enrichment Epic](discovery-enrichment/index.md).

# Acceptance criteria

- A user can select one supported local image and request a caption or alternative-text proposal without changing the RAD.
- Generated output contains source image fingerprint, selected runtime/provider identity, target field, and bounded `Untrusted` text.
- Empty, malformed, unsupported, stale, corrupt, oversized, and unavailable-model cases return typed failures without writes.
- Non-empty authored text is never replaced without an explicit replace proposal and acceptance.
- The accepted draft validates, retains field-level provenance, and reaches browser download or user-mediated native Save only through existing reviewed effects.
- Browser alt text uses the accepted accessibility field; visible caption rendering preserves authored captions.
- Default, no-default, caption-feature, and WASM configurations compile; no image model or ONNX runtime reaches portable builds.
- User and architecture documentation explain local/remote disclosure, model cache behavior, review limits, supported formats, and FastEmbed's retrieval-only role.

# Execution phases

## CAP-01 — Freeze caption and alternative-text semantics

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: owner approval to add an optional accessibility-description field to the public RAD schema
- Exact write set: `.wiki/features/automated-caption-enrichment.md`, `docs/src/concepts/acorn.md`, `tests/fixtures/schema/rads/caption-contract.json` (new)
- Primary integration lock: research-activity media schema contract
- Outcome: Define whether alternative text is optional, normalized, length-bounded, and represented separately from visible caption; document authored, generated, absent, and replacement states. Freeze the stable JSON name and serialized compatibility behavior without implementing the field.
- Focused validation: Inspect exported RAD schemas and existing media fixtures; validate positive, absent, unknown-field, and overlength fixture examples against the proposed contract.
- Handoff: Record the approved field name and limits; make CAP-02 eligible. If the owner rejects a separate field, stop and revise the acceptance goal before implementation.

## CAP-02 — Qualify a generation route

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-01
- Exact write set: `crates/acorn-lib/src/io/caption/qualification.md` (new), `tests/fixtures/caption/plot.png` (new), `tests/fixtures/caption/photo.png` (new), `tests/fixtures/caption/diagram.png` (new), `.wiki/features/automated-caption-enrichment.md`
- Primary integration lock: native caption provider contract
- Outcome: Compare one existing vision-capable configured inference route with one local generative route. Record input protocol, output, disclosure, model identity, cache/download behavior, licenses, expected platform matrix, startup, memory, latency, and sample quality. Record FastEmbed as a retrieval/ranking baseline only, not as a generator.
- Focused validation: Run deterministic fixture requests where credentials or a model are available; otherwise record the missing runtime as an unresolved qualification result and do not promote an adapter.
- Handoff: Select exactly one first-generation route or mark CAP-03 blocked with the missing runtime evidence. Name the required model assets and native feature.

## CAP-03 — Add the caption schema and provenance

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-01
- Exact write set: `crates/acorn-schema/src/types.rs`, `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/util/constants/mod.rs`
- Primary integration lock: research-activity schema roots
- Outcome: Add the approved accessibility-description field and serializable provenance needed to distinguish authored and accepted generated values. Preserve deserialization of existing documents without a field.
- Focused validation: Focused `acorn-schema` round-trip, validation, JSON Schema, and compatibility tests.
- Handoff: Freeze the schema and expose only portable values to the native adapter.

## CAP-04 — Resolve and bound selected local images

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-03; CAP-02 selected runtime
- Exact write set: `crates/acorn-lib/src/io/caption/mod.rs` (new), `crates/acorn-lib/src/io/caption/input.rs` (new), `crates/acorn-lib/src/io/caption/input/tests.rs` (new), `crates/acorn-lib/src/io/mod.rs`
- Primary integration lock: native caption input boundary
- Outcome: Resolve one `contentUrl` relative to the verified RAD source, reject traversal and unsupported formats, enforce byte/dimension/pixel bounds, fingerprint exact input bytes, and return normalized local image data plus source provenance.
- Focused validation: Missing, relative, absolute, traversal, corrupt, oversized, JPEG, PNG, WebP, and offline cases.
- Handoff: Freeze the bounded image request and make CAP-05 eligible.

## CAP-05 — Implement the selected caption adapter

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CAP-02 accepted runtime and CAP-04 bounded image request
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/caption/adapter.rs` (new), `crates/acorn-lib/src/io/caption/adapter/tests.rs` (new), `deny.toml`
- Primary integration lock: caption runtime dependency
- Outcome: Turn one bounded image and target-field instruction into a typed result containing `Untrusted` text, runtime/provider identity, model revision, cancellation, timeout, and redacted diagnostics. No file or RAD mutation is permitted.
- Focused validation: Empty, malformed, oversized, timeout, cancellation, unavailable, offline, and successful fixture outcomes; inspect dependency features and model cache behavior.
- Handoff: Publish a pure typed proposal adapter; release any workspace manifest lock.

## CAP-06 — Add reviewed caption proposals

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-05
- Exact write set: `crates/acorn-lib/src/io/workflow/mod.rs`, `crates/acorn-lib/src/io/workflow/tests/mod.rs`, `crates/acorn-cli/src/commands/format/mod.rs`, `crates/acorn-cli/src/commands/format/tests/mod.rs`
- Primary integration lock: reviewed enrichment workflow
- Outcome: Produce caption and alternative-text proposals in the existing review model, with explicit accept, decline, replace, and stale-source outcomes. Applying an accepted proposal changes only an unsaved validated draft.
- Focused validation: Fill, preserve, explicit replace, decline, stale source, invalid output, no-model, and provenance cases.
- Handoff: Freeze the proposal/review contract and make CAP-07 eligible.

## CAP-07 — Integrate download and native Save

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-06 and the accepted native Save/selected-root contract
- Exact write set: `crates/acorn-web/src/media.rs`, `crates/acorn-host/src/command/local/caption.rs` (new), `crates/acorn-host/src/command/local/mod.rs`, `crates/acorn-host/src/command/local/caption/tests.rs` (new), `crates/acorn-desktop/src/commands.rs`
- Primary integration lock: reviewed caption save boundary
- Outcome: Browser download and Desktop Save receive only an explicitly accepted, revalidated draft. Browser alt text uses the new accessibility field while visible caption remains authored unless separately accepted.
- Focused validation: Browser download bytes, Desktop temporary-file save, stale overwrite refusal, alt/caption rendering, and no unsolicited model request.
- Handoff: Record end-to-end accepted-copy behavior and make CAP-08 eligible.

## CAP-08 — Document, gate, and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CAP-07; CAP-02 runtime acceptance
- Exact write set: `README.md`, `ARCHITECTURE.md`, `CommandLineHelp.md`, `docs/src/concepts/acorn.md`, `docs/src/concepts/enrichment.md`, `docs/src/SUMMARY.md`, `.wiki/features/discovery-enrichment/index.md`, `.wiki/features/automated-caption-enrichment.md`, `.wiki/features/discovery-enrichment/fastembed-applications.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: caption release gate
- Outcome: Publish user disclosure, model/cache/license behavior, review limits, supported formats, generated provenance, and offline semantics. Record platform and model-quality acceptance, then retire the executable plan.
- Focused validation: Focused caption tests, `make check-wasm`, `make lint`, `make test`, `make help-cli`, dependency/license audit, browser/native acceptance, wiki validator, and `git diff --check`.
- Handoff: Preserve durable contract and model evidence outside `.wiki`, then delete this plan and remove index, network, and lane references.
