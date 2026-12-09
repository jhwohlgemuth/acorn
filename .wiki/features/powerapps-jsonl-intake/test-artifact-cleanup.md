# Power Platform test artifact cleanup

Owner-requested cleanup performed October 25, 2026. Only completed, explicitly test-only resources were removed. Operational apps, flows, connectors, connections, credentials, inbox, callback table and receipts were not edited.

## Removed cloud resources

| Environment | Resource | ID |
| --- | --- | --- |
| Wohlgemuth, Jason | PA14 TEST ONLY Sponsor Highlights | `62ef8e08-4253-4fd8-91e1-a7c0a13d7fd3` |
| Wohlgemuth, Jason | PA14 TEST ONLY intake simulation | `7364dc72-5b4b-45aa-9dea-c95dc91614be` |
| Wohlgemuth, Jason | PA14 TEST ONLY catalog simulation | `8fdddd79-52e5-4576-bd95-19c3ffb40be7` |
| ORNL Personal Productivity | PA14 TEST ONLY Sponsor Highlights | `8fcc3d17-88d3-4dd5-a990-b4ef9843013a` |
| ORNL Personal Productivity | PA14 TEST ONLY intake simulation | `9af88959-801d-4d6f-892c-e34f42c3b38a` |
| ORNL Personal Productivity | PA14 TEST ONLY catalog simulation | `9f830720-ea02-46aa-bdac-e493052ed32f` |
| Wohlgemuth, Jason | ACORN Intake Failure Acceptance TEST ONLY 2026-10-24 | workflow `74365385-02d0-f111-a05c-001dd8062052`; listing identity `1e5461ab-a4b6-3c27-66ba-cefca88e553a` |

The app IDs were checked on their Details pages before removal. The failure mock was Off, had no associated apps and no custom solution references. Refreshed inventories verified the removed resources were absent. [Browser-recovery evidence](browser-recovery-acceptance.md) and [failure-response evidence](write-failure-acceptance.md) remain; their cloud links are now historical.

![Jason app inventory after cleanup](_assets/boundary-tests/jason-app-cleanup.png)

![ORNL app inventory after cleanup](_assets/boundary-tests/ornl-app-cleanup.png)

## Retained resources

- Operational Sponsor Highlights, its intake/catalog flows, and manual callback receipt/notification workflow.
- Both PA-17 native test apps, test solutions, intake/catalog flows, callback test flow, connectors and protected references. Full restore acceptance is unfinished.
- The two PA-15 boundary copies, with notifications disabled, for the remaining acceptance matrix. Their IDs and final states are recorded in [boundary acceptance](boundary-acceptance.md).
- October 25 retained the older notification/intake/Test flows pending investigation. Their October 26 dispositions are recorded below; the unused ORNL intake prototype and owner-approved legacy notification flow were removed.
- Native restore archives, manifests, current PDFs, demo packet and durable acceptance evidence.

## Wiki asset cleanup

Two personal Teams screenshots were removed from plan assets. Current guides use the fictional `teams-example.png`; the personal screenshots were already excluded from distributed archives. Four byte-identical duplicate files were removed, preserving their canonical copies and updating the current runbook link. Exact paths and replacements are recorded in [asset-cleanup.json](_assets/boundary-tests/asset-cleanup.json).

Source/demo archives and manifests were rebuilt from their selected current files. Historical failure screenshots and native restore packages are retained because they explain unresolved acceptance or support recovery. This cleanup does not certify PA-15, PA-16 or PA-17.

## October 26 portfolio and inventory review

Reviewed all 33 executable plans and two coordination records, with focused current-code checks and live flow/solution inventories in Wohlgemuth, Jason and ORNL Personal Productivity. No additional whole plan was proven complete; the manual-ingestion plan was already retired. Its walkthrough, PDF guides, exact demo fixtures and handback procedure remain useful documentation. PA completed-history prose was condensed into linked evidence. SharePoint user access (PA-22), native restoration (PA-24), and optional cutover (PA-25) now have separate acceptance ownership; PA-12 depends on the selected route rather than forcing GitLab gates onto SharePoint.

### Cloud cleanup and retained dependencies

| Resource | Environment | Disposition and evidence |
| --- | --- | --- |
| ACORN Logbook Intake (`e3a4ad29-ac14-4afe-887b-8b905f9e8dbb`) | ORNL Personal Productivity | Deleted October 26. Owner Jason; created/modified October 7; never run, unshared, no associated apps. Refreshed cloud-flow inventory contains four remaining flows and no matching ID. |
| ORNL Automation / GitLabFormIngestion (`5c269b88-62a5-f111-b8de-001dd806277c`) | ORNL Personal Productivity | Empty unmanaged v1.1.0.0 solution: All/Apps/Flows/Tables each zero, dependency results empty. Deleted after explicit owner confirmation. Search by its unique name returned no results after removal. |
| ACORN Logbook Canvas Notifications (`ece463d8-fe39-72b6-dffe-f0b98faadc23`) | Wohlgemuth, Jason | Deleted after explicit owner confirmation naming this legacy flow. Before removal it was enabled with successful October 22 runs and no listed app/custom-solution associations. Automatic approval review initially rejected deletion because non-use was uncertain; the owner then specifically authorized removal. Refreshed inventory has ten flows and no matching ID. Current inline intake notices and the durable callback receipt flow remain enabled. |
| Test (`bd0497c0-a06e-4c14-bfd4-be7fa383ddb0`) | ORNL Personal Productivity | Retained as unrelated. Read-only definition inspection found a manual Teams booking-link message, not Sponsor Highlights intake. No edits, saves or runs. |
| PA15 TEST ONLY Boundary Acceptance (both environments) | Both | Retained Off for unfinished PA-15/16 matrices. |
| PA17 TEST ONLY Native Intake (both) and Native Callback (Jason) | Both/Jason | Retained Off for unfinished restore acceptance. Native catalogs remain On for app/catalog checks. |
| PA17 native readiness/restore/backup solutions and operational intake solution | Both | Retained: dependency containers, native restore acceptance or operational recovery. Names containing TEST ONLY do not make unfinished acceptance resources disposable. |
| SharePoint app, three flows and ACORN SharePoint solution | Wohlgemuth, Jason | Retained enabled and unchanged; PA-19–24 acceptance is incomplete. |

The Jason inventory has 10 flows after removal of the legacy notification flow. ORNL has four after deletion: PA15 boundary Off, PA17 intake Off, PA17 catalog On and unrelated Test On. The operational GitLab intake/catalog and SharePoint intake/catalog/combined exporter remain enabled. No app bindings, connections, credentials, list/library records, callback rows, recipient settings or operational JSONL bytes were changed by cleanup.

The live Jason list identifies the operational GitLab intake as `6039f419-420f-6922-46ef-04b00d2290f1`; older saved-source/run evidence retains `ff4a134b-5fd3-4465-ab19-0325c2f2bf1b`. These are recorded by observation context; cleanup did not rebind either app or rewrite historical identities.

![ORNL remaining flow inventory](_assets/cleanup/ornl-flows-after.png)

![Jason remaining flow inventory](_assets/cleanup/jason-flows-after.png)

![Empty legacy solution absent from search](_assets/cleanup/ornl-solution-removed.png)

### Local cleanup

Removed **19 unreferenced superseded drafts and intermediate screenshots**, totaling **1,421,827 bytes**, plus generated `catalog-tests/bin` and `catalog-tests/obj` directories. [The removal manifest](_assets/cleanup/20261026-manifest.json) records exact paths, hashes and reasons. Names were checked against wiki text, remaining repository references and ZIP members before deletion. Current form/connector sources, PDFs, selected demo archives, native packages and exact-byte historical JSONL fixtures remain. Historical import failures retain their written diagnostic evidence; obsolete screenshots do not need to duplicate it.

Validation passed for wiki plan metadata, all wiki Markdown file targets, four manifest-listed native archive sizes/hashes/ZIP integrity, and whitespace. One pre-existing Rhai runtime link was corrected to its current module path. No changed documentation is embedded in a retained ZIP, so those archives were not rebuilt. No application code was modified and no cloud submission or notification was sent as a cleanup test. Existing staged documentation and unrelated source edits were preserved.

## October 26 post-validation wiki cleanup

Subsequent acceptance added the published `PA21 TEST ONLY Sponsor Highlights SharePoint` app (`eb6ed2fe-2855-48bb-a439-b6bbd95099b8`) and two synthetic PA21 receipt/file fixtures. PA-21 is now accepted after owner confirmation of full-restart/denied-storage checks; retain the app and fixtures as isolated acceptance evidence. PA20 test intake is Off with its normal test destination restored. PA19 test catalog is now verified Off after the owner's checks, with its one-project filter and disabled seeding retained. The latest PA15 fixture is restored to the original 457 bytes and its test flow is Off. See [PA21 evidence](sharepoint-pilot.md#october-26-isolated-canvas-acceptance-pa-21) and [PA15 follow-up](boundary-acceptance.md#october-26-follow-up-after-studio-recovery). This follow-up created no operational component and removed no cloud resources.

After the isolated PA-19/20 acceptance, removed **31 redundant artifacts totaling 2,066,614 bytes**. The [removal manifest](_assets/cleanup/20261026-post-validation-manifest.json) records each path, digest, reason and retained replacement evidence. Removed files were intermediate Off-state/inventory captures, superseded import/editor screenshots, two byte-identical restored catalog-code copies, and two transient PA-20 editor/run captures. Repository text references and all eight retained ZIP member lists were checked before removal; no deleted file belongs to those archives. Superseded screenshot links now point to retained retry ledgers. Restored catalog code links to the byte-identical canonical source, with the observed hash preserved.

Native backup packages, current PDFs and their build inputs, exact-byte JSONL fixtures, failure diagnostics, final Off-state proofs and current acceptance ledgers remain. The dated demo ZIP retains its captured version of `sharepoint-pilot.md`; consult the live [SharePoint record](sharepoint-pilot.md) for subsequent validation. Archives are retained captures, not automatically refreshed copies of active plans.

PA-19, PA-20 and PA-21 are pruned after acceptance. PA-15's active readiness statement now lists remaining cases and links its detailed history. Root portfolio prose was condensed and synchronized with the new acceptance. All 35 executable plans and two coordination records still have remaining work; no additional whole plan was retired. This cleanup changed only local wiki files. It made no cloud-resource, connection, permission, operational-flow or notification changes. PA19/20 test resources remain needed for PA-23 and were not deleted.

Validation passed: planning metadata and dependencies, 593 Markdown file targets, all eight ZIP integrity checks, four native-package manifest sizes/hashes, removal/replacement paths, and whitespace. No application behavior changed, so no workspace test suite was run.


# October 26 PA-26 test cleanup

Retain **PA26 TEST ONLY SharePoint Logbook Export** (`28cba548-c862-484c-b838-ea21eaf52630`) **Off** for PA-23. Its temporary ten-case fault scope was removed after acceptance; the repaired export scope and serialized trigger remain. Ten small `pa26-385beb282f-*.jsonl` files and the filtered synthetic combined logbook remain in PA19 TEST ONLY Exports as reproducible evidence. Do not include them in real reporting or treat the test filter as a release configuration. Local stale harness capture and generated Python caches were removed. The operational exporter remains On and unchanged; [acceptance and final state](sharepoint-pilot.md#october-26-isolated-exporter-repair-acceptance-pa-26) record the evidence. PA-26 was pruned; PA-23 retains aggregate validation.


### October 27 aggregate acceptance cleanup

PA-23/27 native acceptance is complete. The PA26 test exporter (`28cba548-c862-484c-b838-ea21eaf52630`) contains only Recurrence and the clean repaired export scope, uses the original single valid fixture filter and secure-data settings, and is Off after successful run `08584085004435567040138500880CU11`. Temporary seeding, fault markers and aggregate test scopes were removed. Retained PA19 test rows/files support reproducibility; they are excluded from reports and the normal test-export filter. Large generated expected files are under ignored `output/pa23-20261027`, with compact hashes/builders in wiki assets. Operational app/flow revisions, credentials and receipt data were unchanged. [Acceptance and hashes](sharepoint-pilot.md#october-27-collected-export-acceptance) identify the clean candidate for PA-24 backup/restore.


## October 27 PA-24 restore closeout

Retained the three native backup ZIPs, full current-row snapshots, schemas/settings evidence, restored canvas and exact-byte acceptance proof in [the PA24 recovery set](_assets/sharepoint/backup/README.md). The one-time data-restoration helper was removed from the catalog flow after successful recovery; its guarded source remains for audit. All test destinations remain separate from operational storage, and all three PA24 flows are Off:

| Component | ID | Retention reason |
| --- | --- | --- |
| PA24 TEST ONLY Sponsor Highlights | `ff6b367e-27d8-42f6-9809-62834d6b9ef5` | Published isolated restore evidence; no participant rollout |
| PA24 TEST ONLY SharePoint Catalog | `b17d36d1-738c-4743-8a53-920258af0eeb` | Off; helper removed |
| PA24 TEST ONLY SharePoint Intake | `726caf67-bcc4-4c21-ba22-9a66e46cb57a` | Off; notifications removed |
| PA24 TEST ONLY SharePoint Logbook Export | `654d13ea-c549-42a8-a4c6-d1e48f5ec02d` | Off; accepted repaired revision, isolated destinations |
| PA24 TEST ONLY Receipts | `13fa719a-32ae-45de-b444-95d3a33e8048` | Seven synthetic receipts including same-ID retry evidence |
| PA24 TEST ONLY Projects | `c482b248-39fb-45f8-833e-26baf05cc15c` | Thirteen restored catalog rows |
| PA24 TEST ONLY Exports | `905b083e-e909-4eef-a496-166a2b2bc8d7` | Restored receipt files, collected output and recovery snapshots |

No operational components were disabled, deleted or rebound. These named recovery fixtures are retained deliberately; no further cleanup authorization was inferred from PA-24 acceptance.


## October 27 notification-only check

`ACORN TEST ONLY Participant Notification` (`861f6bdf-4c38-4fa8-902f-b1b0eb277678`) is retained **Off** after one successful receipt-notification run. It contains only a fixed receipt metadata fixture and Teams actions; no SharePoint/GitLab data writes. Its source and run proof are in `_assets/notifications/participant-routing/`. It must not be run again as a routine check because it targets the already-confirmed participant receipt.

## October 27 portfolio and guide refresh

Reviewed all 36 executable plans and both coordination records against current metadata, remaining phases, source evidence and recorded acceptance. No whole plan had enough evidence to retire. PA-31 remains pruned; PA-29 is ready for local implementation, PA-12 awaits shared-deployment approval and the independent GitLab validation gates remain. OAuth download and interactive metadata chat are marked in progress to reflect their implemented foundations; its native cache, browser sign-in, Graph and CLI seams still require implementation and live acceptance. This review did not rerun product tests or change cloud resources.

Removed 20 local artifacts: obsolete source/demo distribution ZIPs and their manifests, two redundant notification-only PDF extracts, and 14 unreferenced earlier UI captures. The [removal inventory](_assets/cleanup/20261027-portfolio-refresh.json) preserves names, sizes, hashes and reasons. Kept native import archives, restore sources, case-specific acceptance files and historical report PDFs. Duplicate expected/downloaded fixtures remain because their separate roles establish comparison evidence.

The three current guides now describe active SharePoint capture, standard-license contributor acceptance, immutable editing, Teams to owner/submitter, milestone-only email and the new navigation row. GitLab-only rehearsal material is at the end in an appendix. They explicitly retain PA-29's standalone general-reporting limitation. Sanitized fixtures and archives are never represented as current exact-byte originals.

Validation: wiki structure passed; local Markdown file links and heading anchors resolve; all five retained PDFs were rendered and visually reviewed. Three current guides were rebuilt (user/reviewer: 21 pages; developer: 15; demo: 12); the two three-page historical reports were inspected without rewriting. Recursive text/PDF/encoded-field privacy and archive-integrity checks passed. Native imports, external release claims and product test suites were not rerun.

## October 30 GitLab pilot repository cleanup

Scanned the current `main` archive of pilot project `22464` (29 files) and removed the unedited GitLab starter `README.md`, which contained only GitLab setup instructions and had no references from the remaining repository files. The recoverable deletion is [commit `8d2a3519`](https://code.ornl.gov/research-enablement/experiments/power-automate/-/commit/8d2a351908eb76f5ac824c6ce47eba659c270c8e); the refreshed tree no longer lists the file.

Retained `.acorn/intake/logbook.jsonl` and the PA-17 isolated acceptance fixture. The twelve project directories, their index records and media remain catalog sources; `.acorn.jsonc` names them, and `NGA-PROJECTS.md` records their provenance and catalog-refresh behavior. No intake bytes, project records, config or folders changed.

## October 30 Power Platform cleanup

After the owner confirmed permanent deletion, removed ten completed or duplicate flows and four completed test apps from the **Wohlgemuth, Jason** environment. The products warned that these deletions cannot be undone. The live flow inventory fell from 24 to 14, and the app inventory from seven to three. The final lists retain the enabled SharePoint intake, catalog, editing, export, coverage and deadline flows, the disabled GitLab intake/catalog rollback route, the original GitLab app, the published SharePoint app, and PA-15/17 acceptance components.

| Deleted flow | ID |
| --- | --- |
| ACORN Monthly Project Coverage — disabled duplicate | `14bc86f9-d7c0-4bd1-9fe2-8d5d287a0251` |
| ACORN TEST ONLY Participant Notification | `861f6bdf-4c38-4fa8-902f-b1b0eb277678` |
| PA19 TEST ONLY SharePoint Catalog | `8073dd58-4425-aa06-5069-d1d1d25cf8bb` |
| PA20 TEST ONLY SharePoint Intake | `18f2f371-c1f3-7142-1e22-4cb3357d93c6` |
| PA24 TEST ONLY SharePoint Catalog | `b17d36d1-738c-4743-8a53-920258af0eeb` |
| PA24 TEST ONLY SharePoint Intake | `726caf67-bcc4-4c21-ba22-9a66e46cb57a` |
| PA24 TEST ONLY SharePoint Logbook Export | `654d13ea-c549-42a8-a4c6-d1e48f5ec02d` |
| PA26 TEST ONLY SharePoint Logbook Export | `28cba548-c862-484c-b838-ea21eaf52630` |
| PA28 TEST ONLY SharePoint Catalog | `27693a53-d857-b948-c978-13e716385018` |
| PA31 TEST ONLY SharePoint Submission Editing | `72a40304-df9c-e6fc-12d3-8b15d34725eb` |

| Deleted app | Historical ID |
| --- | --- |
| PA21 TEST ONLY Sponsor Highlights SharePoint | `eb6ed2fe-2855-48bb-a439-b6bbd95099b8` |
| PA24 TEST ONLY Sponsor Highlights SharePoint | `ff6b367e-27d8-42f6-9809-62834d6b9ef5` |
| PA28 TEST ONLY Sponsor Highlights SharePoint | `de4cfeaf-7944-4342-bd84-efc6ea99b3ef` |
| PA31 TEST ONLY Sponsor Highlights Editing | ID not captured before deletion |

No solution qualified for removal. The Jason inventory retains the operational ACORN SharePoint and Sponsor Highlights Intake solutions, three PA-17 recovery/restore solutions, and the two platform defaults. ORNL Personal Productivity retains its PA-15/17 flows, PA-17 app and solution; unrelated tenant items were outside this cleanup. Synthetic SharePoint test lists/libraries, native backup packages, acceptance records, credentials and connections were not deleted. No test flow was run and no submission or notification was sent during cleanup.

## November 5 Power Platform cleanup

After the owner confirmed the exact deletion set, the **Wohlgemuth, Jason** inventory was reduced from three apps to two and from seventeen cloud flows to twelve. Power Apps warned that app deletion cannot be undone; Power Automate gave the same warning for each flow. No flow was run, no message or notification was sent, and no connection, credential, SharePoint record, GitLab byte or retained backup was changed.

The fielded standard-connector app `Sponsor Highlights - SharePoint` (`163f110f-7f8a-401c-894e-0786b2c018a4`) was renamed **Highlights Intake**. The retained premium GitLab app `Sponsor Highlights` (`15ae605b-585b-49f5-a413-2b091f919a35`) was renamed **[PREMIUM] Highlights Intake**. Its disabled intake flow (`6039f419-420f-6922-46ef-04b00d2290f1`) was renamed from `ACORN Logbook GitLab Intake (Draft)` to **[PREMIUM] Highlights Intake - GitLab Intake**, and its disabled catalog flow (`cd27888f-dd74-4675-9dd1-abc246ba56d5`) was renamed from `ACORN Project Catalog` to **[PREMIUM] Highlights Intake - Project Catalog**. Both remain because Power Automate reported declared dependencies and the app's Flows view identifies them as app dependencies. Removing them would break the retained premium app.

| Deleted resource | Type | Historical ID |
| --- | --- | --- |
| PA17 TEST ONLY Sponsor Highlights | Canvas app | `b4336414-edfb-4aae-b4e3-d8b994c19b65` |
| [DISABLED] Unsupported Self-Chat Poller | Scheduled flow | `ca657adb-15f1-4013-a2c3-65218e4019a4` |
| PA15 TEST ONLY Boundary Acceptance | Instant flow | `aa7d4202-cd93-7d22-3ebc-4b8321273543` |
| PA17 TEST ONLY Native Intake | Instant flow | `a679a492-e3fd-119c-0734-44c5b8fc61b4` |
| PA17 TEST ONLY Native Callback | Instant flow | `95b51a63-5177-1b09-7eae-2115653373a3` |
| PA17 TEST ONLY Native Catalog | Instant flow | `c572aa21-beb9-4167-8b29-b35cdbdf7938` |

The self-chat poller was created November 5 as a one-minute experiment. It requested the newest Microsoft Teams message from self-chat identifier `48:notes`, checked whether normalized text began with `/acorn summarize`, and intended to run an AI prompt and post the result back to the owner. All three observed runs stopped at `GetMessagesFromChat`: the GCC Teams connector returned HTTP 403 with `Forbidden`, `OperationFailed` and `Invalid conversation`. The condition, prompt and reply never ran. The flow was Off and had no associated apps. This is retained as negative design evidence: Teams self-chat polling through this connector is not a supported command-listener route; any future implementation needs a supported trigger or conversation surface and fresh connector acceptance.

The two November 5 flows `[TEST] Summarize Text - Request` (`a4fa6058-0c5c-41df-aa23-a29f845b9558`) and `[TEST] Summarize Text - Reply` (`60809869-9eb3-4219-a973-1ada706b5c2a`) remain enabled as requested. Operational SharePoint intake, catalog, editing, export, coverage, deadline and callback-validation flows remain. The Jason PA-15/17 live test components no longer exist; future acceptance must create fresh isolated copies from the retained native packages and recorded evidence rather than touching operational components.

## November 10 PA-40 cleanup audit

The owner requested pruning of unused Chrome tabs, flows, plans, and solutions during PA-40 acceptance. The controlled PA-40 browser inventory fell from 21 tabs to two, leaving the unpublished reviewer Studio preview and review-batch list open for the remaining work. The current Jason environment inventory showed 29 cloud flows. Disabled PA-40 preparation, materializer, finalizer, exporter, reader, fixture, and seed flows remain acceptance or recovery dependencies; the disabled premium GitLab flows remain app dependencies. No flow was proven unused, so none was deleted.

The solution overview's `0 of 950` indicator is capacity usage, not object count. The **ACORN Sponsor Highlights Intake** solution contains three cloud flows and three connection references; **ACORN SharePoint** contains two cloud flows and one connection reference. The owner's approval was specifically to delete empty solutions; the deletion dialog was canceled when their contents became visible, before any solution was removed. Platform solutions were not modified. No `.wiki` plan had a completed status, and the PA-40/PA-41 release plan still contains open acceptance and cutover phases; no whole plan was retired. The active PA-40 plan and evidence were reconciled with the live status result instead.


## November 12 beta repair cleanup

Removed two unused reviewer screens, the fixture shell/navigation, four unused flow bindings, and the direct AI model binding from the current beta reviewer. Retained the two current app screens and five live review flows. The old JSONL reader ACORN Reviewer Updates TEST ONLY (`261bef08-d788-45f6-9127-7ffadafca0b0`) had no associated apps and was Off before removal. It has a ZIP-integrity-checked [native recovery package](_assets/sharepoint/intake-approval/beta-repair/reviewer-updates-before-cleanup.zip). The owner explicitly approved permanent deletion on November 12. On resuming the cleanup, the flow was already absent from the 30-flow inventory; opening its exact details URL reported “This flow could not be found. It may have been deleted or moved.” The removal outcome is verified; no additional Delete action was needed. The recovery package remains retained.

Active and retained workflow display names now use [BETA]. The two custom solutions remain nonempty: ACORN SharePoint has two flows and one connection reference; ACORN Sponsor Highlights Intake has the premium fallback app, three flows, and three references, including the active callback receipt validator. Platform solutions, explicitly retained standalone summary flows, the user’s unrelated summ flow, and operational/fallback apps were preserved. Fixture/provisioning/finalization/export flows remain acceptance or recovery dependencies; no operational cutover was enabled.

The [beta verification record](_assets/sharepoint/intake-approval/beta-repair/verification.md) distinguishes published repairs, synthetic tests, and participant evidence still required. No participant receipt, Ready batch, source JSONL, or review audit was deleted.

Closed thirteen completed working tabs. At that checkpoint, the two published form players and the prepared obsolete-flow deletion dialog remained; the owner’s unrelated unsaved summ tab was preserved. The deletion dialog is no longer pending. No unsaved product edit was discarded.

## December 7 stage cleanup

At the owner's request, every live flow, app, list and group was tagged [PROD], [ARCHIVE], [PREMIUM] or [TEST]. [BETA] became [PROD]. The retired SharePoint intake route became [ARCHIVE]. The [automation record](_assets/sharepoint/intake-approval/automation/README.md#naming) lists the current names, and [flow-names.json](_assets/sharepoint/intake-approval/automation/flow-names.json) maps each flow ID to its name.

The owner approved removing everything that fit neither route. Each flow was exported as a legacy package to the owner's Downloads folder before deletion. The lists went to the site recycle bin.

| Deleted resource | Type | Historical ID |
| --- | --- | --- |
| F17 [BETA] ACORN Review - Fill Batch from Operational List | Instant flow | `44c87c4e-6693-49a2-868d-8b1c78c383b5` |
| F21 [BETA] ACORN Review - Read Approved Batch | Instant flow | `1a6d07d9-fee5-4736-9578-a58e1dd73f9a` |
| F23 [SETUP] ACORN Review - Provision Storage | Instant flow | `7e585965-5884-402a-8125-dde4eb535422` |
| F24 [SETUP] ACORN Review - Restrict Storage | Instant flow | `250c3ee7-14b1-46e6-b864-12e9a6355659` |
| F25 [BETA] ACORN Catalog - Sync GitLab Projects (restored Dec 8) | Flow | `031af465-9b60-4e7b-7960-028505194a42` |
| F26 [BETA] ACORN Export - Sync Approved JSONL to GitLab (restored Dec 8) | Flow | `2c4eb90a-dc08-60cf-cec6-a58c8334f414` |
| F27 [SETUP] ACORN Intake - Recover Premium Dependencies | Instant flow | `2319a31d-c322-4dbb-af0e-929eb22068cb` |
| PA19 TEST ONLY Receipts | List (recycle bin) | `fcae092f-c899-4254-bf13-1108997a0a77` |
| PA19 TEST ONLY Projects | List (recycle bin) | `40f2847e-3698-4ae6-b84b-7e42002c84eb` |
| PA24 TEST ONLY Exports | Library (recycle bin) | `905b083e-e909-4eef-a496-166a2b2bc8d7` |
| PA24 TEST ONLY Projects | List (recycle bin) | `c482b248-39fb-45f8-833e-26baf05cc15c` |
| PA24 TEST ONLY Receipts | List (recycle bin) | `13fa719a-32ae-45de-b444-95d3a33e8048` |
| Sponsor Highlights Review Source Fixtures TEST ONLY | List (recycle bin) | `746cf260-a4d3-4c8f-ab98-d78fe4a9afa1` |
| Sponsor Highlights Exporter TEST ONLY | SharePoint group 44 | `44` |

PA19 TEST ONLY Exports (`03074b27-a5e9-4c22-8fd4-0bd991a11a79`) was kept and renamed **[PROD] Sponsor Highlights Receipt Files**, because the production intake writes one receipt file there per submission. The PA24 Receipts, Projects and Exports rows under [October 27 PA-24 restore closeout](#october-27-pa-24-restore-closeout) now describe deleted lists.

### December 8 group descriptions

The December 7 rename changed only the two role groups' titles; their About Me text (the `Notes` field of each group's User Information List item) still began "TEST ONLY". Both now read as production groups. Membership, permissions and titles are unchanged, and no flow or app reads this text.

| Group | About Me |
| --- | --- |
| 42 (PROD) Sponsor Highlights Reviewers | Production role group for Sponsor Highlights reviewer flow authorization; no site-wide permission. |
| 43 (PROD) Sponsor Highlights Finalizers | Production role group for Sponsor Highlights finalization flow authorization; no site-wide permission. |

### December 8 GitLab sync restore

The owner had not meant to delete the GitLab syncs. An admin `Restore-AdminFlow` attempt returned "Failed", so both were re-imported from their legacy packages ("Create as new") with the existing ACORN GitLab Logbook connector, the `acorn-powerautomate-intake-catalog` connection and the owner's SharePoint connection:

| Flow | New ID | State |
| --- | --- | --- |
| F25 [PREMIUM] ACORN Catalog - Sync GitLab Projects | `9309de27-1250-484e-957c-9333b8454fd3` | Off, as before deletion; `catalogSyncReady` false |
| F26 [PREMIUM] ACORN Export - Sync Approved JSONL to GitLab | `96b4d0c2-66b6-49f3-bdd6-95c8c7a387e8` | Off, as before deletion; `approvedSourceReady` and `gitLabWriteReady` false |

Flow checker reports no errors; its only warning is that each flow is off. The definitions are byte-identical to the exports, so they still name the `Sponsor Highlights Collected Export TEST ONLY` library. F27 stays deleted.

### December 8 dashboard promotion

F05 and the Coverage and Months lists moved from [ARCHIVE]/untagged to [PROD] when the dashboard began counting production receipts ([project coverage](project-coverage.md#current-state--december-8-2026)). The pre-change definition was kept as **[TEST] ACORN Report - Coverage Backup 2026-12-08** (Off); delete it once the owner is satisfied with the new counts.
