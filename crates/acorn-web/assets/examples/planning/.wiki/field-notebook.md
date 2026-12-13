---
okf_version: "0.1"
type: Plan
title: Field notebook sync
description: Synchronize offline field notebooks with the shared sample catalog.
created: "2026-01-05"
updated: "2026-02-10"
difficulty: medium
impact: high
package: [notebook-sync, notebook-ui]
tags: [feature, os:linux, os:macos]
status: in-progress
priority: next
execution: phased
phase_budget_hours: 5
---

# Goal

Field teams capture notes offline and synchronize them when a connection returns.

# Dependencies

- [Sensor archive retention](sensor-archive/index.md) defines how long synchronized notes are kept.

# Execution phases

## FNS-01 — Queue offline edits

- Status: in-progress
- Remaining: 3 hours
- Budget: 5 active hours maximum
- Exact write set: `notebook-sync/src/queue.rs`, `notebook-sync/tests/queue.rs`
- Primary integration lock: offline edit queue
- Focused validation: queue survives restart and replays edits in order
- Handoff: freeze the queued-edit format for FNS-02

## FNS-02 — Resolve conflicting edits

- Status: ready
- Budget: 4 active hours maximum
- Prerequisites: FNS-01
- Exact write set: `notebook-sync/src/merge.rs`
- Primary integration lock: offline edit queue

Builds on FNS-01.

## FNS-03 — Sync on metered networks

- Status: blocked
- Budget: 5 active hours maximum

Waits for a sample network policy decision.
