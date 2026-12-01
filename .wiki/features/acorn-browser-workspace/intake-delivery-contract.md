# Reviewed intake delivery contract

Before this change, ABW-51 had no reviewed desktop equivalent for `intake deliver`: the existing command processed ready callbacks from the durable queue until its work/failure limit without binding the set of callbacks to user consent. `intake run` also polls and processes remote work; it must remain a separate workflow. The owner approved implementation on November 30, 2026. This contract does not authorize sending real callbacks during implementation.

## Preview

Add an opt-in CLI preview over a native-selected original ACRE configuration and existing operation database. Preserve the ordinary CLI defaults. Inspection must not poll an inbox, claim a job, enqueue work, deliver a callback or initialize a missing database.

Return a bounded, versioned record of eligible callback IDs, submission/project identities, redacted destinations, payload summaries, payload hashes and exact destination hashes. Callback URLs may contain authentication material: complete URLs and payloads remain native, with only redacted review metadata crossing IPC. Each candidate records its durable state/revision. A digest binds the complete reviewed selection and configuration identity.

The desktop retains the selected native paths and opaque review generation. The user selects callbacks and reviews their destinations/content before separately confirming Send. Changes to the selection or configuration require a new preview. Never reuse a GitLab credential for a callback origin.

## Send the exact selection

Add an opt-in apply operation that accepts the review digest and exact selected callback IDs. Inside the existing queue transaction/lease policy, claim only matching reviewed records. Refuse a changed payload, destination, configuration or eligibility state before sending it. Matching previously delivered records return their durable receipt; unrelated or newly queued callbacks are never selected automatically.

Use the existing callback executor and its authorization/redirect policy. Process the reviewed selection in order, stop starting further callbacks after the first failure or cancellation, and return per-item delivered/failed/pending outcomes. Preserve durable receipts and retry policy. Cancellation cannot undo a completed POST; retry requires a fresh preview of remaining work. Do not claim whole-batch rollback or exactly-once delivery across network failures.

## Implementation boundaries

- Queue snapshot and exact-record claim: the existing operation queue and callback executor modules.
- Additive CLI preview/apply flags and dispatch: `crates/acorn-cli/src/commands/intake/mod.rs` and CLI argument/dispatch owners.
- Native-selected paths, opaque review state and bounded fixed companion invocation: the ABW-51 host/native intake adapters.
- Callback selection, redacted effect review, separate Send consent and durable outcomes: the desktop intake UI.

Keep callback delivery as one bounded implementation slice. Remote polling/run needs its own reviewed source/route/effect contract and must not be enabled by this approval.

## Validation and approval

Use existing queue/callback fixtures for read-only preview, stale configuration/payload/destination refusal, exact-selection claim, already-delivered replay, concurrent claims, cancellation/partial outcomes, redaction and zero network activity before Send. Do not contact real callbacks during implementation.

Repository `AGENTS.md` says to ask when a change “would restructure command flow.” This adds an explicit CLI preview/apply path and exact-selection queue claim. Approval authorizes that implementation; actual sends still require in-app review and consent.

## Implemented boundary — November 30

The additive CLI uses `--preview`, `--review`, `--sha256`, repeated `--callback-id` and `--yes`; `--receipts` reads outcomes without sending. Legacy online delivery keeps its defaults; explicit offline delivery refuses network writes. The first implementation supports SQLite, 64 ready callbacks and 128 KiB per stored payload. The desktop uses a dedicated protected Callback URL profile and exact HTTPS-origin validation, and requires native selection of both the original configuration and existing operation database. Successful attempt and reviewed receipt writes share one transaction. Interrupted desktop sends attempt a separate 15-second offline receipt query. Focused evidence: 29 queue/transport tests, two CLI selection tests, exact-origin credential checks, the 145-script catalog check and an offline real-CLI probe pass. The probe verifies unchanged database bytes, redaction, stale configuration/payload handling, missing-record outcomes and refusal to create a missing database. Native/CLI/host/library Clippy passes without source warnings. No live callback has been contacted; native dialog and real-destination acceptance remain deferred.
