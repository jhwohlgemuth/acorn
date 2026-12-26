---
type: Plan
title: "Support GitHub Copilot CLI as an agent"
description: "Qualify and integrate GitHub Copilot CLI alongside Claude, Codex, and OpenCode without weakening ACP content, permission, or process boundaries."
created: "2026-12-09"
updated: "2026-12-25"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-cli, acorn-desktop]
tags: [feature, copilot, copilot-cli, github, agent, acp, desktop]
status: ready
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: existing Claude, Codex, and OpenCode ACP profiles, software identity/probe registry, Desktop agent selection, fixed permission policy, and generic ask-executor contract. Copilot CLI is not represented in `Software`, `Harness`, ACP launch profiles, installation preflight, or Desktop agent selection. Its actual protocol, noninteractive flags, authentication, version command, model advertisement, session modes, and permission semantics are unresolved and must be verified before implementation.

# Assistant service addition - 2026-12-25

The owner wants Copilot in Oakley's assistant service soon after Claude, Codex and OpenCode, which the [hosting decision](../../crates/acorn-web/assistant/hosting-decision.md#installed-agents) describes. Three facts change this plan:

- The Windows 11 host has GitHub Copilot CLI 1.0.120, and its help lists a native `--acp` option. CPL-01 can qualify that directly; its handshake has not been tried.
- The same help lists `--available-tools`, `--excluded-tools`, `--deny-tool`, `--disable-builtin-mcps`, `--no-custom-instructions` and `--additional-mcp-config`. CPL-01 must show that they leave the model no tool in `--acp` mode, by asking it to read a planted file. Denying permission requests is not enough, because some agents read files without asking.
- The service's agent list is closed: `AssistantAgent` in `crates/acorn-acre/src/assistant/`. CPL-04 adds Copilot there once CPL-03 gives it an `AgentProfile::CONTENT_ONLY` profile, and CPL-05 adds it to Oakley's setup.

# Goal

Expose one supported GitHub Copilot CLI profile through ACORN's existing bounded inference route, with the same explicit consent, offline policy, model/capability negotiation, mutation denial, selected-context limits, cancellation, and provenance as other agents.

# Boundaries

- Do not assume the standalone `copilot` command implements ACP.
- If native ACP is unsupported, qualify the smallest maintained ACP adapter or a read-only command adapter; do not launch an arbitrary interactive terminal session from agent text.
- This plan does not expose Copilot's shell command execution, file-edit, extension, MCP, or authentication authority to ACORN.
- The first supported path is one-shot, content-only inference. Repository mutation remains denied.
- Authentication is user-managed. ACORN may provide safe preflight guidance but must not store, prompt for, or log tokens.
- Copilot CLI release availability and protocol support are verified per Desktop release host; no source-file assumption is acceptance.

# Execution phases

## CPL-01 — Qualify the Copilot CLI transport

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: an installed or explicitly qualified Copilot CLI host, plus current official documentation or a pinned adapter release
- Exact write set: `crates/acorn-lib/src/io/acp/copilot-qualification.md` (new), `tests/fixtures/acp/copilot/README.md` (new), `.wiki/features/copilot-cli-agent.md`
- Primary integration lock: Copilot CLI protocol qualification
- Outcome: Verify executable identity, install/version/auth commands, native ACP status or adapter, initialize handshake, capability/model advertisement, noninteractive invocation, prompt/context transport, permission behavior, cancellation, and session termination. Record unsupported behaviors explicitly.
- Focused validation: Read-only version/install probe and protocol fixture; no prompt or repository mutation is accepted as qualification.
- Handoff: Select one bounded transport or mark CPL-02 blocked. Record exact executable, arguments, version syntax, authentication guidance, and permission limits.

## CPL-02 — Add software and harness identity

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CPL-01 fixed executable and display identity
- Exact write set: `crates/acorn-schema/src/software.rs`, `crates/acorn-schema/src/software/tests.rs` (new), `crates/acorn-schema/src/agent/mod.rs`, `crates/acorn-schema/src/agent/tests/mod.rs`
- Primary integration lock: software and harness schema
- Outcome: Add GitHub Copilot CLI to probe, software, and harness identities without changing existing Claude, Codex, or OpenCode parsing.
- Focused validation: Display, command, string parse, catalog, serialization, and compatibility tests.
- Handoff: Freeze the stable identity and make CPL-03 eligible.

## CPL-03 — Add the bounded launch profile

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CPL-01 transport and CPL-02 identity
- Exact write set: `crates/acorn-lib/src/io/acp/mod.rs`, `crates/acorn-lib/src/io/acp/client.rs`, `crates/acorn-lib/src/io/acp/installation.rs`, `crates/acorn-lib/src/io/acp/tests.rs`
- Primary integration lock: ACP agent profile
- Outcome: Add immutable Copilot process configuration, fixed arguments/environment, installation/version preflight, session policy, permission denial, timeout, and redacted failure guidance.
- Focused validation: Fake Copilot handshake, wrong model, missing executable, invalid auth/init, permission request, timeout, cancellation, malformed output, and secret-free diagnostics.
- Handoff: Freeze a one-shot read-only profile and make CPL-04 eligible.

## CPL-04 — Expose Copilot in configured inference

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CPL-03
- Exact write set: `crates/acorn-host/src/command/agent/mod.rs`, `crates/acorn-host/src/command/agent/tests.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/main.rs`, `crates/acorn-acre/src/assistant/`, `crates/acorn-cli/src/commands/serve/assistant/agent/`, `crates/acorn-daemon/src/assistant/mod.rs`, `CommandLineHelp.md`, `completions/`
- Primary integration lock: CLI inference agent selection
- Outcome: Let explicit Copilot selection reach the fixed profile through existing CLI, assistant service and host contracts while preserving explicit provider configuration, offline behavior, and no-fallback rules.
- Focused validation: Select, reject unknown agent, offline behavior, timeout, consent, no model auto-selection, and Desktop/CLI provenance parity.
- Handoff: Publish the configured CLI route and make CPL-05 eligible.

## CPL-05 — Add Desktop agent selection and acceptance

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CPL-04; DAS-01 Desktop agent review contract
- Exact write set: `crates/acorn-web/src/desktop_chat/`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-desktop/src/commands/agent.rs`, `crates/acorn-desktop/src/commands/tests.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`
- Primary integration lock: Desktop agent selection
- Outcome: Show Copilot alongside Claude, Codex, OpenCode, and endpoints; disclose installation/auth readiness, selected model/capabilities, sharing scope, cancellation, and read-only policy. Do not auto-install or change a repository.
- Focused validation: Browser/desktop selection, unavailable/auth-required states, consent, output rendering, cancellation, no source transfer before consent, and native parity.
- Handoff: Record observed host/profile evidence and make CPL-06 eligible.

## CPL-06 — Document support and retire

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CPL-05 accepted on at least one supported Desktop host and a functioning CLI environment
- Exact write set: `README.md`, `docs/src/inference/README.md`, `docs/src/inference/copilot-cli.md` (new), `docs/src/SUMMARY.md`, `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `.wiki/features/copilot-cli-agent.md`, `.wiki/features/index.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Copilot agent release gate
- Outcome: Publish installation/authentication, exact supported transport, known limits, policy, and evidence matrix without claiming unavailable platforms or mutation authority.
- Focused validation: Focused/full tests, portability, CLI help, Desktop/CLI smoke, documentation links, wiki validator, and diff check.
- Handoff: Preserve support details in inference/Desktop docs, then retire this plan and its portfolio entries.
