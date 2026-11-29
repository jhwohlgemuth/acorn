---
type: Plan
title: Browser and WebMCP metadata formatting parity
description: Ship in-memory Research Activity formatting quickly, then extend portable standards and reconcile the shared page with reviewed desktop format capabilities.
created: "2026-11-24"
updated: "2026-11-29"
difficulty: high
impact: high
package: [acorn-wasm, acorn-web, acorn-schema, acorn-lib, acorn-desktop]
tags: [feature, format, browser, webmcp, wasm, desktop, metadata]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Add a `/format` page and `acorn_format_metadata` WebMCP tool over one in-memory formatting operation. Deliver useful Research Activity Data (RAD) formatting first. Expand toward every deterministic, content-only behavior of `acorn format` while keeping native file context, enrichment, directory traversal, and writes behind the future desktop host boundary. The browser page remains usable without WebMCP; WebMCP never receives a local path or desktop write authority.

This is one format operation, not a second crosswalk or generic pretty printer. It parses a declared standard and input syntax, applies that standard's normalization rules, and returns formatted content in the same syntax. Conversion between standards belongs to Crosswalk; rendering PDF/PPTX/DOCX/BagIt belongs to Export.

# Current evidence — November 27, 2026

- At baseline `2369335b`, `crates/acorn-wasm/src/lib.rs` exported validation, crosswalk, diff, identifiers, FAIR, readability, and Big-O operations. FMT-01 now adds `formatMetadata(content, standard, format, fuzzy?)` for RAD JSON with strict default and 256 KiB input/output bounds. Its result contains `changed`, `content`, `format`, `standard`, and `vocabularyFuzzy`. `cargo test -p acorn-wasm` (33 tests and two doctests), `cargo fmt --all -- --check`, and the WASM target check passed on November 26. `crates/acorn-wasm/web/webmcp.js` enforces a 256 KiB serialized result limit.
- FMT-02 registers `acorn_format_metadata` as a tenth read-only WebMCP tool with a checked five-field result. `make test-webmcp` passed 49 Node and browser lifecycle tests; `make build-wasm` passed its package checks and 12 WASM tests. A real generated WASM binding and the WebMCP adapter returned formatted content from the valid RAD fixture in Node.
- FMT-03 adds `/format` as the tenth browser operation with an independent form, strict-default fuzzy choice, exact formatted-code result, content-only copy/download, and explicit freshness-checked workspace save. `cargo test -p acorn-web` and `make web-check` passed. Built Chromium smokes covered direct route, changed/unchanged/invalid results, keyboard input, mobile layout, and selected workspace save; the source lookup regression test covers stale selection. `make web-build` passed with one WASM payload.
- FMT-04 passed `make build-wasm`, `make web-test`, root and `/acorn/` `make web-test-pages`, and 57 full Chromium parity checks. The package check verifies one WASM payload and ten exports. Google Chrome 158.0.8127.88 with WebMCP testing enabled passed native ten-tool registration, discovery, format execution, schemas, bounds, timing, and cleanup on a loopback origin. The built Format page passed keyboard, direct-route reload, exact copy/download, and mobile checks. A WASM test exhaustiveness defect found by the broad gate was repaired; all 14 browser WASM tests passed. Current support is RAD JSON only.
- FMT-05 extends the same WASM/WebMCP/browser operation to RAD JSONC and YAML. The portable codec already decoded and encoded these syntaxes; JSONC comments are removed by its encoder and are disclosed in the interface. Valid/invalid/idempotent Rust tests, 49 adapter tests, strict browser checks, 14 real-WASM browser tests, root Pages checks, 57 Chromium parity checks, and native Chrome WebMCP calls passed. On an image-free RAD fixture, generated WASM and `acorn format` produced byte-identical JSONC and YAML output. A separate fixture in a folder with an image showed the native path-context media URL that in-memory formatting does not add. The release WASM measured 9,003,081 bytes with ten exports.
- FMT-05B adds RAD Markdown and ZON to the same bounded operation. On a generated fixture, both codecs preserved serialized RAD metadata and were idempotent. The native CLI and generated WASM produced byte-identical ZON; Markdown output differed only in front matter key order, and both outputs normalized to the same portable form. Focused Rust and 49 adapter tests, browser Rust tests, 14 browser WASM tests, `make web-check`, and 57 built-browser parity checks passed on November 27. The release browser build contained one 9,003,441-byte WASM payload and ten exports.
- FMT-06 adds CFF `.cff`, JSON, and YAML formatting. The portable `Cff` codec already provides the typed decode/encode path and native CFF formatting makes no vocabulary transformation without enrichment. A focused host test proved its native preview and shared CLI normalization content exactly match the portable codec in all three syntaxes; the CLI does not rewrite source layout when its typed before/after values match. Focused Rust, 49 adapter, real-WASM adapter, and browser Rust tests, `make web-check`, and 57 built-browser parity checks passed on November 27. The release browser build contained one 9,034,473-byte WASM payload and ten exports.
- FMT-06B adds DataCite JSON and YAML using the shared typed codec. The native preview and portable encoder produced identical content for both syntaxes, including the one-record wrapper shape. Focused Rust, 49 adapter, real-WASM adapter, browser Rust, `make web-check`, and 57 built-browser parity checks passed on November 27. The release browser build contained one 9,055,188-byte WASM payload and ten exports. Provider enrichment and file selection remain native-only.
- FMT-06C adds Invenio JSON and YAML using the shared typed codec. Its valid format fixture has an object-valued description type; the older single-record validation fixture's string-valued type is invalid for the current schema. Native preview and portable output matched for both syntaxes, including one-record array input normalized to a single record. Focused Rust, 49 adapter, real-WASM adapter, browser Rust, `make web-check`, and 57 built-browser parity checks passed on November 27. The release browser build contained one 9,103,598-byte WASM payload and ten exports. Provider enrichment and file selection remain native-only.
- FMT-07 adds Dublin Core JSON, JSON-LD, and YAML. The existing graph codec validates and normalizes all three; a focused host test showed native preview and CLI normalization content exactly match portable output on each representation. Valid/invalid/idempotent Rust cases, 49 adapter tests, real-WASM adapter calls, browser Rust tests, `make web-check`, and 57 built-browser parity checks passed on November 27. The release browser build contained one 9,104,795-byte WASM payload and ten exports.
- FMT-07B adds Dublin Core RDF/XML and Turtle through the same graph codec. Native preview and CLI normalization content matched portable output for both representations; malformed and idempotent Rust cases, 49 adapter tests, real-WASM adapter calls, browser Rust tests, `make web-check`, and 57 built-browser parity checks passed on November 27. The direct release build and package check verified one 9,104,992-byte WASM payload and ten exports. `make web-build` stopped at Stylelint errors in concurrently added, untracked `crates/acorn-web/assets/models/designs/laboratory-logos/los-alamos.css`; FMT did not edit that file.
- FMT-08 compared native ACRE JSON, JSONC, YAML, and RON formatting with the existing typed `ApplicationConfiguration` codec on the same valid configuration. All four native outputs differed bytewise from the codec while reparsing to the same configuration; both native formatting and codec output were parseable. Native JSONC retained comments that codec encoding removed; native RON removed comments while retaining omitted-field behavior. Malformed configuration was rejected and the native preview rejected input above its 32 MiB bound without changing the file. Both focused host tests passed on November 27. `ApplicationConfiguration` and its codec are implemented in `acorn-lib` under the `analysis` feature, while native JSON/JSONC and YAML formatting depends on host-only `dprint-plugin-json` and `pretty_yaml` through `agentic`. No current ACRE pair can be exposed through the existing portable WASM leaf with native output and configuration semantics intact; ACRE remains native-only. A future extraction would need a separately bounded schema/formatter design and new fixture parity before any selector entry.
- FMT-07C repaired Format workspace loading for `.jsonld`, `.rdf`, and `.ttl` and exact download extensions/MIME types for JSON-LD, RDF/XML, and Turtle. Focused browser Rust tests, WASM target check, strict browser Clippy, direct release build/package verification, and 57 built-browser parity checks passed on November 27. Chromium exercised the three RDF downloads and draft navigation. The release package contained one 9,105,191-byte WASM payload and ten exports. Both `make web-build` and `make web-check` were blocked by two Stylelint errors in the concurrently added, untracked laboratory logo stylesheet, outside FMT's write set.
- FMT-07D aligned browser workspace import and Rust restoration with Format's `.cff`, `.jsonld`, `.rdf`, and `.ttl` sources, selects CFF or Dublin Core alongside their unique syntaxes, and centralizes the Format Strict reset for code-link drafts, initial state, and Clear. Browser Rust tests, 49 JavaScript tests, strict browser Clippy, WASM target check, direct release build/package verification, and 58 Chromium parity checks passed on November 27. Chromium selected and formatted each of the four workspace file types and confirmed Clear restores Strict. The release package contained one 9,104,988-byte WASM payload and ten exports. `make web-build` remained blocked by two Stylelint errors in the unrelated untracked laboratory logo stylesheet.
- `acorn_schema::codec::DocumentCodec` decodes and encodes supplied text without host I/O (`crates/acorn-schema/src/codec.rs`, lines 30–36). RAD supports JSON, JSONC, Markdown, YAML, and ZON (`codec.rs`, lines 120–180), and `ResearchActivity::format_with_vocabulary_report` provides portable vocabulary normalization (`research_activity/mod.rs`, lines 1032–1046).
- The direct native format route currently supports ACRE, CFF, DataCite, Dublin Core, Invenio, and RAD (`crates/acorn-lib/src/io/mcp/tools/native/format.rs`, lines 55–69 and 340–363). Its `normalize_metadata_file` reads a path and calls the host `InputOutput` trait (`format.rs`, lines 681–700). Native RAD additionally scans neighboring image files (`crates/acorn-lib/src/io/adapter/mod.rs`, lines 581–600 and 809–846). CLI `format` defaults to strict vocabulary matching (`crates/acorn-cli/src/cli/arguments/mod.rs`, lines 254–264).
- The [desktop workspace plan](acorn-browser-workspace/index.md#abw-50--review-local-creation-and-mutation-workflows) assigns host-only `format` preview, confirmation, freshness checks, and bounded writes to ABW-50 after the companion boundary in ABW-45. `crates/acorn-desktop/` now exists as a development shell with native package evidence, but ABW-50 local format preview/apply acceptance remains open. ABW-47 owns export formats; its CFF/JSON/YAML output list is not a promise that the new formatter supports those standards.

These are inspected source and plan observations, not passing test results for the proposed format operation.

# Tiered delivery and contract

| Tier | Outcome | Earliest useful handoff |
|---|---|---|
| 0 — fast path | RAD JSON formatting, then the read-only WebMCP tool and `/format` page | FMT-01 → FMT-02 makes the agent tool usable; FMT-03 makes the browser page usable. Neither waits for desktop. |
| 1 — browser quality | One result contract, safe review/export, explicit limits and live smoke | FMT-04 accepts the initial browser operation without claiming CLI parity. |
| 2 — portable breadth | Additional RAD syntaxes, then CFF/DataCite/Invenio, Dublin Core, and ACRE where portable behavior is proven | FMT-05–08 expand the exact supported matrix without exposing all validation standards as format standards. |
| 3 — maximum parity | Compare portable results with CLI/native fixtures; integrate the same page with ABW-50 desktop preview/apply; accept cross-surface behavior | FMT-09–10 close evidenced gaps. Host-only behavior remains desktop-only. |

Initial public request: `{ content: string, standard: "research-activity-data", format: "json", fuzzy?: "off" | "relaxed" | "strict" }`. Default `fuzzy` to `strict`, matching `acorn format`. Initial success: `{ content: string, changed: boolean, format: "json", standard: "research-activity-data", warnings: [] }`. A later version may add bounded normalization reports as `warnings`; changing the shape requires synchronized Rust, JavaScript, TypeScript, browser, and test edits. `changed` compares original supplied bytes with returned bytes. Parse or unsupported-combination failures must be structured and must leave supplied text intact. No write occurs on invocation.

The WebMCP result is the replacement content once, not `{original, content, diff}`. Keep the existing 256 KiB envelope bound and choose a conservative input bound plus post-format output check; formatting can expand text and JSON escaping can expand the envelope. The browser may calculate a separate unified diff for display, but the user can always inspect/copy/download the exact returned text. Browser save-to-workspace requires a separately clicked action and source-freshness check. Native disk apply belongs only to ABW-50. Cancellation is checked before and after synchronous WASM work; it cannot interrupt a running synchronous formatter without a separate worker/cancellable-core change.

## Intended support matrix

| Standard | Tier-0 syntax | Candidate portable syntaxes | Native-only difference to record |
|---|---|---|---|
| RAD | JSON | JSONC, Markdown, YAML, ZON after fixture parity | Neighboring-image context; optional provider enrichment; path/directory input. |
| CFF | — | CFF/YAML and JSON accepted | Provider enrichment and local-file naming. |
| DataCite | — | JSON and YAML only after codec/CLI fixture comparison | Provider enrichment and local-file selection. |
| Invenio | — | JSON and YAML only after wrapper-shape fixture comparison | Provider enrichment and local-file selection. |
| Dublin Core | — | Only representations proven by its portable codec and native format route | Host parser/serializer differences and RDF representation support must be measured, not assumed. |
| ACRE | — | None in the current portable boundary | Native JSON/JSONC/YAML/RON formatting uses the host configuration type and formatter dependencies; JSONC comments and RON omissions require their native paths. Native preview accepts up to 32 MiB, versus 256 KiB for browser formatting. |

Unsupported pairs remain absent from selector choices and are rejected by the binding. `dcat`, `document`, `huwise`, `kitfile`, `modelkit`, `raid`, and `text` are validation/export standards, not currently direct native format-route promises. Adding one requires its own source-backed matrix row and bounded phase. Do not claim byte identity with the CLI where the CLI uses file context, dprint/pretty_yaml, or a different serializer until a fixture comparison passes.

# Dependencies and ownership

- FMT-01–04 use existing portable and browser boundaries and do not wait for ABW-11/45/50, hosted deployment, external WebMCP evaluators, or a native OS. Coordinate the exact `acorn-web`/`acorn-wasm` write sets with active ABW, BWP, USW, frontend-quality, and WME owners. No workspace-wide formatting while these edits overlap.
- [WebMCP interoperability](../testing/webmcp-evaluations.md) owns independent evaluation tooling and model-selection evidence. This plan owns new tool contract tests, native adapter smoke, and page acceptance. After FMT-02, WME's checked-in evaluation matrix should add the tenth tool in its next eligible phase; it does not gate initial delivery.
- FMT-05–08 may edit shared schema, codec, or native formatting leaves only after confirming current owners and freezing fixture parity. Their sequence is deliberate: land portable normalization semantics before extending the public selector. Do not add `acorn-lib` or `acorn-host` to `acorn-wasm` or grant WebMCP Tauri IPC.
- ABW-45 and ABW-50 own the desktop companion and reviewed local format capability. FMT-09 consumes their accepted contract; it may adapt the shared page to expose desktop-only actions, but it does not implement native path routing or write commands. If ABW-50 has not landed, FMT-09 remains planned while the browser tiers can still complete.
- The separate browser-to-React handoff in ABW-69 must carry the `/format` route, request/result schema, and browser-versus-desktop effect boundary if FMT-03 has landed. It does not gate the current Dioxus page.

# Acceptance criteria

1. After FMT-02, a supported WebMCP context registers one additional read-only `acorn_format_metadata` tool; unsupported contexts leave the manual app available. Strict schema, UTF-8 byte bounds, output envelope, busy, cancellation, disposal, invalid syntax, unsupported pair, and no-side-effect tests pass.
2. After FMT-03, `/format` runs the same in-memory WASM function as WebMCP. Load/paste/example, settings, unchanged result, parse error, copy/download, and explicit workspace-save behavior are visible and keyboard operable. Navigation retains independent drafts and preserves user content after failure.
3. The initial claim is RAD JSON with strict-default normalization. For each later pair, record a valid fixture, invalid fixture, idempotence check, exact output syntax, and CLI/native comparison with any documented contextual difference. Never broaden a selector from the validation matrix alone.
4. Browser WebMCP cannot select a local path, read a repository or neighbor file, invoke a desktop command, enrich through providers, or apply writes. Desktop local format is available only after ABW-50's explicit source/destination and confirmation contract passes; a desktop without that capability keeps the in-memory operation.
5. Focused Rust, Node adapter, real-WASM, and built-browser checks pass on a stable tree. Root and prefixed static-host routes, output-size edges, and at least one supported real-Chrome WebMCP invocation have recorded evidence. Record measured bundle and latency changes before claiming maximum portable parity.

# Execution phases

## FMT-09 — Reconcile the shared page with desktop local format

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ABW-45 and ABW-50 accepted; browser Format page available; exclusive browser/desktop UI owner
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/results.rs`, `crates/acorn-web/src/presentation.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/local.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-web/README.md`
- Primary integration lock: shared browser/desktop format presentation
- Outcome: Show in-memory preview in both deliveries and, only in desktop, the ABW-50 selected-file preview/apply affordance with visible source, destination, freshness, confirmation, conflicts and provider prerequisites. Use the already accepted typed host API; do not add a Tauri command here. Keep browser download/workspace save separate from native disk apply.
- Focused validation: browser unsupported-state regression; desktop fixture preview/apply/cancel/stale-source denial; WebMCP attempt to invoke native effects denied; same portable result in browser and desktop.
- Handoff: Record desktop-only rows, accepted native artifacts, and remaining format gaps.

## FMT-10 — Accept the maximum evidenced format matrix

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: Accepted RAD JSONC/YAML/Markdown/ZON, CFF, DataCite, Invenio, and Dublin Core syntax matrix plus ACRE native-only decision; FMT-09 resolved; stable shared frontend and native acceptance environment
- Exact write set: `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `crates/acorn-wasm/examples/webmcp/README.md`, `crates/acorn-cli/assets/skills/acorn/SKILL.md`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `.wiki/features/browser-format-parity.md`, `.wiki/features/acorn-browser-workspace/index.md`
- Primary integration lock: cross-surface format parity acceptance
- Outcome: Publish a versioned matrix of accepted standard/syntax/policy pairs and explicit browser-versus-native differences. Measure format latency and WASM size; review user-facing names and limits. Close only gaps that fit this write set; any new product defect opens a bounded repair phase.
- Focused validation: fixed fixture corpus across CLI/native MCP, WASM, WebMCP and browser page; supported Chrome tool invocation; desktop format preview/apply on an available native host; root/prefixed browser builds, output boundary, keyboard and narrow-screen checks. Run final broad gates through one integration owner.
- Handoff: Move durable matrix/limits to product docs and tests, retire this plan, and remove its wiki index/network/lane entries.
