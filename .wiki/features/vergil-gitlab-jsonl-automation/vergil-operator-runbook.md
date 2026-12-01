# Vergil operator runbook

Execute the BOT track first: BOT-01 → BOT-04 → BOT-05 → BOT-02, then BOT-06/07 and BOT-03 with their recorded dependencies. All PA integration is deferred until BOT-03. During BOT work, use the approved isolated GitLab target, database and package namespace. When callback-producing work begins, use only the approved test receiver with no Teams/email recipients; the receiver must retain exact payloads and delivery IDs and support the required recovery faults. Missing callback configuration is not a supported way to disable delivery once the provider/report worker is active.

Use the approved native ARM64 `acorn` binary, protected ACRE file, and service environment on Vergil. The protected environment supplies `CI_SERVER_HOST=code.ornl.gov`, a bot-scoped `GITLAB_TOKEN`, a persistent `ACORN_DATABASE_PATH`, and `POWER_AUTOMATE_INBOUND_SECRET` referenced by `variables.custom`; it supplies `POWER_AUTOMATE_CALLBACK_URL` when callbacks are enabled. Do not put their values in command arguments, source, or ordinary logs. Confirm `uname -m` is `aarch64` or `arm64` and record `acorn --version` with the pinned binary revision. Use one durable database for the bot and one-shot commands; stop the service before manually processing the same pilot inbox.

After BOT-01, BOT-04 starts the managed service with an isolated project ID and a first-boot ISO 8601 UTC cursor chosen before the first review event. Set `BOT_PROJECT_ID` to the BOT-01-approved isolated project. Use the [ACRE example](configuration-examples.md) only after replacing its project, folders and variable references with approved isolated values; omit the entire `options.powerAutomate` provider for the initial BOT-04 review-note polling boot. BOT-05 adds the approved isolated source and protected test-receiver configuration. The existing configuration namespace does not require a live Power Platform flow. On later restarts, retain the same database and omit `--after` so the durable event cursor controls the resume point. Keep the HTTP listener on Vergil loopback; the selected path uses GitLab polling and needs no public endpoint.

Run this foreground command in the service supervisor or a dedicated shell:

```sh
acorn serve bot "$BOT_PROJECT_ID" --config "$ACORN_CONFIG" --event-source poll \
  --bind 127.0.0.1:3000 --poll-interval 10 --after "$INITIAL_AFTER"
```

From a second shell on Vergil, check the running service:

```sh
curl -fsS http://127.0.0.1:3000/health
curl -fsS http://127.0.0.1:3000/ready
curl -fsS http://127.0.0.1:3000/state
```

After at least one polling interval, `/state` must show `poll_count` above zero and `last_error` absent. `/health` and `/ready` establish local liveness and operation-runtime readiness; the successful state poll establishes a GitLab review-event read. Check supervised restart, the retained cursor, and redacted logs. When BOT-05 has an approved isolated inbox, stop the bot before a one-shot intake check; `intake run --config` can admit records, remove exactly admitted inbox lines, and process review work including draft-MR creation, so use only the authorized isolated source and inspect its JSON summary before restarting the service.

After stopping the first service instance, use this command for the restart check and the managed service definition; leave out the first-boot cursor:

```sh
acorn serve bot "$BOT_PROJECT_ID" --config "$ACORN_CONFIG" --event-source poll \
  --bind 127.0.0.1:3000 --poll-interval 10
```

Run the second-shell `/state` check again and compare its cursor with the durable pre-restart value.

```sh
acorn intake run --config "$ACORN_CONFIG"
acorn intake export --config "$ACORN_CONFIG" \
  --submission-id "$SUBMISSION_ID" --output change.diff
acorn intake deliver --config "$ACORN_CONFIG"
acorn report --dry-run --config "$ACORN_CONFIG" --root "$REVIEWED_CHECKOUT" \
  --commit "$MERGED_SHA" --through "$REPORT_CUTOFF" \
  --project "$PROJECT_ID" --output "$REPORT_OUTPUT"
```

Run `intake export` against the BOT-05 draft MR; BOT-06 owns review/graduation and human merge. Run `intake deliver` only after BOT-05 verifies the protected test receiver, and reporting only against the accepted BOT-06 revision. BOT-07 owns the published test baseline; BOT-03 owns isolated scheduling and recovery. No test-receiver receipt establishes real Teams/email acceptance.

After BOT-03, PA-03 applies the accepted service recipe to pilot project `22464` and records changed-binding checks. PA-04 separately approves and connects the authenticated Power Automate receiver. PA-05 approves the actual pilot source baseline; PA-06/07 accept review/delivery and human merge; PA-08 publishes the pilot artifact; PA-10 accepts the real schedule and recovery; PA-09 closes routed acceptance. Keep pilot delivery off until PA-04 by keeping the callback-producing pilot service stopped; one-shot intake can queue work without running the callback worker. Never transplant test database admissions or receipts into the pilot. These commands remain future procedures, not evidence of a Vergil run.
