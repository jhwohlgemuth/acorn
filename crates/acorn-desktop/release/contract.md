# Desktop publication contract

The owner confirmed the public download landing page on November 30, 2026:
`https://www.jasonwohlgemuth.com/acorn`. Publication uses the existing
`metascience/acorn` GitLab project and the existing
`https://code.ornl.gov/metascience/homebrew-acorn.git` tap.
The origin responded anonymously with HTTP 200 on November 30; this does not
establish that any desktop release artifact has been published.

The GUI package/cask name is `acorn-desktop`; the native identifier is
`gov.ornl.acorn.desktop`. Its bundled executable is `acorn-desktop`, the macOS
application is `ACORN.app`, and the pinned CLI companion lives inside the bundle.
Neither installation nor removal may replace the `acorn` command, `acorn-cli`
package/formula, separately installed Skills, or user data.

`manifest.json` is the only bundled publication catalog. `manifest.rs` is shared
by `xtask` and the web library; `manifest.schema.json` documents its structure.
`make check-release-apps` and browser release packaging validate the same contract.
The Install route reads this bundled data offline and fails closed on invalid data.
There is no startup update request. Pending/deferred/unavailable rows have no
artifacts, installation commands, versions or download links.

Available rows require the exact workspace version, source commit, artifact hash,
and frontend, Skill ZIP, companion and paired daemon SHA-256 values from the accepted build.
`skill_sha256` is the ACORN skill's `acorn-skill.zip`, kept as the compatibility alias;
the optional `skills_sha256` is the bundled `skills/catalog.json`, which records each
bundled skill's (ACORN, Diagrams, Planning, Praxis) definition, archive and manifest hashes.
`scripts/package-skills.py` builds both; the ACORN archive is the same bytes in both places.
The owner confirmed the ACORN GitLab project as binary hosting. Their public URL must equal:

`https://code.ornl.gov/api/v4/projects/metascience%2Facorn/packages/generic/acorn-desktop/<version>/acorn-desktop-<version>-<os>-<architecture>.<extension>`

The website remains the landing page; it does not host a duplicate binary. The namespace uses the [GitLab generic package API](https://docs.gitlab.com/user/packages/generic_packages/).

| Channel | OS | Eligible architecture | Extension | Release prerequisite |
| --- | --- | --- | --- | --- |
| Homebrew cask | macos | aarch64 | dmg | Developer ID signing, notarization, Gatekeeper install/upgrade/remove acceptance and accepted `Casks/acorn-desktop.rb` in the confirmed tap |
| Debian | linux | aarch64, x86_64 | deb | Native baseline installation/upgrade/remove acceptance |
| AppImage | linux | aarch64, x86_64 | AppImage | Native launch/extraction/upgrade/remove acceptance |
| WinGet, Scoop | windows | None active | None active | Deferred by owner; activation requires a separate contract change |

Architecture eligibility is not availability. Only artifact-specific evidence can
activate a row. macOS x86_64 is not inferred from the arm64 development build.
Current rows remain pending; Windows remains deferred. Signing credentials belong
in protected CI variables. The repository contains no signing keys or tokens.

Before activating a row, build on the native runner, verify exact component
versions/digests, complete final acceptance, sign/notarize where required, publish
immutable bytes through the existing GitLab release pipeline, expose those exact
bytes at the public URL, and verify an anonymous download against the recorded
hash. Never overwrite an existing versioned URL with different bytes. Native signed builds, accepted channel evidence and actual publication remain outstanding; the registry destination is now fixed. Uploading alone does not activate an Install row.


## Build native candidates

From a clean checkout whose `v<workspace-version>` tag points at HEAD, run:

```sh
python3 crates/acorn-desktop/release/build.py
```

The builder uses native macOS ARM64 or Linux ARM64/x86_64 tooling, the existing
release frontend build, optimized CLI/daemon/native binaries, and Tauri CLI 2.13.0.
It refuses dirty or mistagged source, cross-compilation overrides, existing output
directories, missing components, changed pinned bytes, and mismatched Skill archives.
Keep the checkout's default `target` directory. A failed candidate is retained for
inspection; move its `bin/desktop-release/<os>-<architecture>` directory aside before
retrying. This command does not upload or install anything; macOS notarization does
submit the explicitly built app and DMG to Apple.

Linux packaging uses the Ubuntu 22.04 baseline and the dependencies listed in
`Dockerfile.linux`. Both bundles are extracted and their companion/daemon bytes
checked against the native executable's embedded pins. Disable linuxdeploy stripping
and prepare companion RPATH before hashing; the builder does both. Debian architecture
and version must match the native build.

macOS requires Xcode command-line tools, Node 22 or later, Python with `tomllib`
(or `tomli` outside CI), and two configured names:

- `ACORN_DESKTOP_SIGNING_IDENTITY`: an installed `Developer ID Application: …`
  identity whose private key is usable by the runner.
- `ACORN_DESKTOP_NOTARY_PROFILE`: an existing `notarytool` Keychain profile.

Provision those credentials on a protected, trusted signing runner; this workflow
does not import keys, unlock a keychain, or print credentials. The existing ACORND
Minisign key cannot sign or notarize a macOS application. The names are protected CI
variables; their corresponding Keychain material is an external prerequisite.

The staged helpers are signed before their SHA-256 values are embedded. Tauri then
bundles without signing. The outer application is sealed without re-signing its
helper resources, notarized, stapled and checked with Gatekeeper. The DMG receives
its own signing/notarization/stapling; its mounted application is checked again.
Submission receipts and Apple logs accompany the candidate. This follows the
[Tauri Developer ID requirements](https://v2.tauri.app/distribute/sign/macos/) and
[Apple command-line notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).

`.gitlab/ci/desktop.yml` adds manual candidate jobs on protected version tags only:
native `amd64`, `arm64`, and `macos` runner tags. Linux jobs install their pinned Rust,
Node and Tauri tooling in an Ubuntu 22.04 container; macOS uses the native shell
runner with the prerequisites above. Resource groups serialize each target, and
macOS signing has its own lock. No job publishes or changes Install availability.

Each target emits immutable filenames, SHA-256 sidecars, `frontend-files.json` and
`build-evidence.json` under `bin/desktop-release/<os>-<architecture>`. Frontend SHA-256
is the hash of the exact inventory bytes: a newline-terminated compact JSON array of
sorted relative paths and file SHA-256 values, with sorted object keys. This includes
the actual embedded Skill ZIP. Build evidence is explicitly `awaiting_acceptance`;
it is not a publication catalog. Offline fixtures verify the failure boundaries and
signing order; a successful native CI run and platform installation acceptance are
still required before these candidates can be released.

## Review and publish accepted artifacts

Prepare a separate catalog using the same schema, with only accepted artifacts marked available and pending/deferred rows empty. Place the exact immutable filenames in one local artifact directory. Then run:

```sh
cargo xtask review-desktop accepted-catalog.json bin/desktop-release
cargo xtask publish-desktop accepted-catalog.json bin/desktop-release
```

Review is offline. It validates all catalog identities, versions, architecture/signing claims and component evidence, then checks every local file hash before any publication starts. Missing, empty, symlinked, changed or over-2-GiB artifacts are refused. This checks the submitted evidence; it does not replace native signing, notarization or installation acceptance.

Publish uses `CI_JOB_TOKEN` for only the fixed GitLab URLs, refuses redirects and refuses to overwrite different existing bytes. Each artifact is rehashed before its upload. After upload or matching-byte reuse, an anonymous bounded download must match the local size and hash. A failed verification stops the sequence; completed uploads persist and can be reused on retry. Anonymous verification failure can mean the project/package is not public; it is never treated as a successful public release.

The command does not modify the bundled catalog, create a cask, register release links or infer acceptance. Copy verified evidence into the bundled catalog only during final channel acceptance. CI can invoke these commands once its native build/sign jobs supply accepted artifacts and the separate catalog.

## Manual preview delivery (signing deferred)

The owner deferred Developer ID signing and notarization on November 30, 2026. `make desktop-package-manual` builds optimized native macOS arm64 components, ad-hoc signs helpers before digest pinning, seals the app without changing helper bytes and writes a ZIP/checksum/INSTALL/build-evidence packet. `make desktop-package-dev` repeats the same sequence with debug binaries. Both rebuild the shared frontend. Output has a unique timestamped directory beneath `output/desktop/`; evidence explicitly records pending acceptance, ad-hoc signature, component identities and dirty working-tree status. These previews may use the current uncommitted checkout; the trusted candidate builder retains its clean-tag requirement.

`make desktop-publish-manual DESKTOP_RELEASE_DIR=<packet>` publishes only to the fixed ACORN GitLab `acorn-desktop-manual` generic-package namespace using the existing `glab` login. It verifies local evidence, reuses matching remote bytes, refuses conflicting bytes and verifies both authenticated and anonymous downloads. Missing anonymous access prevents a successful publication receipt. Partial uploads persist and can be retried with the same directory. No existing production version/channel is overwritten or activated.

Developer ID/notarization and trusted Homebrew/Install activation remain deferred with final acceptance. Manual upload itself does not require Apple signing credentials. The `desktop-release-candidate`, `desktop-release-review` and `desktop-release-publish` Make targets preserve the stricter accepted-release workflow above.

The manual Homebrew preview token is `acorn-desktop-preview` in the same tap. Generate/check/publish with the `desktop-preview-cask`, `desktop-preview-cask-check` and `desktop-publish-preview-cask` Make tasks after public artifact verification. This separate preview supports installation before Developer ID/notarization acceptance; it preserves quarantine and reports its ad-hoc status. The accepted `acorn-desktop` catalog contract above remains unchanged.

Use `make desktop-preview-brew-check` after publication to add or fast-forward only the ACORN tap, load the cask and verify its actual download with Homebrew, without installing the app. This check preserves quarantine and is separate from the deferred app installation/launch lifecycle. `desktop-preview-cask-check` requires Homebrew's RuboCop dependencies; TLS failures are environmental blockers, not successful style checks.
