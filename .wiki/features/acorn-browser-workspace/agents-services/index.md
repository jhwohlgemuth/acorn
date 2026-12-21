---
type: Plan
title: "Accept desktop agents, models and local services"
description: "Accept the implemented agent and named-endpoint sessions, outbound MCP, model assets, acornd management, local protocol servers, Rhai extensions and bot status in the desktop app."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: high
package: [acorn-desktop, acorn-web, acorn-host, acorn-daemon, acorn-server, acorn-cli]
tags: [feature, desktop, agents, mcp, daemon, rhai, acceptance, os:macos, os:linux]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the implemented agent and named-endpoint sessions, outbound MCP, model assets, acornd management, local protocol servers, Rhai extensions and bot status in the desktop app. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

DAS-07 follows the Epic's [bot observation boundary](../index.md#bot-observation-boundary).

# Execution phases

## DAS-01 — Connect configured agents and named endpoints

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Existing configured ACP and named-endpoint adapters plus implemented native consent/credential contracts; acceptance deferred; all Needle work excluded indefinitely
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop agent transport and consent
- Outcome: Accept the implemented non-Needle agent and named-endpoint sessions, consent, cancellation and offline behavior against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake ACP/endpoint transports, wrong profile/host, refusal, timeout, malformed result, cancellation, denied mutation, no selected-file transfer before consent, and no reusable path or Tauri handle in agent context.
- Handoff: Record supported profiles and transport evidence, keep deferred native acceptance and unavailable external agents explicit. The independently qualified [Copilot CLI profile](../../copilot-cli-agent.md) joins this matrix after its protocol and permission contract is accepted; its implementation is not hidden inside DAS-01. Outbound MCP is split into DAS-02 to retain a separate five-hour transport slice.

## DAS-02 — Expose configured outbound MCP tools

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DSH-04 companion boundary and DSH-05 protected storage implemented; owner authorized DAS-01 transport follow-up ahead of manual acceptance
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop outbound MCP transport and consent
- Outcome: Accept the implemented configured outbound MCP discovery, schema-guided arguments, invocation and bounded results against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: fake MCP transport with list/call, denied tool and mutation, wrong configuration identity, malformed output, timeout/cancellation, offline refusal and browser isolation.
- Handoff: preserve transport evidence, then remove DAS-02 after acceptance; include this contract in DRP-02.

## DAS-03 — Manage native model assets and configuration

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-05/DSH-04 protected-store and companion contracts; acceptance deferred; Needle acquisition and verification excluded indefinitely
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: model acquisition and native configuration
- Outcome: Accept the implemented model/prerequisite acquisition, verification, import and sync review against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Fake registry and cached assets, checksum/license refusal, quota, offline, cancel/partial cleanup, per-prerequisite readiness, exact destination and no credential or arbitrary command leak.
- Handoff: Record supported model/profile rows and remove DAS-03.

## DAS-04 — Manage acornd on macOS and Linux

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04 companion contract and available macOS/Linux daemon CLI/service-manager interfaces; defer acceptance; no concurrent daemon owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: daemon control adapter
- Platform scope: macOS/Linux service adapters and shared controls; Windows adaptation and ACDW-13/26 evidence belong to [DWN-01](../windows-desktop/index.md) and do not gate this phase.
- Outcome: Accept the implemented macOS/Linux daemon lifecycle, native authorization and persistent installed paths against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Absent/stopped/unauthorized daemon, bounded history, job control and lifecycle fixtures, failure rollback, secret redaction, offline local loopback and native service-manager evidence per available OS.
- Handoff: Record ACD version/host dependency, remove DAS-04, and leave unavailable OS rows open for native acceptance.

## DAS-05 — Control opt-in local ACORN protocol servers

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04/DSH-05 companion and protected-store contracts; acceptance deferred; existing supported server lifecycle interfaces
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: inbound service lifecycle
- Outcome: Accept the implemented explicit local protocol-server lifecycle, authenticated bindings and shutdown against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: No listener before consent, bind/auth refusal, address collision, status/cancel/exit, bounded logs, redacted token and process cleanup; remote/bot prerequisites remain visible and unavailable without configuration.
- Handoff: Record accepted protocol modes and remove DAS-05.

## DAS-06 — Review and run native Rhai extensions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04/DSH-05 contracts for static review and restricted check evaluation; automation additionally needs DLW-01 reviewed mutation UI and executable-hook manifest policy; acceptance deferred
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: selected-script trust and extension-effect contract
- Trusted automation implementation: native-selected immutable source, source/arguments-bound consent, one-use selection and separate native trust confirmation now delegate to fixed `exec automation`. The full-trust effect review discloses filesystem/process/network authority and cancellation limits; staging is private and output is withheld. A real-companion inert-print fixture now verifies retained-source execution, output withholding and cancellation; the CLI print callback regression is repaired and tested. Native trust-dialog acceptance remains deferred.
- Outcome: Accept the implemented manifest-scoped Rhai evaluation and separately reviewed transactional writes against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Static and manifest fixtures, denied manifest, script/input freshness, timeout and resource limits, extension error redaction, automation refusal and confirmation, mutation preview, wrong-window denial and no script evaluation before consent.
- Handoff: Record extension policy and fixture equivalence, then remove DAS-06.

## DAS-07 — Show GitLab bot status in desktop

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-01/DSH-05 shell and credentials; the implemented authenticated bot feed (loopback-accepted 2026-12-10; see [Bot observation boundary](../index.md#bot-observation-boundary)); bot origins are configured per ad hoc private-network deployment, as confirmed by the owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop bot observation bridge and shared dashboard UI
- Outcome: Accept the implemented native bot credentials, bounded status, disconnect/stale behavior and deployment-specific connectivity against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Mock bot feed and state snapshot, unavailable/unauthorized host, reconnect, stale data, cancellation, secret redaction, and typed bridge isolation tests.
- Handoff: Record desktop connection and status evidence, remove DAS-07; the shared hosted view is already implemented and fixture-accepted.
