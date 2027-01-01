# acornd: persistent jobs and APIs

`acornd` runs configured `check` and `gather` jobs when inputs change or on a schedule. It also serves ACORN's authenticated JSON-RPC and gRPC APIs. Use `acorn daemon` to install the service and control its jobs; use `acornd run CONFIG` when you need to run it in the foreground.

The signed bundle workflow below is available locally and over SSH on Linux and Windows x86_64. Local macOS service registration uses paired source-built `acorn` and `acornd` binaries. Signed macOS bundles and macOS SSH management are separate work.

## Prepare a configuration

Save an [ACRE configuration](../configuration.md) on the machine that will run the service. This example enables local JSON-RPC and one file-change job:

```jsonc
{
  "schemaVersion": "2.0.0",
  "daemon": {
    "bind": { "grpc": null, "rpc": "127.0.0.1:8001" },
    "jobs": [
      {
        "id": "project-check",
        "root": "/home/alice/project",
        "input": "activity.json",
        "kind": "check",
        "triggers": { "onChange": true }
      }
    ]
  }
}
```

Replace `root` with an existing absolute project directory and `input` with an existing path inside it. For macOS, use a path such as `/Users/alice/project`; for Windows, `C:/Users/alice/project`. Keep the configuration private to the service user (`chmod 600 PATH` on Linux and macOS). The JSON-RPC listener is needed for `acorn daemon` job commands; this example disables the optional gRPC listener. See [Serve](serve.md) for the API transports and authentication.

## Install locally on Linux

Get the signed archive for the host architecture and keep its detached `.minisig` file beside it. The archive contains a matching `acorn` and `acornd` pair. From the account that will own the service, run:

```sh
acorn daemon verify-bundle /path/to/acornd-vVERSION-TARGET.tar.gz
acorn daemon install --config /absolute/path/to/.acorn.jsonc \
  --bundle /path/to/acornd-vVERSION-TARGET.tar.gz
acorn daemon service-status
acorn daemon list
```

Replace `VERSION` and `TARGET` with the archive's published version and Linux target, such as `x86_64-unknown-linux-musl`. The signed installer stages the paired binaries, activates the service, checks readiness, and rolls back if readiness fails. To keep the user's systemd service manager running after logout, add `--linger` to `install` if lingering is not already enabled and your account is authorized to enable it. Check with `loginctl show-user "$USER" -p Linger`. An administrator can enable lingering when required.

Source-built Linux installation is also supported: put matching `acorn` and `acornd` binaries in the same persistent directory and run `acorn daemon install --config /absolute/path/to/.acorn.jsonc`. The source-built path requires an existing private daemon token. Uninstall a source-built service before its first signed installation; later signed bundles can update an existing signed service.

## Install locally on macOS

Build matching `acorn` and `acornd` binaries and place both in a persistent, owner-only directory. Keep the configuration there or at another private absolute path. Do not register binaries or configuration files under a temporary build directory: launchd needs those paths after reboot.

Before the first install, create an owner-only, nonempty token at `~/Library/Application Support/org.ornl.acorn/daemon/token`. One way to create it is:

```sh
DATA="$HOME/Library/Application Support/org.ornl.acorn/daemon"
umask 077
mkdir -p "$DATA"
chmod 700 "$DATA"
[ -e "$DATA/token" ] || openssl rand -hex 32 > "$DATA/token"
chmod 600 "$DATA/token"
```

Run the paired CLI as the selected unprivileged user, using the persistent configuration path:

```sh
/absolute/path/to/acorn daemon install --config /absolute/path/to/.acorn.jsonc
/absolute/path/to/acorn daemon service-status
/absolute/path/to/acorn daemon list --config /absolute/path/to/.acorn.jsonc
```

Installation may ask for administrator authentication to register a system LaunchDaemon. `acornd` itself runs as the selected user. `--linger` applies only to Linux. The macOS source-built service and its job control passed local reboot and logout acceptance; signed bundle activation and SSH management are not available there yet.

## Install locally on Windows

Get the signed `x86_64-pc-windows-msvc` archive and keep its `.minisig` file beside it. In PowerShell, from the account that will own the service and without starting it as administrator, run:

```powershell
acorn daemon verify-bundle C:\path\to\acornd-vVERSION-x86_64-pc-windows-msvc.tar.gz
acorn daemon install --config C:\path\to\.acorn.jsonc --bundle C:\path\to\acornd-vVERSION-x86_64-pc-windows-msvc.tar.gz
acorn daemon service-status
acorn daemon list
```

The installer creates an owner-only data directory and token, asks for administrator approval, and then asks for the account's password, which goes only to the Windows Service Control Manager. For an account linked to a Microsoft account, use that account's password, not a PIN. Updating a service installed by a release later than v0.9.0 asks for approval but not for the password. As on Linux, a failed readiness check restores the prior release. `--linger` does not apply: the service starts with Windows.

Uninstall a source-built service with `acorn daemon uninstall` before its first signed installation.

## Run Oakley's assistant service

`acornd` can keep [Oakley's assistant service](serve.md#oakleys-assistant-service) running. Turn it on in the configuration file you installed `acornd` with:

```jsonc
{
  "daemon": {
    "assistant": { "enabled": true }
  }
}
```

It uses the same defaults as `acorn serve assistant`: the `llama3.1:8b` model in Ollama on this computer. To change them, add an [`assistant` section](serve.md#oakleys-assistant-service) to the same file.

To answer through [an installed agent](serve.md#installed-agents), set `"provider": { "type": "acp", "agent": "claude" }` in that section. The agent, and for Claude and Codex its [extra npm package](../../browser/oakley.md#use-claude-codex-github-copilot-or-opencode), must be installed, and the agent signed in, for the account that runs `acornd`. A background service often has a shorter `PATH` than your terminal, so if `acornd` cannot find the agent, give its full path as `"executable"`. The folder in that path is also searched for Node.js, which the Claude and Codex packages need. If `node` is in another folder, add that folder to the `PATH` of `acornd` itself.

Keep the other `daemon` settings, then load the change and check the service. How you load it depends on how `acornd` was installed.

A **signed bundle** gives `acornd` its own copy of the configuration, so `reload` does not see your edit. It also copies the `.env` file beside your configuration, if there is one. Install the same bundle again after you change either file:

```sh
acorn daemon install --config /absolute/path/to/.acorn.jsonc \
  --bundle /path/to/acornd-vVERSION-TARGET.tar.gz
acorn daemon service-status
```

A **source build**, which includes every install on macOS, reads your file directly. Name it in both commands unless it is at the default path:

```sh
acorn daemon reload --config /absolute/path/to/.acorn.jsonc
acorn daemon service-status --config /absolute/path/to/.acorn.jsonc
```

`service-status` waits up to 35 seconds for a service that is starting, then reports it as `running`, with its address. The access bearer that Oakley asks for is in the file `assistant-access`:

| System | File |
| --- | --- |
| Linux | `~/.local/share/acorn/assistant-access` |
| macOS | `~/Library/Application Support/org.ornl.acorn/assistant-access` |
| Windows | `%LOCALAPPDATA%\ornl\acorn\data\assistant-access` |

If the service stops unexpectedly, `acornd` starts it again, waiting longer after each failure. After five failures in a row it reports `failed` and stops trying until you reload. A restart uses the settings that were loaded last, not later edits to the file. Set `"restart": "never"` beside `enabled` to turn restarts off. `acornd` never reads the chat.

Every `reload` starts the assistant service again, so it picks up a replaced provider key or access bearer. That ends open chats, and Oakley has to connect again.

A hosted provider behind a proxy works when `HTTPS_PROXY`, and `NO_PROXY` if you need it, are set for `acornd` itself. A background service does not inherit them from your terminal.

## Install and control a host over SSH

Put the private configuration and its project files on the host first. The `--config` path below is **on that host**; the `--bundle` path is **on the computer running `acorn`**. SSH must already work with noninteractive authentication.

```sh
acorn daemon verify-bundle /local/path/acornd-vVERSION-TARGET.tar.gz
acorn daemon --host lab-linux install \
  --config /home/alice/.config/acorn/.acorn.jsonc \
  --bundle /local/path/acornd-vVERSION-TARGET.tar.gz
acorn daemon --host lab-linux service-status
acorn daemon --host lab-linux list
acorn daemon --host lab-linux history project-check --limit 10
```

`lab-linux` can be an SSH alias or an `ssh://user@host` URI. The CLI detects the Linux architecture, verifies the archive and signature locally, checks the transferred bytes, and invokes the paired host CLI to install and check readiness. The control token stays on the host. To keep the service running after logout, arrange `Linger=yes` for its user or add `--linger` to the install command when the host permits it.

On a Windows x86_64 host, install the service once from a desktop session there, because an SSH session cannot show the approval and password prompts. After that, the same `--host` commands update, control and uninstall it. Connect as the account that runs the service, which must be a member of Administrators for `install` and `uninstall`, and give `--config` an absolute Windows path such as `C:/Users/alice/.acorn.jsonc`. The service must have been installed by a release later than v0.9.0.

If you omit `--bundle`, a release CLI can use its embedded package registry. A CLI without an embedded release URL needs `--release-url HTTPS_BASE_URL` for a public registry. Access-controlled registries require a locally downloaded archive and adjacent `.minisig` passed with `--bundle`; global `--offline` mode also requires `--bundle`.

## Manage jobs and update the service

The same subcommands work locally or, on Linux and Windows, with `--host HOST` after `daemon`:

```sh
acorn daemon status project-check
acorn daemon run project-check
acorn daemon history project-check --limit 10
acorn daemon pause project-check
acorn daemon resume project-check
acorn daemon reload
acorn daemon restart
acorn daemon stop
acorn daemon start
```

`reload` applies a complete change to the configured jobs without restarting `acornd`. After a signed installation it reads the installed copy of the configuration, so run `install` again to apply an edit to your own file. Changing a listener address or TLS settings requires `restart`. For local job commands using a non-default configuration path, pass `--config PATH` to the command, as in the macOS example. `service-status` shows the operating system's service state, and the assistant service's when the configuration has one; `status` shows one job and its latest run.

Install a newer signed bundle with the same `install --config ... --bundle ...` command to update the service. A failed readiness check restores the prior release. `acorn daemon uninstall` (or `acorn daemon --host HOST uninstall`) removes the service registration and socket but keeps the configuration, token, history, and reports. Uninstall does not purge that data.

Run `acorn daemon --help` and `acorn daemon <command> --help` for the exact options in your installed CLI.
