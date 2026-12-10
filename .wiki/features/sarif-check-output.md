---
okf_version: "0.1"
type: Plan
title: Add SARIF output to acorn check
description: Add standards-based Static Analysis Results Interchange Format output to the check command without changing human or existing JSON behavior.
created: "2026-12-10"
updated: "2026-12-10"
difficulty: medium
impact: high
package: [acorn-analysis, acorn-lib, acorn-cli]
tags: [feature, check, cli, sarif, diagnostics, interoperability]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-10

Scope: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/mod.rs`, `crates/acorn-cli/tests/check.rs`, `crates/acorn-analysis/src/check.rs`, `crates/acorn-analysis/src/error.rs`, `crates/acorn-lib/src/analyzer/host/`, and `crates/acorn-lib/src/io/document/index.rs` in the current working tree. `acorn check` already exposes explicit `human`, `json`, `json-report`, `diff`, and `json-patch` output modes. Structured checks already retain severity, category, URI, locator, rule identity, and nested schema/prose diagnostics; host document indexes can resolve one-based line and character coordinates. No SARIF model, serializer, dependency, or output arm exists. These are inspected-source findings, not executed SARIF conformance evidence.

# Goal

Add `acorn check --output sarif` as a deterministic SARIF 2.1.0 diagnostic stream suitable for code-scanning and CI consumers. Preserve the current human, JSON, JSON report, CSV-on-pipe, and patch behavior. A SARIF run should emit one valid SARIF log on stdout and retain ACORN's current filtering and exit-status policy.

# Scope

## In scope

- SARIF 2.1.0 output for filesystem, HTTP/materialized, stdin/clipboard, and OCI check sources.
- Tool and version identity for ACORN.
- Stable, deduplicated rule descriptors.
- One SARIF result per observable ACORN diagnostic, including individual Vale and validation findings.
- Severity, category, logical locator, physical source region, and source URI mappings.
- Consistent `--all`, `--no-fail`, quiet, no-color, offline, and standard-selection behavior.
- Focused serializer, location, CLI shape, stdout, and exit-code tests.
- Updated CLI help, completions, README/book command documentation, and architecture evidence for the host-only serializer boundary.

## Out of scope

- Reading or converting existing SARIF into ACORN checks.
- SARIF fix objects, proposed artifact changes, or conversion of `FixReport` into replacements. `--suggest-fixes --output sarif` is rejected during CLI validation until that capability is explicitly designed.
- Command-line, environment, working-directory, or credential data in SARIF logs.
- A public SARIF library API. The serializer is a `pub(crate)` host-analysis adapter owned by the CLI reporting flow.
- Third-party SARIF aggregation, upload, GitHub Actions workflow wiring, or result deduplication across runs.
- Reporting generated code, page pixels, or screenshot-style source regions beyond the existing document-index contract.

# Current evidence

- `CheckOutputFormat` is a CLI-owned `ValueEnum` in `crates/acorn-cli/src/cli/arguments/mod.rs`; output selection is already kept separate from the input `--format` argument.
- `Check` in `crates/acorn-analysis/src/check.rs` retains `category`, `locator`, `prose_locators`, `context`, `data`, `success`, `severity`, `errors`, `uri`, `rule_id`, and `message`.
- `Check::issue_count` shows that a single check may represent multiple Vale or validator diagnostics. SARIF must flatten embedded diagnostics when preserving this contract.
- `CheckSeverity::Error` and `Warning` are failure levels; `Suggestion` and `Info` are visible with `--all` or compatible verbosity but do not make the command fail.
- `ValidatorIssues` exposes ordered validation issues with normalized code, path, message, and parameters in `crates/acorn-analysis/src/error.rs`.
- `ValeOutputItem` supplies `check`, `message`, `severity`, one-based `line`, character `span`, and `word_match` in `crates/acorn-analysis/src/vale.rs`.
- `CheckRender` already resolves a check's `DocumentIndex`, Vale spans, and source positions through `crates/acorn-lib/src/analyzer/host/render.rs`.
- `DocumentIndex` exposes immutable `resolve`, `locate`, `position`, excerpt, and PDF page behavior. Its `span_from_line_columns` path is the existing authority for Vale line/character conversion.
- `AnalysisReport` retains standard-specific batches and host document indexes. `render_context` exposes those indexes to host serializers without changing portable analysis models.
- `handle_json` in `crates/acorn-cli/src/commands/check/mod.rs` serializes the selected checks, prints to stdout, and only then applies `finish_status`. SARIF should use the same output/status ordering.
- Existing integration coverage in `crates/acorn-cli/tests/check.rs` verifies JSON envelope stability, schema diagnostics, category execution reporting, and offline behavior. The JSON shape must remain unchanged.
- The working tree contains unrelated edits, including `.wiki` retirements and source changes. The SARIF write sets below do not authorize edits to `crates/acorn-schema/src/codec.rs`, the concurrent interactive metadata work, or completed-plan deletions.

# Output contract

## Envelope

Emit SARIF 2.1.0 with exactly one `run` for one `acorn check` invocation:

- `version: "2.1.0"`;
- the SARIF 2.1.0 schema URI in `$schema`;
- `runs[0].tool.driver.name: "acorn"`;
- the ACORN package version in the driver version fields;
- deterministic rule order;
- deterministic result order matching the selected ACORN check and embedded diagnostic order;
- no unreviewed command line, environment, credentials, source contents, or inference payloads.

Do not add a dependency solely to represent the required SARIF subset. Use small owned serde structs in `acorn-lib` so the optional host serializer stays under the repository's existing `analysis` feature. The implementation may keep unknown or unused SARIF fields absent rather than modeling the full specification.

## Result expansion

Project one portable `Check` into zero, one, or many SARIF results:

- A schema `ValidationReport` expands into one result per `ValidatorIssue`.
- A prose `Vale` payload expands into one result per `ValeOutputItem`.
- Other checks produce one result when their message or state is observable.
- A check with a non-empty `rule_id` keeps that explicit rule identity for every result expanded from the check.
- Successful checks produce `kind: "pass"` and `level: "none"` only when `--all` selected them; ordinary output continues to contain only failure-capable checks.
- Unsucceeding `Info` and `Suggestion` checks use `kind: "informational"` and `level: "note"`; unsuccessful `Warning` and `Error` checks use `kind: "fail"` with `warning` or `error` levels.

The CLI's existing `filter_by_visibility` behavior remains the authority for which checks reach the serializer. SARIF does not independently reinterpret verbosity.

## Rule identity

Resolve each result's rule ID in this order:

1. An explicit `Check::rule_id`.
2. A Vale `check` name for a prose item, normalized beneath an `acorn.prose.` namespace.
3. A normalized schema `ErrorCode` beneath `acorn.schema.`.
4. `acorn.<category>` as the final category fallback.

Preserve explicit IDs exactly. Normalize only derived IDs, using one deterministic function and rejecting duplicate descriptors with conflicting metadata. Deduplicate `tool.driver.rules` by final rule ID while retaining every referring result. Rule properties include the ACORN category and the original severity taxonomy where useful.

## Location identity

Prefer physical source regions without fabricating coordinates:

- Build the source query from the same validator, Vale, link, and general locator rules used by terminal rendering.
- For a unique span, emit one-based `startLine`, `startColumn`, `endLine`, and `endColumn` from `DocumentIndex`.
- For Vale's explicit line/span, use `span_from_line_columns` when the finding refers to the same source text; otherwise resolve its query against the indexed source.
- Emit an ACORN locator as a SARIF logical location even when the physical query is unique.
- If a URI has no indexed document, the query is ambiguous, or no safe region resolves, retain the artifact URI and logical location without a region rather than guessing line 1 or column 1.
- Normalize Windows separators for relative artifact URIs. Preserve already-qualified HTTP(S) or OCI-style references. Add a focused test for absolute Windows paths before selecting file-URI or relative-base behavior for cross-platform consumers.

## CLI behavior

- Add `sarif` to `CheckOutputFormat` without changing the input `--format` parser.
- Route SARIF through a dedicated host serializer rather than `Record::from`/the legacy JSON envelope.
- Apply the same `finish_status` after stdout is serialized as JSON and JSON report modes.
- Respect `--quiet` as a command policy: machine output remains the sole stdout payload and diagnostic/progress status stays on the configured non-stdout channels.
- Reject `--suggest-fixes --output sarif` with a validation error before analyzer synchronization or inference.
- Keep the existing `--output diff` and `--output json-patch` suggestion requirement unchanged.

# Project code boundaries

- **Create:** `crates/acorn-lib/src/analyzer/host/sarif/mod.rs` and `crates/acorn-lib/src/analyzer/host/sarif/tests.rs` for host-only SARIF types, projections, locations, and tests.
- **Update:** `crates/acorn-lib/src/analyzer/host/mod.rs` to register the serializer; CLI argument, dispatch, reporting, and integration-test files listed by phase.
- **Update conditionally:** `crates/acorn-lib/src/analyzer/host/render.rs` or `crates/acorn-lib/src/io/document/index.rs` only if SAR-02 proves that an existing private location helper must become crate-visible. Prefer exposing the narrow existing operation over duplicating source-resolution logic.
- **Do not update:** portable `Check`, portable `Finding`, `Record`, service JSON, protobuf, or browser/Desktop contracts. SARIF is an alternate host presentation of existing results, not a portable domain-model change.

# Dependencies

- SAR-01 consumes the frozen portable `Check`, `ErrorKind`, `ValidatorIssue`, and `ValeOutputItem` shapes; it does not require new public analysis fields.
- SAR-02 follows SAR-01 and consumes `AnalysisReport::render_context`, `DocumentIndex`, and `CheckRender` as read-only host location authorities.
- SAR-03 follows SAR-02 and owns the `CheckOutputFormat`/check-dispatch CLI integration. It serializes the analyzer/check contract but coordinates with any active CLI composition work.
- SAR-04 follows the three implementation phases and owns generated help/completions and final integration validation.
- No Workspace graph dependency is expected. If the implementation requires a SARIF crate, stop before adding it and open a bounded dependency-qualification repair phase; the planned MVP uses existing serde and serde_json.

# Decisions

- SARIF 2.1.0 is the only initial version; do not add a version-selection option.
- There is one run per invocation, not one run per standard or batch, because each ACORN command already has one configured standard and one output stream. Preserve category and standard metadata in rule/result properties where available.
- The initial output is diagnostic-only. Existing fix proposal formats retain their current `--suggest-fixes` behavior.
- Rule and result ordering is deterministic. Do not use hash-map iteration to order externally consumed JSON arrays.
- Missing physical evidence degrades to artifact/logical location, never invented coordinates.
- Host-specific serialization belongs in `acorn-lib`, while CLI output selection and exit behavior remain in `acorn-cli`.

# Acceptance criteria

- `acorn check --output sarif` is accepted by clap and appears in generated help and completions.
- Filesystem failures produce parseable SARIF 2.1.0 with one top-level run, ACORN tool identity, a `ruleId`, a readable message, and the expected category/severity properties.
- One `Check` containing multiple validator or Vale items produces the corresponding number of results, with stable IDs and independent locations.
- A known JSON or YAML locator resolves to the correct one-based physical region; an unknown/ambiguous locator emits no fabricated region.
- `Error`, `Warning`, `Suggestion`, and `Info` have the documented SARIF level/kind mapping.
- `--all` adds successful/informational findings without changing the normal failure-only default; `--no-fail` changes only process status.
- Existing `human`, `json`, `json-report`, `diff`, and `json-patch` behavior and their integration snapshots remain unchanged.
- SARIF stdout contains only the JSON log; errors and command failures remain on the existing channel with a non-zero exit unless `--no-fail` applies.
- `--suggest-fixes --output sarif` fails clearly before inference work.
- No new warnings, no `unwrap` in production, no `unsafe`, and no `?` operators in new Rust code.
- Focused serializer and CLI tests pass, generated artifacts are current, and the final serialized workspace validation completes without porting host-only code into `make check-wasm`.

# Validation strategy

- Unit-test pure rule, severity, kind, rule metadata, ordering, and result projection behavior in `sarif/tests.rs`.
- Use temporary JSON/YAML/text sources and the existing `DocumentIndex` to test unique, missing, ambiguous, Unicode-column, multi-line, and Vale-line/span cases.
- Add one integration test for each CLI contract group: minimal valid/invalid SARIF shape, multi-diagnostic expansion, clean stdout, `--all`, `--no-fail`, unknown artifact location, and suggestion rejection.
- Verify `json` and `json-report` key sets and representative checks in the same focused integration run so the new branch cannot alter legacy serialization.
- When available, validate representative output against a pinned SARIF 2.1.0 schema in a local/offline test. Schema acquisition is test data qualification, not a runtime dependency; if no stable local schema is accepted, retain explicit structural assertions and record the unresolved conformance gap in the handoff.
- Run `cargo nextest run --package acorn-lib sarif`, `cargo nextest run --package acorn-cli test_check_sarif`, `make help-cli`, and `make check-completions` per phase.
- Final phase runs the repository's serialized `make lint` and `make test`; run `make check-wasm` only to confirm host-only gating if that broad portability gate is otherwise due.

# Execution phases

## SAR-01 — Add the host SARIF model and direct projection

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; frozen portable `Check` shape and existing serde dependencies
- Exact write set: `crates/acorn-lib/src/analyzer/host/sarif/mod.rs` (new), `crates/acorn-lib/src/analyzer/host/sarif/tests.rs` (new), `crates/acorn-lib/src/analyzer/host/mod.rs`
- Primary integration lock: analyzer/check contract
- Outcome: Add private/`pub(crate)` SARIF 2.1.0 serde types, driver/rule/result mapping, deterministic ordering, explicit category fallback IDs, severity/kind mapping, and one run serializer for checks without embedded multi-result or physical-region requirements. Unit tests pin the JSON shape and prove stable serialization.
- Focused validation: `cargo nextest run --package acorn-lib sarif`; `cargo check --package acorn-lib --features analysis`
- Handoff: Freeze the host-only model and mapping table. Record the chosen schema fields and make SAR-02 eligible without adding a CLI variant.

## SAR-02 — Expand diagnostics and resolve source regions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SAR-01
- Exact write set: `crates/acorn-lib/src/analyzer/host/sarif/mod.rs`, `crates/acorn-lib/src/analyzer/host/sarif/tests.rs`; `crates/acorn-lib/src/analyzer/host/render.rs` and `crates/acorn-lib/src/io/document/index.rs` only for a narrowly justified visibility change
- Primary integration lock: document diagnostic resolution
- Outcome: Expand validator and Vale payloads to individual results, use the existing query/index behavior for physical spans, emit logical locators and artifact URIs when physical resolution is unavailable, and deduplicate derived rules deterministically. Establish and test Windows, remote, stdin-label, Unicode, missing, and ambiguous URI/location behavior.
- Focused validation: `cargo nextest run --package acorn-lib sarif`; targeted document-index tests; confirm missing/ambiguous evidence produces no fabricated region
- Handoff: Freeze result granularity, rule fallback, and physical/logical location behavior for every existing `Check` category. Make SAR-03 eligible.

## SAR-03 — Wire the check CLI and integration behavior

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SAR-02
- Exact write set: `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/tests/check.rs`
- Primary integration lock: CLI contract
- Outcome: Add `CheckOutputFormat::Sarif`, reject unsupported fix previews before work begins, serialize filesystem and OCI reports through the host SARIF adapter, preserve clean stdout, reuse `finish_status`, and pin legacy `json`/`json-report` behavior beside SARIF integration coverage.
- Focused validation: CLI parser tests; `cargo nextest run --package acorn-cli test_check_sarif`; representative existing JSON and OCI check tests; `cargo check --package acorn-cli`
- Handoff: Record accepted commands, failure/status matrices, and representative SARIF output. Make SAR-04 eligible.

## SAR-04 — Conform, document, and release the output contract

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: SAR-03; focused implementation tests passing
- Exact write set: `README.md`, `docs/src/cli-reference/commands/check.md`, `ARCHITECTURE.md`, `CommandLineHelp.md`, `completions/_acorn`, `completions/_acorn.ps1`, `completions/acorn.bash`, `completions/acorn.fish`, `.wiki/features/sarif-check-output.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: documentation generation
- Outcome: Regenerate CLI help/completions, document the SARIF 2.1.0 scope and fix-preview exclusion, record the host serializer boundary, validate a representative log against the strongest available local schema/consumer contract, run serialized repository gates, then retire this plan while preserving durable documentation and tests.
- Focused validation: `make help-cli`; `make check-completions`; planning validator; focused SARIF suites; `git diff --check`; final serialized `make lint` and `make test`
- Handoff: Delete the completed plan and remove all index/network/lane references only after durable code, tests, CLI docs, generated artifacts, and architecture evidence are current.
