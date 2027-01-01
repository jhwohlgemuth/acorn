---
type: Plan
title: Offer general and research assistants to other apps
description: Let other apps, in a browser or not, use the ACORN assistant service for general chat, structured output and cited research tasks.
difficulty: high
impact: high
package: [acorn-assistant, acorn-acre, acorn-cli]
tags: [assistant, inference, research, sdk, browser]
status: ready
created: "2026-12-31"
updated: "2026-12-31"
execution: phased
phase_budget_hours: 5
---

# Outcome

An app other than ACORN, whether a web page or a program on the same computer, can use the assistant service for two kinds of work: general-purpose chat with optional structured output, and research tasks whose answers quote the documents the app sent. Through the service, such an app can use the agents that ACORN runs over the Agent Client Protocol (ACP): Claude, Codex, GitHub Copilot and OpenCode. Oakley keeps working exactly as it does now.

# Before you start

This plan is for an agent that has not seen the discussion behind it. The repository is `https://github.com/jhwohlgemuth/acorn`, a mirror of the one on `code.ornl.gov`. Run every command from its root.

1. Read `AGENTS.md`, then the `planning` and `praxis` skills it requires. The Rust rules are strict: no `?`, no early returns, no `unsafe`, and documentation on every public item.
2. Start from a commit that includes Oakley's workspace control, where `crates/acorn-assistant/src/contract/mod.rs` has a `Refusal` type. That work was still uncommitted on 2026-12-31, and it changes files that AOA-01 and AOA-02 edit.
3. Check the evidence below against the current code. If it has changed, correct the plan first.
4. Do the phases in order, one branch and one pull request each. Ask the owner before you push, merge, publish a package or change the version 1 contract.

# Current evidence

Checked by reading the code on the evening of 2026-12-31, at `87abf775` plus the uncommitted workspace control changes. No tests were run for this check, and no second app has been run against the service.

- **What runs today.** `acorn serve assistant` starts the HTTP host in `crates/acorn-assistant`. It answers through an OpenAI-compatible endpoint, an installed agent (`claude`, `codex`, `copilot` or `opencode`) with its tools off, or a `fixture` provider for tests. acornd can supervise it.
- **Two routes.** `POST /v1/sessions` exchanges the operator's access bearer for a session. `POST /v1/chat` takes `message`, `turns`, `capabilities` and `steps`, with an optional `source` and `context`, and returns the whole reply at once. Exact browser origins, size, rate and time limits already apply to any app.
- **Fixed instructions.** `Instructions::load` in `src/provider/mod.rs` always sends the whole body of `oakley.prompt`, which holds no template variables and tells the model to call anything that neither the workspace nor research metadata covers "unsupported". No setting changes it.
- **Oakley-shaped replies.** `Answer::from_model` parses every reply into ACORN's grounding labels, diagnostic references, fix proposals, actions and refused actions. There is no plain-text or caller-defined form. `embedded_reply` finds JSON inside a code fence or other text, but only an object with Oakley's `text` or `actions`.
- **Several tries at one request.** An OpenAI-compatible endpoint that answers 400 is asked again without JSON mode, then with 4,096 output tokens instead of 8,192, with and without JSON mode. All four tries share one deadline. A reply cut off at the token bound is `provider_failed`. An installed agent gets no token bound. `limits.deadlineMs` is 60 seconds by default and cannot be set higher. Installed agents also have their own 60-second `TIMEOUT` in `crates/acorn-cli/src/commands/serve/assistant/agent/mod.rs`.
- **Actions fit only Oakley.** A reply can ask the page to run actions, but only from a fixed list of names that the page offered. The service lists any other action in `refused`, with a reason, and never runs one.
- **One file, no quotes.** `source` holds one file and ACORN's validation findings. Nothing checks that an answer quotes the text it was given.
- **Version 1 still changes.** `crates/acorn-web/assistant/contract.md` rejects unknown fields. It says a breaking change needs `/v2/` once a released ACORN uses it, and 0.9.0 does not contain the service. Workspace control raised its body limit from 160 KiB to 1 MiB. ACORN Desktop's native request command accepts only the two `/v1/` paths. The [reply format page](../../docs/src/learn/oakley-replies.md) describes version 1 replies for users.
- **Limits have their own folder.** The crate keeps limits and fixed texts in `src/util/constants/`. `BODY_LIMIT` there is version 1's 1 MiB, and the HTTP host applies it to every route, both to the declared length and while it reads a body.
- **No reusable client.** Oakley's client code is in `acorn-web`, which has `publish = false`.
- **Some apps need larger requests.** The planned limits suit short chats. In a sample of 60 prompts that carry records and notes on papers, 51 were over 8 KiB and the largest was about 680 KB. Such prompts mix instructions with data, so `documents`, which are data only, cannot carry them.
- **Some apps wait longer.** A call that reads a long text or returns many records can need more than 5 minutes and more than 64 KiB of `data`. No such call was timed for this plan.
- **Programs can already connect.** The host checks `Origin` only when the header is present, so a program that sends none needs just the bearer. The service's own tests call it this way, but the version 1 contract does not state the rule.
- **What an agent does not report.** ACORN's ACP client returns no token counts and does not set an agent's reasoning effort. A reply that an agent cuts off reaches the service as the same error as any other failed request.
- **Good timing for settings.** ACORN 0.9.0 and older reject the whole `assistant` configuration section, so new fields in it break no released version.

# Decisions

These are settled for this plan. Raise a problem with the owner instead of choosing differently.

## Shape

- **Add `/v2/` for other apps and leave `/v1/` alone.** Do not edit the version 1 contract, schema, prompt or reply behavior. Oakley and Desktop stay on version 1.
- **Operators configure profiles; apps choose one by name.** A profile is `general` or `research` plus optional extra instructions and limits. An app can never replace or read the service's instructions, or choose the provider, model, URL or key. An app with instructions of its own puts them at the start of `message`, where they rank as the user's words.
- **Larger limits are an operator's choice, per profile.** The defaults stay small, because any allowed page with the bearer can use a profile. The owner asked for larger limits on 2026-12-31, so that the service suits more kinds of apps.
- **Programs are callers too.** A request without an `Origin` header is accepted with the right bearer, as in version 1. Version 2 states and tests this.
- **Profiles are off by default.** With none configured, version 2 opens no sessions, so upgrading does not let an allowed page start new kinds of work.
- **A session belongs to one version and one profile.** A session from one version gets `401 unauthenticated` on the other.
- **The service still has no authority.** It cannot open files or URLs for a caller, search, run commands or call ACORN operations. Installed agents keep their tools off. The app fetches papers and converts PDFs to text itself, then sends the text.
- **Reuse the current protections.** Version 2 shares the sessions, rate limits, one-request-at-a-time rule, cancellation, CORS, `no-store` and content-free logs.
- **Version 2 allows longer replies.** It asks an endpoint for up to 16,384 output tokens, twice version 1's bound, so that 64 KiB of `data` can fit at about four characters per token (owner, 2026-12-31). After a 400 it tries 8,192 and then 4,096, because many models write less. Version 1 keeps its own bounds. An installed agent gets no token bound, so only the profile's `dataBytes` and deadline limit its reply.
- **Version 2 allows more time.** Each profile has its own deadline, 2 minutes by default and at most 30 (owner, 2026-12-31). `limits.deadlineMs` keeps its range and applies to version 1 only.
- **Version 2 cannot hold up Oakley.** Version 2 requests share four places for agent processes among themselves, and version 1 keeps its own four. Otherwise four long requests could block Oakley for 30 minutes.
- **A cut-off reply has its own error.** Version 2 answers `output_truncated`, so that an app can split its request instead of repeating it. Version 1 still answers `provider_failed`.

## Configuration

```jsonc
{
  "assistant": {
    "origins": ["https://www.jasonwohlgemuth.com", "https://app.example.org"],
    "profiles": {
      "general": { "use": "general" },
      "papers": {
        "use": "research",
        "title": "Paper helper",
        "deadlineMs": 300000,
        "instructions": { "file": "~/.config/acorn/papers.md" }
      },
      "long-tasks": {
        "use": "general",
        "deadlineMs": 1800000,
        "messageBytes": 2097152,
        "dataBytes": 524288
      }
    }
  }
}
```

- A profile name matches `^[a-z][a-z0-9-]{0,63}$`. At most 16 profiles.
- `use` is required. `title` has 1 to 128 characters and defaults to the name.
- `deadlineMs` is the longest time for one request, from 100 to 1800000. It defaults to 120000.
- `messageBytes` is the largest `message` in UTF-8 bytes, from 8192 to 2097152. It defaults to 8192.
- `dataBytes` is the largest serialized `data`, from 65536 to 524288. It defaults to 65536.
- `instructions.file` is UTF-8 text of 1 to 16 KiB, read once at startup. `~/` is the home directory. Errors name the setting, never the text.
- Operator text comes after the built-in rules and does not replace them.
- A configuration found only in the current folder may come from someone else. Add `profiles.<name>.instructions` to the settings that `ServeAssistant::unconfirmed` refuses, or such a file could send any readable text file to a model.

## Version 2 contract

`POST /v2/sessions`, with the access bearer, takes `{"profile": "papers"}`. The `201` reply has the version 1 fields `session`, `expires_in` and `service`, plus `"profile": {"name", "title", "kind", "deadline_ms", "message_bytes", "data_bytes"}`, where `kind` is `general` or `research` and the last three are the profile's limits. A session answers one request at a time, so an app that sends several at once opens a session for each.

`POST /v2/chat`, with the session bearer, takes:

| Field | Type | Limit |
| --- | --- | --- |
| `message` | string, not blank | the profile's `messageBytes`, 8 KiB by default |
| `turns` | array of `{role, text}`, required, may be empty | as in version 1 |
| `documents` | optional array of `{label, text}` | 1 to 8 entries, 120 KiB serialized in total; `label` has 1 to 256 characters; `text` is not blank |
| `output` | optional `{schema}`; `general` profiles only | 16 KiB serialized |
| `task` | optional; `research` profiles only | `answer` (default), `summarize`, `gaps`, `claims` or `metadata` |

The whole body stays within 160 KiB, plus two bytes for every byte by which the largest configured `messageBytes` passes 8 KiB. Two, because JSON writes each quotation mark, backslash and line break as two bytes. The limit follows the configuration, not the session, because the host checks the declared length before it knows the session. With `messageBytes` at its maximum, the limit is about 4.1 MiB. It is version 2's own limit, separate from version 1's 1 MiB. As in version 1, a larger declared length gets `413 payload_too_large`, and a larger body without one gets `422 invalid_request`. An unknown field, or a field used with the wrong kind of profile, gets `422 invalid_request`. Every task except `answer` needs at least one document.

The `200` reply has `provenance`, as in version 1, and:

| Field | Present | Meaning |
| --- | --- | --- |
| `text` | always, except with `output` | Plain text or Markdown, 1 to 16,384 characters. Untrusted display text. |
| `data` | only with `output` | JSON that passed the caller's schema, at most the profile's `dataBytes` serialized, 64 KiB by default. |
| `citations` | `research` only, may be empty | At most 32 of `{document, quote}`. `document` is an index into the request. `quote` has 1 to 1,024 characters and is an exact substring of that document. |
| `items` | `claims` and `metadata` only, may be empty | At most 64 of `{kind, text, citations}`. `text` has 1 to 1,024 characters. `citations` holds 1 to 4 indexes into the reply's `citations`. |

Errors keep the version 1 body, codes and statuses, but `504 timeout` follows the profile's deadline. Version 2 adds `422 unknown_profile`, `502 output_invalid`, for a reply that does not fit the caller's schema or is over `dataBytes`, and `502 output_truncated`, for a reply that the model or agent reports as cut off.

## Structured output

- Validate with the workspace's `jsonschema` crate on the service, whatever the provider claims to support.
- Refuse a schema with `invalid_request` before any model call if it does not compile, or if any `$ref` or `$dynamicRef` does not start with `#`.
- Use the crate's linear-time engine (`PatternOptions::regex`) with a size limit, because the caller supplies the patterns.
- Do not repair a reply that fails, or ask the model for another. The tries after an endpoint's 400 stay, because no reply exists yet.

## Research tasks

- **The service checks quotes.** The model returns quotes; the service finds each one in the named document, treating any run of whitespace as one space, and returns the document's own text. It drops a quote it cannot find.
- **Items need evidence.** An item left with no citation is dropped. An `identifier` item must also appear inside one of its quotes.
- **Be honest about the limit.** A checked quote proves the words are in the document. It does not prove that the quote supports the statement. Say this in the contract and the guide.

| Task | Result |
| --- | --- |
| `answer` | An answer to the message, with citations when documents were sent |
| `summarize` | Main points and caveats, with citations |
| `gaps` | Missing information, weak evidence and next steps, with citations for what the text does say |
| `claims` | Items of kind `factual`, `causal`, `predictive`, `normative` or `comparative` |
| `metadata` | Items of kind `title`, `description`, `keyword`, `identifier`, `person`, `organization`, `funding` or `date` |

`metadata` suggests values for a person to review. It does not produce a valid research activity record. The existing `extract-claim`, `find-gaps` and `summarize` prompts in `acorn-schema` are good sources of wording, but they take one text and use other output forms, so do not send them unchanged.

## Client

One dependency-free JavaScript module, `crates/acorn-assistant/client/acorn-assistant.mjs`, with JSDoc types. Apps copy the file. Publishing it to npm is a separate owner decision. A program that is not a page writes its own small client from the contract.

## Out of scope

- **Streaming.** The service checks quotes, schemas and agent tool use on the whole reply before anything is shown.
- **Tool calling.** Oakley's actions, refusals and steps stay in version 1. An app can ask for a structured choice with `output` and carry it out in its own code.
- **Literature search, web search, PDF reading and stored conversations.** An app that needs a model to search the web uses another provider for that call.
- **Reasoning effort and token counts for installed agents.** ACP has an option for the level of thought, which ACORN could set later. Until then, apps must show an agent's cost as unknown.
- **More output tokens from an endpoint.** The first try stays at 16,384 tokens, so a larger `dataBytes` helps only installed agents.
- **Per-app bearers, user accounts and quotas.** Every app on one service shares the access bearer and any configured profile. Run a second service when apps must be kept apart.

# Acceptance criteria

- A page on another allowed origin completes a general chat, a structured request and each research task in Chromium against the fixture provider.
- The version 1 conformance suite, `assistant-smoke.mjs` and `oakley-actions-smoke.mjs` pass without edits to them.
- Every returned quote is an exact substring of the document it names, and no returned item lacks one.
- With no profiles configured, `/v2/sessions` returns `unknown_profile` to a caller with the right bearer.
- No instruction, document, message, schema, bearer or key appears in a log or an error.
- A program that sends no `Origin` header completes a structured request with a message of more than 1 MiB, on a profile that allows it. On a default profile the same request is refused.
- Four running version 2 requests do not delay an Oakley question.
- The guide lets a developer connect a new page or program without reading ACORN's source.

# Risks

- **Prompt injection.** A document can tell the model to mislead the reader. It cannot make the service act, but its reply can still be wrong. Clients must render replies as untrusted text.
- **Wider use of a paid model.** A general profile lets any allowed page with the bearer spend the operator's quota. Profiles are off by default, and the guide must say this.
- **Small models.** `llama3.1:8b`, the default, may return few usable quotes or miss a schema. AOA-11 measures this. Do not loosen the checks to compensate.
- **Long replies.** The token bound no longer limits `data`, but the deadline can: to finish 16,384 tokens a model must write about 140 per second in 2 minutes, or 9 in 30 minutes. A slower one gets `504 timeout`. Long replies also cost more. A full set of items and quotes can still pass the bound, and a reply that is cut off becomes `output_truncated`. State this in the contract and the guide.
- **Long waits.** The service sends nothing until the whole reply is ready, so a proxy or browser with a shorter limit can close the connection first, and the service then treats the request as cancelled. A fifth version 2 request to installed agents waits for a place, and the wait counts toward its deadline.
- **Very large messages.** An agent or model can refuse a message that the service accepts. Apps must still split their requests.
- **Safari.** WebKit blocks an HTTPS page from calling a service on the same computer. Those users need an HTTPS service.

# Related plans

- [Accept desktop agents, models and local services](./acorn-browser-workspace/agents-services/index.md) accepts the same providers in Desktop.
- [Establish the CLI composition boundary](../refactors/core/cli-composition-boundary.md) holds the same lock as AOA-08.

# Execution phases

AOA-01 and AOA-02 do not depend on each other. The rest follow their prerequisites. Unless a phase says otherwise, also run `cargo clippy -p <changed crate> --all-features --all-targets --no-deps` and `make rubric-check`.

## AOA-01 — Write the version 2 contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-assistant/contract/v2.md` (new), `crates/acorn-assistant/contract/v2.schema.json` (new), `crates/acorn-assistant/src/contract/mod.rs`, `crates/acorn-assistant/src/contract/v2/mod.rs` (new), `crates/acorn-assistant/src/contract/v2/tests.rs` (new), `crates/acorn-assistant/src/util/constants/contract.rs`
- Primary integration lock: assistant service boundary
- Outcome: The version 2 requests, replies, limits and errors exist as a document, a JSON Schema with examples, and portable Rust types.
- Focused validation: `cargo nextest run -p acorn-assistant contract`, with every schema example parsed, each limit tested at and one past its bound, `message` tested against a default and a raised `messageBytes`, and `null`, unknown and wrong-kind fields refused; `cargo check -p acorn-assistant --no-default-features --features alloc --target wasm32-unknown-unknown`
- Handoff: Reuse `parse_exact`, `present`, `characters`, `at_most`, `unique`, `serialized_len`, `Turn` and `Provenance`, and check limits with `Validate`, as version 1 does. Adding the three new codes to `ErrorCode` does not change version 1. The message and data limits depend on the profile, so the types take them as arguments instead of reading a constant. The schema cannot express byte limits or which fields fit which profile, so state those in `v2.md`, with the rule for requests that send no `Origin` header. Mark AOA-03 ready.

## AOA-02 — Separate asking a model from reading Oakley's answer

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-assistant/src/provider/mod.rs`, `crates/acorn-assistant/src/provider/tests.rs`, `crates/acorn-assistant/src/util/constants/provider.rs`
- Primary integration lock: assistant service crate
- Outcome: The provider can take any instructions, turns and message, ask for text or JSON, and return bounded `Untrusted` text, with no change to version 1.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`; `cargo build --bin acorn && node crates/acorn-web/assistant/conformance.mjs`, with the request sent for a version 1 question unchanged and the existing tests of refused JSON mode and fewer tokens still passing; a version 2 request tries 16,384, 8,192 and 4,096 tokens in that order; a cut-off reply is told apart from other failures
- Handoff: Keep the reply bound, the refusal of cut-off replies and, for version 1, the token bounds and the order of tries after a 400. The caller gives the token bounds, largest first. Each is tried with JSON mode, then without. Add version 2's 16,384 as a constant of its own, because `OUTPUT_TOKENS` follows the size of an action. A request for text never sends `response_format`, so only the token bound changes between its tries. Let the caller say which JSON value `embedded_reply` accepts, so that AOA-05 to AOA-07 can use the same bounded search. Add an error of its own for a cut-off reply, both to `ProviderError` and to `AgentError`, and keep version 1's answer to it. AOA-04 makes installed agents report it. The installed-agent prompt must stop saying "Reply with the JSON object alone" when text is wanted, and must mention the capability list only for version 1.

## AOA-03 — Configure profiles

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-01
- Exact write set: `crates/acorn-acre/src/assistant/mod.rs`, `crates/acorn-acre/src/assistant/tests.rs`, `crates/acorn-acre/src/lib.rs`, `crates/acorn-acre/src/util/constants/mod.rs`, `crates/acorn-acre/tests/fixtures/assistant/settings.json`, `crates/acorn-acre/ACRE_SPEC.md`, `crates/acorn-assistant/src/config/mod.rs`, `crates/acorn-assistant/src/config/tests.rs`, `crates/acorn-cli/src/commands/serve/assistant/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/tests.rs`
- Primary integration lock: ACRE configuration
- Outcome: `assistant.profiles` is parsed, checked and loaded with its instruction files, and a configuration only found in the current folder cannot name such a file unconfirmed.
- Focused validation: `cargo nextest run -p acorn-acre assistant`, `cargo nextest run -p acorn-assistant --features server config`, `cargo nextest run -p acorn-cli serve_assistant` and `cargo nextest run -p acorn-daemon assistant`, covering bad names, 17 profiles, each of `deadlineMs`, `messageBytes` and `dataBytes` below, at and above its range, a missing, empty, oversized and non-UTF-8 file, and an error that repeats no file text; `make check-wasm`
- Handoff: `Overrides::apply` must keep configured profiles. acornd needs no code change: it already passes the whole section and restarts the service on reload. Mark AOA-04 ready when AOA-02 is also done.

## AOA-04 — Serve general chat

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-01, AOA-02, AOA-03
- Exact write set: `crates/acorn-assistant/assets/prompts/general.prompt` (new), `crates/acorn-assistant/contract/conformance.mjs` (new), `crates/acorn-assistant/src/lib.rs`, `crates/acorn-assistant/src/fixture/mod.rs`, `crates/acorn-assistant/src/fixture/tests.rs`, `crates/acorn-assistant/src/profile/mod.rs` (new), `crates/acorn-assistant/src/profile/tests.rs` (new), `crates/acorn-assistant/src/provider/mod.rs`, `crates/acorn-assistant/src/provider/tests.rs`, `crates/acorn-assistant/src/server/mod.rs`, `crates/acorn-assistant/src/server/tests.rs`, `crates/acorn-assistant/src/server/session/mod.rs`, `crates/acorn-assistant/src/server/session/tests.rs`, `crates/acorn-assistant/src/util/constants/`, `crates/acorn-assistant/src/config/mod.rs`, `crates/acorn-assistant/src/config/tests.rs`, `crates/acorn-cli/src/commands/serve/assistant/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/agent/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/agent/tests.rs`
- Primary integration lock: assistant service crate
- Outcome: A page or a program can open a session for a general profile and chat, with or without documents, within that profile's limits.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`; `cargo build --bin acorn`, then both `conformance.mjs` suites, covering the disallowed origin, a request without an origin, cross-version sessions, a message over 1 MiB on a raised and on a default profile, no profiles, an unknown profile, a body over 160 KiB, which only version 2 refuses, with and without a declared length, cancellation, each version's own deadline and logs without content; `cargo nextest run -p acorn-cli serve::assistant`
- Handoff: The prompt says that documents and earlier turns are data, that the model has no tools and that it should admit when it does not know. Fence each document with a marker that occurs in none of them. Give each route its own body limit in both `has_bounded_length` and `read`, and its own deadline in `Assistant::chat`. `DISCARD_LIMIT` is twice version 1's body limit and must follow the larger limit. Give version 2 its own `InstalledAgent`, and with it four places of its own, and report `InferenceFinishReason::Length` as the cut-off error from AOA-02. Raise the installed agents' `TIMEOUT` to 1,800 seconds. It is only a backstop: when a deadline passes, the service drops the request, which stops the agent, so version 1 still ends at 60 seconds. Check both. A busy session never expires, so sessions need no change. Until AOA-05 and AOA-06 land, refuse `output` and research sessions with `invalid_request`. Mark AOA-05, AOA-06 and AOA-08 ready.

## AOA-05 — Return data that fits the caller's schema

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-04
- Exact write set: `Cargo.lock`, `crates/acorn-assistant/Cargo.toml`, `crates/acorn-assistant/contract/conformance.mjs`, `crates/acorn-assistant/src/lib.rs`, `crates/acorn-assistant/src/fixture/mod.rs`, `crates/acorn-assistant/src/fixture/tests.rs`, `crates/acorn-assistant/src/output/mod.rs` (new), `crates/acorn-assistant/src/output/tests.rs` (new), `crates/acorn-assistant/src/profile/mod.rs`, `crates/acorn-assistant/src/profile/tests.rs`, `crates/acorn-assistant/src/server/mod.rs`, `crates/acorn-assistant/src/server/tests.rs`, `crates/acorn-assistant/src/util/constants/`
- Primary integration lock: assistant service crate
- Outcome: A general request with `output.schema` returns `data` that passes that schema, or a clear error.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`, covering a remote `$ref`, a costly pattern, an oversized schema, fenced JSON, JSON after text that holds braces, a wrong type, a non-object schema, and `data` at and one byte over a default and a raised `dataBytes`; the version 2 conformance suite; `make check-dependencies`
- Handoff: Make `jsonschema` an optional dependency of the `server` feature, without default features. The fixture returns the first entry of the schema's `examples`, or `output_invalid` when it has none. OpenAI's JSON mode returns only objects, so do not request it for a schema that allows other types. The search for JSON inside other text looks for an object too, so read a reply of another type only when it is the whole text or a whole code fence.

## AOA-06 — Answer from documents with checked quotes

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-04
- Exact write set: `crates/acorn-assistant/assets/prompts/research.prompt` (new), `crates/acorn-assistant/contract/conformance.mjs`, `crates/acorn-assistant/src/lib.rs`, `crates/acorn-assistant/src/fixture/mod.rs`, `crates/acorn-assistant/src/fixture/tests.rs`, `crates/acorn-assistant/src/profile/mod.rs`, `crates/acorn-assistant/src/profile/tests.rs`, `crates/acorn-assistant/src/research/mod.rs` (new), `crates/acorn-assistant/src/research/tests.rs` (new), `crates/acorn-assistant/src/server/mod.rs`, `crates/acorn-assistant/src/server/tests.rs`, `crates/acorn-assistant/src/util/constants/`
- Primary integration lock: assistant service crate
- Outcome: Research profiles run `answer`, `summarize` and `gaps`, and return only quotes found in the documents sent.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`, covering quotes across line breaks, non-ASCII text, a quote from the wrong document, an invented quote, duplicates and an out-of-range index; the version 2 conformance suite
- Handoff: Keep the quote check free of I/O. Serialize with AOA-05, which edits the same files. Refuse `claims` and `metadata` with `invalid_request` until AOA-07. Mark AOA-07 ready.

## AOA-07 — Extract claims and metadata suggestions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-06
- Exact write set: `crates/acorn-assistant/assets/prompts/research.prompt`, `crates/acorn-assistant/contract/conformance.mjs`, `crates/acorn-assistant/src/fixture/mod.rs`, `crates/acorn-assistant/src/fixture/tests.rs`, `crates/acorn-assistant/src/profile/mod.rs`, `crates/acorn-assistant/src/profile/tests.rs`, `crates/acorn-assistant/src/research/mod.rs`, `crates/acorn-assistant/src/research/tests.rs`, `crates/acorn-assistant/src/server/mod.rs`, `crates/acorn-assistant/src/server/tests.rs`, `crates/acorn-assistant/src/util/constants/`
- Primary integration lock: assistant service crate
- Outcome: The `claims` and `metadata` tasks return typed items that each have at least one checked quote.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`, covering an unknown kind, an item without evidence, an identifier missing from its quote and more than 64 items; the version 2 conformance suite
- Handoff: After dropping citations, renumber the indexes that items use. Mark AOA-09 ready when AOA-05 is also done.

## AOA-08 — Turn on profiles from the command line

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-04
- Exact write set: `crates/acorn-assistant/src/config/mod.rs`, `crates/acorn-assistant/src/config/tests.rs`, `crates/acorn-cli/src/cli/arguments/mod.rs`, `crates/acorn-cli/src/cli/mod.rs`, `crates/acorn-cli/src/cli/tests/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/tests.rs`, `CommandLineHelp.md`, `completions/`
- Primary integration lock: CLI syntax and generated help
- Outcome: `acorn serve assistant --profile general --profile research` serves those profiles without a configuration file.
- Focused validation: `cargo nextest run -p acorn-cli serve_assistant`, `cargo nextest run -p acorn-assistant --features server config`; `make help-cli completions && make check-completions`
- Handoff: As with other flags, `--profile` replaces the configured set. A name uses its configured definition if there is one, then the built-in `general` or `research`; any other name is an error. Add the flag to the options that `--supervised` conflicts with.

## AOA-09 — Give apps a small client

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-05, AOA-07
- Exact write set: `crates/acorn-assistant/client/acorn-assistant.mjs` (new), `crates/acorn-assistant/client/acorn-assistant.test.mjs` (new), `crates/acorn-assistant/client/example.html` (new), `crates/acorn-assistant/client/browser-smoke.mjs` (new)
- Primary integration lock: assistant client module
- Outcome: An app can connect, ask, cancel and handle every error with one copied file, shown by a working example page on another origin.
- Focused validation: `node --test crates/acorn-assistant/client/acorn-assistant.test.mjs`; `cargo build --bin acorn && node crates/acorn-assistant/client/browser-smoke.mjs` in Chromium and WebKit over loopback, checking every task, no stored bearer, no cookie or referrer, and that HTML in a reply is shown as text
- Handoff: `connect({origin, access, profile})` returns the service and profile details without sending a message. `ask({message, documents, output, task, signal})` sends only after the app calls `allow()`, trims old turns to the contract limits, and adds a turn only after a good reply. Send with `credentials: "omit"`, `redirect: "error"`, `cache: "no-store"` and `referrerPolicy: "no-referrer"`. Wait a little longer than the profile's `deadline_ms` before giving up. Clear the session and permission on `401` or changed `provenance`. Never store a bearer. Start the fixture service with `crates/acorn-web/scripts/assistant-service.mjs`.

## AOA-10 — Publish the developer guide

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-08, AOA-09
- Exact write set: `docs/src/packages/acorn-assistant.md` (new), `docs/src/packages/README.md`, `docs/src/SUMMARY.md`, `docs/src/cli-reference/commands/serve.md`, `crates/acorn-assistant/README.md`, `ARCHITECTURE.md`, `README.md`, `CHANGELOG.md`
- Primary integration lock: Documentation generation
- Outcome: A developer can connect a page by following one guide, from starting the service to handling errors.
- Focused validation: Follow the guide from a clean folder with the fixture provider; build the book; check every command and JSON example against the current binary
- Handoff: Cover origins, programs that send none, the bearer, a profile's limits, one session for each request at a time, consent, a content security policy's `connect-src`, Chrome's local network prompt, Safari, an HTTPS proxy for a shared server, whose read timeout must be longer than the profile's deadline, quota use, the length of replies, and what a checked quote does and does not prove. Say that `docs/src/learn/oakley-replies.md` describes version 1 only. For an installed agent, repeat that Codex starts the MCP servers in its owner's configuration, and that the service discards a reply when the agent reports using a tool.

## AOA-11 — Try it with real models

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: AOA-10; a host with Ollama and `llama3.1:8b`; one signed-in agent or hosted model that the owner allows for this test
- Exact write set: `crates/acorn-assistant/contract/acceptance.md` (new)
- Primary integration lock: assistant service boundary
- Outcome: A record shows how each profile and task behaves with one local and one stronger model.
- Focused validation: Run the example page on five public documents, including one with hidden instructions; record valid schema replies, quotes kept and dropped, items checked by a person, and the time per task
- Handoff: The version 1 record in `crates/acorn-web/assistant/acceptance.md` shows the format and the `ACORN_ASSISTANT_*` variables for a live run. Copilot, Claude and Codex have answered version 1 on Windows. Count replies cut off at the token bound and replies that reach the deadline, and record the longest `data` each model returned. Try one request of more than 2 minutes in Chromium, Firefox and WebKit, because a browser can have a limit of its own. Report weak results as they are and open a bounded repair phase for a defect. When this passes, retire the plan as the `planning` skill describes.
