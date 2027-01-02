---
type: Plan
title: Make validation messages readable and forgiving
description: Give every validation problem a location, a cause and a likely fix, and show every automatic correction.
difficulty: medium
impact: high
package: [acorn-schema, acorn-analysis, acorn-service, acorn-lib, acorn-cli, acorn-web]
tags: [validation, diagnostics, usability, rads]
status: ready
created: "2026-12-29"
updated: "2026-12-31"
execution: phased
phase_budget_hours: 5
---

# Outcome

A researcher gets from a first draft to a valid record with less guessing. Each problem says where it is, what is wrong and the likely fix, and ACORN never changes a value without showing it.

# Current evidence

Checked on 2026-12-31 by running `acorn check` and `acorn format` on deliberately broken copies of the browser's `summary.json` example. The debug build was made that morning from `87abf775` plus uncommitted Oakley work, which does not change how records are read. Prose, link, readability, FAIR and quality checks were skipped. Browser behavior comes from reading source. The speed measurement is from 2026-12-29, at `bcbc4fa1`.

- **Empty JSON results.** When a record cannot be read, `acorn check --output json` and `json-report` give each error an empty `message` and a null `locator`. The text is only in the check's `context`, which JSON output leaves out. Human and SARIF output show it. A script or an agent learns that the file failed, but not why.
- **Vague list errors.** A mistake inside `dates`, `outputs`, `media`, `websites` or `partners` reports only `data did not match any variant of untagged enum OneOrMany`. Other `meta` lists, such as `keywords` and `rights`, already name the bad entry. The cause is `deserialize_optional_one_or_many` in `types.rs`, which `enrichment` and the lists in `infrastructure.rs` also use. A wrong value of the right type, such as a bad date, is already located.
- **Wrong or noisy locations.** An unknown `meta` field adds a false second error, ``expected `,` or `}` ``. A bad status is located at `meta.status.activ`, which includes the value. A bad date written under `dates` is located at `meta.typedDates[0].date`, and the browser and the CLI agree on that. A language code of the wrong length adds a message that says only `length`. In a YAML file, an unknown field is located at `meta` only, and a list mistake does not even name the list.
- **One mistake at a time.** A record with a bad status and a bad language reports only the status until that is fixed, because the language is checked after the whole record is read.
- **Lost structure in the CLI.** `schema_parse_failure_checks` splits a parse error into text lines, without a separate path or code.
- **No suggestions for names.** An unknown field or value lists every allowed name but never the closest one. Vocabulary terms already get one: `Use canonical vocabulary value 'python' instead of 'Pythn'.`
- **Silent passes.** The identifier scheme `DIO`, relation type `Citez` and organization role `Publsher` pass without a message. An unknown scheme also skips the identifier check. Vocabulary terms with no match pass by design, as the [check guide](../../docs/src/cli-reference/commands/check.md#controlled-vocabulary-checks) says.
- **Quiet corrections.** Plain `acorn format` writes its changes and prints nothing at all at the default log level. `--dry-run` and `-v` show a diff, and `--enrich` already prints one by default.
- **Lost media.** If the folder holds an image, `acorn format` replaces the record's first `media` entry with it. In the test, this replaced a link to a video, and nothing was printed. `--dry-run` shows it. The [format guide](../../docs/src/cli-reference/commands/format.md) says that an image is added only if one is missing.
- **`--fuzzy off` is ignored, and no audit is kept.** `format_metadata` in `crates/acorn-lib/src/io/adapter/mod.rs` corrects keywords, technology, partners and funders with the strict rules before the chosen rules run. `--fuzzy off` still turned `Pythn` into `python`. The report that follows finds nothing left to correct, so no audit file was written in any test. By design, that file also leaves out telephone changes and a filled-in affiliation.
- **The diff is incomplete.** Without `--enrich`, the diff compares the record as ACORN read it with the result, not the file with the result. In the test, `format` also added `"status": "active"`, renamed `dates` to `typedDates` and `title` to `description` in `websites`, and expanded short entries such as `"eng"`. Neither `-v` nor `--dry-run` showed any of this.
- **Checking is already fast.** The portable check took 12 to 44 ms per record. The prose and link checks in the CLI were not timed.
- **Browser recovery.** Edits stay a draft until **Save**, and the editor has undo. Saving replaces the stored file and keeps no earlier version. Each problem with a location has a button that reveals it, but there is no "next problem" control. `crates/acorn-web/STORAGE.md` now lists everything the browser keeps and what deletes it.

# Decisions

- Ease of input and readability come first. Detail stays available for those who want it.
- Never downgrade a real error to make a record pass.
- Suggest a name only when there is one closest match: at most two edits away, or one for names under five characters. On a tie, suggest nothing.
- `acorn check` only suggests. `acorn format` keeps its current matching rules and reports each change as `path: original -> corrected (reason)`. A value counts as changed when it differs from the file, so an added default is reported. Renamed fields and entries written in their long form are summed up in one line.
- Custom schemes, roles and relation types stay valid. Warn only when one is a near miss of a known name.
- Do not build incremental rechecking. Reconsider it only if a measured recheck is noticeably slow.
- The RADS field changes have landed, so this plan changes no field names or shapes.
- Out of scope: animations, sounds, scores, and anything that hides or delays an error.

# Acceptance criteria

- Every schema problem in the evidence above has a correct path and a message that states the cause.
- An unreadable record gives the same path and message in human, JSON and SARIF output.
- Tests cover a clear match, a tie and an unknown value.
- No automatic correction is silent at the default log level, and `acorn format` never replaces a `media` entry that the author wrote.
- Every example record in the new guide is tested.

# Risks

- Tests, snapshots and SARIF rules may depend on current messages. Keep existing diagnostic codes, and update snapshots only where wording changes on purpose. Filling in the empty JSON `message` and `locator` keeps the shape of the output.
- A warning recorded as unsuccessful makes `acorn check` exit with an error unless `--no-fail` is set. The `unknown_hardware` warnings that VAL-05 follows are recorded as successful, so they are shown and the check passes. Keep that in VAL-05, or it can fail a pipeline that passes today. Describe the new warnings in the changelog.

# Related plans

- [Mint persistent names for research activities](./rad-activity-identifiers.md) edits the same schema files and check command.
- [Modular web and desktop themes with complete Retro settings coverage](../refactors/modular-app-themes/index.md) also edits `app.css`.

# Execution phases

Use one pull request per phase. VAL-01, VAL-08 and VAL-10 do not depend on each other. VAL-10 comes first in urgency, because it loses data.

## VAL-01 — Name the bad entry in every list

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/src/types.rs`, `crates/acorn-schema/src/standard/rads/entry.rs`, `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`
- Primary integration lock: research-activity schema
- Outcome: Mistakes in `dates`, `outputs`, `media`, `websites` and `partners` name the entry and the cause, as `keywords` does.
- Focused validation: `cargo nextest run -p acorn-schema validation_regressions` with JSON and YAML cases for all five fields; `make check-wasm`
- Handoff: Fix the shared reader in `types.rs`, so that `enrichment` and the lists in `infrastructure.rs` improve too, and test one of those. `Entries` in `entry.rs` already names the bad entry for the other lists. Do not change `OneOrMany` in `acorn-core`, which many other formats use. Remove VAL-01 and mark VAL-02 ready.

## VAL-02 — Correct locations and remove noise

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-01
- Exact write set: `crates/acorn-schema/src/codec.rs`, `crates/acorn-schema/src/pid/raid/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`, `crates/acorn-service/src/service.rs`, `crates/acorn-service/src/tests/mod.rs`
- Primary integration lock: research-activity schema
- Outcome: One mistake gives one error, located at the field name the author wrote, with no value in the path and no message that is only a code.
- Focused validation: `cargo nextest run -p acorn-schema -p acorn-service` with an unknown `meta` field, a bad status, a bad date under `dates` and under `typedDates`, a bad language, and two separate reading mistakes that must both appear, each in JSON and YAML
- Handoff: `filter_czml_diagnostics` in `codec.rs` already drops this kind of follow-on error for CZML; reuse it. YAML is read by `serde_norway`, which gives no path, so read YAML through a JSON value as TOML and ZON are. A mistake found only after reading, such as a bad language, may still wait until the record can be read. Remove VAL-02 and mark VAL-03 and VAL-04 ready.

## VAL-03 — Keep the path and code in CLI checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-02
- Exact write set: `crates/acorn-analysis/src/check.rs`, `crates/acorn-analysis/src/tests/`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/tests/mod.rs`, `crates/acorn-cli/tests/check.rs`, `crates/acorn-cli/tests/snapshots/`
- Primary integration lock: Analyzer/check contract
- Outcome: `acorn check` reports the same path, code and message as the browser when a research activity cannot be read, and JSON output is no longer empty.
- Focused validation: `cargo nextest run -p acorn-analysis` and `cargo nextest run -p acorn-cli --test check`, covering human, `json`, `json-report` and SARIF output
- Handoff: Remove VAL-03 and record any output change in the changelog.

## VAL-04 — Suggest the closest field or value

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-02
- Exact write set: `crates/acorn-schema/src/suggestion/mod.rs` (new), `crates/acorn-schema/src/suggestion/tests.rs` (new), `crates/acorn-schema/src/lib.rs`, `crates/acorn-schema/src/codec.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`
- Primary integration lock: Schema roots
- Outcome: Unknown fields and values gain a suggestion, such as ``meta.keywords[1]: unknown field `subjct`. Did you mean `subject`?``, using `optimal_string_alignment_distance` in `acorn_core::similarity`, which counts two swapped letters as one edit.
- Focused validation: `cargo nextest run -p acorn-schema suggestion` with a clear match, a tie, a short name and no match; `make check-wasm`
- Handoff: Remove VAL-04. VAL-05 becomes ready once VAL-03 is also removed.

## VAL-05 — Warn about near misses that pass today

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-03, VAL-04
- Exact write set: `crates/acorn-schema/src/standard/rads/advice.rs` (new), `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`, `crates/acorn-analysis/src/check.rs`, `crates/acorn-service/src/service.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `docs/src/cli-reference/commands/check.md`, `CHANGELOG.md`
- Primary integration lock: Analyzer/check contract
- Outcome: Identifier schemes, relation types and organization roles that nearly match a known name give a warning with a suggestion.
- Focused validation: `cargo nextest run -p acorn-schema -p acorn-analysis -p acorn-service` with `DIO`, `Citez` and `Publsher`, plus one custom value of each kind that passes without a warning. Follow the existing `unknown_hardware` check.
- Handoff: Remove VAL-05 and mark VAL-07 ready.

## VAL-10 — Stop format from replacing media and ignoring `--fuzzy`

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-lib/src/io/adapter/mod.rs`, `crates/acorn-lib/src/io/adapter/tests/mod.rs`, `crates/acorn-cli/tests/format.rs`, `docs/src/cli-reference/commands/format.md`, `CHANGELOG.md`
- Primary integration lock: CLI format command
- Outcome: `acorn format` adds an image from the folder only when the record has no `media`, follows `--fuzzy`, and writes an audit file that lists the vocabulary values it corrected.
- Focused validation: `cargo nextest run -p acorn-lib io::adapter` and `cargo nextest run -p acorn-cli --test format`, with an image in the folder beside a record that has an image, a video or no media; `Pythn` with `--fuzzy off`, `strict` and `relaxed`; and an audit entry that holds the original value
- Handoff: `format_metadata` ends with `.format()`, which always uses the strict rules. Remove that call and let `format_with_vocabulary_report` do the work once. `test_research_activity_format` covers adding an image to a record without media; nothing covers a record that already has some. Remove VAL-10 and mark VAL-06 ready.

## VAL-06 — Report every correction made by format

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-10, so that the report holds the original values
- Exact write set: `crates/acorn-cli/src/commands/format/mod.rs`, `crates/acorn-cli/src/commands/format/changes.rs` (new), `crates/acorn-cli/src/commands/format/tests/mod.rs`, `crates/acorn-cli/tests/format.rs`, `docs/src/cli-reference/commands/format.md`
- Primary integration lock: CLI format command
- Outcome: By default, `acorn format` lists each value it changed or filled in on standard error, including telephone, affiliation and a default such as `status`, and its file output is unchanged.
- Focused validation: `cargo nextest run -p acorn-cli --test format` with a vocabulary change, a telephone change, a filled-in affiliation, an added status, a record with short entries, an ambiguous value left alone and a file with no changes
- Handoff: Compare with `FormatNormalization::original`, not `before`, which already holds the defaults. `--quiet` still prints nothing. Runs with `--enrich` or a format hook go through `run_workflow` and print a diff by default; give them the same list. If the shared diff itself should change, that is a new phase, because the native `format` tool uses it too. Remove VAL-06.

## VAL-07 — Teach with tested examples

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: VAL-05
- Exact write set: `docs/src/learn/first-record.md` (new), `docs/src/_assets/first-record/` (new), `docs/src/SUMMARY.md`, `docs/src/learn/researcher.md`, `crates/acorn-service/src/tests/mod.rs`
- Primary integration lock: documentation generation
- Outcome: A short guide shows a minimal record, one with a common mistake and its message, and a detailed record. It follows the [Quick Quest](../../docs/src/learn/quick-quest.md), which checks, formats and exports a finished record but does not teach writing one.
- Focused validation: `cargo nextest run -p acorn-service` reads the same example files as the guide and checks the documented message; `mdbook build docs`
- Handoff: Remove VAL-07.

## VAL-08 — Add next and previous problem controls

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/src/results/mod.rs`, `crates/acorn-web/src/results/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/tests/browser/results-filter.spec.mjs`, `crates/acorn-web/design-system/`, `crates/acorn-web/README.md`
- Primary integration lock: browser Review and Format controls
- Outcome: In Review, buttons move to the next or previous visible problem that has a location, and reveal it in the editor.
- Focused validation: `cargo nextest run -p acorn-web results`; `make design-check`; the build and browser-test steps in `AGENTS.md`, covering keyboard use, filters, sorting and no located problems
- Handoff: Remove VAL-08.

## VAL-09 — Restore the previous saved version of a file

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: the owner approves keeping one earlier version of each edited file in browser storage
- Exact write set: `crates/acorn-web/assets/workspace-storage.js`, `crates/acorn-web/assets/workspace-storage.test.mjs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/src/ui.rs`, `crates/acorn-web/tests/browser/workspace-storage.spec.mjs`, `crates/acorn-web/STORAGE.md`, `crates/acorn-web/README.md`
- Primary integration lock: browser workspace storage
- Outcome: After a bad save and a reload, a user can restore the version from before that save.
- Focused validation: `node --test crates/acorn-web/assets/workspace-storage.test.mjs` and the storage smoke test, covering reload, a second window, a full disk quota, `remote` buckets and **Delete all data**
- Handoff: Describe the earlier version, and what deletes it, in `STORAGE.md`. Oakley saves files too, so a save it made can also be undone. Remove VAL-09. When no phase remains, delete this plan and its index entries.
