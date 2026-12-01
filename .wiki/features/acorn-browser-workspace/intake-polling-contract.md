# Approved reviewed remote intake polling

Owner approved implementation on November 30, 2026. This contract covers manual remote polling in ABW-51; actual network requests and queue admission still require in-app consent.

## Existing boundary

`crates/acorn-cli/src/commands/intake/mod.rs::run` calls `poll_jsonl_once`, `poll_once`, then repeatedly calls `process_next`. The worker consumes the shared durable queue, including work that predates that invocation. A desktop button invoking this command would therefore authorize more than the newly displayed remote items. The approved callback-delivery contract covers exact callback selections, not this polling/worker flow.

## Interaction

1. Select the configuration and existing operation database natively. Show the configured GitLab origin/project, source branches/paths and the distinction between inbox JSONL and note intake. Bind the protected credential to the exact GitLab origin/profile. Refuse offline requests before network access.
2. Require explicit consent to fetch one bounded snapshot of the displayed sources. This capture reads remote data without admitting records, running queue work, posting notes, changing branches or delivering callbacks. Retain exact revisions, note IDs and source hashes natively. Show unsupported or incomplete capture explicitly; no partial result can be admitted silently.
3. Present the captured item list, validation failures and intended local queue writes. Require a separate exact selection and admission consent. A versioned digest binds configuration bytes, database identity, source revisions and the selected item identities/content hashes. Refuse stale configuration, changed source identity, unknown items and already superseded plans before writes.
4. Admit only the retained selected records using existing durable duplicate detection and transactions. Return per-item receipts with admitted, unchanged or failed outcomes. Reuse the existing inspect/review/apply and callback-delivery workflows for later effects. Admission does not start the general worker or perform remote mutations.

Cancellation stops capture or admission and reports durable receipts for completed admissions; it never claims to undo committed records. Capture and preview use the existing native operation deadline and snapshot bounds. Any source exceeding those bounds is refused for this first implementation. No background polling, scheduler changes, automatic retry loop or daemon startup is added.

## Implementation boundaries

- Add opt-in capture/admission CLI modes without changing ordinary `intake run` defaults or the server worker.
- Extend the existing host/native intake adapters with retained snapshot authority and exact selection validation.
- Add a manual fetch, review and admit panel beside the existing remote JSONL and batch controls.
- Keep configured paths, credentials and captured remote authority native. The renderer receives redacted review metadata and submits only retained item IDs and explicit consent.
- Validate changed-config refusal, exact subset admission, duplicate handling, cancellation receipts and absence of unrelated queue claims using existing intake fixtures. Live target acceptance remains deferred.

## Approval basis

Repository `AGENTS.md` says to ask before a change that “would restructure command flow.” This adds a capture/admission path separating remote reads from durable admission and worker effects. The owner approved implementation on November 30; actual fetching and admission still require the separate in-app consent described above.

## Current implementation

The capture/admission capability now spans CLI `intake review sources/capture/admit`, a private retained host workspace, native source/credential authority and a shared Desktop panel. Source inspection does not open the queue. JSONL preparation and bounded note capture retain exact payloads; the renderer receives source metadata, revisions, content hashes and eligible/unsupported identities. Versioned review digests bind configuration bytes, canonical database device/inode, full source evidence and a 15-minute lifetime. Selection requires distinct captured eligible IDs and separate consent.

Capture requests use operation-local exact-origin GET authority, 4 MiB response bounds, no redirects and no anonymous fallback. Existing source limits remain: up to 500 records, 2 MiB decoded JSONL, a note date window of at most 31 days, 4 MiB retained capture and a 120-second native deadline. Provider failures or excess records refuse the capture; no partial capture can be admitted.

Admission rechecks configuration/database identity and exact selection, then uses `record_reviewed_intake` / `enqueue_reviewed_spec` transactions. It never invokes handlers, workers, cursors, remote mutations or callbacks. A private atomic receipt checkpoint precedes and follows each item. On interruption the host returns completed receipt checkpoints and marks the active item uncertain; it does not claim rollback. Ordinary `intake run` is unchanged. Native/live acceptance remains deferred.
