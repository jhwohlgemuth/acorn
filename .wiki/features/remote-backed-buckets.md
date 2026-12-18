---
okf_version: "0.1"
type: Plan
title: Read repository buckets on demand and scale local saving
description: Let a GitHub or GitLab bucket or wiki live in the browser workspace without a local copy, move it to a saved copy and back without reloading, and keep 1,000+ file workspaces responsive.
created: "2026-12-18"
updated: "2026-12-18"
difficulty: high
impact: high
package: [acorn-web]
tags: [browser, workspace, indexeddb, github, gitlab, local-first, performance]
status: planned
execution: phased
phase_budget_hours: 5
---

# Outcome

A person can load a repository bucket or `.wiki` into the browser workspace in one of three storage modes and move between them at any time without reloading the bucket or losing edits:

| Mode | What stays on this device | Works offline | Reload cost |
| --- | --- | --- | --- |
| **Read from repository** (`remote`) | The bucket's source and file listing (manifest) and any files edited locally. Contents live only in memory for the tab. | No (the listing and edited files only) | Fetches contents again from the pinned commit |
| **Keep what I open** (`cached`) | Manifest, edits and every file fetched so far | Partly | Fetches only files not yet cached |
| **Keep a local copy** (`saved`, today's behavior) | Manifest, edits and every file | Yes | None |

All three modes share one manifest and one content-addressed file store, so changing mode only adds or removes stored file bodies. Separately, loading and editing a workspace of 1,000+ files (the ACORN `.wiki` is the reference) stays responsive, with budgets recorded by a repeatable scale smoke.

# Current evidence

Source inspection at `ce76430d` (main, clean tree) on 2026-12-18, plus the storage measurements below.

- **Loading.** `loadRemoteBucket` in [remote.js](../../crates/acorn-web/assets/remote.js) lists the tree (GitHub `git/trees` recursive, GitLab `repository/tree` keyset pages), filters supported paths, then downloads every file: GitHub one `git/blobs/{sha}` request per file, GitLab GraphQL batches of 50 with REST fallback. Contents become UTF-8 strings or, for PNG/JPEG/WebP/PDF, base64 `data:` URLs. Limits: 10,000 files, 16 MiB per file, 256 MiB total. The result records `source` (provider, host, project, path, commit `revision`), and [session.rs](../../crates/acorn-web/src/session.rs) keeps it as `WorkspaceSource`/`WorkspaceBucket`. Blob ids (`sha`/`id`) are read but not kept.
- **Saving.** A `use_effect` in [main.rs](../../crates/acorn-web/src/main.rs) runs on every change to the `workspace` signal, including selection-only changes, once restore has finished. It clones the `Workspace`, builds `storage_update` (another clone of everything except `files`, including all `validations`, plus every path and the files whose `Arc` changed), and passes the update to `save_workspace` in [script/mod.rs](../../crates/acorn-web/src/script/mod.rs) as a JSON literal inside the evaluated script (`js!`). [workspace-storage.js](../../crates/acorn-web/assets/workspace-storage.js) rebuilds the full file list from its baseline, writes changed files to IndexedDB `acorn.workspace` (`files` keyed by path; images as `Blob`), writes `state` (all metadata), and falls back to one localStorage key below 33 MiB. A successful save sends `acorn.workspace.changed.v1`; every other window then runs a **full** `restore()` and deserializes the whole workspace again. There is no way to opt out of saving.
- **Derived views.** `use_memo` over the whole workspace recomputes planning (`planning/mod.rs`, `planning/detail/panel.rs`), the planning search corpus (`planning/search.rs`), planning sources (`workspace.rs`) and the research graph and keywords (`research_graph.rs`) on any workspace change, selection included.
- **Repository facts checked 2026-12-18.** `raw.githubusercontent.com/{owner}/{repo}/{commit}/{path}` answers a simple GET with `access-control-allow-origin: *`, but answers the `Authorization` preflight with 403, so token-authenticated reads must stay on the API. GitHub's REST limit is 60 requests an hour without a token and 5,000 with one ([rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)). The current loader already exceeds 60 requests for any bucket over about 58 files without a token. GitHub tree `sha` and GitLab tree `id` are git blob ids, so file bodies can be verified and keyed by them.

## Storage-layer measurements

Chromium (Playwright, headless, 4-vCPU cloud container) loaded `workspace-storage.js` alone on a blank page and replayed the app's `saveChanges` calls on the real ACORN `.wiki` at `ce76430d`: **1,140 supported files, 54.4 MiB on disk (289 images, 38.5 MiB; 11 PDFs, 4.9 MiB), 72.2 M characters once images and PDFs are base64.**

| Operation | Result |
| --- | --- |
| First save (all files) | 1.93 s; update payload 70.0 MiB of JSON |
| One edited Markdown file | 3–6 ms (5 runs); payload 234 KiB, almost all paths and metadata |
| Selection change only | 2–3 ms (5 runs) |
| Restore in a new storage instance | 1.15 s |
| Evaluating the 70 MiB update as a script literal | 235 ms (`JSON.parse` 98 ms) |

**Inference, not yet measured in the app:** steady-state IndexedDB writes are not the slowdown seen after loading the ACORN wiki. The likely costs are on the Rust/WASM side and in cross-window sync: whole-workspace clones and the ~234 KiB metadata round trip on every change (selection included); planning, search and graph memos rebuilding over 1,140 files on every change; 72 M characters of content held in WASM memory and again in the JS baseline map; and a full 70 MiB restore and deserialize in every other open window after each save. RWB-01 attributes the time before any of RWB-02..06 change code.

# Local-first principles applied

The design follows the seven ideals in Kleppmann et al., [Local-first software](https://www.inkandswitch.com/local-first/) (2019):

1. **Fast.** Every mode reads from memory or IndexedDB once a file is present. Network fetches never block the UI thread and show progress per bucket.
2. **Multi-device.** The repository is the sync point. A `remote` bucket on a second device costs only a listing and the files opened.
3. **Offline.** `saved` works fully offline. `cached` works for files already fetched. `remote` shows the tree from its manifest and marks files as unavailable instead of failing the workspace.
4. **Collaboration.** Edits are local and never pushed. Refreshing to a newer commit shows which locally edited files changed upstream.
5. **Longevity.** The manifest pins provider, host, project, path and commit. Content-addressed bodies remain valid across modes and refreshes.
6. **Privacy.** `remote` writes no file body to IndexedDB, localStorage, the Cache API or the HTTP cache (`cache: "no-store"`). Tokens stay in sessionStorage, as today.
7. **User control.** Mode is per bucket, shown on the bucket, and reversible. Edited files are always stored locally in every mode, so changing mode or reloading never discards work. Clear app data removes everything.

# Design

## One manifest, content-addressed bodies

- **Manifest** per bucket: source identity (existing `WorkspaceSource`), storage mode, and one entry per accepted file: `path`, `size`, `blob` (git blob id: SHA-1 or SHA-256 hex), `mime`. About 150 bytes per entry, so roughly 170 KiB for the ACORN wiki.
- **Blob store** (IndexedDB object store `blobs`): key `blob id`, value text or `Blob`, plus byte size. A body is written once, whichever bucket or revision references it.
- **Overlay** (`files` store, keyed by workspace path): files with no blob id. These are local files, and repository files edited locally.
- **Workspace in memory** remains a list of `SuppliedFile` values. Bodies come from the overlay, then the blob store, then the network.

Mode changes:

- **`remote` → `cached` / `saved`.** Write the bodies already in memory to `blobs`. For `saved`, also fetch and write any missing bodies, then flip the mode in the same transaction as the last write. No reload, no path changes, and the overlay is untouched.
- **`saved` / `cached` → `remote`.** Flip the mode first, then remove blob bodies that no remaining `saved` or `cached` manifest references. The overlay is untouched.
- **Refresh to a newer commit.** Fetch the new listing, compare blob ids, and fetch only the bodies that changed. Edited files whose upstream blob changed are listed for the person to choose: keep local, take upstream, or download both.

## Network reads

- Bodies are fetched by blob id from the pinned commit only, so a bucket never mixes revisions.
- With no token, public GitHub reads use `raw.githubusercontent.com` by commit, which does not count against the 60-request API limit. With a token, reads use the API, as today. GitLab keeps its GraphQL batches.
- Each body is checked against its git blob id (`crypto.subtle` SHA-1/SHA-256 over `blob <size>\0<bytes>`) before use.
- In-flight requests for the same blob are shared. A bounded worker pool is used (6 for GitHub, 2 for GitLab, as today).
- Failures leave the file as unavailable and name the cause (offline, token required, rate limit with its reset time, not found). They never drop the bucket.

## First release hydrates eagerly

Planning, search, validation and the graph assume every body is present. The first `remote` release therefore fetches every body into memory on load and on reload, exactly as today, but stores none of them. RWB-13/14 add per-view on-demand fetching only if RWB-01 and RWB-15 show eager hydration over budget for real repositories.

## Saving 1,000+ files

- **Derived views** depend on a cheap file-set identity (paths plus content `Arc` pointers) rather than the whole workspace, so selection and validation changes stop rebuilding planning, search and graph data.
- **Save path** borrows instead of cloning. It sends metadata only when metadata changed and paths only when the file set changed, and skips the save when nothing persisted changed.
- **Cross-window sync** sends the new revision and changed paths. Other windows read just those records instead of a full restore.
- **Binary assets** stay as `Blob`s in JS, with Rust holding a small reference (blob id, mime, size). This removes about 51 MiB of base64 from WASM memory and the save and restore payloads for the ACORN wiki. Viewers use object URLs.
- **Content-addressed saving** (RWB-07) makes a refresh or a second bucket write only new bodies.

# Decisions

Recommended defaults. The owner may change them before the phase that uses each one starts.

- **D1, default mode.** New loads default to **Keep a local copy** (today's behavior, local-first). The load dialog offers the other two modes, and the choice is remembered for the session only.
- **D2, `cached` rung.** Included, opt-in. It is the gradual path from `remote` to `saved`.
- **D3, no hidden copies in `remote`.** Requests use `cache: "no-store"`, and nothing is written to the Cache API or a service worker cache (coordinate with [BWP-08](../refactors/browser-performance.md#bwp-08--cache-hashed-assets-for-repeat-visits), which must exclude repository hosts).
- **D4, eager hydration first.** Lazy per-view hydration is gated on measurements.
- **D5, no write-back.** Pushing edits to GitHub or GitLab is out of scope.

# Dependencies and boundaries

- RWB-01 shares the browser release measurement lock with [BWP-03](../refactors/browser-performance.md#bwp-03--measure-the-rust-operation-path-on-bundled-examples). Run them one after the other on the same build.
- RWB-02..06 (saving performance) do not depend on RWB-07..12 (storage modes) and can land first. RWB-07 assumes RWB-03's save protocol.
- RWB-08 changes the GitHub read path. The CLI's [authenticated bucket downloads](repository-bucket-credentials.md) (RBC) are native and do not share files.
- Storage schema changes (RWB-07) must keep migration from schema 2 and the localStorage fallback. They serialize with any [ABW](acorn-browser-workspace/index.md) phase that writes `workspace-storage-smoke.mjs`.
- WebMCP tools see the same in-memory workspace. An unavailable body is reported as unavailable rather than as empty content.

# Validation

- Scale smoke (RWB-01, then each performance phase): ACORN `.wiki` at a fixed commit served through a GitHub API fixture route, release build, Chromium. It records load, first save, edit save, selection, Planning open, reload restore and second-window sync, each as the median of 5, plus WASM and JS heap size.
- `node --test crates/acorn-web/assets/workspace-storage.test.mjs crates/acorn-web/assets/remote.test.mjs` and `scripts/workspace-storage-browser.test.mjs` for storage and loader changes.
- `cargo test -p acorn-web --bins -- workspace` for Rust model changes.
- `scripts/buckets-smoke.mjs` and `scripts/tab-sync-smoke.mjs` against `make web-pages`, at `/` and `/acorn`.
- Privacy check for `remote`: after load, edit and reload, IndexedDB `blobs` holds no body for the bucket, `files` holds only edited paths, and localStorage holds no file content.

# Acceptance criteria

- The ACORN `.wiki` loads as `remote`, survives reload by fetching again from the same commit, and writes only its manifest and edited files locally.
- Any bucket moves between the three modes in place. Edits survive every change and every reload. Promotion to `saved` then works offline.
- Refreshing to a newer commit fetches only changed bodies and reports conflicts with local edits.
- Public GitHub buckets of more than 60 files load without a token. Rate-limit and token errors name the cause and the reset time.
- With the ACORN `.wiki` loaded, an edit or selection change has no main-thread task over 100 ms, and second-window sync stays under 250 ms (target budgets; RWB-01 may revise them with recorded numbers).
- The `acorn-web` README describes the modes, the privacy guarantees and the measured budgets.

# Execution phases

## RWB-01 — Record a 1,000+ file workspace scale baseline

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: not concurrent with BWP-03 (same release build lock)
- Exact write set: `crates/acorn-web/scripts/workspace-scale-smoke.mjs` (new), `crates/acorn-web/README.md`, `.wiki/features/remote-backed-buckets.md`
- Primary integration lock: browser release measurements
- Outcome: A release-build smoke loads the ACORN `.wiki` at a fixed commit through a GitHub API fixture route, then records the medians listed under Validation. A Chromium performance trace attributes the largest main-thread tasks to save effect, memo recomputation, script evaluation, restore and rendering. Budgets in the acceptance criteria are confirmed or revised with numbers.
- Focused validation: run the smoke 3 times and check that the medians are stable to within 20%. Commit the trace summary, not the trace.
- Handoff: Record the attribution table in this plan's evidence and README. Mark RWB-02..06 ready or remove any phase the trace shows is negligible.

## RWB-02 — Stop rebuilding planning, search and graph data on selection changes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-01 shows memo recomputation as a measurable cost
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/planning/mod.rs`, `crates/acorn-web/src/planning/detail/panel.rs`, `crates/acorn-web/src/planning/search.rs`, `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace signal model
- Outcome: A `FileSet` memo (paths and content `Arc` pointers, compared by pointer) is provided in context. Expensive memos read it instead of the whole workspace, so selection and validation changes do not recompute them.
- Focused validation: `cargo test -p acorn-web --bins -- workspace planning`. A unit test shows that a selection change leaves the `FileSet` equal. Run the scale smoke for the selection and edit medians.
- Handoff: Record before and after medians.

## RWB-03 — Send only what changed when saving

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-01
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace storage protocol
- Outcome: `storage_update` borrows the workspace. The update carries metadata only when it changed and the path list only when the file set changed. `saveChanges` keeps the last metadata and paths. Saves that would persist nothing are skipped.
- Focused validation: storage node tests for metadata-only, paths-only and no-op updates. The workspace-storage browser test. The scale smoke edit and selection medians, and payload size.
- Handoff: Record payload sizes before and after.

## RWB-04 — Sync other windows by changed paths

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-03
- Exact write set: `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/window_sync.rs`, `crates/acorn-web/assets/window-sync.js`, `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/window-sync.test.mjs`, `crates/acorn-web/scripts/tab-sync-smoke.mjs`
- Primary integration lock: workspace storage protocol
- Outcome: The change notice carries the new revision and changed paths. Other windows read only those records and apply them. A revision gap falls back to a full restore.
- Focused validation: window-sync node tests, `tab-sync-smoke.mjs`, and the scale smoke second-window median.
- Handoff: Record the second-window median.

## RWB-05 — Keep image and PDF bytes out of WASM memory

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-01 attributes measurable time or memory to base64 content
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace file content model
- Outcome: Binary files are held as JS `Blob`s in an asset registry. `SuppliedFile` content for them becomes a short `workspace-asset:` reference (blob id or digest, mime, size). Storage writes the `Blob` directly. `data:` URLs from older saves are converted when restored.
- Focused validation: storage and loader node tests, and Rust workspace tests for reference round trips. Scale smoke heap size and restore median.
- Handoff: Hand the reference format to RWB-06. Until RWB-06 lands, viewers resolve references through a compatibility shim that returns a `data:` URL.

## RWB-06 — Show and export binary assets from references

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-05
- Exact write set: `crates/acorn-web/src/media.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/planning/detail/slideshow.rs`, `crates/acorn-web/src/presentation/mod.rs`, `crates/acorn-web/src/host/export.rs`, `crates/acorn-web/assets/effects.js`, `crates/acorn-web/scripts/pages-smoke.mjs`
- Primary integration lock: workspace file content model
- Outcome: Image, slideshow, PDF and export paths use object URLs or bytes from the asset registry. The compatibility shim is removed and object URLs are revoked when a file is removed.
- Focused validation: `pages-smoke.mjs` image, slideshow and PDF views at `/` and `/acorn`, and an export round trip.
- Handoff: Record the heap size with the ACORN wiki loaded.

## RWB-07 — Store manifests and content-addressed file bodies

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-03
- Exact write set: `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/scripts/workspace-storage-browser.test.mjs`, `crates/acorn-web/scripts/indexeddb-smoke.mjs`
- Primary integration lock: IndexedDB workspace schema
- Outcome: Schema 3 adds `manifests` (per bucket: source, mode, entries) and `blobs` (by git blob id). `files` holds the overlay only. Saving writes a body only when its blob id is new. Migration from schema 2 moves repository files into `blobs` when their bucket has a source, and leaves the rest in the overlay. The localStorage fallback stores the manifest and overlay only.
- Focused validation: node tests for migration, deduplication across buckets, overlay precedence and garbage collection of unreferenced blobs, plus the browser storage test and the IndexedDB smoke.
- Handoff: Document the schema in the README storage section.

## RWB-08 — Return a manifest and fetch bodies by blob id

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: none (the loader contract is independent of storage)
- Exact write set: `crates/acorn-web/assets/remote.js`, `crates/acorn-web/assets/remote.test.mjs`, `crates/acorn-web/assets/scripts/load-remote-bucket.js`
- Primary integration lock: remote loader contract
- Outcome: `loadRemoteBucket` also returns the manifest (path, size, blob id, mime). A new `fetchRemoteBlobs(source, entries, options)` verifies git blob ids, shares in-flight requests, honors `cache: "no-store"`, uses `raw.githubusercontent.com` by commit for tokenless public GitHub reads, and reports rate-limit resets. The existing eager load is built on it.
- Focused validation: `node --test crates/acorn-web/assets/remote.test.mjs` with fixtures for raw and API paths, a hash mismatch, a 403 rate limit with reset headers, GitLab batches, and a 61-file tokenless GitHub bucket.
- Handoff: Record that tokenless GitHub loading is no longer bound by the API limit.

## RWB-09 — Keep remote buckets in memory and rehydrate them on reload

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-07, RWB-08
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/scripts/restore-workspace-snapshot.js`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace signal model
- Outcome: `WorkspaceBucket` gains `storage` (`Remote`, `Cached`, `Saved`) and its manifest. Saving a `Remote` bucket sends its manifest and edited files only. Restore shows the tree from the manifest at once, then fetches the bodies from the pinned commit with progress. Unavailable bodies are marked per file, and the bucket stays loaded.
- Focused validation: Rust tests for update contents per mode. A browser test where a `remote` bucket reloads from fixtures and IndexedDB holds no body for it.
- Handoff: RWB-10 adds the controls. Until then the mode is set only by the loader option.

## RWB-10 — Choose and change a bucket's storage mode

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-09
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/scripts/buckets-smoke.mjs`
- Primary integration lock: workspace bucket controls
- Outcome: The load dialog offers the three modes (default per D1). Each bucket shows its mode and offers the other two. Promotion writes bodies in memory, fetches the missing ones with progress, and flips the mode at the end. Demotion flips the mode and then collects unreferenced bodies. Storage status shows bytes per bucket.
- Focused validation: `buckets-smoke.mjs` covering `remote` → `saved` → offline reload → `remote`, with edits kept throughout, at `/` and `/acorn`.
- Handoff: Record the promotion time for the ACORN wiki.

## RWB-11 — Refresh a remote bucket to a newer commit with local edits

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-10
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/src/tests/workspace.rs`, `crates/acorn-web/scripts/buckets-smoke.mjs`
- Primary integration lock: workspace bucket controls
- Outcome: Refresh compares blob ids, fetches only changed bodies, and lists edited files whose upstream changed, with keep local, take upstream, or download both. Edited files are marked "changed locally" in the tree.
- Focused validation: Rust tests for the blob-id diff and conflict list, and a buckets smoke with a fixture commit that changes one edited and one unedited file.
- Handoff: none.

## RWB-12 — Keep fetched files for partial offline use

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-10; D2 confirmed
- Exact write set: `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/scripts/buckets-smoke.mjs`
- Primary integration lock: IndexedDB workspace schema
- Outcome: In `cached` mode each fetched body is written to `blobs` in batches. Offline reload shows cached files and marks the rest as unavailable.
- Focused validation: storage tests for batched writes, and a buckets smoke offline reload after opening a subset.
- Handoff: none.

## RWB-13 — Fetch remote file bodies when a view needs them

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-09, and RWB-01 or RWB-15 numbers showing eager hydration over budget for a real repository
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/src/details.rs`, `crates/acorn-web/src/media.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace file content model
- Outcome: `remote` buckets hydrate `.wiki` Markdown first and every other body when a file is opened. File views show a loading state, and memory is bounded by an LRU that never evicts edited files.
- Focused validation: Rust tests for hydration state, and a browser test that opening one file fetches one body.
- Handoff: RWB-14 handles corpus-wide views.

## RWB-14 — Load all bodies for corpus-wide views on request

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-13
- Exact write set: `crates/acorn-web/src/planning/search.rs`, `crates/acorn-web/src/research_graph.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/operations.rs`, `crates/acorn-web/src/tests/workspace.rs`
- Primary integration lock: workspace file content model
- Outcome: Planning search, the research graph, bulk validation and WebMCP tools state how many bodies are missing and offer to fetch them with progress. Results never treat a missing body as empty.
- Focused validation: Rust tests for missing-body reporting, and a browser test for search over a partially hydrated bucket.
- Handoff: none.

## RWB-15 — Accept storage modes and document them

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RWB-10, RWB-11; RWB-12 if D2 holds
- Exact write set: `crates/acorn-web/scripts/workspace-scale-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/remote-backed-buckets.md`
- Primary integration lock: browser release measurements
- Outcome: The scale smoke runs the ACORN wiki in each mode. The privacy check from Validation passes. The README documents modes, guarantees, rate limits and budgets.
- Focused validation: `make web-pages`, `make web-test-pages` at `/` and `/acorn`, and the scale smoke.
- Handoff: Retire this plan when no phases remain, or keep RWB-13/14 if gated.
