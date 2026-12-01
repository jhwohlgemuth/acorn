---
okf_version: "0.1"
type: Plan
title: Model acquisition and metadata hardening
description: Make Hugging Face and OCI model acquisition identity-safe, standards-aware, metadata-preserving, and independently verifiable.
created: "2026-10-03"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-cli]
tags: [feature, model, huggingface, oci, modelkit, modelpack, gguf, download, provenance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-lib/src/io/api/huggingface.rs`, `io/model/ and io/oci.rs`, `download/import tests`, `tests/fixtures/model/modctl/manifest.json and README.md`; overlapping history through `b8579271` and the existing uncommitted tree. RepositoryIdentifier is implemented, but broad Options and public resolved file sets remain. The modctl manifest contains producer provenance with no accepted artifacts. MOD-03 onward remains; API consumer ownership must be claimed per slice, not held indefinitely by ABW. Windows evidence remains deferred. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Provide one trustworthy model-acquisition boundary across Hugging Face and OCI:

- requests are valid before network or filesystem effects;
- the resolved repository or manifest remains the sole identity authority during download;
- ModelKit, ModelPack, annotated artifacts, and runnable images are distinguished by their OCI contracts;
- dry-run and completed output preserve trustworthy model limits; and
- selected GGUF material is verified, safely published, and reproducible.

The workflow remains a GGUF consumer. Supporting ModelPack packaging does not imply inference support for every weight format.

# Current evidence

- November 28 independent work: MOD-01/02 accepted: additive `RepositoryIdentifier` and path/case/length tests pass with 26 library and 18 CLI/TUI focused tests; existing `Options` and callers remain unchanged. MOD-09 producer preparation is recorded in `tests/fixtures/model/modctl/README.md` and `manifest.json`; no artifact acceptance is claimed.
- November 28 MOD-01 execution: caller inspection also found `crates/acorn-cli/src/commands/import/model.rs`, `crates/acorn-lib/src/io/model/metadata.rs`, and `crates/acorn-lib/src/io/mcp/tools/native/import.rs`, plus download/import fixture constructors. MOD-05 includes these consumers before removing `Options` or public file-set construction. Claim shared consumer and manifest ownership for the API-breaking slice; the completed ABW implementation does not retain an indefinite lock.

- ModelPack config decoding, descriptor size and SHA-256 verification, the five-role/four-encoding media matrix, bounded TAR/Zstandard extraction, collision handling, and normalized reporting are implemented.
- Native ModelKit handling uses the public `acorn-schema::modelkit` contract. Fake-registry tests cover ModelKit, raw and archived ModelPack, annotated OCI, index resolution, and corrupt config bytes.
- Independent `modctl` fixtures, the Distribution/Harbor Linux and Windows matrix, stable diagnostic categories, and release/listing evidence remain open.
- Hugging Face still exposes one broad `Options` type with optional identity and output fields. Resolved file sets can be constructed publicly, and download options can repeat identity already held by the resolved set.
- The bounded GGUF reader retains architecture-specific context metadata, accepts 32- and 64-bit values, and reconciles matching primary shards while ignoring auxiliary and adapter GGUFs. CLI planning preserves persisted context/input/output limits, enriches the selected Hugging Face repository, rechecks materialized GGUFs, and persists reconciled limits without a migration.

# Project code boundaries

- **Update:** `crates/acorn-lib/src/io/api/huggingface.rs`, `io/{oci,archive}.rs`, `io/model/gguf/`, `io/database/schema.rs`, OCI constants, `crates/acorn-schema/src/oci.rs`, the CLI model download/import planners, focused tests, download documentation, and generated help only if syntax changes.
- **Create:** validated Hugging Face request values, GGUF metadata fixtures, producer-derived ModelKit/ModelPack fixtures, and disposable Distribution/Harbor interoperability scripts or tests.
- **Delete:** the legacy Hugging Face `Options` execution path and public construction/mutation of resolved file sets after all consumers migrate. Do not remove direct Hugging Face, generic annotated-OCI, or ModelKit compatibility paths.

# Dependencies

Use the landed safe archive, atomic publication, GGUF, ModelKit, and registry materialization boundaries. Shared endpoint/authentication helpers come from the API contract plan, but model acquisition owns repository identity, package discrimination, layer planning, and model metadata. Changes to `io/model/gguf/`, database schema code, the model planner, manifests, or CI/build files require their integration locks.

MOD-11 is blocked on [GitLab shell runner readiness](../testing/gitlab-shell-runner-readiness.md) GSR-02. The last retained runner-55645 acceptance job failed; no current successful tagged-job evidence is recorded, and Windows is owner-deferred. Linux registry validation may proceed independently.

# Decisions

## Validated Hugging Face requests

- Introduce a path-safe `RepositoryIdentifier` with exactly one owner/name separator and strict component rules.
- Split inputs into `RepositoryRequest`, `SelectionContext`, and `DownloadOptions`. Required values are non-optional after construction.
- Make `HuggingFaceRepositoryFiles` opaque and identity-bearing. Filtering and shard selection return new values that retain the original identity and revision.
- Download URLs and results use only the identity stored in the resolved file set. Invalid identifiers fail before requests or directory creation.
- Treat this as an explicit breaking `acorn-lib` boundary; remove the old public surface rather than maintaining an invalid-state compatibility adapter.

## Model context metadata

Use one normalized `ModelDetails.limit` field with this precedence:

1. exact selected local GGUF metadata;
2. selected Hugging Face `gguf.context_length`; and
3. persisted models.dev context/input/output limits.

Extend the existing bounded GGUF reader to capture `general.architecture` and `{architecture}.context_length`; do not add another parser. Split primary shards must agree. Exact context replaces lower-priority context while preserving only internally consistent input/output limits. Provider serving limits and runtime allocation are different concepts and are not persisted as artifact context.

## OCI interoperability

- Keep ModelKit and ModelPack as distinct detected formats and normalize them only after format-specific validation.
- ModelPack planning recognizes every current role and raw/TAR/gzip/Zstandard encoding. The default workflow selects GGUF weights and required weight configuration, and reports other roles as ignored.
- Raw and archived paths pass through safe relative-path, expansion, digest, collision, and atomic-publication policy. Identical content may deduplicate; conflicting content at one path fails.
- Dry-run does not transfer weight blobs merely to discover archive contents and states when inventory is deferred.
- ORAS remains the transport until measured failures justify a separate client plan.

# Implementation sequence

1. Replace Hugging Face `Options` with validated operation-specific requests and migrate every public caller.
2. **Completed:** Preserve database limits, add the typed Hugging Face GGUF response, and reconcile exact local GGUF metadata through a pure merge function.
3. Finish ModelPack annotation reconciliation, split/projector behavior, and stable redacted diagnostic categories.
4. Add pinned independent-producer fixtures and run the Distribution/Harbor Linux and Windows interoperability matrix.
5. Update the support matrix and collect release/listing evidence without treating external listing acceptance as an ACORN gate.

# Validation

- Compile-fail and runtime tests reject missing, malformed, traversal-shaped, and mismatched repository inputs before side effects.
- Provider tests cover direct and fallback selection, at most one selected-repository metadata request, offline behavior, and identity-preserving transforms.
- GGUF tests cover metadata order, 32/64-bit values, missing values, auxiliary files, matching and conflicting split shards, and exact-over-catalog precedence.
- OCI fixtures cover format discrimination, all ModelPack role/encoding pairs, descriptor corruption, indexes, split GGUF, projectors, collisions, unsafe archives, cancellation, and truthful dry-run output.
- Compare equivalent artifacts produced by pinned KitOps and an independent ModelPack producer; exercise public/authenticated Distribution and Harbor registries on Linux and Windows.
- Run focused tests, default/no-default/TUI combinations, WASM checks, rustdoc, lint, the full suite, book, and dependency audit.

# Acceptance criteria

- Repository resolution requires a valid owner/name identity, and rejected input causes no network or filesystem effect.
- Resolved Hugging Face files are opaque identity authorities; download options cannot override repository or revision.
- Database, selected-repository, and exact-artifact context limits follow the documented precedence and survive offline reuse without a migration.
- ModelKit, ModelPack, annotated model artifacts, runnable images, malformed packages, and unsupported artifacts have distinct deterministic outcomes.
- Supported ModelKit and independently produced ModelPack fixtures with equivalent GGUF content normalize to equivalent selected inventories.
- Every selected blob, archive entry, destination, and collision is bounded and verified before atomic publication.
- Dry-run transfers no weights and reports resolved identity, format, selected/ignored roles, transfer size, and inventory confidence.
- Distribution and Harbor validation passes on Linux and Windows for tag/digest and public/authenticated cases.
- Existing selection, quantization, checksum, fallback, offline, OCI, and TUI behavior remains compatible except for the declared request-API break.

# Execution phases

## MOD-03 — Split operation-specific requests

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: characterization and identifier accepted; confirm shared caller ownership with active ABW before the API migration
- Exact write set: `crates/acorn-lib/src/io/api/huggingface.rs`, `crates/acorn-lib/src/io/api/tests/mod.rs`
- Primary integration lock: model acquisition API
- Outcome: Replace broad options with required `RepositoryRequest`, `SelectionContext`, and `DownloadOptions` values.
- Focused validation: Test construction, serde where applicable, defaults, and invalid combinations.
- Handoff: Remove MOD-03 and freeze the breaking request surface.

## MOD-04 — Make resolved file sets identity-bearing

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-03
- Exact write set: `crates/acorn-lib/src/io/api/huggingface.rs`, `crates/acorn-lib/src/io/api/tests/mod.rs`
- Primary integration lock: model acquisition API
- Outcome: Make file sets opaque and preserve repository/revision through filtering and shard selection.
- Focused validation: Test identity retention, shard selection, filtering, and URL generation.
- Handoff: Remove MOD-04 and expose only identity-safe accessors.

## MOD-05 — Migrate all Hugging Face callers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-04
- Exact write set: `crates/acorn-cli/src/commands/download/model/mod.rs`, `crates/acorn-cli/src/commands/download/model/plan/mod.rs`, `crates/acorn-tui/src/screens/gguf_picker.rs`, `crates/acorn-cli/src/commands/download/model/plan/tests.rs`, `crates/acorn-tui/src/screens/gguf_picker/tests.rs`, `crates/acorn-cli/src/commands/import/model.rs`, `crates/acorn-cli/src/commands/import/tests/mod.rs`, `crates/acorn-cli/src/commands/download/tests/mod.rs`, `crates/acorn-lib/src/io/model/metadata.rs`, `crates/acorn-lib/src/io/mcp/tools/native/import.rs`
- Primary integration lock: model acquisition integration
- Outcome: Remove repeated identity inputs and compile every public caller against the new boundary.
- Focused validation: Run library, CLI, TUI, offline, dry-run, and compatibility tests.
- Handoff: Remove MOD-05 and record the declared source-breaking change.

## MOD-06 — Reconcile ModelPack annotations

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-05
- Exact write set: `crates/acorn-cli/src/commands/download/model/plan/mod.rs`, `crates/acorn-cli/src/commands/download/model/plan/tests.rs`, `tests/fixtures/oci/modelpack-config.json`
- Primary integration lock: model artifact planning
- Outcome: Reconcile standard annotations with validated descriptors and stable provenance.
- Focused validation: Test missing, matching, conflicting, unknown, and redacted annotations.
- Handoff: Remove MOD-06 and freeze annotation precedence.

## MOD-07 — Complete split and projector behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-06
- Exact write set: `crates/acorn-cli/src/commands/download/model/plan/mod.rs`, `crates/acorn-cli/src/commands/download/model/plan/tests.rs`, `tests/fixtures/oci/manifest-modelpack.json`
- Primary integration lock: model artifact planning
- Outcome: Select primary shards, required configuration, and projector assets without unsafe collisions.
- Focused validation: Test raw/archive encodings, split order, missing parts, projectors, and dry-run inventory confidence.
- Handoff: Remove MOD-07 and preserve the selected/ignored role report.

## MOD-08 — Stabilize redacted diagnostic categories

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-07
- Exact write set: `crates/acorn-lib/src/io/model/mod.rs`, `crates/acorn-cli/src/commands/download/model/plan/tests.rs`
- Primary integration lock: model acquisition API
- Outcome: Give callers stable categories without exposing credentials, repository contents, or registry responses.
- Focused validation: Test malformed, unsupported, collision, checksum, auth, transport, and oversize failures.
- Handoff: Remove MOD-08 and document category semantics.

## MOD-09 — Add independent producer fixtures

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-07
- Exact write set: `tests/fixtures/model/modctl/README.md`, `tests/fixtures/model/modctl/manifest.json`
- Primary integration lock: model interoperability fixtures
- Outcome: Pin independently produced ModelKit/ModelPack artifacts and expected normalized results.
- Focused validation: Decode, verify, plan, and materialize each fixture offline.
- Handoff: Remove MOD-09 and provide immutable fixtures to both platform matrices.

## MOD-10 — Validate Linux registry interoperability

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-08, MOD-09
- Exact write set: Linux Distribution/Harbor test environment, `docs/src/cli-reference/model-workflows.md`
- Primary integration lock: model registry matrix
- Outcome: Prove tag/digest and public/authenticated flows on Linux.
- Focused validation: Run the frozen ModelKit/raw/archive/annotated/index/corrupt matrix.
- Handoff: Remove MOD-10 and retain dated registry/version evidence.

## MOD-11 — Validate Windows registry interoperability

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: MOD-08, MOD-09, GSR-02. GSR-02 is blocked: runner 55645 cannot finish a tagged job.
- Exact write set: Windows Distribution/Harbor test environment, `docs/src/cli-reference/model-workflows.md`
- Primary integration lock: model registry matrix
- Outcome: Prove the same tag/digest and public/authenticated flows on Windows.
- Focused validation: Run the frozen interoperability matrix and path/collision cases.
- Handoff: Remove MOD-11 and retain dated registry/version evidence.

## MOD-12 — Publish support evidence and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: MOD-10, MOD-11
- Exact write set: `docs/src/cli-reference/model-workflows.md`, `.wiki/index.md`, `.wiki/features/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `.wiki/features/model-acquisition-hardening.md`
- Primary integration lock: model documentation
- Outcome: Publish the supported matrix and release evidence, run full gates, and remove the plan.
- Focused validation: Run focused suites, portability, `make lint`, `make test`, `make doc`, and wiki validation.
- Handoff: Delete this plan and every index, network, and lane entry.
