---
type: Plan
title: "Support GitHub Copilot CLI as an agent"
description: "Qualify and integrate GitHub Copilot CLI alongside Claude, Codex, and OpenCode without weakening ACP content, permission, or process boundaries."
created: "2026-12-09"
updated: "2026-12-30"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-cli, acorn-desktop]
tags: [feature, copilot, copilot-cli, github, agent, acp, desktop]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

GitHub Copilot CLI is available wherever Claude, Codex and OpenCode are. What remains is to watch it work in the Desktop app.

# Current evidence

Reviewed 2026-12-30. Copilot answers through its own `copilot --acp` in `acorn infer`, `acorn ask`, enrichment, `acorn serve assistant`, the assistant that acornd runs, MCP agent bindings, and the Desktop chat, fixes and credentials. The [acceptance record](../../crates/acorn-web/assistant/acceptance.md#github-copilot) holds the live checks on Windows, and the [hosting decision](../../crates/acorn-web/assistant/hosting-decision.md#installed-agents) says how its tools are turned off. The Desktop pickers have browser tests with a stand-in for the native side; nobody has used Copilot in the app itself. Linux and macOS are untested.

# Boundaries

- This plan does not expose Copilot's shell command execution, file-edit, extension, MCP, or authentication authority to ACORN.
- The supported path is one-shot, content-only inference. Repository mutation remains denied.
- Authentication is user-managed. ACORN may provide safe preflight guidance but must not store, prompt for, or log tokens.
- Copilot CLI release availability and protocol support are verified per Desktop release host; no source-file assumption is acceptance.

# Execution phases

## CPL-05 — Accept Copilot in the Desktop app

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DAS-01 Desktop agent review contract
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, and on acceptance the retirement of this plan and its portfolio entries
- Primary integration lock: Desktop agent selection
- Outcome: Observe Copilot in the ACORN Desktop app: agent chat, suggested fixes, the signed-out message, cancellation, and no transfer before consent.
- Focused validation: One supported Desktop host with Copilot installed and signed in; record what was seen, and open a repair phase for any defect.
- Handoff: Record the evidence, then retire this plan.
