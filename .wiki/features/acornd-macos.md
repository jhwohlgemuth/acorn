---
type: Plan
title: macOS acornd bundle, activation, and SSH acceptance
description: Publish the signed macOS ARM64 acornd bundle, activate it locally through launchd, and extend and accept SSH installation on a native Mac.
difficulty: high
impact: high
package: [acorn-daemon, acorn-cli]
tags: [feature, daemon, service, release, ssh, os:macos, arm64]
status: ready
execution: phased
phase_budget_hours: 5
created: "2026-12-23"
updated: "2026-12-23"
---

# Outcome

Mac users on Apple silicon can install, update, control and remove a signed `acornd` release, locally or over SSH, with the same guarantees as Linux and Windows. Platform-neutral and Linux work, final documentation and closeout stay in the [acornd background service](acornd-service.md) plan (ACD); Windows work stays in [ACDW](acornd-windows.md).

# Current evidence

Checked 2026-12-23 against source at `5768a18c` (clean tree).

- The source-built macOS service is accepted: launchd registration, jobs, reboot, logout and data-preserving uninstall passed on a named ARM64 Mac. See the [record](../../crates/acorn-daemon/acceptance/macos-mvp.md). It doesn't cover a signed bundle or SSH.
- No macOS daemon bundle exists. `Makefile` and `.gitlab/ci/acornd.yml` have Linux and Windows `acornd` targets and jobs only. `scripts/package-acornd.sh` rejects every other target, and its binary check knows ELF and PE but not Mach-O.
- The bundle verifier already recognizes `aarch64-apple-darwin` and `x86_64-apple-darwin`. Recognizing a target doesn't mean a release for it exists.
- `acorn daemon install --bundle`, the active-release lookup and verified extraction are compiled only for Linux and Windows (`install.rs`, `mod.rs` and `bundle/mod.rs` in `crates/acorn-cli/src/commands/daemon/`). `remote.rs` detects only Linux and Windows hosts.
- The ARM64 GitLab shell runner 54626 (tag `macos`) was online on 2026-12-23. Its most recent listed jobs, `test-macos` in October 2026, were canceled, so no successful job on it is recorded.
- The Minisign signing variables work: the v0.9.0 tag pipeline signed and published the Windows bundle. The Linux and Windows bundles are packaged and signed on Linux runners, so the Mac runner only has to build.
- The CI/build lock is free: ACDW-17 released it, and no phase in the wiki is in progress.

# Decisions

- macOS support is ARM64 only; see [Deferred Intel macOS support](#deferred-intel-macos-support).
- Installation uses a system LaunchDaemon with a fixed selected `UserName`, absolute executable and config paths, and a verified owner home and data path. Only plist installation and launchctl registration cross the administrator boundary; the daemon and token access stay under the selected user's identity. The Linux-only `--linger` flag must fail clearly on macOS.
- The bundle uses the signed format v1, Minisign key and package registry defined in the [ACD contract](acornd-service.md#decisions-and-public-contract).
- Desktop preview packages are not daemon bundles. Apple Developer ID signing is deferred separately and doesn't gate Minisign releases.

# Deferred Intel macOS support

`x86_64-apple-darwin` is indefinitely deferred at the owner's request because no Intel Mac is available. Do not schedule Intel builds, publication, local/SSH activation or native acceptance, or make them prerequisites for any ACDM or ACD phase. Resume only on explicit owner instruction and with a verified native Intel macOS build/test environment. Cross-compilation or target recognition does not close native acceptance. This decision does not remove existing verifier identifiers or alter Linux/Windows scope. Preserve it in the ACD-23 documentation before retiring this plan.

# Acceptance criteria

- The published bundle has a valid Minisign signature, exact `aarch64-apple-darwin` metadata, and paired binaries that report the release version.
- Local and SSH installation, update, failed-readiness rollback, job control and data-preserving uninstall pass on a named native Mac. Logout and reboot persistence pass for the SSH installation. Record the host, macOS version and binary versions.
- The upgrade checks in ACDM-32 and ACDM-21 need two signed macOS releases.
- Cross-compilation and fake SSH tests don't replace native execution. The token never leaves the host.

# Related plans

- [ACD](acornd-service.md) owns the shared contract. ACD-23 documents the macOS result, and ACD-24 waits for the ACDM-21 record.
- [ACDW](acornd-windows.md) serializes with this plan on the CI/build and CLI contract locks. ACDW-22 also needs two new signed releases, so the same tags can serve both plans.
- The [assistant service](../../crates/acorn-web/assistant/acceptance.md) has no macOS result yet. Run its acceptance after ACDM-32.
- This plan was split from ACD on December 23, 2026. `ACD-16`, `ACD-32`, `ACD-19M` and `ACD-21` became `ACDM-16`, `ACDM-32`, `ACDM-19` and `ACDM-21`.

# Execution phases

## ACDM-16 — Produce the macOS ARM64 release bundle

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: accepted native macOS MVP and signed bundle verification; the online ARM64 macOS runner and protected release signing access recorded above. Publication evidence also needs a version tag.
- Exact write set: `Makefile`, `.gitlab-ci.yml`, `.gitlab/ci/acornd.yml`, `scripts/upload-binaries.sh`, `scripts/package-acornd.sh`
- Primary integration lock: CI/build
- Outcome: Build, sign, and publish the paired macOS ARM64 (`aarch64-apple-darwin`) bundle under the existing verified format. Do not add an Intel macOS build, release link, or required job.
- Focused validation: Native macOS ARM64 build job, paired binary version checks, signature round trips, exact `aarch64-apple-darwin` target metadata, and downloaded artifact inspection. No Intel Mac or Intel artifact is required.
- Handoff: Remove ACDM-16 after recording artifacts and builder evidence; release the CI/build lock.

## ACDM-32 — Accept local signed activation on macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDM-16 and accepted native macOS MVP; native macOS ARM64 host with its signed bundle available
- Exact write set: `crates/acorn-cli/src/commands/daemon/install.rs`, `crates/acorn-cli/src/commands/daemon/mod.rs`, `crates/acorn-cli/src/commands/daemon/bundle/mod.rs`, `crates/acorn-daemon/src/install/macos.rs`, `crates/acorn-daemon/acceptance/macos-mvp.md`, and the named macOS acceptance host
- Primary integration lock: External macOS service host
- Outcome: Activate and replace a verified paired macOS ARM64 bundle through launchd, preserve user data, and restore the prior release after failed readiness.
- Focused validation: Native bundle install/reinstall/upgrade, signature and target rejection, local control and jobs, failed-readiness rollback, and data-preserving uninstall.
- Handoff: Record the native macOS release and rollback evidence before removing ACDM-32.

## ACDM-19 — Extend SSH transfer and control to macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDM-16 and ACDM-32
- Exact write set: `crates/acorn-cli/src/commands/daemon/remote.rs`, `crates/acorn-cli/src/commands/daemon/tests.rs`, `CommandLineHelp.md`, `README.md`
- Primary integration lock: CLI contract
- Outcome: Detect macOS ARM64, verify and transfer its signed bundle, invoke the native installer and fixed host commands, and check transferred bytes and readiness without moving the token. Report Intel macOS as unavailable under the deferred support policy before attempting download or activation.
- Focused validation: Fake SSH tests for macOS ARM64 target selection, deferred Intel-target refusal, transfer, quoting, administrator denial, and rollback. The refusal fixture does not establish native Intel support.
- Handoff: Remove ACDM-19 before macOS SSH host acceptance.

## ACDM-21 — Accept SSH installation on macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDM-19 and ACDM-32; named macOS ARM64 SSH host and administrator approval
- Exact write set: named macOS ARM64 SSH test host and its system launchd domain
- Primary integration lock: External macOS service host
- Outcome: Prove signed remote install, update, control, logout/reboot persistence, rollback, and uninstall on macOS ARM64.
- Focused validation: Capture launchd status, health, job report/history, before/after version, and post-reboot results on the host.
- Handoff: Remove ACDM-21 after preserving host/version evidence in durable deployment documentation.
