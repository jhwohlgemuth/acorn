---
name: praxis
description: The canonical skill for writing, reviewing and refactoring ACORN Rust code. Use whenever ACORN Rust is written, changed or reviewed; for ACORN rules such as no `?`, no early returns, one-line conditions and declaration order; for schema fields, CLI commands, analyzers or export code; for clippy::unwrap_used, eserde, logging or feature flags; for the rubric (rule IDs and ast-grep rules); before committing, as a pre-commit check of changed Rust or to draft a commit message; or when unsure where ACORN code, tests or fixtures live.
license: MIT
compatibility: Any Agent Skills harness. Needs git; the rubric checks need make, Python 3 and either Node.js (npx) or an ast-grep 0.51.4 binary named in AST_GREP.
metadata:
  topics: "none (pre-commit check), sort, rust, review, rubric, tasks, errors, conventions, git, oneline"
---

# ACORN praxis

Load only the reference the current task needs. The always-on rules are in the repository's root `AGENTS.md`; these references explain them, and every checkable rule has a `PRX-*` ID in the [rubric](references/rubric.md), the skill's rule catalog.

## Topics

The topic is the word that follows the skill's name in the user's request, however the harness invokes skills: `/praxis sort` (Claude Code), `$praxis sort` (Codex), or plain text such as "use praxis sort". Harnesses that substitute arguments also fill it in here: $ARGUMENTS

If that line still shows a placeholder or is blank, take the topic from the user's message. With a topic, read only that topic's reference and apply it to [the change](#the-change), unless the user names other files or code. With no topic, run the [pre-commit check](#pre-commit-check).

### The change

By default every topic except `git` and `oneline` works on the Rust lines that differ from the merge base with `main`: committed on this branch, uncommitted, or in untracked files. List the files with:

```bash
git diff --name-only --diff-filter=d $(git merge-base main HEAD) -- '*.rs'
git ls-files --others --exclude-standard -- '*.rs'
```

Leave out `tests/fixtures/praxis-rubric/`, whose violations are deliberate. Apply edits such as sorting only within the changed scope, not to whole untouched files.

| Topic | Reference | What to do |
| --- | --- | --- |
| (none) | [review.md](references/review.md), [sort.md](references/sort.md) | Run the pre-commit check on the current changes |
| `sort` | [sort.md](references/sort.md) | Order declarations, `impl` blocks and tests in the changed scope |
| `rust` | [rust.md](references/rust.md) | Write or refactor Rust to ACORN's rules |
| `review` | [review.md](references/review.md) | Review Rust code in priority order, citing `PRX-*` IDs; run `make rubric-check` first |
| `rubric` | [rubric.md](references/rubric.md) | Look up rules; run the `make rubric-*` checks |
| `tasks` | [tasks.md](references/tasks.md) | Follow a recipe: schema field, CLI command, analyzer, export |
| `errors` | [errors.md](references/errors.md) | Fix `unwrap`, `color-eyre` and `eserde` issues |
| `conventions` | [conventions.md](references/conventions.md) | Logging, `Untrusted`, features, docs |
| `git` | [git.md](references/git.md) | Draft a Conventional Commits-style message for all uncommitted changes (every file, not only Rust) |
| `oneline` | [git.md](references/git.md#one-line-messages) | Same as `git`, but only the subject line |

For an unknown topic, say so and list the topics above. When the skill was loaded for a task rather than invoked by name (no topic and no request to check or commit), route with the [references](#references) table instead of running the pre-commit check.

## Pre-commit check

Checks [the change](#the-change) before it is committed. Report findings; don't edit code unless the user asks.

1. **Rubric:** run `make rubric-check`. Every `error` finding on a changed line must be fixed before committing; list `warning` and `hint` findings too.
2. **Scope:** list the changed Rust files as in [the change](#the-change). With none, say so and stop after reporting step 1.
3. **Format and lint:** for each crate the files belong to, run `cargo fmt -p <crate> --check` and `cargo clippy -p <crate> --no-deps --all-targets`. Don't run workspace-wide formatting.
4. **Review:** read the changed lines and enough context to judge them against [review.md](references/review.md) in its priority order, the [sorting rules](references/sort.md) within the changed scope, and the `prose` entries in the [rubric](references/rubric.md) that tools cannot check.
5. **Report:** start with a one-line verdict, either **ready to commit** or **not ready** with the blocking count, and the commands' results. Then group findings as **Must fix** (rubric errors, clippy or fmt failures, bugs, reachable panics), **Should fix** and **Consider**. Give each a `file:line`, the `PRX-*` ID or lint it breaks, and the smallest fix as code. End with two or three things the change does well.

## References

| Task | Read |
| --- | --- |
| Writing or refactoring Rust: ACORN control-flow and shape rules, ownership, naming, types, idioms, concurrency, performance | [rust.md](references/rust.md) |
| Ordering declarations, `impl` blocks and tests | [sort.md](references/sort.md) |
| Reviewing Rust code | [review.md](references/review.md) |
| Looking up a rule ID, its severity or which tool enforces it | [rubric.md](references/rubric.md) |
| Schema field, CLI command, analyzer, export/PowerPoint fix, test commands, debugging, finding code | [tasks.md](references/tasks.md) |
| `clippy::unwrap_used`, `color-eyre` errors, `eserde` multi-error JSON entry points | [errors.md](references/errors.md) |
| Logging and `Label` output, `Untrusted` model output, feature flags, `rayon`, `bon`, doc standards, common pitfalls | [conventions.md](references/conventions.md) |
| Writing a commit message | [git.md](references/git.md) |

## Rubric

The rubric is the rule catalog plus the ast-grep rules that enforce its structural entries. They run with the pinned ast-grep CLI (`@ast-grep/cli` 0.51.4):

```bash
make rubric-check      # findings on Rust lines changed against main; error findings fail
make rubric-baseline   # full scan; fails when any rule's count rises above baseline.json
make rubric-test       # rule unit tests, fixture expectations and rule-to-catalog linkage
```

Configuration is [sgconfig.yml](sgconfig.yml), rules are in [rubric/](rubric/), shared matchers in [utils/](utils/), and rule tests in [tests/](tests/). Every rule's `note` names its `PRX-*` ID. To suppress a deliberate exception, put `// ast-grep-ignore: <rule-id>` on the line above and say why in the same comment.
