---
type: Plan
title: ACORN CLI shell completion files
description: Close workspace validation for the generated ACORN shell completion files.
created: "2026-11-30"
updated: "2026-12-01"
difficulty: low
impact: medium
package: [acorn-cli]
tags: [cli, shell-completion, os:macos, os:linux, os:windows]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `CLI completion selector/generator`, `completions/`, `README.md`, `Makefile`, `generated CommandLineHelp.md`, `completion tests`; overlapping history through `b8579271` and the existing uncommitted tree. Generation and installation documentation are implemented. Final all-feature lint remains incomplete after two stalled aws-lc-sys build attempts; completion/help drift was not rerun during this review. Unavailable Fish/PowerShell hosts must not be described as tested. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Outcome and boundaries

Users can load checked-in `acorn` completion files for Bash, Zsh, Fish, and PowerShell. The files reflect the current clap command tree, including nested subcommands, options, aliases, and enumerated values. Generation is deterministic and does not initialize tracing, a database, or network services.

Use `clap_complete` with `Arguments::command()` as the single source of truth. Expose a hidden `--generate-completions <SHELL>` path that writes one selected script to stdout before normal startup, following the existing `--markdown-help` path. Check in the four generated files under `completions/`. Completion is static; command-specific dynamic suggestions, package-manager installation, and shell startup-file edits are outside this outcome.

# Current evidence

On November 30, CSC-01 and CSC-02 landed in the working tree. The hidden selector accepts Bash, Fish, PowerShell, and Zsh, generates from `Arguments::command()` before normal startup, and uses `clap_complete` 4.6.3 without upgrading the existing clap packages. Four scripts are checked in under `completions/`; `make completions`, `make check-completions`, README loading instructions, and regenerated `CommandLineHelp.md` are present.

`cargo test -p acorn-cli --bin acorn completion --offline` passed 2 tests, `cargo clippy -p acorn-cli --bin acorn --offline -- -D warnings` and `cargo fmt --package acorn-cli -- --check` passed, and `make check-completions` matched all four files byte-for-byte. Direct binary output matched `acorn.bash` with zero stderr despite an unusable database path; an invalid shell exited 2 with a clap argument error. Bash and Zsh syntax and load checks passed. Fish is not installed. The local `pwsh` installation crashes during startup with `System.IO.FileLoadException` before parsing the script, both inside and outside the sandbox; no PowerShell script-validity result is claimed. The preceding code-cleanup logs now supply 3,634 passing workspace tests, default-feature Clippy, formatting and portability evidence. The December 1 portfolio review also passed non-mutating protobuf, shell and SQL lint. All-feature Clippy stalled in the aws-lc-sys build script on both the four-job run and a one-job retry; both were stopped, not passed. Final all-feature lint plus a fresh completion/help drift check still prevent retirement.


# Dependencies and ownership

Generation, checked-in artifacts, and documentation are implemented. CSC-03 needs a functioning all-feature dependency build and the CI/build lock for final validation; no implementation worker retains these locks. [CLI composition](../refactors/core/cli-composition-boundary.md) and other command work do not depend on this validation, but overlapping CLI, manifest, Makefile, and help edits must serialize with their owners. Do not overwrite unrelated worktree changes.

# Acceptance criteria

- All four files are generated from `Arguments::command()` for the executable name `acorn`, and regeneration produces byte-identical checked-in files.
- Completion generation succeeds without a database, network access, or command execution; stdout contains only the selected script, and invalid shell names receive clap's normal nonzero argument error.
- Focused tests cover shell selection and representative root and nested command/option names; available shell parsers or load checks validate the scripts, with unavailable native shells called out rather than claimed.
- README installation instructions identify each file and how to source or install it. Generated CLI help stays in sync, and the serialized repository lint/test gates pass on a stable tree.

# Execution phases

## CSC-03 — Run stable-tree integration gates

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: complete the currently stalled aws-lc-sys dependency build on a verified build environment; claim CI/build for the serialized all-feature lint and completion/help checks. No passing all-feature gate is recorded; external/build waiting does not consume phase time.
- Exact write set: `.wiki/features/cli-shell-completions.md`, `.wiki/features/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`, `progress.md`; a discovered product defect requires a separate bounded repair phase with its own write set.
- Primary integration lock: CI/build
- Outcome: Verify the generated CLI completion feature against the repository-wide gates and retire the plan if acceptance holds.
- Focused validation: Recheck `make check-completions` and generated help, then run serialized `make lint` and `make test` on the stable tree. Record Fish and PowerShell host validation only if functioning shells are available; otherwise preserve the precise limits above.
- Handoff: Preserve any validation result and limits in durable documentation, then remove this plan and its index, network, and lane entries when acceptance passes.
