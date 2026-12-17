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

Keep archived readings within a documented retention window. See [retention notes](retention.md). Sample files under `_assets` exercise Planning search and preview:

- [Field photo](_assets/field-photo.jpg)
- [Coverage plot](_assets/coverage-plot.png)
- [Sketch](_assets/sketch.svg)
- [Map tile](_assets/tile.webp)
- [Retention brief](_assets/retention-brief.pdf)
- [Flight path](_assets/flight-path.pikchr)
- [Readings](_assets/readings.csv)
- [Events](_assets/events.jsonl)
- [Notes](_assets/notes.html)
- [Correction](_assets/correction.patch)

# Execution phases

## SAR-01 — Define retention windows

- Status: ready
- Budget: 3 active hours maximum
- Exact write set: `sensor-archive/retention.toml`
- Primary integration lock: retention policy

## SAR-02 — Prune expired readings

- Status: planned
- Budget: 5 active hours maximum
