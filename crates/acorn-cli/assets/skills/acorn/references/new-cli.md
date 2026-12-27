# New CLI apps

Use this to start a Rust command-line app, or bring an existing one in line, with the decisions behind the `acorn` command. It covers what the app does at its edges and which checks it must pass. For how to write the Rust itself, also use the Praxis skill when it is installed; the rules below are the minimum when it is not.

## Steps

1. Agree on the app's name, its first command, what it reads, what it writes, and whether it uses the network. Ask when any of these is unclear.
2. Copy the [starter](./cli-starter.md) and rename `sprout` and `SPROUT_`. It gets its help style, shared options, logging and exit codes from [`acorn-sdk`](#start-from-acorn-sdk), so it holds only what is specific to the app. Commit `Cargo.lock`, and list `/target` in `.gitignore`.
3. Replace the sample command with the first real one. Keep one folder per command: `src/commands/<name>/mod.rs` and `tests.rs`.
4. Add only the options from [Design decisions](#design-decisions) that the app needs. A flag that does nothing is worse than no flag.
5. Run the [gates](#quality-gates) and fix what they report.

## Design decisions

| Decision | What to do |
| --- | --- |
| Results and status are separate | Results go to standard output. Write results with `terminal::write_stdout`. Status, progress and errors go to standard error through `tracing` with `Label::*()`; both come from `acorn-sdk`. `app check x --format json \| jq` must always work. |
| Quiet by default | Errors show by default; `-v`, `-vv` and `-vvv` add warnings, info and debug. `<APP>_LOG_LEVEL` overrides them. `logging::run` does this. |
| Text for people, JSON for programs | Commands that report findings take `--format`, with text as the default. Flatten `args::Format`. |
| Preview before writing | A command that changes files has `--dry-run` (`args::DryRun`), which does the same work and lists each change with `Label::dry_run()`. Do not overwrite existing output unless the user passes a flag such as `--clobber`. |
| Offline is a promise | An app that uses the network has a global `-X, --offline` (`args::Offline`). Check it before every request, and report what was skipped. An app that never uses the network does not need the flag. |
| Flags, then environment | Give settings a flag with an `env` fallback named `<APP>_<SETTING>`. Never accept a secret as a plain flag value; read it from the environment. |
| Help teaches by example | Each command's doc comment starts with one sentence, then shows `$> app command` examples, with `verbatim_doc_comment`. Group options under the `ARGS`, `FLAGS` and `OPTIONS` headings and name every value. `clap` lists its own options and the shared `-v` and `-q` under `Options`; leave them there. |
| Bad values fail while parsing | Use `ValueEnum` or a `value_parser` that returns the domain type, so commands never see an unchecked string. |
| Exit codes have names | Return the result of `logging::run` from `main`; it exits with `exitcode::OK` or `exitcode::SOFTWARE`. Use the `exitcode` crate for any other code. `clap` exits with 2 for arguments it cannot parse. Findings that need attention are a failure. An option that hides failures must be explicit, such as `--no-fail`. |
| Errors say what and why | Add context as "action target", such as `Read note.json`. Report every problem in user JSON at once with `eserde`. It reads one value and ignores any text after it, so when that text should be an error, or when the JSON has no fixed fields, use `serde_json::from_str`. |
| `main` only composes | `main.rs` parses arguments and calls `logging::run`; `cli.rs` holds arguments; `commands/` does the work. Move logic that others could reuse into a library crate with no terminal or file access. |

## Start from acorn-sdk

`cargo add acorn-sdk --features args,logging,terminal` covers what every app needs at its edges. Turn on only the features you use.

| Feature | What it gives you |
| --- | --- |
| `args` | `styles(color)` for help in your app's color, and options to flatten into your arguments: `Verbosity`, `Completions`, `Format`, `DryRun` and `Offline` |
| `logging` | `logging::run(variable, level, program)`, which sets up error reports and the log, runs the program and returns its exit code. Color is left out of pipes and when `NO_COLOR` is set. |
| `terminal` | `Label`, `write_stdout`, `read_stdin`, and checks for piped input and output. Pass text from other sources through `escape_controls` before logging it, so it cannot control the terminal. |
| `assets` | The ACORN acorn and the ORNL and DOE logos |

Do not turn on `assets` unless the user asks for a logo. The crate's MIT license covers its code, not the use of the ORNL and DOE logos, so ask whether the app may show them, and never use one to suggest an endorsement. When the answer is yes, take the image from the crate instead of copying a file, and use its `alt` text.

## Reuse ACORN's crates

Before writing your own version, check these crates on docs.rs. Keep all `acorn-*` dependencies on one version, because they are released together.

- `acorn-core`: file types (`MimeType`), findings (`Diagnostic`), and `Untrusted` for text from models or other sources you do not control.
- `acorn-cmd`: `cmd!` and `CommandSpec`, which run programs without a shell. Never build a shell string.
- `acorn-schema`: research activity data, identifiers and validation.
- `acorn-diff`: text diffs and JSON Patch.

## Code rules

- No `unsafe`, no `?`, no early `return`, and no bare `.unwrap()` outside tests. Handle results with `match` or combinators, with `Err` arms last.
- Keep conditions, `match` scrutinees and non-block match arms on one line; name intermediate values instead of wrapping.
- Prefer a method over a free function that takes your own type first. Do not write functions that only forward their arguments.
- Document every public item with `///`. Put `#[serde(deny_unknown_fields)]` on types that hold user input.
- Within a file, order constants, type aliases, traits, enums, structs, `impl` blocks and functions, each alphabetically, without blank lines between them.
- Keep unit tests in `tests.rs` beside the command, and tests that run the built program in `tests/`.

## Quality gates

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The lint levels in the starter's `Cargo.toml` are part of the design. Fix a finding instead of lowering a level; if a lint is wrong for one item, put `#[expect(clippy::name, reason = "...")]` on that item.

Compiler lints do not catch `?`, early returns or wrapped conditions. With the Praxis skill and Node.js installed, check those too:

```shell
npx --yes --package=@ast-grep/cli@0.51.4 ast-grep scan --config <praxis-skill-folder>/sgconfig.yml src
```

Then check the program the way a user would:

- `--help` describes every command, and each command's own `--help` shows an example.
- `--format json` output parses while `-vv` is on.
- Bad input exits with a nonzero code and names the file and the problem.
- `--dry-run` leaves the files unchanged, and `--offline` makes no requests, for apps that have them.

Report which gates ran and their results. If one cannot pass, say which and why; do not weaken it.
