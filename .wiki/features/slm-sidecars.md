---
type: Plan
title: Ask routing and sidecar coordination
description: Coordinate native capability parity, generic adapters, and independently gated Swift and Julia sidecar profiles.
created: "2026-09-22"
updated: "2026-12-01"
difficulty: mixed
impact: high
package: [acorn-lib, acorn-cli, acorn-schema, acorn-core]
tags: [coordination, inference, routing, sidecar]
status: planned
execution: coordination
---

# Currency review — 2026-12-01

Scope: `Generic sidecar registry and routing documentation`, `ADP, PAR, Swift and Julia remaining plans`; overlapping history through `b8579271` and the existing uncommitted tree. Retain coordination without duplicate phases. Needle/PAR release work is owner-deferred; Swift/Julia feasibility retains independent license/host/corpus gates, while their final adapter release still depends on ADP-07. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Coordinate four atomic outcomes without assigning this record as implementation work. Each child owns its remaining phases, evidence, validation, and acceptance criteria.

# Child plans and order

1. [Needle routing and native capability parity](needle-router-native-parity.md) establishes the catalog, caller-owned registry, bounded terminal execution, and measured native parity.
2. [Generic ask executor adapters](ask-executor-adapters.md) implements configured MCP, ACP, endpoint, and local-sidecar bindings after the registry and execution contracts land; heterogeneous release waits for native parity.
3. [Swift SLM capability profile](swift-slm-profile.md) builds on generic sidecar registration and releases Tongue, Redact, and Title after generic router release, legal approval, build hosts, and quality gates.
4. [Julia decision sidecar profile](julia-decision-sidecar.md) builds on generic sidecar registration and releases advisory Choice and Noul decisions independently of the Swift profile after generic router release and its own parity, quality, and resource gates.

The [dependency network](../plan-network.md) and [parallel guide](../parallel-execution.md) own cross-plan sequencing and shared locks. Unfinished phase IDs remain stable in the child plans.
