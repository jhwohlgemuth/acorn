---
type: Plan
title: Live GitLab bot status feed
description: Publish bounded bot status changes over SSE for desktop and browser dashboards.
created: "2026-11-24"
updated: "2026-12-01"
difficulty: medium
impact: medium
package: [acorn-lib]
tags: [feature, gitlab, bot, sse, observability]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-lib/src/io/api/gitlab/bot/observation.rs`, `bot router tests`, `CLI serve bot`, `README.md`, `browser/desktop bot documentation`; overlapping history through `b8579271` and the existing uncommitted tree. Authenticated bounded state/SSE, exact-origin CORS and desktop/browser consumers are implemented. GBO-01/02 retain sustained-client and live credential/origin-rotation acceptance, not authorization or transport implementation. The owner uses ad hoc private networks; each acceptance deployment supplies its own endpoint. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Expose a live, read-only status feed from the GitLab bot. Keep GitLab ingress as webhook POST and event polling, and keep the durable operation queue authoritative. The feed informs connected viewers; it does not deliver work or provide a management command channel.

This executable plan is coordinated by the [SSE bot observability epic](sse-bot-observability.md).

# Owner decision

On November 30 the owner approved dedicated bearer authentication for `/state` and `/events`, exact browser-origin allowlisting and no URL secrets. Existing unauthenticated `/state` clients must update. Both feed and authentication are implemented together; live acceptance remains deferred.

# Current evidence

November 30 implementation: `bot/observation.rs` now serves authenticated `/state` and `/events`, with a dedicated bearer, exact browser-origin CORS, no URL credentials, redacted snapshots, a 16-stream cap, one-second change sampling, 15-second heartbeats and 15-minute sessions. CLI startup reads the two dedicated observation environment variables; bot container creation forwards their names. Focused loopback authorization/initial-state/change tests pass. Native and browser dashboards consume this feed with explicit connection consent, bounded parsing, disconnect and stale-state feedback. Full live-provider/platform acceptance remains deferred to the final ABW acceptance stage.

# Boundaries and dependencies

- The [Vergil automation plan](vergil-gitlab-jsonl-automation/index.md) owns one deployment's authority, callbacks, review, and acceptance. This plan owns reusable bot observation and does not gate that pilot.
- The [browser and desktop workspace](acorn-browser-workspace/index.md) owns presentation and the native bridge. Its remaining ABW-70 acceptance consumes this implemented feed; hosted observation is already implemented and fixture-accepted. Neither client implements bot transport.
- Initial SSE carries only bounded, secret-free fields already available in `/state`. It is a live hint with an initial snapshot and heartbeat, not a replayable audit log. After reconnect, clients fetch a fresh snapshot. Durable per-operation history would require a separate contract and storage decision.
- No remote management action is implied by subscribing. Explicit bot control needs a separately reviewed operation and authority contract; ABW-53 remains local `acornd` management.

# Acceptance and validation

An SSE client receives one initial state and subsequent changes after poll success/failure and worker settlement; disconnects do not block or alter processing. Slow clients have bounded buffering, clean cancellation, and a reconnect path that cannot claim missed events were replayed. The owner approved the access boundary on November 30 and it is implemented with the feed. Remaining live origin/credential rotation and sustained-client acceptance belongs at the final testing stage.

# Execution phases

## GBO-01 — Publish bounded live bot state

- Status: planned
- Current evidence: Capability implemented November 30; remaining work is final-stage acceptance, not a pending authorization decision.
- Budget: 5 active hours maximum
- Prerequisites: owner-scheduled final acceptance session; authorized ad hoc deployment and sustained-client fixture
- Exact write set: `crates/acorn-lib/src/io/api/gitlab/bot.rs`, `crates/acorn-lib/src/io/api/gitlab/bot/observation.rs`, `crates/acorn-cli/src/commands/serve/bot/mod.rs`, `crates/acorn-lib/src/io/api/gitlab/tests/bot.rs`, `crates/acorn-lib/src/util/constants/env.rs`, `README.md`, `ARCHITECTURE.md`, `.wiki/features/gitlab-bot-live-status.md`
- Primary integration lock: GitLab bot HTTP and runtime state
- Outcome: Accept the implemented SSE feed under sustained/slow clients, disconnect and reconnect, proving bounded resource use and unchanged durable processing. Preserve the existing snapshot and heartbeat contract.
- Focused validation: Bot router tests for initial state, poll/worker change, reconnect snapshot, slow client, and cancellation; focused `acorn-lib` GitLab bot tests and format/clippy checks for touched code.
- Handoff: Record the wire event shape and accepted local behavior, remove GBO-01, and hand endpoint access to GBO-02.

## GBO-02 — Authenticate bot observation

- Status: planned
- Current evidence: Capability implemented November 30; remaining work is final-stage acceptance, not a pending authorization decision.
- Budget: 5 active hours maximum
- Prerequisites: GBO-01
- Exact write set: `crates/acorn-lib/src/io/api/gitlab/bot.rs`, `crates/acorn-lib/src/io/api/gitlab/bot/observation.rs`, `crates/acorn-cli/src/commands/serve/bot/mod.rs`, `crates/acorn-lib/src/io/api/gitlab/tests/bot.rs`, `crates/acorn-lib/src/util/constants/env.rs`, `README.md`, `ARCHITECTURE.md`, `crates/acorn-cli/src/commands/intake/mod.rs`, `.wiki/features/gitlab-bot-live-status.md`
- Primary integration lock: GitLab bot observation authority
- Outcome: Accept live credential rotation and exact-origin behavior on the implemented authenticated `/events` and `/state` endpoints, with no URL secrets or cross-origin credential disclosure.
- Focused validation: Authorized/unauthorized state and SSE requests, reconnect after credential change, redaction, wrong-host and cancellation fixtures; focused bot and CLI tests.
- Handoff: Record the accepted access and origin contract for ABW-70/71, remove GBO-02, and retire this plan when documentation and dependent indexes are reconciled.
