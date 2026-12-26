---
type: Plan
title: Ask routing and sidecar coordination
code: E-SLM
description: Coordinate the proposed native capability parity, generic adapters, independently gated Swift and Julia sidecar profiles, and Beam endpoint.
created: "2026-09-22"
updated: "2026-12-25"
difficulty: mixed
impact: low
package: [acorn-lib, acorn-cli, acorn-schema, acorn-core]
tags: [coordination, inference, routing, sidecar]
status: proposed
execution: coordination
priority: low
---

# Currency review — 2026-12-01

Scope: `Generic sidecar registry and routing documentation`, `ADP, PAR, Swift and Julia remaining plans`; overlapping history through `b8579271` and the existing uncommitted tree. Retain coordination without duplicate phases. Needle/PAR release work is owner-deferred; Swift/Julia feasibility retains independent license/host/corpus gates, while their final adapter release still depends on ADP-07. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Coordinate four atomic outcomes without assigning this record as implementation work. Each child owns its remaining phases, evidence, validation, and acceptance criteria.

# Child plans and order

At the owner's request, every child is `proposed` since 2026-12-25, so this Epic is too. Promoting any child makes the Epic follow its status.

1. [Needle routing, executor adapters, and Needle 3 release](needle-routing-release.md) releases native parity (PAR-16), then validates and releases configured MCP, ACP, endpoint and local-sidecar bindings (ADP-06/07).
2. [Swift SLM capability profile](swift-slm-profile.md) builds on generic sidecar registration and releases Tongue, Redact, and Title after generic router release, legal approval, build hosts, and quality gates.
3. [Julia decision sidecar profile](julia-decision-sidecar.md) builds on generic sidecar registration and releases advisory Choice and Noul decisions independently of the Swift profile after generic router release and its own parity, quality, and resource gates.
4. [Release-gated Beam inference integration](beam-inference-integration.md) evaluates Beam as an externally managed inference endpoint, not a local sidecar. It waits for a published release and serving contract, and does not depend on the router, Swift or Julia outcomes above.

The [dependency network](../plan-network.md) and [parallel guide](../parallel-execution.md) own cross-plan sequencing and shared locks. Unfinished phase IDs remain stable in the child plans.
