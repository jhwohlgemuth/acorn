# Oakley assistant service acceptance

Oakley's **Service** connection in ACORN Desktop is accepted on an unsigned Windows x86_64 package. macOS, a Linux Desktop build and Windows on ARM have not been tested, and neither has a signed package.

## Windows package, 2026-12-26

- **Build:** `cargo tauri build --config tauri.bundle.conf.json` with Tauri CLI 2.13.0, from `be73679e` plus uncommitted changes. The bundled companion is a debug build.
- **Installer:** `ACORN_0.9.0_x64-setup.exe`, 87,503,451 bytes, SHA-256 `6a1c61133fe8e96855b1744094159349068dd8fecace54cf514eb435ec7c7d6e`. It was installed for one user and removed afterwards. The MSI was built but not installed.
- **Host:** Windows 11 Pro 10.0.26320, x86-64, WebView2 160.
- **Service:** `acorn serve assistant` from the installed companion, on loopback, with the fixture provider. The live chat used Ollama with `llama3.1:8b`.
- **Method:** scripts drove the installed app over the WebView2 debugging port with a new profile, and operated the native Save dialog through Windows. The file was a research activity with a byte order mark and CRLF line endings.

| Check | Result |
| --- | --- |
| Connects through the native relay, and explains a refused bearer | Pass |
| The page itself cannot reach the service | Pass, blocked by the content security policy |
| With Offline on, a service on another computer is refused | Pass |
| Send waits for consent, a reply arrives, and Cancel stops a slow request | Pass |
| Accepting a proposal writes nothing | Pass |
| Cancelling the native dialog writes nothing | Pass |
| Saving over a different file is refused and leaves it unchanged, even after Windows asks to replace it | Pass |
| Saving over the original is refused after it changed on disk | Pass |
| Saving under a new name creates the file and leaves the original unchanged | Pass |
| Saving over the reviewed original replaces it, keeps its byte order mark and line endings, and updates the workspace | Pass |
| No temporary file is left | Pass |
| When the service stops, Oakley says so and keeps the message, and other pages still work | Pass |
| Keyboard only: connect, consent, send, accept, cancel the native dialog, then replace the original | Pass. Focus returns to **Save draft**. The file was opened by script, not by keyboard. |
| A live model answers and cites a finding | Pass |
| The app starts and opens a file, Settings and Oakley with the web view's network blocked | Pass. The computer itself stayed online. |
| The page makes no request to another host | Pass |

File permissions are kept, and links and read-only files are refused. Read-only files pass in host tests on Windows. Permissions and links apply to Unix, where those tests passed on Ubuntu 24.04 with this function built on its own.

No screen reader was run. The owner dropped that check from this acceptance on 2026-12-25.

### Observation

WebView2 itself looks up `config.edge.skype.com`, a Microsoft configuration host, at launch. ACORN does not ask for this, and the app works when the lookup fails.

`make desktop-ui-test` repeats the page's side of this flow in Chromium and WebKit, with the real service and a stand-in for the native commands.
