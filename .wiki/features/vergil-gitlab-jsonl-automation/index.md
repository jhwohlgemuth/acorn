---
type: Plan
title: "Automated JSONL management with the Vergil GitLab bot"
description: "Accept the isolated Vergil GitLab bot first, then complete deferred Power Automate pilot integration and delivery acceptance."
created: "2026-10-24"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-cli, acorn-lib, acorn-schema]
tags: [vergil, gitlab, bot, jsonl, graduation, reporting, callbacks]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `Vergil operator runbook/configuration examples`, `retained callback and review contracts`, `bot/intake implementation and tests`; overlapping history through `b8579271` and the existing uncommitted tree. Generic bot observation, provisioning and reviewed callbacks are implemented, but they do not establish a running Vergil deployment. BOT authority/native boot/test-receiver/recovery/report/schedule acceptance remains; PA integration stays deferred until BOT-03. No live bot or service was contacted. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Automate the GitLab inbox lifecycle on Vergil: durable admission, conflict-safe inbox cleanup, routed review branch/MR, authorized graduation, human merge, scheduled report publication and authenticated callbacks. This plan is a later, independent GitLab track. The working SharePoint list -> downloaded snapshot -> local stage/inspect/apply/report workflow does not wait for it.

Reusable authenticated status streaming is implemented and loopback-accepted; see the browser workspace's [bot observation boundary](../acorn-browser-workspace/index.md#bot-observation-boundary). The Vergil pilot's deployment and acceptance do not wait for a desktop or hosted browser dashboard.

Supporting material: [ACRE configuration examples](configuration-examples.md), [callback schema](_assets/callback-event.schema.json), and [notification walkthrough](../powerapps-jsonl-intake/notification-walkthrough.md). Callback/bot sources and acceptance files are in `_assets/`.

# Current evidence


October 26 SharePoint-aware review against `58c22da4` plus the current working tree retained these deployment gates. Focused source checks and retained evidence do not establish new Vergil service or callback acceptance. SharePoint is now the accepted default, and the original GitLab intake/catalog flows are Off. The SharePoint route hands a downloaded local JSONL file to manual CLI ingestion; this plan does not implement an automatic SharePoint-to-GitLab or SharePoint-to-Vergil bridge.

- October 24 owner-only callback routing is saved and tested: new `mr-created`/`report-no-changes` receipts use Jason's Teams self-chat; review requests, completed artifacts and failures use email. Existing receipts keep their frozen destination. Routine replay skipped delivery; a milestone email test passed. [Walkthrough and evidence](../powerapps-jsonl-intake/notification-walkthrough.md). The manual receiver still has no authenticated external callback trigger; bot phases remain open.

- Historical code review on October 24, 2026 used `49b4700d` plus that day's intake changes. Shared `Submission::admit`, `powerautomate/jsonl.rs` durable admission, `gitlab/bot.rs` snapshot cleanup/review processing and paginated cursors are implemented. `gitlab/tests/bot.rs` covers append-cleanup races, ambiguous success, conflicting IDs, restart, storage failure and admitted-route stability. The recorded earlier local workspace validation passed 2,694 tests with 17 skipped; this documentation review did not rerun it. No retained evidence establishes a Vergil service boot or live bot acceptance.
- Durable callback IDs come from persisted keys and remain stable across retry/restart. The owner-only manual Power Automate receiver `dd1d8f67-116c-f55d-7752-7c7d322691c5` has a unique Dataverse receipt key, frozen payload/recipient and Sending/Sent tracking. Three controlled Jason emails, sequential/concurrent deduplication, payload rejection and a simulated uncertain-send hold passed. External authentication, HTTP acknowledgements and real sender lost-response/restart behavior remain unproven.
- Separate intake and Vergil project tokens exist; intake/catalog bindings are verified. The Vergil protected runtime binding and service authority remain unverified. Token references are `acorn-powerautomate-intake` and `acorn-vergil-bot`, with recorded expiry November 23, 2026; recheck expiry before deployment without exposing values.
- Pilot: GitLab `22464`, `main`, `.acorn/intake/logbook.jsonl`; initial folder `acorn`; Power Platform environment **Wohlgemuth, Jason** and recipient Jason Wohlgemuth. PA-02 is closed with intermittent cloud-connector access recorded as a [known pilot limitation](../powerapps-jsonl-intake/intake-access-decisions.md#known-limitation-and-pa-02-closure); this does not establish Vergil runtime access. Future SharePoint shared deployment is PA-12 in the [shared-deployment plan](../powerapps-jsonl-intake/shared-deployment/index.md), not a Vergil prerequisite.
- The root reporting include tracking `main` does not satisfy the pilot's immutable-template requirement. Local `report --combine` already renders a combined PDF, and normal report mode implements bounded per-project manifests, package publication and callback intents. Those paths are in `commands/report/mod.rs` and `io/api/gitlab/package.rs`; local renders do not establish scheduled publication. Live boot, ingestion/cleanup, review/merge, scheduled publication and routing acceptance remain. Full current deployment evidence is in the [runbook](../powerapps-jsonl-intake/pilot-runbook.md).

# Boundaries and dependencies

The [PA intake portfolio](../powerapps-jsonl-intake/index.md) coordinates SharePoint producer behavior; the [retained GitLab fallback plan](../powerapps-jsonl-intake/gitlab-fallback-hardening/index.md) owns Power Platform boundary/concurrency/restore evidence for that separate Off route. The [manual walkthrough](../manual-jsonl-ingestion-graduation/walkthrough.md) documents the implemented local commands and early demo. This plan consumes the same frozen envelope, canonical folder authorization and graduation contract. It does not block local stage/inspect/apply, CLI graduation or dry-run PDF generation.

The SharePoint list is an immutable receipt history, and its collected JSONL is a rebuilt snapshot, not a GitLab inbox to drain. No phase here reads, cleans up or acknowledges SharePoint rows. The future [OAuth download plan](../sharepoint-jsonl-download/index.md) provides interactive delegated capture for an operator; its device sign-in and refresh cache are not an unattended Vergil authentication design. A future bridge would need its own source ownership, durable cursor/admission, replay and acknowledgement contract before deployment. Do not stage manually applied SharePoint rows into the bot inbox or seed its database as an implied handback.

The owner-only callback receiver remains separate from the standard SharePoint app. Its Dataverse/external-auth requirements and this plan's GitLab/MR/package dependencies do not become prerequisites for standard form access or local PDFs. Keep routine save Teams notices, optional manual milestone notifications and future authenticated bot delivery distinct.

The execution order is BOT-01 → BOT-04 → BOT-05 → BOT-02/BOT-06 → BOT-07 → BOT-03, followed by the deferred PA stage. BOT-07 follows BOT-06; BOT-03 joins BOT-02 and BOT-07. New BOT-04–07 isolate the boot, intake, review/graduation and report-baseline outcomes formerly bundled with PA integration. Existing unfinished IDs are preserved. No BOT phase depends on a PA phase.

BOT-01 owns GitLab/service authority and the isolated test contract. BOT work uses a fresh approved GitLab target, isolated database/package namespace, and an approved test callback receiver with no real notification recipients. The current `options.powerAutomate` configuration namespace is reused; renaming it or adding a callback-disable mode is outside this plan refactor. Test-receiver availability and fault injection must be verified before dependent execution. Failure to resolve or deliver a callback is not evidence of a supported disabled mode.

After BOT-03, PA-03 binds the final pilot runtime and PA-04 approves/connects the real Power Automate receiver. PA-05 accepts the actual source handback; PA-06/07 accept real delivery and human graduation/merge; PA-08 publishes the pilot artifact; PA-10 accepts pilot scheduling and real receiver recovery; PA-09 closes routed acceptance. The PA stage reuses BOT evidence where revisions/configuration match and tests integration differences. It cannot be scheduled ahead of BOT completion. The test database and receipts never seed the pilot.

Manual receipts are not bot admission rows. The [handback procedure and offline rehearsal](../manual-jsonl-ingestion-graduation/handback.md) are accepted. For a GitLab inbox only, before touching a manually processed source, PA-05 must approve its actual reconciled source/index baseline using that procedure, or certify a fresh isolated fixture with no manual processing. The rehearsal does not authorize production cleanup or seed the bot database. Never run one-shot intake and the service against the same inbox concurrently. No bot self-merges; human review/merge is explicit. No gateway or public Vergil endpoint is required for GitLab polling.

The current `PowerAutomateCallbackResolver` in `crates/acorn-lib/src/io/api/powerautomate/callback.rs` resolves a protected URL into a destination with no extra headers or signer. It supplies neither an Entra bearer token nor an outbound signature, despite the generic webhook library supporting those mechanisms. Approve a sender-compatible authenticated endpoint or intermediary before PA-04; do not make a trigger public to make the demo easier. Keep the startup inbound secret local to Vergil; it is not an outbound callback signature. Preserve one durable delivery ID, durable acceptance before 2xx, safe uncertain-email reconciliation and per-channel state. An ambiguous non-idempotent email send cannot promise exactly-once delivery.

# Acceptance and validation

BOT acceptance requires an isolated authorized envelope, exact cleanup, reviewed human merge, immutable test package, scheduled replay and durable test-receiver recovery, without Power Platform access. Deferred PA acceptance additionally requires the actual pilot bindings and real Teams/email receipt semantics. Neither stage substitutes for the other.

For final pilot acceptance, one authorized envelope must yield one routed draft MR and reviewed canonical entry, exact-byte inbox cleanup, one immutable report package, and the correct durable callback outcome after replay/restart. Two authorized routes affect only their indexes; an unauthorized record affects none. Preserve rejected/unadmitted and concurrently appended bytes. Record actual flow, service, commit, merge request, package and receipt identities with secret values redacted. Reporting worker isolation remains owned by [runner-pool isolation](../../refactors/ci-runner-pools.md); target-specific ASPECT graduation remains in [sponsor highlights clarity](../sponsor-highlights-clarity.md).

Each phase is a bounded external acceptance outcome. If a code or shared template defect is discovered, add a dedicated repair phase with exact files rather than extending an operational phase. Retire only this plan after its acceptance; preserve the independent form plan and durable manual guides.

# Operator handoff

Use the [Vergil operator runbook](vergil-operator-runbook.md) after the relevant deployment gates below. Commands are procedures, not acceptance evidence.

# Execution phases

## BOT track — execute first

The next four phases are **BOT-01 → BOT-04 → BOT-05 → BOT-02**. BOT-06 can follow BOT-05 on its own review lock; final scheduling joins recovery and reporting evidence. All phases retain their external prerequisites and five-hour active-time limit.

## BOT-01 — Establish bot authority and isolated acceptance contract

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: Vergil deployment owner, GitLab review/merge authority and isolated test-receiver owner available
- Exact write set: Vergil protected runtime configuration and GitLab principal binding; isolated GitLab test target and test-receiver authority record; `.wiki/features/vergil-gitlab-jsonl-automation/bot-access-decisions.md`
- Primary integration lock: deployment approvals
- Outcome: Name owners, verify current bot credentials and branch access, and approve an isolated GitLab inbox/index/package target plus a sender-compatible test callback receiver with no Teams/email recipients. Power Automate policy and production receiver approval belong to deferred PA-04.
- Focused validation: Record dated secret references without values; recheck the recorded November 23, 2026 expiry and renew if needed. Approve fixture ownership, test-receiver access/authentication, durable receipt and fault-injection capability, and prohibit production receipt reuse. Receiver availability is an external prerequisite, not assumed evidence.
- Handoff: Release BOT-04 boot. Record the exact isolated target and receiver contract for BOT-05; no Power Platform access is required.

## BOT-04 — Prove a native ARM64 Vergil service boot

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BOT-01 GitLab/service approval; pinned ARM64 binary and protected GitLab configuration
- Exact write set: Vergil managed service definition, persistent isolated operation database and protected ACRE/runtime config without JSONL intake; `.wiki/features/vergil-gitlab-jsonl-automation/bot-boot.md`
- Primary integration lock: Vergil service
- Outcome: Run native ARM64 ACORN polling with supervision, healthy state, a successful GitLab poll and retained cursor after restart.
- Focused validation: Check architecture/version, /health, /ready and /state poll_count/last_error; restart with the same database and no --after; redact logs. Omit the Power Automate provider for this initial review-note polling boot.
- Handoff: Record service revision and GitLab access for BOT-05. Boot acceptance does not establish JSONL intake or Power Automate integration.

## BOT-05 — Accept isolated GitLab intake and test callback binding

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: BOT-04; BOT-01-approved fresh isolated inbox/index and canonical folder/member registry; approved test receiver available
- Exact write set: Isolated GitLab inbox/index/review branch; Vergil isolated source config and database; protected test-receiver binding and receipt store; `.wiki/features/vergil-gitlab-jsonl-automation/bot-intake.md`
- Primary integration lock: intake route
- Outcome: Certify a fresh fixture with no manual processing, record source/config/index digests and database ownership, stop the service and run one authorized intake run --config. Inspect durable admission, exact cleanup and any draft MR before resuming the same service/database against the isolated test receiver.
- Focused validation: Preserve UUID/digest/routing; reject unauthorized records independently of catalog membership; retain unadmitted bytes. Verify the protected callback reference resolves only to the approved test receiver, persists exact event bytes and webhook-id, and cannot send Teams/email. The existing options.powerAutomate configuration namespace remains in use; this is not a live Power Platform integration. Do not use a missing URL as a delivery-disable switch.
- Handoff: Supply the isolated baseline and draft MR to BOT-02 and BOT-06. One-shot intake does not deliver callbacks; resume the worker only after the test-receiver binding is verified. Any missing receiver capability or runtime defect blocks acceptance and needs its own bounded repair phase.

## BOT-02 — Accept append-cleanup races and restart recovery

- Status: blocked
- Validation readiness: Recovery behavior is implemented and locally tested; the remaining work is the live isolated recovery matrix after BOT-05.
- Budget: 5 active hours maximum
- Prerequisites: BOT-05; approved isolated fault fixtures
- Exact write set: BOT-01-approved isolated GitLab inbox concurrency fixtures; Vergil service/database test state; `.wiki/features/vergil-gitlab-jsonl-automation/bot-recovery.md`
- Primary integration lock: intake route
- Outcome: Prove snapshot admission and cleanup preserve concurrent append/rejection and recover after lost responses/restarts.
- Focused validation: Test before/after-cleanup response loss, changed bytes under one ID, malformed/unauthorized lines and concurrent append; immutable admission never reroutes on changed config. Inspect exact bytes and operation counts.
- Handoff: Record recovery evidence without touching production receipts or claiming producer concurrency coverage.

## BOT-06 — Accept isolated review and human graduation

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: BOT-05; named reviewer and merge authority; supported isolated graduation candidate
- Exact write set: Isolated GitLab draft MR and canonical index; Vergil isolated operation/callback database and test-receiver receipts; `.wiki/features/vergil-gitlab-jsonl-automation/bot-review-graduation.md`
- Primary integration lock: isolated pilot repository
- Outcome: Accept one correctly routed review operation after replay, a supported graduation through the polled review-note path, and explicit human approval/merge. Reuse the BOT-05 draft MR. Callback checks use only the approved test receiver.
- Focused validation: Compare the retained source, proposed entry and intake export diff/receipt; verify pagination/cursor recovery and one operation after restart. Record the authorized note and human-merged commit. An ordinary update is not a graduation candidate, and test-receiver acknowledgement is not Teams/email acceptance.
- Handoff: Supply the exact reviewed merged revision to BOT-07. Preserve isolated evidence for the later PA-06/07 integration checks.

## BOT-07 — Publish the isolated report baseline

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BOT-06; approved reporting runner isolation (RUN-04/05 evidence or an equivalent approved isolated setup); usable shared template
- Exact write set: Isolated GitLab reporting include and generic test package; protected test-receiver reporting binding; `.wiki/features/vergil-gitlab-jsonl-automation/bot-report-baseline.md`
- Primary integration lock: scheduled artifact publication
- Outcome: Pin the shared reporting include to an immutable revision and publish one report package from the exact isolated merged source. Direct artifact callbacks exclusively to the approved test receiver.
- Focused validation: Compare a local dry-run at a fixed commit/cutoff with published manifest/PDF/checksum/package and durable test receipt. Keep fixture output out of real sponsor packages. A publication or callback error is a failed acceptance, not a successful callback-free run.
- Handoff: Supply immutable package and template evidence to BOT-03. Shared-template defects require a separate bounded repair phase; production pilot publication remains deferred PA-08.

## BOT-03 — Accept isolated scheduling and callback recovery

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: BOT-02, BOT-07; approved isolated schedule owner and protected reporting variables; fault-capable test receiver
- Exact write set: Isolated GitLab protected reporting schedule and package replay fixtures; Vergil isolated callback queue and test-receiver receipts; `.wiki/features/vergil-gitlab-jsonl-automation/scheduled-replay.md`
- Primary integration lock: scheduled artifact publication
- Outcome: Activate the isolated schedule and prove repeated publication and callback delivery have no duplicate accepted effect at the test receiver. This closes the BOT track without calling Power Automate or sending Teams/email.
- Focused validation: Inspect package count, unchanged/report-no-changes behavior, persisted webhook-id through sender restart/lost HTTP response, and durable test-receiver acknowledgement/deduplication. Preserve exact payloads across retries. Test-receiver success does not establish connector delivery or uncertain-email recovery.
- Handoff: Record isolated schedule/replay evidence and the complete BOT acceptance baseline. Only then release the deferred PA integration stage; retire the full plan only after PA-09.

## Deferred PA integration — execute after BOT-03

Every PA phase below is deferred until BOT acceptance. PA-03 and PA-04 can then proceed independently; PA-05 follows PA-03, PA-06 joins PA-05 and PA-04, and PA-07 → PA-08 → PA-10 → PA-09 complete the pilot. New PA-10 retains real receiver schedule/recovery acceptance separately from the isolated BOT-03 evidence and the bounded PA-09 routing phase. These are integration and changed-binding checks, not a second implementation of the BOT runtime.

## PA-03 — Bind the accepted bot to the deferred pilot runtime

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: BOT-03; approved pilot target and protected runtime binding
- Exact write set: Vergil pilot service/environment and persistent pilot database; `.wiki/features/vergil-gitlab-jsonl-automation/vergil-boot.md`
- Primary integration lock: Vergil service
- Outcome: Apply the accepted BOT-04 service recipe to the final pilot target and record configuration differences from the isolated BOT baseline. Keep intake and external callbacks disabled until their respective PA gates pass.
- Focused validation: Verify pilot project access, health/readiness, polling and durable cursor restart. Reuse identical binary/supervisor evidence; repeat only checks affected by target, credential, database or configuration changes. Do not transplant test admissions into the pilot database.
- Handoff: Release PA-05 pilot baseline acceptance. PA-04 may proceed independently after BOT-03.

## PA-04 — Connect the authenticated external callback receiver

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: BOT-03; callback authentication/policy authority and existing manual receiver/ledger available
- Exact write set: pilot callback flow HTTP trigger and response contract; protected `POWER_AUTOMATE_CALLBACK_URL` and approved auth references; `.wiki/features/vergil-gitlab-jsonl-automation/callback-integration.md`
- Primary integration lock: Power Automate credentials
- Outcome: Approve the exact sender-compatible external authentication/intermediary contract and recipient/store bindings, then connect the implemented receipt and Teams/email receiver using webhook-id and exact event bytes. Do not assume Entra bearer/signing support in the current resolver. Missing authentication support requires a separate bounded implementation phase before integration.
- Focused validation: Reject unauthorized requests; validate all five event shapes; durable receipt before 2xx; exact replay after lost response/flow restart; one recorded send or explicit uncertain-send hold; verify run-history redaction and preserve recipients.
- Handoff: Supply only protected endpoint references and delivery acceptance evidence; any sender-auth implementation gap needs a separate bounded phase.

## PA-05 — Accept one-shot JSONL admission on Vergil

- Status: blocked
- Validation readiness: Admission and cleanup are implemented. Live acceptance requires PA-03 and approval of the actual reconciled baseline or fresh isolated fixture.
- Budget: 5 active hours maximum
- Prerequisites: PA-03; owner-approved actual pilot source/index baseline using the [verified handback procedure](../manual-jsonl-ingestion-graduation/handback.md), or certified fresh pilot inbox; approved canonical folder/member registry
- Exact write set: Vergil JSONL source config and persistent database; pilot project `22464` isolated inbox/index baseline and resulting review branch/draft MR; `.wiki/features/vergil-gitlab-jsonl-automation/vergil-intake.md`
- Primary integration lock: intake route
- Outcome: Record the actual source/index/config commits and digests, reconciliation approval or fresh-fixture certificate, and worker/database owner. Stop the service and run one authorized `acorn intake run --config` against the owned GitLab snapshot (never the SharePoint list/export), prove durable admission and exact cleanup, and inspect any resulting draft MR before resuming that service/database. This command also executes bounded review work; it is not an admission-only switch.
- Focused validation: Preserve UUID/digest/routing, validate authorization independently of catalog membership, inspect exact admitted bytes and queued review operation, confirm nonadmitted lines remain. Do not configure unaccepted callback delivery.
- Handoff: Freeze pilot source/config/service revisions and any review branch/MR plus queued callback IDs for PA-06. BOT-02 already owns isolated recovery evidence; rerun only cases invalidated by pilot differences. The one-shot command does not run the callback worker; do not resume pilot callback delivery until PA-04 is accepted. Never copy isolated test admissions into the pilot database.

## PA-06 — Accept duplicate-safe review and callback delivery

- Status: blocked
- Validation readiness: Review operations and durable callback intents are implemented; end-to-end acceptance waits for PA-05 and the external callback integration in PA-04.
- Budget: 5 active hours maximum
- Prerequisites: PA-05, PA-04; authorized isolated submission and review authority
- Exact write set: pilot project `22464` bot review branch and draft merge request; Vergil operation/callback database; `.wiki/features/vergil-gitlab-jsonl-automation/bot-review.md`
- Primary integration lock: isolated pilot repository
- Outcome: Inspect the draft MR and callback intents produced by PA-05, then prove exactly one correctly routed review operation and accepted callback outcome after replay. Create a fresh isolated fixture only if the earlier run did not produce review work.
- Focused validation: Inspect receipt, admission ID, exact-record cleanup, branch/index path, proposed entry, `acorn intake export` diff/receipt and callback; restart/replay preserves one operation.
- Handoff: Hand the exact MR and source evidence to the authorized human reviewer.

## PA-07 — Graduate and merge the reviewed entry

- Status: blocked
- Validation readiness: The supported graduation path is implemented; live review-note acceptance and human-approved merge wait for PA-06 and the named reviewer.
- Budget: 5 active hours maximum
- Prerequisites: PA-06; named human reviewer and merge authority available
- Exact write set: pilot project `22464` reviewed merge request and `acorn/index.json`; `.wiki/features/vergil-gitlab-jsonl-automation/bot-graduation.md`
- Primary integration lock: pilot merge request
- Outcome: Accept a supported graduation through the polled review-note path and complete human approval/merge.
- Focused validation: Confirm authorized note through pagination/cursor recovery; compare selected candidate, retained source and canonical diff; record exact human-merged commit. Do not treat an ordinary update as a graduation candidate.
- Handoff: Supply the reviewed merged revision to reporting; preserve manual/automated graduation distinctions.

## PA-08 — Publish the single-project pilot artifact

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: PA-07, PA-04; approved reporting runner isolation (RUN-04/05 evidence or an equivalent approved pilot setup) and existing template usable
- Exact write set: project `22464` reporting include in `.gitlab-ci.yml`; generic package `acorn-automated-artifacts`; `.wiki/features/vergil-gitlab-jsonl-automation/bot-report.md`
- Primary integration lock: scheduled artifact publication
- Outcome: Pin the shared reporting include to an immutable revision and publish one report package plus artifact-ready callback from the exact merged source.
- Focused validation: Compare local dry-run at fixed commit/cutoff with published manifest/PDF/checksum/package and callback receipt; keep TEST ONLY data out of real sponsor output. Unexpected shared-template defects need their own repair.
- Handoff: Record immutable pilot artifact evidence. Reuse the BOT-07/BOT-03 reporting and schedule recipes; PA-10 accepts the actual pilot schedule and real receiver recovery.

## PA-10 — Accept pilot scheduling and real callback recovery

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: PA-08; approved pilot schedule owner and protected variables; real receiver fault-injection authority
- Exact write set: Project `22464` protected reporting schedule and replay fixtures; Vergil pilot callback queue and Power Automate receipt ledger; `.wiki/features/vergil-gitlab-jsonl-automation/pilot-scheduled-replay.md`
- Primary integration lock: scheduled artifact publication
- Outcome: Apply the accepted BOT-03 schedule/replay recipe to the actual pilot and real receiver, validating only changed bindings and connector delivery semantics.
- Focused validation: Verify package count, unchanged/report-no-changes behavior, stable webhook-id after sender restart/lost HTTP response, and actual per-channel receipt state. Hold uncertain email for reconciliation; test-receiver evidence cannot substitute for real delivery evidence.
- Handoff: Record pilot cadence, ownership and recovery evidence for PA-09. Unavailable fault injection remains a blocker; defects require a separate bounded repair phase.

## PA-09 — Validate routed automation and retire the bot plan

- Status: blocked
- Validation readiness: Routing, scheduling and durable delivery exist; final live acceptance uses the real pilot receiver after PA-10, separately from isolated BOT evidence.
- Budget: 5 active hours maximum
- Prerequisites: PA-10; two authorized pilot routes and one unauthorized fixture; all BOT evidence retained
- Exact write set: Project `22464` isolated ACRE registry and routed indexes; `.wiki/features/vergil-gitlab-jsonl-automation/bot-operations.md`; this plan and portfolio index/network/lane entries
- Primary integration lock: Power Automate operational record
- Outcome: Accept routed end-to-end behavior for two authorized routes and unauthorized no-write behavior; preserve the durable operator record and retire only this plan.
- Focused validation: Inspect routed diffs, preserved rejected bytes, admission/cleanup, human review/merge, immutable artifacts and real callback receipts. Reference the accepted PA-10 schedule/recovery evidence. Verify handback/reset, internal links and wiki validation.
- Handoff: Remove this plan and its portfolio entries after preserving evidence. Independent form/shared-deployment and manual work retain their own lifecycle.
