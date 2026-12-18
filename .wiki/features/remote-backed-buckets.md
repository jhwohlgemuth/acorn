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

Source inspection at `ce76430d` on 2026-12-18. RWB-01..06 were implemented the same day on top of `a790d9ca` and committed as `a889fee4`; RWB-07..10 were implemented on top of `a889fee4`.

- **Loading.** `loadRemoteBucket` in [remote.js](../../crates/acorn-web/assets/remote.js) lists the tree (GitHub `git/trees` recursive, GitLab GraphQL `blobs` with `sha`, or REST `repository/tree` keyset pages), filters supported paths, then downloads every file. GitHub reads go through `fetchRemoteBlobs`: `raw.githubusercontent.com` at the commit without a token, `git/blobs/{sha}` with one, `cache: "no-store"`, shared in-flight requests, and each body checked against its git blob id. GitLab uses GraphQL batches of 50 (checked, with a mismatch read again by path) and REST fallback (LFS reads unchecked). Text becomes UTF-8 strings. PNG, JPEG, WebP and `.wiki` PDF bytes are registered as Blobs in the `window.acornAssets` registry ([effects.js](../../crates/acorn-web/assets/effects.js)), and the file content is a `workspace-asset:<mime>;<size>;<hash>` reference. Limits: 10,000 files, 16 MiB per file, 256 MiB total. The result records `source` (provider, host, project, path, commit `revision`), and [session.rs](../../crates/acorn-web/src/session.rs) keeps it as `WorkspaceSource`/`WorkspaceBucket`. The result also has a `manifest` (path, size, blob id, mime per stored file); [load-remote-bucket.js](../../crates/acorn-web/assets/scripts/load-remote-bucket.js) sends it beside `ok`, because `Selection` denies unknown fields, and `StagedBucket::stage` namespaces it into `WorkspaceBucket.manifest` with the `BucketStorage` mode chosen in the load dialog (default `Saved`, remembered for the session). Rate-limited responses raise `RemoteRateLimitError` with the reset time. `acornRemote.hydrate` fetches manifest entries again from the pinned commit through `fetchRemoteBlobs` and reports each failure per file.
- **Saving.** The save effect in [main.rs](../../crates/acorn-web/src/main.rs) compares the workspace with a `StorageBaseline` and sends only new file contents, plus metadata or the path list when they changed; it skips saves that persist nothing. [workspace-storage.js](../../crates/acorn-web/assets/workspace-storage.js) keeps the last metadata and paths, writes IndexedDB `acorn.workspace` schema 3: `files` (one record per path: an overlay body, or a pointer `{ path, blob }`), `blobs` (bodies by git blob id, written once), `manifests` (per bucket: source, mode, upstream entries) and `state`. Rust sends a bucket's loader manifest under `manifests` only when it changes and never in saved metadata; a bucket without one is described from its files (SHA-1, or SHA-256 for 64-digit ids). An unchanged file of a `remote` bucket has no record; its verified body stays in memory by blob id, so a revert in another window needs no fetch. Moving a bucket into or out of `remote` rewrites its files in one transaction with the mode; `saved` ↔ `cached` changes only the manifest. The localStorage fallback stores the same way. Each bucket row offers the three modes and shows the bytes it keeps (`bucketBytes`); promotion to `saved` fetches missing bodies first and keeps the mode unless all arrive.
- **Restore.** A restore returns `remote` buckets with their manifests and without unchanged bodies. `Workspace::pending_bodies` lists what is missing, [main.rs](../../crates/acorn-web/src/main.rs) fetches it per bucket with a progress panel, merges it with `Workspace::with_bodies` (never replacing an edit), and storage adopts `remote` bodies (`StorageBaseline::with_files`) so saving neither hashes nor writes them. Unreadable bodies are listed with their reason and the bucket stays loaded. The selection may name a file still being fetched.
- **Cross-window sync.** A save stores a notice (previous and new revision, changed, removed and, when the set changed, all paths) under `acorn.workspace.changed.v1`. Other windows read only those records and apply them with `Workspace::with_stored_changes`; a revision gap or unusable notice falls back to a full restore.
- **Derived views.** Planning, planning search, planning sources and the research graph read a `FileSet` memo (paths and content pointers, plus sources and buckets), so selection changes do not rebuild them.
- **Repository facts checked 2026-12-18.** `raw.githubusercontent.com/{owner}/{repo}/{commit}/{path}` answers a simple GET with `access-control-allow-origin: *`, but answers the `Authorization` preflight with 403, so token-authenticated reads must stay on the API. GitHub's REST limit is 60 requests an hour without a token and 5,000 with one ([rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)). Since RWB-08 a tokenless public bucket uses three API requests regardless of size. GitHub tree `sha` and GitLab tree `id` are git blob ids, so file bodies can be verified and keyed by them.

## Scale measurements

[`workspace-scale-smoke.mjs`](../../crates/acorn-web/scripts/workspace-scale-smoke.mjs) loads the ACORN `.wiki` at `ce76430d` (1,140 supported files, 54.4 MiB; 289 images, 11 PDFs) through a GitHub API fixture route into a Chromium release build. Medians of 5 runs on a Windows workstation; three baseline sets agreed within 4%.

| Action | Baseline (`a790d9ca`) | After RWB-02..06 |
| --- | --- | --- |
| Load bucket | 7.9 s, longest task 1,585 ms | 5.9 s, 544 ms |
| First save | 2,038 ms, 70.9 MB update | 454 ms, 11.7 MB |
| Edit save | 607 ms, 70.9 MB, longest task 306 ms | 351 ms, 32 KB, 90 ms |
| Second-window sync | 2,199 ms, longest task 1,371 ms | 85 ms, 82 ms |
| Selection change | 178 ms, 302 KB | 168 ms, 191 KB |
| Planning open | 437 ms | 630 ms; profiled side by side both builds spend about 600 ms in Rust |
| Reload restore | 2,750 ms, longest task 1,184 ms | 1,201 ms, 499 ms |
| WASM memory, loaded / reloaded | 782 / 284 MiB | 141 / 52 MiB |

After RWB-07/08 (5 runs, same machine): first save 527 ms (SHA-1 over 54 MiB added about 70 ms), edit save 321 ms with a 64 ms longest task, second-window sync 59 ms, reload restore 977 ms, memory unchanged. Load measured 1.66 s, but the fixture now serves raw bytes rather than base64 API JSON, so it is not comparable.

After RWB-09 (5 runs, `saved` mode): load 1.83 s, first save 605 ms, selection 154 ms (longest task 60 ms), edit save 332 ms (67 ms), second-window sync 67 ms, Planning 461 ms, reload 1,004 ms, WASM 143 / 53 MiB.

After RWB-10, `remote` mode (3 runs, scratch harness on the same fixture): load 1.71 s, first save 221 ms storing 2 files and no blobs, reload to all 1,140 files 1,454 ms with 1,138 raw fetches, promotion to `saved` 410 ms writing 1,140 records and 1,114 blobs (55,694 KiB kept). The two files kept as overlay bodies in `remote` mode are CSVs that begin with a UTF-8 byte-order mark: decoding drops it, so their text no longer matches the blob id and they are stored as edits, which is safe but costs 10 KB.

Remaining costs, not planned here: opening Planning spends about 0.6 s building the portfolio on first view; a selection change still sends about 190 KB of metadata (validation results); the first save still sends 11.7 MB of text. Eager hydration of all bodies (D4) is therefore within budget for this repository.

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

Planning, search, validation and the graph assume every body is present. The first `remote` release therefore fetches every body into memory on load and on reload, exactly as today, but stores none of them. RWB-13/14 add per-view on-demand fetching only if scale-smoke or RWB-15 numbers show eager hydration over budget for real repositories.

# Decisions

The owner accepted D1–D4 and rejected D5 on 2026-12-18.

- **D1, default mode (accepted).** New loads default to **Keep a local copy** (today's behavior, local-first). The load dialog offers the other two modes, and the choice is remembered for the session only.
- **D2, `cached` rung (accepted).** Included, opt-in. It is the gradual path from `remote` to `saved`.
- **D3, no hidden copies in `remote` (accepted).** Requests use `cache: "no-store"`, and nothing is written to the Cache API or a service worker cache (coordinate with [BWP-08](../refactors/browser-performance.md#bwp-08--cache-hashed-assets-for-repeat-visits), which must exclude repository hosts).
- **D4, eager hydration first (accepted).** Lazy per-view hydration is gated on measurements.
- **D5, write-back (rejected as out of scope).** Pushing local edits back to GitHub or GitLab belongs on the long-term plan. These phases do not build it, but they must not prevent it: manifests keep the pinned commit and upstream blob ids, and the overlay keeps every edited path, which together are the base a later commit or merge request needs. Write-back gets its own plan once RWB-11 lands; see Later work.

# Dependencies and boundaries

- RWB-15 holds the browser release measurement lock while it measures; other release measurements, such as [BWP-05](../refactors/browser-performance.md#bwp-05--measure-web-release-optimization-settings), run before or after it, not alongside.
- The CLI's [authenticated bucket downloads](repository-bucket-credentials.md) (RBC) are native and do not share files with the browser read path.
- Storage schema changes (RWB-12) must keep migration from schemas 2 and 3 and the localStorage fallback. They serialize with any [ABW](acorn-browser-workspace/index.md) phase that writes `workspace-storage-smoke.mjs`.
- WebMCP tools see the same in-memory workspace. An unavailable body is reported as unavailable rather than as empty content.

# Validation

- Scale smoke (`node crates/acorn-web/scripts/workspace-scale-smoke.mjs`) after any phase that changes loading, saving or restore: compare its medians with the table above.
- `node --test crates/acorn-web/assets/workspace-storage.test.mjs crates/acorn-web/assets/remote.test.mjs` and `scripts/workspace-storage-browser.test.mjs` for storage and loader changes.
- `cargo test -p acorn-web --bins -- workspace` for Rust model changes.
- `scripts/buckets-smoke.mjs` and `scripts/tab-sync-smoke.mjs` against `make web-pages`, at `/` and `/acorn`.
- Privacy check for `remote`: after load, edit and reload, IndexedDB `blobs` holds no body for the bucket, `files` holds only edited paths, and localStorage holds no file content.

# Acceptance criteria

- The ACORN `.wiki` loads as `remote`, survives reload by fetching again from the same commit, and writes only its manifest and edited files locally.
- Any bucket moves between the three modes in place. Edits survive every change and every reload. Promotion to `saved` then works offline.
- Refreshing to a newer commit fetches only changed bodies and reports conflicts with local edits.
- Public GitHub buckets of more than 60 files load without a token. Rate-limit and token errors name the cause and the reset time.
- With the ACORN `.wiki` loaded, an edit or selection change still has no main-thread task over 100 ms, and second-window sync stays under 250 ms (met after RWB-06 with 90, 72 and 85 ms; RWB-15 rechecks).
- The `acorn-web` README describes the modes, the privacy guarantees and the measured budgets.

# Later work

- **Write-back (D5, long-term).** Commit local edits to GitHub or open a GitLab merge request from the browser. It needs a token with write scope, the pinned commit and upstream blob ids kept by manifests, and the overlay's edited paths. It gets its own plan after RWB-11 lands, so conflicts with upstream changes are already detected.

# Execution phases

## RWB-11 — Refresh a remote bucket to a newer commit with local edits

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (storage modes and rehydration landed 2026-12-18)
- Exact write set: `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/remote.js`, `crates/acorn-web/src/tests/workspace.rs`, `crates/acorn-web/scripts/buckets-smoke.mjs`
- Primary integration lock: workspace bucket controls
- Outcome: Refresh compares blob ids, fetches only changed bodies, and lists edited files whose upstream changed, with keep local, take upstream, or download both. Edited files are marked "changed locally" in the tree.
- Focused validation: Rust tests for the blob-id diff and conflict list, and a buckets smoke with a fixture commit that changes one edited and one unedited file.
- Handoff: none.

## RWB-12 — Keep fetched files for partial offline use

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (D2 accepted; `cached` mode landed 2026-12-18)
- Exact write set: `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/src/main.rs`, `crates/acorn-web/scripts/buckets-smoke.mjs`
- Primary integration lock: IndexedDB workspace schema
- Outcome: A `cached` bucket already keeps every body it holds at its next save, and an offline reload shows them and lists the rest as unavailable. This phase writes fetched bodies to `blobs` in batches while a fetch runs, so an interrupted or partly failed fetch keeps what arrived, and covers the offline reload in a smoke.
- Focused validation: storage tests for batched writes, and a buckets smoke offline reload after opening a subset.
- Handoff: none.

## RWB-13 — Fetch remote file bodies when a view needs them

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: scale-smoke or RWB-15 numbers showing eager hydration over budget for a real repository (the ACORN `.wiki` is within budget; see Scale measurements)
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
- Prerequisites: RWB-11, RWB-12
- Exact write set: `crates/acorn-web/scripts/workspace-scale-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/remote-backed-buckets.md`
- Primary integration lock: browser release measurements
- Outcome: The scale smoke runs the ACORN wiki in each mode. The privacy check from Validation passes. The README documents modes, guarantees, rate limits and budgets.
- Focused validation: `make web-pages`, `make web-test-pages` at `/` and `/acorn`, and the scale smoke.
- Handoff: Retire this plan when no phases remain, or keep RWB-13/14 if gated.
