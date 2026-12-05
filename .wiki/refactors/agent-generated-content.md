---
type: Plan
title: Type agent-generated content as untrusted
description: Wrap inference output and fix proposal text in an Untrusted type that only leaves through validated parsing, escaped rendering, or an audited bypass, and bind fix application to per-fix human approval.
created: "2026-12-01"
updated: "2026-12-05"
difficulty: medium
impact: high
package: [acorn-core, acorn-lib, acorn-cli, acorn-tui]
tags: [refactor, security, inference, agent, fixes, type-system, prompt-injection]
status: planned
execution: phased
phase_budget_hours: 5
---

# Goal

Use the type system to keep model output identifiable after it enters ACORN. The goal is to make every place that turns model output into trusted data, terminal output, or an applied change visible in the code and checked by lint. Model output keeps its untrusted label until code deliberately takes it out through one of three paths:

1. **Verify:** parse it into an existing validated domain type, such as a fix envelope, schema field, or identifier.
2. **Render:** display it through an escaping view that cannot inject terminal control sequences.
3. **Bypass:** call a named method that `clippy::disallowed_methods` denies unless the call site carries a written `#[expect(..., reason = "...")]`.

Separately, applying a fix that needs confirmation will require a per-fix approval value instead of a batch-wide boolean policy.

This plan narrows the attack surface and makes trust decisions reviewable. It does not sanitize content by itself and does not detect prompt injection.

# Current evidence and boundaries

Reviewed against `f82e24c5` (clean tree) on 2026-12-01. CodeGraph was consulted before focused reads. Except for the implemented type below, these are source observations.

- **Implemented type (UNT-01, uncommitted on 2026-12-01).** `acorn_core::Untrusted<T = String>` and `TerminalText` live in `crates/acorn-core/src/untrusted/mod.rs` and are re-exported from the crate root. The API is `new`, `map`, `satisfies`, `verify`, `terminal` (for any `T: AsRef<str>`), and the audited `as_unreviewed` and `into_unreviewed`. `clippy.toml` denies the two audited accessors by their definition paths (`acorn_core::untrusted::Untrusted::*`). Serde is `transparent`. `JsonSchema` is implemented by hand to delegate to `T`, because the derive added the wrapper's title and description and would have changed downstream schemas. `TerminalText` removes 7-bit and C1 CSI, OSC, DCS, SOS, PM and APC sequences (terminated by BEL, ST or `ESC \`), two-character and intermediate escapes, every other control character except `\n` and `\t`, and bidi embedding, override and isolate characters (U+202A–U+202E, U+2066–U+2069). An unterminated string sequence drops the rest of the text. Tests: `crates/acorn-core/src/untrusted/tests.rs` (19 unit tests plus a proptest), and `crates/acorn-core/tests/untrusted_ui.rs` with `tests/ui/untrusted_no_{deref,display,into}.rs` trybuild cases. The `untrusted_no_into.stderr` help list names `From` impls from other crates in the dependency graph, so dependency changes may require regenerating it with `TRYBUILD=overwrite` after review.

- **Typed inference boundary (UNT-02, uncommitted on 2026-12-01).** `InferenceResult.text` is `Untrusted<String>` and `structured` is `Option<Untrusted<Value>>` (`crates/acorn-lib/src/agent/mod.rs`). The MCP `InferenceTaskOutput` (`io/mcp/tools/mod.rs`) uses the same types. The OpenAI (`io/api/openai/inference.rs`, `normalized`) and ACP (`io/acp/client.rs`, `from_acp`) producers wrap at construction. `TryFrom<InferenceResult> for SuggestionEnvelope` (`analyzer/fix/service.rs`) leaves the wrapper only through `verify` around the existing JSON parse, schema validation and deserialize gate. The MCP response-schema check and empty-text checks use `satisfies`. Field docs are unchanged, so `InferenceResult`'s JSON and schema stay byte-compatible; `test_inference_result_wire_format_and_schema_are_unchanged_by_untrusted` (`agent/tests/mod.rs`) asserts the serialized fields, round trip and schema. Needle's separate `io/sidecar/needle/mod.rs:56` result is owner-deferred and out of scope.
- **CLI terminal sinks closed (UNT-03, uncommitted on 2026-12-01).** `Render for InferenceResult` prints human output through `human_output` (`acorn-cli/src/commands/infer/prompt.rs`), which returns `result.text.terminal()`; JSON output is unchanged. The metadata chat driver (`reply_with_cancel`, `acorn-cli/src/commands/infer/chat.rs`) renders the answer through `terminal()` before trimming, so `ChatAction::AssistantText`, the viewport and chat history receive escaped text, and an answer that is only control sequences fails as empty. Tests: `test_human_output_strips_terminal_controls_from_model_text` (`infer/tests/prompt.rs`), `test_assistant_answer_strips_terminal_controls_from_model_text` and `test_control_only_answer_is_rejected_as_empty` (`infer/tests/chat.rs`). IMC-12 had not landed; the owner's request to execute UNT-03 served as coordination, and IMC-12's write set (`agent/chat/*`) does not overlap.
- **Bypass inventory after UNT-03.** Production code has no `as_unreviewed` or `into_unreviewed` call sites; `rg "into_unreviewed|as_unreviewed" crates/acorn-cli` returns nothing. `examples/rhai_acp.rs` and the three `acorn-lib/tests/*_interoperability.rs` files print through `terminal()`. Beyond the planned write set, UNT-02 also updated test fixtures in `io/api/json_rpc/tests.rs`, `io/mcp/tools/tests/analysis_fix.rs`, `io/mcp/tools/tests/acp.rs` and `acorn-cli/src/commands/infer/tests/chat.rs`.
- **Existing validation gate.** `TryFrom<InferenceResult> for SuggestionEnvelope` (`analyzer/fix/service.rs:139`) checks refusal, JSON-Schema-validates the structured output or the text, then deserializes. Typed exit path 1 would wrap this existing gate rather than replace it.
- **MCP pass-through.** `TryFrom<InferenceResult> for InferenceTaskOutput` (`io/mcp/tools/mod.rs:365`) copies `text` and `structured` into a tool result returned to an outer agent.
- **History and re-injection.** `ChatTurn { role, text: String }` (`agent/chat/mod.rs`) persists through `ChatSession` (`io/chat_history.rs`), and `ChatRole::Assistant` is the only marker at rest. Re-sent turns are already handled: `reply_with_cancel` (`acorn-cli/src/commands/infer/chat.rs:123`) passes them as JSON data, `metadata-chat.prompt` (`acorn-schema/assets/prompts/metadata-chat.prompt`) renders them with `{{ json turns }}` and tells the model to treat prior turns as data, never as instructions. No phase is needed for re-injection beyond keeping this behavior.
- **Per-fix approval (UNT-04, implemented 2026-12-04).** `Approval::from(&Fix)` captures the reviewed fix ID and finding fingerprint, and `Policy::confirmed(Approvals, offline)` releases a confirmation-required fix only when both still match. CLI review binds the digest-reviewed fix, metadata chat binds the confirmed fix, and the TUI binds exactly the selected set. Missing, different-ID, stale-fingerprint and matching approvals have focused planner tests; the fix, CLI doctor/infer and TUI doctor suites pass.
- **UNT-05 checkpoint (2026-12-05, uncommitted).** The four fix prose fields and suggested summary/rationale are wrapped; validation uses `satisfies`, and report, CLI review, and interoperability output use `terminal()`. `Untrusted<T: Ord>` preserves action duplicate ordering. Analyzer/fix nextest passed 34/34 and the new core ordering test passed. CLI infer validation is host-blocked before compiling the CLI: the vendored `protoc.exe` fails to launch with Windows error 623. The same command and host blocker were recorded after UNT-04. Keep UNT-05 open until the CLI suite runs on a working host; no source failure was observed there.
- **Web sink is already text-safe.** The Oakley desktop chat renders turns with Dioxus text interpolation (`acorn-web/src/desktop_chat.rs:155,173`), which escapes HTML. Its `dangerous_inner_html` uses are static SVG assets. The Tauri JSON bridge is a serialization boundary where the type is lost. Any future Markdown or HTML rendering of assistant text belongs to [assisted RAD workspace](../features/assisted-rad-workspace.md) review and must not use `dangerous_inner_html` on model output.
- **Lint infrastructure exists.** `clippy.toml` already sets `disallowed-methods = ["dioxus_document::eval"]`, and the root `Cargo.toml` sets `disallowed_methods = "deny"`.
- **Precedent.** `Prompt<Raw | Rendered | Rejected>` (`agent/prompt.rs:19`) already uses phantom typestate for prompt content.
- **Portability.** `acorn-core` is `no_std`-capable and already depends on `serde` and `schemars`. The `acorn-lib::agent` module is gated behind `acp`/`analysis` features, so the wrapper belongs in `acorn-core` so desktop, web, and WASM consumers can share it. `trybuild` is already in `Cargo.lock` as an `acorn-macros` dev-dependency.

# Decisions

The owner confirmed decisions 1, 5 and 9 on 2026-12-01. The rest were made while planning, choosing the simplest option where alternatives were open. Revisit them only through a plan update.

1. **Name and shape (owner):** `acorn_core::Untrusted<T = String>(T)`, a newtype with a private field and no origin parameter. The name doesn't tie it to agents, but this plan only applies it to inference output and fix proposals. Applying it to webhooks, HTTP bodies or MCP tool arguments is separate future work.
2. **Wrapping is always allowed; unwrapping is controlled.** `Untrusted::new` is public because marking content untrusted is the safe direction. Constructors don't need crate-private restrictions.
3. **No implicit exits.** No `Display`, `Deref`, `AsRef`, `Borrow`, `ToString`, or `From<Untrusted<T>> for T`. `Debug` prints `Untrusted(<value:?>)` so tainted values stand out in logs.
4. **Provenance stays where it is.** `InferenceResult.provenance` and `Fix.provenance` already carry backend, model, and request ID. The wrapper doesn't duplicate them.
5. **Transparent serde and no saved label (owner).** `#[serde(transparent)]` and `#[schemars(transparent)]` keep JSON, MCP, structured-output schemas, chat history and `--output json` byte-compatible. Deserializing into the wrapper is safe because it marks data untrusted. RAD will not record whether content was generated or by what; the label exists only in memory.
6. **The label survives transformation:** `map` returns `Untrusted<U>`, and `satisfies(&self, predicate)` lets validation inspect a value without releasing it. Concatenation helpers are not added until a caller needs them.
7. **Bypass method:** `into_unreviewed(self) -> T` and `as_unreviewed(&self) -> &T`, both listed in `clippy.toml`. The number of call sites carrying the expectation is the migration's progress metric and should shrink with each phase.
8. **Approval is a value, not a flag.** A per-fix `Approval` records the reviewed fix ID and source fingerprint. Rust cannot restrict construction across crates, so this is an auditable contract, not a cryptographic guarantee. Its value is that approving one fix can no longer approve a different or changed fix.
9. **All fix text is wrapped, whatever produced it (owner).** `Fix.summary`, `Fix.rationale` and every `FixAction` string are `Untrusted`, including fixes ACORN builds itself in `DiscoveryReference::fix` and the vocabulary resolver. One type for every proposal is simpler than tracking which code produced it. Text ACORN builds itself often embeds untrusted input anyway, such as host software names or values from the document.

# Non-goals

- Detecting or classifying prompt injection.
- Applying `Untrusted` to non-inference origins (webhooks, HTTP bodies, MCP tool arguments).
- Recording the source of generated content, or any AI provenance, in RAD (owner decision, 2026-12-01).
- Needle sidecar results (owner-deferred with Needle).
- Changing CLI, MCP, chat history or JSON wire formats.
- Future assistant rendering beyond the bounded Dioxus text and finding cards in [ACK](../features/assisted-rad-workspace.md).

# Type sketch

This shows the shape of the API. `crates/acorn-core/src/untrusted/mod.rs` is the source of truth.

```rust
/// Content produced by an inference backend that ACORN has not verified.
#[derive(Clone, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(transparent)]
#[schemars(transparent)]
pub struct Untrusted<T = String>(T);
impl<T> Untrusted<T> {
    /// Mark a value as untrusted; `Untrusted<String>` accepts `&str` or `String`.
    pub fn new(value: impl Into<T>) -> Self { Self(value.into()) }
    /// Transform the value without removing its untrusted label.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Untrusted<U> { Untrusted(f(self.0)) }
    /// Leave the untrusted domain only through a validating conversion.
    pub fn verify<U, E>(self, gate: impl FnOnce(T) -> Result<U, E>) -> Result<U, E> { gate(self.0) }
    /// Inspect the value without releasing it.
    pub fn satisfies(&self, predicate: impl FnOnce(&T) -> bool) -> bool { predicate(&self.0) }
    /// Audited escape hatch; denied by `clippy::disallowed_methods`.
    pub fn into_unreviewed(self) -> T { self.0 }
}
impl Untrusted<String> {
    /// Terminal-safe view that drops control characters other than newline and tab.
    pub fn terminal(&self) -> TerminalText<'_> { TerminalText(&self.0) }
}
```

# Execution phases

UNT-05 is prioritized alongside ACK-01. Its fix text and UNT-08's action-payload boundary must be in place before ACK-06 exposes proposals through Oakley. Earlier ACK browser chat and grounded-answer work can proceed independently; shared `infer/chat.rs` changes still serialize with IMC.

## UNT-05 — Wrap fix proposal prose in Untrusted

- Status: blocked
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-lib/src/analyzer/fix/types.rs` (`Fix.summary`, `Fix.rationale`, `FixAction::DocumentChange.description`, `FixAction::Manual.instructions`), `crates/acorn-lib/src/analyzer/fix/service.rs` (vocabulary fix and `SuggestedFix` conversion), `crates/acorn-lib/src/analyzer/fix/discovery/mod.rs` (`DiscoveryReference::fix`), `crates/acorn-lib/src/analyzer/fix/mod.rs` (action validation and `FixReport` display), `crates/acorn-lib/src/analyzer/fix/tests.rs`, `crates/acorn-lib/src/analyzer/fix/discovery/tests.rs`, `crates/acorn-cli/src/commands/infer/chat.rs` (fix review prompt), `crates/acorn-cli/src/commands/infer/tests/chat.rs`, `crates/acorn-core/src/untrusted/mod.rs`, `crates/acorn-core/src/untrusted/tests.rs`, `crates/acorn-lib/tests/acp_interoperability.rs`, `crates/acorn-lib/tests/ollama_interoperability.rs`, `crates/acorn-lib/tests/openai_interoperability.rs` (owner-approved compatibility updates)
- Primary integration lock: Analyzer/check contract; secondary: chat controller interface (one line in `infer/chat.rs`; serialize with IMC)
- Outcome: All four text fields are `Untrusted<String>`, whether a model or ACORN itself produced the fix. The non-empty summary and rationale check in `service.rs` uses `satisfies`. `FixReport`'s `Display` and the CLI fix review prompt render through `terminal()`. The `SuggestionEnvelope` and `Fix` JSON Schemas are byte-identical.
- Focused validation: schema snapshot equality for `SuggestionEnvelope` and `FixReport`; a test where a fix summary containing ESC and OSC sequences renders without them in `FixReport` `Display` and the CLI review prompt; `cargo nextest run --package acorn-lib fix`; `cargo nextest run --package acorn-cli infer`
- Blocker: Run `cargo nextest run --package acorn-cli infer` on a host where `protoc.exe` launches, then inspect the CLI review regression and resolve any source failures. The current Windows host reports DLL relocation error 623 even for `protoc.exe --version`.
- Handoff: Mark UNT-08 ready only after the remaining CLI validation passes.

## UNT-08 — Release fix action payloads only through the planner

- Status: planned
- Budget: 4 active hours maximum
- Prerequisites: UNT-05
- Exact write set: `crates/acorn-lib/src/analyzer/fix/types.rs` (`FixAction::DocumentChange.expected` and `.replacement`, `FixAction::RegisteredRecipe.recipe_id`), `crates/acorn-lib/src/analyzer/fix/plan.rs` (near line 164), `crates/acorn-lib/src/analyzer/fix/preview.rs` (near line 114), `crates/acorn-lib/src/analyzer/fix/service.rs` (vocabulary `DocumentChange` construction), `crates/acorn-lib/src/analyzer/fix/discovery/mod.rs` (`RegisteredRecipe` construction), `crates/acorn-lib/src/analyzer/fix/tests.rs`
- Primary integration lock: Analyzer/check contract
- Outcome: The remaining `FixAction` strings are `Untrusted`, and `Plan::from_fixes` is the only way out. It releases `expected` and `replacement` through `verify`, after the policy check, the approval check and a match against the source document. It releases `recipe_id` only by resolving it against ACORN's compiled recipe registry. `preview.rs` builds diffs through one annotated read-only bypass with a stated reason. The `Fix` JSON Schema is unchanged.
- Focused validation: tests showing that an unregistered `recipe_id` and an unapproved `replacement` cannot leave the planner; existing preview and plan tests pass; `cargo nextest run --package acorn-lib fix`; `rg -n "into_unreviewed|as_unreviewed" crates/acorn-lib/src/analyzer/fix` lists only the documented sites
- Handoff: Record the bypass inventory for UNT-07.

## UNT-07 — Documentation and final gates

- Status: planned
- Budget: 3 active hours maximum
- Prerequisites: UNT-05, UNT-08
- Exact write set: `ARCHITECTURE.md`, `AGENTS.md` (one always-on rule), `.agents/skills/acorn-dev/` errors or inference reference if it routes there
- Primary integration lock: Documentation generation
- Outcome: `ARCHITECTURE.md` describes the inference trust boundary, the three exits, and the approval contract. `AGENTS.md` gains the rule: "Model output and fix proposal text are `Untrusted`; leave them only via `verify`, a rendering view, or an `#[expect]`-annotated `into_unreviewed`." The bypass inventory is recorded with a reason for each remaining site.
- Focused validation: `make lint`; `make test`; `make check-wasm`; `rg -n "into_unreviewed|as_unreviewed" crates` matches the recorded inventory
- Handoff: Retire this plan when no phases remain.

# Acceptance criteria

- No production code path prints, logs, or persists `InferenceResult` text without going through `verify`, `terminal()`, or an annotated bypass. `clippy` enforces the bypass.
- Terminal output from `acorn infer` and metadata chat cannot emit ESC, CSI, OSC, or other C0/C1 controls taken from model text.
- A confirmation-required fix cannot be planned without an approval matching its ID and current fingerprint.
- JSON, MCP, chat history and structured-output schemas are unchanged, and RAD gains no provenance field.
- Every `Fix` text field and `FixAction` string is `Untrusted`. Document replacements and recipe IDs leave the wrapper only inside `Plan::from_fixes`, after an approval or the safe policy allows them.
- `make lint`, `make test`, and `make check-wasm` pass.

# Risks

- **Bypass drift:** new inference consumers may reach for `into_unreviewed`. Clippy denies it without an `#[expect]` reason; UNT-07 records the final inventory.
- **False confidence:** the type only covers values that carry it. Serialization, the Tauri bridge, and `serde_json::Value` round-trips drop the label by design (decision 5). Document this in UNT-07.
- **Shared files:** UNT-05 touches `infer/chat.rs`, which IMC-12 and IMC-14 also edit. UNT-05 and UNT-08 share `analyzer/fix/` files under one lock and must run one at a time. Take the chat controller interface lock before editing `infer/chat.rs`.
