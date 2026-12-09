# December 7 monthly review automation

Scope: the Wohlgemuth, Jason environment `221f44a6-1468-ea4e-b93d-cd52f1723079`. Intake and review stay manual. Batch creation, reminders, finalization and the approved-logbook export run on schedules. This is an installation and smoke-test record, not release or cutover acceptance. PA-40C (participant reviewer read/save) and PA-40D (non-finalizer denial) remain open.

## Cycle

Each batch holds one calendar month in Eastern time, using the half-open window `[month start, next month start)`. If an earlier batch already covers part of the month, the window starts at that batch's `PeriodEndUtc`. So the first monthly batch, created January 1, 2027, starts at batch 17's end: `2026-12-07T23:00:00Z`.

| Ref | Flow | ID | Recurrence (Eastern) | Behavior |
|---|---|---|---|---|
| F33 | [PROD] ACORN Review - Create Monthly Batch | `85e1a7a1-1d81-47c1-8989-01db29df40c8` | Month, start 2027-01-01 02:00 | Creates and fills last month's batch from PA31. Messages group 42 in Teams. Skips a month with no receipts or one already covered. |
| F34 | [PROD] ACORN Review - Send Review Reminder | `969f3de4-679e-4f63-9077-b2f706b9df0e` | Month, start 2026-12-10 09:00 | Messages group 42 about Ready batches with open items. |
| F35 | [PROD] ACORN Review - Finalize Monthly Batch | `c2fc27dd-f925-4e52-b81a-bb621d6d8e4d` | Day, start 2026-12-08 03:00 | Picks the due Ready batch with the earliest period end. Due means created before the current month, or any batch from the 15th onward. If every item is decided, it prepares and finalizes the batch, then messages groups 42 and 43. Otherwise it messages group 42 and retries the next day. |
| F22 | [PROD] ACORN Export - Build Approved Logbook | `6f74ecff-bfcd-4377-afdf-39b03b4beff1` | Day, start 2026-12-08 04:30 | Existing exporter. The recurrence was changed from a 2070 start, and the flow was turned On. |

F34 and F35 ignore batches whose `PeriodStartUtc` is before `2026-11-13T16:00:00Z`, which excludes fixtures, acceptance batches and stale batch 9. An item is decided when it is `Valid` and either approved, or excluded with a reason. The flow diagrams are in [diagrams/](diagrams/). The source is `.pikchr`, and `render.sh` regenerates the SVGs.

## Build and import

`python3 build-schedules.py` writes the three `review-*.zip` legacy packages and a `*.definition.json` beside each. They embed the accepted create, fill, prepare and finalize graphs:

- `sources/create-batch-pa40-pa31.zip`
- `../acceptance/materializer-pa40-pa31-verified.zip`
- `../acceptance/prepare-pa40-pa31.zip`
- `../acceptance/finalize-pa40-unchanged-guard.zip`

The script makes these rewrites:

- The caller check uses the run identity from `_api/web/currentuser`. The flows run as the owner, who must remain in groups 42 and 43.
- Power Apps trigger inputs become stage Composes.
- Responses become Composes.

`validate()` checks references, `runAfter` siblings, variable declarations and nesting depth.

The packages were imported with **Import Package (Legacy)**, using the owner's SharePoint and Teams connections. To change the logic, edit the script, rebuild, and re-import with **Update**. A hand-edit in the designer will be lost on the next rebuild. Recurrence edits in the designer are safe, but mirror them in `RECURRENCE`.

The first import failed with “nested at level '9' which exceeds the maximum nesting limit of '8'.” Power Automate counts top-level actions as level 0. The fix was to inline each stage at the top level instead of wrapping it in a Scope, and to express guards as `If` blocks whose else branch ends in `Terminate` (Succeeded). `MAX_DEPTH = 9` in the script uses a count where the top level is 1.

## Smoke evidence

| Flow | Run | Result |
|---|---|---|
| F33 | `08584049177218583114406503247CU06` | Succeeded. `Has_new_month` took its skip branch: December is not complete yet. No batch was created. |
| F35 | `08584049164507233087154689754CU11` | Succeeded. `Has_due_batch` took its skip branch: batch 17 was created in the current month and it is before the 15th. Nothing was finalized. |
| F34 | not run | A manual run would message a participant. The first scheduled run is December 10. |
| F22 | not run | The first scheduled run is December 8, 04:30. |

Run inputs and outputs are hidden by secure-data settings, so each path was read from the run diagram.

## Naming

On December 7, all 32 existing flows were renamed to `[STAGE] ACORN <Area> - <Verb> <Object>`, and the three new flows were named the same way. [flow-names.json](flow-names.json) maps each old name to its current name by flow ID (F01–F35). IDs and connections are unchanged. Older wiki records keep the names that were current when they were written.

Later that day the stages were settled. Every live resource now carries one of these tags:

| Tag | Meaning |
|---|---|
| [PROD] | Part of the current intake and review workflow. Was [BETA]. |
| [ARCHIVE] | The retired SharePoint intake route (F02–F08 and its app and lists). Kept for its history; nothing new writes to it. |
| [PREMIUM] | The GitLab route, which needs a premium licence. |
| [TEST] | Owner experiments. |

Seven flows had no part in either route: F17, F21, F23, F24, F25, F26 and F27. Each was exported as a legacy package to the owner's Downloads folder, then deleted. On December 8 the owner asked to keep the two GitLab syncs, so F25 and F26 were re-imported from their packages as [PREMIUM] flows with new IDs (see `flow-names.json`). Both are Off, and their configuration still keeps every write gate false. Six test lists (PA19 Receipts and Projects; PA24 Exports, Projects and Receipts; Review Source Fixtures) were sent to the site recycle bin, and the unused exporter group 44 was removed.

### Current resources

| Kind | Name |
|---|---|
| Apps | [PROD] Sponsor Highlights Intake; [PROD] Sponsor Highlights Review; [PROD] Sponsor Highlights UI (component library); [ARCHIVE] Highlights Intake; [PREMIUM] Highlights Intake |
| Groups | 42 (PROD) Sponsor Highlights Reviewers; 43 (PROD) Sponsor Highlights Finalizers. SharePoint does not allow brackets in group names. |
| [PROD] lists | Sponsor Highlights Receipts, Receipt Files, Projects, Review Batches, Review Items, Summary Queue, Approved Projections, Collected Export, Coverage, Months |
| [ARCHIVE] lists | Sponsor Highlights Intake, Exports, Guides |

F05 feeds the Monthly Project Coverage dashboard. Since December 8 it counts receipts from both the [PROD] Receipts list and the [ARCHIVE] Intake list, and it addresses every list by GUID. See [project coverage](../../../../project-coverage.md#current-state--december-8-2026).

Only titles changed. The URLs still contain the old names, for example `/Lists/PA31 TEST ONLY Receipts` and `/Sponsor Highlights Approved Projections TEST ONLY`, because flows write to those paths and approved batches store paths under them. Changing the URLs is a separate migration: see the [storage URL migration plan](../../../../storage-url-migration/index.md).

Review fixture batches 5 and 6 still show as Ready. Their source list, Review Source Fixtures, is now in the recycle bin, and F34 and F35 already ignore both batches.
