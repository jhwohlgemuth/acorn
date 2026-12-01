# Native visual fixture probes

These adapters capture the packaged Dioxus application in actual native webviews. They do not establish full theme coverage. Keep every output directory immutable and compare all three pairs of repeated scenes with `theme-visual-compare.mjs`. Preserve source, bundle, browser-build, capture-script and environment hashes with the scene definition before using images as migration baselines.

## macOS

Build the frozen browser and native source using the normal companion staging/signing workflow. Merge `tauri.visual-fixtures.conf.json` into the normal bundle configuration; retain its resource mapping. This changes only the test application identity to `gov.ornl.acorn.visual-fixtures`, isolating application storage from normal ACORN. No driver listener is embedded.

Use CUA to arrange the scene, including route, disclosure, theme, scroll and focus state. Park the pointer on the page heading for default-state captures; a hovered disclosure produces a real visual difference. Record the full accessibility tree after each route remount. The approved capture command is:

```sh
python3 crates/acorn-desktop/scripts/visual-fixtures/macos-capture.py \
  'target/debug/bundle/macos/ACORN Visual Fixtures.app' \
  /tmp/new-native-probe/capture.png
```

The adapter verifies the isolated bundle identifier, matches its exact running executable and selects only its research window. It excludes OS window shadows, preserves original Retina PNG pixels, records window bounds and hashes, and refuses to overwrite evidence. CUA's JPEG screenshots are review evidence only. Do not relabel or transcode them into lossless baselines. Window captures include native title bars; before/after pairs require identical OS and window state. Native-owned controls are outside theme acceptance.

The initial three-repeat probe uses route remounts within one isolated process. It does not prove fresh-process persistence, narrow-window coverage or conditional native action states.

## Automated macOS state

The `visual-fixtures` Cargo feature enables a private file queue only in debug builds with the isolated `gov.ornl.acorn.visual-fixtures` identity. Normal application identity and non-debug builds are rejected. No listener or production IPC command is added. Build with `custom-protocol,visual-fixtures` and the isolated Tauri configuration; retain the normal companion resource mapping, then sign the isolated bundle with the existing local test workflow.

```sh
caffeinate -d -i python3 crates/acorn-desktop/scripts/visual-fixtures/macos-probe.py configuration.json
node crates/acorn-desktop/scripts/visual-fixtures/compare-macos-probes.mjs /path/to/probe
```

`caffeinate` prevents idle display/system sleep for the capture command's lifetime without changing power settings. The Mac configuration records `bundle`, a new immutable `output`, `sourceSha256`, fictional `workspace`, and `scenes` using the Linux response/step schema below. Do not run another isolated fixture instance concurrently. The adapter refuses an existing sibling fixture app. Three repetitions launch fresh processes and randomly identified native webview profiles. Known background polls can be declared with `waitForCalls` and explicit pending responses; the exact ordered `expectedCalls` must hold before and after capture. Requests use a private 0700 directory; bounded request files and create-only response files remain with the evidence. A page-load gate protects native evaluation callbacks during navigation.

The driver restores/shows the isolated window, pins its position, measures the actual application viewport and compensates for native chrome to reach the requested scene dimensions. It decodes initial images before navigation, waits for fonts and image geometry, settles animations and parks the pointer outside the window. Capture requires three consecutive identical original PNG byte sequences per process; all settling frames are retained, and three fresh-process captures must also compare exactly. Visibility or pixel instability fails the probe.

The comparator records a fixed rectangle covering the entire application viewport, derived from the first capture's actual DOM viewport and device scale. Every repetition must have identical viewport, window bounds and executable hash. Only the OS-owned title bar lies outside that rectangle; original full-window PNGs and their differing-pixel counts are retained. No application pixels are masked, shifted, rescaled or normalized. Comparator tests deliberately change application edge pixels and require failure. Freeze this rectangle/protocol before migration; a passing probe does not establish full native matrix coverage.

## Linux

Extract the frozen `.deb` under a disposable test directory. Use the official `tauri-driver` and `WebKitWebDriver` package matching the host's installed WebKit version. Downloading/extracting `webkit2gtk-driver` and `xvfb` packages does not require changing installed host packages. Do not use an older container driver against newer host WebKit libraries.

```sh
python3 crates/acorn-desktop/scripts/visual-fixtures/linux-xvfb.py \
  configuration.json /path/to/extracted/usr/bin/Xvfb
```

The configuration records `application`, `driver`, `nativeDriver`, `output`, `port`, `sourceSha256`, `renderer`, and `scenes`. Each scene has `id`, `route`, `theme`, `width`, `height`, and optional exact `summaries`. The launcher chooses a free local X display with TCP disabled. Every repetition uses fresh XDG cache/config/data/state directories and a separate native driver/application session. The adapter asserts the real Tauri bridge and original PNG encoding. Only the documented `LIBGL_ALWAYS_SOFTWARE=1` and `WEBKIT_DISABLE_DMABUF_RENDERER=1` renderer fixtures are supported; native sandbox protections remain enabled.

The existing NVIDIA display produced GBM permission errors and screenshot timeouts. The isolated Xvfb software display produced three exact 1280×900 companion-panel captures. Keep the same display/renderer protocol for matching candidates. Capture is viewport-only; longer pages need explicit, matched scroll positions. A visible DOM node count is not a complete control/state census.

Consequential native actions require local fixture responses or safe cancel/disabled paths. These scripts never authorize credentials, publishing, destructive actions or live model execution.

## Native response fixtures and census

Native scene definitions may include `responses`, `steps`, `expectedCalls` and `scrollTo`. `native-responses.js` wraps the exposed presentation API while leaving the native bridge intact. Before any operation step, the driver verifies an intercepted probe. Commands absent from the response map are rejected without native fallback. Resolve, reject and pending responses expose result, error and busy controls; configured cancellation can reject a pending response. Use fictional data only. This tests presentation, not native operation correctness.

The driver verifies the exact command sequence and an empty blocked-command list. It saves original PNGs, DOM observations, rendered HTML, call records and frozen protocol sources. The response fixture unit tests cover fail-closed behavior, cancellation, isolated response values and the required actual native bridge. Compare a new immutable output with:

```sh
node crates/acorn-desktop/scripts/visual-fixtures/compare-probes.mjs /path/to/probe
```

This verifies image/source/protocol/environment pairing and all three image pairs without tolerances. The result explicitly remains a probe rather than a full migration baseline. Keep viewport scroll, focus and disclosure state in the scene definition; viewport captures do not prove coverage of off-screen controls.

Set `mode: "census"` in the Xvfb configuration to run `linux-census.py`. It opens native settings disclosures and traverses local choice buttons and select options, checking the selected state after each action. It never clicks operation buttons. Supply the frozen empty or fictional sample workspace using `workspace`; this seeds the application's existing localStorage recovery format in fresh XDG directories. Raw IndexedDB initialization has a separate intermittent warning state and must receive its own coverage. The census is structural evidence; it does not replace response fixtures, interaction states or per-theme screenshots.

## Before/after matrices

After both sides pass their repeatability checks, compare matching scene definitions with `compare-native-matrices.mjs before after report.json macos` (or `linux`). The comparator verifies fixture/protocol pairing, immutable image hashes and every repeated image pair. macOS uses the frozen full application viewport; Linux uses the full WebDriver viewport. Both drivers accept an optional `accent` per scene so all Grid variants use the same protocol.
