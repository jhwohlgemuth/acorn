---
type: Plan
title: Install and operate the acornd background service
description: Run ACORN request endpoints and configured local check/gather jobs as a persistent service on local or SSH-managed hosts.
created: "2026-10-25"
updated: "2026-12-19"
difficulty: high
impact: high
package: [acorn-service, acorn-server, acorn-daemon, acorn-store, acorn-cli]
tags: [feature, daemon, jobs, service, ssh, release, os:linux, os:macos]
status: blocked
execution: phased
phase_budget_hours: 5
---

# Currency review — 2026-12-01

Scope: `crates/acorn-daemon/src/install/`, `crates/acorn-cli/src/commands/daemon/remote.rs`, `.gitlab/ci/acornd.yml`, `scripts/package-acornd.sh`, `docs/src/cli-reference/commands/daemon.md`; overlapping history through `b8579271` and the existing uncommitted tree. Linux signed local/SSH and source-built macOS operation are documented. The daemon CI still publishes Linux bundles; signed macOS ARM64 activation/SSH is not implemented by desktop preview packaging. ACD-16 retains native release wiring/build/publication, followed by its activation and SSH phases. Recorded runner/signing readiness is dated evidence, not a newly executed release. Source/fixture inspection is distinguished from executed checks in the root portfolio review.

# Goal

Ship `acornd` as a long-running ACORN host application. It serves the existing authenticated JSON-RPC and typed gRPC operations while it watches configured local project paths and runs `acorn check` or `acorn gather` on file changes and fixed intervals. A matching `acorn` CLI installs and manages it locally or over SSH on Linux, macOS, and Windows. The process runs as the chosen unprivileged user and survives logout and reboot.

The source-built Linux service MVP, signed v0.7.0 Linux bundles, and local signed activation are accepted. Native Linux installation, reinstall, failed-readiness rollback, and data-preserving uninstall passed. ACD-31's SIGTERM socket cleanup repair passed native Linux testing and merged to main; the full v0.7.1 release now carries it to binary users. The source-built macOS MVP passed persistent-path reboot, logout, and data-preserving uninstall acceptance. Linux SSH delivery and host-side control are accepted at the boundaries recorded below. MacOS and Windows signed activation and SSH extensions follow their platform bundle and registration phases.

# Current evidence

The [Linux acceptance record](../../crates/acorn-daemon/acceptance/linux-mvp.md) preserves signed v0.7.0/v0.7.1 local and SSH installation, rollback/upgrade/control, reboot/logout observations and data-preserving uninstall. The [macOS acceptance record](../../crates/acorn-daemon/acceptance/macos-mvp.md) preserves source-built launchd registration, persistent-path reboot/logout and supported uninstall. These accepted implementations and their phases are pruned; their durable records retain exact observation limits.

The November 30 readiness check at `b8579271` plus the existing tree recorded a functioning ARM64 toolchain, online macOS shell runner 54626 and protected GitLab daemon Minisign variable metadata. No successful native runner job, new paired macOS release build, signing or publication was observed. This review inspected the Linux-only `.gitlab/ci/acornd.yml`, packaging/upload scripts and daemon source/docs; it did not contact the runner or read signing secrets. Earlier API-access failures are superseded by that recorded readiness check, not current blockers.

ACD-16 still needs macOS ARM64 build/staging/packaging/publication wiring and fresh artifact evidence. Claim CI/build for that slice; completed desktop work does not retain the Makefile lock. ACD-32/19M/21 then accept signed activation and SSH. Desktop manual previews are not signed daemon-bundle acceptance, and Apple Developer ID deferral is separate from Minisign.

Intel macOS is indefinitely owner-deferred and excluded from active ACD closeout. Windows is separately tracked in [ACDW](acornd-windows.md); its required final evidence remains explicit rather than inferred from Linux/macOS.

# Boundaries and dependencies

- `acorn-service` owns portable job identifiers, trigger/state values, and coalescing policy; host paths remain in daemon config. `acorn-store` initially owns only the SQLite daemon-history adapter; migration of the existing `acorn-lib` database remains separate. `acorn-daemon` owns filesystem watching, clock, process execution, host control, installation, and service-manager integration. It calls the existing `acorn-lib` cache-path helper rather than copying its path convention. `acorn-server` remains the protocol boundary.
- The daemon ships the existing portable request methods unchanged. Host job-control methods are registered by the daemon on JSON-RPC only; the typed gRPC service stays limited to its present supplied-content operations. Neither path exposes arbitrary process execution or config mutation.
- The portable service contract, composable server lifecycle, versioned history store, fixed runners, foreground scheduler, authenticated listener composition, job-control methods, atomic job reload, and local CLI management are available. ACD-09 released the CLI syntax lock for [CLI composition](../refactors/core/cli-composition-boundary.md) CLI-01. ACD-18 released its CLI contract lock after local Linux acceptance; ACD-19 implemented Linux remote command dispatch and released the CLI contract lock. Release wiring serializes with [Podman](../migrations/podman-makefile.md), runner-pool, and other CI/build owners. ACDW-13/26 need a native Windows OS test environment (host or VM) to close their registration and local-control gates; ACDW-35 (accepted) cross-builds the Windows pair on Linux CI; the signed Windows bundle is published with v0.9.0 (ACDW-17, accepted), and ACDW-22 needs a named Windows SSH host. The [shell-runner plan](../testing/gitlab-shell-runner-readiness.md) may supply a Windows environment but is not a code prerequisite.
- ACD-10 Linux systemd registration, ACD-25 native Linux MVP, and ACD-20 signed SSH installation/upgrade acceptance are complete. Windows foreground token protection (ACDW-34) and SCM hosting (ACDW-12) are accepted. Dependent registration, bundle, and live-host phases proceed on their own locks.
- ACD-11A launchd preflight, ACD-11 registration, and ACD-11R read-only status repair are implemented. Native local macOS acceptance passed with same-version source-built binaries and did not depend on signing, package builders, SSH, ACDW-12, or desktop integration. ACD-16/21 retain separate signed distribution and remote acceptance gates.
- Service registration requires explicit elevation when the host requires it. Linux user lingering, macOS system LaunchDaemon registration, and Windows Service registration are platform-specific gates; the daemon process still runs as the chosen user. Do not claim persistent operation on a host that cannot pass the registration and reboot/logout smoke test. See [systemd lingering](https://www.freedesktop.org/software/systemd/man/257/loginctl.html), [Apple launch daemons](https://developer.apple.com/documentation/servicemanagement/updating-helper-executables-from-earlier-versions-of-macos), and [Windows service creation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/sc-create).

# Deferred Intel macOS support

`x86_64-apple-darwin` is indefinitely deferred at the owner's request because no Intel Mac is available. Do not schedule Intel builds, publication, local/SSH activation or native acceptance, or make them prerequisites for ACD-16/32/19M/21/23/24. Resume only on explicit owner instruction and with a verified native Intel macOS build/test environment. Cross-compilation or target recognition does not close native acceptance. This plan change does not remove existing verifier identifiers or alter Linux/Windows scope. Preserve this decision in the ACD-23 documentation before retiring the active plan.

# Decisions and public contract

- Add a `crates/acorn-daemon` package with an `acornd` binary. Keep the current `acorn-server` binary and APIs available. Add narrow `acorn-server` entry points for an explicitly supplied bearer secret, injected operation registry, and external shutdown signal; preserve the existing `serve`/`serve_with_durable` behavior. Load the daemon token from its protected file before threads start, without mutating process-global environment.
- Reuse one ACRE application document and its `daemon` section; do not introduce a second daemon-only config schema. Preserve the current `acornd run [CONFIG]` foreground syntax unless a separately scoped CLI change adds an alias. Validate the complete replacement daemon configuration before listener/worker activation. Initial runners support only check/gather: explicitly reject other shared `WorkflowAction` values at runtime admission until their runner is implemented. Resolve relative inputs against each canonical job root, never the service working directory.
- A daemon job invokes its co-installed, same-version `acorn` binary with a constructed argument vector, fixed working directory, and no shell. It supplies `check <path> --output json` (the current positional CLI form) or `gather <path> --output <run-path> --format json`; it never passes `--watch`. No free-form command or flag list is accepted in config. Preserve normal CLI validation findings and command errors in the stored report and exit record.
- Schedule one enabled run per job at startup, then at each fixed interval and after debounced file changes. Use one global worker so jobs do not overlap; while a job runs, collapse further triggers for that job into one pending rerun. On restart mark in-flight runs interrupted and schedule one fresh startup run, rather than replaying every missed interval. A failed run waits for the next trigger or manual run. Pause state survives restart.
- Store job pause state and run records in SQLite under the daemon's per-user data directory. Record job ID, trigger, timestamps, state (`queued`, `running`, `succeeded`, `failed`, `interrupted`), exit status, bounded diagnostic, and report path. Use `standard_project_folder("check" | "gather", None)` for each run's artifacts and index the path; only daemon-owned run paths are eligible for retention cleanup. Bound subprocess duration and captured stdout/stderr, and retain at most 100 runs or 30 days per job. Replay and manual run create a new run ID; prior history stays immutable.
- Register `acorn.jobs.list`, `acorn.jobs.status`, and `acorn.jobs.history` as authenticated reads; register `acorn.jobs.run`, `acorn.jobs.pause`, `acorn.jobs.resume`, and `acorn.jobs.reload` as mutation-gated operations. Inputs use job IDs and an optional bounded history limit; results return stable states and report paths, not report bodies or secrets. Reload validates the whole replacement config before swapping jobs; removed jobs stop scheduling while their history remains queryable. The daemon enables the mutation policy for its loopback control endpoint and supplies a durable adapter that maps existing `acorn.operations.status`/`replay` keys to run IDs; it never weakens the standalone server's adapter requirement. The local CLI uses an owner-protected Unix socket and private token file; `--host ssh://…` executes the corresponding fixed management command on the host so the token never leaves it. Windows needs an owner-verified local transport before its job commands are enabled.
- The portable service contract supplies validated `JobId`, `JobSchedule`, `JobTrigger`, `RunState` and coalescing policy. The current ACRE job kind uses `WorkflowAction`, not a separate `JobKind`. Job IDs are 1–64 lowercase ASCII letters/digits/interior hyphens; schedules serialize `onChange` and optional positive `everySeconds`, requiring a trigger. Host paths and process settings stay in daemon config. Initial check/gather runtime admission must be tested independently of the broader shared action enum.
- Model coalescing as one pure state transition over `idle`, `queued`, `running`, and `running-pending`. A trigger changes idle to queued, leaves queued unchanged, changes running to running-pending, and leaves running-pending unchanged. Starting is valid only from queued and produces running. Finishing running produces idle; finishing running-pending produces queued. Invalid start/finish transitions return a typed error. Pause is a persisted scheduler gate, not another coalescing state; while paused the scheduler does not submit trigger events. Unit tests pin identifier bounds, deserialization rejection, exact serialized spellings, schedule validation, terminal-state classification, every transition, and invalid transitions.
- The daemon's `acornd run [CONFIG]` uses the platform `.acorn.jsonc` when no path is supplied. It loads and validates the ACRE daemon section, opens the local store, reads the protected token, starts the scheduler and worker, and serves the configured listeners until Ctrl-C or failure. Linux registration commands dispatch from `acornd`; native service behavior passed the local Linux MVP. Installed-target resolution does not search PATH.
- Preserve the current ACRE and host dependencies in `crates/acorn-daemon/Cargo.toml`; do not remove the existing library/schema dependencies to recover an obsolete standalone-YAML design. Add only dependencies consumed by the next bounded runtime phase under the workspace-graph lock.
- ACRE owns `DaemonConfiguration` with `bind`, `jobs` and optional paired `tls` paths. RPC defaults to `127.0.0.1:8001`, gRPC to `127.0.0.1:50051`; explicit null disables a listener and both disabled is rejected by daemon validation. Compose with the existing `ServerConfig` validation before binding non-loopback endpoints. Listener/TLS changes are restart-only for the initial job reload contract.
- Each shared ACRE daemon job has `id`, `root`, `input`, `kind` and `triggers`, with unknown fields rejected. Host validation requires an existing absolute root and an existing portable relative input beneath its canonical root, rejecting traversal, remote/stdio input and symlink escape. Shared schedules use `onChange`/`everySeconds`; preserve shared schema validation and duplicate-ID checks.
- The local source-built CLI provides `acorn daemon verify-bundle|install|uninstall|start|stop|restart|service-status|list|status|history|run|pause|resume|reload`; `--config` is required for install and optional for job commands. It invokes fixed sibling `acornd` lifecycle commands and does not depend on the daemon crate as a Rust library. ACD-18 added local signed bundle staging and rollback, accepted on Linux. ACD-32/33 own native macOS/Windows activation. ACD-19 adds remote `--host` management. Uninstall stops registration and preserves config, token, history, and reports unless a separate explicit purge operation is later designed.
- macOS installation uses a system LaunchDaemon with a fixed selected `UserName`, absolute executable/config paths, and a verified owner home/data path. Only plist installation and launchctl registration cross the administrator boundary; the daemon and token access remain under the selected user's identity. ACD-11A pins plist ownership/mode, safe path handling, user identity, token preflight, and failure behavior before ACD-11 wires lifecycle commands. The Linux-only `--linger` flag must fail clearly on macOS.
- Default to loopback listeners and SSH tunneling for remote API use. Reuse the server's certificate/key check for explicit non-loopback listeners. Generate a random bearer token at install, write it with owner-only permissions or ACL, and never print or put it in process arguments, unit files, or logs. A third-party client using a tunnel needs a separately provisioned bearer credential; `acorn daemon --host` management reads it only on the host.
- Release paired `acorn`/`acornd` bundles for Linux x86_64/ARM64, macOS ARM64, and Windows x86_64. Intel macOS (`x86_64-apple-darwin`) is indefinitely deferred by the owner and is excluded from active release and acceptance gates. Sign the complete versioned bundle with a maintainer-controlled Minisign key and pin the public key in the installer. A release-built CLI uses its embedded versioned ACORN package-registry base URL; a source build without that metadata requires `--release-url URL` or `--bundle PATH`. The SSH installer detects target OS/architecture, downloads and verifies the exact bundle locally, uploads it, verifies bytes on the host, and activates it. `--bundle` supplies an already downloaded signed bundle for offline targets. Provisioning the private release key is an external prerequisite, never a repo file. [Minisign signing and verification](https://github.com/jedisct1/minisign).
- Signed bundle format v1 is one gzip tar archive plus a detached prehashed Minisign signature over the complete compressed archive. Its root contains exactly `manifest.json`, `acorn`, and `acornd` (or `acorn.exe` and `acornd.exe` for Windows), all regular files. The camel-case manifest has `formatVersion: 1`, exact `version` and target triple, and ordered `binaries` entries with `name`, lowercase SHA-256 `sha256`, and byte `size`. The verifier pins [the release public key](../../crates/acorn-cli/assets/acornd-release.pub), accepts the original five target identifiers (including deferred Intel macOS); identifier recognition does not establish release availability or native support, rejects unknown/duplicate/path-bearing members and mismatched metadata, and bounds the compressed archive to 512 MiB, each binary to 256 MiB, and the manifest to 16 KiB. The accepted installer verifies and extracts from the same private staged file handle, never a replaceable download path.
- Coordinate incremental compilation, rebuild/restart and optional function hot reload through the [development-loop contract](../refactors/blaze-development-pilot/development-loop.md). The prior Hotcode proposal becomes BLZ-13: compare Cargo + Hotcode with Blaze-native live-code support in an isolated pure synchronous harness. No production Hotcode dependency, crate-type change or daemon-state patching is planned. Production config reload is owned here by ACD-08A; development build supervision is owned by BLZ-11/12. Daemon shipping does not depend on experimental compiler or hot-patch acceptance.

# Validation and acceptance criteria

- Config reload passes the atomic-generation matrix in ACD-08A without recompiling or restarting. Rebuild/restart development acceptance is coordinated through BLZ-12 and is not a production release gate. BLZ-13 function-patching results cannot substitute for scheduler, history or service-manager acceptance.

- Config tests cover valid defaults, duplicate jobs, path escape, no trigger, malformed intervals, and no listener; token and error diagnostics are redacted. Service tests prove the existing JSON-RPC/gRPC methods and health behavior still work while the worker is active.
- Deterministic clock/watcher and fake executable tests prove startup runs, interval and file-event coalescing, one-at-a-time execution, pause/resume/reload, timeout/cancellation, crash recovery, report paths, expected check findings, failed commands, and retention. No test executes arbitrary configured commands.
- API/CLI tests cover authentication, mutation denial, bounded history, unknown jobs, SSH argument safety, no token transfer, installer preflight, idempotent reinstall, failed upgrade rollback, wrong architecture, and corrupted or unsigned bundles.
- Native host acceptance proves installation, request handling, scheduled and watched jobs, logout/reboot persistence, service-manager restart, status/history, and uninstall on each supported OS/architecture family. Record the exact tested host and version. Cross-target compilation and fake SCM/peer tests cannot replace execution on Windows for ACDW-12/13/26/17/22; leave each phase open if its native Windows OS test environment is unavailable. Windows service-account credentials or service-logon rights and the release signing key must be available before their dependent live/release phases.
- The macOS MVP acceptance specifically uses paired source-built binaries on one named native Mac. Record the selected user, macOS version/architecture, launchd domain, binary versions, owner-only socket/token permissions, job/report evidence, logout and reboot observations, and cleanup. This local acceptance does not satisfy ACD-21's signed SSH install/upgrade and rollback matrix.
- Final integration runs focused crate tests, relevant feature/portable checks, `make lint`, `make test`, generated CLI help, and documentation build. Do not mark the plan complete from simulated platform tests alone.

# Execution phases

## ACD-16 — Produce the macOS ARM64 release bundle

- Status: blocked
- Readiness: ARM64 toolchain execution, online native shell runner and protected signing-variable configuration are verified. Await CI/build ownership handoff; native paired CI build and fresh signing/publication remain phase acceptance work.
- Budget: 5 active hours maximum
- Prerequisites: accepted native macOS MVP and signed bundle verification; a native macOS ARM64 builder and protected release signing access available
- Exact write set: `Makefile`, `.gitlab-ci.yml`, `.gitlab/ci/acornd.yml`, `scripts/upload-binaries.sh`, `scripts/package-acornd.sh`
- Primary integration lock: CI/build
- Outcome: Build, sign, and publish the paired macOS ARM64 (`aarch64-apple-darwin`) bundle under the existing verified format. Do not add an Intel macOS build, release link, or required job.
- Focused validation: Native macOS ARM64 build job, paired binary version checks, signature round trips, exact `aarch64-apple-darwin` target metadata, and downloaded artifact inspection. No Intel Mac or Intel artifact is required.
- Handoff: Remove ACD-16 after recording artifacts and builder evidence; release the CI/build lock.

## ACD-32 — Accept local signed activation on macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACD-16 and accepted native macOS MVP; native macOS ARM64 host with its signed bundle available
- Exact write set: `crates/acorn-cli/src/commands/daemon/install.rs`, `crates/acorn-daemon/src/install/macos.rs`, `crates/acorn-daemon/acceptance/macos-mvp.md`, and the named macOS acceptance host
- Primary integration lock: External macOS service host
- Outcome: Activate and replace a verified paired macOS ARM64 bundle through launchd, preserve user data, and restore the prior release after failed readiness.
- Focused validation: Native bundle install/reinstall/upgrade, signature and target rejection, local control and jobs, failed-readiness rollback, and data-preserving uninstall.
- Handoff: Record the native macOS release and rollback evidence before removing ACD-32.

## ACD-19M — Extend SSH transfer and control to macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACD-16 and ACD-32
- Exact write set: `crates/acorn-cli/src/commands/daemon/remote.rs`, `crates/acorn-cli/src/commands/daemon/tests.rs`, `CommandLineHelp.md`, `README.md`
- Primary integration lock: CLI contract
- Outcome: Detect macOS ARM64, verify and transfer its signed bundle, invoke the native installer and fixed host commands, and check transferred bytes and readiness without moving the token. Report Intel macOS as unavailable under the deferred support policy before attempting download or activation.
- Focused validation: Fake SSH tests for macOS ARM64 target selection, deferred Intel-target refusal, transfer, quoting, administrator denial, and rollback. The refusal fixture does not establish native Intel support.
- Handoff: Remove ACD-19M before macOS SSH host acceptance.

## ACD-21 — Accept SSH installation on macOS ARM64

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACD-19M and ACD-32; named macOS ARM64 SSH host and administrator approval
- Exact write set: named macOS ARM64 SSH test host and its system launchd domain
- Primary integration lock: External macOS service host
- Outcome: Prove signed remote install, update, control, logout/reboot persistence, rollback, and uninstall on macOS ARM64.
- Focused validation: Capture launchd status, health, job report/history, before/after version, and post-reboot results on the host.
- Handoff: Remove ACD-21 after preserving host/version evidence in durable deployment documentation.

## ACD-23 — Publish daemon documentation and generated help

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: platform adapters and release formats stable
- Exact write set: `README.md`, `ARCHITECTURE.md`, `docs/src/packages/acornd.md`, `docs/src/SUMMARY.md`, `CommandLineHelp.md`
- Primary integration lock: Documentation generation
- Outcome: Document config, local/SSH installation, service identities, SSH tunnels, cache/report paths, security, retention, upgrade, and recovery; state that macOS support is ARM64 and Intel macOS is indefinitely deferred; regenerate CLI help.
- Focused validation: `make help`, `make book`, link checks, and example config parsing on each supported OS.
- Handoff: Remove ACD-23 after durable docs replace plan-only operating details.

## ACD-24 — Close workspace and deployment acceptance

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: all remaining ACD phases and the [ACDW](acornd-windows.md) Windows phases (including ACDW-33 and ACDW-22); four active-target bundles (Linux x86_64/ARM64, macOS ARM64, Windows x86_64) and all three OS acceptance records available; deferred Intel macOS is not a prerequisite
- Exact write set: repository CI and named Linux, macOS, and Windows acceptance records
- Primary integration lock: CI/build
- Outcome: Run final workspace gates, review native host evidence against every acceptance criterion, and retire this plan when no active required work remains. Preserve the Intel macOS deferral in durable documentation; it does not block closeout.
- Focused validation: `make lint`, `make test`, `make check-portable`, bundle signature verification, and clean documentation build.
- Handoff: Move any remaining durable facts to code/docs, delete this concept, and remove all wiki index, network, and lane references.
