---
type: Plan
title: Needle routing, executor adapters, and Needle 3 release
description: Release explicit native dispatch through acorn ask, validate heterogeneous executor bindings, and finish the Needle 3 release-host matrix on Windows x86_64.
created: "2026-09-22"
updated: "2026-12-10"
difficulty: high
impact: high
package: [workspace, acorn-lib, acorn-cli, acorn-schema]
tags: [feature, inference, routing, tools, parity, mcp, acp, sidecar, needle, release-validation, os:windows]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-10

On 2026-12-10 the owner asked for all Needle work to live in one plan. This plan merges the former native routing (PAR), generic executor adapter (ADP) and Needle 2 to Needle 3 upgrade (NDL) plans and keeps their unfinished phase IDs. Their evidence was last checked on 2026-12-01 against `crates/acorn-lib/src/io/mcp/tools/`, `io/sidecar/needle/`, `tests/fixtures/routing/parity.json`, `scripts/needle/validate-windows-x86_64.ps1`, `docs/src/inference/{capability-parity,routing-evaluation,needle}.md` and history through `b8579271`.

All Needle work is indefinitely owner-deferred, so every phase is blocked on explicit resumption. This does not block the implemented non-Needle desktop agents, MCP operations, configured adapters, the default one-shot `ask` path or `infer run`.

# Goal

Finish three outcomes that share the Needle sidecar, the capability registry and the Router release gate:

1. **Native explicit dispatch (PAR-16).** Release one `acorn ask` interface that executes an explicitly selected native capability through the existing bounded ACORN services, and publish measured parity and the failed automatic-selection result.
2. **Generic executor adapters (ADP-06, ADP-07).** Prove that configured MCP tools, ACP agents, OpenAI-compatible endpoints and local sidecars bind to the same capability contracts without router changes, then document and release the generic router.
3. **Needle 3 release-host matrix (NDL-02, NDL-06).** Run the shipped Needle 3 engine on the native Windows x86_64 release host, then publish the four-platform matrix. Windows ARM64 is outside the matrix.

```text
question/command + explicit inputs + application policy
    -> available capability catalog
    -> Needle selects a capability from a bounded routing catalog
    -> caller supplies exact structured arguments for execution
    -> validate route, arguments, authority, and availability
    -> deterministic executor binding
       native Rust | local SLM | configured MCP tool | ACP agent | inference endpoint
    -> execute once -> typed result / artifacts / provenance
```

Native operations execute existing Rust services; models and agents implement capabilities that require them. The framework extends through registered descriptors and adapters with concrete contracts at operation boundaries. It does not generate shell commands or autonomously orchestrate multiple agents. No external tool or model is enabled by discovery alone.

# Current evidence

**Native routing.** `ToolRegistry` owns versioned capability definitions and typed executor bindings, rejects duplicate IDs and schema/effect/version mismatches, resolves bindings deterministically and serializes only eligible capabilities under Needle's 32-KiB catalog cap. Routed execution rechecks binding, grounding, schema, offline policy, exact authority, limits, deadline and cancellation before one handler call. `ask`/`infer --route` compose a caller-owned registry; unscoped routing only previews, and execution requires an explicit capability and exact caller JSON. The PAR-00 [inventory](../../tests/fixtures/routing/parity.json) freezes 72 CLI behavior rows (46 bounded, 26 explicit exclusions), and every bounded row has passing native-versus-direct equivalence evidence recorded in the [capability parity guide](../../docs/src/inference/capability-parity.md). The 200-case routing corpus (revision 3, 100 calibration and 100 held-out, SHA-256 `86467c8aff2dbeff4033aff67fa590d5a4d9d7943c3a4a42012a3a2d53865379`) is frozen.

**Selection quality.** A fresh 2026-11-09 calibration selected 44/75 supported capabilities correctly, accepted seven correct previews and retained 74/75 in the shortlist across 100 cases. A rule-assisted fallback reached 66/75 suggestions but displaced correct choices and was removed. The former 95% automatic-selection gate is retired for this release; the revised candidate has not run on held-out cases. The synthetic safety matrix replays all 30 forbidden, negated and ungrounded rows with zero calls or artifacts. Results are in the [routing evaluation](../../docs/src/inference/routing-evaluation.md).

**Adapters.** Configured MCP, ACP, endpoint and local-sidecar adapters are implemented, with policy and cancellation tests. Selected online MCP discovery remains explicit readiness work, and provider descriptions cannot grant authority. Concrete Swift and Julia profiles stay unavailable until their own plans land. What is missing is a heterogeneous same-task matrix rather than isolated provider tests.

**Needle 3.** `crates/acorn-lib/src/util/constants/app.rs` pins `Cactus-Compute/needle3` at revision `b274efcb211a9eef48c9a88da4b43bd569696a39` with a 0.8 confidence threshold and eight rounds. The model archive is pinned at 35,335,380 bytes with SHA-256 `c9d915eca282ed42d1a09b143b592adb4cc6744ffe2d294adf5cfc5548170c38`, and the five desktop runners have immutable sizes and digests. `io/sidecar/needle/` validates the ModelKit manifest, assets, identity, protocol, paths, sizes, hashes and platform before startup, and runs the engine on private loopback with bounded times, isolated sessions, output limits, telemetry opt-out and child cleanup. macOS ARM64, Linux x86_64 (Oklahoma) and Linux ARM64 (Dante) passed real-engine acquisition, online and cached offline inference, tool handoff, policy withholding, offline rejection and signal cleanup; the [Needle guide](../../docs/src/inference/needle.md) records them. The manual `validate-needle-windows-amd64` job and `scripts/needle/validate-windows-x86_64.ps1` are prepared and pass GitLab CI lint and 25 focused Needle tests. Runner 55601 is `linux/amd64` and cannot supply Windows evidence.

# Shared framework contract

## Capabilities and executor bindings

A capability declares a stable namespaced ID, versioned input/output schemas, task description and examples, effects and resource limits. An executor binding declares implementation kind, configured model/server/agent identity, supported contract version, availability and provenance. Multiple implementations may bind to one capability only when they satisfy the same contract. Arbitrary MCP tools or general-purpose agents are not automatically equivalent to native operations; provider-advertised structured-output support is not proof of conformance.

Extend `ToolRegistry` with narrow registration and adapter interfaces; reuse `Sidecar`, `McpClientBackend` and `InferenceBackend`. Keep Rust types canonical for built-ins and validate dynamic MCP JSON at the protocol boundary. Registration and policy evaluation are pure; discovery, readiness and execution are explicit effects.

## Routing, selection and execution

1. Build an immutable request-scoped catalog filtered by features, host, verified assets, allowlists, permissions, network/data policy and caller constraints.
2. Needle selects a capability from a routing-only catalog. Exact arguments come from the caller and pass canonical validation. Missing inputs, uncertainty, or multiple incompatible actions return needs-input or withheld with no execution.
3. Bind deterministically: valid explicit caller selection, then configured preference, then an equivalent native implementation, then a compatible local implementation. Equally preferred external bindings require clarification.
4. Revalidate arguments, policy and availability before dispatch. Configured remote services are eligible only under network/data policy; no implicit remote fallback, provider substitution or model download. Credentials stay outside prompts and catalogs.
5. Execute one terminal capability and return its final result. No recursive `ask` and no registry changes from provider output. The legacy Needle loop keeps its existing API.

Never silently truncate the catalog; request narrower scope when a valid catalog cannot fit. Model-generated arguments are not authorization: default writes yield a proposal or permission-required outcome, and apply authority binds the exact operation, arguments and destination. Never automatically retry non-idempotent effects. Distinguish completed, needs-input/withheld, unavailable, permission-required, invalid-input, cancelled, timed-out, transport-failed and tool-failed outcomes; transport success does not mean task success.

Interactive TUI/clipboard UX, persistent servers, infrastructure or secret creation, automatic repair and unrestricted automation are excluded from the bounded milestone but stay visible in the 72-row inventory.

## Needle 3 release-host rules

Use the documented real-engine path and pinned artifacts, not synthetic protocol fixtures alone. Do not change the shared protocol, loosen confidence or policy gates, replace immutable assets, or claim a platform from cross-compilation. If a host exposes a defect, add the smallest regression fixture and repair only that behavior before rerunning the affected matrix. Documentation names only platforms that actually ran real-engine inference.

# Dependencies and coordination

- NDL-02 depends on [GitLab shell runner readiness](../testing/gitlab-shell-runner-readiness.md) GSR-02: runner 55645 can check out a tagged job, but job 4483744 was canceled and its final status update returned 403.
- PAR-16 → ADP-06 → ADP-07 run in order under the Router release gate. NDL-02 → NDL-06 run under the Needle host matrix and are independent of the routing phases.
- The [Swift](swift-slm-profile.md) and [Julia](julia-decision-sidecar.md) profiles consume the generic sidecar registration contract and keep their own release gates; [SLM sidecars](slm-sidecars.md) coordinates them.
- The [CLI composition plan](../refactors/core/cli-composition-boundary.md) owns broad parser and startup normalization. The [gather plan](gather-extraction.md) owns extraction adapters. The [model acquisition plan](model-acquisition-hardening.md) owns shared acquisition and OCI changes.
- Serialize shared registry, Needle, sidecar, CLI, manifest, CI and documentation roots with the [parallel guide](../parallel-execution.md).

# Acceptance criteria

- All 46 bounded parity scenarios pass CLI/service-versus-registry tests for success, failure, offline behavior, effects and artifacts, with exclusions reported as covered/46 bounded and covered/72 total.
- Measured Needle selection accuracy, abstentions, coverage, latency and shortlist recall are published; unscoped selection stays preview-only. A future automatic-selector release needs a separately versioned evaluation with at least 95% correct selection on supported cases, without tuning on held-out labels.
- Two compatible executor bindings for one capability work without router changes, and mismatched schemas or effects are rejected. The generic router releases only after the heterogeneous matrix passes and documentation describes explicit configuration and failure behavior.
- Real-engine smoke validation passes on Windows x86_64 with the pinned Needle 3 engine and weights, completing the release-host matrix.
- Existing CLI, MCP, Needle and explicit inference compatibility survives; narrow feature and portable builds do not acquire unwanted host dependencies.

Retire this plan and its index, network and lane entries when the last phase is removed. Keep the pinned contract, platform matrix, measured results and operational details in code, tests and inference documentation.

# Execution phases

## PAR-16 — Release native near parity

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: explicit owner resumption of indefinitely deferred Needle work; accepted synthetic safety matrix
- Exact write set: `tests/fixtures/routing/parity.json`, `docs/src/inference/capability-parity.md`, `docs/src/inference/router.md`, `docs/src/SUMMARY.md`, `CommandLineHelp.md`, `.wiki/features/needle-routing-release.md`
- Primary integration lock: Router release gate
- Outcome: Publish measured coverage, exclusions, explicit-dispatch examples and the failed automatic-selection result before heterogeneous router release. Unscoped Needle selection remains preview-only.
- Focused validation: Serialize `make lint`, `make test`, applicable feature/WASM checks, help/book checks, the 46-row matrix/equivalence audit and the execution-safety evidence.
- Handoff: Remove PAR-16 and unblock ADP-06.

## ADP-06 — Validate heterogeneous executor selection

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: PAR-16 accepted and the released `routing-evaluation.md`; the 46 bounded rows and execution-safety matrix pass.
- Exact write set: `crates/acorn-lib/src/io/mcp/tools/tests/capability.rs`, `crates/acorn-lib/src/io/mcp/tools/tests/execution.rs`, `tests/fixtures/routing/executors.json`, `docs/src/inference/routing-evaluation.md`
- Primary integration lock: Router release gate
- Outcome: Add a versioned, secret-free same-task fixture matrix and exercise compatible native, deterministic local-sidecar, configured MCP, ACP and endpoint bindings without router changes or real Swift/Julia assets. Compare normalized results and selected binding IDs while preserving provider provenance. Intentionally incompatible schemas or effects are registration failures, never equivalent results.
- Focused validation: Matrix rows cover contract equality, schema/effect/version rejection, explicit override, configured preference and remote ambiguity, stale/unavailable selections, offline and remote data policy, exact mutation authority, cancellation and one terminal operation without retry. Reuse `tests/{mcp,acp,inference,sidecar}.rs` as supporting evidence and record which rows use real adapter registration. Run focused `acorn-lib` capability/execution and adapter tests with the required feature combinations, then record row-level outcomes in `routing-evaluation.md`.
- Handoff: Remove ADP-06 after preserving the contract and evidence in code, tests and documentation.

## ADP-07 — Document and release the generic router

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: ADP-06 accepted; PAR-16 release documentation landed
- Exact write set: `docs/src/inference/router.md`, `docs/src/inference/capability-parity.md`, `docs/src/SUMMARY.md`, `CommandLineHelp.md`, `.wiki/features/needle-routing-release.md`
- Primary integration lock: Router release gate
- Outcome: Publish registration examples, configuration, selection rules, supported policies and measured coverage. Release independently of Swift and Julia availability.
- Focused validation: Serialize `make lint` and `make test`; run narrow and combined `needle`/`slm`/`acp`/`mcp-client` feature checks plus `make check-wasm`; regenerate and check CLI help and the book; smoke test only configured transports available on the host. Publish the ADP-06 matrix beside the native-parity accounting without counting unavailable profiles as passing.
- Handoff: Remove ADP-07.

## NDL-02 — Validate Windows x86_64

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: explicit owner resumption of Needle and Windows work; GSR-02; PowerShell and the build artifact on the native Windows x86_64 GitLab shell runner tagged `windows-x86_64`
- Exact write set: Windows x86_64 release host, `docs/src/inference/needle.md`
- Primary integration lock: Needle host matrix
- Outcome: Run the manual `validate-needle-windows-amd64` job: verified acquisition with exact sizes and SHA-256 values; real-engine startup with telemetry opt-out, private loopback, startup timeout and session isolation; frozen version and policy smoke inputs including one multi-round tool handoff; offline cache success and network rejection; timeout, native Ctrl+C cancellation, shutdown and process-tree cleanup. Record runner, OS, architecture, artifact revision, outcome, latency and peak memory.
- Focused validation: Retain the job's JSON report plus the cancellation observation.
- Handoff: Do not start the job until a GSR-02 smoke job finishes. Remove NDL-02 and hand the evidence to NDL-06.

## NDL-06 — Publish the verified Needle 3 matrix

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: NDL-02
- Exact write set: `docs/src/inference/needle.md`, `.wiki/features/needle-routing-release.md`
- Primary integration lock: inference documentation
- Outcome: Consolidate the four-platform matrix and run the final gates.
- Focused validation: Focused Needle tests, applicable platform checks, `make lint`, `make test` and wiki validation.
- Handoff: Remove NDL-06.
