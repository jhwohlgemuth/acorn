---
type: Plan
title: Extract ACRE into the portable acorn-acre crate
description: Move the ACRE data model, parsing and validation out of acorn-lib into a published, WASM-capable acorn-acre crate with optional RON, and expose ACRE parsing as the eleventh WebMCP tool.
created: "2026-12-16"
updated: "2026-12-16"
difficulty: high
impact: high
package: [acorn-acre, acorn-lib, acorn-service, acorn-wasm, acorn-web, acorn-cli, acorn-daemon, acorn-store, acorn-server, workspace]
tags: [refactor, crate-extraction, portability, wasm, acre, configuration, webmcp, release]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-16

Scope: `crates/acorn-lib/src/io/config/` (`mod.rs`, `application/{mod,auth}.rs`, `bucket/{mod,source}.rs`, `ron.rs`, `transfer.rs`), `crates/acorn-lib/src/lib.rs`, `crates/acorn-lib/src/io/{api/mod.rs,mcp/config.rs,mcp/configuration.rs,sync/}`, `crates/acorn-service/src/{job/mod.rs,model.rs,service.rs,registry.rs}`, `crates/acorn-wasm/{Cargo.toml,src/lib.rs,web/webmcp.js,web/webmcp.d.ts,web/webmcp.test.mjs}`, `crates/acorn-web/tests/webmcp-workspace.mjs`, `docs/src/packages/acorn-web.md`, `scripts/publish-crates.sh`, `xtask/src/main.rs`, `.gitlab-ci.yml`, `Makefile`, and the root `Cargo.toml`, read at `0a11640c` with a clean tree. Source inspection only; nothing was built or run.

# Goal

ACRE has one owner: a published `acorn-acre` crate. It holds the data model, parsing from JSON, JSONC, YAML, TOML and (with the `ron` feature) RON, and validation. It builds for `wasm32-unknown-unknown` and depends only on `acorn-core`, `acorn-schema` and the serde/schemars stack. `acorn-lib` keeps host behaviour (file I/O, JSONC comment-preserving rewrites, path resolution, sync, transfer, terminal output). The browser, the portable service and WebMCP get full ACRE validation, and WebMCP gains an eleventh tool for parsing ACRE.

# Owner decisions (2026-12-16)

- **Separate crate.** ACRE becomes `acorn-acre`, overriding the [crate-boundary epic](crate-boundary-architecture.md) rule that individual schemas stay modules of their owning package. The epic records this exception.
- **Top priority.** This plan and its browser consumer, [ACRE workspace bucket loading](../features/acre-workspace-buckets.md), come before every other plan in the portfolio.
- **RON is optional.** RON parsing sits behind an `acorn-acre` feature named `ron`, off by default.
- **WebMCP.** ACRE parsing becomes the eleventh WebMCP tool.
- **Release.** `acorn-acre` is published to crates.io with the other workspace crates, through the existing release workflow.

# Current evidence

- **Size and mixing.** `io/config` is 4,640 lines. `application/mod.rs` alone is 1,892 lines with 69 functions, and mixes the data model with host behaviour. It imports `acorn_host::{config::resolve_config_path, fs::{file_uri_to_path, SafePath}, terminal::Label}`, `read_file`/`write_file`, `sync::ConfigExt`, a text diff with colour, and `owo_colors`. The struct also carries a JSONC CST field (`cst: Option<CstRootNode>`, `#[serde(skip)]`) for comment-preserving rewrites.
- **Field types live in behaviour modules.** `endpoints` → `io/api/mod.rs::Endpoint` (1,432 lines with HTTP, `secrecy` and `fluent_uri`). `mcp` → `io/mcp/config.rs` (uses `http::Uri` and operation effects). `executors` → `io/mcp/configuration.rs`. `config` → `io/sync::Config`, a generic over four target modules. `auth` → `application/auth.rs`, which uses `acorn_host::auth::{config::{GrantFlow, Persistence, Resource}, entra::{Cloud, Profile}, TokenRequest}`. The host `auth` feature pulls in oauth2, openidconnect, reqwest and tokio.
- **Data-only copies already exist.** `application/mod.rs:55-73` defines a `feature_configuration` module with copies of `ScriptManifestSource`, `DeploymentConfig` and `PowerAutomateConfig`. Builds use these copies when `exec` or `agentic` is off; otherwise the runtime types in `exec/manifest.rs`, `io/api/gitlab/policy.rs` and `io/api/powerautomate/config.rs` take their place. This shows the data and runtime halves can be separated.
- **A dependency cycle must be broken.** ACRE uses `acorn_service::{JobId, JobSchedule, WorkflowAction}` (`application/mod.rs:47,76,244,474-482`; defined in `acorn-service/src/job/mod.rs:74-78` and `model.rs:24`). WebMCP tools call `acorn_service::AcornService` (`acorn-wasm/src/lib.rs:132`). If `acorn-service` is to validate ACRE through `acorn-acre`, these value types have to move into `acorn-acre`. They are used in 31 files: `acorn-lib` 13, `acorn-service` 6, `acorn-daemon` 5, `acorn-cli` 4, `acorn-store` 2, `acorn-server` 1.
- **Host path helpers in validation.** `application/mod.rs` has six uses of `SafePath`, `file_uri_to_path`, `resolve_config_path` and `is_windows`. Bucket string classification (`Repository::parse`, `bucket/source.rs:247-286`) uses `Path::is_windows` and `fluent_uri`. Portable equivalents are needed, or the checks must move to a host layer.
- **Consumers.** `ApplicationConfiguration` is used in 31 `acorn-cli` source files, plus `acorn-analysis` (2), `acorn-daemon`, `acorn-host`, `acorn-schema` and `acorn-web` (1 each), one CLI example and one CLI test.
- **The portable service refuses ACRE today.** `AcornService::validate_standard` (`acorn-service/src/service.rs:125-160`) has no ACRE arm, so `Standard::ApplicationConfigurationResearchEnablement` falls through to the unsupported-standard error.
- **WebMCP has 10 tools.** `crates/acorn-wasm/web/webmcp.js:744-830` registers FAIR, readability, Big-O, crosswalk, diff, discovery, format, identifier, metadata-standard validation and research-activity validation. `webmcp.d.ts:31-40` lists the 10 names, and `crates/acorn-web/tests/webmcp-workspace.mjs:46` asserts the name list. `docs/src/packages/acorn-web.md:134` is stale: it says "nine read-only tools" and omits `acorn_format_metadata`.
- **The release workflow names crates explicitly.** `scripts/publish-crates.sh` publishes an ordered list: `acorn-core`, `acorn-macros`, `acorn-diff`, `acorn-cmd`, `acorn-schema`, `acorn-host`, `acorn-analysis`, `acorn-service`, `acorn-store`, `acorn-lib`, `acorn-server`, `acorn-wasm`, `acorn-tui`, `acorn-cli`, `acorn-daemon`. `cargo xtask check-release-crates` (`xtask/src/main.rs:356-387`) fails when a crates.io workspace package is missing or out of dependency order. `.gitlab-ci.yml:177` runs `publish-crates.sh --check`, and `publish-crates` (`.gitlab-ci.yml:845-854`) publishes on version tags. The CI rule path lists name each crate's `Cargo.toml` (`.gitlab-ci.yml:85-110`) and crate directories (`:350-400`, including `test-portability`). `make check-wasm` (`Makefile:282-292`) lists each portable crate. Internal crates are pinned under `[workspace.dependencies]` (for example `acorn-schema = { version = "0.8.1", … }`, `Cargo.toml:78`) and checked by `cargo xtask check-version`. Each published crate has `docs/src/packages/<crate>.md`.
- **Overlapping plans.** The [authenticated bucket downloads](../features/repository-bucket-credentials.md) plan (RBC-03/04) writes `io/config/bucket/{mod,source}.rs`. The [shared API client contract](api/shared-client-contract.md) plan reshapes `Endpoint`. The Host authentication capability lock (SPD/HCI plans) owns ACRE auth profile translation. Those plans are queued below this one, but a phase already in progress there finishes first.

# Recorded decisions

The owner approved decisions 1–8 as written on 2026-12-16. Changing one now means updating this plan before the affected phase starts.

1. **Dependency floor.** `acorn-acre` depends on `acorn-core` (`alloc`), `acorn-schema` (for `Validate`, `Memory` and agent enums), `serde`, `serde_json`, `serde_norway`, `jsonc-parser`, `schemars`, `bon` and `strum`. It does not depend on `acorn-host`, `acorn-lib`, `acorn-service`, `color-eyre`, `tracing` or any HTTP or async crate. Features: `default = ["std"]`, `alloc`, `std`, `ron`.
2. **Data/runtime split.** `acorn-acre` owns data-only shapes for every ACRE attribute. `acorn-lib` converts them into its runtime types (`Endpoint`, MCP and executor bindings, sync targets, `ScriptManifest`, `DeploymentConfig`, `PowerAutomateConfig`, host auth requests) with `From`/`TryFrom`. The `feature_configuration` copies are deleted in favour of the `acorn-acre` shapes.
3. **Host document wrapper.** The `acorn-acre` root type is `AcreConfiguration` and has no CST field. `acorn_lib::io::config::ApplicationConfiguration` becomes a host document type that holds an `AcreConfiguration` and the optional JSONC CST, and keeps the file, path, sync and diff methods. Existing callers keep compiling while the data model moves. Each type has one owner and nothing is re-exported to hide ownership.
4. **Job vocabulary moves down.** `JobId`, the `JobSchedule` value and `WorkflowAction` move into `acorn-acre`. Scheduling behaviour (coalescing transitions, run state) stays in `acorn-service`, which imports the values from `acorn-acre`.
5. **Portable path rules.** Validation that today needs the host filesystem (safe relative paths, `file:` URI shape, Windows path detection) becomes pure string checks in `acorn-acre`. Checks that need a real filesystem stay in the host wrapper. ACR-01 lists each of the six call sites and where it lands.
6. **Diagnostics.** Parse and validation results use `acorn_schema::validation::ValidationReport` plus serde error positions, with no `color-eyre`. User-facing JSON entry points in `acorn-lib` keep `eserde::json::from_str`, per repository rules.
7. **WebMCP tool.** The tool is named `acorn_parse_acre_configuration`. Input: `{ content: string, format: "json" | "jsonc" | "yaml" | "toml" | "ron" }`, unknown fields rejected, content capped at 256 KiB like the other document tools. Output: `{ valid, schemaVersion, diagnostics (first 100), configuration? }`, where `configuration` is the canonical JSON and is returned only when valid. ACRE carries no secrets by contract. If the WASM build lacks `ron`, `format: "ron"` returns a structured unsupported-format error. The service also gains the ACRE arm in `validate_standard`, so `acorn_validate_metadata_standard` accepts `acre`. Exposing a new operation in the JSON-RPC registry (`registry.rs`) is out of scope unless ACR-01 finds a catalog parity test that requires it.
8. **Release position.** `acorn-acre` is published immediately after `acorn-schema` and before `acorn-host`, `acorn-service`, `acorn-lib` and `acorn-wasm`. It is versioned with the workspace like the other crates.

# Acceptance criteria

- `cargo tree -p acorn-acre --no-default-features --features alloc` contains no `acorn-host`, `acorn-lib`, `acorn-service`, `tokio`, `reqwest`, `color-eyre` or `tracing`. `make check-wasm` builds `acorn-acre` for WASM with `alloc` and with `alloc,ron`.
- Every existing ACRE fixture in `tests/fixtures/config/`, `tests/fixtures/automation/` and `crates/acorn-web/assets/examples/.acorn.json` parses and validates through `acorn-acre` with the same result as before the move. Rejection tests (unknown fields, unsupported schema versions, bad bucket references) still fail with equivalent messages.
- `acorn check`, `acorn format --standard acre`, `acorn export --schema --standard acre`, the daemon reload and the intake commands behave as before. `ACRE_SPEC.md` and the exported JSON schema are unchanged, or the differences are reviewed and documented.
- `acorn_validate_metadata_standard` accepts `acre`. `acorn_parse_acre_configuration` is registered as the eleventh WebMCP tool, with its schema, bounds and error shapes covered by `webmcp.test.mjs` and `webmcp-workspace.mjs`. `docs/src/packages/acorn-web.md` lists all eleven tools.
- `scripts/publish-crates.sh --check` passes with `acorn-acre` in dependency order. CI rules and `make check-wasm` include it. `cargo xtask check-version` passes. `cargo package -p acorn-acre --list` shows only intended files. `docs/src/packages/acorn-acre.md` exists and is linked from the book summary.
- `make lint`, `make test`, `make check-wasm` and `make web-check` pass, and the wiki validator passes after retirement.

# Execution phases

## ACR-01 — Freeze the acorn-acre contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `.wiki/refactors/acorn-acre-crate.md`, `ARCHITECTURE.md`
- Primary integration lock: none (contract only)
- Outcome: The plan gains a verified type inventory: each ACRE attribute, its current definition, its `acorn-acre` data shape and the runtime type `acorn-lib` converts it into. It also lists the six host-path call sites and where each lands, and the exact files that import `JobId`, `JobSchedule` and `WorkflowAction`. `ARCHITECTURE.md` records `acorn-acre` ownership and the epic exception.
- Focused validation: re-open each cited file at the current tree. `python3 .claude/skills/planning/scripts/validate_wiki.py .`
- Handoff: The inventory is recorded in this plan, and ACR-02 becomes ready.

## ACR-02 — Create the crate and add it to the workspace and release workflow

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-01
- Exact write set: `crates/acorn-acre/Cargo.toml` (new), `crates/acorn-acre/src/lib.rs` (new), `crates/acorn-acre/README.md` (new), `Cargo.toml`, `Cargo.lock`, `scripts/publish-crates.sh`, `.gitlab-ci.yml`, `Makefile`, `docs/src/packages/acorn-acre.md` (new), `docs/src/SUMMARY.md`
- Primary integration lock: Workspace graph (secondary: CI/build)
- Outcome: A documented `acorn-acre` crate (decisions 1 and 8) with features `alloc`, `std` (default) and an empty `ron` placeholder. It holds `AcreSchemaVersion` as its first real type, moved from `acorn-lib`, which now imports it. The crate is added to workspace `members`, pinned under `[workspace.dependencies]` at the workspace version, inserted into `publish-crates.sh` after `acorn-schema`, added to the CI release and portability path rules, and added to `make check-wasm` (`alloc` and `alloc,ron`). It gets a package page in the book.
- Focused validation: `bash scripts/publish-crates.sh --check`; `cargo xtask check-version`; `cargo package -p acorn-acre --list`; `make check-wasm`; `cargo nextest run --package acorn-lib acre`
- Handoff: The release wiring is live, and later phases only add modules.

## ACR-03 — Move the job and workflow value types into acorn-acre

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-02
- Exact write set: `crates/acorn-acre/src/job.rs` (new), `crates/acorn-acre/src/lib.rs`, `crates/acorn-service/Cargo.toml`, `crates/acorn-service/src/{job/mod.rs,model.rs,lib.rs}`, plus the import-only updates ACR-01 lists in `acorn-lib`, `acorn-service`, `acorn-daemon`, `acorn-cli`, `acorn-store` and `acorn-server` (31 files at `0a11640c`)
- Primary integration lock: Service/RPC contract
- Outcome: `JobId`, the `JobSchedule` value and `WorkflowAction` are owned by `acorn-acre`. `acorn-service` keeps the scheduling behaviour and depends on `acorn-acre`. There is no dependency cycle and no compatibility re-export.
- Focused validation: `cargo nextest run --package acorn-service`; `cargo nextest run --package acorn-daemon`; `cargo nextest run --package acorn-store`; `make check-wasm`
- Handoff: `acorn-service` can now depend on ACRE values for ACR-11.

## ACR-04 — Move bucket, folder, member, variable and whitelist values

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-03. No RBC-03 or RBC-04 phase may be in progress.
- Exact write set: `crates/acorn-acre/src/{bucket.rs,folder.rs,whitelist.rs,lib.rs}` (new modules), `crates/acorn-acre/tests/buckets.rs` (new), `crates/acorn-lib/src/io/config/{mod.rs,bucket/mod.rs,bucket/source.rs,application/mod.rs}`
- Primary integration lock: API/config roots (secondary: Transfer/archive)
- Outcome: The bucket data model, its string classification (equivalent to `Repository::parse` with portable path rules), `BucketReference`, folders and registry resolution, members, variables and `WhitelistLookup` live in `acorn-acre`. Bucket transfer, netrc and source adapters stay in `acorn-lib`, as extension traits or functions over the `acorn-acre` types.
- Focused validation: `cargo nextest run --package acorn-acre`; `cargo nextest run --package acorn-lib config`; the `test_bucket_config_*` and folder fixture tests pass unchanged.
- Handoff: The CFB projection's bucket types exist in a portable crate.

## ACR-05 — Move model, registry, runner and daemon values

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-04
- Exact write set: `crates/acorn-acre/src/{model.rs,registry.rs,runner.rs,daemon.rs,lib.rs}`, `crates/acorn-acre/tests/models.rs` (new), `crates/acorn-lib/src/io/config/{mod.rs,application/mod.rs}`
- Primary integration lock: API/config roots
- Outcome: `ModelEntry`, `RegistryProfile`, `RunnerDetails` and `DaemonConfiguration` are data types in `acorn-acre`. Download and registry behaviour stays in `acorn-lib`.
- Focused validation: `cargo nextest run --package acorn-acre`; `cargo nextest run --package acorn-lib config`; `test_acre_parses_daemon_configuration` passes.
- Handoff: Remaining attributes: options, workflow, scripts, endpoints, MCP, sync and auth.

## ACR-06 — Merge the options, workflow and script-policy shapes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-05
- Exact write set: `crates/acorn-acre/src/{options.rs,workflow.rs,scripts.rs,lib.rs}`, `crates/acorn-acre/tests/options.rs` (new), `crates/acorn-lib/src/io/config/application/mod.rs`, `crates/acorn-lib/src/exec/manifest.rs`, `crates/acorn-lib/src/io/api/gitlab/policy.rs`, `crates/acorn-lib/src/io/api/powerautomate/config.rs`
- Primary integration lock: API/config roots
- Outcome: `ApplicationOptions` (including Power Automate intake), the deployment workflow allowlist, `scriptManifest` and `scripts` each have one data shape in `acorn-acre`. The `feature_configuration` copies are deleted. The runtime types convert from the `acorn-acre` shapes, so feature-on and feature-off builds parse identically.
- Focused validation: `cargo nextest run --package acorn-acre`; `cargo nextest run --package acorn-lib config`; `cargo check -p acorn-lib --no-default-features --features analysis`; `cargo check -p acorn-lib --all-features`
- Handoff: The feature-dependent schema drift is gone.

## ACR-07 — Add data shapes for endpoints, MCP, executors and sync targets

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-06. No API-02 to API-06 phase may be in progress.
- Exact write set: `crates/acorn-acre/src/{endpoint.rs,mcp.rs,sync.rs,lib.rs}`, `crates/acorn-acre/tests/endpoints.rs` (new), `crates/acorn-lib/src/io/api/mod.rs`, `crates/acorn-lib/src/io/mcp/{config.rs,configuration.rs}`, `crates/acorn-lib/src/io/sync/mod.rs`, `crates/acorn-lib/src/io/config/application/mod.rs`
- Primary integration lock: API/config roots
- Outcome: ACRE `endpoints`, `mcp`, `executors` and `config` deserialize into data-only `acorn-acre` types, with no `http`, `secrecy` or async dependency. `acorn-lib` builds its runtime `Endpoint`, MCP bindings and sync targets from them. Endpoint templating rules that validation needs move as pure functions.
- Focused validation: `cargo nextest run --package acorn-acre`; `cargo nextest run --package acorn-lib api`; `cargo nextest run --package acorn-lib mcp`; `cargo nextest run --package acorn-lib sync`
- Handoff: Only `auth` and the root type remain in `acorn-lib`.

## ACR-08 — Move the auth profile data

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-07. No phase under the Host authentication capability lock may be in progress.
- Exact write set: `crates/acorn-acre/src/auth.rs` (new), `crates/acorn-acre/src/lib.rs`, `crates/acorn-acre/tests/auth.rs` (new), `crates/acorn-lib/src/io/config/application/{auth.rs,mod.rs}`
- Primary integration lock: Host authentication capability
- Outcome: `auth.profiles` and `auth.sources` parse and validate in `acorn-acre`, with their own `Cloud`, `GrantFlow`, `Persistence` and resource values. `acorn-lib` translates them into `acorn_host::auth` requests. `acorn-host` gains no dependency on `acorn-acre`.
- Focused validation: `cargo nextest run --package acorn-acre auth`; `cargo nextest run --package acorn-lib auth`
- Handoff: Every attribute now has an `acorn-acre` shape.

## ACR-09 — Move the root type, parsing and validation

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-08
- Exact write set: `crates/acorn-acre/src/{configuration.rs,parse.rs,lib.rs}`, `crates/acorn-acre/tests/{fixtures.rs,rejections.rs}` (new), `crates/acorn-lib/src/io/config/{mod.rs,application/mod.rs}`, `crates/acorn-lib/src/io/config/tests/mod.rs`, `crates/acorn-lib/src/io/export/schema.rs`
- Primary integration lock: API/config roots
- Outcome: `AcreConfiguration` with `parse(content, format)` and `validate()` for JSON, JSONC, YAML and TOML lives in `acorn-acre`. `acorn_lib::io::config::ApplicationConfiguration` becomes the host document wrapper of decision 3, so existing callers compile unchanged. The schema export uses the `acorn-acre` type.
- Focused validation: `cargo nextest run --package acorn-acre`; `cargo nextest run --package acorn-lib config`; `cargo nextest run --package acorn-cli check format export`; diff `acorn export --schema --standard acre` before and after; `make check-wasm`
- Handoff: CFB-01 can use `acorn-acre`.

## ACR-10 — Move RON parsing behind the ron feature

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-09
- Exact write set: `crates/acorn-acre/Cargo.toml`, `crates/acorn-acre/src/ron.rs` (new), `crates/acorn-acre/src/parse.rs`, `crates/acorn-acre/tests/ron.rs` (new), `crates/acorn-lib/Cargo.toml`, `crates/acorn-lib/src/io/config/{ron.rs,mod.rs}`, `crates/acorn-lib/src/io/config/tests/ron.rs`, `Cargo.lock`
- Primary integration lock: Workspace graph
- Outcome: The string-keyed RON adapter moves into `acorn-acre` behind `ron`, using `ron = "=0.12.2"` with default features off. Without the feature, `.ron` input returns a clear unsupported-format error. `acorn-lib` enables `acorn-acre/ron`, and RON formatting behaviour is unchanged.
- Focused validation: `cargo nextest run --package acorn-acre --features ron`; `cargo nextest run --package acorn-acre --no-default-features --features alloc`; `cargo nextest run --package acorn-lib ron`; `make check-wasm`
- Handoff: Whether RON compiles for WASM is recorded for CFB-02 and ACR-12.

## ACR-11 — Validate ACRE in the portable service

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-09
- Exact write set: `crates/acorn-service/Cargo.toml`, `crates/acorn-service/src/{service.rs,model.rs}`, `crates/acorn-service/src/tests/mod.rs`
- Primary integration lock: Service/RPC contract
- Outcome: `AcornService::validate_standard` handles ACRE through `acorn-acre`. A new `parse_acre_configuration` request/response pair returns validity, schema version, bounded diagnostics, and canonical JSON when valid.
- Focused validation: `cargo nextest run --package acorn-service`; `cargo check -p acorn-service --no-default-features --features alloc --target wasm32-unknown-unknown`
- Handoff: The service surface for ACR-12.

## ACR-12 — Register ACRE parsing as the eleventh WebMCP tool

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-11 (and ACR-10 to offer RON)
- Exact write set: `crates/acorn-wasm/Cargo.toml`, `crates/acorn-wasm/src/lib.rs`, `crates/acorn-wasm/src/tests.rs`, `crates/acorn-wasm/web/{webmcp.js,webmcp.d.ts,webmcp.test.mjs}`, `crates/acorn-wasm/examples/webmcp/{main.js,smoke.js}`, `crates/acorn-web/tests/webmcp-workspace.mjs`, `docs/src/packages/acorn-web.md`
- Primary integration lock: Service/RPC contract (WebMCP adapter surface)
- Outcome: `parse_acre_configuration` is exported from WASM, and `acorn_parse_acre_configuration` is registered with an input schema that rejects unknown fields, the 256 KiB bound, one-invocation contention, cancellation checks and bounded diagnostics. `acorn_validate_metadata_standard` lists `acre`. The docs list all eleven tools, fixing the stale "nine".
- Focused validation: `make test-webmcp`; `make test-webmcp-package`; after `make web-pages`, `make test-webmcp-workspace`
- Handoff: The WebMCP surface is complete. Record the smoke output here.

## ACR-13 — Integrate, validate, and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACR-01 through ACR-12
- Exact write set: `README.md`, `docs/src/concepts/acre.md`, `.wiki/refactors/acorn-acre-crate.md`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: none (serialized final gates)
- Outcome: Users learn that the ACRE parser is available as `acorn-acre`, with its features. The serialized gates pass, including the release-list check, and the plan is retired with its index, network and lane entries. The first tagged release after this plan publishes `acorn-acre`, and that crates.io page is the external evidence.
- Focused validation: `make lint`; `make test`; `make check-wasm`; `make web-check`; `bash scripts/publish-crates.sh --check`; `python3 .claude/skills/planning/scripts/validate_wiki.py .`
- Handoff: Plan retired.
