# Linux desktop build evidence

Native Linux desktop packages were rebuilt on November 29, 2026 with all four
review repairs, ABW-49 diagnostic fixtures, ABW-54 endpoint chat, and ABW-75
outbound MCP. Manual ABW-15 and broader ABW-56 acceptance remain open at the
owner's request. No package was installed on either host. Agent and MCP tests
used synthetic local processes or loopback servers; no external provider or
user credential was accessed.

| Builder | Architecture | Debian package | AppImage |
| --- | --- | --- | --- |
| Oklahoma, Ubuntu 22.04.5 | x86_64 | 82.37 MiB | 147.04 MiB |
| Dante, Ubuntu 24.04.5 | aarch64 | 88.59 MiB | 151.29 MiB |

Both builds use isolated Ubuntu 22.04 containers, Rust 1.98.0, Node 20.19.2,
Tauri CLI 2.13.0, WebKitGTK 2.50.4 and GTK 3.24.33. The same 493 frontend files
are embedded in macOS and Linux, including one 9,360,083-byte WASM payload and
ten operation exports. These are unsigned development binaries without debug
symbols. The macOS app is 305,528,587 bytes; its bundled companion hash matches
the native embedded pin.

## Verification

Each Linux architecture passed 38 default host tests, nine real-companion
checks and one additional real PDF renderer test: 48 host tests total. Twelve
default desktop tests and two explicit protected-store tests passed. Strict
all-target native Clippy and native compilation passed. The shared production
frontend passed strict WASM Clippy, the 117-script catalog check, JavaScript
linting, and the production-CSP desktop/browser smoke.

Persistent real-companion fixtures exercise all 13 standard execution envelopes,
expected RAD Quality/FAIR/Readability findings, invalid Schema, Compute execution,
unsupported Crosswalk, Link 404 and zero-request offline/disabled/skipped modes,
and synthetic Vale findings and missing prerequisites. Legacy JSON output stays
unchanged; desktop uses the opt-in version-1 execution report. Broader per-standard
golden findings and native dialog acceptance remain open.

Endpoint fixtures cover Chat completions and Responses, exact scoped bearer
credentials, provenance, refusal, malformed replies and cancellation. MCP fixtures
cover HTTP and local-process transports, live catalog filtering, read-only list/call,
credential isolation/redaction, malformed/error responses, deadline expiry,
cancellation, and mutation/offline rejection. Browser smoke verifies consent and
result freshness, endpoint profile changes, MCP arguments and cancellation, every
native text-picker extension, missing Vale feedback and browser isolation.

`verify-linux.sh` extracts both package types offline and checks architecture,
executable permissions, companion SHA-256 against the staged and embedded pins,
dynamic libraries, companion version, desktop entries, bundled OpenSSL and
artifact checksums. Both Rust binaries require at most GLIBC 2.34. Every retrieved
package matches its remote checksum. The 493-file frontend and 107-entry source
manifests were verified on both builders before compilation.

Linux staging sets the companion RPATH to `$ORIGIN` before digest pinning. The
builder uses the same `PATCHELF` as linuxdeploy and disables stripping. Package
verification catches any later byte changes. The Debian package is named `acorn`
and installs `acorn-desktop`; the CLI package remains `acorn-cli`. Declared
runtime dependencies include `ca-certificates`, `libssl3`, `zlib1g`,
`libwebkit2gtk-4.1-0` and `libgtk-3-0`. AppImages include OpenSSL 3 and its license.

## Artifacts and reproduction

Packages, per-architecture `SHA256SUMS`, source/frontend manifests and build logs
are under `target/desktop-linux/`. The source snapshot is `source-current.tar.gz`.
Remote work remains under `/tmp/acorn-desktop-20261128/` on Oklahoma and Dante;
packages are in `work/target/debug/bundle/`. Both build and PDF containers exited
successfully. Host packages and existing worktrees were unchanged. See the
[build instructions](../README.md#linux-development-builds).

```text
006113281c0dd492fcbd83be33f7e8e4d1a681ad2d007ee45c26c8006ebf1266  x86_64/ACORN_0.8.1_amd64.deb
215fe0d6491f6788abf78c6ae3d090969b60813b2ce4ae382469fc1dc315bd22  x86_64/ACORN_0.8.1_amd64.AppImage
aede05f4d80837a9fca4fca5aefddc604b7c1f556b72409632a56c0555ad4513  aarch64/ACORN_0.8.1_arm64.deb
6037b2e086b309807792f8238db3a4b14616522e6c9a125f7aed9a9b5221cba7  aarch64/ACORN_0.8.1_aarch64.AppImage
```

Source snapshot SHA-256: `99b0bcbe4d51e56eb11f94450c18362a55f01f3ed4d8ad2d15689852ac32659e`.
Frontend manifest SHA-256: `df87ee150d5c64350e732296c49e32c3355b215178673b4c5764cf6c2e68bd61`.

Logs are `build-agent-tools.log` and `pdf-renderer-agent-tools-test.log` in each
architecture directory. Final evidence documentation was updated after freezing;
product code and embedded frontend match that snapshot.

## Native prerequisites and remaining acceptance

PDF fixtures use isolated Chromium 158.0.8127.18 and cover fact-sheet/update PDFs
and malformed input. Every offered native export format passes the real companion
fixture. Chrome is not bundled. The four review repairs are included: private chat
dotenv isolation, canonical `.zonf` staging, picker/workspace extension agreement,
and completed-check source/options freshness.

Protected-store tests first verify failure without a session bus, then exercise
create, fresh-process reopen, replace and delete in a disposable D-Bus/GNOME
Keyring session. No host keyring is used. A working Secret Service session is a
runtime prerequisite. The corresponding macOS Keychain lifecycle previously
passed; Windows remains untested. Explicit Endpoint profiles now apply to Oakley
endpoint chat and MCP HTTP requests; ACP keeps its native agent authentication.

Packaged UI/dialogs, real external agents/providers, installation, map rendering,
accessibility, other distributions, Windows and signed release acceptance remain
open. Broader routed inference, directory/repository checks and the rest of the
ABW host capability matrix are not completed by these fixture results.
