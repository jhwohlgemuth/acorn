---
type: Plan
title: "Compose automatic RAD enrichment with optional agents"
description: "Run deterministic and provider-backed enrichment first, then use configured agents only for unresolved fields before reviewed RAD acceptance."
created: "2026-12-09"
updated: "2026-12-27"
difficulty: high
impact: high
package: [acorn-lib, acorn-cli, acorn-host, acorn-desktop]
tags: [feature, enrichment, discovery, agent, provenance, rad, review]
status: ready
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: existing provider `Pipeline`, RAD `EnrichmentMetadata`, gather extraction plan, structured merge plan, Desktop reviewed enrichment, ACP/endpoint contracts, and workflow decisions. Deterministic provider enrichment and reviewed copies exist. There is no shared planner that records which capabilities ran without an agent, which fields remain unresolved, when an agent may help, or why no-agent and agent-assisted runs differ.

# Goal

Given a RAD source and explicit enrichment consent, maximize evidence-backed enrichment without an agent. Only unresolved fields then enter an optional, bounded agent pass. Every candidate retains source and capability provenance, conflicts are visible, authored values remain authoritative, and no result changes the source until accepted.

# Contract

1. The no-agent pass includes local parsing, identifiers, controlled vocabularies, configured provider resolution, deterministic merge, and validation.
2. Each capability declares input fields, output fields, evidence strength, network/credential needs, cost, cancellation, and deterministic-versus-agent status.
3. The agent receives only unresolved values, bounded source evidence, explicit field goals, and the no-agent report.
4. Agent output is `Untrusted`, shape-validated, source/fingerprint-bound, and cannot call a tool or select an executable.
5. An unavailable agent is a normal no-agent result, not a failure of deterministic enrichment.
6. Replayed identical inputs and capability versions produce the same deterministic portion; agent provenance retains provider/model/revision/settings separately.
7. A single result separates accepted deterministic facts, unresolved items, conflicts, agent proposals, rejected items, and next actions.

# Dependencies

Each capability declares the RADS fields it reads and writes. Their names are final since 2026-12-27: `pid`, `related`, `outputs` and `organizations` hold every identifier.

# Execution phases

## AEN-01 — Freeze the capability and evidence model

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; use the terms of the [merge rules for typed fields](../../docs/src/cli-reference/commands/gather.md#merge-rules-for-typed-fields) and the [gather page extraction boundary](../../ARCHITECTURE.md)
- Exact write set: `crates/acorn-lib/src/io/enrichment/capability-contract.md` (new), `.wiki/features/automatic-rad-enrichment.md`
- Primary integration lock: enrichment capability contract
- Outcome: Define capability identity, field/evidence claims, deterministic/agent classification, prerequisites, offline/network/credential mode, conflict policy, provenance, and the ordered no-agent then agent lifecycle.
- Focused validation: Review examples for DOI, ORCID, ROR, controlled vocabulary, CSS-extracted field, caption, missing field, conflict, provider failure, and no-agent fallback.
- Handoff: Freeze the contract and make AEN-02 eligible.

## AEN-02 — Implement the deterministic planner and result

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AEN-01
- Exact write set: `crates/acorn-lib/src/io/enrichment/planner.rs` (new), `crates/acorn-lib/src/io/enrichment/planner/tests.rs` (new), `crates/acorn-lib/src/io/enrichment/mod.rs`
- Primary integration lock: enrichment planning
- Outcome: Build an ordered capability plan from a RAD and explicit options, run the no-agent portion, record evidence/conflicts/unresolved fields, and never auto-select a model.
- Focused validation: Reordered input, duplicate capability, authored-value precedence, provider failure, offline mode, partial evidence, cancellation, and no-agent fixture.
- Handoff: Freeze the deterministic report and expose unresolved fields to the agent boundary.

## AEN-03 — Add the optional agent proposal pass

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AEN-02; configured ACP/endpoint/agent profile
- Exact write set: `crates/acorn-lib/src/io/enrichment/agent.rs` (new), `crates/acorn-lib/src/io/enrichment/agent/tests.rs` (new), `crates/acorn-lib/src/io/enrichment/mod.rs`
- Primary integration lock: agent enrichment proposal
- Outcome: Project only unresolved bounded claims into a typed agent request and accept only validated proposal objects with source references, confidence category, provider/model identity, and no executable actions.
- Focused validation: No unresolved fields, unavailable/offline agent, malformed output, hallucinated source, prompt-injection text, unsupported field, oversized result, cancellation, and deterministic fallback equality.
- Handoff: Keep deterministic and agent evidence separate and make AEN-04 eligible.

## AEN-04 — Integrate reviewed format and gather workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AEN-03
- Exact write set: `crates/acorn-cli/src/commands/format/mod.rs`, `crates/acorn-cli/src/commands/format/tests/mod.rs`, `crates/acorn-cli/src/commands/gather/mod.rs`, `crates/acorn-cli/src/commands/gather/tests/mod.rs`
- Primary integration lock: enrichment workflow composition
- Outcome: Offer explicit automatic enrichment through CLI format/gather flows, default to the no-agent pass, and make the agent pass opt-in. Present deterministic facts, conflicts, unresolved fields, and proposals through one review result.
- Focused validation: No-agent default, agent opt-in, mixed providers, deterministic-only replay, dry run, offline, stale source, decline, and accepted draft behavior.
- Handoff: Freeze CLI semantics and make AEN-05 eligible.

## AEN-05 — Integrate Desktop review

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AEN-04 and ABW reviewed-copy Save contract
- Exact write set: `crates/acorn-host/src/command/local/enrichment.rs`, `crates/acorn-host/src/command/local/enrichment/tests.rs`, `crates/acorn-desktop/src/commands/enrichment.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/results/mod.rs`
- Primary integration lock: Desktop enrichment review
- Outcome: Show deterministic evidence, provider failures, conflicts, unresolved fields, and optional agent proposals in the existing native preview; accept/cancel/retry without changing the original until Save.
- Focused validation: Consent, no-agent availability, unavailable provider/agent, selected-root confinement, diff fidelity, stale source, cancellation, secret redaction, and Save/cancel.
- Handoff: Record native review behavior and make AEN-06 eligible.

## AEN-06 — Publish capability evidence and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AEN-05
- Exact write set: `README.md`, `ARCHITECTURE.md`, `docs/src/concepts/enrichment.md`, `docs/src/cli-reference/commands/format.md`, `CommandLineHelp.md`, `.wiki/features/discovery-enrichment/index.md`, `.wiki/features/automatic-rad-enrichment.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: automatic enrichment release gate
- Outcome: Document deterministic-first ordering, capability provenance, optional-agent disclosure, conflicts, offline behavior, and no-write guarantees; retire the plan after acceptance.
- Focused validation: Focused/full tests, `make check-wasm`, CLI/Desktop acceptance, generated help, documentation links, wiki validation, and diff check.
- Handoff: Preserve the capability matrix and review semantics in durable docs, then delete this plan and all portfolio references.

