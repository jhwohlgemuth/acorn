---
okf_version: "0.1"
type: Plan
title: Sensor archive retention
description: Apply bounded retention rules to archived sample sensor readings.
created: "2026-01-12"
difficulty: high
impact: critical
package: [sensor-archive]
tags: [data, os:linux]
status: ready
execution: phased
phase_budget_hours: 5
---

# Goal

Keep archived readings within a documented retention window. See [retention notes](retention.md).

# Execution phases

## SAR-01 — Define retention windows

- Status: ready
- Budget: 3 active hours maximum
- Exact write set: `sensor-archive/retention.toml`
- Primary integration lock: retention policy

## SAR-02 — Prune expired readings

- Status: planned
- Budget: 5 active hours maximum
