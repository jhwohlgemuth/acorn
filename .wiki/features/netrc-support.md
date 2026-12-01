---
type: Plan
title: Opt-in netrc authentication for native downloads
description: Validate the completed native netrc download path on Windows and close its release checks.
created: "2026-11-11"
updated: "2026-12-01"
difficulty: medium
impact: medium
package: [acorn-host, acorn-lib, acorn-cli]
tags: [authentication, downloads, netrc, os:windows]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-host/src/`, `netrc library/CLI fixtures`, `docs/src/packages/acorn-host.md`, `docs/src/cli-reference/configuration.md`, `current workspace check logs`; overlapping history through `b8579271` and the existing uncommitted tree. Host/library/CLI opt-in netrc implementation and macOS/Linux evidence remain valid. The broad Rust checks now have fresh local results; NTR-07 still requires native Windows validation when that owner-deferred track resumes. No Earthdata interoperability claim is added. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Outcome and boundaries

Users can reuse a netrc file for HTTPS Basic authentication through explicitly configured native host clients and `acorn download` remote BagIt archive inputs. Existing callers remain anonymous unless they supply credentials. The CLI accepts `--netrc` or `--netrc-file PATH`; neither option exposes a password in command arguments or persists it in ACRE, RAD, logs, provenance, or activity records.

The first release covers remote archive acquisition, including content inference and forced archive formats, plus reusable `acorn-host` HTTP/source/download APIs. Repository enumeration, GitLab/Hugging Face provider requests, model/tool installation, authenticated link checking, OAuth sign-in, proxy authentication, FTP, cookie persistence, browser/WASM access and credential-file editing are outside this outcome. Unsupported CLI source/subcommand combinations must reject the flags rather than silently ignore them. Provider-specific credentials retain their current behavior.

# Current evidence

On November 28, NTR-01–06 landed in the working tree: `acorn-host` has an optional parser, explicit loader, selected-origin HTTPS Basic client, and caller-header streaming request path; `acorn-lib` has explicit source, stream, range-probe, and verified remote BagIt archive variants while its portable `netrc` feature still does not enable HTTP or OAuth. `acorn download` now selects a home or explicit netrc file only for HTTPS BagIt archives, with preflight before loading. Synthetic TLS archive tests cover inferred and forced ZIP formats, manifest failure without publication, query redaction in provenance, offline/mixed-source preflight, and CLI success. Four CLI netrc tests and all 129 download-command tests passed on macOS ARM64; `make help-cli` generated the new flags. Ten host parser/loader and four CLI netrc tests passed on isolated Linux x86_64 (Oklahoma) and ARM64 (Dante container) source copies. `make test` passed 3,437 tests (19 skipped), `make check-wasm` passed, and non-mutating workspace all-features Clippy and format checks passed. `make lint` itself runs workspace-wide auto-fixes and was deferred while concurrent `acorn-web` edits remain. Windows native acceptance remains for NTR-07.

The November 28 portfolio review confirmed the host parser and request path, the CLI download tests, the published configuration guidance, and commit `40d86b55`. No live authenticated data source or user credential file was inspected; Earthdata compatibility remains unverified and outside the release claim.

# Dependencies and ownership

The accepted host, library HTTP, archive, and CLI credential paths precede NTR-07. Native Windows acceptance is a prerequisite for that platform's release claim, not for parser work.

The [shared API contract](../refactors/api/shared-client-contract.md), [SharePoint OAuth](sharepoint-jsonl-download/index.md), [CLI composition](../refactors/core/cli-composition-boundary.md), [model acquisition](model-acquisition-hardening.md) and [Cosmos buckets](azure-cosmos-buckets.md) retain their existing outcomes. No entire adjacent plan blocks netrc. NTR-07 owns Windows acceptance and final documentation; serialize its central wiki edits with other plan owners.

# Acceptance criteria

- Native Windows synthetic loader and CLI fixtures pass, including `_netrc` fallback, explicit path, HTTPS origin scoping, unsupported-source preflight, and credential redaction.
- The serialized `make lint` gate passes on a stable worktree. The final supported-platform evidence and any limits are recorded in durable user documentation.

# Execution phases

## NTR-07 — Windows validation and release closeout

- Status: blocked
- Validation: waiting on Windows
- Budget: 5 active hours maximum
- Prerequisites: accepted CLI download contract; Linux and macOS native fixtures passed. A reachable Windows host or working runner is needed to exercise Windows fallback and CLI behavior; concurrent `acorn-web` edits must stabilize before the auto-fixing `make lint` target. External waiting does not consume phase time.
- Exact write set: `README.md`, `docs/src/packages/acorn-host.md`, `docs/src/cli-reference/configuration.md`, `.wiki/features/netrc-support.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `.wiki/refactors/command-macro-convergence.md`, `progress.md`.
- Primary integration lock: Documentation generation
- Outcome: Documentation now covers fake credentials, file handling, precedence, supported syntax, redirect limits and provider/Earthdata exclusions. Record Windows native acceptance, run the final serialized lint target, and retire the completed plan.
- Focused validation: macOS ARM64 and Linux x86_64/ARM64 loader/CLI fixtures, `make test`, `make check-wasm`, non-mutating workspace Clippy/format checks, wiki validator, and help/documentation consistency passed on November 28. Run Windows loader/CLI fixtures and serialized `make lint` when prerequisites hold. Unexpected product defects become bounded repair phases with exact files; do not expand this documentation phase.
- Handoff: Preserve passing evidence and limitations in durable documentation; remove this plan and all index/network/lane entries once acceptance passes.
