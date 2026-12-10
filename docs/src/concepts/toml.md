# TOML support

ACORN reads and writes [TOML](https://toml.io/en/v1.0.0) wherever it owns the document format: ACRE configuration, research activity data (RAD), logbooks, and the front matter of prompts, logbook entries, and Markdown RADs. TOML is an alternative to YAML, not a replacement. External standards that ACORN does not own keep their native formats: CFF, Kitfile, Goose, llama-swap, CKAN, OpenAPI, and GitLab policy files stay YAML or JSON.

Every TOML document is converted to the JSON data model before the selected schema reads it, so TOML input produces the same validation rules and diagnostics as JSON, YAML, and ZON.

## Where TOML is accepted

| Document | TOML form |
| --- | --- |
| ACRE configuration | `.acorn.toml`, discovered after `.acorn.json`, `.acorn.jsonc`, `.acorn.yaml`, `.acorn.yml`, and `.acorn.ron`. Any explicit `--config` path ending in `.toml` also works. |
| Research activity data | Standalone `.toml` files, and Markdown RADs with `+++` TOML front matter. |
| Logbooks and logbook entries | Standalone `.toml` files, and Markdown with `+++` TOML front matter. |
| Prompts | `+++` TOML front matter in `.prompt` templates. |
| Prompt data | `.toml` files given to `acorn infer run`. Piped standard input is tried as JSON, then ZON, then TOML, then YAML. |
| Crosswalk contacts | `--crosswalk-contact contact.toml`. |
| Piped `acorn check` input | `--format toml`, for example `cat activity.toml \| acorn check --format toml --standard rads`. |

```toml
title = "Example activity"

[meta]
identifier = "example-activity"
keywords = ["research", "metadata"]
```

Directory and Git-change discovery in `acorn check` and `acorn export` does not select `.toml` files, because names such as `Cargo.toml` and `pyproject.toml` are not research records. Pass a TOML RAD path directly: `acorn check path/to/activity.toml`.

## Front matter

TOML front matter sits between lines that contain only `+++`. YAML front matter keeps `---`. The delimiter selects the format; ACORN never guesses the format from the content.

```markdown
+++
schema = "acorn/research-activity"
title = "Example activity"
+++
# Example activity
```

Front matter is recognized only at the start of a document. An optional byte order mark and blank lines may come first, and the closing delimiter must be on its own line. A `---` or `+++` pair later in the body is ordinary Markdown.

`acorn format` keeps the delimiter it found: a Markdown RAD with `+++` front matter is rewritten with `+++` front matter. The browser Format tool and repository formatting do the same.

## Writing TOML

ACORN writes TOML for RAD files (`ResearchActivity::write` to a `.toml` path, and `acorn format` on a `.toml` RAD), logbooks, Markdown RADs with TOML front matter, and ACRE configuration. TOML has no null and is stricter than JSON, so writing follows these rules:

- **Null object keys are dropped**, at any depth. A typed optional field reads back as absent, so nothing is lost there. A null inside a free-form value, such as a prompt's `config` object, does not survive a round trip.
- **A null inside an array is rejected** with a diagnostic, because there is no key to drop.
- **Date-times become strings** when TOML is read, in TOML's own notation (RFC 3339 for offset date-times). They are written back as strings.
- **The top level must be a table.** A bare list, such as a JSON array of records, cannot be written as TOML.
- **Integers are limited to the signed 64-bit range**, and NaN and infinite floats are rejected.
- **Comments and layout are not kept.** Formatting a TOML RAD rewrites it in canonical form, with plain values before tables.

### ACRE nulls that carry meaning

Some ACRE nulls change behavior. `daemon.bind.grpc` and `daemon.bind.rpc` default to `127.0.0.1:50051` and `127.0.0.1:8001`, and an explicit null disables that listener. Dropping the null would turn the listener back on, so ACORN refuses to write such a configuration as TOML and names the affected settings. Keep a configuration with a disabled listener in JSON, JSONC, YAML, or RON.

`acorn format` validates `.acorn.toml` but leaves its text unchanged, so the file's comments are kept.

## Limits

TOML input is limited to 1 MiB before parsing, and nesting deeper than the parser's limit is rejected. The `toml` crate's `unbounded` feature and `toml_parser`'s `unsafe` feature stay disabled, and `deny.toml` enforces it.

## Fuzzing

`fuzz/fuzz_targets/toml_value.rs` checks that decoding never panics and that every decoded value encodes and decodes back unchanged. Its corpus in `fuzz/corpus/toml_value/` starts from the ACRE and RAD TOML fixtures and the ACRE TOML test strings. Run it with `make fuzz FUZZ_TARGET=toml_value`; `make fuzz-smoke` includes it. libFuzzer is unreliable on Windows MSVC, so use Linux or macOS.

On 2026-12-09 a 300-second run (`cargo +nightly fuzz run toml_value -- -max_total_time=300`) in a Linux x86_64 container with rustc 1.102.0-nightly and cargo-fuzz 0.13.2 completed 826,921 executions without a crash. The corpus was then minimized with `cargo fuzz cmin`.
