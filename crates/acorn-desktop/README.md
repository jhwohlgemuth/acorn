# ACORN desktop

The development Tauri 2 application embeds the same Dioxus workspace as `acorn-web`.
It is not yet a signed release. Native and browser manual acceptance is deferred
at the owner's request; Windows has not been exercised. Linux build evidence is
recorded in [acceptance/linux.md](acceptance/linux.md).

## Build and run

Install the platform prerequisites in https://v2.tauri.app/start/prerequisites/
and the Tauri 2 CLI (`cargo install tauri-cli --version '^2' --locked`).
Use the workspace Rust toolchain, Node and the existing browser tooling.

- `make desktop-dev` stages the version-matched ACORN companion, then starts the
  coordinated Dioxus (127.0.0.1:8080) and Vite (127.0.0.1:8083) watchers.
- `make desktop-build` builds the shared release frontend and native executable.
- From this directory, `cargo tauri build --config tauri.bundle.conf.json` creates
  local unsigned platform bundles including the fixed companion. For Linux
  packaging, use the verified container recipe below.
- `make desktop-check` checks the native crate. Plain workspace checks do not
  require a built browser or companion; those are application packaging inputs.

`stage-companion.py` accepts only this checkout's `target/debug/acorn` (or
`acorn.exe`), checks its version against the workspace, and records SHA-256.
The desktop build embeds that digest. Every chat request verifies the bundled
executable before invoking it; there is no PATH fallback for the companion.
Linux staging prepares the companion RPATH and OpenSSL resources before hashing.
Development bundles currently contain a debug companion. Release optimization,
signing and distribution remain ABW release work.

## Protected credentials

The desktop Host page can save, replace, check and delete credentials in macOS
Keychain, Windows Credential Manager or Linux Secret Service through keyring 4.2.
Linux requires a running session D-Bus service and an unlocked Secret Service
collection, such as GNOME Keyring. An unavailable or locked store produces an
error; there is no plaintext fallback.

Each entry is scoped to its provider or agent, normalized origin and case-sensitive
profile name. Use the same three values to check or delete it after restarting.
Saving or replacing requires explicit consent. Password fields clear after the
operation; only scope, an opaque identifier and presence status return to the UI.
Secrets never enter generated script source, browser storage or companion arguments.
Endpoint profiles can be selected explicitly by Oakley and MCP HTTP operations.
The exact normalized origin and profile must match; a missing entry never falls
back to an ambient API key. Installed ACP agents continue to use their existing
native authentication. Other credential kinds remain storage-only.

The default desktop tests cover consent, scope isolation, normalized origins,
replacement/deletion, forged fields, redaction and unavailable stores. The ignored
`test_real_protected_store_lifecycle` fixture creates a unique synthetic entry,
reopens it in a fresh process, replaces it and deletes it. Run it explicitly with
`cargo test -p acorn-desktop test_real_protected_store_lifecycle -- --ignored` on
an unlocked store. The separate `test_real_protected_store_unavailable` fixture
is only for an isolated environment without a usable store. Both Linux tests
use disposable containers; no user credentials are inspected or modified.

## Oakley chat

Click Oakley, choose an installed and authenticated Claude, Codex or OpenCode ACP
adapter, and explicitly allow transmission before sending a message. Sharing the
selected file is separately opt-in; its text and current portable validation
findings are previewed. Changing the agent or shared content invalidates consent.
Use Validate selected research activity to run the existing portable validator locally, then review and share its findings. Validation does not contact the agent.
The transcript is memory-only. Clear conversation removes it and resets consent.

For endpoint chat, select **OpenAI-compatible endpoint / Ollama**, enter an origin
and model, and choose Chat completions or Responses. Local Ollama commonly uses
`http://localhost:11434` with Chat completions. Remote origins require HTTPS and
a saved **Endpoint** credential with the same origin/profile; local endpoints may
run without authentication. Endpoint URLs cannot embed credentials or paths.
Offline mode permits loopback endpoint chat and prevents installed ACP requests.
Changing the target, model, profile, authentication choice or offline setting
clears the transcript and requires fresh sharing consent. Provider credentials
are passed only through the native child environment and are redacted if echoed
in a response.

The native backend runs the fixed `acorn ask run metadata-chat` prompt using
`DenyMutation`, the same grounded prompt used by terminal Ask. This MVP explains
metadata and findings; it does not implement terminal slash commands, automatic
fixes or the ACK CopilotKit reviewed-edit workflow. The Desktop page offers native checks separately.
No file paths, shell commands, argument vectors or executable selectors cross IPC.
The closed command inventory is in the [capability matrix](acceptance/capability-matrix.md); all permissions are restricted to the bundled main window. Native dialogs own file selection; only a basename and bounded text return to the frontend. Exports use a native Save dialog and atomic replacement; cancellation preserves the current document. Installed adapter authentication stays in the native CLI environment.
No provider is contacted merely by launching the application or opening chat.

Messages are limited to 8 KiB, selected context to 128 KiB, serialized requests and
captured responses to 256 KiB, and supplied history to 20 turns. The CLI receives a
60-second timeout; the managed companion gets a 75-second process-group deadline.
Cancel uses `acorn-cmd`'s supervised process-group cleanup. Temporary prompt data is
removed when the request completes; Unix staging directories have mode 0700.
Agent errors are summarized rather than exposing native stderr to the webview.
The browser keeps its current Oakley preview and never invokes native commands.

## Asset boundary

Production loads `target/dx/acorn-web/release/web/public`, with no remote production
URL and no HMR origins. Development CSP permits only the two documented loopback
servers. Dioxus's audited `document::eval` bridge requires `unsafe-eval`; WASM
requires `wasm-unsafe-eval`. Inline styles support the existing shared components. Tauri automatic CSP modification is disabled only for `style-src`, so nonce/hash insertion cannot override the intended inline-style allowance. The shared HTML uses stylesheet event listeners rather than inline event handlers.
No filesystem, shell, opener, updater or generic process plugin is enabled.

Icons derive from `docs/src/_assets/dark/app-icon.svg`. Generate the 512px PNG with
`rsvg-convert -w 512 -h 512`, then use Pillow RGBA Lanczos resizing for 32px, 128px
and 256px PNGs and Pillow ICO/ICNS export. The canonical SVG is unchanged.

## Deferred acceptance

Verify offline native launch and every shared route, local file/folder selection
and exports, dev watcher shutdown and hot reload, both themes and reduced motion,
keyboard/focus behavior, negative IPC permissions, real installed-agent success,
refusal/cancellation/timeouts, companion tampering, and packaged resource digests.
Native folder loading uses a capability-scoped directory and no-follow descendant opens, capped at 500 text files, 2 MiB per file, 32 MiB total, 20 path components and 10,000 visited entries. Symlinks, non-UTF-8 files and unsupported binary/image files are counted as skipped; the shared workspace tree receives relative names only. The full ABW host capability matrix remains separate implementation work.

## Automated checks recorded during implementation

Native compilation, strict desktop/host Clippy, 9 default desktop boundary tests and 38 host
tests passed on macOS arm64. These include fixed-companion invocation, integrity
failure, input bounds, atomic saves, nested folder ordering and outside-root symlink
rejection. The 28 browser effect tests and 11 release-inventory tests passed.
`make web-pages` builds one shared WASM payload with ten operation exports.
The fixture chat smoke passed: `node crates/acorn-web/scripts/desktop-chat-smoke.mjs target/dx/acorn-web/release/web/public`. It checks file/folder cancellation intake, consent, replies/news, cancellation, agent reset, clear and keyboard close. It is not a live provider acceptance test.

The unsigned macOS arm64 development bundle at
`target/desktop-validation/debug/bundle/macos/ACORN.app` was launched locally: the
shared Home screen rendered and Oakley opened its chat panel with consent unchecked.
The fixture smoke also passed under the production CSP, including companion verification, native checks and browser isolation. A separate live Codex ACP smoke using the native environment allowlist returned the exact synthetic reply and provenance; no workspace content was shared. The broader manual acceptance above remains open.

## Linux development builds

Use native x86-64 and ARM64 hosts with Docker. The build image uses Ubuntu 22.04
for its glibc baseline, Rust 1.98.0, Node 20.19.2 and Tauri CLI 2.13.0. It copies the pinned Rust toolchain from the official Rust image; host packages
and existing worktrees are untouched.
The Python staging helper supports Python 3.10 with `python3-tomli`.

Prepare an isolated source copy with the same built frontend at
`target/dx/acorn-web/release/web/public`, then run:

```sh
docker build -f crates/acorn-desktop/Dockerfile.linux -t acorn-desktop-builder crates/acorn-desktop
docker run --rm -v "$PWD:/work" acorn-desktop-builder sh crates/acorn-desktop/build-linux.sh
```

The script builds the native companion, runs focused tests and strict Clippy,
embeds the staged shared frontend, then creates unsigned development Debian and
AppImage packages under `target/debug/bundle/`, then verifies their extracted
contents and checksums offline. Both Rust binaries use the debug
profile with debug symbols disabled; this is not a signed or optimized release.
Build each architecture on its native host. Keep the source copy isolated because
Cargo and Tauri write generated files within it.

The shared **Desktop** page verifies the bundled companion without provider credentials. Every Oakley call also checks its exact version and digest before sending context. Child environments are restricted to platform settings and the selected agent’s supported authentication variables; native agent configuration remains accessible. See the [capability matrix](acceptance/capability-matrix.md) for the full CLI inventory and remaining desktop functions.

Chat, check and export workspaces stage an empty `.env` so the companion cannot
reload filtered environment variables from a parent directory. The real-companion
`test_real_chat_blocks_parent_dotenv` regression uses an isolated temporary parent
and a fake ACP version probe; it does not contact a provider. Run it with
`ACORN_DESKTOP_TEST_COMPANION` pointing to the checkout-built CLI and `--ignored`.

The native text picker offers the workspace's accepted metadata extensions:
`.cff`, `.json`, `.jsonld`, `.md`, `.rdf`, `.ttl`, `.txt`, `.yaml` and `.yml`.
Check and export source selectors map the bare format name `zon` to the CLI's
canonical `.zonf` staging extension. The real native-format regression covers
ZON export, re-import and schema checks.

Local checks request `--output json-report` from the pinned companion. Its
`execution.version = 1` section retains per-standard category states and reasons,
including offline Link skips and categories disabled by the user. Unsupported
standard/category pairs remain unsupported even when also selected for skipping.
“Executed” means the check ran; its findings may still contain failures. The
ordinary CLI `--output json` response keeps its existing checks/fixes shape.

The Desktop page also runs checks over a selected text snapshot and offline host diagnostics. Category controls use the selected standard’s capabilities; online checks require explicit content-bound consent. Prose requires an existing Vale installation selected in a native dialog. Local reports are capped at 2 MiB and two minutes, can be cancelled, and never change the original source. Full category/status and cross-platform acceptance remains open.

Completed check reports identify the original filename and retain the checked
content and options. Changing the selection, its contents or the check settings
hides the old findings and marks the report stale. Host diagnostics remain
independent of file selection. The production-CSP smoke exercises these transitions
and verifies that every native picker extension is accepted by the workspace.

## Native export

The shared Skill page's **Download SKILL.md** uses the same native text Save
dialog. The production-CSP fixture checks exact bundled bytes, cancellation and
redacted save failures. Native live-dialog acceptance and verified full-folder
release export remain open under ABW-22.

The Desktop page prepares fact sheets or since-filtered logbook updates from the selected RAD snapshot. Check for an installed Chrome/Chromium renderer, select the document options, and choose **Prepare export**. A prepared artifact can be saved through the native dialog or discarded. Changing the selected content or options disables saving until preparation runs again. Cancelling Save consumes the draft; prepare it again to retry.

Preparation uses the verified companion, explicit offline mode, a private source copy and renderer profile, a two-minute deadline and shared cancellation. It does not install a renderer. A single artifact of at most 16 MiB stays in native memory; only an opaque generation, suggested filename and byte count reach the webview. Native Save atomically replaces the chosen destination. Renderer paths, destination paths and artifact bytes never cross IPC. Referenced image files are not included in the selected text snapshot; the existing renderer may resolve external assets, so CLI offline mode is not a browser network sandbox.

Automated macOS checks cover real fact-sheet and logbook-update PDFs, malformed input, missing renderer, cancellation cleanup, forged paths, linked artifacts, size bounds, one-shot drafts and binary replacement. The fixture browser smoke covers renderer readiness, option freshness, discard and cancelled Save. Real PDF tests also pass with isolated Chromium on x86-64 and ARM64 Linux. Native dialogs, packaged UI behavior and multi-project report workflows still need acceptance or implementation.

Verified native output formats are PDF, PowerPoint, CFF, JSON, JSONL, Markdown, YAML, ZON and DOCX logbook updates. Only PDF requires Chrome. DOCX and Markdown updates require a cutoff; PDF presentation settings do not apply to the text formats. Same-format JSON export preserves the current bytes, matching the CLI's no-conversion behavior. ZON uses the CLI's `.zonf` extension. PowerPoint asks for a reference deck in a native picker when preparation starts; BagIt needs a directory workflow. JSON-LD/RDF/XML/Turtle fixture failures are recorded in ABW-47 and those formats are not offered as native outputs yet.

PowerPoint uses a reference deck selected in a native picker for each preparation. Its path and bytes stay native; a private copy is passed to the companion. Reference and output files are each capped at 16 MiB. Missing/invalid references fail without saving. The existing fixture produced a PPTX with well-formed OOXML and the expected populated slide; `python-pptx` successfully opened it.

## Outbound MCP tools

On the Desktop page, explicitly trust and select an existing ACRE JSON file
containing a `mcp` section. Selection does not launch a process or contact a
server. The native app retains a bounded snapshot and returns only a generation,
filename, server aliases, read-only tool choices, transport kinds and HTTP origins.
Replacing the selection invalidates old generations. Use absolute executable
paths or PATH command names and absolute paths in process arguments.

Confirm the displayed server and JSON arguments before listing or calling tools.
The pinned companion retains its configured allowlist, live-catalog checks and
mutation denial. Offline mode permits eligible local process tools and rejects
HTTP servers. For authenticated HTTP, select a saved **Endpoint** profile scoped
to the server's exact origin. Ambient credential-variable names in the selected
configuration are replaced by a native-only token variable for that operation.
Only the selected server is staged; other configuration sections are excluded.

Configuration input is capped at 256 KiB and 16 servers, each with at most 128
tools. Arguments are bounded JSON objects of at most 64 KiB; results are capped
at 1 MiB/16,384 lines with a 40-second operation deadline and shared cancellation.
Errors hide native configuration and credentials. Server descriptions and replies
are displayed as inert text and cannot grant native authority.
