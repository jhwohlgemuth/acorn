---
type: Plan
title: Resolve workspace dependency audit findings
description: Remediate the RustSec findings in the workspace lockfile in bounded upgrade groups, then restore the dependency audit gate.
created: "2026-11-11"
updated: "2026-12-17"
difficulty: high
impact: high
package: [acorn-lib, acorn-core, acorn-cli, acorn-host, acorn-schema, acorn-store, acorn-daemon]
tags: [security, dependencies, audit]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Restore a passing `make audit` for the workspace. Own dependency and lockfile remediation separately from completed feature plans. Preserve supported behavior and feature boundaries while upgrading dependencies.

# Current evidence

Scope: `cargo audit --json` (0.23.0, advisory database `6ec1da01`, 2026-12-16) on branch `claude/project-thread-g7rzdq` (PR 5), plus `cargo tree -i` for the remaining packages. AUD-01, 02, 04, 05, 07, 08 and 09 and the DuckDB part of AUD-10 are done on that branch and pruned here.

- **Resolved by upgrades:** the 35 semver-compatible entries (lockfile updates), workspace `zip` 9.9.0 in `acorn-lib` and `xtask`, `anydoc` 0.2.5 (no `calamine`), `rusqlite` 0.41.1 (`libsqlite3-sys` 0.39.1), `rmcp` 3.15.0, `pdf-inspector` 1.27.2 with `lopdf` =0.45.0, and `duckdb` ~1.20001.0 (no `zip` 6 build dependency).
- **Hold:** `rustls` stays at 0.23.47 because 0.23.48 deprecates `rustls::crypto::ring::default_provider`, which `crates/acorn-server/src/runtime/mod.rs` calls. 0.23.47 already clears the four `rustls` entries. Lift the hold once `acorn-server` uses a post-quantum-capable provider.
- **Owner exception (2026-12-17):** the eight `zip` 8 IDs reached only through `chromiumoxide_fetcher` 0.9.1 (`RUSTSEC-2026-0367`, `0368`, `0369`, `0429`, `0545`, `0546`, `0547`, `0548`) are ignored in `make audit` with a comment. The fetcher unpacks the pinned Chrome for Testing archive and is reached only for PDF rendering without `--chrome-path`/`CHROME_PATH` and by `acorn download chromium`.
- **Remaining unignored:** `crypto-bigint` 0.5.5 and `curve25519-dalek` 4.1.3. `lychee-lib` 0.24 pins `octocrab` ^0.49, which uses `jsonwebtoken` 10 on `ed25519-dalek` 2 and `elliptic-curve` 0.13. `openidconnect` 4.1 alone cannot clear them.
- **PDF identifier change (accepted 2026-12-17):** the new `anydoc` extractor renders tables as Markdown rows, so bare ORCIDs inside `|...|` cells are no longer discovered (DOIs still are). Follow-up belongs to the gather identifier owner.
- **Stale ignores:** 16 of the 19 pre-existing Makefile ignores match nothing (AUD-03).

# Boundaries and ownership

- The workspace dependency owner holds the Workspace graph integration lock for every `Cargo.lock` and manifest change below. Gather released that lock on 2026-12-13. Preserve the optional parser graph during updates.
- Phases that edit `Makefile` also coordinate on the CI/build lock. Phases that touch MCP client code coordinate with the Ask capability routing lock.
- Group compatible updates separately from API migrations. Keep advisory ignores limited to documented, reviewed exceptions. Do not add an ignore solely to make the gate pass.
- Rerun `cargo audit` after each phase. Advisories published after 2026-12-11 may add work; record them, don't silently absorb them into an active phase.

# Acceptance criteria

1. Each current unignored finding has a recorded dependency path, affected feature or target, disposition, and owner. (Recorded above on 2026-12-13.)
2. Dependency changes preserve relevant CLI, library, portable/WASM, MCP, and archive behavior through focused checks.
3. A refreshed `make audit` passes, or every remaining exception has an explicit repository-level decision and rationale in the audit policy.
4. The final workspace test and lint gates pass after the dependency graph settles.

# Execution phases

## AUD-03 — Prune stale audit ignores

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: claim the CI/build lock
- Exact write set: `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: CI/build
- Outcome: Remove the 16 ignores that match nothing. Keep `RUSTSEC-2023-0071`, `RUSTSEC-2024-0388` and `RUSTSEC-2025-0141` with a one-line rationale each beside the ignore list.
- Focused validation: refreshed `cargo audit` with the new ignore list reports the same unignored set as before the edit; `make help` still parses.
- Handoff: Record the remaining ignores and their rationales.

## AUD-06 — Recheck `chromiumoxide` for `zip` 9

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: an upstream `chromiumoxide`/`chromiumoxide_fetcher` release whose fetcher uses `zip` ≥ 9.0.5 (0.9.1 offers only `zip` ^8 or ^0.6); recheck at each audit pass
- Exact write set: `crates/acorn-cli/Cargo.toml`, `crates/acorn-lib/Cargo.toml`, `Cargo.lock`, `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Switch the `chromiumoxide` feature in both manifests to the `zip` 9 fetcher and remove the eight `zip` 8 ignores from `make audit`.
- Focused validation: PDF rendering tests for the `pdf` feature; `cargo tree -i zip@8` is empty; refreshed `cargo audit` shows none of the eight IDs.
- Handoff: Record the new version and the removed ignores.

## AUD-10 — Clear or except the authentication crypto findings

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: an upstream `lychee-lib` release on an `octocrab` that leaves `jsonwebtoken` 10, or an owner decision to record exceptions
- Exact write set: `Cargo.toml`, `crates/acorn-host/Cargo.toml`, `crates/acorn-lib/Cargo.toml`, `Cargo.lock`, `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Upgrade `lychee-lib` (and `openidconnect` 4.1 if still needed) so `crypto-bigint` and `curve25519-dalek` leave the lockfile. Otherwise write a reviewed exception for each ID: which builds select the AVX-512 backend, and where the timing-sensitive code runs.
- Focused validation: OAuth/OIDC and JWT tests in `acorn-host`; `lychee` link-check tests; refreshed `cargo audit`.
- Handoff: Record upgrades or exceptions.

## AUD-11 — Restore the audit gate

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AUD-03 and AUD-10; AUD-06 may stay a documented exception
- Exact write set: `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: CI/build
- Outcome: Run a refreshed `make audit` (including `cargo +nightly udeps`) and record a pass. Any new advisories become their own phases.
- Focused validation: `make audit`, `make lint`, `make test`, `make check-wasm`.
- Handoff: Retire this plan if the gate passes with only documented exceptions.
