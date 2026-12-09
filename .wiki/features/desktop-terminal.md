---
type: Plan
title: "ACORN Terminal page in Desktop"
description: "Add a bounded Terminal page to the Desktop workspace for composing, reviewing, running, cancelling, and copying ACORN CLI commands in-app."
created: "2026-12-09"
updated: "2026-12-09"
difficulty: high
impact: high
package: [acorn-web, acorn-desktop, acorn-host, acorn-cli]
tags: [feature, desktop, terminal, cli, tauri, process, security]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-09

Scope: shared Dioxus page routing, Desktop invoke handler and managed operation state, `acorn-host` companion execution, `acorn-cmd` subprocess boundaries, existing selected-folder authority, and current browser/desktop review flows. The app has no Terminal page or general interactive shell. Existing native operations invoke fixed ACORN companion requests with bounded output; that is the baseline to reuse.

# Goal

Let a user run an ACORN CLI operation from a Desktop “Terminal” page without opening a separate terminal. The page should support structured command composition, read-only command preview, selected working directory, live stdout/stderr, cancellation, status and exit code, session-local history, and copying the exact invocation.

# Safety and product contract

This is an ACORN command runner, not an arbitrary system shell:

- the first argument is always the app-matched `acorn` companion;
- command syntax is parsed by a closed, versioned command catalog and never passed through a shell;
- no generated prompt, agent text, URL, Markdown, or free-form environment value becomes an executable or argument without explicit review;
- the working directory must be the selected workspace root or an authorized subdirectory;
- stdin is not an unrestricted terminal stream in the first release;
- credentials remain in existing native stores and are never copied into command previews/history;
- stdout and stderr are byte/line bounded, redacted, and rendered as text;
- each operation has one cancellation owner and stops on window close/navigation policy; and
- writes use existing review/Save contracts. A Terminal command is not a bypass around selected-root, overwrite, or effect confirmation.

# Execution phases

## TER-01 — Freeze the fixed command catalog

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none; coordinate with the CLI composition and help owners
- Exact write set: `crates/acorn-schema/src/terminal/contract.md` (new), `tests/fixtures/desktop/terminal/commands.json` (new), `.wiki/features/desktop-terminal.md`
- Primary integration lock: Desktop command allowlist
- Outcome: Select the first allowed command families, argument kinds, mutually exclusive options, source/target path policy, output modes, environment allowlist, expected write classification, and review requirement. Exclude arbitrary subcommands and shell syntax.
- Focused validation: Table-test allowed, unknown, ambiguous, path-traversal, shell-metacharacter, credential-bearing, unsupported-interactive, and write-classification examples.
- Handoff: Freeze a versioned catalog and make TER-02 eligible.

## TER-02 — Add portable command request and receipt types

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TER-01
- Exact write set: `crates/acorn-schema/src/terminal/mod.rs` (new), `crates/acorn-schema/src/terminal/command.rs` (new), `crates/acorn-schema/src/terminal/tests.rs` (new), `crates/acorn-schema/src/lib.rs`
- Primary integration lock: terminal schema roots
- Outcome: Add strict command request, argument, working-directory, redaction, cancellation, output-chunk, exit, and bounded receipt values with a catalog version.
- Focused validation: Serde/JSON Schema, unknown-field, path, byte/line, secret, and catalog-version round trips.
- Handoff: Freeze the portable request/result contract without process code.

## TER-03 — Implement the bounded native runner

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TER-02; selected-root and fixed-companion contracts
- Exact write set: `crates/acorn-host/src/command/terminal/mod.rs` (new), `crates/acorn-host/src/command/terminal/tests.rs` (new), `crates/acorn-host/src/command/mod.rs`
- Primary integration lock: native process authority
- Outcome: Resolve the app-matched ACORN companion, validate every command from TER-01, launch without a shell, apply a cleared/allowlisted environment, confine paths, stream redacted bounded chunks, cancel the process group, and return exact exit status.
- Focused validation: No shell expansion, wrong binary/version, traversal, symlink/selected-root escape, oversized output, invalid UTF-8, cancellation, child-tree termination, timeout, and successful fixed invocation.
- Handoff: Freeze the runner and receipt behavior.

## TER-04 — Add Desktop Terminal IPC

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TER-03
- Exact write set: `crates/acorn-desktop/src/commands/terminal.rs` (new), `crates/acorn-desktop/src/commands/terminal/tests.rs` (new), `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/main.rs`
- Primary integration lock: Tauri Terminal operation state
- Outcome: Expose start, output-stream, cancel, status, and clear/history policy commands. Bind each native run to one window and one selected root; reject concurrent unmanaged operations and invalid catalog requests.
- Focused validation: Invoke policy, wrong window/root, duplicate start, cancellation races, stream ordering, shutdown cleanup, and bounded retained history.
- Handoff: Record the IPC contract and make TER-05 eligible.

## TER-05 — Build the Terminal page

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TER-04
- Exact write set: `crates/acorn-web/src/terminal.rs` (new), `crates/acorn-web/src/ui.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/src/tests/terminal.rs` (new), `crates/acorn-web/assets/scripts/terminal.js` (new)
- Primary integration lock: shared Desktop page and route
- Outcome: Add a native-only Terminal navigation entry and page with catalog-backed command composer, working-directory display, preview, confirmation for writes, run/cancel, live output, exit status, and copy command/receipt. Browser mode explains that no native process is available.
- Focused validation: Keyboard, focus, responsive layout, large-output truncation, cancellation, navigation while running, browser fallback, accessible output announcement, and no automatic rerun.
- Handoff: Preserve a stable page contract and make TER-06 eligible.

## TER-06 — Accept, document, and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TER-05
- Exact write set: `crates/acorn-web/README.md`, `crates/acorn-desktop/README.md`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `README.md`, `ARCHITECTURE.md`, `.wiki/features/desktop-terminal.md`, `.wiki/features/index.md`, `.wiki/features/acorn-browser-workspace/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Desktop Terminal release gate
- Outcome: Accept one read-only and one reviewed-write command on each supported Desktop host, publish security/limits/history behavior, and connect the feature to ABW's capability matrix.
- Focused validation: `make web-check`, focused host/Desktop tests, packaged macOS/Linux smoke, cancellation and save/cancel acceptance, generated help, wiki validation, and serialized workspace gates.
- Handoff: Retire this plan after durable documentation and acceptance; Windows rows wait for explicit ABW Windows resumption.

