---
type: Plan
title: "Visual media similarity and duplicate evidence"
description: "Add a read-only local image-similarity index with ranked related-media results and separately labeled duplicate evidence."
created: "2026-12-09"
updated: "2026-12-09"
difficulty: high
impact: medium
package: [acorn-lib, acorn-cli, acorn-web, acorn-desktop]
tags: [feature, image, similarity, duplicate-detection, fastembed, embeddings, local]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: ACORN's RAD image references, browser media projection, local export/report boundaries, current native model acquisition, and FastEmbed 7.8.2 image APIs. ACORN can render authored local images but has no image index, exact-duplicate scan, perceptual hash, embedding cache, similarity report, or native ONNX feature. FastEmbed returns vectors, not captions or duplicate authority. The [capability exploration](discovery-enrichment/fastembed-applications.md) records the proposed similarity-first ordering.

# Goal

Given a bounded local or previously downloaded image corpus, return ranked related-media candidates plus exact and near-duplicate evidence. The first release is read-only: it cannot delete files, replace `contentUrl`, select a canonical image, generate captions, or admit metadata.

# Current contract

- Similarity is broader than duplication. A close result may indicate the same project, subject, instrument, event, plot, map, slide, diagram, or crop.
- Exact byte identity and deterministic perceptual evidence remain separate channels.
- A model score produces `candidate` evidence with model, preprocessing, metric, threshold/index version, and source digests—not a factual duplicate claim.
- The initial corpus is local and explicitly selected. Remote loading, service indexing, background scanning, and cross-user indexes are excluded.
- Browser and Desktop consume reports; native code owns model loading and inference.
- FastEmbed is added only if held-out similarity ranking justifies its ONNX runtime and model-cache cost over deterministic baselines.

# Execution phases

## VMS-01 — Freeze the labeled image corpus contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: owner approval for a redistributable synthetic or suitably licensed evaluation corpus
- Exact write set: `.wiki/features/visual-media-similarity.md`, `tests/fixtures/media-similarity/README.md` (new), `tests/fixtures/media-similarity/pairs.json` (new)
- Primary integration lock: media similarity evaluation corpus
- Outcome: Define exact, reencoded, resized, cropped, edited, related, and unrelated pair labels; record license, source, image purpose, expected dimensions, and calibration/held-out split. Prefer synthetic fixtures and transformed owned images.
- Focused validation: Every fixture has a valid review label, source/license note, digest, dimensions, and format; no held-out pair appears in calibration.
- Handoff: Freeze the corpus manifest and make VMS-02 eligible.

## VMS-02 — Implement exact and perceptual baselines

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VMS-01
- Exact write set: `crates/acorn-lib/src/io/media_similarity/mod.rs` (new), `crates/acorn-lib/src/io/media_similarity/baseline.rs` (new), `crates/acorn-lib/src/io/media_similarity/tests.rs` (new), `crates/acorn-lib/src/io/mod.rs`
- Primary integration lock: local media similarity contract
- Outcome: Scan bounded image inputs, compute SHA-256, deterministic dimensions/format, and a small perceptual fingerprint. Group exact matches and rank perceptual near-duplicates without model weights.
- Focused validation: Byte, metadata, format, resize, compression, crop, corruption, oversized, unsupported, and deterministic-order fixtures.
- Handoff: Record held-out baseline recall/precision and make VMS-03 eligible.

## VMS-03 — Qualify one FastEmbed image model

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VMS-02 baseline accepted
- Exact write set: `crates/acorn-lib/src/io/media_similarity/qualification.md` (new), `tests/fixtures/media-similarity/baseline.json` (new), `.wiki/features/visual-media-similarity.md`
- Primary integration lock: image embedding model selection
- Outcome: Measure one pinned image model against held-out neighbor ranking and cluster usefulness. Record model revision/license/digest, preprocessing, dimensions, distance metric, cold/warm time, peak RSS, cache bytes, supported formats, platform constraints, and incremental gain over VMS-02.
- Focused validation: Calibration-only threshold selection, held-out top-1/3/10 precision and recall, false-positive review by image class, and repeatable ranking.
- Handoff: Select the model only if incremental benefit justifies the dependency and runtime burden; otherwise retire the embedding branch and preserve the deterministic baseline for a smaller plan.

## VMS-04 — Add the native similarity index

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: VMS-03 accepted a model
- Exact write set: `Cargo.toml`, `Cargo.lock`, `crates/acorn-lib/Cargo.toml`, `deny.toml`, `crates/acorn-lib/src/io/media_similarity/index.rs` (new), `crates/acorn-lib/src/io/media_similarity/index/tests.rs` (new)
- Primary integration lock: Workspace graph
- Outcome: Add FastEmbed behind a disabled-by-default native feature, prefer ACORN-managed verified local assets, generate bounded embeddings off the async executor, and cache by source digest/model/preprocessing identity.
- Focused validation: Feature-tree, audit, offline/no-cache, corrupt model, cache invalidation, cancellation, concurrency, memory-bound, and repeatability checks; `make check-wasm` proves no dependency leaks to portable builds.
- Handoff: Release the manifest lock and expose only ACORN-owned request/result types.

## VMS-05 — Produce reviewed similarity reports

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VMS-02; VMS-04 when the embedding path is adopted
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/format/mod.rs`, `crates/acorn-cli/src/commands/report/mod.rs`, `crates/acorn-cli/src/commands/report/tests.rs`, `CommandLineHelp.md`
- Primary integration lock: CLI report composition
- Outcome: Emit a deterministic report with ranked related images, exact/perceptual/embedding evidence levels, source paths, digests, model identity, scores, and explicit skipped/error counts. The command remains read-only.
- Focused validation: Stable ordering, threshold/neighborhood controls, no-model baseline, no-image, skipped, oversized, and repeated-run cases; prove no RAD or source bytes change.
- Handoff: Freeze the report schema and make VMS-06 eligible.

## VMS-06 — Add Desktop and browser review surfaces

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VMS-05; ABW reviewed local-report and selected-source contracts
- Exact write set: `crates/acorn-web/src/media_similarity.rs` (new), `crates/acorn-web/src/tests/media_similarity.rs` (new), `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-desktop/src/commands/report.rs`, `crates/acorn-desktop/src/commands/report/tests.rs`
- Primary integration lock: Desktop media review
- Outcome: Load a prepared similarity report, display related-image candidates and evidence, open or save the report, and label duplicate-like rows without mutating source files or RAD references.
- Focused validation: Empty, large, inaccessible, keyboard, reduced-motion, mobile, source-navigation, and save/cancel cases.
- Handoff: Record UX acceptance and make VMS-07 eligible.

## VMS-07 — Publish evidence and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VMS-06 and measured model-quality acceptance, or an explicit decision to ship the deterministic-only baseline
- Exact write set: `README.md`, `ARCHITECTURE.md`, `docs/src/concepts/enrichment.md`, `docs/src/cli-reference/commands/report.md`, `.wiki/features/discovery-enrichment/index.md`, `.wiki/features/visual-media-similarity.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: visual similarity release gate
- Outcome: Publish model/cache/license, privacy, metric, threshold, deterministic fallback, and no-mutation contracts; preserve durable evaluation evidence and retire the plan.
- Focused validation: Focused/full tests, dependency audit, portability checks, Desktop/browser acceptance, documentation links, wiki validator, and diff check.
- Handoff: Move the result contract and evaluation summary to durable documentation, then delete this plan and all portfolio references.

