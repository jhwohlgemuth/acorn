---
type: Plan
title: Windows acornd service, bundle, and acceptance
description: Run acornd under Windows Service Control Manager, add owner-verified local control, publish the signed Windows bundle, and accept local and SSH installation on a native Windows host.
difficulty: high
impact: medium
package: [acorn-daemon, acorn-cli]
tags: [feature, daemon, service, release, ssh, os:windows, x86_64]
status: waiting-on-validation
execution: phased
phase_budget_hours: 5
created: "2026-11-26"
updated: "2026-12-20"
---

# Currency review — 2026-12-19

Scope: `crates/acorn-daemon/` (`main.rs`, `lib.rs`, `install/`), `crates/acorn-server/src/` (`lib.rs`, `local.rs`, `client/`, `runtime/`), `crates/acorn-cli/src/commands/daemon/` (`mod.rs`, `install.rs`, `bundle.rs`, `remote.rs`), `Makefile`, `scripts/`, and daemon history from `b8579271` to `6fea4faa` on a clean tree. The review found one unplanned prerequisite, ACDW-34, and corrected stale write sets in ACDW-13, ACDW-26 and ACDW-33. On the same day the owner resumed Windows work, and ACDW-34 was implemented and accepted on native Windows (see current evidence).

# Goal

Deliver the Windows-only remainder of the [acornd background service](acornd-service.md): SCM hosting, persistent service registration, owner-verified local control, a signed Windows x86_64 bundle, local signed activation, and SSH installation. Platform-neutral, Linux, and macOS work stays in the ACD plan; every phase here needs a native Windows OS host or VM with administrator access.

# Current evidence — December 19, 2026

- The portable daemon, server, store, signed-bundle verifier, Linux and macOS acceptance, and the CLI management surface are accepted under ACD. See that plan's current evidence for details.
- Foreground `acornd run` works on Windows (ACDW-34, 2026-12-19, revised after code review the same day). `acorn-daemon::protection` restricts the data directory with `icacls` to the current user's SID (from `whoami`), Owner Rights, SYSTEM and Administrators, resets it when explicit foreign entries remain, and reads the token through a handle held while the directory and token SDDL are checked. Inherit-only entries count for the directory; the local Administrator alias `LA` is trusted; the PowerShell script runs under Constrained Language Mode. The rule is documented in `ARCHITECTURE.md`; unit tests are in `src/protection/tests.rs`, and Windows tests for inherited protection, foreign-entry removal, the held-handle rename block and token rejection are in `src/tests/mod.rs`. Native acceptance on this Windows 11 Pro x86_64 workstation, without administrator rights: the created `data\daemon` reported `D:PAI(A;OICI;FA;;;OW)(A;OICI;FA;;;SY)(A;OICI;FA;;;BA)(A;OICI;FA;;;<user SID>)`. An explicit `Users` read entry and an inherit-only `Everyone` entry added to the directory were removed at the next start. `/readyz` returned 204, `/rpc` returned 401 without a bearer, and the correct bearer was let through. A token with `Users` read access failed with `TokenProtection`, and the suggested `icacls "<token>" /reset` restored startup. The test data directory was then removed. Not tested: the built-in Administrator account, an elevated first run, or a host that enforces Constrained Language Mode (the script was run with Constrained Language Mode switched on in a test).
- ACDW-12 is accepted on Windows NT 10.0.26320.0 (`7ea5e6ac6`, merged in `427ee825`). `acornd service` is hosted by `crates/acorn-daemon/src/service/windows/`; the merge kept ACDW-34's Windows token check. The safe SCM host passed fake start/stop drain, bounded forced-termination, and unexpected-worker-exit tests. The native LocalSystem service reached `RUNNING`, returned HTTP 204 readiness, accepted SCM stop, reached `STOPPED` with service and Win32 exit code 0, closed its listener, and removed its temporary service and token. The recorded Windows shell runner still awaits a completed native smoke job (see [GitLab shell runner readiness](../testing/gitlab-shell-runner-readiness.md)).
- ACDW-13 is accepted on this Windows 11 Pro x86_64 workstation (2026-12-19, uncommitted at acceptance, on `427ee825`). `acornd install|uninstall|start|stop|restart|status` work on Windows (`crates/acorn-daemon/src/install/windows/`). Install runs as the selected (invoking) user: it checks the protected token and config, then one UAC-elevated Windows PowerShell script (`-EncodedCommand`, values rebuilt from character codes) refuses an unmanaged `acornd` service, asks for the account password with `Get-Credential` and passes it only to `New-Service`, grants `SeServiceLogonRight` with `secedit /configure` when missing (keeping existing holders; holders match the SID, `DOMAIN\user` and `user`, because `secedit /export` lists local accounts by name), records the granted forms in the service key (`AcornGrantedLogonRight`), registers an automatic service with restart actions and a DACL entry `CCLCSWRPWPLORC` for the user, and starts it. Uninstall elevates only when the service exists, removes only a managed one, and revokes only a recorded grant; a failed install revokes a fresh grant. Native acceptance as `EXIA\jason` (Microsoft-account-linked local administrator, filtered token): the refusing first build stopped before registering; the auto-grant build registered `AUTO_START` `"<acornd.exe>" service "<config>"` as `.\jason` with the DACL entry, restart actions 5 s/5 s/60 s (one-day reset), the managed description and the three-form grant record; the service reached `RUNNING`, `/readyz` returned 204 and `/rpc` without a bearer 401; non-elevated `stop` (listener closed), `start` and `restart` (204) and `status` worked; `uninstall` removed the service and its key, kept `history.sqlite3` and `token`, and `SeServiceLogonRight` returned to `*S-1-5-80-0,*S-1-5-83-0,*S-1-5-99-0`. The account's service logon first failed with events 7038/7000 ("user name or password is incorrect") until Windows Hello-only sign-in was turned off and the owner signed in to Windows once with the Microsoft account password, which refreshes the locally cached credential a service logon uses; install reports that case with `EXIT_START_FAILED`. The same work fixed Windows PowerShell launched from a PowerShell 7 terminal inheriting 7's `PSModulePath` (which broke `Get-Acl` and so `acornd run`): `protection::windows::windows_powershell` sets Windows PowerShell's own module path. Not tested: a domain account, a gMSA, logout/reboot persistence (ACDW-22).
- This workstation's profile grants modify access to other local and domain accounts, so inherited profile ACLs are not owner-only here. Token files created outside the protected data directory need the documented `icacls` restriction.
- ACDW-26 is accepted on this workstation (2026-12-19, uncommitted at acceptance, on `fdc68506`). Windows local job control uses `acorn_server::pipe`: the daemon serves JSON-RPC on `\\.\pipe\acornd-<SID>-rpc-<port>`, created as the first instance with the protected DACL `D:P(A;;GA;;;<SID>)(A;;GA;;;SY)` and remote clients rejected; if another process already holds the name, the daemon warns and keeps serving TCP and jobs without the pipe (code review: a squatter must not stop the daemon). Before writing the bearer, the CLI sends a 32-byte random nonce and requires `HMAC-SHA256(token, context || nonce)` (`ring`, constant-time verify, 5 s bound), then writes HTTP/1 on the same stream through hyper; a server without the token sees only the nonce. The first design checked the server's process account instead; it failed closed against the installed service because an unelevated client cannot open a service process's token, and the owner chose the token challenge. Code review then removed the daemon's check of the client's process account, which would refuse an elevated CLI from an unelevated daemon; the DACL limits clients to the account and SYSTEM. Unit and native pipe tests in `crates/acorn-server/src/pipe/tests.rs` cover first-instance refusal, round trip, stale token stopped at the proof, forged proof refused with only the nonce received, silent server timeout, no server, a squatted name leaving TCP serving (`runtime/tests.rs`), the live DACL read back through .NET, SDDL and naming; mutations removing the proof check or the DACL, or making a squatted name fatal, each fail a test. Native acceptance against the installed `.\jason` service (`target/acdw26/acorn.jsonc`, one `check` job): unelevated `acorn daemon list|run|status|pause|resume|history` round-tripped, the run executed the paired `acorn` and recorded history; with the service stopped, `list` failed closed with "no daemon is serving local control"; during `acornd restart` one call failed closed and the next succeeded; the live service pipe reported `D:P(A;;FA;;;SY)(A;;FA;;;<SID>)`; a .NET client that never answered did not stop the service. The CLI on Windows reads the token without its own ACL check because the daemon refuses an unprotected token and the proof keeps it from any other account. Not tested: a real second local account as the impostor (simulated with forged proofs and injected account lookups), and a Unix build of the shared client refactor (no Linux C toolchain here).
- The signed-bundle verifier in `crates/acorn-cli/src/commands/daemon/bundle.rs` already accepts `x86_64-pc-windows-msvc` with `acorn.exe`/`acornd.exe`. Its extraction path and the CLI's `install` module are Linux-only (`#[cfg(target_os = "linux")]`).
- Packaging: `make build-windows-amd64` cross-builds and checks only `acorn.exe`, as `DEFAULT_WINDOWS_TARGET = x86_64-pc-windows-gnu`. The Makefile has `acornd-bundle-*` targets for Linux only, and `scripts/package-acornd.sh` accepts only the two Linux musl targets and checks for ELF headers. The acornd CI jobs are defined in `.gitlab/ci/acornd.yml` and duplicated inline in `.gitlab-ci.yml`; the inline copy wins and lacks the `.gitlab/ci/acornd.yml` change rule. The `ghcr.io/jhwohlgemuth/acorn:rust-latest` image (`Dockerfile.rust`) has clang and mingw-w64 but not `cargo-xwin` or the Windows SDK. `scripts/check-windows-runtime.ps1` rejects only MinGW runtime DLL imports. `.cargo/config.toml` sets `rust-lld` as the MSVC linker and no static CRT. Docker Desktop is available on this workstation for running the Linux image locally.
- ACDW-35 implementation (2026-12-20, uncommitted on `1cb6bbbf`): `make acornd-build-windows-amd64` runs `cargo xwin build` with `CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static"` (set in the target, so local MSVC dev builds and `.cargo/config.toml` are unchanged), runs the runtime check on both binaries with `x86_64-w64-mingw32-objdump`, and stages them in `bin/acornd-staging/x86_64-pc-windows-msvc/`. `scripts/install-xwin.sh` installs checksum-pinned cargo-xwin 0.25.0. The `build-acornd-windows-amd64` job in `.gitlab/ci/acornd.yml` extends `.build-acornd-linux`, installs Debian `llvm` and `lld` when missing (the image has clang 19 but not `llvm-ar`, which `ring`, `libz-sys` and `aws-lc-sys` need), sets `XWIN_ARCH=x86_64` and caches `.cache/cargo-xwin/` (cargo-xwin keeps the SDK under `XDG_CACHE_HOME/cargo-xwin`). cargo-xwin has no licence flag or `XWIN_ACCEPT_LICENSE` setting; it accepts the Microsoft terms itself. `scripts/check-windows-runtime.ps1` now also rejects `vcruntime`, `msvcp`, `api-ms-win-crt-` and `ucrtbase` imports. The inline acornd jobs were removed from `.gitlab-ci.yml`; a YAML parse shows no keys shared with the include, and the six acornd jobs are defined only in `.gitlab/ci/acornd.yml`. `shellcheck scripts/install-xwin.sh` passed.
- ACDW-35 evidence (2026-12-20): in `ghcr.io/jhwohlgemuth/acorn:rust-latest` (rustc 1.99.1, Debian trixie, LLVM 19.1.7) under Docker Desktop 29.3.1, the cold build finished in 10 min 10 s and downloaded MSVC CRT 14.44.17.14 and Windows SDK 10.0.26100. `acorn.exe` (53.8 MB, SHA-256 `8e1390a2…`) and `acornd.exe` (14.8 MB, `0fbe3b2b…`) passed the runtime check; `acornd.exe` imports only system DLLs. The check rejected the dynamically linked local debug `acornd.exe` (`VCRUNTIME140.dll`, `api-ms-win-crt-*`), and `make build-windows-amd64` still passes it for the GNU `acorn.exe` (which imports `msvcrt.dll`). On this workstation, with the ACDW-26 fixture: both binaries reported 0.8.1; foreground `acornd run` applied the owner-only ACL, validated the config, answered `/readyz` 204 and `/rpc` without a bearer 401; the cross-built `acorn daemon list|run|history|pause|resume --config target/acdw26/acorn.jsonc` round-tripped over the named pipe, and the run executed the cross-built `acorn.exe` (exit 70 from the fixture's 8 deliberate findings, as in earlier runs). Not done: the SCM step. Swapping the cross-built `acornd.exe` into the installed service's `target\debug` path and starting it failed with 1069 and events 7038/7000 (`.\jason` logon, password incorrect) before the binary loaded, the cached-credential failure recorded under ACDW-13. The original binary was restored (SHA-256 `117751a8…`). No GitLab pipeline ran the new job.
- Build decision (owner, 2026-12-20): Windows release artifacts must build on Linux CI. The bundle uses `x86_64-pc-windows-msvc`, the target the native acceptance above ran on and the verifier already accepts, cross-built with `cargo-xwin`. The owner accepted Microsoft's CRT and Windows SDK licence terms for CI use. Binaries link the CRT statically so no VC++ redistributable is needed. The standalone `acorn.exe` release stays on GNU unless a separate change moves it.
- This plan was split from ACD on November 26; phase IDs were renamed from `ACD-12`, `ACD-13`, `ACD-17`, `ACD-19W`, `ACD-22`, `ACD-26`, and `ACD-33` to the `ACDW-` prefix. Prerequisites and handoffs are otherwise unchanged.

# Boundaries and dependencies

- Prerequisite from ACD: accepted foreground daemon composition, local CLI management, and the native macOS MVP. ACDW-17 also needs ACD's accepted signed bundle verification.
- ACDW-19 shares `crates/acorn-cli/src/commands/daemon/remote.rs` with ACD-19M and serializes with it. ACDW-33 shares `crates/acorn-cli/src/commands/daemon/install.rs` with ACD-32 and serializes with it. ACDW-17 claims the workspace graph and release/CI locks that ACD-16 also uses; run them one at a time.
- The daemon runs as the selected user; only SCM registration crosses the administrator boundary. No credentials enter arguments, config, or logs.
- Cross-target compilation and fake SCM, peer and SSH tests cannot replace native Windows execution. Record the exact tested host and version.
- ACD-24 final acceptance waits for ACDW-22 and ACDW-33 records.

# Execution phases

## ACDW-35 — Cross-build paired MSVC binaries on Linux

- Status: waiting-on-validation
- Budget: 5 active hours maximum
- Prerequisites: owner build decision (recorded above); a Linux build environment running the CI Rust image (GitLab CI or Docker Desktop on this workstation); native Windows x86_64 runtime host (this workstation). Remaining validation needs the owner: refresh the `.\jason` service logon (sign in to Windows once with the Microsoft account password, or reinstall with `acornd install`), and a GitLab pipeline on the branch.
- Exact write set: `Makefile`, `.cargo/config.toml`, `.gitlab-ci.yml`, `.gitlab/ci/acornd.yml`, `scripts/install-xwin.sh`, `scripts/check-windows-runtime.ps1`
- Primary integration lock: CI/build
- Outcome: `make acornd-build-windows-amd64` on Linux uses `cargo-xwin` to build static-CRT `acorn.exe` and `acornd.exe` for `x86_64-pc-windows-msvc` into `bin/acornd-staging/x86_64-pc-windows-msvc/`. A `build-acornd-windows-amd64` CI job installs `cargo-xwin` through `scripts/install-xwin.sh` (as `install-zigbuild.sh` does, leaving `Dockerfile.rust` to the mise plan), installs `llvm` and `lld`, and caches the SDK under `XDG_CACHE_HOME/cargo-xwin`. The runtime check also rejects MSVC runtime DLL imports and runs with `x86_64-w64-mingw32-objdump` on Linux. The inline acornd jobs in `.gitlab-ci.yml` are removed so `.gitlab/ci/acornd.yml` is the single definition.
- Focused validation: Done (see current evidence): image build, runtime check both ways, native version, foreground, auth and named-pipe checks, and the CI key check. Remaining: run the cross-built `acornd.exe` as the installed service (swap it into `target\debug\acornd.exe`, `sc start acornd`, `/readyz` 204, `sc stop acornd` with exit 0, restore), and see `build-acornd-windows-amd64` pass in GitLab with the linux acornd jobs unchanged.
- Handoff: Record image, `cargo-xwin` and SDK versions and the native run results, then remove ACDW-35 and release the CI/build lock.

## ACDW-17 — Sign and publish Windows release bundle

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDW-35; accepted signed bundle verification; protected release signing access available to the Linux release job
- Exact write set: `.gitlab/ci/acornd.yml`, `scripts/package-acornd.sh`, `scripts/upload-binaries.sh`
- Primary integration lock: CI/build
- Outcome: The Linux release job packages, signs, verifies and publishes `acornd-v<version>-x86_64-pc-windows-msvc.tar.gz` with `acorn.exe` and `acornd.exe`. `scripts/package-acornd.sh` accepts the Windows target and checks PE x86-64 headers for it.
- Focused validation: Package and sign on Linux, run `acorn daemon verify-bundle` on Linux and on this workstation, check target metadata, then download the published artifact on Windows and run the pair.
- Handoff: Remove ACDW-17 after recording artifact and builder evidence; release the CI/build lock.

## ACDW-33 — Accept local signed activation on Windows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDW-17; accepted Windows local control (see current evidence); native Windows OS test environment with a signed bundle available
- Exact write set: `crates/acorn-cli/src/commands/daemon/mod.rs`, `crates/acorn-cli/src/commands/daemon/install.rs`, `crates/acorn-cli/src/commands/daemon/bundle.rs`, `crates/acorn-daemon/src/install/mod.rs`, `crates/acorn-daemon/src/install/windows.rs`, `crates/acorn-daemon/acceptance/windows-mvp.md`, and the named Windows OS test environment
- Primary integration lock: External Windows service host
- Outcome: Activate and replace a verified paired Windows bundle through SCM, preserve user data, and restore the prior release after failed readiness.
- Focused validation: On the Windows OS test environment, run bundle install/reinstall/upgrade, signature and target rejection, local control and jobs, failed-readiness rollback, and data-preserving uninstall.
- Handoff: Record native Windows OS release and rollback evidence before removing ACDW-33.

## ACDW-19 — Extend SSH transfer and control to Windows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDW-17 and ACDW-33
- Exact write set: `crates/acorn-cli/src/commands/daemon/remote.rs`, `crates/acorn-cli/src/commands/daemon/tests.rs`, `CommandLineHelp.md`, `README.md`
- Primary integration lock: CLI contract
- Outcome: Detect Windows x86_64 over SSH, verify and transfer its signed bundle, invoke native SCM activation and fixed host commands, and check transferred bytes and readiness without moving the token.
- Focused validation: Fake Windows SSH tests for target selection, transfer, quoting, elevation denial, and rollback.
- Handoff: Remove ACDW-19 before Windows SSH host acceptance.

## ACDW-22 — Accept SSH installation on Windows

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: ACDW-19 and ACDW-33; named native Windows OS SSH test host or VM, administrator approval, and provisioned service account
- Exact write set: named Windows SSH test host and its Service Control Manager
- Primary integration lock: External Windows service host
- Outcome: Prove signed remote install, update, control, logout/reboot persistence, rollback, and uninstall on Windows.
- Focused validation: On the Windows OS test host, capture SCM status, health, job report/history, before/after version, logout and post-reboot results, rollback, and uninstall without exposing credentials.
- Handoff: Remove ACDW-22 after preserving host/version evidence in durable deployment documentation.

