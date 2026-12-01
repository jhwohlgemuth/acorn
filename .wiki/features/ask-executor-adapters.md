---
type: Plan
title: Generic ask executor adapters
description: Bind configured MCP tools, ACP agents, OpenAI-compatible endpoints, and local sidecars to the native capability router.
created: "2026-10-18"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-lib, acorn-cli]
tags: [feature, inference, routing, mcp, acp, sidecar]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-lib/src/io/mcp/tools/`, `tests/fixtures/routing/parity.json`, `docs/src/inference/capability-parity.md`, `docs/src/inference/routing-evaluation.md`; overlapping history through `b8579271` and the existing uncommitted tree. Configured MCP/ACP/endpoint/sidecar adapters and the 46-row native route matrix exist. ADP-06/07 still require heterogeneous execution/release evidence; their PAR-16 dependency is owner-deferred with Needle. This does not block the implemented non-Needle desktop agent/MCP UI. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Extend the [native capability router](needle-router-native-parity.md) with explicit configured executor bindings. Keep its capability schemas, authority checks, one-terminal-operation rule, provenance, and bounded cancellation. No external tool or model is enabled by discovery alone.

# Current evidence

The versioned registry, one-terminal execution and configured MCP/ACP/endpoint/sidecar adapters are implemented. The 46-row native route matrix, policy/cancellation tests and [capability parity](../../docs/src/inference/capability-parity.md) documentation replace the obsolete version/check-only baseline. Selected online MCP discovery remains explicit readiness work; provider descriptions cannot grant authority. Concrete Swift/Julia profiles remain unavailable until their own plans land.

ADP-06 still needs a heterogeneous same-task matrix rather than isolated provider tests. ADP-07 release consumes PAR-16 documentation; that predecessor is indefinitely deferred with Needle by owner instruction. Current non-Needle desktop agent and MCP operations remain usable independently. Automatic Needle selection retains its preview-only calibration limits in [routing evaluation](../../docs/src/inference/routing-evaluation.md).

# Dependencies and boundaries

ADP-05 and ADP-09 have landed. ADP-06 starts after PAR-16 accepts native parity and hands off its measured routing evaluation. ADP-07 starts after ADP-06 accepts the heterogeneous matrix. The shared routing evaluation and release documentation must be handed off in that order under the Router release gate.

The common inference contract accepts an embedded prompt asset and object render data, then returns final text, optional validated structured output, usage, and secret-free provenance. Configured binding IDs and capability IDs remain explicit. Provider-advertised structured-output support is not treated as proof of conformance.

Adapters use their existing service contracts and do not change those providers' policy. A same-task comparison requires the same capability ID, version, input/output schemas, and effects; provider-specific tests alone are supporting evidence, not proof that arbitrary MCP tools, native operations, and inference profiles are interchangeable. The [parallel guide](../parallel-execution.md) serializes shared registry, CLI, manifest, and documentation roots.

# Validation and acceptance criteria

Release the generic router only when the heterogeneous selection matrix passes and documentation describes explicit configuration and failure behavior; real Swift and Julia profiles retain their own release gates.

# Execution phases

## ADP-06 — Validate heterogeneous executor selection

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: PAR-16 native explicit-dispatch acceptance and the released `routing-evaluation.md`; the 46 bounded rows and execution-safety matrix must pass. Do not start until PAR-16 release checks pass. Automatic Needle selection remains preview-only and has no held-out release claim.
- Exact write set: `crates/acorn-lib/src/io/mcp/tools/tests/capability.rs`, `crates/acorn-lib/src/io/mcp/tools/tests/execution.rs`, `tests/fixtures/routing/executors.json`, `docs/src/inference/routing-evaluation.md`
- Primary integration lock: Router release gate
- Outcome: Add a versioned, secret-free same-task fixture matrix and exercise compatible native, deterministic local-sidecar, configured MCP, ACP, and endpoint bindings without router changes or real Swift/Julia assets. Compare normalized results and selected binding IDs while preserving provider provenance. Treat intentionally incompatible schemas/effects as registration failures, never as equivalent task results.
- Focused validation: Matrix rows cover canonical contract equality, schema/effect/version rejection, explicit override, configured preference and remote ambiguity, stale/unavailable selections, offline and remote data policy, exact mutation authority, cancellation, and one terminal operation without retry. Reuse the existing provider-boundary fixtures in `tests/{mcp,acp,inference,sidecar}.rs` as supporting evidence; record which rows exercise actual adapter registration and which use synthetic same-contract bindings. Run focused `acorn-lib` capability/execution and adapter tests with the required feature combinations, then record row-level outcomes in `routing-evaluation.md`.
- Handoff: Remove ADP-06 after preserving contract/evidence in code, tests, and documentation.

## ADP-07 — Document and release the generic router

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: ADP-06 matrix accepted, PAR-16 native release documentation landed, and the shared Router release gate available.
- Exact write set: `docs/src/inference/router.md`, `docs/src/inference/capability-parity.md`, `docs/src/SUMMARY.md`, `CommandLineHelp.md`, `.wiki/features/ask-executor-adapters.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Router release gate
- Outcome: Publish registration examples, configuration, selection rules, supported policies, and measured coverage. Release independently of Swift and Julia availability.
- Focused validation: Serialize `make lint` and `make test`, run narrow and combined `needle`/`slm`/`acp`/`mcp-client` feature checks plus `make check-wasm`, regenerate and check CLI help and the book, and smoke test only configured transports available on the validation host. Publish the ADP-06 matrix beside the covered/46 bounded and covered/72 total native-parity accounting; identify unavailable or unvalidated profiles without counting them as passing. A failed required gate keeps this phase open.
- Handoff: Retire this plan and its index, network, and lane entries after generic-adapter acceptance.
