---
okf_version: "0.1"
type: Plan
title: Lunar observation ledger
description: Align the lunar field notes of two sample projects into one shared observation ledger.
created: "2026-03-02"
updated: "2026-03-20"
difficulty: medium
impact: high
tags: [records, lunar]
status: in-progress
priority: next
execution: phased
phase_budget_hours: 5
---

# Goal

[Jade Hare Observatory](../jade-hare-observatory/index.json) and [Chang'e Moon Ledger](../chang-e-moon-ledger/index.json) record overlapping lunar observations. Give both records the same observation terms so the Portfolio can compare them.

# Execution phases

## LUN-01 — Align observation keywords

- Status: in-progress
- Remaining: 2 hours
- Budget: 4 active hours maximum
- Exact write set: `jade-hare-observatory/index.json`, `chang-e-moon-ledger/index.json`
- Primary integration lock: lunar keyword list
- Focused validation: both records validate and share the lunar keywords
- Handoff: freeze the shared keyword list for LUN-02

## LUN-02 — Cross-link related outputs

- Status: ready
- Budget: 3 active hours maximum
- Prerequisites: LUN-01
- Exact write set: `chang-e-moon-ledger/index.json`
- Focused validation: related outputs resolve in both records

Adds the Jade Hare Observatory dataset as a related output of [Chang'e Moon Ledger](../chang-e-moon-ledger/index.json).
