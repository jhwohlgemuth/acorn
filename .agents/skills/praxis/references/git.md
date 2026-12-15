# Commit messages

Draft one commit message covering **all uncommitted changes**: staged, unstaged and untracked files in every language, not only Rust. Draft only; don't stage, commit or push unless the user asks.

## Gather

```bash
git status --short
git diff HEAD --stat
git diff HEAD
git ls-files --others --exclude-standard
git log --format=%s -15
```

Read the diff, not just file names. Read untracked files that matter. Use `.wiki` plan IDs (such as `PWB-10A`) when the change completes or advances a plan phase.

## Subject line

`<type>(<optional scope>): <description>`

- **type** is exactly one of:

  | Type | Use for |
  | --- | --- |
  | `build` | Build system, dependencies, packaging |
  | `chore` | Maintenance that changes no product, test, doc or build behavior |
  | `ci` | CI configuration and scripts |
  | `docs` | Documentation, plans and skills prose only |
  | `feat` | A new capability or user-visible addition |
  | `fix` | A bug fix |
  | `perf` | A performance improvement |
  | `refactor` | A code change that neither fixes a bug nor adds a feature |
  | `revert` | Reverting an earlier commit (name it in the body) |
  | `test` | Adding or correcting tests only |

  When a change spans types, pick the one that describes its main purpose; mention the rest in the body.
- **scope** is optional: the area changed, such as a crate without its `acorn-` prefix (`web`, `schema`, `cli`) or a skill (`praxis`). Leave it out when the change spans many areas.
- **description** uses the imperative mood ("Add", "Rename", "Fix"; not "Added", "Adds" or "Adding"), says what the commit does, and does **not** end with a period. Follow the capitalization recent `git log` subjects use for the same type.
- Keep the subject to about 72 characters. A subject that needs a list of five things belongs in the body.

## Body

Optional, after one blank line. Wrap at about 72 characters. Explain what changed and why, in a few lines or short `- ` bullets grouped by area. Don't restate the diff line by line. Call out anything a reviewer must know: breaking changes (also add a `BREAKING CHANGE:` footer), renamed or removed paths, and checks run or skipped.

Append any trailers the session or repository requires (for example `Co-Authored-By:`) after the body.

## One-line messages

For `/praxis oneline`, gather and choose the type, scope and description exactly as above, but return only the subject line: no body, no trailers, no blank line. It must stand alone, so name the main change and keep it within about 72 characters. If the changes are too varied for one line to describe honestly, say so and offer one subject line per group, listing each group's files.

## Output

Return the message in one fenced `text` block, ready to paste or pass to `git commit -F -` (for a one-line message, `git commit -m`). If the changes are unrelated enough to deserve separate commits, say so and offer one message per group, listing each group's files.
