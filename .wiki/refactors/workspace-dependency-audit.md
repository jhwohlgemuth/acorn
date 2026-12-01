---
type: Plan
title: Resolve workspace dependency audit findings
description: Triage and remediate the unignored RustSec findings in the workspace lockfile, then restore the dependency audit gate.
created: "2026-11-11"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-lib, acorn-schema, acorn-server]
tags: [security, dependencies, audit]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `Cargo.lock`, `root/library/schema manifests`, `Makefile audit policy`, `cached cargo audit JSON from this review`; overlapping history through `b8579271` and the existing uncommitted tree. The fresh cached lockfile scan reports 53 vulnerability entries across 22 package names, including the one existing RUSTSEC-2023-0071 exception: 52 unignored entries under that policy. Database freshness is unknown (no last-updated/commit metadata), and no network refresh or reachability assessment was performed. AUD-01 must refresh and triage; the old count of 38 is obsolete. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Restore a passing `make audit` for the workspace. Own dependency and lockfile remediation separately from completed feature plans. Preserve supported behavior and feature boundaries while upgrading dependencies.

# Current evidence

On 2026-11-30, `cargo audit --no-fetch --json` against the current `Cargo.lock` reported 53 vulnerability entries across 22 package names. The existing Makefile exception `RUSTSEC-2023-0071` accounts for one entry, leaving **52 unignored entries**. The command exited 1 as expected for findings. The cached database reports 1,566 advisories but no last-updated or commit metadata; freshness is unknown and no network refresh was performed.

Affected package names: `ammonia`, `calamine`, `cookie`, `crossbeam-epoch`, `crypto-bigint`, `libsqlite3-sys`, `libz-sys`, `lopdf`, `pulldown-cmark`, `quinn-proto`, `quinn-udp`, `rmcp`, `rsa`, `rustls`, `rustls-webpki`, `url`, `webpki-root-certs`, `webpki-roots`, `zip`, `zstd`, `zstd-safe`, `zstd-sys`. These are lockfile entries, not an assessment of reachable vulnerable APIs for a selected feature/target. AUD-01 must refresh advisories, map dependency/feature paths and review fixes before changing manifests or exceptions. This is not a passing `make audit`; dependency-usage analysis was not rerun.

# Boundaries and ownership

- The workspace dependency owner holds the Workspace graph integration lock for manifest and `Cargo.lock` changes. Coordinate with active plans before claiming it.
- Group compatible updates separately from API migrations. Determine direct and transitive parents, enabled feature paths, affected APIs, and available fixes before editing manifests.
- Keep advisory ignores limited to documented, reviewed exceptions. Do not add an ignore solely to make the gate pass.
- The completed ACRE RON contract and its tests are regression boundaries, not a prerequisite for this plan.

# Acceptance criteria

1. Each current unignored finding has a recorded dependency path, affected feature or target, disposition, and owner.
2. Dependency changes preserve relevant CLI, library, portable/WASM, MCP, and archive behavior through focused checks.
3. A refreshed `make audit` passes, or every remaining exception has an explicit repository-level decision and rationale in the audit policy.
4. The final workspace test and lint gates pass after the dependency graph settles.

# Execution phases

## AUD-01 — Triage the advisory set and assign upgrade groups

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Refresh advisories, map each finding to its parent dependency and enabled paths, distinguish compatible updates from API migrations, and record exact write sets and owners for bounded remediation phases.
- Focused validation: Run a refreshed `cargo audit` report, `cargo tree -i` for affected crates, and validate the wiki.
- Handoff: Replace this phase with bounded upgrade phases using the verified paths and owners.
