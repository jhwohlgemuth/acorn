---
type: Plan
title: "Accept desktop local checks, edits, exports and report publication"
description: "Accept the implemented local diagnostics, reviewed local mutation, PDF/PowerPoint/native exports and reviewed report publication against the worksheets."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: medium
impact: high
package: [acorn-desktop, acorn-web, acorn-host, acorn-cli, acorn-analysis]
tags: [feature, desktop, export, diagnostics, acceptance, os:macos, os:linux]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the implemented local diagnostics, reviewed local mutation, PDF/PowerPoint/native exports and reviewed report publication against the worksheets. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

# Execution phases

## DLW-01 — Review local creation and mutation workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DLW-04 local-check and DSH-02 selected-file contracts; their acceptance is deferred; exclusive native mutation UI owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: reviewed local write contract
- Outcome: Accept the implemented local creation, formatting, link/SWHID, reviewed fixes and enrichment against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Per-command fixture results, denied/stale/changed source, cancel, selected-root confinement, preview versus applied bytes, rollback on failure, and no arbitrary path or command invocation.
- Handoff: Record row-level local parity, remove DLW-01, and continue DRI-01 independently of pending mutation acceptance. Needle-backed fix generation remains indefinitely deferred; non-Needle preview/apply flows remain in scope.

## DLW-02 — Export PDF from a selected desktop source

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04/DSH-02 artifact and save contracts; acceptance/testing deferred to the final stage
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: typed native export IPC
- Outcome: Accept the implemented JSON/YAML and selected-folder PDF preparation, authored media, preview and native Save against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fixture PDF and report output, cancel/failure/oversize cases, missing Chromium state, selected-source freshness, wrong-window invoke denial, and browser route regression.
- Handoff: Record renderer and artifact evidence, remove DLW-02, and make DLW-03 ready.

## DLW-03 — Export PowerPoint and remaining native formats

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DLW-02 artifact boundary; acceptance/testing deferred to the final stage
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: native export format contract
- Outcome: Accept the implemented PPTX, directory/BagIt, linked-data and combined-report exports against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: One golden artifact per format family, PPTX structure/openability, malformed source, cancellation, destination collision, size bounds and source/CLI equivalence; matrix records any host-only prerequisite.
- Handoff: Record the supported format/renderer matrix and remove DLW-03.

## DLW-04 — Expose local checks and diagnostics

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04 companion boundary; finish missing diagnostic surfaces now, defer broader fixture and acceptance work
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: local diagnostic command contract
- Outcome: Accept the implemented all supported check categories, directory/repository and committed-history diagnostics, and reviewed repairs against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Loaded snapshot evidence: offline diagnostics now accept the exact loaded workspace or one source-qualified repository bucket, preserving sibling files, loaded revision, limits and source/options freshness. Three frontend selection fixtures, native authority/refusal coverage and an actual CLI schema-failure fixture pass. Reports redact both absolute staging paths and CLI-relative temporary basenames. This snapshot covers loaded files. A separate native-selected repository flow now pins revisions, reads committed blobs without checkout/fetch, reports deletions and checks the bounded snapshot offline; working files remain unchanged.
- Active contract: diagnostic UX, directory and pinned-repository operations are implemented; defer category/network/prerequisite fixture expansion to the final stage. Preserve opt-in `check --output json-report` with versioned category execution metadata; preserve the existing `--output json` shape and execution behavior. The desktop pinned companion selects the richer report.
- Focused validation: CLI-equivalent fixture findings and category statuses for every category on supported standards, including a local HTTP link fixture, offline/disabled website checks, actual skip nonexecution, absent Vale or other prerequisite, wrong source, timeout, oversized output, cancellation and forged-command rejection.
- Handoff: Record diagnostic parity rows, remove DLW-04, and record final diagnostic acceptance; DLW-01 implementation does not wait for the broader fixture matrix.

## DLW-05 — Publish reviewed native reports

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04/DLW-03/DSH-05 companion, export and credential contracts; local preview can proceed before a configured/authorized GitLab publication target
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: report artifact and publication authority
- Outcome: Accept the implemented reviewed report preparation and immutable GitLab publication against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fixture report equivalence, missing or wrong-host token, changed source/commit, package collision, retry, upload failure, cancellation, redaction and proof that preview produces no remote write.
- Handoff: Record artifact and target evidence, then remove DLW-05.
