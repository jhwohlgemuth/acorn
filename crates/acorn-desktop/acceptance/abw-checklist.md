# ABW owner acceptance checklist

Prepared December 25, 2026. Print at actual size on US Letter. Each section is a separate worksheet; duplicate sheets for each platform, browser, provider or format. Mark one outcome per case: Pass, Fail, Blocked or N/A. Record evidence and a reason for every Blocked or N/A result. Report the printed check ID and worksheet name (for example, 5.5 - Exports, reports and Skill archive - Native Save), platform/build, expected/actual behavior and evidence. Never record credentials in this packet.

This is an uncompleted checklist, not a claim that the listed capabilities have passed. Screenshots are fixture UI references from the November 30 browser build. They are not evidence of native dialogs, production providers, signed packages or publication. Existing automated evidence remains in the desktop/browser READMEs. Use disposable local copies and authorized test targets for mutation cases.

Implemented for this acceptance round: pinned Git-history checks, reviewed discovery-draft SQLite admission, manifest-authorized Rhai proposals/apply and remote Docker configuration-volume staging. Use a package built from the current checkout. Native Save is blocked on this Mac in both ACORN and Apple TextEdit, including a writable temporary folder. An ACORN-specific defect has not been established. Retest after the system dialog issue is resolved. Signing/notarization is deferred; manual packages are ad-hoc signed and unnotarized. Needle and Windows are indefinitely deferred. The ORNL marker and React/shadcn handoff are complete; production React migration is separate.

Worksheets 11-14 cover browser work from December 25: saving from several tabs, saved data, template projects, presentations, planning views, project details and the globe. Use a build that contains it and record its commit; mark a check Blocked when the build lacks the feature.

## Desktop foundation and content selection
Phases: DSH-01, DSH-02, DSH-03, DSH-04, DSH-05, DRP-02
Screenshot: target/abw-parity/home-source-tray.png

- **Launch and identity.** Start a fresh macOS/Linux package; record app version, architecture, package SHA-256 and companion identity. Expected: correct ACORN desktop app, no terminal required, readable errors for missing or mismatched helpers.
- **Select content.** Try text, file, drop, folder, sample and supported URL/repository sources. Expected: selection and editor agree; source/provenance are visible; unsupported inputs explain how to proceed.
- **Cancel and deny.** Cancel file/folder dialogs, deny filesystem access and select unreadable content. Expected: prior workspace is preserved; cancellation is quiet; failures are actionable.
- **Folder bounds.** Try nested files, links, excluded files, mixed binaries and an oversized folder. Expected: bounded explicit partial-load results; diagnostic snapshots refuse incomplete content.
- **Credential lifecycle.** Save, use, replace and remove a scoped test credential; restart app. Expected: exact origin/profile binding, no secret in page storage/logs/errors, clear locked/unavailable-store behavior.
- **Boundary failures.** Exercise wrong-window/forged requests, changed companion and overlapping/cancelled operations with the engineering fixture. Expected: refusal before effects, bounded output and no arbitrary command/path access.

## Local creation, reviewed edits and diagnostics
Phases: DLW-04, DLW-01
Screenshot: target/abw-parity/research-activity.png

- **Create and format.** Create a project from a bundled template; format each supported RAD/ACRE syntax. Expected: preview matches the accepted copy; original remains unchanged; Undo restores the prior editor state.
- **Suggested fixes and enrichment.** Review a non-Needle fix and provider enrichment; accept Add and Save separately. Expected: selected copy and editor show accepted bytes; rejected or stale proposals have no effects.
- **Checks by standard/category.** Run supported categories for representative valid/invalid inputs, with Prose off/on and missing Vale. Expected: findings distinguish executed, skipped, unsupported and failed checks; no automatic prerequisite installation.
- **Folder and loaded repository checks.** Check a complete local folder and a loaded bucket. Expected: report names the exact captured files; originals and remote repositories are unchanged.
- **Committed history.** Choose a local repository, check HEAD, then HEAD~1 to HEAD; include modified working files and a deleted file. Expected: pinned commit IDs, committed bytes, deleted-path disclosure, unchanged checkout and no fetch.
- **Diagnostics and repair.** Review a registered repair, cancel it, then authorize a test repair. Expected: no pre-consent effects, stale review refusal, verification and clear partial-failure/cancellation status.

## Repository downloads and intake
Phases: DRI-01
Screenshot: target/abw-parity/source-url-light.png

- **Repository download.** Preview GitHub/GitLab project, revision, destination and credential scope; cancel and then download a small authorized fixture. Expected: bounded files, exact destination, no overwrite without review.
- **Reviewed transfer.** Use authorized test endpoints for each supported transfer type. Expected: review names source/target/bytes and credentials remain native; cancellation and partial failures produce accurate receipts.
- **Discovery drafts.** Gather from a folder and consented remote source. Expected: identities, partial data and provenance can be reviewed and added/saved without automatic admission or callbacks.
- **Database admission.** Review one draft against a selected candidate database; test new, duplicate, conflicting and stale-state cases. Expected: only exact reviewed selection is admitted; conflicts and per-item outcomes are visible.
- **Remote intake and graduation.** Capture configured JSONL/notes, select a subset, admit and promote a reviewed fixture. Expected: bounded read-only capture, exact selected admission, retained backups and no implicit worker/callback execution.
- **Callback delivery.** Preview destinations and retained payloads; change selection/source, cancel, then explicitly send a test selection. Expected: stale-state refusal, exact reviewed requests, per-item receipts and no automatic retry of uncertain delivery.

## Buckets, project maps and CZML
Phases: DRN-01, DRN-02, DRN-03, RIX-01, RIX-02
Screenshot: target/abw-parity/geospatial-layers.png

- **Bucket lifecycle.** Add two repositories sharing a project identifier; refresh/remove one and reload. Expected: distinct provenance/graph identity, independent bucket controls and stable selection; local edits are handled explicitly.
- **Project-map linkage.** Filter/select projects and organizations; open the map with missing/ambiguous locations. Expected: table and map agree, accessible fallback, visible provenance.
- **CZML lifecycle.** Use the top-right icon, load/drop static and animated fixtures, replace and clear. Expected: consistent theme controls, independent overlay, entity list and playback; original map/clock restored after removal.
- **CZML rejection and races.** Try invalid, oversized, externally referencing and over-1,000-packet files; clear/navigate during load. Expected: prior valid overlay preserved or clear honored, no stale attachment or external resource request.
- **Performance.** Measure startup, first map interaction, pan/zoom, filter and repeated route visits at the supported 500-project/1,000-marker bounds. Record browser/device, timings and memory; compare with the plan's budgets.
- **Accessibility and recovery.** Keyboard-only map/list controls, screen reader, reduced motion, index failure/retry and WebGL-unavailable mode. Expected: visible focus, named controls and usable non-map project access.

Automated evidence, for reference. These paragraphs are not checks and are not printed.

**Browser project-map evidence (2026-12-21).** The built Chromium `/acorn` route passed `scripts/project-map-smoke.mjs` for 1,201 RORs across two navigable map/table pages, second-page selection, replacement with shared-project membership and an invalid file, project filtering, two-shard loading and no external requests. Rust tests cover unresolved/locationless and canonical forms. Repeat the worksheet in native webviews and with assistive technology under their owning phases.

**Browser CZML evidence (2026-12-21).** `scripts/czml-smoke.mjs` passed in Chromium at `/` and `/acorn/`: picker and drop, static and time-varying overlays, Play, replacement, 12 rejected replacements keeping the prior overlay, the 1,000-packet bound, Clear/disposal during a pending read, remount, WebGL 2 failure with no overlay control, and project markers unaffected by load and Clear. No external request. The 999-entity overlay added about 10 MB of JavaScript heap, and Clear released it in 12–14 ms. Theme controls, keyboard focus and native webviews still need the worksheet run.

**Browser performance and recovery evidence (2026-12-21).** `scripts/project-map-smoke.mjs` passed index missing/corrupt/retry, 1,201-ROR paging, selection, duplicate/unresolved/coordinate-free rows, filters, restoration and the WebGL fallback in Chromium and Firefox (WebKit not installed). The first run failed the budget, with Chromium long tasks of 160–377 ms on paging and selection against the 100 ms selection budget. After the DRN-15 repair, paging and selection are 0–69 ms. After DRN-16, workspace load, replacement and restoration are at most 50 ms in Chromium on the hardware GPU (`PROJECT_MAP_GPU=1`). The first page reaches 120 ms only under headless software WebGL, because of a canvas readback.

## Exports, reports and Skill archive
For the Planning migration, repeat the archive case for ACORN, Diagrams, Planning and Praxis. Check raw definition, extracted archive contents, catalog revision and hash, then perform native Save and cancel/deny cases for each. Load a local project wiki and a standalone wiki in the packaged app; inspect Overview, Phase Tracker, Graph, Search, plan and adjacent-document detail. Record keyboard focus return, 200% zoom, forced-colors/high-contrast and screen-reader observations separately. These are pending owner observations, not accepted by this checklist's presence.

Phases: BWA-01, DLW-02, DLW-03, BWA-02
Screenshot: target/abw-parity/skill-light.png

- **Export source and layout.** Use each Select content mode, inspect Source before Output, collapse settings and resize. Expected: concise labels, no overflow, spaced Input/Workspace sections and usable results preview.
- **Documents.** Export PDF, PPTX and DOCX from representative content with local images; inspect every output. Expected: content/format fidelity; missing media or renderer produces a clear error before replacing output.
- **Directory and BagIt.** Review file listing and manifest; export to an empty destination. Expected: complete bounded files and matching checksums; traversal/links/unsafe collisions refused and failures leave an accurate outcome.
- **Linked data and combined reports.** Export JSON-LD and multi-project reports; leave start timestamp blank and then set a range. Expected: full history works, correct project scope/date filtering and no stale options reused.
- **Native Save.** Save each format, cancel, refuse overwrite and deny destination access on macOS/Linux. Expected: enabled Save in a writable destination, exact extension/bytes, preserved originals and no false success.
- **Skill archive.** Save SKILL.md and the complete archive; compare bundled manifest/version/digests and extract files. Expected: full archive contents match the packaged app; archive tampering or stale frontend identity is refused.

## Agents, endpoints and outbound MCP
Phases: DAS-01, DAS-02

- **Provider matrix.** Repeat for every supported non-Needle agent and named endpoint with an authorized fixture. Expected: arbitrary prompts and selected-context requests work with accurate provider/status attribution.
- **Consent and scope.** Change prompt, source, endpoint, profile or model after review. Expected: stale consent/results are invalidated; exact-origin credentials cannot be reused for another host.
- **Failures and cancellation.** Exercise offline, missing provider, denied credentials, timeout, malformed/oversized response and cancellation. Expected: bounded actionable errors, no secret leakage and no stale result applied.
- **MCP selection.** Select a local configuration, review server transport/authority, list tools and inspect a schema. Expected: no arbitrary executable or unreviewed server startup and clear unsupported-transport behavior.
- **MCP invocation.** Review a tool's arguments and effects; cancel and then invoke an authorized test tool. Expected: exact reviewed arguments, bounded results, transport cleanup and mutation only after consent.
- **UI behavior.** Keyboard-operate Oakley and MCP tools across themes and narrow widths. Expected: coherent busy/cancel/error states, readable output and top-right code-copy icons with visible feedback.

## Models, prerequisites, daemon and servers
Phases: DAS-03, DAS-04, DAS-05

- **Models.** Inspect installed/missing assets; review download size/source/digest and cancel or acquire a test model. Expected: exact asset verification, safe partial-download handling and no automatic activation.
- **Configuration merge.** Review model/provider configuration changes; edit the source before applying and retry. Expected: stale-state refusal, exact preview/applied bytes, retained unrelated settings and protected credentials.
- **Prerequisites.** Inspect missing Vale/renderer/runtime; review acquisition and refusal. Expected: accurate availability, explicit network/install consent and useful verification failures.
- **Daemon service.** On macOS/Linux, inspect/start/stop/install/remove the test service. Expected: correct user/system scope, native macOS authorization for fixed privileged commands, clear refusal and no false installed state.
- **Daemon jobs.** Submit an authorized fixture, observe progress, cancel and restart the UI. Expected: durable job identity/status, accurate cancellation and reconnect behavior without duplicate execution.
- **Local servers.** Review bind/transport/credentials, start and stop each supported protocol. Expected: loopback default, explicit exposure authorization, correct port-conflict errors and only owned processes stopped.

## Rhai extensions and integration provisioning
Phases: DAS-06, DRI-02

- **Restricted Rhai.** Review a selected script/manifest/input; deny consent, change the digest and evaluate an inert fixture. Expected: no pre-consent evaluation, capability refusal, bounded findings and source freshness.
- **Trusted automation.** Review full host authority, cancel the native trust dialog and then run an inert print fixture. Expected: exact retained source, one-use approval, withheld sensitive output and accurate cancellation limits.
- **Manifest effects.** Review authorized file/network effects and resulting proposals; change input/target before apply. Expected: only reviewed capabilities/paths, stale-state refusal, exact writes and rollback/partial-failure receipts.
- **MCP bundle and secrets.** Preview and save a complete MCP bundle; create a scoped test token. Expected: manifest/artifact identity, no implicit client install/start, no replacement of existing secrets and status-only page responses.
- **Runner and bot provisioning.** Review authorized GitLab project, pinned image, directories, volumes and credential scope; cancel then apply a disposable deployment. Expected: no pre-consent effects, immutable ownership identity and clear retained resources on failure.
- **Remote Docker.** Review the target/context and staged config identity before deployment. Expected: configuration exists on the selected host, no local-path bind assumption, no cross-target credential/ownership reuse and auditable cleanup.

## Report publication and bot observation
Phases: DLW-05, DAS-07

- **Publication preview.** Review generated report, exact destination/project and retained bytes; modify source/options and cancel. Expected: preview is read-only; stale publication is refused and cancellation preserves existing remote content.
- **Publish and retry.** Publish to an authorized test project; simulate conflict, failure and uncertain response. Expected: artifact identity and receipt, no blind duplicate publication, useful recovery instructions and redacted errors.
- **Private-network connection.** Enter this deployment's bot HTTPS origin (HTTP only for loopback), profile and allowed browser origin. Expected: no hard-coded public bot URL, exact-origin credential binding and clear TLS/CORS errors.
- **Observe and reconnect.** Connect desktop/browser, receive status events, interrupt the connection and reconnect. Expected: useful last-known/stale state, bounded replay, no duplicate listeners and no false healthy status.
- **Authorization failure.** Try missing/wrong/expired tokens and a different origin. Expected: rejected observation, no bearer in URL/page storage/logs, explicit disconnect and protected-store cleanup.
- **Owned bot controls.** Attempt stop/restart after container replacement or changed Docker target. Expected: immutable identity checks refuse unrelated resources; read-only status never provisions or mutates a bot.

## Release, Install and final cross-platform review
Phases: DRP-01, DRP-03, DRP-04, DRP-05, DRP-06, DRP-07, DRP-08, BWA-04, BWA-03, BWA-05

- **Package lifecycle.** Repeat fresh install, upgrade, launch and removal for macOS arm64 and supported Linux architectures/packages. Expected: desktop/CLI coexistence, correct resources/helpers, preserved user data and documented prerequisites.
- **Apple release gate.** Verify Developer ID, signatures, notarization, stapling and Gatekeeper on the exact app/DMG. Expected: valid evidence from the actual candidate; Minisign credentials and unsigned local builds do not satisfy this gate.
- **Publish and install metadata.** Verify GitLab generic artifacts under acorn-desktop/version/filename, immutable checksums and the acorn landing page links. Expected: only genuinely available releases enabled; pending/unavailable channels are honest.
- **Homebrew and Linux channels.** Test the existing tap's desktop cask, Debian package and AppImage installation/update/removal. Expected: exact published digest/version, executable desktop identity and verified channel instructions.
- **Hosted browser.** Check root/subpath deep links, refresh, HTTPS, caching, offline/static assets and production CSP. Expected: no development server dependency, missing asset failure is visible and mirrors serve the same release.
- **Final accessibility.** Repeat keyboard/screen-reader/zoom/reduced-motion checks on all routes and themes at desktop/mobile widths. Expected: meaningful headings/labels, focus return, no clipping, accessible errors and usable clipboard/download denial states.

## Saved data, browser tabs and sources
Phases: BWA-03, BWA-05

- **Two tabs, different files.** Open the workspace in two tabs. Create a project in one and, at the same moment, another project in the second; then edit different files in each. Reload both. Expected: both tabs and the reloaded workspace hold every project and edit; nothing flickers back or disappears.
- **Two tabs, same file.** Edit one file differently in two tabs, saving the second tab last. Expected: the file saved last wins, both tabs then agree, and other files keep their changes.
- **Projects from templates.** Load a bucket, make an unsaved edit, then create the same template twice, in JSON and YAML. Expected: each project is its own named local source beside the others, the copy has a numbered folder and identifiers, and the bucket and unsaved edit remain.
- **Saved data note and list.** Read the note on Home, follow See what is saved, then close the note and reload. Expected: source count and size agree with Settings, Browser storage; each source shows where its original lives; the note stays closed until Clear saved settings.
- **Save failure and protection.** Fill or block browser storage and make a change; separately choose Protect saved data. Expected: a warning that cannot be closed and a session that stays usable; protection shows what the browser answered, including a refusal.
- **Remove a source.** Remove a template project, first choosing Keep and then Delete project; remove a folder opened from this device. Expected: only the project whose sole copy is in ACORN asks first, Keep has focus, and device files are unchanged.
- **Clear settings and data.** With other tabs closed, use Clear saved settings, then Delete all data. Expected: settings return to defaults while files and bookmarks stay; deleting data removes the files and keeps the globe view.

## Presentations: create and choose
Phases: BWA-03, BWA-05

- **Open and download.** Choose Present on Portfolio, a project, a plan and an Epic. Use Open presentation, reload the new tab, then Download HTML and open the file offline. Expected: the same slides in each, reload keeps the current slide, and there are no network requests.
- **Blocked tab and desktop.** Block pop-ups and choose Open presentation; repeat Present in the desktop app. Expected: a working link in the dialog when the tab is blocked; the desktop app offers the download only.
- **Order and leave out projects.** With three or more projects, reorder by dragging, by arrow keys on the handle and with the buttons; leave one out and add it back. Expected: slides follow the order, the project returns to its old place, and Escape during a drag keeps the dialog open.
- **Templates and themes.** Try every slide template and theme from the thumbnails, by pointer and arrow keys, and a slide template of your own. Expected: each thumbnail matches the first slide made; content left out is listed; an unusable file is refused with a reason.
- **Plugin choices.** Turn plugins off and on, then change the template or projects. Expected: plugins the slides do not need are off and say Not needed, the topic bar starts off, and your choices return when a plugin is useful again.
- **Added plugins.** Add a trusted plugin's script, style and settings, then an ES module. Expected: the plugin runs in the slides without access to the workspace or network; the module is refused with a reason and earlier files stay.
- **Speaker notes and PDF.** Download with and without speaker notes; press S, then print with ?print-pdf. Expected: notes and source paths appear only when included, and every slide prints whole.

## Presentations: slides
Phases: BWA-03, BWA-05

- **Image alignment.** Present projects with wide, tall and small lead images using Research highlight in every theme. Expected: the top of the image lines up with the first section of the body, not its middle; credits stay below it and nothing overlaps.
- **Reading and navigation.** Step through a long plan and a portfolio with Space, the arrow keys and Esc, on a wide screen, a tablet and a phone. Expected: right moves to the next topic, down to more detail, text is readable and nothing is cut off.
- **Finding and pointing.** Use the menu, topic bar, search, pointer, zoom, position dots and Copy on source code. Expected: each works by its listed key or button, and none covers slide content.
- **References and glossary.** Point at, tap and Tab to a numbered reference and an underlined abbreviation. Expected: the right publication or meaning appears, each work is listed once and links open the right record.
- **Diagrams, formulas and code.** Present Pikchr and Mermaid diagrams, a formula, a price such as $5 and highlighted code. Expected: all are legible in light and dark themes, the price stays text, and a diagram that fails leaves a labeled placeholder.
- **Charts, ASPECT and phases.** Present a portfolio with ASPECT levels and a phased plan. Expected: charts agree with their tables and the records, a missing level is shown as such, and phases advance one at a time but all print.

## Planning, project details and globe
Phases: BWA-03, BWA-05

- **Plan lists and fading.** Load a wiki with proposed plans; turn on Fade older plans and Fade older phases. Expected: proposed plans have their own section, older items dim to no less than half, and pointing at or focusing one restores it.
- **Related items and bookmarks.** Open the Related tab of a plan that links to plans, a project file and a folder; bookmark items, then hide or remove their source. Expected: only explicit links are listed and open correctly; bookmarks without a source are hidden and return with it.
- **Diagrams and tables in details.** Open a diagram full screen and close it with Escape; read a wide table while the panel is narrow. Expected: the diagram fills the window and the panel stays open; table rows become cards that name each value.
- **ASPECT and record text.** Open details of a project with ASPECT levels, code and formulas. Expected: chart, levels and descriptions agree by pointer, touch and Tab; code and formulas are drawn as in a presentation.
- **YAML records and images.** Validate, edit and save a YAML activity; use Select to choose a drone image for it. Expected: the record stays YAML, only its image list changes, and unsaved edits elsewhere remain.
- **Portfolio without activities.** Open only a planning wiki, then add a project. Expected: batch actions with nothing to work on are disabled, Dashboard starts collapsed, and both change once an activity is loaded.
- **Globe view and ORNL marker.** Move, tilt and change the map mode and layer, leave and reload; add and then clear a project or overlay. Expected: the globe returns as it was left, Home goes to ORNL, and the ORNL marker shows only on an empty globe.

## Issues and acceptance decision
Phases: All active shared, macOS and Linux phases; Windows rows belong to DWN and Needle is excluded

- **Reconcile evidence.** Attach logs/screenshots/artifact hashes to failed or blocked cases. Record test input and exact reproduction without secrets. Automated fixture passes do not replace native/provider acceptance.
- **Fix and rerun.** Create bounded repair tasks for defects, rerun affected cases after the repair and preserve original outcomes. Do not broaden a failed case into unrelated feature work.
- **Release decision.** Review all Fail/Blocked/N/A rows and outstanding prerequisites. Acceptance requires explicit disposition; unchecked and blocked items are not passes.

Operator: ____________________  Date: ____________________

Decision and outstanding issue IDs: __________________________________________________
