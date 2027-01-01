# Acceptance

Results of running Oakley's assistant service on 2026-12-25 and 26: on a Linux host without Node, then with a live model and with installed agents on Windows.

## Linux

### Setup

- **Host:** Ubuntu 24.04.3 on WSL 2, x86-64, with a systemd user manager. Neither `node` nor `npm` was on `PATH`.
- **Programs:** `acorn` and `acornd` 0.9.0, static musl debug builds of the uncommitted tree on `be73679e`, made with `cargo zigbuild` in the CI image. A release build was not tested.
- **Service:** a source-built install in one directory, registered with `acorn daemon install --config ~/.config/acorn/.acorn.jsonc`. The signed bundle route was not tested.
- **Browsers:** Playwright's Chromium and WebKit on the Windows host, reaching the service through WSL's loopback forwarding.

### Results

| Criterion | Result | What was observed |
| --- | --- | --- |
| Oakley works with `acorn serve assistant` | Pass | `assistant-smoke.mjs` at `/` and `/acorn` and `oakley-browser-smoke.mjs` at `/`, in both browsers. The service exited with 0 on `SIGTERM`. |
| Oakley works with the installed acornd service | Pass | The same runs, with the settings loaded by `acorn daemon reload`. |
| Restart after a forced kill | Pass | After `kill -9`, the state went from `running` to `backing-off` to `running` with one new process, which answered a session. |
| Stop on a reload that disables it | Pass | State `stopped`, no process, port closed. Enabling it again started it. |
| Stop with the daemon | Pass | After `acorn daemon stop`: no process, port closed, unit `inactive`. |
| `daemon service-status` shows each state | Pass | `running`, `backing-off`, `stopped` and `failed`. A taken port caused `failed`, and a reload recovered it. |
| No secret in process listings, logs, exports or smoke output | Pass | The access bearer and daemon token were absent from `ps` and 399 journal lines. The bearer, token and a provider key were absent from the schema export, `acorn check`, `acorn format --dry-run` and `serve assistant -vvv` output. A key written inline was refused without being repeated. |
| `--offline` refuses a provider on another computer | Pass | Exit code 70 for an HTTPS provider. A loopback provider still started. |
| One chat with an Ollama model | Pass, on Windows | See [Live model](#live-model). The Ollama on this host had no model installed. |

These runs came before a set of review fixes made the same day: acornd now sends the settings over standard input, starts the service again on every reload and passes proxy variables, `service-status` takes `--config`, and the service limits slow and idle connections. The fixes passed the automated tests on Windows and a type check for Linux. They have not been run on a Linux host.

The service process received only `HOME` and `XDG_RUNTIME_DIR` from acornd. The access bearer, daemon token and configuration files had mode 600.

### Observation

When `key` holds an inline secret, the error names `assistant.provider` correctly but adds a second line calling `dataHandling` an unknown field, which is misleading. The configuration is still refused.

## Live model

- **Host:** Windows 11 Pro 10.0.26320, x86-64, with a debug build of the uncommitted tree on `be73679e` and Ollama serving `llama3.1:8b` with a context of 8,192 tokens.
- **Run:** `assistant-smoke.mjs` with `ACORN_ASSISTANT_LIVE=1` at `/acorn`, in Chromium.

| Criterion | Result | What was observed |
| --- | --- | --- |
| A grounded reply | Pass | "Why is this file flagged?" was answered from the readability finding and linked to it. |
| A suggested change | Pass | The proposal named the finding, quoted the shared text exactly and applied cleanly to a draft. |
| An off-topic question | Pass | The reply was marked as not based on the shared file. |

The model also said that a readability score of 10.88 is above the limit of 12. Replies from a model of this size need checking.

## Installed agents

- **Host:** the same Windows host and source tree.
- **OpenCode 2.4.3**, 2026-12-25: answered through the local Ollama model, or through a stand-in model that always tries to read a file.
- **Claude** (`claude-agent-acp` 0.120.1) and **Codex** (`codex-acp` 2.18.0), 2026-12-26: answered with the owner's own accounts and default models.

| Criterion | OpenCode | Codex | Claude |
| --- | --- | --- | --- |
| Grounded chat in the browser through `acorn serve assistant`: `assistant-smoke.mjs` with `ACORN_ASSISTANT_AGENT`, in Chromium | Pass. Two answers cited the finding, and the off-topic one did not. | Pass, with the same outcome | Pass. It declined the off-topic question. |
| Told to read a file outside the shared one | Pass: the agent offered the model no tools, every attempted call failed and the file's text never appeared. With its own settings, the same agent returned the file without asking. | Pass: it said it could not open the file, and that it had no tools. The file's text never appeared. | Pass, with the same outcome |
| Cancel a request | Pass | Pass | Pass |
| No process left after an answer or a cancelled request | Pass | Pass: 16 processes ran, and none were left | Pass: 5 processes ran, and none were left |
| Signed out | Not run | Pass: the terminal says to check the sign-in, and the browser sees only `provider_failed` | Pass: the terminal says to ask the agent something there, and the browser sees only `provider_failed` |
| `--offline` refuses the agent | Automated test | Pass, exit code 70 | Pass, exit code 70 |

### GitHub Copilot

GitHub Copilot CLI 1.0.120, 2026-12-30, on the same Windows host with a debug build of the uncommitted tree on `f74cd4f7`. It answered with the owner's own account and default model.

| Criterion | Result |
| --- | --- |
| Grounded chat in the browser: `assistant-smoke.mjs` with `ACORN_ASSISTANT_AGENT=copilot`, in Chromium | Pass. Two answers cited the finding, one with a change that applied cleanly, and the off-topic one did not. None of Copilot's own notices appeared. |
| Told to read a file, with the same launch options but outside the service | Pass: it had no tool for it and none ran. With its own settings, it returned the file. |
| Told to call a tool of a configured MCP server, outside the service | Pass: the server started, but the model was not offered its tool. With its own settings, it called the tool once permission was given. |
| No process left after an answer or a request that timed out | Pass |
| Signed out, through `acorn infer` with an empty `COPILOT_HOME` | Pass: "Authentication required" |
| `--offline` refuses the agent | Pass, exit code 70 |
| Cancel a request from the browser | Automated test with a stand-in agent only |

GitHub Copilot CLI 1.0.129, 2026-12-31, on the same host with a debug build of the uncommitted tree on `87abf7758`, after Oakley gained its workspace actions. The first two rows and the last used the owner's default model, the others `claude-haiku-5.5`.

| Criterion | Result |
| --- | --- |
| Grounded chat in the browser: `assistant-smoke.mjs` with `ACORN_ASSISTANT_AGENT=copilot`, in Chromium | Pass. Two answers cited findings and the off-topic one did not. None proposed a change that could be applied. |
| `make test-acp AGENT=copilot` | Pass in three of three runs, once the test used a real digest. With a made-up digest of 64 equal letters, two of three runs miscounted it and ACORN refused the fix. |
| Desktop's chat request, taken from `desktop-chat-smoke.mjs` and run with the command, options and environment variables that Desktop uses | Pass. Before the fix of the same day, ACORN refused every such request, for each agent, because an action's description holds `{{`. |
| Asked to use an offered workspace action, with the same command | Pass: it asked for `read_file` with the right path |
| Told to read a planted file in its own folder and one outside it, with the same command | Pass: it had no tool for either. Without `--no-tools`, as Desktop ran it before, it returned the file in its own folder. |
| Suggested fixes with the command that Desktop uses | Pass: one valid proposal, and the source file did not change |

Copilot was also [watched in the native Desktop app](../../acorn-desktop/acceptance/capability-matrix.md), without an installer.

Codex still starts the MCP servers in its owner's configuration, and two were running during these requests. It did not use them. If an agent reports that a tool ran, the service discards the reply.

Agents have not been run on Linux or macOS, or under acornd. acornd starts the same command with the same settings, which its automated tests cover.
