---
type: Epic
title: Live bot observability over SSE
description: Coordinate the GitLab bot event feed, access boundary, and desktop and browser status views.
created: "2026-11-24"
updated: "2026-12-01"
difficulty: mixed
impact: medium
package: [acorn-lib, acorn-desktop, acorn-web]
tags: [feature, gitlab, bot, sse, dashboard]
status: waiting-on-validation
execution: coordination
---

# Currency review — 2026-12-01

Scope: `GBO observation implementation/tests`, `browser and desktop bot documentation`, `ABW acceptance checklist`; overlapping history through `b8579271` and the existing uncommitted tree. Transport/authentication and hosted-web observation are implemented. This epic coordinates GBO sustained/auth acceptance and ABW-70 native/deployment acceptance; completed ABW-71 is no longer a phase or implementation blocker. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Outcome

An operator can watch current GitLab bot health and processing state in ACORN desktop, and later in the hosted browser workspace, without refreshing a page. The bot remains the source of state; GitLab ingress and durable work processing retain their existing contracts. A disconnected viewer shows stale status and obtains a fresh snapshot on reconnect. The epic is complete when the feed, its access boundary, and both client views have accepted evidence.

# Child plans

- [Live GitLab bot status feed](gitlab-bot-live-status.md) — GBO-01/02 retain sustained-client and live credential/origin acceptance for the implemented feed.
- [Browser and desktop workspace](acorn-browser-workspace/index.md) — ABW-70 retains native protected-store/dialog and deployment acceptance. Hosted-web observation is implemented and fixture-accepted; its former ABW-71 phase is pruned.

# Current coordination

November 30 implementation: the bounded authenticated feed, native protected-credential bridge and shared desktop/browser dashboard are implemented. The owner approved the breaking `/state` authentication change and exact browser-origin allowlist. Focused server, parser and browser checks pass; live-origin, credential rotation and sustained-client acceptance remain final-stage work. The Vergil deployment and callback acceptance plan remains independent.

SSE carries observation from bot to viewer. It does not replace GitLab webhook POST or polling, and it does not authorize bot controls. ABW-53 separately owns local `acornd` management. Any future GitLab bot control action needs its own typed operation, authority, and acceptance plan before it joins this epic.
