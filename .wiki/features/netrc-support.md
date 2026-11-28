---
type: Plan
title: Opt-in netrc authentication for native downloads
description: Validate the completed native netrc download path on Windows and close its release checks.
difficulty: medium
impact: medium
package: [acorn-host, acorn-lib, acorn-cli]
tags: [authentication, downloads, netrc, os:windows]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Outcome and boundaries

Users can reuse a netrc file for HTTPS Basic authentication through explicitly configured native host clients and `acorn download` remote BagIt archive inputs. Existing callers remain anonymous unless they supply credentials. The CLI accepts `--netrc` or `--netrc-file PATH`; neither option exposes a password in command arguments or persists it in ACRE, RAD, logs, provenance, or activity records.

The first release covers remote archive acquisition, including content inference and forced archive formats, plus reusable `acorn-host` HTTP/source/download APIs. Repository enumeration, GitLab/Hugging Face provider requests, model/tool installation, authenticated link checking, OAuth sign-in, proxy authentication, FTP, cookie persistence, browser/WASM access and credential-file editing are outside this outcome. Unsupported CLI source/subcommand combinations must reject the flags rather than silently ignore them. Provider-specific credentials retain their current behavior.

# Current evidence

On November 28, NTR-01–06 landed in the working tree: `acorn-host` has an optional parser, explicit loader, selected-origin HTTPS Basic client, and caller-header streaming request path; `acorn-lib` has explicit source, stream, range-probe, and verified remote BagIt archive variants while its portable `netrc` feature still does not enable HTTP or OAuth. `acorn download` now selects a home or explicit netrc file only for HTTPS BagIt archives, with preflight before loading. Synthetic TLS archive tests cover inferred and forced ZIP formats, manifest failure without publication, query redaction in provenance, offline/mixed-source preflight, and CLI success. Four CLI netrc tests and all 129 download-command tests passed on macOS ARM64; `make help-cli` generated the new flags. Ten host parser/loader and four CLI netrc tests passed on isolated Linux x86_64 (Oklahoma) and ARM64 (Dante container) source copies. `make test` passed 3,437 tests (19 skipped), `make check-wasm` passed, and non-mutating workspace all-features Clippy and format checks passed. `make lint` itself runs workspace-wide auto-fixes and was deferred while concurrent `acorn-web` edits remain. Windows native acceptance remains for NTR-07.

Reviewed November 11, 2026 against `43284095` and the working tree. Unrelated Makefile, browser documentation and intake evidence changes are outside this plan. The November 7 portfolio-wide review remains current; this is a targeted addition. Code inspection establishes structure, not a fresh passing test run.

| Verdict | Inspected source and observation | Implication |
|---|---|---|
| verified | `crates/acorn-host/src/http.rs`, `HttpClient::response`, `probe`, and `build_native_client`: requests and redirects use immutable host policy; the GET probe fallback builds its own request. | Integrate credentials into every opted-in request path, including the fallback, and preserve authority restrictions. |
| verified | `crates/acorn-host/src/lib.rs` and `Cargo.toml`: HTTP, source, download and OAuth auth are separately feature-gated; `secrecy` is currently optional under auth. | A netrc capability must not require the OAuth stack or enter portable crates. |
| verified | `crates/acorn-lib/src/io/source.rs`, `Source::read_context`: native source reads construct a host HTTP client. | Add an explicit client/context path without changing default readers. |
| verified | `crates/acorn-lib/src/io/config/bucket/mod.rs`, `Bucket::archive` and `Sources`: remote BagIt bytes go through `download_with_progress` before verification. `crates/acorn-cli/src/commands/download/mod.rs::run` builds the transfer options. | Loading a netrc file only in the host client would leave the CLI archive path uncovered. |
| verified | `crates/acorn-lib/src/io/http/mod.rs`: request, streaming, range-probe and anonymous-fallback paths exist. `io/download.rs::request_headers_with_huggingface_fallback` and `io/config/bucket/source.rs::download_item` already resolve provider credentials. | Use explicit per-transfer context; preserve provider precedence and avoid process-global credential state. |
| verified | A targeted search of crates, manifests, lockfile, docs and wiki found no existing netrc integration or plan. | This is new functionality, not a completed capability to document. |
| verified | [curl netrc documentation](https://everything.curl.dev/usingcurl/netrc.html), sections “The .netrc file format” and “Enable netrc,” inspected November 11: machine/login/password entries, quoted values, opt-in flags and Windows filename fallback are documented. | Use the documented syntax as a compatibility reference, with the deliberate restrictions below. |
| verified | [Earthdata cURL/Wget guide](https://urs.earthdata.nasa.gov/documentation/for_users/data_access/curl_and_wget), steps 2–4, inspected November 11: netrc setup is combined with cookies and redirect following. | Research-data interoperability motivates the feature, but parsing alone does not prove Earthdata compatibility. |
| unresolved | No live authenticated data-source run or user credential file has been inspected. | Synthetic acceptance gates this release; do not advertise Earthdata compatibility. |

# Contract decisions

- Activation is per operation. `--netrc-file PATH` selects exactly that file; `--netrc` discovers the home `.netrc`, falling back to `_netrc` on Windows only when `.netrc` is absent. The flags conflict. Neither current-directory discovery nor `NETRC` environment discovery is part of this release. Missing, unreadable or malformed selected files fail clearly before network effects. Offline mode prevents both credential loading and requests.
- Parse whitespace-separated `machine`, `login` and `password` records, comments, quoted values and documented escapes with explicit file/token limits. Match normalized URL hostnames exactly, never by suffix. Reject ambiguous duplicate machine records and incomplete selected credentials. Ignore `default` records for lookup and skip `macdef` bodies without execution; document the restricted dialect. Passwords may be empty only when explicitly present; do not trim secret values.
- Use a separate optional host `netrc` feature and redacted secret types. The accepted restricted parser is local and adds no parser dependency. No credential contents may appear in parse errors or Debug output.
- Open once, bound the read, and inspect the opened file's metadata. On Unix reject group/other permission bits and non-regular files; never change permissions automatically. Windows has no Unix mode-bit guarantee: document the user's ACL responsibility and validate native discovery/loading independently. Tests use temporary synthetic files, never the user's home credentials.
- Explicit request authentication, provider token selection and selected OAuth profiles take precedence; an explicit authentication failure must not trigger netrc fallback. Non-authentication headers must not suppress netrc. Credentials from netrc become HTTP Basic only; never infer Bearer or provider-specific token headers from a password.
- Require HTTPS for sending netrc credentials. Scope credentials to an explicitly authorized origin (scheme, host and port), not just the machine lookup key. Initial source origins are authorized by the caller; a broad network allowlist alone does not authorize sending secrets to redirect targets. On an origin change strip authentication; resolve a destination's own entry only if that destination origin was explicitly authorized for credentials. CLI v1 authorizes initial archive origins only. Never send credentials on HTTPS-to-HTTP downgrade.
- Credential resolution applies consistently to GET, HEAD, probe fallback, retries and range/resume. Preserve existing timeout, redirect-count, response-size, cancellation, checksum and atomic destination guarantees. An anonymous fallback must stay anonymous, without middleware silently reattaching credentials. Preserve anonymous APIs through additive methods/context parameters rather than adding secret fields to serialized options.

# Dependencies and ownership

The accepted host, library HTTP, archive, and CLI credential paths precede NTR-07. Native Windows acceptance is a prerequisite for that platform's release claim, not for parser work.

The [shared API contract](../refactors/api/shared-client-contract.md), [SharePoint OAuth](sharepoint-jsonl-download/index.md), [CLI composition](../refactors/core/cli-composition-boundary.md), [model acquisition](model-acquisition-hardening.md) and [Cosmos buckets](azure-cosmos-buckets.md) retain their existing outcomes. No entire adjacent plan blocks netrc. Serialize overlapping HTTP, module-root, manifest, bucket and CLI files with their owners. NTR-04 owns the remaining HTTP transport integration; NTR-05 owns transfer/archive; NTR-06 owns CLI contract. Final broad checks and central wiki edits have one integration owner.

# Acceptance criteria

- Without opt-in, a populated or malformed home netrc produces no credential-file reads or authenticated requests.
- Explicit path and home discovery, syntax boundaries, duplicates, missing files, Unix permissions, Windows fallback and redaction are covered by synthetic tests.
- Authenticated host source reads and remote BagIt CLI downloads succeed against controlled endpoints; archive integrity and safe materialization still gate publication.
- Tests capture received headers to prove explicit-auth precedence, Basic encoding, exact machine matching, separate ports, unauthorized redirect origins, downgrade refusal, retry consistency and truly anonymous fallback.
- Offline and unsupported-source cases fail before credential/network effects; no credentials escape through verbose diagnostics, errors, provenance or persisted configuration.
- Default/native/portable feature checks pass. Native acceptance is recorded only for platforms actually exercised. Documentation states the supported subset and excludes unproven Earthdata/cookie workflows.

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
