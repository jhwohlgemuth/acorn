---
type: Plan
title: Load buckets from an ACRE configuration in the browser workspace
description: Let the browser and desktop workspace read an ACRE configuration file and load every GitHub and GitLab bucket it lists, as one reviewed batch.
created: "2026-12-16"
updated: "2026-12-16"
difficulty: medium
impact: medium
package: [acorn-web, acorn-acre]
tags: [feature, browser, desktop, dioxus, wasm, acre, buckets, github, gitlab, configuration, priority]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-16

Scope: `crates/acorn-web/src/{workspace,session,ui,lib,main}.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/assets/{remote.js,scripts/load-remote-bucket.js}`, `crates/acorn-web/scripts/buckets-smoke.mjs`, `crates/acorn-web/src/tests/{buckets,mod}.rs`, `crates/acorn-web/Cargo.toml`, `crates/acorn-lib/src/io/config/bucket/{mod,source}.rs`, `crates/acorn-lib/src/io/config/application/mod.rs`, `crates/acorn-lib/src/lib.rs`, `crates/acorn-core/src/location/mod.rs`, `docs/src/concepts/acre.md`, and `tests/fixtures/config/`, read at `0a11640c` with a clean tree. This is source inspection only; no build, test, or browser session was run.

# Goal

A workspace user picks an ACRE configuration file (`.acorn.json`, `.jsonc`, `.yaml`/`.yml`, `.toml`, `.ron`). The workspace lists the buckets the file declares, says which it can load, and on confirmation loads every supported bucket through the existing GitHub/GitLab loader. The result is the same as entering each bucket in **Add / refresh bucket** one at a time, applied as a single batch. The file is parsed and fully validated by the portable [`acorn-acre`](../refactors/acorn-acre-crate.md) crate, the same code the CLI uses.

# Owner decisions (2026-12-16)

- This plan and [Extract ACRE into the portable acorn-acre crate](../refactors/acorn-acre-crate.md) are the portfolio's top priority.
- The browser uses `acorn-acre` rather than its own bucket reader. That replaces the earlier proposal to read only the bucket list.
- RON support comes from the optional `acorn-acre` feature `ron`.

# Scope

## In scope

- One local ACRE file chosen in the browser or desktop workspace (same Dioxus code). Size capped at 1 MiB, the same bound as `MAX_TOML_BYTES`.
- Reading `schemaVersion` and `buckets`. Each entry may be a source string or a detailed object (`name`, `description`, and `source`/`codeRepository`/`repository`).
- GitHub and GitLab repository buckets, including folder or file locations and a `Location::Detailed` `revision`, which becomes the requested reference.
- Full ACRE validation through `acorn-acre` before the preview. An invalid configuration shows its diagnostics and loads nothing.
- A preview before any network request: name, provider, location, reference, and a reason for each entry that cannot be loaded.
- Sequential loading with per-bucket progress, the existing limits, validation, and refresh-by-repository-folder behavior.

## Out of scope

- Other ACRE sections (`folders`, `models`, `auth`, `endpoints`, …). Folder `bucket` references are not followed.
- Generic Git, `file:`, Hugging Face, OCI, and BagIt archive buckets. These are listed as unsupported, not loaded.
- Fetching the configuration from a URL, URL intents (`?config=`), or persisting the configuration between sessions.
- Credential changes. Private repositories keep using the existing per-origin saved repository token. ACRE carries no secrets. CLI credential work stays in [Authenticated GitHub and GitLab bucket downloads](repository-bucket-credentials.md).

# Current evidence

- **ACRE types are not available to the browser yet.** [ACR-09](../refactors/acorn-acre-crate.md) changes this. `ApplicationConfiguration` and `Bucket` live in `acorn-lib::io::config`. `crates/acorn-lib/src/lib.rs:16-17` compiles `io` only with `analysis` (or the narrower `mcp-client`/`acp` builds). `acorn-web` depends on `acorn-core` (`alloc`), `acorn-schema`, and `acorn-analysis` (`alloc`), not `acorn-lib` (`crates/acorn-web/Cargo.toml:16-37`).
- **Portable pieces exist.** `Repository` (`git`/`github`/`gitlab`/`huggingface`/`oci`, tagged by `provider`, `location` alias `uri`) and `Location` (simple string or `{scheme, uri, revision}`) are in `acorn-core::location` (`crates/acorn-core/src/location/mod.rs:20-82`). `acorn-web` already has `serde_json`, `jsonc-parser`, `serde_norway` (YAML), and `acorn_core::util::decode_toml_value` (`crates/acorn-core/src/util/alloc/toml/mod.rs:16`). It lacks `ron`; the workspace pins `ron = "=0.12.2"` with default features off (`Cargo.toml:135`).
- **CLI classification of source strings.** In `Repository::parse` (`crates/acorn-lib/src/io/config/bucket/source.rs:247-286`), a string without a scheme, or a Windows path, becomes generic `Git` (local). `file:` becomes `Git`. HTTPS `github.com`/`www.github.com` becomes `GitHub`. Any other HTTPS host becomes `GitLab` with no ID. Embedded credentials and other schemes are rejected. Detailed entries accept the `codeRepository` and `repository` aliases (`source.rs:66-70`).
- **The browser URL parser is stricter and different.** `parseRemoteBucket` (`crates/acorn-web/assets/remote.js:416-441`) treats a bare `owner/repo` as GitHub, and rejects non-HTTPS URLs, ports, queries, credentials, and private or loopback hosts. The workspace must therefore classify strings the CLI way *before* calling the loader. Otherwise a scheme-less local path would be loaded as a GitHub repository.
- **The single-bucket flow is one inline closure.** The `remote-loader` form `onsubmit` closure (`crates/acorn-web/src/workspace.rs:600-650`) calls `script::load_remote_bucket(url, ref, scope, progress)` (`crates/acorn-web/src/script/mod.rs:437-456`). It decodes the JSON result into `WorkspaceBucket` and `Selection`, refuses incomplete or over-limit downloads, merges with `Workspace::with_bucket`, validates JSON files with `validate_files` (`crates/acorn-web/src/ui.rs:2317`), rejects the result if the workspace changed during the load, and only then sets the signal. Reusing it for a batch requires extracting the result-to-workspace step.
- **Limits are session-wide.** `session::LIMITS_LABEL` is "16 MiB per file · 10,000 files · 256 MiB stored total" (`crates/acorn-web/src/session.rs:21`). `with_bucket` refuses a combined workspace over those limits (`session.rs:460`).
- **Configured buckets are loaded unfiltered by the CLI.** `acorn download` without a URL uses `ApplicationConfiguration::sources(config, url)` (`crates/acorn-cli/src/commands/download/mod.rs:182`). *Inference, not verified:* `whitelist.buckets` (`application/mod.rs:719-724`) is not applied to configured buckets. No bucket-path use of it was found; the only whitelist consumers found were models and the CLI `--whitelist` argument. CFB-01 must confirm this.
- **Fixtures.** `tests/fixtures/config/` has `with_github_buckets.json` (2 buckets), `with_remote_buckets.{json,yaml}` (3), `with_buckets.jsonc`, `with_buckets_ornl.json`, `with_local_buckets.json`, and a `ron/` folder, all already parsed by `acorn-lib` tests (`crates/acorn-lib/src/io/config/tests/mod.rs:665-675`). The bundled browser example `crates/acorn-web/assets/examples/.acorn.json` declares one GitLab bucket. Its `test_browser_acre_example_validates` (`tests/mod.rs:642`) validates it against the full model.
- **Browser acceptance harness.** `crates/acorn-web/scripts/buckets-smoke.mjs` serves a built release with Playwright and mocks the repository routes. It is run by hand after `make web-build`; no Make target wires it in.
- **Concurrent writers.** [ACK-02](assisted-rad-workspace.md) writes `crates/acorn-web/src/session.rs`. This plan avoids `session.rs`. If CFB-03 finds that it must touch that file, serialize with ACK-02.

# Proposed decisions

CFB-01 records the owner's confirmation or replacement of decisions 2–6 before it writes code. Decision 1 is the owner's 2026-12-16 choice.

1. **Parse with `acorn-acre`.** The browser calls `AcreConfiguration::parse` and `validate()`. A configuration that does not validate shows bounded diagnostics and loads nothing.
2. **CLI-equivalent classification.** Loadable entries are exactly the `acorn-acre` buckets whose source is a GitHub or GitLab repository, using the same classification as the CLI (`TryFrom<&str> for acorn_acre::BucketSource`, landed in ACR-04). Every other entry is listed as unsupported, with a reason. A scheme-less string is never treated as GitHub `owner/repo`.
3. **Preview, then one batch.** Nothing is fetched until the user confirms **Load N buckets**. Supported buckets load one after another into a staged copy of the current workspace. The workspace signal changes once, only if every supported bucket loaded completely, within limits, and the workspace did not change meanwhile. Otherwise the previous workspace is kept and the failing bucket and reason are reported.
4. **Additive.** Loading a configuration adds to the workspace, like **Add / refresh bucket**. It refreshes a bucket already loaded from the same repository folder and does not replace other sources.
5. **No whitelist filtering**, mirroring the CLI, if CFB-01 confirms the inference above. If the CLI does filter, the browser applies the same rule.
6. **Format by extension.** `.json`, `.jsonc`, `.yaml`, `.yml`, `.toml`, and `.ron` when `acorn-web` enables `acorn-acre/ron`. Any other extension is refused with the supported list. The configuration is never added to workspace files or stored. Input is capped at 1 MiB.

# Dependencies

- [ACR-09](../refactors/acorn-acre-crate.md) (portable root type and parsing) gates CFB-01. [ACR-10](../refactors/acorn-acre-crate.md) (RON feature) gates CFB-02. CFB-03 has no ACR dependency and can run before them.
- CFB-01 and CFB-02 change `crates/acorn-web/Cargo.toml` and `Cargo.lock` under the Workspace graph lock, so they serialize with ACR-02, ACR-10, [AUD-02](../refactors/workspace-dependency-audit.md) and MUD-01.
- CFB-03 and CFB-04 share `crates/acorn-web/src/workspace.rs` and run in order. Neither touches the ACK write sets, except the `session.rs` caveat above.

# Acceptance criteria

- Each shared fixture yields the same validity, bucket count and classification in the browser as in the CLI, because both use `acorn-acre`. Local, `file:`, Hugging Face, OCI, and generic Git entries are reported as unsupported, never fetched.
- A scheme-less source string is never sent to the loader as `owner/repo` GitHub.
- Invalid ACRE (including unsupported schema versions and unknown fields), malformed input, unsupported extensions, and files over 1 MiB are refused before any network request, with `acorn-acre` diagnostics or a specific message.
- In the mocked browser smoke test, a configuration listing one GitHub and one GitLab bucket loads both in one batch. If a forced failure or limit breach hits the second bucket, the previous workspace is left byte-for-byte unchanged and the failing bucket is named.
- Single-bucket **Add / refresh bucket** behavior and its existing tests are unchanged.
- `docs/src/concepts/acre.md` and `README.md` describe the workflow and the supported providers.
- `make lint`, `make test`, `make check-wasm`, and `make web-check` pass, and the wiki validator passes after retirement.

# Execution phases

## CFB-01 — Classify validated ACRE buckets for the workspace

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: [ACR-09](../refactors/acorn-acre-crate.md) has landed. The owner confirms decisions 2–6. Confirm the `whitelist.buckets` inference against current code first.
- Exact write set: `crates/acorn-web/Cargo.toml`, `Cargo.lock`, `crates/acorn-web/src/acre_buckets.rs` (new), `crates/acorn-web/src/lib.rs`, `crates/acorn-web/src/tests/acre_buckets.rs` (new), `crates/acorn-web/src/tests/mod.rs`, `.wiki/features/acre-workspace-buckets.md`
- Primary integration lock: Workspace graph (secondary: Library roots for `acorn-web` `lib.rs`)
- Outcome: `acorn-web` depends on `acorn-acre` (`alloc`). A pure, documented function picks the format from the file name, enforces the 1 MiB cap, and parses and validates with `acorn-acre`. It returns either bounded diagnostics, or an ordered list in which each entry is a loadable request (`name`, `url`, `reference`) or an unsupported entry (`index`, `name`, `reason`). It obeys the repo rules: no `?`, no early returns, and `///` docs.
- Focused validation: `cargo nextest run --package acorn-web acre_buckets`, with cases over every bucket fixture in `tests/fixtures/config/` and the bundled example; `make web-check`.
- Handoff: Record the confirmed decisions in this plan. CFB-04 becomes eligible once CFB-03 has landed.

## CFB-02 — Enable RON ACRE files in the workspace

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: CFB-01 and [ACR-10](../refactors/acorn-acre-crate.md). ACR-10 must have recorded that `acorn-acre/ron` builds for `wasm32-unknown-unknown`. If it does not, drop `.ron` from decision 6 instead.
- Exact write set: `crates/acorn-web/Cargo.toml`, `Cargo.lock`, `crates/acorn-web/src/acre_buckets.rs`, `crates/acorn-web/src/tests/acre_buckets.rs`
- Primary integration lock: Workspace graph
- Outcome: `acorn-web` enables `acorn-acre/ron`, and `.ron` configurations classify identically to the equivalent JSON.
- Focused validation: `cargo nextest run --package acorn-web acre_buckets`, including the `tests/fixtures/config/ron/` bucket cases; `make web-check`; `make check-wasm`.
- Handoff: RON evidence; no UI change.

## CFB-03 — Extract the staged single-bucket merge

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (independent of ACR)
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/tests/buckets.rs`
- Primary integration lock: browser workspace loader (`workspace.rs` remote-load flow)
- Outcome: The JSON-result-to-staged-`Workspace` step of the `remote-loader` closure becomes a named, testable method or function. It covers provenance decoding, the incomplete/limit refusal, and `with_bucket`. It takes a base `Workspace` and returns `Result<Workspace, String>`, so a batch can fold over it. The form keeps identical messages and behavior. No `session.rs` change. If one proves necessary, stop and serialize with ACK-02.
- Focused validation: `cargo nextest run --package acorn-web buckets`; the existing bucket tests pass unchanged, plus new cases for the incomplete and over-limit refusals on the extracted step; `make web-check`.
- Handoff: The extracted signature, for CFB-04.

## CFB-04 — Load every configured bucket from a chosen ACRE file

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CFB-01, CFB-03
- Exact write set: `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/buckets.rs`
- Primary integration lock: browser workspace loader (`workspace.rs` remote-load flow)
- Outcome: Inside the remote-bucket panel, **Load buckets from ACRE configuration** opens a file chooser. The preview shows `acorn-acre` diagnostics for an invalid file, or lists each entry as loadable or unsupported (with its reason). **Load N buckets** runs the loads one after another, reporting progress "Bucket i of N: name/location". It folds each result through the CFB-03 step onto a staged copy and validates JSON files once. Then it either commits once, with a summary of buckets, files, skipped entries, and unsupported entries, or reports the first failure and leaves the workspace unchanged. The concurrent-change guard matches the single-bucket path. Controls stay disabled while a single or batch load is running.
- Focused validation: `cargo nextest run --package acorn-web buckets` (batch fold: all succeed, second fails, combined over limit); `make web-check`.
- Handoff: The UI flow is ready for browser acceptance in CFB-05.

## CFB-05 — Accept the batch in the mocked browser smoke test and document it

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CFB-04 (and CFB-02 if RON is retained)
- Exact write set: `crates/acorn-web/scripts/buckets-smoke.mjs`, `crates/acorn-web/scripts/fixtures/acre-buckets.acorn.yaml` (new), `docs/src/concepts/acre.md`, `README.md`
- Primary integration lock: none (leaf script and documentation)
- Outcome: The smoke test uploads an ACRE file with one GitHub bucket, one GitLab bucket, and one `file:` entry. It asserts the preview, the two mocked loads, the single commit, and that `file:` was never requested. A forced failure on the second bucket must leave the workspace unchanged. The ACRE guide gains a "Load configured buckets in the workspace" section, and `README.md` gets a one-line pointer.
- Focused validation: `make web-build`, then `node crates/acorn-web/scripts/buckets-smoke.mjs`; local Markdown link check.
- Handoff: Smoke output recorded in this plan's evidence. CFB-06 becomes ready.

## CFB-06 — Integrate, validate, and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: CFB-01 through CFB-05
- Exact write set: `.wiki/features/acre-workspace-buckets.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: none (serialized final gates)
- Outcome: Run the serialized workspace gates. Record the evidence in `docs/src/concepts/acre.md` and the tests. Then delete this plan and its index, network, and lane entries.
- Focused validation: `make lint`, `make test`, `make check-wasm`, `make web-check`, and `python3 .claude/skills/planning/scripts/validate_wiki.py .`
- Handoff: Plan retired; no remaining work.
