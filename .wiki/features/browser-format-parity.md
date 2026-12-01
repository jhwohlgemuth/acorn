---
type: Plan
title: Browser and WebMCP metadata formatting parity
description: Ship in-memory Research Activity formatting quickly, then extend portable standards and reconcile the shared page with reviewed desktop format capabilities.
created: "2026-11-24"
updated: "2026-12-01"
difficulty: high
impact: high
package: [acorn-wasm, acorn-web, acorn-schema, acorn-lib, acorn-desktop]
tags: [feature, format, browser, webmcp, wasm, desktop, metadata]
status: planned
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-web/src/results/mod.rs`, `crates/acorn-web/src/host/local/configuration.rs`, `crates/acorn-web/src/host/local/enrichment.rs`, `crates/acorn-wasm/src/lib.rs`, `browser/desktop README files`; overlapping history through `b8579271` and the existing uncommitted tree. The portable Format matrix and native configuration/enrichment review cards exist. FormatResult still exposes the portable result/save path; the separate Desktop cards do not by themselves satisfy FMT-09 shared-page reconciliation. FMT-09 can consume implemented host contracts now; FMT-10 retains measured cross-surface/native acceptance. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Add a `/format` page and `acorn_format_metadata` WebMCP tool over one in-memory formatting operation. Deliver useful Research Activity Data (RAD) formatting first. Expand toward every deterministic, content-only behavior of `acorn format` while keeping native file context, enrichment, directory traversal, and writes behind the future desktop host boundary. The browser page remains usable without WebMCP; WebMCP never receives a local path or desktop write authority.

This is one format operation, not a second crosswalk or generic pretty printer. It parses a declared standard and input syntax, applies that standard's normalization rules, and returns formatted content in the same syntax. Conversion between standards belongs to Crosswalk; rendering PDF/PPTX/DOCX/BagIt belongs to Export.

# Current evidence

The shared Format operation covers RAD JSON/JSONC/YAML/Markdown/ZON, CFF, DataCite, Invenio and supported Dublin Core syntaxes through the same bounded WASM/WebMCP contract. The code, browser route tests and [workspace guide](../../crates/acorn-web/README.md) preserve the supported matrix and exact output/copy/download behavior. ACRE remains native-only: host formatter semantics, comments and configuration types differ from portable codecs.

Native configuration and enrichment review are implemented in `src/host/local/`; the shared `/format` result still lacks their integrated affordance. FMT-09 owns that presentation reconciliation, consuming existing host operations. FMT-10 retains fixture parity, measured size/latency and actual native/browser acceptance. Earlier transient stylesheet/parallel-edit build failures are not current blockers. Broad Rust checks are recorded in the root review; they do not substitute for the final UI matrix.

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
- ABW-45 and ABW-50 own the desktop companion and reviewed local format capability. FMT-09 consumes their implemented contract and adapts the shared page; it does not implement native path routing or write commands. Final native acceptance remains FMT-10 and ABW's final matrix.
- Keep the Dioxus `/format` page and browser-versus-desktop effect boundary. MTH may change theme presentation assets while preserving the route, request/result schema and component behavior.

# Acceptance criteria

1. After FMT-02, a supported WebMCP context registers one additional read-only `acorn_format_metadata` tool; unsupported contexts leave the manual app available. Strict schema, UTF-8 byte bounds, output envelope, busy, cancellation, disposal, invalid syntax, unsupported pair, and no-side-effect tests pass.
2. After FMT-03, `/format` runs the same in-memory WASM function as WebMCP. Load/paste/example, settings, unchanged result, parse error, copy/download, and explicit workspace-save behavior are visible and keyboard operable. Navigation retains independent drafts and preserves user content after failure.
3. The initial claim is RAD JSON with strict-default normalization. For each later pair, record a valid fixture, invalid fixture, idempotence check, exact output syntax, and CLI/native comparison with any documented contextual difference. Never broaden a selector from the validation matrix alone.
4. Browser WebMCP cannot select a local path, read a repository or neighbor file, invoke a desktop command, enrich through providers, or apply writes. Desktop local format is available only after ABW-50's explicit source/destination and confirmation contract passes; a desktop without that capability keeps the in-memory operation.
5. Focused Rust, Node adapter, real-WASM, and built-browser checks pass on a stable tree. Root and prefixed static-host routes, output-size edges, and at least one supported real-Chrome WebMCP invocation have recorded evidence. Record measured bundle and latency changes before claiming maximum portable parity.

# Execution phases

## FMT-09 — Reconcile the shared page with desktop local format

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: implemented companion and local-format host contracts; browser Format page available; claim the shared browser/desktop format presentation lock
- Exact write set: `crates/acorn-web/src/ui.rs`, `crates/acorn-web/src/results/mod.rs`, `crates/acorn-web/src/presentation.rs`, `crates/acorn-web/src/host.rs`, `crates/acorn-web/src/host/local.rs`, `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-web/README.md`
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
