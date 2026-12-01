# Effectful workflow contract

November 30, 2026. The owner approved both implementations on November 30 after review under the repository's AGENTS.md command-flow rule. Earlier approvals for transfers, remote intake, callback delivery, bot observation and native daemon authorization remain valid. This document does not reopen those approvals.

## Manifest-authorized Rhai effects (ABW-57)

The original restricted `HookCheck` deliberately rejects filesystem, network and mutation grants before invoking the companion. Trusted automation is separate and grants full local authority; it must not silently substitute for a restricted manifest hook.

Implemented flow:

1. Native selection retains the exact manifest, script, input and allowed filesystem root. The manifest's existing digest and capability broker remain authoritative. Display requested read paths, proposed write paths and exact network origins before evaluation. No evaluation occurs on selection or preview.
2. After source-bound evaluation consent, the fixed companion evaluates the hook with only the reviewed capabilities. Filesystem reads use the selected scope; declared network reads require separate explicit consent. The existing broker produces document/file proposals rather than applying writes.
3. Retain the proposals and audit digest natively, show a complete diff and effect list, then require a separate Apply action. Applying consumes the review and verifies source, target and manifest freshness. Use the existing workflow transaction and artifact confinement; refuse changed files or paths outside the selected root.
4. Return receipts and rollback/partial-failure information. Cancellation never claims to undo completed network reads. No generic command, filesystem or process IPC is added.

Implementation ownership: `acorn-lib::exec::reviewed` owns inspection, evaluation proposals and transactional apply; fixed CLI review/apply commands are wrapped by host, native and shared UI extension/effects modules. Native state retains the one-use review. The focused local fixture passes no-write inspection/evaluation, changed-target refusal, exact apply and replay refusal. Native dialogs, provider reads and broader failure fixtures remain in the acceptance packet. The implementation lock is released.

## Remote Docker configuration staging (ABW-58)

The default bot creation mode bind-mounts a local configuration path. Remote targets instead use a staged Docker volume and retained context identity.

Implemented flow:

1. Select an existing Docker context by name, inspect and retain its exact endpoint identity, and review that context with the pinned image, project and credential profiles. Refuse a changed context or insecure remote transport. No arbitrary SSH shell commands or page-supplied executable are accepted.
2. After deployment consent, create a unique configuration volume on that target and a stopped helper container using the same pinned image. Copy the retained configuration through the Docker API, copy it back to a private temporary destination and compare its digest. Never start the helper or give it bot credentials.
3. Start the actual bot with the verified configuration volume mounted read-only. The fixed CLI gains an explicit configuration-volume mode; the existing local bind mode stays available. Forward credentials only to the final bot, after staging succeeds.
4. Bind ownership to context endpoint, immutable container ID, image, volume and configuration digest. Revalidate this identity for status/start/stop; refuse an altered context or unrelated resource. Remove only the exact helper owned by this operation. Retain and disclose final/configuration resources after uncertain failure; do not guess that cancellation rolled back deployment.

Implementation ownership: `acorn-host/src/command/provision/bot/target.rs` owns context inspection, staging and copy-back verification; `control.rs` binds lifecycle actions to that target. CLI `create bot --config-volume` selects the verified read-only mount. Pure context transport/fingerprint and CLI mount-replacement fixtures pass. Real Docker staging, failed copy-back/cancellation and native deployment acceptance remain in the packet. No container was created during implementation. The implementation lock is released.

Approval covers implementation of these flows only. It does not authorize deploying a bot, contacting a provider, evaluating a user script or publishing a release without the product's existing explicit consent.
