# Signed Windows bundle acceptance

Status: accepted for local signed activation. SSH acceptance is separate (ACDW-22).

Observed December 23, 2026 EST on the owner's Windows 11 Pro x86_64 workstation (NT 10.0.26300.10251), service user `EXIA\jason`, a Microsoft-account-linked local administrator. The CLI was built from the ACDW-33 working tree on `cca3b1bf`. The bundle was the published `acornd-v0.9.0-x86_64-pc-windows-msvc.tar.gz` (SHA-256 `339f375943d997e8678c4e560004fd82f60bdcb4fc63b65c95806fa6104ceb8c`). The owner answered the UAC and credential prompts; no password was recorded.

| Check | Native observation |
| --- | --- |
| Unmarked service | With a source-built `acornd` service registered, `acorn daemon install --bundle` refused before staging anything. |
| Rejection | A bundle with one appended byte failed signature verification, and a Linux bundle name was refused. No service was registered and no staged release remained. `releases` was accessible only to the user, Owner Rights, SYSTEM and Administrators. |
| Install | Exit 0. The automatic service ran `acornd.exe` and `config.jsonc` from the release directory as `.\jason`; `active-release` named that directory. `/readyz` returned 204 and `/rpc` without a bearer 401. |
| Job control | Without `--config`, `list`, `run`, `pause`, `resume` and `history` used the active release. Startup run 15 finished with exit 70, the fixture's 8 deliberate findings; manual run 16 was accepted and running when sampled. |
| Reinstall | Exit 0 into a new release directory; the earlier one stayed. Token and run history were unchanged. |
| Failed readiness | A config whose RPC port was occupied exited 70. The prior release was registered again, `/readyz` returned 204, job control worked, `active-release` was unchanged and the failed release directory was removed. |
| In-place update | The v0.9.0 `acornd.exe` predates this path, so a source-built `acornd install` was run over the signed service. The service moved to the new paths and kept its account, DACL entry and restart actions. System event 7045 (service created) was logged for the four earlier registrations but not for this one, so the stored credential was reused. Unelevated `restart` then exited 0. |
| SSH refusal | With `SSH_CONNECTION` set and no administrator rights, `acornd install` failed with a permission error and left the service unchanged. This simulates an SSH session; no SSH host was used. |
| Refused approval | The first final `uninstall` ended when its UAC prompt was cancelled. It exited 70; the service, marker, token and history remained. |
| Uninstall | The repeated `acorn daemon uninstall`, with approval, exited 0. The service, its registry key, its process and `active-release` were gone. The token, all 24 runs, both release directories with their configs, and the source config remained. |

Not covered: an update between two signed Windows releases (v0.9.0 is the only one), rollback after a refused approval, a rejected stored credential, a domain account, logout and reboot persistence, and any live SSH host (ACDW-22).

Review fixes made after this run changed the elevated install script (group list encoding, startup type, stop and start handling, and restoring paths after a rejected credential), the account and service path lookups, and the check for an existing service. They passed automated tests, but were not repeated against the real Service Control Manager; ACDW-22 must cover them.
