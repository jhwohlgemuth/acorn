---
type: Plan
title: Accept TOML for ACRE configurations, RADs, and prompt front matter
description: Read and write TOML wherever ACORN-owned documents accept YAML today, keeping YAML supported and routing TOML through the existing JSON-value validation path.
created: "2026-12-08"
updated: "2026-12-08"
difficulty: medium
impact: medium
package: [acorn-core, acorn-schema, acorn-lib, acorn-cli]
tags: [feature, toml, yaml, acre, rads, front-matter, prompt, codec]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Let authors write ACRE configuration files, RAD documents, and the front matter of prompts, logbook entries, and Markdown RADs in TOML, as an alternative to YAML. TOML is added alongside YAML, not instead of it. YAML stays the canonical format for external standards ACORN does not own: CFF, Kitfile, Goose, and llama-swap files.

# Current evidence

Reviewed 2026-12-08 against `0ab83a17` with a clean worktree. CodeGraph was consulted before focused source inspection. Updated the same day after the TOML bridge, the anchored front matter fix, and the dependency guards landed (uncommitted on `0ab83a17`).

- **TOML bridge (implemented).** `acorn_core::util::{decode_toml_value, encode_toml_value, MAX_TOML_BYTES}` (`crates/acorn-core/src/util/alloc/toml/mod.rs`) is the only TOML entry point. Decoding rejects input above 1 MiB (`MAX_TOML_BYTES`, about fifty times the largest RAD fixture of 20,422 bytes) before parsing, converts date-times to strings in TOML's own notation (RFC 3339 for offset date-times), and rejects NaN and infinite floats. Encoding drops null object keys at any depth and rejects nulls inside arrays, a root that is not an object, and integers above `i64::MAX`. Plain values are written before tables. `toml` 1.1.2 is a workspace dependency with `default-features = false` and `display`, `parse`, and `serde`; it builds with `acorn-core`'s `alloc` and `core` features on `wasm32-unknown-unknown`. No codec, config reader, or front matter consumer calls the bridge yet.
- **Anchored `---` front matter (implemented).** `frontmatter_and_body` (`crates/acorn-core/src/util/alloc/mod.rs`) recognizes front matter only when `---` is the first line, after an optional byte order mark and blank lines, with the closing `---` on its own line. Text before the opening delimiter, a mid-line `---`, and later `--- … ---` pairs in the body no longer produce front matter. `test_frontmatter_and_body_requires_anchored_delimiters` pins this; the existing `test_frontmatter_and_body` (`crates/acorn-lib/src/util/tests/mod.rs:171`) and the prompt, agent, document, Markdown, and logbook tests still pass (204 in `acorn-schema`; 181 in `acorn-lib` with `--features analysis`), so no fixture relied on the unanchored behavior. An earlier run reported as covering `acorn-lib` ran without `analysis` and therefore exercised only `acorn-schema`.
- **YAML use is spread out, but each target goes through a few central functions.** About 57 source files reference `serde_norway`; most are tests or external-standard files that are out of scope. The in-scope entry points are:
  - **ACRE:** `parse`, `parse_yaml`, `read`, `write`, `render`, `decode`, and `encode` in `crates/acorn-lib/src/io/config/application.rs:848-923,1000-1003,1165-1285`. Discovery uses `DEFAULT_CONFIG_FILENAMES` (`crates/acorn-lib/src/util/constants/app.rs:56`), which currently lists `.acorn.json`, `.jsonc`, `.yaml`, `.yml`, and `.ron`. The daemon reads index `[1]` from that list (`crates/acorn-cli/src/commands/daemon/mod.rs:69`), so new entries must be appended at the end.
  - **Precedent for a non-JSON ACRE format:** `parse_ron` (`application.rs:892`) parses RON into a neutral value, converts it to a JSON string, and deserializes that with `eserde`. This keeps the ACRE validation and error paths unchanged. TOML should follow the same pattern.
  - **Structured RAD codecs:** `DocumentCodec` branches plus `decode_single`, `decode_structured`, `decode_value`, `encode_structured`, and `encode_value` in `crates/acorn-schema/src/codec.rs:53-290`. ZON was added the same way (`codec.rs:189,272,279,288`), which is the precedent for adding a format branch.
  - **RAD detection:** `MimeType::infer_from` with `is_research_activity_markdown` and `is_research_activity_yaml` (`alloc/mod.rs:974-982,1695`), and the RAD content check at `crates/acorn-schema/src/standard/rads/mod.rs:976`.
  - **Front matter:** `frontmatter_and_body` (`alloc/mod.rs:1682`) recognizes only `---` delimiters, with an unanchored regex. `MarkdownSupport::from_front_matter` and `to_front_matter` (`alloc/mod.rs:75-104`) already convert through `serde_json::Value`. Consumers:
    - prompts: `crates/acorn-lib/src/agent/prompt.rs:66-71` and `crates/acorn-schema/src/agent/mod.rs:825,1281-1285`;
    - logbooks: `crates/acorn-schema/src/standard/rads/logbook.rs:423,609,737`;
    - Markdown RADs: `crates/acorn-schema/src/standard/rads/markdown.rs:348-388,426-457`;
    - the document index: `crates/acorn-lib/src/io/document/index.rs:456-463`.
  - **CLI and adapter surfaces that dispatch on `MimeType::Yaml`:** `crates/acorn-cli/src/cli/parse.rs:103`, `crates/acorn-cli/src/commands/infer/prompt.rs:221-227`, `crates/acorn-cli/src/commands/export/mod.rs:206`, and `crates/acorn-lib/src/io/adapter/mod.rs:55-108,613,706`.
- **ACRE TOML configuration (implemented).** `.acorn.toml` is the sixth entry in `DEFAULT_CONFIG_FILENAMES` (`crates/acorn-lib/src/util/constants/app.rs`), so the daemon's index `[1]` is unchanged. `ApplicationConfiguration::parse_toml` and `to_toml` (`crates/acorn-lib/src/io/config/application.rs`) go through `decode_toml_value`, `encode_toml_value`, and `eserde`; `read`, `write`, `render`, `decode`, and `encode` dispatch `MimeType::Toml`. `parse()` tries TOML after YAML for content that is not JSON, including content that starts with a `[table]` header, and reports both errors when both fail. Tests are in `crates/acorn-lib/src/io/config/tests/toml.rs`.
- **Some ACRE nulls carry meaning (found while adding ACRE TOML).** `daemon.bind.grpc` and `daemon.bind.rpc` default to `127.0.0.1:50051` and `127.0.0.1:8001`; an explicit null disables the listener. Dropping that null would re-enable the listener on read. `to_toml` therefore re-reads its output, compares it with `ValueExt::changed_paths` (`acorn_core::util`), and refuses to write when anything would change, naming the affected settings (for example `daemon.bind.grpc`). `tests/fixtures/config/with_folders.toml` is the standalone TOML twin of the folder fixtures. Other nulls are still dropped. TOM-09 must document this.
- **TOML front matter (implemented).** `front_matter_parts` (`crates/acorn-core/src/util/alloc/mod.rs`) returns the format as `MimeType::Toml` or `MimeType::Yaml`, decoded and encoded through `MimeType::decode_frontmatter` and `encode_frontmatter`; it recognizes `+++` TOML front matter with the same anchoring as `---`; `frontmatter_and_body` is unchanged and still YAML-only. `MarkdownSupport::from_front_matter_as` and `to_front_matter_as` take a `&MimeType`; the YAML-only methods delegate to them. `MimeType::infer_from` recognizes Markdown RADs with TOML front matter. No prompt, logbook, or Markdown RAD consumer uses TOML front matter yet.
- **Test environment notes.** `acorn-lib` unit tests need `--features analysis` when run with `-p acorn-lib`; its default features are only `std`. `io::config::tests::test_acre_power_automate_intake_defaults_and_validation` fails on the untouched baseline under `-p acorn-lib --features analysis` (checked by stashing these changes); it is unrelated to TOML.
- **Where TOML and the current data model don't fit (the bridge tests confirm the null, date-time, root, and integer cases):**
  - TOML has no null. Typed `Option` fields lose nothing when a `None` key is dropped, because a missing key deserializes back to `None`. Nulls inside free-form `serde_json::Value` fields, such as `FrontMatter.config` (`crates/acorn-schema/src/agent/mod.rs:453`), cannot be represented. Neither can the null-to-empty-list case handled by `normalize_empty_lists` (`markdown.rs:360-363`).
  - The bridge turns TOML date-times into strings; deserializing them straight into `serde_json::Value` would produce a private wrapper object.
  - A TOML document must be a table at the top level, so the `OneOrMany` list form in `decode_single` (`codec.rs:243`) has no direct TOML equivalent.
  - TOML integers are limited to `i64`.
- **ACRE comment preservation is JSONC-only.** JSONC keeps its CST (`application.rs:909-920`). Preserving comments in TOML files would need `toml_edit` and is out of scope.
- **Dependency security, 2026-12-08.**
  - **Advisories:** `cargo audit` with the RustSec database updated that day (1,629 advisories) reports no vulnerability, unmaintained, unsound, or yanked entries for `toml`, `toml_parser`, `toml_datetime`, `toml_writer`, `toml_edit`, or `serde_spanned`, before and after adding the direct dependency. The workspace has 58 unrelated vulnerability entries, tracked by AUD.
  - **License and origin:** all are `MIT OR Apache-2.0`, which `deny.toml` allows, and come from crates.io, built from `github.com/toml-rs/toml`.
  - **Unsafe code:** `toml`, `toml_datetime`, `toml_writer`, and `serde_spanned` use `#![forbid(unsafe_code)]`. `toml_parser` allows unsafe code only with its `unsafe` feature.
  - **Nesting:** the deserializer stops at a nesting depth of 80 (`toml` `src/de/parser/mod.rs:71`), which also bounds the bridge's recursive conversion. A 200-deep array is rejected in tests.
  - **Feature guard:** `deny.toml` `[[bans.features]]` denies `unbounded` on `toml` and `unsafe` on `toml_parser`. `cargo deny check bans` passes, and fails with `feature-banned` when `unbounded` is enabled on purpose (checked, then reverted).
  - **Fuzzing:** `fuzz/fuzz_targets/toml_value.rs` checks that decoding never panics and that decoded values encode and decode back unchanged. It compiles (`cargo check --bin toml_value` in `fuzz/`) but has not been run; see TOM-10. The separate `fuzz/Cargo.lock` resolved `toml` 1.1.8, newer than the workspace's 1.1.2.
- **`acorn-core` builds without `std`.** The crate is `no_std` unless the `std` feature is on (`crates/acorn-core/src/lib.rs:2`). `make check-wasm`, which checks `acorn-core` with only `core` and only `alloc`, passes with the TOML bridge.

# Owner decisions

Recorded 2026-12-08.

1. **Front matter delimiter: `+++`.** TOML front matter sits between `+++` lines, the convention used by Hugo and Zola. The delimiter decides the format; content is never sniffed. `---` stays YAML.
2. **Lossy TOML writes: drop null keys.** The encoder drops object keys whose value is null, at any depth. A null inside an array has no key to drop, so it is rejected with a diagnostic. Typed `Option` fields lose nothing, because a missing key reads back as `None`. Nulls in free-form `serde_json::Value` fields do not survive a round trip, and the docs must say so.
3. **RAD scope: reading only.** TOM-05 and TOM-06 read TOML RADs. Writing TOML RADs and Markdown RADs with TOML front matter (TOM-07) is deferred until the owner approves it separately. ACRE TOML writing is not affected.

# Boundaries

- YAML input and output stay byte-identical. Every existing YAML test passes unchanged.
- No TOML for external standards: CFF, Kitfile, OCP, Goose, llama-swap, CKAN, OpenAPI, and GitLab policy keep their native formats.
- TOML input reaches typed values only through the JSON-value bridge, so `eserde` diagnostics and `#[validate]` rules behave the same for every format.
- No comment preservation when writing TOML, and no `toml_edit` dependency.
- The `toml_parser` `unsafe` feature and the `toml` `unbounded` feature stay off, and `deny.toml` enforces it.
- Untrusted TOML is size-capped before parsing.
- `---` front matter stays YAML. Its only parsing change is the implemented anchoring fix.
- Untrusted model output stays behind the inference trust boundary. Front matter parsing does not change how rendered prompts are trusted.

# Dependencies and coordination

- TOM-05 and TOM-06 (and TOM-07 if approved) edit schema codec and RAD roots. Claim the Schema roots lock.
- TOM-08 edits the CLI parse root and the browser format pickers. TOM-09 regenerates help. Serialize with CLI and documentation owners.

# Validation

- Each target has a TOML fixture that decodes to the same typed value as its YAML twin.
- TOML date-times become strings. The encoder drops null keys and rejects nulls inside arrays with a clear diagnostic. Nothing invalid is accepted silently.
- `make check-wasm` passes after every phase that changes `acorn-core` or `acorn-schema`.
- Clippy for the changed crates reports no new warnings, and the code is `cargo fmt` clean.
- `cargo deny check bans` fails if either banned feature is enabled, and `cargo audit` reports no advisory for the TOML crates.

# Acceptance criteria

1. `.acorn.toml` is discovered, parsed, validated, and written with the same diagnostics as the other ACRE formats.
2. Prompts and logbook entries accept TOML front matter between `+++` lines. `---` front matter is recognized only at the start of the document, and the closing `---` must be on its own line.
3. TOML RAD files and Markdown RADs with TOML front matter are detected and decoded, and `acorn check` validates them.
4. TOML RAD writing is not part of this plan's completion. TOM-07 stays deferred until the owner approves it, then follows decision 2.
5. The README, user documentation, and `CommandLineHelp.md` describe TOML support and its null and date-time behavior.

# Execution phases

## TOM-04 — Prompt and logbook front matter consumers

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-lib/src/agent/prompt.rs`, `crates/acorn-schema/src/agent/mod.rs`, `crates/acorn-schema/src/standard/rads/logbook.rs`, `crates/acorn-lib/src/agent/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`
- Primary integration lock: Library roots
- Outcome:
  - Rendered prompts, prompt templates, and logbook entries accept TOML front matter through `front_matter_parts` and `from_front_matter_as`.
  - Error messages no longer say "YAML" when the format is unknown or not YAML.
  - A TOML prompt and its YAML twin produce equal `FrontMatter` values, including `config` without nulls.
- Focused validation: `cargo nextest run -p acorn-lib --features analysis agent`; `cargo nextest run -p acorn-schema logbook agent`
- Handoff: Record any prompt template whose `config` relies on null, since dropping null keys loses it; document it in TOM-09.

## TOM-05 — Decode structured TOML RADs

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/src/codec.rs`, `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-core/src/util/alloc/mod.rs` (`infer_from` and RAD detection only), `crates/acorn-schema/src/standard/rads/tests/mod.rs` (module declaration only), `crates/acorn-schema/src/standard/rads/tests/toml.rs` (new)
- Primary integration lock: Schema roots
- Outcome:
  - Add TOML decode branches to `decode_structured`, `decode_single`, `decode_value`, and the RAD codec. A single document is a root table.
  - Content inference recognizes a TOML RAD.
  - A TOML RAD fixture and its YAML twin decode to equal `ResearchActivity` values and validate the same way.
- Focused validation: `cargo nextest run -p acorn-schema toml codec`; `make check-wasm`
- Handoff: TOM-06 is independent. TOM-08 becomes eligible.

## TOM-06 — Markdown RAD and document index TOML front matter

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/src/standard/rads/markdown.rs`, `crates/acorn-lib/src/io/document/index.rs`, `crates/acorn-schema/src/standard/rads/tests/toml.rs`, `crates/acorn-lib/src/io/document/tests/mod.rs`
- Primary integration lock: Schema roots
- Outcome:
  - `recognizes` and `parse_frontmatter` accept TOML front matter.
  - `normalize_empty_lists` handles keys that are missing rather than null.
  - Semantic indexing reads TOML front matter and standalone `.toml` documents.
- Focused validation: `cargo nextest run -p acorn-schema toml markdown`; `cargo nextest run -p acorn-lib --features analysis document`
- Handoff: Record which Markdown RAD fixtures rely on null-to-empty-list handling. TOM-07 stays deferred.

## TOM-07 — Encode TOML RADs and front matter

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: TOM-05, TOM-06; owner approval of RAD writing, deferred by decision 3
- Exact write set: `crates/acorn-schema/src/codec.rs`, `crates/acorn-schema/src/standard/rads/markdown.rs`, `crates/acorn-schema/src/standard/rads/tests/toml.rs`
- Primary integration lock: Schema roots
- Outcome:
  - Add TOML branches to `encode_structured`, `encode_value`, and the RAD codec, using `encode_toml_value` (null keys dropped).
  - Markdown RADs can be written with TOML front matter.
  - Decoding what was encoded gives back the typed value for every fixture that has no nulls.
- Focused validation: `cargo nextest run -p acorn-schema toml codec markdown`
- Handoff: List any fixture that failed to round-trip because of nulls. TOM-07 doesn't gate TOM-08 or TOM-09.

## TOM-08 — CLI, adapter, and browser format surfaces

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TOM-05
- Exact write set: `crates/acorn-cli/src/cli/parse.rs`, `crates/acorn-cli/src/commands/infer/prompt.rs`, `crates/acorn-cli/src/commands/export/mod.rs`, `crates/acorn-lib/src/io/adapter/mod.rs`, `crates/acorn-cli/src/commands/format/tests/mod.rs`, `crates/acorn-cli/src/commands/export/tests/mod.rs`, `crates/acorn-cli/src/commands/check/mod.rs`, `crates/acorn-cli/src/commands/format/acre.rs`, `crates/acorn-lib/src/analyzer/host/service/mod.rs`
- Primary integration lock: CLI contract
- Outcome:
  - CLI input parsing, prompt data loading, export contact files, and the format/adapter paths accept TOML wherever they accept YAML for in-scope documents.
  - `acorn check`, `acorn format`, and the analyzer service recognize `.acorn.toml` as an ACRE file; each hard-codes the ACRE filename list today (`check/mod.rs:155,161`, `format/acre.rs:13`, `analyzer/host/service/mod.rs:256`).
  - External-standard paths stay unchanged.
- Focused validation: `cargo nextest run -p acorn-cli format export infer`; `cargo nextest run -p acorn-lib --features analysis adapter`
- Handoff: Check whether the browser format pickers in `crates/acorn-web/` need TOML entries. If they do, that is a separate phase.

## TOM-09 — Documentation and workspace gates

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: TOM-04, TOM-06, TOM-08
- Exact write set: `README.md`, `ARCHITECTURE.md`, `CommandLineHelp.md`, `docs/src/` (format and configuration pages)
- Primary integration lock: Documentation generation
- Outcome:
  - User documentation covers TOML for ACRE (including that configurations with meaningful nulls such as a disabled daemon listener cannot be written as TOML), RAD reading, and front matter. It includes the `+++` delimiter, the anchored `---` rule, and that null keys are dropped and date-times become strings when writing TOML.
  - `ARCHITECTURE.md` records the JSON-value bridge.
  - `make help-cli` is regenerated.
- Focused validation: `make lint`; `make test`; `make check-wasm`
- Handoff: If TOM-07 is still deferred or TOM-10 has not run, keep only those phases and change the plan status to reflect it. Otherwise retire the plan and move durable details to the docs.

## TOM-10 — Run the TOML fuzz target

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: a host with nightly Rust and `cargo-fuzz` installed. Linux or macOS is preferred because libFuzzer support on Windows MSVC is unreliable.
- Exact write set: `fuzz/corpus/toml_value/` (seed corpus, new), plus a fix to `crates/acorn-core/src/util/alloc/toml/mod.rs` only if a crash reproduces
- Primary integration lock: TOML bridge
- Outcome: `cargo +nightly fuzz run toml_value -- -max_total_time=300` from `fuzz/` completes without a crash, seeded with the TOML configurations in `crates/acorn-lib/src/io/config/tests/toml.rs` and the TOM-05 fixtures when they exist. Any crash becomes a regression test in `crates/acorn-core/src/util/alloc/toml/tests.rs`.
- Focused validation: the fuzz run above; `cargo nextest run -p acorn-core toml`
- Handoff: Record the host, toolchain, run time, and executions. Remove this phase once the run is clean.
