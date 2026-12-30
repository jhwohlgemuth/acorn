---
type: Plan
title: "Isolate GitLab CI test and reporting runners"
description: "Route Rust, fuzz, and scheduled artifact-creation jobs to dedicated runners with isolated configuration, credentials, and build storage."
created: "2026-08-18"
updated: "2026-12-29"
difficulty: medium
impact: high
package: [workspace]
tags: [ci, gitlab, runners, reliability, isolation, reporting]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Test serialization removed — 2026-12-29

At the owner's request, the shared `tests` resource group was removed before the pools exist. It dated from a stale `index.lock` in a checkout path that jobs shared; `GIT_CLONE_PATH` has included `CI_JOB_ID` since `38b326e83`, so concurrent jobs use different checkouts and target directories. The stale-lock cleanup stays. Test jobs start without waiting for earlier stages, short jobs use the `linux` tag shared by all four Linux runners, desktop tests moved to `amd64`, and `test-host` was split from `test`. A local resolution of the job graph passed; no GitLab pipeline has run with the change, so RUN-03 still owns the proof.

# Currency review — 2026-12-01

Scope: `.gitlab-ci.yml`, `.gitlab/ci/`, `runner creation source`, `runner-pool isolation contract`; overlapping history through `b8579271` and the existing uncommitted tree. Jobs keep the existing arm64/amd64 tags; repository files do not prove dedicated runner-manager tokens or isolated build/config volumes. RUN-01 still needs runner administration and capacity. The macOS runner does not establish this separate pool-isolation outcome. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Project code boundaries

- **Update:** `.gitlab-ci.yml`, the external `research-enablement/templates` file `gitlab/powerautomate-report.gitlab-ci.yml` used by the [Vergil automated reporting plan](../features/vergil-gitlab-jsonl-automation/index.md), runner registration/configuration outside the repository, and CI operations documentation.
- **Create:** dedicated runner registrations and isolated build/cache storage for Rust/fuzz jobs, plus a separately tagged scheduled-reporting pool with protected package and callback credentials; no new product code.
- **Delete:** nothing further; do not remove recovery cleanup prematurely.

# Dependencies

The implemented portability job uses the Rust pool once available. The reporting pool follows the reporting contract consumed by the root CI include. The checked-in include still tracks `main`; an immutable pilot include and actual project `22464` publication are owned by Vergil PA-08/BOT-03. Runner-pool acceptance here is project `16689` evidence and does not itself establish a pilot deployment.

# Goal

Run Rust and fuzz tests concurrently where their dependencies allow without letting their Git checkouts, runner configurations, or build storage collide. Run scheduled artifact creation on a separately tagged pool whose protected package-upload and PowerAutomate callback credentials are unavailable to merge-request and ordinary test jobs.

# Current evidence

- GitLab Runner 18.5 encountered a stale `/builds/0/research-enablement/acorn/.git/index.lock` while checking out a test job.
- Runner configuration now records explicit tags and `run_untagged` policy, and the create-runner path sends those values to GitLab. The checked-in ACORN configuration identifies independent `arm64` and `amd64` workers.
- `test`, `coverage`, portability, and fuzz jobs select `arm64`; `test-host` and desktop jobs select `amd64`; documentation, starter, and skill jobs select `linux`, which runners 54379 to 54382 all carry. No resource group limits them, but no pipeline has demonstrated the intended Rust/fuzz concurrency yet.
- The repository sets `GIT_CLONE_PATH` with both `CI_CONCURRENT_ID` and `CI_JOB_ID`, and the affected jobs remove stale checkout locks in `pre_get_sources_script`.
- No locally defined job uses the planned `rust-tests` or `artifact-creation` tag; the externally included reporting template was not fetched in this code review, and repository evidence cannot prove that runner-manager tokens, configuration volumes, or build volumes are isolated.
- GitLab documents that shared build directories with concurrency greater than one can cause multiple jobs to use the same directory, and places responsibility for isolation on runner administrators.[^1]
- GitLab warns that cloned runner authentication tokens let cloned runner managers pick up the same jobs.[^2]

# Recommendation

Create a project-scoped pool for project `16689`:

| Pool | Required tags | Untagged jobs | Per-runner limit |
|---|---|---:|---:|
| Rust tests and fuzz smoke tests | `cpu`, `rust-tests` | disabled | 1 |
| Scheduled artifact creation | `artifact-creation`, `cpu` | disabled | 1 |

Register every worker independently. Do not copy another worker's authentication token or `config.toml`. Give each runner-manager container a unique name, a dedicated `/etc/gitlab-runner` configuration volume, and a dedicated persistent `/builds` volume. Configure the pool-specific build volume in the Docker executor's `volumes` list so its job containers use that storage. Keep `limit = 1` for each worker; scale a pool by adding another independently registered worker with its own configuration and build volumes.

After the pool is online, require an architecture tag plus `rust-tests` on Rust and fuzz jobs. Confirm that no generic runner has the specialized tag. Retain the stale-lock pre-source cleanup as recovery for interrupted checkouts.

Register the reporting worker independently with isolated configuration/build volumes. Protect the `artifact-creation` tag and restrict its package token plus inbound/outbound webhook secrets to protected scheduled default-branch jobs. Do not expose those credentials to merge-request pipelines. Retain report manifests and failed-render diagnostics under the workflow's explicit retention policy.

# Validation

1. Validate the updated `.gitlab-ci.yml` with GitLab CI Lint.
2. Confirm GitLab schedules `test` and `fuzz-smoke` only on runners tagged `rust-tests`.
3. Run both jobs concurrently and verify their logs identify different runner registrations and isolated build storage.
4. Cancel each job during checkout, rerun it, and confirm checkout recovers without an `index.lock` failure.
5. Run consecutive pipelines and confirm Cargo caches remain reusable within the pool.
6. Inspect runner configuration and Docker volumes to confirm workers do not share tokens, configuration volumes, or build volumes.
7. Add one independently registered worker and verify parallel jobs receive distinct build volumes.
8. Confirm merge-request pipelines cannot select `artifact-creation` or read its protected variables.
9. Run one scheduled default-branch report and verify its logs identify the reporting runner, publish only the declared package files, and retain failure diagnostics without leaking credentials.

# Acceptance criteria

1. Generic or untagged runners cannot select either specialized test job.
2. Rust and fuzz jobs can run concurrently without sharing a runner registration or build volume.
3. Interrupted checkouts recover on the next job without manual lock removal.
4. Adding pool capacity never requires copying a runner token, configuration file, or build volume.
5. All routing, concurrency, recovery, and cache checks pass without a shared resource group.
6. Artifact-creation jobs run only on protected scheduled default-branch pipelines and cannot expose package or callback credentials to merge-request jobs.

[^1]: [GitLab Runner custom build directories and concurrency](https://docs.gitlab.com/ci/runners/configure_runners/#handling-concurrency)
[^2]: [GitLab Runner security guidance for cloned runners](https://docs.gitlab.com/runner/security/#cloning-a-runner)

# Execution phases

## RUN-01 — Register isolated Rust workers

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: GitLab runner-administrator access and worker capacity
- Exact write set: project `16689` runner registrations, dedicated configuration volumes, dedicated build volumes
- Primary integration lock: runner administration
- Outcome: Create independently registered `cpu,rust-tests` workers with `limit = 1` and untagged jobs disabled.
- Focused validation: Inspect runner tokens, tags, configuration volumes, build volumes, and executor mounts.
- Handoff: Remove RUN-01 and record non-secret runner identifiers for RUN-02.

## RUN-02 — Route Rust and fuzz jobs

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RUN-01
- Exact write set: `.gitlab-ci.yml`
- Primary integration lock: CI pipeline
- Outcome: Require architecture plus `rust-tests` tags while retaining stale-lock recovery.
- Focused validation: Run GitLab CI Lint and inspect expanded job tags and rules.
- Handoff: Remove RUN-02 and record the pipeline used for concurrency proof.

## RUN-03 — Prove isolated concurrency

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RUN-02
- Exact write set: `.gitlab-ci.yml`, isolated Rust worker build storage
- Primary integration lock: CI pipeline
- Outcome: Prove concurrent test/fuzz execution, checkout recovery, and reusable caches without the removed `tests` resource group.
- Focused validation: Run concurrent, cancelled, and consecutive pipelines and inspect runner/build identities.
- Handoff: Remove RUN-03 and retain the operational evidence outside the plan.

## RUN-04 — Register the reporting worker

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RUN-01
- Exact write set: reporting runner registration, protected `artifact-creation` tag, protected reporting variables
- Primary integration lock: reporting runner administration
- Outcome: Isolate reporting configuration, build storage, package token, and callback credentials from ordinary jobs.
- Focused validation: Inspect protected-tag policy, variable scope, volumes, and merge-request inaccessibility.
- Handoff: Remove RUN-04 and provide the non-secret runner identity to RUN-05.

## RUN-05 — Prove scheduled reporting isolation

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RUN-04
- Exact write set: GitLab project `research-enablement/templates` file `gitlab/powerautomate-report.gitlab-ci.yml`, protected default-branch schedule in project `16689`
- Primary integration lock: reporting CI template
- Outcome: Run one scheduled report on the isolated worker without leaking credentials or publishing undeclared files.
- Focused validation: Inspect job rules, runner identity, package contents, retained diagnostics, and redacted logs.
- Handoff: Remove RUN-05 and record the accepted security evidence.

## RUN-06 — Document operations and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RUN-03, RUN-05
- Exact write set: `CONTRIBUTING.md`, `.wiki/index.md`, `.wiki/refactors/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `.wiki/refactors/ci-runner-pools.md`
- Primary integration lock: CI operations documentation
- Outcome: Publish pool scaling/recovery guidance and remove the completed plan.
- Focused validation: Re-run CI lint, check internal links, and run wiki validation.
- Handoff: Delete this plan and every index, network, and lane entry.
