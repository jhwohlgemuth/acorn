---
type: Plan
title: "Remove TEST ONLY from Sponsor Highlights storage URLs"
description: "Move the seven [PROD] Sponsor Highlights lists and libraries to clean URLs without breaking flows, stored links or frozen approved files."
created: "2026-12-07"
updated: "2026-12-07"
difficulty: medium
impact: high
package: [power-platform, sharepoint]
tags: [sharepoint, powerautomate, migration, naming, approval]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

On December 7, 2026, every resource in the Sponsor Highlights workflow got a `[PROD]`, `[ARCHIVE]`, `[PREMIUM]` or `[TEST]` title ([naming record](../_assets/sharepoint/intake-approval/automation/README.md#naming)). Only titles changed. Seven [PROD] stores still have URLs from the test era, and those URLs show up in browser links, stored receipt links and flow file paths.

This plan is done when each store below is served at its target URL, every [PROD] flow reads and writes there, stored links resolve, and docs name the new paths. List GUIDs, item IDs, frozen file bytes and permissions stay unchanged.

| Store (current title) | Kind | GUID | Current URL | Proposed URL |
|---|---|---|---|---|
| [PROD] Sponsor Highlights Receipts | list | `31a7f178-6729-4252-a2bc-e06a07838f5c` | `/Lists/PA31 TEST ONLY Receipts` | `/Lists/SponsorHighlightsReceipts` |
| [PROD] Sponsor Highlights Review Batches | list, unique perms | `2f405310-4681-40db-99ff-1bafd4b90676` | `/Lists/Sponsor Highlights Review Batches TEST ONLY` | `/Lists/SponsorHighlightsReviewBatches` |
| [PROD] Sponsor Highlights Review Items | list, unique perms, 5,131 rows | `47c8f476-1a5e-4658-9380-39bec3671a24` | `/Lists/Sponsor Highlights Review Items TEST ONLY` | `/Lists/SponsorHighlightsReviewItems` |
| [PROD] Sponsor Highlights Summary Queue | list | `442cdec0-52b9-4f24-97b6-092961312c41` | `/Lists/BETA Sponsor Highlights Summary Queue` | `/Lists/SponsorHighlightsSummaryQueue` |
| [PROD] Sponsor Highlights Receipt Files | library | `03074b27-a5e9-4c22-8fd4-0bd991a11a79` | `/PA19 TEST ONLY JSONL` | `/SponsorHighlightsReceiptFiles` |
| [PROD] Sponsor Highlights Approved Projections | library, unique perms | `edd3f80a-8925-45df-aed5-1ea444ad6f02` | `/Sponsor Highlights Approved Projections TEST ONLY` | `/SponsorHighlightsApprovedProjections` |
| [PROD] Sponsor Highlights Collected Export | library | `eb4f8f0a-46f0-4711-88e3-1156ed3835eb` | `/Sponsor Highlights Collected Export TEST ONLY` | `/SponsorHighlightsCollectedExport` |

`/Lists/Sponsor Highlights Projects Pilot` has no TEST ONLY or BETA in it and is out of scope. [ARCHIVE] stores keep their URLs.

# Current evidence (2026-12-07)

Read-only REST checks on the Research Enablement site and inspection of the retained flow definitions found:

- **Lists are addressed by GUID.** The rebuilt F33, F34 and F35 definitions (`../_assets/sharepoint/intake-approval/automation/review-*.definition.json`) use `table` GUIDs only: batches `2f405310…`, items `47c8f476…`, receipts `31a7f178…`, approved library `edd3f80a…`. Moving a list's root folder breaks these actions only if it changes the GUID, which URL-02 must rule out.
- **Libraries are addressed by path.** F35 builds `folderPath` from `/Sponsor Highlights Approved Projections TEST ONLY/Pending/…` and `/Approved/…`. The F22 exporter (`exporter/generated-definition.json`, built from `exporter/export-contract.json` by `exporter/build-package.py`) reads and writes `/Sponsor Highlights Collected Export TEST ONLY/logbook.jsonl` and `baseline.jsonl`, and reads `…Approved Projections TEST ONLY/Approved/<batch>`. The F35 paths come from the embedded `acceptance/finalize-pa40-unchanged-guard.zip` and `prepare-pa40-pa31.zip`, not from a literal in `build-schedules.py`.
- **Stored links:** all 37 receipt rows store `ExportFileUrl` as an absolute URL under `/PA19%20TEST%20ONLY%20JSONL/<uuid>.jsonl`. Review Batches stores no path containing TEST ONLY. Review Items (latest 200) and Projects have no hits. The TEST ONLY matches in Summary Queue and receipt `Summary` are text people submitted, not paths.
- **Dashboard formatters:** the four coverage view formatters (built by `_assets/project-coverage/build_views.py`) link production receipts to `/Lists/PA31%20TEST%20ONLY%20Receipts/DispForm.aspx`. F05 itself reads every list by GUID.
- **No page or navigation links:** Site Pages content and Quick Launch contain no TEST ONLY, PA19, PA31 or BETA URL.
- **Not yet inspected:** the live definitions of F09, F13–F16, F18–F20 and F22, and whether A02 or A03 hold a literal URL. F09 writes receipt files and `ExportFileUrl`, so it must have a path to the PA19 library.
- **Unresolved:** whether SharePoint Online's root-folder `MoveTo` keeps the GUID, items, versions and unique permissions for a *list*, and whether the old URL redirects. For libraries it is the usual rename method, but this tenant hasn't been tested.

# Decisions needed before cutover

1. **Target URLs.** The table proposes names with no spaces, so links don't carry `%20`. The owner may choose others; URL-03 and later need the final names.
2. **Rewrite stored `ExportFileUrl`.** Recommended: rewrite the 37 values in place, because receipts treat the file bytes as immutable but the URL is just a pointer. The alternative is to leave old links broken. F09 exact-replay checks must not compare this field; URL-01 confirms that.
3. **Freeze window.** Pick a window with no scheduled runs: F33 runs on the 1st at 02:00, F35 daily at 03:00, F22 daily at 04:30, and F34 on the 10th at 09:00 (all Eastern). Contributors (F09) and reviewers (F10–F15) need notice of a short outage. Mid-month on a weekday between 05:00 and 08:00 works if no batch is mid-finalize.

# Boundaries

- Keep list and library GUIDs, item IDs, version history, frozen Approved bytes, manifests and unique permission scopes. Never copy-and-recreate a store unless URL-02 shows a move is impossible and the owner approves the fallback.
- Don't edit captured source bytes, `State`, high-water IDs or approved UUID mappings.
- [ARCHIVE] flows and stores are out of scope. If an inventory shows an [ARCHIVE] flow referencing a moved store, record it and leave it alone.
- Historical acceptance records keep the URLs they captured.

# Execution phases

## URL-01 — Inventory live path references

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `inventory.md` and this plan; Power Automate and Power Apps in the pilot environment are read only
- Primary integration lock: Power Platform pilot environment (read-only)
- Outcome: A table of every literal URL, path or list title used by F01, F09–F16, F18–F20, F22, F33–F35, A02, A03 and A04, each tagged by GUID, path or title, plus whether F09 replay compares `ExportFileUrl`. Store it as `inventory.md` beside this plan.
- Focused validation: every [PROD] flow from `automation/flow-names.json` appears in the table. Each path reference cites its action name, and a `TEST ONLY` search of each exported definition matches the table.
- Handoff: confirm or correct the write sets of URL-04 to URL-06 and their flow lists.

## URL-02 — Rehearse the move on disposable stores

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: owner approval to create one disposable list (with unique permissions and more than 5,000 rows, or an approved smaller proxy), one disposable library, and one disposable flow on the site
- Exact write set: one disposable list, one disposable library and one disposable flow (created and deleted in this phase) on the Research Enablement site and pilot environment; `rehearsal.md` beside this plan
- Primary integration lock: SharePoint site storage
- Outcome: A recorded method for each store kind. Before and after `MoveTo`, compare the GUID, item count, version history, unique role assignments and file bytes (SHA-256). Also record: whether the old URL redirects, whether a GUID-addressed flow action still succeeds, and whether a path-addressed action fails until it is updated. Then delete the disposable stores.
- Focused validation: before/after JSON snapshots for both store kinds with identical GUIDs, counts, hashes and role assignments. One flow run each against the moved list and library.
- Handoff: if a list move fails any check, remove the four list rows from scope (lists are GUID-addressed) and record why. If a library move fails, stop and ask the owner about the copy fallback.

## URL-03 — Parameterize and rebuild retained flow sources

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URL-01, decision 1
- Exact write set: under `../_assets/sharepoint/intake-approval/`: `automation/build-schedules.py`, `automation/review-monthly-finalize.zip`, `automation/review-monthly-finalize.definition.json`, `exporter/export-contract.json`, `exporter/generated-definition.json`, `exporter/ApprovalGatedCombinedLogbookExportTESTONLY.zip`, `storage/schema.json`
- Primary integration lock: retained automation packages
- Outcome: `build-schedules.py` rewrites embedded Approved Projections paths from one constant. The exporter contract names the new Collected Export and Approved Projections paths. Rebuilt packages contain no `TEST ONLY` path and are not imported yet.
- Focused validation: `python3 build-schedules.py` and `python3 exporter/build-package.py` succeed. `validate()` passes. Searching the definitions for `TEST ONLY` returns nothing, and diffs show only path changes.
- Handoff: packages ready to import in URL-05.

## URL-04 — Cut over the receipt-files library

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URL-01, URL-02 library method, decisions 1–3, contributor notice sent
- Exact write set: library `03074b27-a5e9-4c22-8fd4-0bd991a11a79` root folder; flow F09 `59af94a9-7e6e-7e36-4dc9-2a549f1cab16`; `ExportFileUrl` on receipts list `31a7f178-6729-4252-a2bc-e06a07838f5c`; this plan
- Primary integration lock: SharePoint site storage
- Outcome: Receipt Files is served at its new URL. F09 writes there. All 37 `ExportFileUrl` values point to the new path (if decision 2 allows). A02 "Export ready" and history links open the file.
- Focused validation: GUID, file count and file hashes unchanged. A synthetic labelled A02 submission saves, and its file opens from the receipt link. One old receipt link opens. F09 exact replay of that submission makes no duplicate.
- Handoff: record runs and counts here, then remove this phase.

## URL-05 — Cut over the approved-projections and collected-export libraries

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URL-03, URL-04, no batch in `Finalizing`, freeze window open
- Exact write set: library root folders `edd3f80a-8925-45df-aed5-1ea444ad6f02` and `eb4f8f0a-46f0-4711-88e3-1156ed3835eb`; flows F19 `c581cd8e-94cc-4c05-984c-072d3ec1424d`, F20 `4380fbd0-3c5f-45cf-8aa0-5a06424082db`, F22 `6f74ecff-bfcd-4377-afdf-39b03b4beff1`, F35 `c2fc27dd-f925-4e52-b81a-bb621d6d8e4d`; this plan
- Primary integration lock: SharePoint site storage
- Outcome: Both libraries are served at their new URLs with unchanged unique permissions. The rebuilt F35 and F22 are imported with **Update**, and F19 and F20 are edited to the new paths. Schedules are back On.
- Focused validation: hashes of every Approved manifest and file match a snapshot taken before the move. A manual F22 run rewrites `logbook.jsonl` with the same bytes as the last scheduled output (no new approvals in between). A manual F35 run takes its documented skip branch.
- Handoff: record runs; note the next scheduled F35/F22 runs to check.

## URL-06 — Cut over the four lists

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URL-02 list method passed, URL-05, freeze window open
- Exact write set: list root folders `31a7f178-6729-4252-a2bc-e06a07838f5c`, `2f405310-4681-40db-99ff-1bafd4b90676`, `47c8f476-1a5e-4658-9380-39bec3671a24`, `442cdec0-52b9-4f24-97b6-092961312c41`; only the flow actions URL-01 lists as title- or path-addressed; `PROD_FORM` in `../_assets/project-coverage/build_views.py` and its generated formatter files; the four Months/Coverage view formatters; this plan
- Primary integration lock: SharePoint site storage
- Outcome: Receipts, Review Batches, Review Items and Summary Queue are served at their new URLs with the same GUIDs and permissions. Any title- or path-addressed action found in URL-01 is updated. Dashboard submission links open the moved Receipts list.
- Focused validation: owner runs of A03 list, read, save (unchanged-save path) and summary request succeed against batch 17. F33 and F34 manual runs take their skip branches. GUIDs, row counts and role assignments match the snapshot taken before the move.
- Handoff: record runs; remove the phase.

## URL-07 — Update docs and close out

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: URL-04, URL-05 and URL-06 complete (or descoped per URL-02)
- Exact write set: `../_assets/sharepoint/intake-approval/automation/README.md`, `../test-artifact-cleanup.md`, `../highlights-hub.md`, this plan folder, `../index.md`, `../../../index.md`, `../../../plan-network.md`, `../../../parallel-execution.md`
- Primary integration lock: Power Platform intake wiki
- Outcome: the naming record lists the new URLs and drops the "URLs still say TEST ONLY" caveat. The workflow manual (owner-held PDF, regenerated from its HTML source) is updated. This plan is retired with its index and lane entries.
- Focused validation: `python3 .agents/skills/planning/scripts/validate_wiki.py .` passes, and a site-wide REST listing shows no [PROD] root folder containing `TEST ONLY` or `BETA`.
- Handoff: plan deleted; durable evidence in the naming record and cleanup log.

# Dependencies

URL-01 → URL-03. URL-02 gates the cutover method. URL-04 → URL-05 → URL-06 serialize on the site storage lock, each in its own freeze window or one long window. URL-07 closes. This plan doesn't depend on, or block, the [approval release](../approval-release/index.md). PA-40 participant acceptance should not run during a freeze window.
