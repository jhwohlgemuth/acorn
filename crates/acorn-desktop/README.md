# ACORN desktop

November 30 UI and bot checks: the production frontend passes the Chromium and
WebKit desktop-IPC smoke, including reviewed category selection, source/settings
freshness, credential scope/redaction, and both raw Skill and full archive Save
success, cancellation and failure. The archive request carries only its bundled
version and SHA-256. Intake uses the shared choice control.
Needle smoke is opt-in with `ACORN_ACCEPT_DEFERRED_NEEDLE=1` while that work is
deferred. These IPC fixtures do not certify native dialogs.

The bot address is configured for each ad hoc private-network deployment; no
permanent public URL is required. Five native bot tests exercise real loopback
HTTP/SSE, exact bearer routing, snapshot projection, 401 and redirect refusal,
invalid/oversized events, disconnect and old-generation isolation. Tests use a
synthetic bearer and never read the protected store. Native all-target Clippy
passes. Deployment TLS, network reachability, browser CORS and native credential
dialogs still need checks on the actual network.

The development Tauri 2 application embeds the same Dioxus workspace as `acorn-web`.
It is not yet a signed release. Native and browser manual acceptance is deferred
at the owner's request. On Windows, only Oakley's assistant service has been accepted,
on an unsigned package; see [acceptance/assistant.md](acceptance/assistant.md). Linux
build evidence is recorded in [acceptance/linux.md](acceptance/linux.md).

## Build and run

Install the platform prerequisites in https://v2.tauri.app/start/prerequisites/.
`make setup` installs the pinned Tauri CLI 2.13.0 along with the other development tools.
To install only Tauri, run `cargo install tauri-cli --version 2.13.0 --locked`.
Use the workspace Rust toolchain, Node and the existing browser tooling.

- `make desktop-dev` stages the version-matched ACORN companion, then starts the
  coordinated Dioxus (127.0.0.1:8080) and Vite (127.0.0.1:8083) watchers. It opens
  the native window only after the HTML, JavaScript module and WebAssembly payload
  are available. A listening port alone does not mean the first build is ready.
  Keep the terminal open; pressing Ctrl+C stops the native shell and both watchers.
  Use `WEB_PORT=8084` to override the frontend port for both Dioxus and Tauri.
- `make desktop-dev-test` checks readiness, native launch ordering and cleanup.
- `make desktop-build` builds the shared release frontend and native executable.
- From this directory, `cargo tauri build --config tauri.bundle.conf.json` creates
  local unsigned platform bundles including the fixed companion. For Linux
  packaging, use the verified container recipe below.
- `make desktop-check` checks the native crate. Plain workspace checks do not
  require a built browser or companion; those are application packaging inputs.

`stage-companion.py` accepts only this checkout's `target/debug/acorn` and
`target/debug/acornd` by default (`--profile release` selects optimized binaries;
`.exe` on Windows), checks their exact versions against
the workspace, and records each SHA-256. The desktop build embeds both digests.
Companion operations verify the selected bundled executable before invoking it;
there is no PATH fallback.
Linux staging prepares the companion RPATH and OpenSSL resources before hashing.
Development bundles contain debug companions. The [release builder](release/contract.md#build-native-candidates)
builds optimized companions, verifies their packaged digests, and produces candidate
evidence for final acceptance. macOS helpers are signed before their hashes are
embedded. Actual signed builds, installation acceptance and publication remain open.

The Desktop page uses collapsible sections with the shared Settings choice bars
and OFF/ON controls. Tabs containing one or two sections start with the first
section open: Rhai extensions in Automation. The Bot
page follows the same rule for Status, Setup and Services. Other sections start closed; collapsing a section preserves its
current options. Local checks groups categories into one multi-select like Skip
checks, with an All button; selected categories run, unsupported categories stay
disabled, and Prose starts unselected. CLI Companion includes `acorn --version` for checking the CLI on
your PATH. Oakley’s
agent selector uses the same sliding choice bar. The sidebar shows Desktop and Bot only
in the native app, with Bot immediately after Desktop, and Install only in the browser.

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

Click Oakley, choose an installed and authenticated Claude, Codex, GitHub Copilot or OpenCode ACP
adapter, and explicitly allow transmission before sending a message. Claude and Codex
each need an extra npm package; the settings show the command, and so does
[Chat with Oakley](../../docs/src/learn/oakley.md#use-claude-codex-github-copilot-or-opencode). Sharing the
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

To get suggested changes that you can review, select **Service** and connect to an
[assistant service](../acorn-web/assistant/README.md), such as `acorn serve assistant`
on this computer. **Set up an assistant service** writes the command
for a model provider or for Claude, Codex, GitHub Copilot or OpenCode. Replies, consent
and proposals work as in the browser: accepting a change edits only an unsaved draft.
**Save draft** opens a native Save dialog, so you choose the file each time. An existing
file is replaced only while it still holds the exact text Oakley reviewed. It keeps its
permissions, and any other file is refused and left as it is. After replacing a file,
the workspace shows the saved version; a new file leaves the workspace unchanged.
With **Offline** on, only a service on this computer can be reached.

The agent and endpoint connections run the fixed `acorn ask run metadata-chat` prompt using
`DenyMutation`, the same grounded prompt used by terminal Ask. They explain
metadata and findings; they do not implement terminal slash commands or suggest
changes. The Desktop page offers native checks separately.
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

Icons derive from `docs/src/_assets/themes/dark/app-icon.svg`. Generate the 512px PNG with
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
Run `make desktop-ui-test` against the current release frontend, or `make desktop-ui-test WEB_PUBLIC=target/dx/acorn-web/debug/web/public` after building the development frontend. It stages the bundled Skill assets and runs the native bridge fixture in Chromium and WebKit, including Desktop section icons, responsive tabs, preserved options and JSON/YAML-to-PDF/PPTX preparation. Set `ACORN_UI_SCREENSHOT_DIR=/tmp/acorn-ui` to also save Desktop tab and Export screenshots.

Desktop uses the Review page's mode-button style for **Files**, **Models**, **Integrations** and **Automation**. Sections retain their form state and running operations when switching tabs. CLI companion verification, credentials and MCP are under Integrations. Bot observation, persistent bot provisioning, daemon and protocol-server controls are on the separate **Bot** page, in **Status**, **Setup** and **Services** tabs. Each starts with its first section open; switching tabs preserves the entered settings.

The fixture chat smoke checks file/folder cancellation intake, consent, replies/news, cancellation, agent reset, clear and keyboard close. It is not a live provider acceptance test.

The unsigned macOS arm64 development bundle at
`target/desktop-validation/debug/bundle/macos/ACORN.app` was launched locally: the
shared Home screen rendered and Oakley opened its chat panel with consent unchecked.
The fixture smoke also passed under the production CSP, including companion verification, native checks and browser isolation. A separate live Codex ACP smoke using the native environment allowlist returned the exact synthetic reply and provenance; no workspace content was shared. The broader manual acceptance above remains open.

On November 29 the macOS arm64 bundle was rebuilt with Tauri CLI 2.13.0, the isolated `target/abw-web-validation` frontend and the existing pinned companion. Native UI checks opened the JSON fixture and its folder, verified companion integrity/version, detected Chrome and saved SKILL.md with bytes identical to the canonical source. PDF preparation and native Save subsequently completed at 1,132,851 bytes; the missing-image repair and final draft verification are recorded below. This is partial packaged acceptance, not completion of the cross-platform dialog/permission matrix.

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
release export remain open under BWA-01.

The **Export** page, directly below **Convert** in desktop navigation, prepares fact sheets or since-filtered logbook updates from the selected RAD snapshot. Use **Select content** to load a JSON or YAML research activity; the source format follows its filename. Choose **PDF** or **PPTX** in **Output**, then **Prepare export**. PDF preparation automatically locates installed Chrome/Chromium or the cached CLI renderer. PowerPoint asks for your reference deck in a native picker. A prepared artifact can be saved through the native dialog or discarded. Changing the selected content or options disables saving until preparation runs again. Cancelling Save consumes the draft; prepare it again to retry.

The Export page uses the shared **Select content**, **Input**, and **Results** layout. **Source** and **Output** are visible without opening **Settings**; PDF and PPTX come first. Advanced document, scope, schema and ASPECT controls remain under collapsed **Settings**. The optional **Check PDF renderer** action is diagnostic, not a prerequisite for preparation. Prepared text exports show a copyable preview (up to 64 KiB); saving retains the complete artifact. BagIt results list included files. PDF and Office exports show file details for saving and opening in a compatible application.

Preparation uses the verified companion, explicit offline mode, a private source copy and renderer profile, a two-minute deadline and shared cancellation. It does not install a renderer. A single artifact of at most 16 MiB stays in native memory; the webview receives an opaque generation, suggested filename, byte count and a UTF-8 text preview capped at 64 KiB for supported text formats. Native Save atomically replaces the chosen destination. Renderer paths, destination paths and binary artifact bytes never cross IPC. Validated JSON activities include their first authored image when a matching PNG, JPEG or WebP is already loaded from the same workspace source. Missing images block preparation. Native preparation verifies the image reference, signature, canonical base64 and 2 MiB image limit, then uses a generated private filename. Changing the image bytes makes the prepared result stale. Combined presentations retain a separate image per activity within the 32 MiB supplied-content limit. Other source formats do not include sibling images. PDF rendering waits for fonts and image decoding; unavailable authored images fail before replacing output. Native folder selection supports combined PDF fact sheets, PowerPoint or PDF updates; see the folder workflow below. The renderer may resolve external assets, so CLI offline mode is not a browser network sandbox.

Automated macOS checks cover real fact-sheet and logbook-update PDFs, malformed input, missing renderer, cancellation cleanup, forged paths, linked artifacts, size bounds, one-shot drafts and binary replacement. The fixture browser smoke covers JSON/YAML preparation with Settings closed, optional renderer diagnostics, option freshness, discard and cancelled Save. Real PDF tests also pass with isolated Chromium on x86-64 and ARM64 Linux. Native dialogs, packaged UI behavior and multi-project report workflows still need acceptance or implementation.

Verified native output formats are PDF, PowerPoint, CFF, JSON, JSONL, Markdown, YAML, ZON and DOCX logbook updates. Only PDF requires Chrome. DOCX and Markdown updates require a cutoff; PDF presentation settings do not apply to the text formats. Same-format JSON export preserves the current bytes, matching the CLI's no-conversion behavior. ZON uses the CLI's `.zonf` extension. PowerPoint asks for a reference deck in a native picker when preparation starts. BagIt ZIP folder export is now implemented, with runtime acceptance deferred. JSON-LD, RDF/XML and Turtle now explicitly project RAD into Dublin Core through the CLI crosswalk path, with bounded conversion diagnostics and text previews for review; runtime acceptance remains deferred. The earlier direct-RAD serialization probes did not use this projection.

PowerPoint uses a reference deck selected in a native picker for each preparation. Its path and bytes stay native; a private copy is passed to the companion. Reference and output files are each capped at 16 MiB. Missing/invalid references fail without saving. The existing fixture produced a PPTX with well-formed OOXML and the expected populated slide; `python-pptx` successfully opened it.

On **Export**, choose **BagIt ZIP** in **Input → Output**, then **Prepare export** to select a folder. ACORN copies all regular files, including binary media, into a private workspace and runs the offline companion's BagIt export. Review **Included files** before **Save prepared export**, or discard the archive. The snapshot must contain 1–500 files, at most 2 MiB each and 32 MiB total; traversal is limited to 20 path components and 10,000 entries. Any linked, unreadable, invalid or over-limit entry rejects preparation rather than silently omitting payload files. Empty directories are not payload files. The resulting ZIP is limited to 16 MiB and uses the existing one-shot native Save flow.

**Local checks → Check local folder** uses the same complete snapshot for offline checks, including a local repository checkout. Turn on **Offline checks**, choose the standard and categories, and select the folder in the native dialog. CLI discovery chooses applicable source files; the source-format control applies to selected-text checks. Enabling Prose also asks for an existing Vale installation. The report includes the snapshot's relative file list and the CLI findings/category execution report; changing check settings marks it stale. Copy the JSON with the report's icon button. Source paths and binary contents stay native. Folder checks and BagIt export have compilation evidence; packaged dialogs and broader runtime fixtures remain deferred.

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

November 29 packaged macOS acceptance selected a trusted local echo configuration through the native picker, listed its allowlisted tool and called it offline. The reply contained `local fixture reply` and the exact empty argument object. Editing arguments reset sharing consent. Remote providers, protected endpoint credentials and Linux dialogs remain separate acceptance rows.

## Offline Needle route preview

Oakley’s **Needle** connection accepts one message (up to 8 KiB), then asks for an existing local Needle model directory in a native dialog. It uses the pinned companion’s offline route-preview mode. It shares neither selected-file context nor conversation history, and does not invoke the proposed handler, download a model, or grant mutation authority. The report includes Needle/offline/preview provenance. Consent, cancellation, the shared native-operation slot, 75-second timeout and bounded output remain enforced. A missing runtime or invalid model gives a prerequisite error; cancellation of the model picker starts no companion request.

Synthetic companion tests verify fixed arguments, flag-like prompt isolation, credential-free environment, configuration isolation and cleanup. Native request tests reject online mode, endpoint mixing, prior turns and shared context. The production-CSP browser fixture checks Needle controls, consent and the exact one-shot request. The opt-in `test_real_needle_preview_never_executes_handlers` fixture runs the actual pinned model through the companion when `ACORN_DESKTOP_TEST_COMPANION` and `ACORN_DESKTOP_TEST_NEEDLE_MODEL` are set. On November 29 it passed two prompts using locally cached, digest-verified macOS arm64 assets. Packaged macOS acceptance also passed native model-folder selection, cancellation and offline/preview provenance. The observed version prompt returned `needs-input`; this verifies the preview path, not execution or routing accuracy. Linux dialogs, additional agents and external providers remain open under DAS-01.

## Offline formatting parity

Pure metadata normalization uses the shared WASM **Format metadata** route, including diff, Undo and source freshness. The CLI `--offline format` preflight now permits the existing local formatter while continuing to reject `--enrich`. Two CLI integration regressions and all 18 formatter unit fixtures pass, including dry-run preservation, multiple files, ACRE comments, CFF, Dublin Core and ZON. This repair does not accept the remaining native creation, linking or fix workflows.

## November 29 unattended macOS acceptance

The unsigned arm64 app was rebuilt at `target/desktop-validation/debug/bundle/macos/ACORN.app` with the current checkout companion and isolated release frontend. Native observation verified companion version/integrity, file and folder selection, cancellation preserving the workspace, canonical SKILL.md Save, PDF Save, offline RAD findings, local diagnostics and local MCP list/call. The rebuilt app's first-mount selectors correctly show RAD/JSON checks and PDF/JSON export; the regression failed before the fix and passes in Chromium, WebKit and the packaged system webview.

Visual inspection of the first saved PDF exposed an unavailable sibling image. The repaired companion now rejects that input, and the packaged app displays a preparation error without offering a broken artifact. The installed-Chromium regression verifies that image failure preserves an existing destination and that a valid embedded image produces a PDF. The real-companion fixture also passes draft fact-sheet and logbook-update exports. The one-page draft was rendered and visually inspected at `target/abw-native-acceptance/accepted-draft.png`; its placeholder is intentional draft content. These observations cover the local macOS flows only. Linux dialogs, negative IPC/permission checks, live providers and the remaining capability matrix stay open.

## Local artifact previews and Skill archive

The Desktop page offers offline linked-data, content SWHID and OpenAPI endpoint previews for the selected text. The pinned companion receives only bounded snapshots in a private disposable directory. OpenAPI preview requires an explicit name/domain and uses dry-run; it does not contact that domain. JSON-LD and endpoint JSON can be reviewed and saved through a native dialog. Changing the source or options hides stale results. Original research files are unchanged. Creation, reviewed fixes and the broader intake workflow remain planned.

The Skill page saves the complete version-matched ZIP with a native dialog. Native code owns the embedded archive and verifies the app version and SHA-256 against its embedded manifest and the frontend identity. Cancel returns without writing; saves use the existing atomic host writer.

MCP now shows live allowlisted tool descriptions and input schemas after List, binds that catalog to configuration/server/offline/credential scope, and offers copyable JSON results. Required schema fields are listed when absent and prevent a call until supplied. **Use schema defaults** explicitly replaces arguments with the server-declared defaults; it does not call the tool. Switching tools clears prior arguments and confirmation. The native/server schema validation remains authoritative. HTTP execution is disabled offline; local-process servers cannot select an HTTP credential. New work in this section is compilation-checked; native dialog/provider and boundary acceptance remains deferred.

## Rhai extensions

On the Desktop page, **Rhai extensions → Select Rhai script** opens a native picker. Inspect the displayed source, then **Check script without evaluation** to validate its version header, syntax and required entry point using the CLI's restricted engine. Static success includes a digest. To evaluate, select workspace text, confirm the displayed script/input pair and choose **Evaluate restricted check**. A changed script or input invalidates consent and hides stale evaluation results. Reports retain nonzero-exit failures and have icon copy buttons.

Script source is limited to 512 KiB, input to 2 MiB, reports to 256 KiB/4096 lines per output stream, and each operation to 30 seconds. The CLI adds operation, recursion and collection limits. Source and input are copied privately; this engine has no registered filesystem, network or process capabilities. Separate trusted automation and manifest-authorized effect workflows are described below. The standard macOS/Linux companion build now enables the CLI `exec` feature. Runtime acceptance remains deferred.

## Native prerequisites

Choose Chromium or Vale under **Native prerequisites**, then **Inspect installed prerequisite**. Inspection uses offline resolution and may initialize managed cache metadata, but does not download software. Review the displayed cache destination, confirm acquisition and choose **Install or resolve prerequisite** to use the CLI's existing upstream download policy. Installation has a ten-minute deadline and shared cancellation; interrupted partial files may remain in the managed cache. Exact transfer sizes, disk quotas and automatic cleanup are not implemented in this panel.

Native PDF readiness and preparation also recognize CLI-cached Chromium. System Chrome/Chromium remains supported. For prose checks, the existing explicit Vale directory picker still selects an executable and `.vale.ini`; prerequisite resolution alone does not select that directory. Model acquisition/import/sync and Needle are separate from this panel; no inference or download starts on app launch. Build/static checks cover this implementation; acquisition and packaged native acceptance remain deferred.

### Offline document intake

Desktop → Local document intake gathers persistent identifiers from a native-selected folder through the pinned companion. The complete private snapshot has the same 500-file, 2-MiB-per-file, 32-MiB-total and 20-component limits as folder checks. Gathering stays offline, disables local-database persistence, and does not request identifier resolution or enrichment. The two-minute operation returns a bounded JSON report including loading failures and included-file metadata; copy or explicitly save the report. Private temporary roots are replaced with `snapshot`. No source files are written. Runtime acceptance remains deferred.

### File URLs and editor popouts

**From URL → Load URL** fetches the file through the native `fetch_file` command, because the page itself may not contact other hosts. The link must be HTTPS and lead straight to the file: redirects, empty replies and files over 2 MiB are refused, and nothing is fetched before you select **Load URL**. A failed or cancelled load keeps the current content. Replies the server compresses with gzip are decoded within the same limit; other encodings are refused. Requests use the proxy from `HTTPS_PROXY`, or else the manual proxy set in Windows or macOS. Automatic proxy scripts (PAC) are not supported, and the macOS bypass list is not read. Bot observation of a service on this computer never uses a proxy.

**Open code editor in new window** opens the editor in a second window that stays in sync with the main one, like the browser's new-tab editor. Saving from it opens the main window's Save dialog. Closing the main window closes its popouts. See the [recorded checks](acceptance/templates.md).

### Workspace and repository folders

On **Export**, use **Add source file** to add and select a local text source without replacing existing repository buckets. **Choose a source from the workspace** selects previously loaded files. **Workspace folder → Review snapshot files** saves all loaded files into a fresh `acorn-snapshot-*` subdirectory of a native-selected parent. This is how Desktop exports a project: **Settings → Your data → Save project folder** links here in place of the browser's ZIP download, because the shell registers no download handler and its webview may cancel the download. Home's repository-source cards offer the same review/save flow for one bucket, with the workspace namespace removed and its loaded revision displayed.

Confirmation is tied to the reviewed source and contents. Only loaded files and local workspace edits are saved; filtered repository files and Git history are excluded. Canonical PNG/JPEG/WebP data URLs are decoded back to image bytes. Native validation rejects unsafe paths, duplicate or file/directory-colliding names, malformed images and oversized requests before opening the destination picker. Limits are 500 files, 2 MiB per decoded file, 32 MiB of supplied content and 20 path components. Writes use new-file creation inside a unique private folder; existing content is never replaced. Failure drops the staging guard. No repository request or remote write occurs.

The browser can review a bucket's file list but requires desktop for folder saving. Local-media document export still needs a confined resource-resolution policy before accepting a folder context; this snapshot-save workflow does not change the CLI renderer's resource policy. Native dialog/runtime acceptance remains deferred.

### Combined reports and extension manifests

On **Export**, select **PowerPoint → Content → Workspace activities** to choose the validated research activities included in one presentation using per-activity checkboxes or Select all. Preparation captures their JSON contents in a private directory with generated filenames, then uses the selected reference deck and the CLI's combined PowerPoint exporter. The existing limits apply: 500 activities, 2 MiB each, 32 MiB total, a two-minute deadline and a 16 MiB artifact. Unvalidated files are excluded; each validated activity can include its source-matched loaded authored PNG/JPEG/WebP image. Image data counts toward the combined limit. Changing activity contents, image bytes or the reviewed source list invalidates the prepared result. For **PDF → Content → Workspace activities**, enter an inclusive **Since** and exclusive **Before** RFC3339 timestamp (including a UTC offset). This produces one logbook updates report: general updates appear on the title page, project pages omit general entries, and activities without matching updates are omitted. The companion uses a generated private folder registry and the offline report dry-run path; no report is published. Date and selection changes invalidate preparation. Choose **Document → Research activity** to combine PDF fact sheets, preserving their page layouts and images. Rendered PDFs and the combined artifact must each fit within the 16 MiB aggregate limit.

Choose **Content → Local folder** to select a folder natively during preparation. Every JSON file must be a research activity; other files can supply referenced raster images. PDF fact sheets, PowerPoint and PDF updates can combine several activities. Authored PNG/JPEG/WebP references must be relative to their activity file, with no parent traversal or external URL. Missing/invalid images and partial, linked, unreadable or oversized folder captures reject preparation. The 500-file, 2 MiB/file and 32 MiB total bounds apply; encoded images also count toward the report limit. Results list captured activity names for review before Save. The original folder is untouched; prepare again for later disk changes.

On **Desktop → Rhai extensions**, select workspace JSON/JSONC/YAML and choose **Validate selected manifest** for a non-evaluating deployment-policy check. A successfully checked JSON manifest can be captured for **Manifest hook check** mode; then select the input file, review the Rhai source and confirm evaluation. The native adapter rejects filesystem, network and mutation capabilities before invoking the companion. The companion additionally validates the manifest schema, source digest, check-hook authorization and resource limits. Capturing a manifest never installs it. Reports and confirmation are tied to script, manifest, mode and input snapshots. Separate trusted automation and manifest-effects workflows are described below.

These additions have implementation and compilation evidence; runtime artifact and hook acceptance remains deferred.

### Local daemon controls

**Desktop → Local daemon** connects manually to an already running acornd under the same macOS/Linux account. Enter its configured RPC port (default 8001), then read job lists, status or up to 100 history entries. Run, pause, resume and reload each require confirmation bound to the port, job and action. The pinned CLI uses its existing private Unix-socket transport and native token; the page never receives credentials or chooses a remote host. Results are bounded and become stale when request settings change. No polling, service installation or startup occurs automatically.

Run/resume can trigger configured jobs with their existing file/network effects. Cancelling a control request cannot undo an accepted daemon action; check status before retrying. Lifecycle controls use the separately pinned paired `acornd` described below. Runtime daemon acceptance is deferred.

### Integration setup preview

**Desktop → Integration setup → Preview MCP bundle** runs fixed offline `create mcp --dry-run` against the app's verified companion. Review the manifest's tools, runtime and platform compatibility; copy it or explicitly save `manifest.json` using the native dialog. The bounded plan redacts temporary paths. This does not create an installable bundle, update a Kitfile, start a server or deploy resources. Complete bundle Save and separately reviewed runner/bot/secret provisioning are described below; runtime acceptance is deferred.

### Local protocol servers

**Desktop → Local protocol server** offers explicit Start, Refresh status and Stop for JSON-RPC or gRPC on `127.0.0.1`, ports 1024–65535. Save an **Endpoint** bearer credential for `http://127.0.0.1:<port>` and the chosen profile in Protected credentials first; clients use the same token. Starting never reads a token from page content or returns it in status.

The desktop owns one server at a time and stops its process group when the window closes. These listeners disable mutation, inference and external-system operations. Status distinguishes an active worker from an exited/failed process; it does not probe listener readiness. Other desktop tools remain independent. Remote binds, bot deployment and standalone MCP process hosting are not offered here; MCP stdio is owned by its client configuration. Runtime process/readiness/cleanup acceptance remains deferred.

## Local model configuration

Desktop → Local model setup selects up to 32 nonempty local GGUF files for
Goose, llama-swap, OpenCode or VS Code. **New configuration** previews a file for
native Save. **Update existing** also selects an existing client settings file,
renders the merge in private staging and shows a diff. Unrelated settings are
retained; OpenCode JSONC comments outside managed settings are preserved.

Apply requires confirmation of that exact preview and refuses settings changed
since selection. The original is saved privately beside the selected file as
`<filename>.acorn-backup-<sha256>` before atomic replacement. The receipt shows
the settings and backup paths. A cancelled operation before replacement leaves
the original unchanged, although a prepared backup may remain. Preparation is
offline, bounded to 256 KiB of settings and 30 seconds, and does not load weights
or start inference. Existing settings must be writable regular files, not symlinks.
Public GGUF acquisition and metadata import have separate reviewed controls.
Native picker and live client acceptance remain deferred.

## Complete MCP bundle export

Desktop → Integration setup previews the companion's MCP manifest. After review,
confirm packaging and choose **Create and save MCP bundle**. The platform-specific
`.mcpb` contains the pinned companion and manifest, is capped at 512 MiB and has a
two-minute creation deadline. Private staging is cleaned after success, failure
or cancellation. The final save streams into a temporary sibling and atomically
replaces only the chosen destination; cancelled/failed copies preserve its prior
contents. The page reports size and SHA-256. This action does not install the
bundle, update a Kitfile, contact a provider or start a server.

## Release availability

The [publication contract](release/contract.md) records the owner-confirmed origin,
project and Homebrew tap. The shared [catalog](release/manifest.json) drives the
Install page offline and is validated by `make check-release-apps` and release
packaging. Actual desktop artifacts remain pending, and Windows is deferred.
No published channel is inferred from a successful development app build.

The Local daemon section includes service-manager status through the pinned paired `acornd`. macOS and Linux offer explicitly confirmed install/start/stop/restart/uninstall; installation selects an existing private ACRE configuration and starts its configured jobs/listeners. Keep the application at its registered location. AppImage builds refuse service installation before configuration selection because their mounted executables disappear after exit or reboot. Install `acornd` at a permanent location and run `acornd install --config <path>` from that installation instead. Other service controls remain available from AppImage. Run `make desktop-service-test` to check this guard without installing or changing a service. macOS service changes now request native administrator authorization for the existing fixed launchd commands; the service continues to run as the selected unprivileged user. Service requests have a 120-second deadline, bounded withheld logs, and cancellation; cancellation cannot undo an accepted service-manager action. No service starts when this page opens.

Protected credentials can generate a new 256-bit lowercase hexadecimal service secret using the operating system random source. Creation requires origin/profile-bound consent, permits only Endpoint or Daemon scopes, refuses replacement, and returns only credential status. Generated secret bytes never enter the webview or logs. Endpoint secrets can authenticate the desktop-owned local servers. This does not configure a daemon token file or register credentials with external providers.

Integration setup includes a typed GitLab project-runner plan and separately confirmed creation through the existing CLI Docker workflow. Preview is pure and names the project, credential profile, tags, persistent configuration directory and Docker socket access. Apply uses only an exact-origin protected GitLab token, fixed Docker runtime and private CLI configuration; remote runtime targets, arbitrary arguments and untagged jobs are unavailable. Output is bounded and withheld. Cancellation or failure may leave the remote runner or container, so the UI directs inspection before retry rather than claiming rollback.

Trusted Rhai automation is a separate native capability: a file picker captures an immutable source snapshot, source/arguments-bound consent precedes a native trust dialog, and a selection is consumed for one attempted run. IPC accepts no script source, executable or reusable path. The fixed companion runs the retained snapshot in private staging with limited inherited environment, a two-minute outer deadline and bounded withheld logs. This preserves the CLI full-trust contract: scripts can write files and run programs with host/network effects; this is not a sandbox and cancellation cannot reverse effects or guarantee termination of independently detached programs. Restricted checks remain separate.

Local model setup supports public Hugging Face GGUF metadata preview at an exact 40-character commit. Registry access requires explicit source-bound consent. A successful native-retained preview is required before separately confirmed import into the fixed ACORN SQLite catalog; the destination is displayed. Both actions use the pinned companion, isolated configuration, disabled fallback discovery, two-minute deadlines and bounded output. Imports write metadata only and do not download weights, start inference or synchronize clients. Needle sources remain deferred.

The paired macOS daemon accepts `--native-authorization` for install/start/stop/restart/uninstall. The desktop passes it only after service-action consent; ordinary CLI use retains terminal sudo. Arguments are passed separately to a fixed AppleScript and quoted using Apple's `quoted form` mechanism ([Apple documentation](https://developer.apple.com/library/archive/documentation/LanguagesUtilities/Conceptual/MacAutomationScriptingGuide/CallCommandLineUtilities.html)). The administrator password stays in macOS authorization. Native prompt and lifecycle acceptance remain pending.

Local diagnostics can preview ACORN’s registered prerequisite repairs, including their commands and effects. Applying one requires explicit consent bound to its SHA-256 plan digest; the companion recomputes host diagnostics and refuses a changed or unavailable plan before execution. Success requires the existing prerequisite verifier. Output is bounded and cancellation cannot reverse completed installations. No repair runs when the page opens.

The Export page's **Publish reports** section queues frozen reports from selected JSON activities and explicit reporting windows. Prepare each activity with its own commit, pipeline/job IDs, numeric GitLab project, package, reporting identifier and credential profile; the supplied provenance is recorded without claiming verification against a checkout or CI. Review and save each PDF or no-change manifest before separately consenting to publish all pending reports. The native queue holds at most 500 reports, 2 MiB of source JSON and 8 MiB of PDFs, rejects duplicate package versions, and retains reports and successful receipts across page navigation until discard or app exit. Changes to the selected source or form do not change a queued snapshot. Publication uses each retained origin/profile credential, recomputes its review digest, checks package files for conflicts, reuses identical files on retry, and sends no callbacks. Reports publish sequentially; the first failure or cancellation prevents starting later reports. Completed receipts remain visible, while failed/pending reports remain available for separately consented retry. Cancellation may leave a partial package and cannot undo completed uploads.

For protection against concurrent publishers, disable duplicate Generic package files in the destination's GitLab group settings. The read-before-write check cannot enforce this server policy atomically; see [GitLab's generic-package documentation](https://docs.gitlab.com/user/packages/generic_packages/). The app does not change group policy. Preparation and publication runtime acceptance remain pending.

Local document intake stages a native-selected JSONL file (at most 10 MiB) against a selected ACRE configuration (at most 256 KiB) after consent to create local review records. It then opens the resulting inspection, including rejected-line outcomes. Keep the original files unchanged until applying; staging never applies indexes or sends callbacks. It can also inspect an existing staged batch using its 64-character ID and native-selected original ACRE configuration. It shows line outcomes, project routes, diffs and stale/partial/completed state, with copy/Save and a 1-MiB/16,384-line output bound. Separately confirmed apply uses the retained configuration and a one-use review: the native bridge re-inspects and compares the report/configuration digest before the CLI performs its own source/route checks and destination locking. Cancellation or a later project failure can leave earlier writes applied; inspect again before retrying. This workflow stays offline and sends no callbacks. No local batch was modified during implementation.

Remote intake staging accepts an exact GitLab origin, repository, commit and JSONL path. A native picker chooses the local ACRE configuration; the scoped credential stays native. The CLI captures an immutable source/provenance record beside that configuration and produces the same reviewable local batch. Separate apply consent is still required. Remote review export instead uses an admitted submission UUID plus the original native-selected configuration and operation database. It retrieves the current branch diff and checksum-bound receipt for copy/Save, without branch updates, merges or callback delivery. Opening the operation database can initialize queue schema metadata. Both workflows require explicit network consent; live configured-target acceptance remains pending.

An empty report window now prepares a no-change manifest without a PDF or renderer. Its exact manifest bytes can be saved and separately published; an existing PDF at that package version prevents no-change publication. Nonempty windows retain the frozen PDF flow.

Local document intake also offers reviewed logbook promotion. Select an existing index, choose eligible entries, and review the exact selected proposal before authorizing its canonical metadata changes. The native bridge retains the selected path and reviewed identifiers; the CLI checks the source digest, preserves a digest-named backup beside the index, validates the result and replaces it durably. Selection changes require a new review. A cancelled or failed apply requires reinspection because replacement may already have completed. No inference, network or callbacks are involved. Runtime dialog/mutation acceptance remains pending.

Desktop **Review suggested fixes** lets you select schema, quality, compute, FAIR, readability, Link and Prose checks on the selected JSON, JSONC, YAML, Markdown or ZON research activity and asks an explicitly chosen Claude/Codex/OpenCode ACP profile or OpenAI-compatible Chat completions/Responses endpoint for suggestions. ACP uses its existing native authentication and may contact the configured provider; only one provider can be selected. Local-only mode permits loopback endpoints; remote requests require a saved credential for the exact origin/profile and source-bound sharing consent. Link and Prose are initially off. Online Link checks require separate source-bound network consent; website checks are optional. Local-only endpoints keep Link checks offline. Prose uses an existing Vale installation and configuration selected in a native dialog, without installation or style synchronization. Authored hooks, inference mutation and database writes are disabled. The two-minute request returns a bounded report with provenance and diagnostics. Only proposed single document changes with reversible filesystem-only effects, one exact source match and a resulting document decoded in the same RAD format are offered as copies. Review the diff and separately accept the change before adding a new local workspace source or choosing a Save destination. Source, provider and check-setting changes invalidate the review. No recipe, command or manual instruction is executed; no existing source is automatically replaced. The existing CLI suggestion path requires a document that decodes as RAD: malformed JSON or missing required fields must first be corrected using Local checks. RAD suggestions support the five listed formats; RON is an ACRE configuration syntax. Runtime provider/dialog acceptance remains open.

Desktop **Callback delivery** uses a native-selected original ACRE configuration and existing SQLite operation database. Save the complete HTTPS URL under the **Callback URL** credential type with its exact origin/profile; the page never receives its path or authentication query. Preview reads up to 64 ready callbacks without creating a database, polling, claiming or sending. It shows project/event identity, payload size/hash, destination origin/hash and queue revision. Select exact IDs and separately confirm Send. The CLI verifies the review and configuration digest, atomically claims each unchanged eligible record, reuses the existing callback transport and stops after the first failure. Successful attempts and body/target-bound receipts commit together; matching reviewed receipt replay does not send again. Cancellation cannot undo a POST and can leave an in-flight attempt. After an interrupted send, the adapter attempts a bounded offline receipt lookup and displays delivered, pending, failed or in-flight outcomes; inspect uncertain attempts before retrying. Other queued items are never automatically added. This path does not start remote intake polling, and currently requires SQLite. Live callback/credential/dialog acceptance remains deferred.

Desktop **Enrich metadata** previews public CiteAs, OSTI and ROR lookups on a private RAD copy. Source/provider-bound consent covers lookup queries, linked resources and existing CLI cache/audit updates. Review the diff and diagnostics, then separately accept **Add enriched copy** or **Save enriched copy**. Originals remain unchanged; changed source/provider settings invalidate the preview. Authenticated OpenAlex/ORCID profiles are implemented below; live provider acceptance remains open.

Desktop **Format configuration** accepts pasted or selected ACRE content in JSON, JSONC, YAML or RON. It runs the existing formatter offline on a private snapshot, displays the diff and formatted text, and requires acceptance before native Save. It never activates the supplied configuration. RON formatting removes comments and normalizes field order. Input and output are limited to 256 KiB.

Outbound MCP now builds fields for top-level strings, numbers, integers, booleans and enumerated values. **Remove** omits a value explicitly; complex values remain editable in the JSON argument editor. Form edits preserve other arguments and reset call consent/results. Changing configuration clears the old catalog and arguments. The server remains responsible for complete schema validation.

On **Export**, turn on **Generate a schema**, choose a modeled standard and JSON or YAML, then prepare and review the schema before Save. No selected document or network access is required. Schemas come from the verified companion and use the existing bounded artifact cache, preview and one-shot Save/Discard controls.

Bot status is available under **Bot → Status** in the desktop app. The Bot page and its navigation entry require the native shell. Connect explicitly to an HTTPS origin (HTTP is allowed for loopback), then inspect readiness, polling counts and active workers. It uses an exact-origin Endpoint credential from protected storage; the form accepts a credential profile, not the token. Disconnect, leaving the page or closing the app stops observation. Interrupted/expired connections retain a visibly non-live snapshot and require manual reconnect.

Configure the bot with a dedicated `ACORN_BOT_OBSERVATION_TOKEN` (32–4096 non-whitespace ASCII characters). Set `ACORN_BOT_OBSERVATION_ORIGINS` to comma-separated exact browser origins when hosted web access is needed. `/state` and `/events` now require `Authorization: Bearer …`; existing unauthenticated state clients must update. Tokens in URLs are refused. `/health` and `/ready` retain their existing behavior. Bot container creation forwards these environment variable names without embedding their values in command arguments. The SSE feed has 16 connection slots, 16-KiB state events, 15-second heartbeats and 15-minute connection expiry. It is a current-state hint, not an operation history or management API.

The Host Downloads section uses `reviewed_transfer` for exact source metadata, native destination selection and one-use review-bound apply. It supports at most 500 distinct relative filenames, 2 MiB model metadata and 1 TiB aggregate payload. GitLab HEAD metadata must confirm the pinned commit and supply size/SHA-256; GitLab LFS pointers remain pointers. Public GGUF metadata must confirm a public ungated revision and declared model-card license. Missing evidence leaves a visible disabled review. Transfer staging uses a new private directory and the shared no-clobber streaming adapter; cancellation stays in-process so cleanup can report failures.

Metadata contracts follow the [GitLab repository-files API](https://docs.gitlab.com/api/repository_files/) and [Hugging Face model-info API](https://huggingface.co/docs/huggingface_hub/package_reference/hf_api#huggingface_hub.HfApi.model_info). No model weights or provider data were downloaded during implementation.

Desktop **Remote intake** provides source inspection, capture and admission as separate actions. The native bridge retains the selected configuration/database, protected GitLab origin/profile and private capture; the page receives only source metadata, eligible/unsupported identities, revisions and content hashes. JSONL uses the configured inbox, with a 2 MiB decoded-source limit; notes use an explicit date window of at most 31 days. Captures refuse more than 500 records, incomplete pagination, duplicate identities, provider errors or a retained payload larger than 4 MiB. Each HTTP response is bounded to 4 MiB and requests are restricted to GET on the exact selected HTTPS origin, without redirects or anonymous fallback. A 120-second native deadline also bounds work.

Select eligible items and separately confirm admission. The versioned digest binds the complete capture, configuration bytes and canonical database identity; replacing the database or changing configuration requires another capture. Captures expire after 15 minutes and native review IDs are consumed once. Discard removes the private retained capture. Only selected records are admitted with transactional duplicate/conflict checks; the admission command does not run a worker, change a poll cursor, clean an inbox, mutate GitLab or send callbacks. An already running worker watching this queue may process newly admitted items. Before and after each admission, the companion checkpoints a private receipt journal. Cancellation stops the companion; the bridge recovers completed receipts and labels any interrupted item uncertain rather than claiming rollback. Inspect the queue before retrying uncertain items. Live configured-target, native picker and cancellation acceptance remain deferred.

**Enrich metadata** also offers OpenAlex and ORCID. Store each token under an Endpoint credential with the exact origin `https://api.openalex.org` or `https://pub.orcid.org`; choose that profile beside its provider. The native worker resolves only those fixed provider scopes, supplies the token in the isolated companion environment and never exposes it to the page. OpenAlex work and ORCID search use bearer headers, reject redirects and anonymous retries, and cap responses at 4 MiB. ORCID search now respects its configured host and access token. Source/provider/profile changes invalidate consent and previous results. The existing diff, accepted Add/Save copy, cancellation and 256 KiB input/output limits remain. Diagnostics redact supplied credentials and any result containing one is withheld. Credentials and live provider/dialog acceptance have not been exercised in this continuation.

The preview lists what each lookup added, conflicts with your values kept, failed lookups and text fields that are still empty. A failed lookup no longer discards the results of the others. **Ask a model about empty text fields** is off by default. When it is on, choose an evidence document from the workspace and an OpenAI-compatible endpoint, which is loopback only unless you turn that off and use a saved credential for its exact origin. The model receives the evidence and the names of the empty fields, not the research activity. Each proposal has its own acceptance and stays out of the copy until you accept it. Changing a proposal, source, evidence, provider or model setting withdraws the acceptance of the copy. If the model cannot answer, the preview says why and keeps the lookup results. The opt-in companion fixture `test_real_model_proposals_stay_outside_the_copy` contacts only a loopback model. Live providers, live models and native dialogs have not been exercised.

Run `make desktop-bot-test` (or set `WEB_PUBLIC=target/dx/acorn-web/debug/web/public`) for the portable observer tests and Chromium/WebKit Bot-page fixtures. The fixture resolves a test credential profile into a loopback bearer and exercises real browser CORS/SSE; it does not certify the OS protected store or a deployed bot. `make desktop-ui-test` also checks native-only navigation, page isolation, tab defaults, and profile-only connection requests.

## Persistent bot setup

Bot → Setup → Persistent GitLab bot reviews a trusted ACORN image pinned
with `@sha256:`, numeric project ID, poll interval, loopback port and credential
profiles. Save the GitLab credential at the exact HTTPS origin and generate a
separate Endpoint credential for `http://127.0.0.1:<port>`. Select a JSON ACRE
configuration (up to 256 KiB) and the parent of a new permanent bot directory.
Preview stays offline and shows the configuration, destination, volume and effects.

Creation requires the exact review, unchanged source and native trust confirmation.
It saves the snapshot privately and runs the selected detached Docker event-delivery
workflow using Docker’s `default` context. Docker may pull the image, creates or reuses the displayed named state
volume, and retains the supplied credentials in the container environment. Docker
administrators can inspect them. The trusted image/configuration controls handlers
and their remote mutations. The five-minute creation command does not establish
readiness; use Bot status with the displayed observation scope and inspect Docker.
The container persists after ACORN closes. Cancellation or failure may leave the
configuration directory, container or volume; inspect these before retrying.
Select Polling, Webhooks or Hybrid before previewing. Webhook modes require a canonical HTTPS receiver origin and separate protected Endpoint profiles for the legacy token and signing secret at that origin. The signing secret must encode at least 32 bytes in base64 (optional `whsec_` prefix). Optional project webhook registration is included in the reviewed effects. Route `/webhooks/gitlab` through an owner-managed HTTPS proxy to the loopback port; ACORN does not configure DNS, TLS or tunnels. Remote Docker targets remain CLI workflows because native-selected configuration paths need a separate remote staging contract.

Document intake → Gather from a remote document fetches one direct HTTPS source
with explicit consent, a selected reader and an optional exact-origin protected
GitLab profile. Public fetches use no saved credentials or netrc. Redirects and
anonymous fallback are refused; capture is limited to 2 MiB and 60 seconds and
can be cancelled. Text, Markdown, HTML, JSON, PDF and Word documents use the
existing offline CLI readers after private capture. The result includes the
source URL, SHA-256, byte count, identifier discoveries and loading failures.
Identifiers are not resolved, enriched or admitted to a database. Save report
is a separate native action; the captured document itself is temporary.

Bots created in the current desktop session gain Start, Stop and container-status
controls only after Docker confirms the immutable container ID, exact image and
read-only configuration mount. Controls use Docker’s fixed `default` context and
never accept an arbitrary container name. Start refuses a changed configuration
snapshot; Stop preserves the directory and named volume. At most 16 bot identities
are retained per session. If post-creation verification fails, the creation receipt
reports that failure and no lifecycle authority is granted. Closing the app leaves
persistent bots running; use Docker to manage them after reopening. Container state
is separate from the authenticated Bot status page’s application observations.

Document intake → Search DOE CODE supports projects, people and organizations,
with an optional credited-organization filter. Source-bound consent covers the
query and manually requested pages; changing the query, filter or view clears it.
Each request asks for 20 source projects, with offsets 0–10000, a two-minute
deadline and a 2 MiB report limit. People/organization counts can differ from
source-project counts. Searches use public access and isolated companion settings;
no enrichment or database admission is requested. Review or save each report.

### Loaded repository diagnostics

Under **Local checks → Check loaded repositories**, choose all loaded files or one repository bucket. The check uses the selected standard/categories on a private offline snapshot, preserving sibling files and the bucket's loaded revision. It includes workspace edits and only the files currently loaded; it does not claim to check unloaded files or Git history. Limits remain 500 files, 2 MiB each and 32 MiB total. Source/options changes hide stale results. Copy or Save the report, or cancel through the shared native operation control. No repository credentials or new remote fetch are used.

### Reviewed identifier resolution

Document intake, remote gathering and DOE CODE result panels offer **Resolve identifiers**. Extract identifiers from a report or paste values, then review the normalized list before consenting. A request accepts at most 20 distinct DOI, arXiv, Handle, ISNI, ORCID, RAiD, ROR or SWHID values. Public values use the existing CiteAs, Handle proxy, ISNI registry, ROR and Software Heritage resolvers; ORCID requires an Endpoint credential for `https://pub.orcid.org`, and RAiD requires one for `https://api.raid.org`. Use full ORCID/ISNI URLs to disambiguate numeric values. The native bridge keeps those tokens out of the webview and refuses reports that echo them, including JSON-escaped values. Changing the list or profile clears consent and hides stale results.

The companion receives literal identifiers, has no source-file authority, and runs with local database persistence disabled. The two-minute operation returns at most 2 MiB of report data, including individual resolution failures; no source document or candidate database is changed. Save is explicit. Custom RAiD service points and richer discovery-candidate enrichment remain CLI workflows. Live provider and native UI acceptance remain separate from implementation checks.


### Reviewed project drafts

Folder discovery, captured remote documents, DOE CODE project search and identifier resolution can return **Review project drafts**. Select one draft, inspect its mapped fields and source evidence, then explicitly accept it before **Add draft to workspace** or **Save draft**. Adding uses a new local source namespace and selects the draft in the shared editor; existing sources are preserved. Changing the report or selected draft invalidates acceptance.

Drafts use the CLI’s existing project-identity grouping and lossless partial-RAD mapping, including available resolver metadata. People and organization results do not become project drafts. A draft can lack required RAD fields: complete and validate it before using metadata enrichment or intake. Save writes only the partial RAD document; copy the source evidence or save the full discovery report to retain provenance. Neither preview nor Add admits database candidates or mutates source files.

The CLI equivalent is `acorn --no-local-database gather --drafts --text 'doi:10.1234/example'` (add `--offline` for identifier-only discovery). `--drafts` selects JSON, requires disabled database persistence and conflicts with `--format`, `--raw` and `--terse`. It also works with explicitly requested `--resolve` or `--osti projects`. Existing gather reports omit the draft field unless this option is selected.


### GitLab desktop publication

Desktop binaries use the confirmed `code.ornl.gov/metascience/acorn` generic-package registry; `https://www.jasonwohlgemuth.com/acorn` remains the download landing page. `cargo xtask review-desktop CATALOG DIRECTORY` checks an accepted release catalog and all local artifact hashes offline. `cargo xtask publish-desktop CATALOG DIRECTORY` performs immutable uploads with `CI_JOB_TOKEN`, then verifies the same bytes are anonymously downloadable. It stops on conflicts, changed files or public-download failure. Bundled pending channels remain pending until native acceptance and publication evidence are recorded. See the [publication contract](release/contract.md) for filenames and prerequisites.

Native extension regression fixtures exercise static and manifest review, restricted findings, digest refusal, resource limits and cancellation through the real CLI. Trusted automation retains the reviewed snapshot and withholds its printed output; scripts can print without a spurious return-type failure. These fixtures do not replace native trust-dialog or cross-platform acceptance.

November 30 current development package: `target/debug/bundle/macos/ACORN.app` (389.49 MiB) embeds the fresh production frontend and version 0.8.1 CLI/daemon. `make desktop-companion`, custom-protocol native compilation and `cargo tauri bundle --debug --bundles app --config tauri.bundle.conf.json` pass. Packaged helper hashes match staging and their pins are present in the native executable; packaged helper `--version` checks pass. Evidence is `target/desktop-validation/abw-current-build.json`. The app launches and Skill archive cancellation returns silently. Actual Save remains unverified: both ZIP and existing SKILL.md dialogs keep Save disabled in `/private/tmp` and `target/desktop-validation`; no file or privacy setting was changed. The test app was closed. This package is not signed/notarized for distribution.

### Pinned repository history checks

Local checks can choose an unloaded repository root through a native folder dialog. Set a revision (default HEAD) and optionally a base revision. The host pins both commits, reads bounded committed blobs with local Git plumbing and reports deleted paths; it never checks out, fetches or uses modified working files. The selected folder must be the repository root. Linked files and submodules are refused. Limits match folder snapshots (500 files, 2 MiB per file, 32 MiB total). Reports include pinned commit identities and the checked file list. Native picker/cancellation and platform acceptance remain open.

### Reviewed candidate database admission

A discovery draft offers a separate database review. Choose an existing SQLite database through the native picker, inspect the existing/proposed candidate and conflicts, then explicitly admit that exact review. Preview uses a read-only connection. Apply rechecks the database and proposal within a transaction before canonical candidate persistence. Ambiguous identities, trigger-bearing candidate tables and changed reviews are refused. DuckDB admission is unsupported in this flow. Add/Save still creates workspace documents without admission. Focused preview/no-write and stale-state checks pass; native acceptance remains open.

### Manifest-authorized effects

Under Rhai extensions, choose the allowed root, script, manifest and input using native dialogs. Inspection shows capabilities without evaluation. Evaluation requires separate consent, including an explicit network decision, and produces complete before/after file proposals and findings without applying writes. Review those proposals before the separate Apply action. Native state retains the one-use review; changed source/target bytes, paths outside the selected root and unsuccessful findings refuse Apply. The existing artifact transaction attempts rollback on failure; its error may disclose incomplete rollback. Cancellation cannot undo completed network reads. Trusted automation remains a distinct full-authority mode.

### Remote Docker contexts

Bot provisioning accepts an existing Docker context and optional deployment-specific HTTPS observation origin. Preview retains its endpoint/fingerprint and refuses insecure remote transports. After consent, staging creates a unique configuration volume and a stopped helper from the reviewed pinned image, copies the retained configuration, copies it back for digest verification and removes the exact helper. The helper never starts or receives credentials. The final bot receives the volume read-only; ownership retains the context, immutable container ID, image and configuration identity. Start rechecks the remote configuration. Changed contexts and unrelated resources are refused. Failures disclose retained resources rather than assuming rollback. Real Docker deployment and private-network TLS/proxy acceptance remain open; no deployment occurred during implementation.

### Printable owner acceptance

The [owner checklist](acceptance/abw-checklist.md) separates implementation from the remaining native, provider, browser, accessibility and release checks. Render its twelve US Letter worksheets with `python3 crates/acorn-desktop/acceptance/build-checklist.py` using ReportLab and any available referenced parity screenshots. Output is `output/pdf/abw-acceptance-checklist.pdf`. Fixture screenshots are navigation aids, not proof of native acceptance. The current macOS test app has a disabled Save panel; its cause remains unresolved. Rebuild from the current checkout before testing the new workflows.

### Repeatable packaging and acceptance tasks
The shared Planning page is read-only in Desktop. The ACORN, Diagrams, Planning and Praxis skill archives use the same native Save dialog and hash-checked catalog. The Planning and bundled-skill acceptance cases in `acceptance/abw-checklist.md` require a package built from the checkout and observed native behavior; browser fixture tests alone do not establish Desktop acceptance.


| Task | Result / prerequisites |
| --- | --- |
| `make abw-checklist` | Regenerate the twelve-page PDF and ABW worksheet reference together. Requires ReportLab; includes referenced parity screenshots when present and labels missing images otherwise. Set `PDF_PYTHON=/path/to/python` to select an environment with ReportLab. |
| `make abw-checklist-render` | Also render every page under `tmp/pdfs/abw-checklist/` using Poppler for visual inspection. |
| `make abw-plan-check` | Validate the planning wiki and reference links. |
| `make desktop-package-dev` | Rebuild frontend, debug companions and native macOS arm64 app; ad-hoc sign, verify pins and create a manual ZIP with checksums/evidence. |
| `make desktop-package-manual` | The same complete sequence using optimized release binaries. No Apple credentials are required. |
| `make desktop-publish-manual DESKTOP_RELEASE_DIR=output/desktop/<build>` | Publish that exact package and evidence into GitLab `acorn-desktop-manual/<build>/`; requires the existing authenticated `glab` account with package-write permission. Verify authenticated and anonymous download hashes; refuse different existing bytes. |
| `make desktop-release-tools-test` | Run offline packaging/publication safeguards. |
| `make desktop-release-candidate` | Deferred trusted-release path: clean tagged source, native runner and macOS Developer ID/notarytool credentials. |
| `make desktop-release-review DESKTOP_RELEASE_CATALOG=<file> DESKTOP_RELEASE_DIR=<dir>` | Offline review of accepted artifacts. |
| `make desktop-release-publish DESKTOP_RELEASE_CATALOG=<file> DESKTOP_RELEASE_DIR=<dir>` | Publish accepted artifacts with `CI_JOB_TOKEN` and verify anonymous download hashes. |

Manual packages are under `output/desktop/<version>-unsigned-<profile>-<UTC>/`. Extract the ZIP and copy `ACORN.app` to Applications; the adjacent INSTALL instructions describe the package. The app is ad-hoc signed, without Developer ID trust or notarization, so macOS policy may block launching it. Do not disable Gatekeeper globally. These builds explicitly record dirty working-tree status and the base commit; they are not accepted, immutable source-tag releases. Publishing a manual preview does not activate Homebrew or the bundled Install catalog. Run only one native packaging task at a time because companion staging is shared.

Use `make desktop-signing-status` to repeat the read-only identity check; it lists no private keys. The owner deferred Developer ID signing/notarization alongside validation on November 30. Read-only inspection found no local Developer ID identities and no project-level desktop signing/notary variables; the macOS GitLab runner is online. Those facts no longer block manual package delivery.

### Save-dialog diagnosis (BWA-02 / PDF checks 5.5 and 5.6)

On November 30, the disabled Save state reproduced in ACORN and a fresh disposable Apple TextEdit document, including `/private/tmp`. TextEdit's Save button was visibly disabled as well as disabled in accessibility state. No ACORN-specific cause was established, so no speculative application workaround was added. Native Save remains blocked pending system-level resolution. Repeatable evidence collection: `make desktop-save-diagnostics` writes OS/version and the last five minutes of relevant native logs under `target/desktop-validation/save-diagnostics/` without changing settings. The actual dialog comparison is manual. To repeat: open a disposable TextEdit document, invoke Save, choose the same writable destination as ACORN and compare the buttons; cancel/discard only the disposable probe. Do not change privacy/security settings as part of this diagnostic. Record the exact app/OS/build and observed state against worksheet **5 - Exports, reports and Skill archive**, checks **5.5 Native Save** and **5.6 Skill archive**.

### Homebrew preview channel

Homebrew can install the ad-hoc signed manual build from our own tap; first-launch macOS trust checks still apply. Once a manual packet has passed public-download verification, `make desktop-preview-cask DESKTOP_RELEASE_DIR=<packet>` generates `acorn-desktop-preview.rb`, and `make desktop-preview-cask-check DESKTOP_RELEASE_DIR=<packet>` checks its style. `make desktop-publish-preview-cask DESKTOP_RELEASE_DIR=<packet>` updates only `Casks/acorn-desktop-preview.rb` in the existing public tap, with an exact URL and SHA-256. It does not change the CLI formula, remove user files, or disable quarantine. `make desktop-preview-brew-check` adds or fast-forwards only the ACORN tap and asks Homebrew to load/fetch/checksum the published cask without installing the app. Homebrew style checking additionally needs its RuboCop gems; a RubyGems certificate failure leaves style unverified and must not be bypassed. The preview token deliberately remains separate from the deferred trusted `acorn-desktop` channel. Installation after publication:

```sh
brew tap metascience/acorn https://code.ornl.gov/metascience/homebrew-acorn.git
brew install --cask metascience/acorn/acorn-desktop-preview
```

Homebrew installation and macOS launch approval are separate steps; unnotarized previews may require an explicit per-app decision. The generated cask states this limitation. Final installation/upgrade/uninstall acceptance remains in PDF worksheet 10, check 10.4.

### Published manual preview — November 30, 2026

The [optimized macOS arm64 preview](https://code.ornl.gov/api/v4/projects/metascience%2Facorn/packages/generic/acorn-desktop-manual/0.8.1-unsigned-release-20261201T005616Z/acorn-desktop-0.8.1-macos-aarch64-unsigned-release.zip) is published with SHA-256 `06f25a608529cc426f0a06ab86b4c4d5eab1161c73ce6ed46b5611040f788fd9`. Both authenticated and anonymous downloads match. The 118.49 MiB app bundle launches locally and its native companion check confirms version/integrity; the ZIP is about 57 MiB. Ad-hoc signature, extracted executable and helper pins passed verification. It is built from the current dirty checkout and is explicitly unnotarized with acceptance pending.

The [preview cask](https://code.ornl.gov/metascience/homebrew-acorn/-/blob/main/Casks/acorn-desktop-preview.rb) is published at tap commit `eec30f5f10481b7e328677de3193af7087a387e3`. Homebrew 7.0.16 loads it and fetches/checksums the archive successfully; no app was installed by this check. Ruby syntax passed. Homebrew style remains unverified because its RuboCop dependency installation cannot validate RubyGems' TLS certificate, including with the standard macOS CA bundle; certificate verification was not disabled. Native Save remains disabled in the optimized app too, with cancellation returning normally. Installation/upgrade/removal and trusted-launch acceptance remain deferred.

### Project-aware geospatial browser acceptance - December 21, 2026

The shared browser build accepts validated project RORs on the offline globe and equivalent table. A 1,201-organization project spans two bounded pages; selecting a row on page two focuses the same organization. Replacement and project filtering retain shared organization membership and exclude an invalid activity. The reproducible Chromium check is `node crates/acorn-web/scripts/project-map-smoke.mjs` against a `/acorn` release build. Native Windows/macOS/Linux webview and accessibility checks remain in their platform acceptance plans.

The same day, the local CZML overlay passed browser acceptance at `/` and `/acorn/` with `node crates/acorn-web/scripts/czml-smoke.mjs`. That covers picker and drop loading, playback, replacement, 12 rejected replacements that keep the prior overlay, Clear and disposal during a pending read, remount, WebGL 2 failure and coexistence with project markers, with no external request. The project map passed index failure and retry, paging, duplicate/unresolved/coordinate-free organizations and the WebGL fallback in Chromium and Firefox. It failed the 100 ms main-thread budget on paging and selection with 1,000 markers (longest tasks 160–377 ms); DRN-15 owns the repair. The [browser README](../acorn-web/README.md) has the measurements.
