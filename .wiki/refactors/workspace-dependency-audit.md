---
type: Plan
title: Resolve workspace dependency audit findings
description: Remediate the RustSec findings in the workspace lockfile in bounded upgrade groups, then restore the dependency audit gate.
created: "2026-11-11"
updated: "2026-12-16"
difficulty: high
impact: high
package: [acorn-lib, acorn-core, acorn-cli, acorn-host, acorn-schema, acorn-store, acorn-daemon]
tags: [security, dependencies, audit]
status: active
execution: phased
phase_budget_hours: 5
---

# Triage — 2026-12-13

Scope: the working-tree `Cargo.lock` at `0492bffc`, including a concurrent uncommitted `scraper` addition that brings no advisory packages; crate manifests; the `make audit` ignore list; `cargo audit --json` (cargo-audit 0.22.1) after refreshing the advisory database to commit `9af89d8d` (2026-12-11); `cargo tree -i` for every affected package with all features and with default features; a `wasm32-unknown-unknown` check of `acorn-wasm` and `acorn-web`; and `cargo update --dry-run -p` for each package. No manifest, lockfile or Makefile was changed.

# Goal

Restore a passing `make audit` for the workspace. Own dependency and lockfile remediation separately from completed feature plans. Preserve supported behavior and feature boundaries while upgrading dependencies.

# Current evidence

The refreshed scan of 1,378 lockfile packages reports **58 vulnerability entries**. The Makefile's 19 ignores cover one of them (`RUSTSEC-2023-0071`, `rsa`), leaving **57 entries across 23 packages**. That is 5 more entries and one more package than the cached 2026-11-30 count. `curve25519-dalek` and `serde_json` are new. The scan also reports 11 unmaintained, 19 unsound and 3 yanked warnings; `make audit` does not fail on those.

**Stale ignores:** 16 of the 19 Makefile ignores match nothing in the current report: `RUSTSEC-2020-0071`, `2024-0436`, `2025-0056`, `2025-0134`, `2026-0009`, `2026-0037`, `2026-0044` through `2026-0049`, and `2026-0097` through `2026-0099` plus `2026-0104`. The three that still match are `RUSTSEC-2023-0071` (`rsa`, vulnerability), `RUSTSEC-2024-0388` (`derivative`, unmaintained) and `RUSTSEC-2025-0141` (`bincode`, unmaintained).

**Portable surface:** only `serde_json` and `url` reach `acorn-wasm` and `acorn-web` on `wasm32-unknown-unknown`. `ammonia`, `calamine`, `libz-sys`, `lopdf` and `zip` reach those crates only through their native targets. `zstd` is not in the WASM graph, so `RUSTSEC-2026-0410` (WASM allocator shim) does not affect shipped WASM.

## Fixed by semver-compatible lockfile updates (35 entries)

`cargo update --dry-run -p` reaches a patched version for each of these without manifest changes:

| Package | Locked → available | Entries | Path |
| --- | --- | --- | --- |
| `ammonia` | 4.1.2 → 4.2.6 | 6 (XSS, mXSS, CSS `url()`) | direct: `acorn-schema` (optional, native) |
| `cookie` | 0.18.1 → 0.18.4 | 1 | `reqwest`, `cookie_store`, Tauri, `wry` |
| `crossbeam-epoch` | 0.9.18 → 0.9.21 | 1 | `crossbeam`, `crossbeam-deque` |
| `libz-sys` | 1.1.29 → 1.1.33 | 2 | `libgit2-sys`, `libssh2-sys` |
| `pulldown-cmark` | 0.13.4 → 0.13.6 | 2 (wikilink parsing) | `lychee-lib` |
| `quinn-proto` | 0.11.14 → 0.11.19 | 7 | lockfile only: through `quinn` 0.11.9 and both `reqwest` 0.12.28 and 0.13.4; `cargo tree -i` finds no path with all features, all targets and all edge kinds |
| `quinn-udp` | 0.5.14 → 0.5.16 | 1 | lockfile only, as above |
| `rustls` | 0.23.45 → 0.23.49 | 4 | `acorn-server`, `reqwest`, `ureq`, `axum-server`, `hyper-rustls`, `tokio-rustls` |
| `rustls-webpki` | 0.103.15 → 0.103.17 | 1 | `rustls`, `rustls-platform-verifier` |
| `serde_json` | 1.0.150 → 1.0.157 | 3 (stack overflow on untrusted input, `RawValue`) | every workspace crate, including WASM |
| `url` | 2.5.8 → 2.5.9 | 1 (`blob:` origin stack overflow) | most crates, including WASM |
| `webpki-root-certs` | 1.0.7 → 1.0.12 | 1 | `rustls-platform-verifier` |
| `webpki-roots` | 1.0.7 → 1.0.12 | 1 | `ureq` (all-features builds only) |
| `zstd` / `zstd-safe` / `zstd-sys` | 0.13.3 / 7.2.4 / 2.0.16 → 0.13.6 / 7.4.2 / 2.2.0 | 4 | direct: `acorn-lib` `zstd` feature |

## Needs a major upgrade or an upstream release (22 entries)

| Package | Patched | Entries | Owner path | Notes |
| --- | --- | --- | --- | --- |
| `zip` 8.6.0 | ≥ 9.0.5 | 8 IDs | direct: `acorn-lib` (`zip = "8.5.1"`, deflate only), `xtask`; transitive: `anydoc` 0.1.6, `calamine` 0.36.1, `chromiumoxide_fetcher` (`chromiumoxide` feature `zip8` in `acorn-cli` and `acorn-lib`) | `acorn-lib/src/io/archive.rs` writes ZIP entries itself through `by_index` and `enclosed_name`, not `ZipArchive::extract` or `ZipStreamReader`. The extract-specific advisories therefore probably do not apply to ACORN's own extraction path (inference; confirm during migration). The upgrade still has to cover every parent before the entries clear. |
| `zip` 6.0.0 | ≥ 9.0.0 | 7 IDs | build dependency of `libduckdb-sys` 1.10505.0 through `duckdb` (`~1.10505.0`) in `acorn-lib` | Build time only, extracting DuckDB's bundled sources. crates.io lists `duckdb` 1.20001.0. |
| `calamine` 0.36.1 | ≥ 0.39.0 | 2 (spreadsheet panics and unbounded allocation) | `anydoc` 0.1.6 (workspace dependency of `acorn-core` and `acorn-lib`) | Reachable wherever untrusted spreadsheets are converted. crates.io lists `anydoc` 0.2.5. |
| `libsqlite3-sys` 0.37.0 | ≥ 0.39.0 | 1 (bundled SQLite CVE) | `rusqlite` 0.39.0 (workspace; `acorn-lib`, `acorn-store`, `acorn-daemon`, all `bundled`) | crates.io lists `rusqlite` 0.44.0. |
| `rmcp` 1.7.0 | ≥ 3.9.0 | 1 (unbounded Streamable HTTP response buffering) | direct: `acorn-lib` (`rmcp = "1.5.0"`) | Reachable with `mcp-client`, which enables `transport-streamable-http-client-reqwest`. Latest compatible release is 1.8.0; 3.13.0 is available. |
| `lopdf` 0.41.0 | ≥ 0.42.0 | 1 (deeply nested PDF stack overflow) | direct: `acorn-cli` (`=0.41.0`, `pdf` feature); `pdf-inspector` 0.1.7 in `acorn-lib` | The exact pin probably keeps the two in step; crates.io lists `lopdf` 0.48.0 and `pdf-inspector` 1.27.2. |
| `crypto-bigint` 0.5.5 | ≥ 0.7.6 | 1 (timing variability) | `elliptic-curve` 0.13.8 → `p256`/`p384` → `jsonwebtoken` 10.4.0, `openidconnect` 4.0.1 (`acorn-host`) | Upstream major; whether `jsonwebtoken` 12.0.0 or `openidconnect` 4.1.0 move off `elliptic-curve` 0.13 is unverified. |
| `curve25519-dalek` 4.1.3 | ≥ 5.1.0 | 1 (AVX-512 backend arithmetic) | `ed25519-dalek` 2.2.0 → `jsonwebtoken` (via `octocrab` → `lychee-lib`), `openidconnect` (`acorn-host`) | Affects only builds that select the AVX-512 backend; whether any ACORN build does is unverified. |

`rsa` 0.9.10 (`RUSTSEC-2023-0071`, already ignored) reaches `acorn-lib`, `jsonwebtoken` and `openidconnect`. Its only patched line is 0.10.0.

# Boundaries and ownership

- The workspace dependency owner holds the Workspace graph integration lock for every `Cargo.lock` and manifest change below. Gather released that lock on 2026-12-13. Preserve the optional parser graph during updates.
- Phases that edit `Makefile` also coordinate on the CI/build lock. Phases that touch MCP client code coordinate with the Ask capability routing lock.
- Group compatible updates separately from API migrations. Keep advisory ignores limited to documented, reviewed exceptions. Do not add an ignore solely to make the gate pass.
- Rerun `cargo audit` after each phase. Advisories published after 2026-12-11 may add work; record them, don't silently absorb them into an active phase.

# Acceptance criteria

1. Each current unignored finding has a recorded dependency path, affected feature or target, disposition, and owner. (Recorded above on 2026-12-13.)
2. Dependency changes preserve relevant CLI, library, portable/WASM, MCP, and archive behavior through focused checks.
3. A refreshed `make audit` passes, or every remaining exception has an explicit repository-level decision and rationale in the audit policy.
4. The final workspace test and lint gates pass after the dependency graph settles.

# Execution phases

## AUD-02 — Apply semver-compatible lockfile updates

- Status: complete (2026-12-16, awaiting merge)
- Result: `cargo audit --json` (0.23.0, advisory database `6ec1da01`, 2026-12-16) went from 57 unignored vulnerability entries across 24 package versions to **22 across 8**. All 35 targeted entries cleared; no advisory published since 2026-12-11 added work. Remaining: `zip` 8.6.0 (8), `zip` 6.0.0 (7), `calamine` (2), `libsqlite3-sys`, `rmcp`, `lopdf`, `crypto-bigint`, `curve25519-dalek` (1 each), matching AUD-04 through AUD-10.
- New lockfile versions: `ammonia` 4.2.6, `cookie` 0.18.4, `crossbeam-epoch` 0.9.21, `libz-sys` 1.1.33, `pulldown-cmark` 0.13.6, `quinn-proto` 0.11.19, `quinn-udp` 0.5.16, `rustls` 0.23.47, `rustls-webpki` 0.103.17, `serde_json` 1.0.157, `url` 2.5.9 (with `form_urlencoded` 1.2.3), `webpki-root-certs` 1.0.12, `webpki-roots` 1.0.12, `zstd` 0.13.6, `zstd-safe` 7.4.2, `zstd-sys` 2.2.0. `ammonia` 4.2 drops its old `html5ever` 0.35 stack (`cssparser` 0.35, `html5ever`, `markup5ever`, `string_cache`, `tendril` and five more leave the lockfile). `quinn` 0.11.9 and `reqwest` 0.12.28 stay.
- `rustls` is held at 0.23.47, not 0.23.49: 0.23.48 deprecates `rustls::crypto::ring::default_provider` ("no support for post-quantum algorithms"), which `crates/acorn-server/src/runtime/mod.rs` calls, so Clippy `-D warnings` fails. 0.23.46 is the first patched release, so the hold clears all four `rustls` entries. Follow-up: move `acorn-server` to a post-quantum-capable provider, then lift the hold.
- Validation: `make check-wasm` passed. Clippy (`--workspace --all-features --all-targets -D warnings`) reports one pre-existing source lint unrelated to the lockfile: `clippy::std_instead_of_core` on `use std::time::Duration` in `crates/acorn-cli/src/commands/daemon/install.rs:17` (stable 1.100.1). `cargo nextest run`: 3,935 of 3,970 passed; the 35 failures were `acorn-cli` command tests that need `CARGO_BIN_EXE_acorn` (as `make test-ci` sets) and were re-run with it: all 35 passed (175 of 175 in the `check`, `download`, `gather` and `link` command suites). Linux host; the desktop crate needed GTK/WebKit dev packages and a placeholder `frontendDist` to compile.
- Budget: 5 active hours maximum
- Prerequisites: claim the released Workspace graph lock and retain the qualified `scraper` dependency.
- Exact write set: `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Run `cargo update -p` for `ammonia`, `cookie`, `crossbeam-epoch`, `libz-sys`, `pulldown-cmark`, `quinn-proto`, `quinn-udp`, `rustls`, `rustls-webpki`, `serde_json`, `url`, `webpki-root-certs`, `webpki-roots` and `zstd` (which brings `zstd-safe` and `zstd-sys`). Clears the 35 compatible entries. If `quinn` or `reqwest` 0.12.28 drop out of the lockfile instead, record that.
- Focused validation: `cargo audit` shows none of the 35 entries; `make lint`; `make test`; `make check-wasm`; `acorn-schema` sanitizer tests for the `ammonia` change.
- Handoff: Record the new lockfile versions and audit count.

## AUD-03 — Prune stale audit ignores

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: claim the CI/build lock
- Exact write set: `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: CI/build
- Outcome: Remove the 16 ignores that match nothing. Keep `RUSTSEC-2023-0071`, `RUSTSEC-2024-0388` and `RUSTSEC-2025-0141` with a one-line rationale each beside the ignore list.
- Focused validation: refreshed `cargo audit` with the new ignore list reports the same unignored set as before the edit; `make help` still parses.
- Handoff: Record the remaining ignores and their rationales.

## AUD-04 — Migrate direct `zip` users to 9.x

- Status: complete (2026-12-17, awaiting merge)
- Result: `acorn-lib` and `xtask` use `zip` 9.9.0. `ZipFile::name()` now returns `ZipResult<Cow<str>>`; the MCP bundle inspectors return its error, and the unsafe-path error uses `name_raw()` lossily. `enclosed_name`, entry-count, size and mode checks are unchanged. Remaining `zip` 8 parents: `anydoc` 0.1.6, `calamine` and `chromiumoxide_fetcher` (see AUD-05 and AUD-06).
- Budget: 5 active hours maximum
- Prerequisites: AUD-02
- Exact write set: `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/archive.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `xtask/Cargo.toml`, `xtask/src/`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Move `acorn-lib` and `xtask` to `zip` ≥ 9.0.5 and adapt API changes, keeping the existing `enclosed_name`, entry-count, size and mode checks. Confirm which zip advisories applied to ACORN's own extraction path. Clears no audit entries alone while `anydoc`, `calamine` and `chromiumoxide` still pull `zip` 8; record what remains.
- Focused validation: archive and MCP bundle tests in `acorn-lib`, including traversal, symlink, size and entry-count fixtures; `xtask` release packaging check; `make check-wasm`.
- Handoff: Record the remaining `zip` 8 parents.

## AUD-05 — Upgrade `anydoc` to drop vulnerable `calamine` and `zip` 8

- Status: complete (2026-12-17, awaiting merge)
- Result: `anydoc` 0.2.5 (`zip` ^9.5, `pdf-inspector` ^1.14, no `calamine`); `calamine` leaves the lockfile. Owner reviewed the PDF identifier change on 2026-12-17 and accepted it: `tests/fixtures/gather/gather.pdf` now yields 17 more arXiv IDs (the old extractor glued `URLhttps://arxiv.org/...`), and `tests/fixtures/gather/resume.pdf` no longer yields the checksum-invalid `0000-0000-0000-0002`. Fixture expectations updated. Side effect to follow up: the new extractor renders tables as Markdown rows, and bare ORCIDs inside `|...|` cells are no longer discovered (DOIs still are); consider checking the ORCID check digit and allowing `|` as a boundary.
- Budget: 5 active hours maximum
- Prerequisites: AUD-04
- Exact write set: `Cargo.toml`, `crates/acorn-core/`, `crates/acorn-lib/src/io/adapter/`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Move `anydoc` from 0.1.6 to a release whose `calamine` is ≥ 0.39.0 and whose `zip` is ≥ 9.0.5 (0.2.5 is the latest; its dependencies are unverified). Adapt document-conversion call sites. If no release qualifies, record that and split an exception decision.
- Focused validation: document conversion tests for spreadsheet, docx, pdf and epub fixtures; `cargo tree -i calamine` and `cargo tree -i zip@8` show the expected parents; `make check-wasm`.
- Handoff: Record remaining `zip` 8 parents (expected: `chromiumoxide_fetcher` only).

## AUD-06 — Move `chromiumoxide` off `zip` 8

- Status: exception recorded (2026-12-17, owner decision); recheck
- Finding: the latest `chromiumoxide_fetcher` (0.9.1) offers only `zip` ^8 or ^0.6. It unpacks the pinned Chrome for Testing archive from `storage.googleapis.com` with its own extractor (not `ZipArchive::extract`) and trusts that archive by design. It is reached only when PDF rendering has no `--chrome-path`/`CHROME_PATH` and is online, and by `acorn download chromium`.
- Exception: `RUSTSEC-2026-0367`, `0368`, `0369`, `0429`, `0545`, `0546`, `0547` and `0548` are ignored in `make audit` with a comment. **Recheck** for a `chromiumoxide`/`chromiumoxide_fetcher` release on `zip` ≥ 9.0.5 at each audit pass; when one exists, switch the feature in `crates/acorn-cli/Cargo.toml` and `crates/acorn-lib/Cargo.toml` and remove the eight ignores.
- Budget: 5 active hours maximum
- Prerequisites: AUD-05
- Exact write set: `crates/acorn-cli/Cargo.toml`, `crates/acorn-lib/Cargo.toml`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Find a `chromiumoxide` release or feature set (currently `fetcher`, `rustls`, `zip8`) that uses `zip` ≥ 9.0.5, and switch both manifests. If none exists, record an exception proposal for the fetcher path with its reachability.
- Focused validation: PDF rendering tests for the `pdf` feature; `cargo tree -i zip@8` is empty or the exception is recorded.
- Handoff: Record the outcome and the remaining `zip` entries.

## AUD-07 — Upgrade `rusqlite` for bundled SQLite

- Status: complete (2026-12-17, awaiting merge)
- Result: workspace `rusqlite` 0.41.1 with `libsqlite3-sys` 0.39.1 (0.41 is the first release on ^0.39). No source changes were needed.
- Budget: 5 active hours maximum
- Prerequisites: AUD-02
- Exact write set: `Cargo.toml`, `crates/acorn-lib/src/io/database/`, `crates/acorn-store/`, `crates/acorn-daemon/src/`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Move the workspace `rusqlite` from 0.39.0 to a release with `libsqlite3-sys` ≥ 0.39.0 and adapt API changes. Clears `RUSTSEC-2026-0459`.
- Focused validation: `acorn-lib` database tests, `acorn-store` tests and daemon history/scheduler tests.
- Handoff: Record the new versions.

## AUD-08 — Migrate `rmcp` to 3.x

- Status: complete (2026-12-17, awaiting merge)
- Result: `rmcp` 3.15.0. `ServerHandler::call_tool` now returns `CallToolResponse`; the server wraps results in `CallToolResponse::Complete`. `ServerInfo`/`ClientInfo` became the `ServerConfig`/`ClientConfig` aliases. Tool names, schemas and transports are unchanged.
- Budget: 5 active hours maximum
- Prerequisites: AUD-02; coordinate with the Ask capability routing lock
- Exact write set: `Cargo.toml`, `crates/acorn-lib/src/io/mcp/`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Move `rmcp` from 1.x to ≥ 3.9.0 for the `agentic` server and `mcp-client` features. Adapt API changes without changing MCP tool names, schemas or transports. Clears `RUSTSEC-2026-0462`. If the API change exceeds this budget, split the server and client sides into separate phases before starting.
- Focused validation: MCP server and client tests in `acorn-lib`, the WebMCP smoke tests, and an MCP bundle dry run.
- Handoff: Record API changes that affect downstream MCP users.

## AUD-09 — Upgrade `lopdf` and `pdf-inspector` together

- Status: complete (2026-12-17, awaiting merge)
- Result: `pdf-inspector` 1.27.2 and the `acorn-cli` pin `lopdf` =0.45.0. `Document::get_page_content` now returns `Vec<u8>` and ends each stream with a newline; the combined-PDF test compares trimmed content. Identifier changes are recorded under AUD-05 (the same ORCID change appears with any `lopdf` ≥ 0.42).
- Budget: 5 active hours maximum
- Prerequisites: AUD-02
- Exact write set: `Cargo.toml`, `crates/acorn-cli/Cargo.toml`, `crates/acorn-cli/src/`, `crates/acorn-lib/src/io/adapter/`, `Cargo.lock`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Move `pdf-inspector` from 0.1.7 to a release using `lopdf` ≥ 0.42.0, then move the `acorn-cli` exact pin to match. Clears `RUSTSEC-2026-0187`.
- Focused validation: PDF fact-sheet composition tests, combined PDF tests and PDF text extraction fixtures.
- Handoff: Record the new pin.

## AUD-10 — Decide the authentication crypto and DuckDB build findings

- Status: partly complete (2026-12-17)
- Result: `duckdb` ~1.20001.0 drops the `zip` 6 build dependency (7 entries cleared). `crypto-bigint` 0.5.5 and `curve25519-dalek` 4.1.3 remain: `lychee-lib` 0.24 pins `octocrab` ^0.49, which uses `jsonwebtoken` 10 on `ed25519-dalek` 2 and `elliptic-curve` 0.13. `openidconnect` 4.1 moves to `ed25519-dalek` 3 and `p256` 0.14 but cannot clear these alone. Needs exceptions or an upstream `lychee` release.
- Budget: 5 active hours maximum
- Prerequisites: AUD-02
- Exact write set: `Cargo.toml`, `crates/acorn-host/Cargo.toml`, `crates/acorn-lib/Cargo.toml`, `Cargo.lock`, `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: Workspace graph
- Outcome: Check whether `jsonwebtoken` 12.x, `openidconnect` 4.1.x and `octocrab` move off `elliptic-curve` 0.13 (`crypto-bigint`), `ed25519-dalek` 2 (`curve25519-dalek`) and `rsa` 0.9, and whether a newer `duckdb` drops its `zip` 6 build dependency. Upgrade where a compatible upstream exists. Otherwise write a reviewed exception for each remaining ID: which builds use the AVX-512 backend, where the timing-sensitive code runs, and why a build-time `zip` 6 is acceptable.
- Focused validation: OAuth/OIDC and JWT tests in `acorn-host`; `lychee` link-check tests; DuckDB build and query tests; refreshed `cargo audit`.
- Handoff: Record upgrades and exceptions.

## AUD-11 — Restore the audit gate

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AUD-03 through AUD-10
- Exact write set: `Makefile`, `.wiki/refactors/workspace-dependency-audit.md`
- Primary integration lock: CI/build
- Outcome: Run a refreshed `make audit` (including `cargo +nightly udeps`) and record a pass. Any new advisories become their own phases.
- Focused validation: `make audit`, `make lint`, `make test`, `make check-wasm`.
- Handoff: Retire this plan if the gate passes with only documented exceptions.
