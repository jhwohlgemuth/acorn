---
okf_version: "0.1"
type: Plan
title: Bamboo growth comparison
description: Compare growth measurements across the three sample bamboo projects.
created: "2026-03-04"
updated: "2026-03-18"
difficulty: low
impact: medium
tags: [records, bamboo]
status: ready
execution: phased
phase_budget_hours: 4
---

# Goal

Three sample projects study bamboo growth: [Kaguya Bamboo Signal](../kaguya-bamboo-signal/index.json), [Moonlit Bamboo Grove](../moonlit-bamboo-grove/index.json) and [Bamboo Shoots After Rain](../bamboo-shoots-after-rain/index.md). Record their measurements with the same units so they can be compared.

# Dependencies

- [Lunar observation ledger](lunar-ledger.md) settles the shared keyword style first.

# Execution phases

## BMB-01 — Normalize growth units

- Status: ready
- Budget: 3 active hours maximum
- Exact write set: `kaguya-bamboo-signal/index.json`, `moonlit-bamboo-grove/index.json`
- Focused validation: both JSON records validate with centimetre growth values

## BMB-02 — Convert the Markdown record

- Status: waiting-on-validation
- Budget: 2 active hours maximum
- Exact write set: `bamboo-shoots-after-rain/index.md`
- Focused validation: the Markdown record reads with the same fields as the JSON records

Brings [Bamboo Shoots After Rain](../bamboo-shoots-after-rain/index.md) in line with the JSON records.
