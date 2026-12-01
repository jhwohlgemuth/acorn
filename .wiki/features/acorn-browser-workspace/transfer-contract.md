# Approved reviewed transfer contract

Owner approved implementation on November 30, 2026. This contract closes the download gap in ABW-51 and ABW-52; actual transfers still require in-app consent.

## Scope

Add an opt-in CLI plan/apply path used by desktop for GitLab repository files and public non-Needle Hugging Face GGUF files. Preserve existing download defaults. Exclude automatic fallback, OCI, archive extraction and private Hugging Face acquisition from the first implementation. The browser continues using its existing explicit repository loading and workspace Save paths.

## Review record

A versioned JSON plan records the provider, exact HTTPS credential origin, repository/project, immutable revision, relative destination names, byte counts, available SHA-256 digests, license identity/link and whether that evidence was verified. Missing size, checksum or license evidence is shown explicitly; a model transfer is not enabled until its required evidence is available. The plan contains no credentials or arbitrary executable/command arguments.

The review digest binds the canonical serialized plan. A native-selected new destination is retained in native state and displayed before apply. The user reviews the complete file list, total transfer/staging size, license and target, then separately authorizes the transfer. Changing the source, selection or destination invalidates consent.

## Execution

Apply consumes the exact plan and review digest without resolving a mutable branch or choosing another model. Credentials are loaded for the retained exact origin; redirects must not forward them to another origin. Use existing ACORN network/I/O policy and refuse offline acquisition.

Stream bytes into new-file-only staging beneath the selected destination. Enforce each declared file size and total approved byte limit while streaming, verify checksums before finalizing, and refuse replacement of existing files. Check available destination space against the complete staging requirement before transfer. Do not load model weights into memory or start inference.

Cancellation stops the managed operation and removes only files/directories created by that attempt. If cleanup cannot finish, return an explicit partial-transfer inventory for inspection. Success returns the finalized file list, hashes and actual byte counts. The initial flow does not merge existing directories or claim whole-directory atomicity across files.

## Proposed implementation boundaries

- Shared native request/plan validation: `crates/acorn-host/src/command/transfer.rs`.
- CLI plan/apply adapter: `crates/acorn-cli/src/commands/download/transfer.rs`, corresponding CLI arguments and command dispatch; consume existing GitLab/Hugging Face I/O helpers.
- Native path/credential/review state: `crates/acorn-desktop/src/commands/transfer.rs` and its narrow Tauri permissions.
- Desktop source/file/license/destination review: `crates/acorn-web/src/host/transfer.rs` and typed script wrappers.
- Keep provider implementations separately bounded under ABW-51 (GitLab) and ABW-52 (Hugging Face); serialize shared command/permission changes.

## Approval basis

Repository `AGENTS.md` says to ask before a change that “would restructure command flow” or when “a trade-off affects performance or memory.” This introduces a plan/apply CLI path and defines streaming/staging behavior for potentially large transfers. The owner approved this design on November 30; actual transfers still require explicit in-app review and consent.

## Implementation boundary

The shared engine is implemented under `acorn-host/src/command/transfer.rs`. Desktop calls this bounded transport in its managed native operation, keeping cancellation and staging cleanup in the same process. GitLab metadata uses HEAD at an exact commit; public model metadata uses the pinned Hub model-info endpoint. Missing evidence disables transfer. The separate opt-in CLI plan/apply adapter is connected; existing CLI defaults are unchanged. Its explicit token environment variable requires a matching `ACORN_TRANSFER_ORIGIN`.
