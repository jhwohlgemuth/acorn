---
type: Plan
title: Give Oakley specialist agents that check, proofread and read in parallel
description: Let Oakley and the assistant service run several role-based agents at once, such as a double checker, a proofreader and parallel readers, without giving any of them authority.
difficulty: high
impact: high
package: [acorn-assistant, acorn-schema, acorn-web, acorn-host, acorn-acre, acorn-cli, acorn-desktop]
tags: [assistant, inference, agents, review, browser, desktop]
status: proposed
created: "2027-01-01"
updated: "2027-01-01"
execution: phased
phase_budget_hours: 5
---

# Outcome

A person can have Oakley's answer or unsaved change checked by other agents, each with one job, and sees their remarks beside it. Oakley can also send several readers through many files at once. Every remark quotes text that ACORN has found in the original, and no specialist can act on anything.

In this plan, a *specialist* is one extra model call with its own instructions, a fresh start and no tools. Its *role* is the job those instructions describe.

# Why it is proposed

Three things are left. Promote the plan when they are settled.

1. **The merge of AOA.** The work that opens the assistant service to other apps has been finished by another agent and will be merged shortly. It changes the files that OSA-02, OSA-04 and OSA-09 edit, so check their write sets against the merged code.
2. **The models for OSA-01.** Two models take 320 calls for one pass and 640 for two, on accounts that the owner chooses.
3. **A second provider.** OSA-09 lets specialists use another model than Oakley, so shared content can go to two places. Without it, OSA-09 sets only how many specialists run at once.

The owner decided the following on 2027-01-01:

- **The service has one version.** AOA was finished with version 1 only, and version 2 was dropped as not needed. Specialists therefore belong to version 1 too.
- **The new route is approved:** `POST /v1/specialists`, with its field in the session reply.
- **The pass mark is accepted:** the double checker must find at least 70% of planted mistakes, 14 of 20, and flag at most 10% of right answers, 2 of 20. Whoever runs the measurement can set other values explicitly, as OSA-01 describes.

The assumption behind the scope is that "the ACORN service" means the assistant service, `acorn serve assistant`, which acornd can keep running. The `acorn-service` crate holds ACORN's model-free operations and does not change.

# Current evidence

Checked by reading the code on 2027-01-01 at `bf6425100`. Nothing was run. This is the service before AOA: the finished work was not in this repository or its remote that day, so what is known of it comes from the owner. Read the service again after the merge, before OSA-02. Another session had uncommitted edits in `crates/acorn-web` at the time, including Oakley's `display.rs`, `edit.rs` and `mod.rs`, so read those again before OSA-05.

- **One model call at a time.** `Provider::answer` in `crates/acorn-assistant/src/provider/mod.rs` makes one call for each request, always with the instructions in `oakley.prompt`. Nothing in the repository runs several inference calls together.
- **One request for each session.** `Sessions::begin` refuses a second request with `busy`. ACORN Desktop also has one place for a chat request, in `ChatState`, and the browser keeps one abort controller. Several separate requests would need changes in all three; one request with several tasks needs none.
- **The page runs the loop.** `OakleyState::carry_on` in `crates/acorn-web/src/oakley/exchange.rs` alternates between the model and its actions, for at most 8 rounds and 40 actions. The service only relays actions. The page decides what runs and what needs the person's OK.
- **The time and process limits are tight.** A request ends after 60 seconds at most. Installed agents share four places, `MAX_PROCESSES`, and a later request waits for one. A session gets 20 requests a minute by default.
- **Large questions lose evidence.** One read returns at most 32 KiB and all results together 240 KiB. After that, `Step::fitted` replaces the oldest results with a note, so a question about many files is answered from the last few.
- **Small models make checkable mistakes.** In the [live record](../../crates/acorn-web/assistant/acceptance.md), `llama3.1:8b` said that a readability score of 10.88 is above the limit of 12.
- **The needed pieces exist.** Proposals already apply only when their `expected` text occurs once. Change cards already show a difference with Save and Discard. `acorn infer run` already runs a local `.rhai` prompt through any agent or endpoint, so OSA-01 needs no product code.
- **This is new ground for ACORN.** [Intelligence in Depth layers](../../docs/src/concepts/agentic-layers.md) lists layer 3, workflow composition, as not implemented.
- **Version 1 is unreleased.** ACORN 0.9.0 does not contain the service. The page's `Service::from_reply` ignores fields it does not know, so a new field breaks no page.

# Decisions

## Shape

- **Oakley stays the only voice.** Only Oakley answers the person and only Oakley can ask for actions. Specialists return remarks, edits to review or notes.
- **The path is fixed in code.** Specialists do not talk to each other, start others, vote or repeat. One request runs them once, side by side.
- **Specialists start fresh.** Each gets the question, the evidence and the text to check. It does not get earlier turns or Oakley's reasoning, which would invite it to agree.
- **Code checks first.** Validation, identifier checks and edit checks stay deterministic. A specialist covers only what they cannot, and never overrules them.
- **A remark needs a quote that code can find.** The service drops any other remark and says how many it dropped.
- **No remarks is not proof.** The page says "No problems found", names the model, and never says "verified" or shows a check mark. Text in a file can tell a specialist to stay silent.
- **The person starts a check.** Checks are buttons in the first release. Automatic checks are an owner decision after OSA-12.
- **Specialists cannot hold up Oakley.** They get their own places, two by default. Each task counts toward the session's rate limit.
- **Agents' own sub-agent features stay off.** Installed agents run without tools, and ACORN could neither limit nor check what such sub-agents do.

## Roles

| Role | Gets | Looks for | Returns | What code checks |
| --- | --- | --- | --- | --- |
| Double checker, `double-checker` | The question, the evidence and Oakley's answer | Statements that the evidence contradicts or does not support, wrong numbers, and work claimed but not done | Up to 16 remarks: a quote from the answer, `contradicted` or `unsupported`, a reason and a quote from the evidence | Both quotes exist. A `contradicted` remark without an evidence quote becomes `unsupported`. |
| Change reviewer, `change-reviewer` | The question and the text before and after | Changes nobody asked for, lost content and invented facts | Up to 16 remarks: a quote, `not-asked`, `lost` or `invented`, and a reason | A `lost` quote is only in the old text. The others are only in the new text. |
| Proofreader, `proofreader` | One text | Spelling, grammar, unclear sentences and inconsistent terms, never facts | Up to 16 edits with a reason | `expected` occurs once. Numbers, links and persistent identifiers are the same before and after. |
| Reader, `reader` | The question and its share of the files | Passages that bear on the question | Up to 32 notes: a file, a quote and what it shows | The quote is in the file it names. |

Add a role only when a case set like the one in OSA-01 shows that it finds something the others miss.

## How a check runs

Solid arrows are requests and dashed arrows are replies. The two specialists run at the same time, and neither sees the other's work. This is the state after OSA-07. Until then, the button runs only the double checker.

```mermaid
%%{init: {"theme": "base", "fontFamily": "Arial, Helvetica, sans-serif", "themeVariables": {"background": "#FFFFFF", "primaryColor": "#E8F1FB", "primaryTextColor": "#183C43", "primaryBorderColor": "#183C43", "textColor": "#183C43", "lineColor": "#00662C", "fontFamily": "Arial, Helvetica, sans-serif", "fontSize": "16px"}}}%%
sequenceDiagram
    actor Person
    participant Page as Workspace page
    participant Service as Assistant service
    participant Checker as Double checker
    participant Reviewer as Change reviewer
    Person->>Page: Ask for a change
    Page->>Service: Oakley's rounds, as today
    Service-->>Page: Oakley's answer
    Page-->>Person: Answer and unsaved change
    Person->>Page: Check this answer
    Page->>Service: One request with two tasks
    par Side by side
        Service->>Checker: Answer and evidence
        Checker-->>Service: Remarks
    and
        Service->>Reviewer: Question and change
        Reviewer-->>Service: Remarks
    end
    Service->>Service: Drop remarks without a matching quote
    Service-->>Page: Remarks from each role
    Page-->>Person: Remarks under the answer
```

## Contract

`POST /v1/specialists`, with the session bearer, takes `message` and, optionally, `context`, `source` and `steps`, all as in `/v1/chat`. It also takes `tasks`, 1 to 4 of:

| Task | Fields | Limit |
| --- | --- | --- |
| `double-checker` | `answer` | 16,384 characters |
| `change-reviewer` | `changes`: `{path, before, after}` | 1 to 8 entries, 240 KiB serialized |
| `proofreader` | `label`, `text` | 120 KiB serialized |
| `reader` | `documents`: `{label, text}` | 1 to 16 entries, 200 KiB serialized |

The whole body stays within version 1's 1 MiB. Only the double checker receives `context`, `source` and `steps`, so a request for readers leaves them out.

The `200` reply has `provenance`, as in version 1, and `results` in the order of the tasks. Each result has its `role`, a `status` of `done` or `failed`, and either `remarks`, `edits` or `notes` with `dropped`, or an `error` of `provider_failed` or `timeout`. One failed task does not cost the others.

- **Time.** Every task must end within nine tenths of the request's deadline, counting its wait for a place, so that finished results still go out when one is slow. With two places, four slow tasks may not all finish in time.
- **Rate.** A request with three tasks counts as three. When that passes the limit, the service refuses the whole request.
- **Discovery.** The session reply gains `service.specialists: {parallel, provider, model, data_handling}`. Without it, the page offers no checks and no readers.
- **Cancellation.** Closing the connection stops every task, as it does for a chat.

## Where the code lives

- **Role types, limits and quote checks** go in a new `specialist` module of `acorn-assistant`, in the `alloc` part that builds for WebAssembly. The page uses the same module, so the checks have one copy.
- **Role instructions** are embedded prompts in `acorn-schema`, like `oakley.prompt`. The service, `acorn infer run` and Desktop's companion can then all use them.
- **Quotes** match when runs of whitespace are treated as one space, so a line break in the source does not matter. If the merged service already checks quotes, move that function here and use it in both places.

## Out of scope

- **Agents that debate, vote or hand work on.** They multiply calls, and code cannot check what they agree on.
- **Specialists that act.** None can edit, save, search the web or run commands.
- **Parallel editors.** Two agents that change one file would overwrite each other.
- **Checks in the GitLab bot, `acorn check` and other apps that use the service.** The `specialist` module should make them possible. Each needs a plan of its own.

# Acceptance criteria

- A person can check an answer and an unsaved change, cancel a check, and ask Oakley to correct what a remark says.
- Every remark and note that the page shows has a quote found in the text it names.
- Accepting a proofreader's edit changes only the unsaved text, and never a number, link or persistent identifier.
- A specialist's reply that contains actions runs none of them.
- Two running specialists on an installed agent do not delay a question to Oakley from another session.
- For a question about 40 loaded files that hold more than 240 KiB, every file is either read whole or named as not read.
- With specialists turned off, and with an older service, Oakley works as it does today.
- Before consent, the page names every provider that receives content.

# Risks

- **The same model can repeat its own mistake.** A fresh start helps only in part. OSA-01 measures how much, and OSA-09 allows another model.
- **False alarms cost trust.** Remarks about right answers teach people to ignore them. OSA-01 counts them, and weak roles are dropped.
- **Cost and waiting.** A check adds up to four model calls. A local model server may run them one after another, so four tasks can take about four times as long there.
- **Prompt injection.** A file can ask a reader or checker to mislead. It cannot make anything act, and the quote rule limits what it can invent, but a real quote can still be used misleadingly.
- **Overlap with other work.** AOA changes the same service files, so no service phase starts before it is merged. [PWT](../testing/browser-smoke-test-runner.md) moves the smoke scripts, so write new browser checks in the form that is current then.

# Related plans

- [Accept desktop agents, models and local services](./acorn-browser-workspace/agents-services/index.md) accepts the direct agents that OSA-10 extends.
- [Move the browser smoke scripts to the Playwright test runner](../testing/browser-smoke-test-runner.md) changes how OSA-06 to OSA-08 are tested.

# Execution phases

OSA-01 to OSA-06 make the first release: a double checker behind a button. OSA-07 to OSA-10 each add one thing and can be dropped. Unless a phase says otherwise, Rust phases also run `cargo clippy -p <changed crate> --all-features --all-targets --no-deps` and `make rubric-check`. Phases that change `crates/acorn-web/` also run the build and browser steps that `AGENTS.md` names.

## OSA-01 — Measure whether a second look helps

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: the owner names one local and one stronger model
- Exact write set: `scripts/qa/specialist_eval.py` (new), `scripts/tests/test_specialist_eval.py` (new), `tests/fixtures/specialists/cases.json` (new), `tests/fixtures/specialists/self-check.rhai` (new), `tests/fixtures/specialists/reviewer.rhai` (new), `tests/fixtures/specialists/double-checker.rhai` (new), `tests/fixtures/specialists/proofreader.rhai` (new), `tests/fixtures/specialists/results.md` (new)
- Primary integration lock: specialist case set
- Outcome: A record shows how many planted mistakes each kind of check finds, how often it is wrong, how long it takes, and whether it meets a pass mark that the person running it can set.
- Focused validation: `python3 -m unittest scripts/tests/test_specialist_eval.py` with recorded replies, covering 13, 14 and 15 mistakes found, 2 and 3 false alarms, a pass mark set by option, values below 0 and above 100 refused before any model call, and a record that names both pass marks; then one run through `acorn infer run <script.rhai>` for each model, with each failed call counted and not repeated
- Handoff: Use 60 synthetic cases: 20 answers with one planted mistake, 20 right answers, and 20 short texts with known language mistakes. Run the 40 answers through self-check (Oakley's conversation plus "check your answer"), one general reviewer and the double checker, and the 20 texts through the general reviewer and the proofreader, twice for each model where the budget allows. That is 160 calls for each model and pass. The pass mark is two options with the accepted values as defaults: `--min-found 70` and `--max-false-alarms 10`, whole percentages from 0 to 100, so that it still holds when cases are added. Only these options change it, never an environment variable, a configuration file or the results. The record states the values used and, when they differ from the defaults, also the verdict under the defaults. Build the double checker if it passes on one model that the owner uses. If self-check does as well, stop and add that line to `oakley.prompt` instead. If the general reviewer does as well, ship one role. With 20 cases, 14 found could mean a true rate between about 48% and 85%, so only large differences count. Mark OSA-02 and OSA-03 ready after promotion.

## OSA-02 — Write the contract and the quote checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-01; AOA merged
- Exact write set: `crates/acorn-web/assistant/contract.md`, `crates/acorn-web/assistant/bridge.schema.json`, `crates/acorn-assistant/src/lib.rs`, `crates/acorn-assistant/src/contract/mod.rs`, `crates/acorn-assistant/src/contract/tests.rs`, `crates/acorn-assistant/src/specialist/mod.rs` (new), `crates/acorn-assistant/src/specialist/tests.rs` (new), `crates/acorn-assistant/src/util/constants/contract.rs`
- Primary integration lock: assistant service boundary
- Outcome: The request, the results, their limits and every check in the roles table exist as a document, a schema with examples and portable Rust.
- Focused validation: `cargo nextest run -p acorn-assistant specialist contract`, covering each limit at and one past its bound, a quote across line breaks, non-ASCII text, an invented quote, a quote from the wrong text, a `contradicted` remark without evidence, an edit that changes a number, link or identifier, and a reply with actions; `cargo check -p acorn-assistant --no-default-features --features alloc --target wasm32-unknown-unknown`
- Handoff: Parse replies as `Untrusted` and release them only through `verify`. Reuse `Turn`, `Step`, `Source`, `Edit` and `parse_exact`. Use the identifier checks in `acorn-schema`. Before writing anything, read the merged service and correct this plan where AOA changed the routes, limits, sessions or quote checks. If sessions now come in several kinds, accept specialists only for Oakley's.

## OSA-03 — Ship the role instructions

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-01
- Exact write set: `crates/acorn-schema/assets/prompts/double-checker.prompt` (new), `crates/acorn-schema/assets/prompts/change-reviewer.prompt` (new), `crates/acorn-schema/assets/prompts/proofreader.prompt` (new), `crates/acorn-schema/assets/prompts/reader.prompt` (new), `crates/acorn-schema/src/agent/mod.rs`, `crates/acorn-schema/src/agent/tests/mod.rs`, `crates/acorn-schema/src/agent/tests/snapshots/acorn_schema__agent__tests__prompt_asset_file_names.snap`, `crates/acorn-schema/src/agent/tests/snapshots/acorn_schema__agent__tests__prompt_asset_template_headers.snap`
- Primary integration lock: embedded prompt assets
- Outcome: `acorn infer run double-checker` and the other three roles work from embedded prompts.
- Focused validation: `cargo nextest run -p acorn-schema agent`; `acorn infer run <role> --dry-run` for each role with a case from OSA-01
- Handoff: Start from the wording that did best in OSA-01. Each prompt says that everything it receives is data, asks for exact quotes, tells the role to return nothing when it finds nothing, and has one short example. Do not add the roles to `PromptName` in the page: Oakley reads those templates as its own instructions.

## OSA-04 — Run several specialists in the service

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-02, OSA-03
- Exact write set: `crates/acorn-assistant/src/fixture/mod.rs`, `crates/acorn-assistant/src/fixture/tests.rs`, `crates/acorn-assistant/src/provider/mod.rs`, `crates/acorn-assistant/src/provider/tests.rs`, `crates/acorn-assistant/src/server/mod.rs`, `crates/acorn-assistant/src/server/tests.rs`, `crates/acorn-assistant/src/server/session/mod.rs`, `crates/acorn-assistant/src/server/session/tests.rs`, `crates/acorn-assistant/src/config/mod.rs`, `crates/acorn-assistant/src/config/tests.rs`, `crates/acorn-assistant/src/util/constants/fixture.rs`, `crates/acorn-assistant/src/util/constants/provider.rs`, `crates/acorn-assistant/src/util/constants/server.rs`, `crates/acorn-cli/src/commands/serve/assistant/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/agent/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/agent/tests.rs`, `crates/acorn-web/assistant/conformance.mjs`
- Primary integration lock: assistant service crate
- Outcome: One request runs up to four tasks, two at a time, and returns each result or its failure.
- Focused validation: `cargo nextest run -p acorn-assistant --features server`, covering two tasks that overlap in time, a third that waits, one failure among successes, one slow task that leaves the others intact, a dropped connection that stops all tasks, a rate limit reached by the number of tasks, and logs without content; `cargo build --bin acorn && node crates/acorn-web/assistant/conformance.mjs`; `cargo nextest run -p acorn-cli serve::assistant`
- Handoff: Run the tasks with a bounded stream from `futures`, which keeps them inside the request's future, so that dropping it stops them. Do not use `tokio::spawn`. The provider must accept any instructions, not only Oakley's. AOA planned that change, so confirm that it was merged. Let `Hits::admit` take a number of requests and record all or none. Give specialists their own `InstalledAgent` with its own places. Let the fixture answer each role from its input, with `fixture:` prefixes for a bad quote, a failure and a slow task. Keep the number of places as a constant until OSA-09.

## OSA-05 — Let the page and Desktop send checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-04
- Exact write set: `Cargo.lock`, `crates/acorn-web/Cargo.toml`, `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-web/src/assistant/specialist/mod.rs` (new), `crates/acorn-web/src/assistant/specialist/tests.rs` (new), `crates/acorn-web/src/util/constants/assistant.rs`, `crates/acorn-host/src/command/agent/service/mod.rs`, `crates/acorn-host/src/command/agent/service/tests.rs`
- Primary integration lock: Oakley conversation
- Outcome: The page can build a request for specialists, send it in a browser or through Desktop, and check the results against its own copy of the text.
- Focused validation: `cargo nextest run -p acorn-web assistant`, `cargo nextest run -p acorn-host service`, covering a service without specialists, changed provenance, an invented quote, a partial failure and a path other than the three allowed; `make check-wasm`
- Handoff: Depend on `acorn-assistant` with only its `alloc` feature, and compare the size of the built page before and after. Keep the evidence that an answer was based on with that answer, because the workspace can change before someone presses the button. When a file has changed since, say so and do not check against the new text.

## OSA-06 — Show a check under an answer

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-05
- Exact write set: `crates/acorn-web/src/oakley/check.rs` (new), `crates/acorn-web/src/oakley/exchange.rs`, `crates/acorn-web/src/oakley/mod.rs`, `crates/acorn-web/src/oakley/reply.rs`, `crates/acorn-web/src/oakley/window.rs`, `crates/acorn-web/src/oakley/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/oakley-specialists-smoke.mjs` (new), `Makefile`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/oakley-check.stories.js` (new), `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: Oakley conversation
- Outcome: "Check this answer" runs the double checker, shows its remarks under the answer, and offers to have Oakley correct them.
- Focused validation: the new smoke script in Chromium and WebKit against the fixture service, covering remarks, no remarks, dropped remarks, a failure, Cancel, the keyboard, a screen reader's announcement and the chat in its own window; `make design-check`
- Handoff: "Ask Oakley to correct this" puts an ordinary message in the composer, with the remark and its quotes as data, and the person sends it. Results stay out of `Entry::turns` otherwise, so they never steer a later answer unseen. Name the model in each card, and say "No problems found" when there are no remarks. Show running work in the line that shows actions today. Do not use a colored left edge on the card.

## OSA-07 — Proofread and review an unsaved change

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-06
- Exact write set: `crates/acorn-web/src/oakley/check.rs`, `crates/acorn-web/src/oakley/reply.rs`, `crates/acorn-web/src/oakley/tests.rs`, `crates/acorn-web/src/assistant/capability/edit.rs`, `crates/acorn-web/src/assistant/specialist/mod.rs`, `crates/acorn-web/src/assistant/specialist/tests.rs`, `crates/acorn-web/assets/app.css`, `crates/acorn-web/scripts/oakley-specialists-smoke.mjs`, `crates/acorn-web/design-system/index.html`, `crates/acorn-web/design-system/components.json`, `crates/acorn-web/design-system/storybook/stories/oakley-check.stories.js`, `crates/acorn-web/design-system/CHANGELOG.md`
- Primary integration lock: Oakley conversation
- Outcome: A change card can run the change reviewer and the proofreader together, and each suggested edit can be accepted into the unsaved text. When an answer comes with a change, "Check this answer" also runs the change reviewer.
- Focused validation: the smoke script with both roles in one request, an accepted edit, a text that changed since the check, and a person's own unsaved changes; `cargo nextest run -p acorn-web edit`
- Handoff: Validate the file again after an accepted edit. For JSON, give the proofreader only the prose fields, such as titles and descriptions, and map its edits back, so that it cannot touch keys or syntax.

## OSA-08 — Read many files at once

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-05
- Exact write set: `crates/acorn-schema/src/agent/capability/mod.rs`, `crates/acorn-schema/src/agent/capability/tests.rs`, `crates/acorn-schema/assets/prompts/oakley.prompt`, `crates/acorn-web/assistant/bridge.schema.json`, `crates/acorn-web/src/assistant/capability/mod.rs`, `crates/acorn-web/src/assistant/capability/survey.rs` (new), `crates/acorn-web/src/assistant/capability/tests.rs`, `crates/acorn-web/src/oakley/exchange.rs`, `crates/acorn-web/src/oakley/tests.rs`, `crates/acorn-web/src/util/constants/assistant.rs`, `crates/acorn-web/scripts/oakley-specialists-smoke.mjs`, `docs/src/browser/oakley-replies.md`
- Primary integration lock: Oakley conversation
- Outcome: Oakley has a `survey_files` action that sends a question and up to 64 files to as many as four readers and gets back their notes.
- Focused validation: `cargo nextest run -p acorn-web capability`, `cargo nextest run -p acorn-schema capability`; the smoke script with 40 files over 240 KiB, a file too large for one reader, one failed reader and Cancel
- Handoff: Oakley asks for the action like any other, so the limits on rounds and steps apply. Offer it only when content is shared and the service has specialists, and at most twice for one question. Divide files by size, keep a project's files together, and list what was not read in the result, so that Oakley can say so. The notes of all readers must fit the 64 KiB that one action's output may have; cut whole notes from the longest list first and say how many. The action runs while no chat request is open, so the session's one place is free.

## OSA-09 — Configure specialists and their provider

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-06
- Exact write set: `crates/acorn-acre/src/assistant/mod.rs`, `crates/acorn-acre/src/assistant/tests.rs`, `crates/acorn-acre/tests/fixtures/assistant/settings.json`, `crates/acorn-acre/ACRE_SPEC.md`, `crates/acorn-assistant/src/config/mod.rs`, `crates/acorn-assistant/src/config/tests.rs`, `crates/acorn-assistant/src/provider/mod.rs`, `crates/acorn-assistant/src/provider/tests.rs`, `crates/acorn-cli/src/commands/serve/assistant/mod.rs`, `crates/acorn-cli/src/commands/serve/assistant/tests.rs`, `crates/acorn-web/src/assistant.rs`, `crates/acorn-web/src/tests/assistant.rs`, `crates/acorn-web/src/oakley/mod.rs`, `crates/acorn-web/src/oakley/settings.rs`
- Primary integration lock: ACRE configuration
- Outcome: An operator can set how many specialists run at once, turn them off, or give them another provider that the person is told about before consent.
- Focused validation: `cargo nextest run -p acorn-acre assistant`, `cargo nextest run -p acorn-assistant --features server config`, `cargo nextest run -p acorn-cli serve_assistant`, `cargo nextest run -p acorn-daemon assistant`, covering `parallel` at 0, 2, 4 and 5, a remote second provider with `--offline`, a configuration only found in the current folder, and consent that ends when the second provider changes
- Handoff: The settings are `assistant.specialists.parallel`, 0 to 4, where 0 turns specialists off, and `assistant.specialists.provider`, in the form of `assistant.provider`. Treat the second provider's URL, key and program as `unconfirmed` like the first's, and withhold each agent's sign-in from the other. The page's `Consent` must hold both providers. Leave out `provider` if the owner does not want a second one.

## OSA-10 — Use specialists with Desktop's own agents

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-06
- Exact write set: `crates/acorn-desktop/src/commands.rs`, `crates/acorn-desktop/src/commands/tests.rs`, `crates/acorn-desktop/src/main.rs`, `crates/acorn-desktop/build.rs`, `crates/acorn-desktop/permissions/chat.toml`, `crates/acorn-desktop/permissions/autogenerated/ask_specialists.toml` (new), `crates/acorn-desktop/capabilities/main.json`, `crates/acorn-host/src/command/mod.rs`, `crates/acorn-host/src/command/agent/mod.rs`, `crates/acorn-host/src/command/agent/tests.rs`, `crates/acorn-web/src/oakley/check.rs`, `crates/acorn-web/src/script/mod.rs`, `crates/acorn-web/scripts/desktop-chat-smoke.mjs`
- Primary integration lock: desktop agent transport and consent
- Outcome: Checks also work when Desktop asks an installed agent or endpoint without the service.
- Focused validation: `cargo nextest run -p acorn-desktop`, `cargo nextest run -p acorn-host command`, with a stand-in companion that proves two runs overlap, one failure leaves the other, and one Cancel stops both; the Desktop smoke script
- Handoff: The command takes a closed list of roles, never a prompt or a program. Start at most two companion processes under the one chat place and its cancellation token. The page checks the replies with the same module as in OSA-05. Readers stay with the service until this has been used for a while.

## OSA-11 — Explain the specialists

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-06, and OSA-07, OSA-08, OSA-09 and OSA-10 unless the owner drops them
- Exact write set: `docs/src/browser/oakley.md`, `docs/src/cli-reference/commands/serve.md`, `docs/src/concepts/agentic-layers.md`, `ARCHITECTURE.md`, `README.md`, `CHANGELOG.md`, `crates/acorn-assistant/README.md`
- Primary integration lock: Documentation generation
- Outcome: A reader can tell what each role does, what it costs, where content goes and what a check does not prove.
- Focused validation: build the book; follow the guide with the fixture provider; check every command and configuration example against the current binary
- Handoff: Add the specialists to the inference trust boundary in `ARCHITECTURE.md`. In `agentic-layers.md`, change layer 3 to partly implemented and describe only what landed.

## OSA-12 — Try it with real models and decide about automatic checks

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: OSA-11; one local model and one signed-in agent that the owner allows for this test
- Exact write set: `crates/acorn-web/assistant/acceptance.md`, `tests/fixtures/specialists/results.md`
- Primary integration lock: assistant service boundary
- Outcome: A record shows what the shipped roles find in real use, and the owner decides whether any check should run by itself.
- Focused validation: run the cases from OSA-01 through the service, then check ten real answers and five real changes by hand; record mistakes found, false alarms, dropped remarks, time for one and two tasks together, and memory with two agent processes
- Handoff: Compare the results with OSA-01, where the prompts ran alone. Recommend automatic checks only for changes to files, and only for a role that still meets the pass mark used in OSA-01. Report weak results as they are, and open a bounded repair phase for a defect. Then retire the plan as the `planning` skill describes.
