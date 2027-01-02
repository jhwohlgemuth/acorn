---
type: Plan
title: "Accept the Research Activity Index and multiple buckets"
description: "Accept the initial Research Activity Index capability and multiple-bucket index behavior in the browser workspace."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: medium
impact: high
package: [acorn-web, acorn-wasm]
tags: [feature, browser, portfolio, acceptance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the initial Research Activity Index capability and multiple-bucket index behavior in the browser workspace. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

# Execution phases

## RIX-01 — Accept the initial Research Activity Index capability

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete; current bounded media, workspace, provider and catalog contracts; authorized hosted session for private-provider acceptance
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/tests/browser/workspace-storage.spec.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/research-index/index.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: loaded Research Activity Index state and Portfolio route; claim when the user-deferred hosted recheck resumes
- Outcome: Accept the initial token-backed Research Activity Index end to end: load a private GitLab or GitHub bucket with associated images, automatically restore the bounded workspace until **Delete all data**, project only validated RAD, search and count results, switch alphabetical/relevance sort and project List/Cards while matching activities remain tabular, navigate project/activity details and source links, and preserve correct behavior through replacement, deletion, empty, single-record, mixed-record, narrow-screen, and 500-file sessions.
- Focused validation: Use fictional public and private-provider fixtures plus restored-workspace fixtures; compare projection/catalog/detail counts, exercise search/sort/layout/navigation, image and placeholder controls, verify token redaction, and record maximum-session timing in Chromium with unavailable cross-engine rows named rather than inferred. Recheck the hosted private-provider path after publishing the new media build without retaining private records in the repository. BWA-05 owns keyboard and semantic-equivalence acceptance.
- Handoff: Remove RIX-01 after preserving the accepted initial index contract and dated evidence in tests/README; preserve the implemented multi-bucket consumer contract. RIX-02 retains combined-source acceptance.

## RIX-02 — Accept multiple-bucket index behavior

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete; verified multi-bucket controls and RIX-01 acceptance available; exclusive browser acceptance owner
- Exact write set: `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/tests/browser/workspace-storage.spec.mjs`, `crates/acorn-web/README.md`, `.wiki/features/acorn-browser-workspace/research-index/index.md`
- Primary integration lock: multi-bucket browser acceptance matrix
- Outcome: Accept combined GitHub/GitLab buckets across loading, validation, Portfolio, persistence, and source links without silent replacement, provenance loss, credential leakage, or aggregate-limit bypass. Record unsupported browser or hosted-provider rows explicitly; any product defect outside this write set opens a bounded repair phase.
- Focused validation: Chromium flows for two public buckets, mixed public/private hosts, duplicate paths and slugs, refresh, per-bucket removal, reload, cancellation/error/limit rollback, 390px layout, source links, token redaction, and a 500-file aggregate. Recheck the hosted private-provider path if loader or credential behavior changed; run focused Rust/JavaScript tests and compare saved-workspace behavior after reload and **Delete all data**. BWA-05 owns keyboard-control acceptance.
- Handoff: Record dated evidence and limits in the README, remove RIX-02 and feed BWA-03 final acceptance; DRN-01 implementation does not wait for this phase.
