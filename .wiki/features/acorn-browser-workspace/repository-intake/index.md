---
type: Plan
title: "Accept consented repository intake and integration provisioning"
description: "Accept the implemented repository downloads, reviewed transfers, intake, SQLite admission, callback delivery and integration provisioning under explicit consent."
created: "2026-12-21"
updated: "2026-12-21"
difficulty: high
impact: high
package: [acorn-desktop, acorn-web, acorn-host, acorn-cli]
tags: [feature, desktop, intake, gitlab, consent, acceptance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

Accept the implemented repository downloads, reviewed transfers, intake, SQLite admission, callback delivery and integration provisioning under explicit consent. This plan is a child of the [Browser Workspace](../index.md) Epic (`E-BWS`). Its phases were split from the former single ABW plan on 2026-12-21 and keep their outcomes, write sets and validation.

# Boundaries

Follow the Epic's [acceptance references and boundaries](../index.md#acceptance-references-and-boundaries). Report worksheet failures with the [check IDs](../acceptance-reference.md) and open a bounded repair phase here for any defect rather than claiming an unchecked pass. Needle work stays [indefinitely deferred](../index.md#indefinitely-deferred-needle-work).

# Execution phases

## DRI-01 — Add consented repository and intake workflows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-05 scoped credentials and DSH-04 companion contracts; acceptance deferred; configured sources required only for actual remote operations
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: desktop source and network authority
- November 30 callback follow-up: owner-approved exact-selection delivery is implemented and under verification. Read-only existing-SQLite preview, scoped protected callback URLs, digest-bound selection, atomic claims/receipts, stop-on-failure and offline interruption receipt lookup now span CLI, host, native IPC and desktop controls. Live configured-target acceptance remains deferred; remote polling/run is separate and has a [reviewed capture/admission proposal](../intake-polling-contract.md) approved by the owner on November 30.
- Remote discovery follow-up: bounded public DOE CODE project/people/organization searches now use the existing CLI with organization filtering, explicit manual pages, source-bound consent and report Save. Two host refusal/command fixtures and actual CLI offline argument validation pass. Reviewed DOI/arXiv/Handle/ISNI/ORCID/RAiD/ROR/SWHID resolution is now implemented as a separate bounded follow-up, including fixed-origin protected ORCID/RAiD profiles, exact-list validation, credential-echo refusal and explicit report Save. Five host resolver tests and frontend extraction tests pass. Discovery/resolution and DOE CODE reports now include opt-in partial project drafts using the existing identity grouping and lossless RAD mapping. Source-evidence review precedes explicit Add/Save; Add selects the new editor content and preserves existing files. `gather --drafts` requires disabled database persistence and leaves ordinary report output unchanged. Two library projection tests, one real CLI boundary fixture and one real native captured-document fixture pass. Complete and validate drafts before selected-RAD enrichment or reviewed intake; custom RAiD service points remain outside the lookup adapter. A separate native-selected SQLite admission flow now previews canonical candidate merging without writes and requires a one-use exact review before transactional admission; ambiguous matches, trigger-bearing tables and stale proposals are refused. Loaded repository diagnostics are implemented under DLW-04. No live provider requests were performed.
- Outcome: Accept the implemented repository downloads, reviewed transfers, remote intake, SQLite admission, graduation and exact reviewed callback delivery against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Offline, private/public source, wrong-host token, redirect, cancellation, partial download, input/output bounds and CLI-equivalent fixture outcomes; consent shown before network access.
- Handoff: Record provider and offline evidence, remove DRI-01, and make DAS-03 ready.

## DRI-02 — Provision native integration resources

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Implemented DSH-04/DSH-05 contracts; configured GitLab/container prerequisites and target authorization only when actually applying external changes
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: integration provisioning and external mutation consent
- Secret creation: native-only OS-random 256-bit tokens are implemented for scoped Endpoint/Daemon profiles, with consent, no replacement and status-only responses. No token file or external service is configured.
- Bot prerequisite: explicit CLI host binds now preserve the requested interface in Docker port publication, including localhost. No container was launched; the desktop adapter now uses explicit loopback publication.
- Runner setup: typed native plan and consent-bound GitLab project runner creation are implemented through fixed Docker CLI arguments and exact-origin protected credentials. Preview has no side effects; apply discloses persistent directories, socket authority, cancellation limits and partial failures. No runner or container was created during implementation.
- Bot setup: native JSON configuration and parent-folder selection retain an exact review; a pinned image, project, GitLab profile and separate loopback observation profile are required. Apply consumes the review, reconfirms trust natively, verifies unchanged source, writes a private permanent snapshot and invokes fixed detached Docker delivery in the reviewed polling, webhook or hybrid mode. The plan discloses image pulling, credential visibility to Docker administrators, named-volume reuse, handler effects and partial-failure persistence. Webhook/hybrid modes now review a canonical HTTPS receiver, separate protected legacy/signing profiles and optional project webhook registration. The listener stays loopback-only; an owner-managed HTTPS proxy is required. Six host provisioning/ownership fixtures and native/WASM Clippy pass. Remote Docker contexts now have native endpoint/fingerprint review, verified configuration-volume staging through a stopped credential-free helper, read-only volume delivery and context-bound immutable container ownership. Start rechecks copied configuration; changed contexts and insecure transports are refused. A deployment-specific HTTPS observation origin supports private networks. No container was started. Three provisioning fixtures, the CLI observation-token forwarding fixture and immutable-ID ownership/refusal tests pass; native Docker acceptance remains open.
- Outcome: Accept the implemented integration provisioning, including context-bound remote Docker volume/container ownership against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: CLI-equivalent generated artifacts, absent Docker/GitLab, wrong-host credential, refused deployment, idempotent retry, secret redaction, clipboard failure, cancellation and no network or container action before consent.
- Handoff: Record per-resource outcome and prerequisite evidence, then remove DRI-02.
