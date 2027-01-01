# Theme screenshot acceptance contract

This contract belongs to the [modular theme plan](index.md). The owner requires near-pixel-perfect results after the move to theme packages. The reference is always the old implementation: `main` at `1afa7fa73`, built in a separate worktree, including its map and editor. A mockup, a replica or the refactored app cannot supply it.

The stored December reports compare older commits and do not cover the current code. MTH-16 records the browser comparison. MTH-10, MTH-11 and MTH-11A record the native ones.

## Appearances to preserve

| Appearance | What must not change |
| --- | --- |
| Dark | Palette, branding, icons, control geometry, default syntax colors and `system` resolution |
| Light | The same, for light resolution |
| USWDS | Light scheme, substituted icons, typography, shapes and specialized controls |
| Grid | All five accents (Tron, Clu, Quorra, Rinzler and Neon), pixel Oakley, accent-dependent branding, glow and selected states |
| Retro | Olive palette, monospace type, square geometry, hard shadows, pixel Oakley, icons, banner and current settings behavior |

Retro has a baseline like the others. Its package must match that baseline before any approved gap repair begins. An approved repair then replaces only the references it names.

## Making the baseline

1. Use the baseline commit named in the plan. Record it with lockfile and fixture hashes, build commands, and browser, web output and native build digests.
2. Build that commit and the candidate in separate clean worktrees. Do not revert or stash anyone's work to obtain a clean state.
3. Capture both sides in the same environment, three times per scene. Fix instability; do not discard a bad run.
4. Review contact sheets so that each image shows the control and state it claims.
5. Record the image hashes. An image of refactored code never fills a gap in the baseline. If a host is unavailable, its comparison stays open.

## Where evidence is kept

| Evidence | Location |
| --- | --- |
| Inventory, browser scenes, baseline hashes and results | `crates/acorn-web/scripts/fixtures/theme-visual/`, tracked in Git |
| Native scene definitions | `crates/acorn-desktop/scripts/visual-fixtures/`, tracked in Git |
| Images, difference images and contact sheets | `target/theme-visual/`, not tracked |
| Accepted before, after and difference images | An archive the owner chooses before the plan is retired |

The December images are outside the repository, in the archives named in the [old checkpoint](progress.md); their hashes are in the stored summary.

Images stay out of `.wiki` and Git. The planning browser loads the whole wiki within a 256 MiB limit, and thousands of images would exceed it and permanently enlarge the repository. If `target/` is removed, rebuild the baseline commit in its recorded environment and confirm the hashes. If the environment can no longer reproduce them, use archived copies; do not accept new hashes. Copy each reviewed baseline outside `target/` as soon as it is accepted.

## Required scenes

- **Every route in every appearance and accent** at 1280 and 390 px, with fixed viewport heights. Capture internal scroll regions separately. Include loading and deep links at the root and `/acorn/`.
- **Every settings section**, closed, open and nested, with a close crop of each control state. A whole-page percentage must not hide a broken checkbox.
- **Responsive layouts** at 320, 390, 768 and 1280 px where supported, plus 200% zoom and long or non-Latin labels. The desktop window's minimum width is 360 px, so native scenes do not claim 320 px.
- **Every catalog component family and workflow pattern**: currently 20 and five, including editor diagnostics, forms, tables, menus, dialogs, alerts, empty states and chat.
- **Specialized surfaces**: graph canvas and lists, map controls and attribution, local data settings, code blocks, editor gutters, detached windows, startup and recovery screens, theme previews and favicons.
- **Preference paths**: first use, saved choice, URL override, `system` in both schemes, every accent, every syntax choice on light and dark, and synchronization across windows.
- **Environments**: Chromium, Firefox, WebKit, packaged macOS ARM64, one supported packaged Linux app and an unpackaged Windows 11 x86_64 build, each compared only with itself. Record Intel macOS and Windows ARM64 as unverified.

A phase may combine equivalent states when it records why. It may not drop a route, theme, accent, settings section or state category to meet a time or image limit. Work that does not fit becomes another capture phase.

## Capture conditions

Fix the browser or webview version, OS, architecture, viewport, device scale, zoom, color profile, locale, timezone and fonts. Use synthetic records, fixed clocks and IDs, and stored network responses. Fix the graph layout and seed, map camera and imagery. Wait for explicit readiness signals, not fixed delays. Pause motion at recorded frames and hide the blinking caret unless it is under test.

Prefer stable content to masks. A mask is allowed only for a named region that cannot be made stable and has no theme styling, and it is recorded before the comparison. Do not mask text, icons, controls, borders, focus rings or themed map and chart parts. Do not blur, rescale, align or recolor images to make them match.

WebView2 updates itself on Windows, so check its version before every comparison. If a browser, webview, font or OS update changes rendering, capture the **old implementation** again in the new environment as a separate version. If another change alters the UI before the packages land, port it and move the baseline to the new `main` commit.

## Acceptance

The target is **zero differing pixels** outside masks, with equal image dimensions. Text wrapping, position, spacing, borders, shadows, icons and state styling must match. A one-pixel shift is a failure.

One exception exists for noise that the three original captures already showed. It is recorded for that scene before the comparison and allows at most two levels per 8-bit color channel, on at most 25 pixels or 0.01% of the image, whichever is smaller. It never covers a changed color, glyph, edge or state. If a scene is noisier than that, stabilize it or leave it unresolved.

Each comparison keeps the before image, after image, difference image, dimensions, changed-pixel count and ratio, largest channel difference, masks and result. A person reviews every nonzero difference. The comparator must first prove that it catches a one-pixel shift, a color change, a missing focus outline, changed wrapping and a removed control.

Acceptance is recorded for each appearance and accent, then for the whole set. Missing images, a different environment, an unexplained difference, a widened tolerance or a refreshed reference is a failure. A visual improvement is a separate owner-reviewed change that names the references it replaces.

Screenshots do not prove behavior. Keyboard use, focus return, persistence, native authorization, reduced motion and accessibility keep their own checks.
