# FastEmbed image-similarity exploration

Reviewed 2026-12-09 against FastEmbed 7.8.2, ACORN's current media schema, enrichment workflow, browser rendering, report assembly, and model acquisition boundaries. This is an exploration record for the [Discovery and Enrichment Epic](index.md), not authorization to add a dependency.

## Proposed outcome

Let an operator scan a bounded local or previously downloaded image corpus and discover visually or semantically related images, including:

1. images showing the same project, subject, equipment, event, or visual concept;
2. related plots, diagrams, maps, slides, and screenshots with useful differences;
3. alternatives suitable for report or asset review; and
4. byte-identical, recompressed, resized, or cropped duplicates as a stricter subset.

ACORN must present these as ranked similarity candidates with evidence. Duplicate identity is a label one caller may apply; it is not the top-level meaning of a FastEmbed score. ACORN must not merge, delete, rename, deduplicate, select, or replace authored media automatically. The primary consumers are research-media discovery, report preparation, and corpus review; caption enrichment remains separate.

## Capability boundary

FastEmbed produces dense text embeddings, sparse text embeddings, image embeddings, multimodal embeddings, and reranking scores. It does not generate captions or arbitrary prose. Its image model accepts image paths, bytes, or decoded images and returns vectors. Those vectors can rank or cluster visually related images, but a vector score alone does not establish that files are duplicates, that one image is authoritative, or that their scientific meaning is equivalent.

FastEmbed 7.8.2:

- is Apache-2.0 licensed and declares Rust 1.88;
- uses ONNX Runtime for its standard text and image embedding paths;
- downloads supported models through Hugging Face when the convenience constructors are used;
- defaults to ONNX, native runtime download, native TLS, image-model support, Hugging Face access, and the Oniguruma tokenizer backend;
- supports user-defined local ONNX models and explicit execution providers; and
- exposes a Qwen3-VL embedding wrapper for text or image vectors, not image-to-text generation.

Primary references: [FastEmbed crate](https://docs.rs/fastembed/7.8.2/fastembed/), [image embedding API](https://docs.rs/fastembed/7.8.2/fastembed/struct.ImageEmbedding.html), [Qwen3-VL embedding API](https://docs.rs/fastembed/7.8.2/fastembed/struct.Qwen3VLEmbedding.html), and [published crate features](https://crates.io/api/v1/crates/fastembed/7.8.2).

## Image-similarity strategy

### Stage 1 — Exact identity

Compute a cryptographic digest over bounded source bytes. Identical digests form an exact-duplicate evidence channel regardless of filename or RAD association.

This stage requires no FastEmbed model and should always run first, but exact identity is only one filter within the broader similarity result.

Evidence returned for each member:

- normalized relative path;
- byte size;
- SHA-256 digest;
- decoded format and dimensions;
- referencing RAD identifiers; and
- first-seen ordering for deterministic reports.

### Stage 2 — Perceptual identity

Before adding a native ML dependency, qualify a small perceptual-hash implementation against the labeled corpus. This stage should detect:

- lossless format conversions;
- recompression;
- modest resizing; and
- metadata-only changes.

This stage is the FastEmbed comparison baseline for duplicate-like cases. It does not replace semantic image similarity; FastEmbed is justified when it finds useful related-image candidates or improves duplicate-like recall enough to cover model/runtime cost.

### Stage 3 — Embedding-assisted similarity

Use one pinned image embedding model to rank image neighbors and then group or cluster them for review. Candidate cases include:

- the same facility, instrument, event, organization, or project shown from another angle;
- related plots from one experiment with changed parameters or labels;
- successive diagrams or slides that belong to one visual narrative;
- maps covering the same region with a changed layer or period;
- photographs of the same subject with different composition;
- cropped or lightly edited logos and banners;
- slides with changed surrounding whitespace;
- diagrams with color or typography changes; and
- reused project imagery with a different title overlay or resolution.

Keep the first implementation read-only and corpus-local. Return a stable candidate group, ranked neighbors, pairwise or representative score, model identity, threshold version, and paths to the compared images. A human or deterministic consumer must distinguish `duplicate`, `near-duplicate`, `related`, and `unrelated` before any downstream action.

### Clustering for review

Embedding a folder of accepted RAD media can support operator review queues:

- group related posters, plots, maps, equipment photos, and project events;
- identify outliers before report assembly;
- assist selection of representative images;
- surface unexpected reuse before report assembly; and
- expose groups without assigning a caption or changing references.

This is best treated as an offline indexing operation with no model output written into RAD data.

## Supported duplicate classes

The qualification corpus must label each pair with one of these stable classes, ordered from identity to broader similarity:

- `identical` — same decoded pixels and dimensions, regardless of bytes;
- `reencoded` — visually equivalent output after compression or format conversion;
- `resized` — same content at another resolution;
- `cropped` — one image is a substantial crop of another;
- `edited` — overlays, color, annotations, margins, or layout changed;
- `related` — same subject, plot, event, or project but not a duplicate; and
- `unrelated` — no supported duplicate relationship.

The model result is a ranked `candidate` with a similarity score. The class labels are review labels, not model facts written to RAD data.

## Acceptance metrics

Use a fixed, versioned, licensed corpus split into calibration and held-out pairs. Record:

- useful related-image recall and precision across the labeled similarity classes;
- ranking quality for the first one, three, and ten returned neighbors;
- exact duplicate recall at 100% for identical and reencoded pairs;
- near-duplicate recall at a selected operating point;
- precision for the accepted near-duplicate threshold;
- false positives by image type: photo, plot, diagram, slide, map, screenshot, and logo;
- cold and warm indexing time;
- peak RSS and model/cache bytes;
- image decode and failure rates;
- deterministic group membership across repeated runs; and
- the incremental recall and ranking-quality improvement FastEmbed adds over exact digest plus perceptual hash.

Do not select a threshold from the held-out split. Similarity ranking may need a review-oriented neighborhood size rather than a single binary cutoff. Publish the false-positive cost because useful candidate recall is more important than pretending a score establishes duplicate identity.

## Secondary uses

Duplicate detection remains a first-class filter derived from similarity, while these remain secondary:

- retrieving approved caption or alternative-text candidates from a controlled corpus;
- clustering media for operator review;
- paired text/image search over a named media index;
- semantic search over normalized RAD text; and
- reranking candidate sets produced by deterministic providers.

Each needs its own labeled corpus and user outcome. None should cause the duplicate index to mutate canonical metadata.

## Unpromising or premature uses

### Treating similarity as duplicate identity

A close embedding means only that the vectors are near under one model and metric. It does not prove identical content, common authorship, interchangeable use, or equal scientific meaning.

### Replacing hashes without a measured benefit

FastEmbed is not a replacement for exact byte identity or a small perceptual fingerprint. Keep those fast, deterministic evidence channels for exact/near duplicate reporting even when semantic similarity is adopted.

### Open-ended caption generation

FastEmbed vectors do not decode into sentences. Do not claim that its CLIP/Qwen3-VL embedding APIs caption images.

### Accessibility judgment

Similarity to a caption corpus cannot establish that alternative text communicates the function, context, uncertainty, or relevant scientific finding. FastEmbed output may assist retrieval, but a human or a qualified generative caption adapter remains responsible for acceptance.

### Portable browser inference

FastEmbed's ONNX/native runtime and model assets do not belong in `acorn-wasm`. A future browser feature should query precomputed indexes or an explicitly authenticated service.

### Automatic deletion or RAD mutation

A nearest-neighbor result is not permission to delete a file, change a `contentUrl`, or select one image as canonical. The initial feature produces a report and review groups only.

## Dependency design if a use is promoted

- Add `fastembed` behind an independent native feature, with default features disabled.
- Enable only the narrow model path and TLS strategy actually required.
- Prefer ACORN-managed verified model files and FastEmbed's user-defined model APIs so first use does not implicitly download into an undocumented working-directory cache.
- Keep FastEmbed types private behind ACORN request/result values.
- Run preprocessing and inference off the async executor; bound concurrency, bytes, dimensions, model memory, batch size, and wall time.
- Keep model identity, revision, license, checksum, tokenizer, preprocessing, and execution provider in the index/provenance record.
- Exclude FastEmbed from `acorn-wasm`, no-default/portable feature checks, and browser bundles.
- Reject animated, animated-WebP, unsupported, corrupt, and oversized images deterministically; record skipped counts rather than resizing the corpus silently.
- Include model dimension, distance metric, normalization, preprocessing revision, threshold version, and hardware/execution provider in the index identity.
- Invalidate or rebuild an index when the digest, model revision, preprocessing, or metric changes.
- Keep the initial index local and disposable; persistence, cross-machine sharing, and service synchronization require a later plan.

## Qualification questions for the next plan

1. Which owned corpus contains labeled related cases as well as exact, reencoded, resized, cropped, edited, and unrelated pairs?
2. What operator outcome defines a useful similarity result: related-project retrieval, representative selection, cluster review, or duplicate review?
3. Which pinned FastEmbed image model improves held-out neighbor ranking, by how much, and at what runtime cost?
4. Are the same project images allowed to be decoded locally, or must image bytes stay inside a named restricted environment?
5. Should exact, perceptual, and embedding candidates share one report or appear as separately labeled evidence levels?
6. Which report consumer sees the result: `check`, `gather`, `report`, a dedicated command, or a native review surface?
7. Which distance/threshold combination produces deterministic, reproducible groups?
8. Is an embedding cache stored per source digest, per workspace, or only for the current scan?
9. Does a perceptual hash still cover the exact/near-duplicate evidence needed by the similarity report?

## Recommendation

Make visual similarity discovery the FastEmbed adoption case, with duplicate detection as a derived evidence level:

1. Establish the operator's similarity outcome and build a licensed, labeled corpus covering related images and duplicate variants.
2. Establish exact digest and perceptual-hash baselines as separate evidence channels.
3. Measure one pinned FastEmbed image model for held-out neighbor ranking and cluster usefulness.
4. Add FastEmbed only if its incremental recall justifies the ONNX runtime, model cache, memory, and platform burden.
5. Ship a deterministic read-only similarity report first; duplicate-like candidates may be a labeled subset, but no result auto-deletes, auto-selects, auto-rewrites references, generates captions, or mutates RADs.

If deterministic baselines satisfy the selected similarity and duplicate-review thresholds, do not add FastEmbed. Open-ended caption generation remains an independent provider problem and must not influence the image-similarity decision.
