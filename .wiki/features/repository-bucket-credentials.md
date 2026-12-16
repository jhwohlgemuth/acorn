---
okf_version: "0.1"
type: Plan
title: Authenticated GitHub and GitLab bucket downloads
description: Add a GitHub token and opt-in netrc credentials to GitHub and GitLab repository bucket downloads without weakening origin scoping or existing GitLab token behavior.
created: "2026-12-10"
updated: "2026-12-10"
difficulty: medium
impact: medium
package: [acorn-lib, acorn-host, acorn-cli]
tags: [feature, authentication, downloads, netrc, github, gitlab, buckets]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-10

Scope: `crates/acorn-lib/src/io/config/bucket/{mod,source}.rs`, `crates/acorn-lib/src/io/api/github/mod.rs`, `crates/acorn-lib/src/io/api/mod.rs`, `crates/acorn-lib/src/util/constants/app.rs`, `crates/acorn-core/src/location/mod.rs`, `crates/acorn-host/src/http/mod.rs`, `crates/acorn-host/src/netrc/load.rs`, `crates/acorn-cli/src/commands/download/mod.rs`, and `docs/src/cli-reference/configuration.md`, read from the working tree after the netrc archive plan was retired. No external GitHub or GitLab documentation has been inspected yet; every external authentication claim below is unresolved until RBC-01 records primary-source evidence.

# Goal

Users can download from private GitHub and GitLab repository buckets with `acorn download`, using either a provider token in the environment or an opt-in netrc file (`--netrc` or `--netrc-file PATH`). Existing anonymous GitHub downloads and environment-token GitLab downloads keep working unchanged.

# Scope

## In scope

- Repository buckets, whether named on the command line or listed in an ACRE configuration's `buckets`, whose repository is GitHub (`github.com`) or GitLab (any configured GitLab domain).
- Both request kinds that a bucket download makes: file enumeration (GitHub tree API; GitLab repository tree API) and per-file content download (GitHub raw content; GitLab `repository-file-raw`).
- A GitHub token read from the environment, matching the existing GitLab environment-token pattern.
- Netrc credentials for the same two providers, reusing the existing `acorn-host` parser, loader, and origin-scoping rules.
- Mixed batches: `--netrc` accepts any combination of HTTPS BagIt archive URLs and GitHub/GitLab repository buckets.

## Out of scope

- GitHub Enterprise Server. Current enumeration builds `api.{host}`, which does not match Enterprise's `{host}/api/v3` layout; fixing that is a separate change.
- Hugging Face, OCI, generic Git, and local buckets; model and tool downloads; link checking; OAuth device or browser sign-in; Git credential helpers; credential storage or editing.
- `acorn create`, intake, bot, and other GitLab API callers. Only `acorn download` bucket paths change.
- Live private-repository acceptance. Validation uses local HTTPS fixtures and synthetic credentials unless the owner later supplies disposable test repositories.

# Current evidence

- Bucket string classification moved to `TryFrom<&str> for acorn_acre::BucketSource` (`crates/acorn-acre/src/bucket.rs`) in ACR-04. `acorn-lib`'s `io::config::Bucket` and `BucketSource` are runtime transfer types built `From` the ACRE values; the source adapters stay in `bucket/source.rs`.
- `Sources::validate_netrc_sources` (`crates/acorn-lib/src/io/config/bucket/mod.rs:372`) rejects every `SourceInput::Bucket` and accepts only HTTPS URLs whose path or `--archive-format` is an archive type. The CLI calls it before loading the credential file (`crates/acorn-cli/src/commands/download/mod.rs:190`).
- GitLab enumeration (`RepositoryBucketSource::file_paths`, `source.rs:301`) uses `gitlab::Options::from_env()`. GitLab file download (`download_item`, `source.rs:263`) attaches a header from `Credential::from_env(&GITLAB_CREDENTIAL_VARIABLE_PAIRS)`: `GITLAB_TOKEN` and `PRIVATE_TOKEN` as `PRIVATE-TOKEN`, then `CI_JOB_TOKEN` as `JOB-TOKEN` (`crates/acorn-lib/src/util/constants/app.rs:141`).
- GitHub sends no credentials. Enumeration calls `github::tree_paths` with an endpoint built from the `github::api` template (`crates/acorn-lib/src/io/api/github/mod.rs:149`), and the `github` module has no token, `Authorization`, or header handling. File downloads use `Repository::raw_url` (`crates/acorn-core/src/location/mod.rs:534`), a `https://raw.githubusercontent.com/...` URL with no headers (`source.rs:289`).
- So GitHub enumeration and file content come from two origins (`api.github.com` and `raw.githubusercontent.com`). GitLab uses one origin, the GitLab domain, for both.
- `DownloadItem` carries optional per-item `headers` (`crates/acorn-lib/src/io/download.rs:36`); bucket transfers already pass GitLab credentials this way.
- `acorn-host` `HttpClient::with_netrc` (`crates/acorn-host/src/http/mod.rs:152`) authorizes netrc credentials only for the initial URL's origin. `request_with_headers` gives explicit headers precedence over netrc and strips credential headers on origin change. A repository bucket needs more than one authorized origin and many requests per batch, so this single-origin constructor cannot be reused unchanged.
- The `acorn-lib` HTTP module strips sensitive credential headers by name (`is_credential_header`, `crates/acorn-lib/src/io/http/mod.rs:654`). Whether bucket file downloads that follow redirects drop the custom `PRIVATE-TOKEN` header on a cross-origin redirect has not been tested.
- User documentation says netrc applies only to HTTPS archives and that provider credentials take precedence (`docs/src/cli-reference/configuration.md`, "Netrc for remote BagIt archives").

# Proposed decisions

RBC-01 confirms or replaces each of these with primary-source evidence and the owner's approval before any implementation phase starts.

1. **GitHub environment token.** Read `GITHUB_TOKEN`, then `GH_TOKEN`, and send it as `Authorization: Bearer <token>`. Use the same `Credential`/`Authenticator` precedence mechanism as GitLab.
2. **Precedence.** For each request, use an environment provider token first, then a matching netrc entry, otherwise send the request anonymously. This keeps the documented rule that provider credentials take precedence.
3. **Netrc host matching.** Netrc entries match exact hostnames, as they do for archives. GitHub enumeration and raw-content requests are each authorized only for their own origin, and each needs its own netrc `machine` entry, unless RBC-01 records that one documented host serves both.
4. **GitLab netrc transport.** GitLab's REST API may not accept HTTP Basic credentials. If RBC-01 confirms that, a netrc entry for a GitLab host supplies its `password` as the `PRIVATE-TOKEN` value, still scoped to that exact origin. Otherwise Basic is used.
5. **GitHub raw content.** If RBC-01 finds that `raw.githubusercontent.com` does not accept the chosen credential form for private repositories, private GitHub file downloads switch to the repository contents API with the raw media type. Anonymous public downloads stay on `raw_url`.
6. **Redirects.** No credential header of any kind, including `PRIVATE-TOKEN`, `JOB-TOKEN`, and `Authorization`, survives a cross-origin redirect. HTTPS-to-HTTP downgrades never carry credentials.

# Dependencies

- The retired netrc archive work supplies the parser, loader, preflight pattern, and `NetrcArchiveContext`. No open plan blocks this one.
- [Shared API client contract](../refactors/api/shared-client-contract.md) API-04 also writes `crates/acorn-lib/src/io/api/github/mod.rs`. RBC-02 and API-04 must not run concurrently; whichever lands second rebases onto the other. Neither depends on the other's outcome.
- Bucket source and transfer files are under the Transfer/archive integration lock. CLI flag help and `CommandLineHelp.md` follow the CLI contract and Documentation generation locks.

# Acceptance criteria

- With `GITHUB_TOKEN` or `GH_TOKEN` set, a private GitHub bucket fixture enumerates and downloads; without a credential, public GitHub downloads behave as before.
- `--netrc` and `--netrc-file` authenticate GitHub and GitLab bucket enumeration and file downloads against local HTTPS fixtures, alone and mixed with HTTPS archive sources.
- Environment tokens take precedence over netrc for the same request. Netrc never applies to an origin it was not matched to. Every credential header, including `PRIVATE-TOKEN`, is removed on cross-origin redirects.
- Local, Hugging Face, OCI, and generic Git buckets still reject the netrc flags before the credential file is opened. Offline mode rejects them before any network effect.
- No token or password appears in ACRE, provenance, activity records, logs, or verbose errors.
- `docs/src/cli-reference/configuration.md` and `README.md` describe supported providers, environment variables, netrc host entries, precedence, and limits. `CommandLineHelp.md` matches the CLI.
- `make test`, `make check-wasm`, and the serialized lint gate pass. The wiki validator passes after the plan is retired.

# Execution phases

## RBC-01 — Freeze the provider credential contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `.wiki/features/repository-bucket-credentials.md`
- Primary integration lock: none (documentation of external contracts)
- Outcome: Open the GitHub and GitLab primary documentation and record, with precise locators, how each authenticates: the GitHub tree API, `raw.githubusercontent.com` for private repositories, the GitHub contents raw media type, and the GitLab repository tree and `repository-file-raw` endpoints with Basic versus `PRIVATE-TOKEN` credentials. Also record which hosts serve each request and their redirect behavior. Turn each proposed decision into a verified, revised, or owner-approved decision, and record a fixture design for every request kind.
- Focused validation: every external claim cites a primary source with an inspected passage; the planning wiki validator passes.
- Handoff: Replace "Proposed decisions" with frozen decisions. Mark RBC-02 and RBC-03 `ready` if no blocking question remains; otherwise record the owner question and keep them `planned`.

## RBC-02 — Add GitHub environment-token authentication

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RBC-01 decisions 1, 2, 5, and 6 frozen; API-04 not running concurrently.
- Exact write set: `crates/acorn-lib/src/util/constants/app.rs`, `crates/acorn-lib/src/io/api/github/mod.rs`, `crates/acorn-lib/src/io/api/github/tests.rs`, `crates/acorn-lib/src/io/config/bucket/source.rs`, `crates/acorn-lib/src/io/config/bucket/tests.rs`
- Primary integration lock: Transfer/archive
- Outcome: GitHub bucket enumeration and file downloads send the frozen GitHub token form when `GITHUB_TOKEN` or `GH_TOKEN` is set, scoped to their own origins. Anonymous behavior is unchanged when neither is set.
- Focused validation: local HTTPS fixtures prove authenticated tree and content requests, anonymous fallback, variable precedence, header removal on cross-origin redirects, and redacted errors. Run `cargo nextest run --package acorn-lib --features analysis,net,netrc github`. `bucket/tests.rs` compiles only with the `netrc` feature (`bucket/mod.rs:439`), so bucket-level token tests need that feature too.
- Handoff: Record the token contract for RBC-04 and RBC-05 documentation.

## RBC-03 — Generalize the netrc context to repository buckets

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RBC-01 decisions 2, 3, 4, and 6 frozen.
- Exact write set: `crates/acorn-lib/src/io/config/bucket/mod.rs`, `crates/acorn-lib/src/io/config/bucket/source.rs`, `crates/acorn-lib/src/io/config/bucket/tests.rs`
- Primary integration lock: Transfer/archive
- Outcome: A netrc context authorizes a bounded set of exact origins derived from the selected sources. `validate_netrc_sources` accepts GitHub and GitLab repository buckets alongside HTTPS archives and still rejects every other source before credentials load. GitLab enumeration and file downloads use matching netrc entries in the frozen transport form. Environment tokens take precedence, and `PRIVATE-TOKEN` and `JOB-TOKEN` are removed on cross-origin redirects.
- Focused validation: GitLab fixture tests for netrc-only, environment-over-netrc, missing entry (anonymous), mixed archive and GitLab batches, rejected source kinds, offline preflight, and redirect stripping. Run `cargo nextest run --package acorn-lib --features analysis,net,netrc netrc`.
- Handoff: Leave the origin-set context ready for RBC-04's GitHub origins.

## RBC-04 — Apply netrc to GitHub bucket requests

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RBC-02 and RBC-03.
- Exact write set: `crates/acorn-lib/src/io/api/github/mod.rs`, `crates/acorn-lib/src/io/api/github/tests.rs`, `crates/acorn-lib/src/io/config/bucket/source.rs`, `crates/acorn-lib/src/io/config/bucket/tests.rs`
- Primary integration lock: Transfer/archive
- Outcome: GitHub enumeration and content requests use netrc entries matched to their own origins when no GitHub environment token is set.
- Focused validation: GitHub fixture tests for netrc-only, token-over-netrc, entries for only one of the two origins, and redirect stripping.
- Handoff: Make RBC-05 eligible.

## RBC-05 — Wire the CLI and document the contract

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RBC-04.
- Exact write set: `crates/acorn-cli/src/commands/download/mod.rs`, `crates/acorn-cli/src/commands/download/tests/mod.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `CommandLineHelp.md`, `docs/src/cli-reference/configuration.md`, `README.md`
- Primary integration lock: CLI contract
- Outcome: `acorn download --netrc` and `--netrc-file` accept GitHub and GitLab buckets from the command line and from ACRE configuration. Flag help, the configuration guide (including the netrc supported-platforms table), and the README describe providers, environment variables, netrc host entries, precedence, and exclusions.
- Focused validation: CLI tests for GitHub, GitLab, and mixed batches, plus unsupported-source and offline preflight. Run `cargo nextest run --package acorn-cli --bin acorn netrc` and the `commands::download` suite, then run `make help-cli` and confirm no unexpected diff.
- Handoff: Make RBC-06 eligible.

## RBC-06 — Integrate, validate, and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RBC-05, and a stable worktree for the auto-fixing lint target.
- Exact write set: `.wiki/features/repository-bucket-credentials.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Documentation generation
- Outcome: Broad gates pass and the plan is retired with its index, network, and lane entries.
- Focused validation: `make test`, `make check-wasm`, serialized `make lint` (or its non-mutating equivalent while other sessions have edits in progress), and the planning wiki validator.
- Handoff: Delete this plan once its durable facts live in code, tests, and user documentation.
