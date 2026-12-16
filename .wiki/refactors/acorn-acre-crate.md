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
- **No secret values in ACRE.** `config.vscode.apiKey` accepts only an environment-variable reference written `${NAME}`. A literal key is rejected when parsed, and `acorn sync` reads the variable from the environment or `.env`.

# Current evidence

- **Crate and release wiring (ACR-02, 2026-12-16).** `crates/acorn-acre` exists, with features `std` (default), `alloc`, and a reserved, empty `ron`. It holds `AcreSchemaVersion`, moved from `acorn-lib`. `acorn-lib` takes it as an optional dependency enabled by `analysis` (the only feature that compiles `io::config`) and no longer re-exports it. The crate is in workspace `members` and `[workspace.dependencies]`, in `scripts/publish-crates.sh` after `acorn-schema`, in the `prepare-environment` and `test-portability` CI path rules, in `make check-portable`, and in `make check-wasm` (`alloc` and `alloc,ron`). `docs/src/packages/acorn-acre.md` is linked from the book summary. Evidence: `publish-crates.sh --check` reports all 16 crates.io workspace crates in dependency order; `cargo xtask check-version` passes; `cargo package -p acorn-acre --list` shows only the manifest, license, README and `src/lib.rs`. The crate tests (3) and README doctest pass with default features and with `alloc` only; Clippy is clean for `std`, `alloc` and `alloc,ron`. `acorn-lib` ACRE tests pass (21 of 21) with `analysis,agentic`.
- **Job vocabulary (ACR-03, 2026-12-16).** See [Vocabulary moved out of `acorn-service`](#vocabulary-moved-out-of-acorn-service-decision-4-landed-in-acr-03). `acorn-cli`, `acorn-daemon`, `acorn-store` and `acorn-server` now depend on `acorn-acre` directly. The `JobId` tests, including the proptest pair, moved with the type, and `proptest` moved from `acorn-service`'s dev-dependencies to `acorn-acre`'s. Evidence: `cargo nextest run` passes for `acorn-acre`, `acorn-service`, `acorn-daemon` and `acorn-store` (77 tests), for `acorn-server` (15), and for `acorn-lib --features analysis,agentic,exec` filtered to config, workflow, exec, policy and script (267). `make check-wasm` passes. `cargo tree -p acorn-acre --no-default-features --features alloc` has no host crates.
- **Bucket, folder, variable and whitelist values (ACR-04, 2026-12-16).** `acorn-acre` now owns `Bucket` and `BucketSource` (`src/bucket.rs`), `Folder`, `FolderOptions`, `BucketReference` and `VariableReferences` (`src/folder.rs`), and `WhitelistLookup` (`src/lib.rs`), all behind `alloc`. Bucket string classification is `TryFrom<&str> for acorn_acre::BucketSource`, a port of `acorn-lib`'s `Repository::parse` with a pure drive-letter check; the `Parse<&str> for Repository` impl was deleted. `BucketSource::{identity, project, is_local, repository}`, `Folder::{selects, path_or_default}` and `BucketReference::resolve` carry the pure logic. `acorn-acre` gained `acorn-schema` (`alloc`, for `BucketSourceIdentity` and `redact_locator`), `bon` and `fluent-uri`; its `std` feature does not enable `acorn-schema/std`. In `acorn-lib`, `io::config::Bucket` and `BucketSource` are now runtime-only transfer types (no serde or schema derives) built `From` the ACRE types, and the runtime `BucketSource` keeps the verified `Archive` variant. `ApplicationConfiguration.buckets` holds `acorn_acre::Bucket`. `io::config` no longer re-exports the moved types, and `Folder::source_path` became the `acorn_lib::io::config::FolderSource` extension trait. Evidence: the exported ACRE JSON schema (`acorn export --schema --standard acre --format json`) was byte-identical after the move. The review fixes below then added one intended difference. `acorn-acre` passes 17 tests (default features and `alloc` only). `acorn-lib --features analysis,agentic` passes 143 `config` tests and 156 folder, registry, intake, Power Automate, JSONL, bot and whitelist tests; `--features analysis,agentic,netrc` passes 21 `bucket` tests. `acorn-cli` passes 198 report, download, whitelist and folder tests, run with `CARGO_BIN_EXE_acorn` set as `make test-cli` does. `cargo check --workspace --all-targets` is clean, and `make check-wasm` passes.
- **Review fixes (2026-12-16).** A detailed folder or bucket entry now rejects unknown attributes (`deny_unknown_fields` on both input structs); the only exported-schema difference is `additionalProperties: false` on the detailed folder object, and `ACRE_SPEC.md` states the rule for both. `ApplicationConfiguration::bucket` now uses `BucketReference::resolve`, so validation rejects a folder `bucket` name shared by several buckets, matching routing. `acorn_acre::BucketSource` is `#[non_exhaustive]` again, and `acorn-lib` converts it with `TryFrom`, returning an error for a provider it cannot transfer. The owner asked that `acorn-acre` be documented as a new crate, so `docs/src/packages/acorn-acre.md` lists what it provides and carries no migration history; small value types (`WhitelistLookup`, `WorkflowAction`) live in `src/lib.rs`.
- **Endpoint, MCP, executor and sync shapes (ACR-07, 2026-12-16).** `acorn-acre` now owns `Endpoint`, `Resource`, `Authentication` (scheme only) and `HttpMethod` (`src/endpoint.rs`); `McpServerConfiguration`, `McpToolConfiguration`, `McpTransportConfiguration`, `McpEffect`, `AcpProfile`, `EndpointDataPolicy`, `ExecutorConfiguration` and `ExecutorBindingConfiguration` (`src/mcp.rs`); and `SyncConfiguration` over `GooseTarget`, `LlamaSwapTarget`, `LlamaSwapModel`, `OpenCodeTarget`, `VsCodeTarget`, `ServerArgument`, `ModelAlias` and `EnvironmentEntry` (`src/sync.rs`). No `http`, `secrecy`, `veil` or async crate was added. Every MCP and executor validation rule now lives only in `acorn-acre`: the MCP URL check uses `acorn_core::Location` and `Scheme` (with a new `Location::has_userinfo`) in place of `http::Uri`, `McpServerConfiguration::validate_name` and the trusted ACP profile list moved, and the runtime `Validate` impls in `acorn-lib` convert a clone and delegate. `acorn-lib` keeps its runtime types, deserialized by the root until ACR-09, with `From` conversions both ways for endpoints, MCP and executors and `From` into each runtime sync target; `SyncConfig::convert` and `TargetConfig::convert` in `acorn-core` map a whole ACRE `config` to `sync::Config`, since a `From` impl between two `SyncConfig`s would overlap `impl<T> From<T> for T`. `McpEffect` and `OperationEffect` convert both ways through exhaustive `From` impls in `acorn-service`, which owns `OperationEffect` and already depends on `acorn-acre`. No endpoint templating rule is used by validation (the runtime `Endpoint` derives `Validate` with no field rules), so none moved. Write-set extensions: `acorn-acre/tests/{mcp,sync}.rs`; `acorn-lib/Cargo.toml` (`mcp-client` enables `dep:acorn-acre`, already in that build's tree through `acorn-service`, because `io/mcp/config.rs` also compiles there); the `validate_name` call sites in `io/mcp/client.rs` and `io/mcp_client/config.rs`; and tests in `io/mcp/tests/config.rs` and `io/config/tests/mod.rs`. Evidence: `acorn-acre` passes 43 tests with default features and with `alloc` only. `acorn-lib --features analysis,agentic,acp` passes 670 `api`, `mcp`, `sync` and `config` tests, including a parity test that parses the bundled `assets/constants/application.json`, `tests/fixtures/config/with_endpoints.json` and an MCP/executor/sync sample through both type sets and compares the results. `--no-default-features --features mcp-client` passes 24 `mcp` tests. Clippy is clean for `acorn-acre` (`std`, `alloc`, `alloc,ron`) and `acorn-lib` (`analysis,agentic,acp`; `mcp-client` shows only the pre-existing unused `veil` warning). fmt is clean, `make rubric-check` reports 0 findings on changed lines, `cargo check --workspace --all-targets` and `make check-wasm` pass, and `cargo tree -p acorn-acre --no-default-features --features alloc` has no host crates. The ACRE schema export was not diffed: the root still derives its schema from the unchanged runtime types, so ACR-09 owns that diff.
- **Folder registry stays host-side.** `FolderRegistry` remains in `acorn-lib`, because `resolve_folder` returns the host `Destination` (local `PathBuf` via `resolve_index_path`). Its bucket lookup now delegates to `acorn_acre::BucketReference::resolve` with unchanged messages. `safe_relative` also stays in `acorn-lib`, since its only caller is `Destination`. ACR-09 decides whether a portable registry snapshot moves with the root type.
- **Known pre-existing failure.** With `--features analysis` alone, `test_acre_power_automate_intake_defaults_and_validation` accepts an empty intake branch, because the feature-off `PowerAutomateConfig` copy lacks the runtime type's intake validation. The progress note recorded the same failure before ACR-02. ACR-06 removes the cause.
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
5. **Portable path rules.** Validation that today needs the host filesystem (safe relative paths, `file:` URI shape, Windows path detection) becomes pure string checks in `acorn-acre`. Checks that need a real filesystem stay in the host wrapper. The six call sites and where each lands are listed under [Host-path call sites](#host-path-call-sites).
6. **Diagnostics.** Parse and validation results use `acorn_schema::validation::ValidationReport` plus serde error positions, with no `color-eyre`. User-facing JSON entry points in `acorn-lib` keep `eserde::json::from_str`, per repository rules.
7. **WebMCP tool.** The tool is named `acorn_parse_acre_configuration`. Input: `{ content: string, format: "json" | "jsonc" | "yaml" | "toml" | "ron" }`, unknown fields rejected, content capped at 256 KiB like the other document tools. Output: `{ valid, schemaVersion, diagnostics (first 100), configuration? }`, where `configuration` is the canonical JSON and is returned only when valid. ACRE carries no secrets by contract. If the WASM build lacks `ron`, `format: "ron"` returns a structured unsupported-format error. The service also gains the ACRE arm in `validate_standard`, so `acorn_validate_metadata_standard` accepts `acre`. Exposing a new operation in the JSON-RPC registry (`registry.rs`) is out of scope because no catalog parity test requires it (see [Findings that refine recorded decisions](#findings-that-refine-recorded-decisions)).
8. **Release position.** `acorn-acre` is published immediately after `acorn-schema` and before `acorn-host`, `acorn-service`, `acorn-lib` and `acorn-wasm`. It is versioned with the workspace like the other crates.

# Type inventory (verified 2026-12-16 at `97b9e583`)

Each row lists a root attribute of `ApplicationConfiguration` (`crates/acorn-lib/src/io/config/application/mod.rs:360-443`, derived `JsonSchema, Serialize, eserde::Deserialize`, `deny_unknown_fields`). For each it gives the current definition, the `acorn-acre` data shape, and what stays in `acorn-lib`. Paths are relative to `crates/acorn-lib/src/` unless qualified.

| Attribute | Current definition | `acorn-acre` shape | Stays in `acorn-lib` | Phase |
| --- | --- | --- | --- | --- |
| `schemaVersion` | `AcreSchemaVersion`, `io/config/application/mod.rs:264` | Moved unchanged | — | ACR-02 |
| `buckets` | `Bucket` (`io/config/bucket/mod.rs:42`), `BucketSource`/`BagArchive` (`bucket/source.rs:39,58`), input aliases `codeRepository`/`repository` (`source.rs:66-70`), classification `Repository::parse` (`source.rs:247-286`) | `Bucket` and `BucketSource::Repository` over `acorn_core::Repository`; `Repository::parse` equivalent with a portable Windows-drive check | `BucketSource::Archive` (never deserialized, `#[serde(skip)]`), `BucketExtension`, `Buckets`, `ResolvedBucket`, `Sources`, `SourceInput`, `NetrcArchiveContext`, every source adapter, `BucketSourceItem` (uses `acorn_host::fs::SafePath`) | Landed in ACR-04 |
| `folders` | `Folder`, `FolderOptions`, `BucketReference` (moved) | `Folder`, `FolderOptions`, `BucketReference`, selector, alias and bucket-reference resolution | `FolderRegistry`, `Destination`, `ResolvedFolder`, `safe_relative`, `file_path`, and `FolderSource::source_path` (uses `SafePath`) | Landed in ACR-04 |
| `members` | `Option<OneOrMany<String>>` | Moved unchanged with the root type | — | ACR-09 |
| `variables` | `VariableReferences` (moved) | Moved unchanged | Environment lookup closures supplied by callers | Landed in ACR-04 |
| `whitelist` | `WhitelistLookup` (moved) | Moved unchanged | Model whitelist URL resolution | Landed in ACR-04 |
| `models` | `ModelEntry`, `ModelEntryOptions`, `FilterSet` (`io/config/mod.rs:166,230,219`) | Data shapes; `FilterSet` pattern validation keeps `fancy-regex` | `fallback_repositories` and database lookup (`io/config/mod.rs:407-451`, `resolve_database_path`, `ModelRow`), download behaviour | ACR-05 |
| `registries` | `RegistryProfile`, `RegistryKind` (`io/config/mod.rs:264,175`) | Data shape with `String` paths in place of `PathBuf` (`registry_config`, `ca_file`, `client_cert`, `client_key`); the JSON schema stays string-typed | `registry_lookup` (`application/mod.rs:1020`) and OCI validation | ACR-05 |
| `runners` | `RunnerDetails`, `RunnerTarget`, `RunnerType`, `RunnerStatus` (`io/config/mod.rs:290,338,204,185`) | Data shape without `token` (`#[serde(skip)]`, `api::Secret`) and without `veil::Redact`; data enum for `Executor` | Runtime runner with `token`, GitLab registration | ACR-05 |
| `daemon` | `DaemonConfiguration`, `DaemonBindConfiguration`, `DaemonJobConfiguration`, `DaemonTlsConfiguration` (`application/mod.rs:458,447,472,487`) | Moved; uses the `JobId`, `JobSchedule` and `WorkflowAction` already in `acorn-acre` | — | ACR-05 |
| `options` | `ApplicationOptions` (`:531`), `GeneralLogbookConfig` (`:552`), `CrosswalkOptions` (`:579`), `PowerAutomateIntake` (`:660`), `ScriptOptions` (`:697`); `PowerAutomateConfig` runtime (`io/api/powerautomate/config.rs`) or feature-off copy (`:163`) | One data shape each; `GeneralLogbookConfig` path check uses `Location::is_canonical_repository_path` in place of `SafePath::new` (`:561`), with an equivalence test | Power Automate runtime behaviour | ACR-06 |
| `workflow` | `DeploymentConfig` runtime (`io/api/gitlab/policy.rs`) or feature-off copy with `WorkflowEffect`, `WorkflowOutputMode`, `WorkflowOutputs`, `WorkflowPolicy` (`:96-262`) | One data shape | GitLab policy enforcement | ACR-06 |
| `scriptManifest` | `ScriptManifestSource` runtime (`exec/manifest.rs`) or feature-off copy with `ScriptManifest`, `ScriptAuthorization`, `ScriptCapabilities`, `FilesystemCapability`, `NetworkCapability`, `ResourceLimits` (`:85-233`) | One data shape | Manifest loading and enforcement | ACR-06 |
| `scripts` | `Entry`, `Hook` (`application/mod.rs:590,298`) | Moved | Rhai execution | ACR-06 |
| `endpoints` | Runtime `Endpoint`, `Authentication`, `Resource` in `io/api/mod.rs`; `HttpMethod` in `io/http/mod.rs` | `Endpoint`, `Resource`, `Authentication` (scheme only), `HttpMethod` | Runtime `Endpoint` with templating, requests and credentials, converted `From` the data shape | Landed in ACR-07 |
| `mcp` | Runtime `McpServerConfiguration`, `McpToolConfiguration`, `McpTransportConfiguration` in `io/mcp/config.rs` | Same names, with `McpEffect` and all validation | Runtime MCP client; `OperationEffect` translation with an exhaustive round-trip test | Landed in ACR-07 |
| `executors` | Runtime `ExecutorBindingConfiguration`, `ExecutorConfiguration`, `EndpointDataPolicy` in `io/mcp/configuration.rs` | Same names, plus `AcpProfile` and all validation | Routed `AcpProfile` (registration only), executor runtime | Landed in ACR-07 |
| `config` | `sync::Config` = `SyncConfig<goose::Inner, llama_swap::Inner, opencode::Inner, vscode::Inner>` | `SyncConfiguration` over `GooseTarget`, `LlamaSwapTarget`, `OpenCodeTarget`, `VsCodeTarget` | Target writers, `command_exists`, merge with CLI overrides, `SyncConfiguration::convert` | Landed in ACR-07 |
| `auth` | `AuthConfiguration`, `AuthProfile`, `AuthResource`, `SharePointSource`, `AuthCache`, `AuthCloud`, `AuthFlow`, `AuthProvider`, `SourceProvider` (`application/auth.rs:25-129`), with pure `Validate` impls (`:260-480`) | All data shapes and their validation (`fluent-uri`, `indexmap`) | `ResolvedProfile` (`:118`), `resolve_profile` (`:174`), and the `From` impls into `acorn_host::auth::{Cloud, GrantFlow, Persistence}` (`:408-436`) | ACR-08 |
| *(not an attribute)* `cst` | `Option<CstRootNode>`, `#[serde(skip)]` | Not present | Host document wrapper | ACR-09 |

## Host behaviour that stays in `acorn-lib`

Reading, writing and finding configuration files: `read`, `read_json`, `read_jsonc`, `read_yaml`, `write`, `resolve_in` (`application/mod.rs:1077`, `resolve_config_path`), and the `dotenvy` deployment environment (`:816`). Also comment-preserving JSONC rewrites through the CST, `sync`/`sync_and_update` (`:1105-1198`, with `Label`, `owo_colors` and `text_diff_changes_with_color`), and `fallback_repositories`. All of these move onto the host document wrapper. Parsing (`parse_jsonc`, `parse_yaml_or_toml`, `parse_toml`, `parse_ron`, `:861-930`) and serialization (`to_toml`, `to_ron`, `:940-982`) move to `acorn-acre`, returning portable diagnostics in place of `eyre!`.

## Host-path call sites

| Site | Function | Lands in |
| --- | --- | --- |
| `application/mod.rs:561` | `GeneralLogbookConfig::validate` (`SafePath::new`) | `acorn-acre`, as `Location::is_canonical_repository_path` plus the `.json` suffix (ACR-06) |
| `application/mod.rs:1081` | `resolve_in` (`resolve_config_path`) | `acorn-lib` host wrapper |
| `application/mod.rs:1623` | `ResolvedFolder::source_path` (`SafePath`) | `acorn-lib` host wrapper |
| `application/mod.rs:1857` | `file_path` (`file_uri_to_path`) | `acorn-lib` host wrapper |
| `application/mod.rs` | `safe_relative` | Stays in `acorn-lib` with its only caller, `Destination` (ACR-04 refinement) |
| (removed) | `Repository::parse` | Landed in ACR-04 as `TryFrom<&str> for acorn_acre::BucketSource`, with a pure drive-letter check |

## Vocabulary moved out of `acorn-service` (decision 4, landed in ACR-03)

- **Landed.** `JobId` and `JobSchedule` live in `acorn-acre/src/job/mod.rs` (behind `alloc`), and `WorkflowAction` in `acorn-acre/src/lib.rs`. Their constructors return `acorn_acre::AcreError`. `acorn-service` maps it to `ServiceErrorKind::InvalidInput` with the same message through `From<AcreError> for ServiceError`. `CoalescingState`, `JobTrigger` and `RunState` stay in `acorn-service`. There is no compatibility re-export: `acorn-service` and `acorn_lib::io::workflow` no longer export the three names, and every importer uses `acorn_acre::…`.
- **Orphan rule.** `From<WorkflowAction> for CheckCategory` became `acorn_service::workflow_check_category`, used by `acorn-lib/src/exec/{config,hooks}.rs`.
- **What does not move.** `OperationEffect` (`acorn-service/src/operation.rs:25`, used in 8 files) stays in `acorn-service`. Under decision 2, ACRE's MCP tool settings use an `acorn-acre` effect enum that `acorn-lib` converts.

## Findings that refine recorded decisions

- **Decision 1 (dependencies).** The data shapes also need `eserde` (the root derives `eserde::Deserialize` with `#[eserde(compat)]` fields), `serde_with`, `derive_more`, `fluent-uri`, `indexmap` (ordered `auth.profiles`) and `fancy-regex` (`FilterSet` patterns). All are portable workspace dependencies, and all but `indexmap` are already in `acorn-schema`'s tree. ACR-07 needed none of `serde_with` or `derive_more` (per-field `skip_serializing_if` replaces `skip_serializing_none`). `veil` and `secrecy` are not needed. `config.vscode.apiKey` was the one exception: it used to deserialize a literal key. Per the owner decision of 2026-12-16 it is now an `acorn_acre::EnvironmentReference` (`src/reference.rs`), parsed from `${NAME}` with a JSON Schema pattern. Literal values, `${input:…}` and malformed names are rejected at parse time without echoing the value. The runtime VS Code target stores the reference and resolves it with `dotenvy::var` in `Inner::upsert`, failing when the variable is unset or empty. Because the reference is not a secret, it now serializes, so `acorn format` keeps it where it previously dropped the key.
- **Decision 7 (no secrets).** With `apiKey` restricted to references, "ACRE carries no secrets by contract" holds, and ACR-12's canonical JSON may include `apiKey`. Rendered sync output no longer exposes secrets: every target parses its existing and rendered documents (`io/sync/redact.rs`), collects values of secret-named settings, `NAME=value` assignments and `--flag value` arguments, and `RenderedOutput::before`, `content` and `Debug` mask whole occurrences, including JSON-escaped spellings, as `[REDACTED]`. `--dry-run` and the MCP sync preview tolerate an unset `apiKey` variable and show its `${NAME}` reference; the commit writes the real values.
- **Decision 7 (registry).** The JSON-RPC catalog test (`acorn-service/src/tests/mod.rs:32-44`) pins 7 operation names and has no parity with the 10 WebMCP tools, so registry exposure stays out of scope. Adding the ACRE arm to `validate_standard` in ACR-11 does make `acorn.standard.validate` accept `acre` over JSON-RPC. ACR-11 adds a test for that.

# Acceptance criteria

- `cargo tree -p acorn-acre --no-default-features --features alloc` contains no `acorn-host`, `acorn-lib`, `acorn-service`, `tokio`, `reqwest`, `color-eyre` or `tracing`. `make check-wasm` builds `acorn-acre` for WASM with `alloc` and with `alloc,ron`.
- Every existing ACRE fixture in `tests/fixtures/config/`, `tests/fixtures/automation/` and `crates/acorn-web/assets/examples/.acorn.json` parses and validates through `acorn-acre` with the same result as before the move. Rejection tests (unknown fields, unsupported schema versions, bad bucket references) still fail with equivalent messages.
- `acorn check`, `acorn format --standard acre`, `acorn export --schema --standard acre`, the daemon reload and the intake commands behave as before. `ACRE_SPEC.md` and the exported JSON schema are unchanged, or the differences are reviewed and documented.
- `acorn_validate_metadata_standard` accepts `acre`. `acorn_parse_acre_configuration` is registered as the eleventh WebMCP tool, with its schema, bounds and error shapes covered by `webmcp.test.mjs` and `webmcp-workspace.mjs`. `docs/src/packages/acorn-web.md` lists all eleven tools.
- `scripts/publish-crates.sh --check` passes with `acorn-acre` in dependency order. CI rules and `make check-wasm` include it. `cargo xtask check-version` passes. `cargo package -p acorn-acre --list` shows only intended files. `docs/src/packages/acorn-acre.md` exists and is linked from the book summary.
- `make lint`, `make test`, `make check-wasm` and `make web-check` pass, and the wiki validator passes after retirement.

# Execution phases

## ACR-08 — Move the auth profile data

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: No phase under the Host authentication capability lock may be in progress (none was on 2026-12-16).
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
- Outcome: `AcreConfiguration` with `parse(content, format)` and `validate()` for JSON, JSONC, YAML and TOML lives in `acorn-acre`. `acorn_lib::io::config::ApplicationConfiguration` becomes the host document wrapper of decision 3, so existing callers compile unchanged. The schema export uses the `acorn-acre` type. Root validation calls the `acorn-acre` MCP and executor rules directly, so the clone-and-delegate `Validate` impls added in ACR-07 drop out of that path.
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
- Prerequisites: ACR-08 through ACR-12
- Exact write set: `README.md`, `docs/src/concepts/acre.md`, `.wiki/refactors/acorn-acre-crate.md`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: none (serialized final gates)
- Outcome: Users learn that the ACRE parser is available as `acorn-acre`, with its features. The serialized gates pass, including the release-list check, and the plan is retired with its index, network and lane entries. The first tagged release after this plan publishes `acorn-acre`, and that crates.io page is the external evidence.
- Focused validation: `make lint`; `make test`; `make check-wasm`; `make web-check`; `bash scripts/publish-crates.sh --check`; `python3 .claude/skills/planning/scripts/validate_wiki.py .`
- Handoff: Plan retired.
