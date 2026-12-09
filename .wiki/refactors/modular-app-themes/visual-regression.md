# Existing-theme migration and screenshot acceptance

The owner requires extensive before screenshots and near-pixel-perfect preservation when existing themes move to the automatically detected modular workflow. This is a mandatory acceptance contract for [MTH](index.md), not optional design documentation. No immutable MTH baseline was captured before the December 2026 UI/Retro changes, so MTH must freeze the current stable production implementation now rather than reconstructing an earlier state. Dioxus remains the production renderer: compare the existing Dioxus application before and after theme extraction, including its unchanged map/editor integrations. No replacement frontend or new component implementation serves as a reference.

## Migration inventory

| Existing appearance | Required package migration and baseline variants |
| --- | --- |
| ACORN Dark | Preserve `dark`, branding, icons, component geometry, default code highlighting and dark-system resolution. |
| ACORN Light | Preserve `light`, branding, icons, component geometry, default code highlighting and light-system resolution. |
| USWDS | Preserve `uswds`, its light scheme, icon treatment, typography, shapes and specialized controls. |
| Grid | Preserve `grid` and all five accents: `tron`, `clu`, `quorra`, `rinzler`, `neon`; include pixel Oakley, accent-dependent branding, glow and selected states. |
| Retro | Preserve `retro`, its olive Field Terminal palette, monospace typography, square geometry, hard shadows, pixel Oakley, icon/banner treatment and current settings/control behavior. |

Every entry becomes an ordinary discovered package or package variant. No legacy registration list, separate picker branch or map allowlist may survive merely for existing themes. `system` resolves registered light/dark packages. Preserve existing URL aliases and separate saved syntax preferences. Compare explicit syntax overrides using both light- and dark-scheme appearances, including existing contrast adaptations.

The generator discovers the package directory tree during build and development regeneration. Adding/removing a temporary package must update available IDs, settings previews, startup resolution, Storybook and specialized consumer validation without handwritten app edits. Runtime installation into an already released executable is not implied.

## Freeze before changing presentation

1. Finish the route/section/control/state inventory from [settings coverage](settings-coverage.md), including state-dependent sections and every existing theme/variant. Record the exact number of required images and document genuine not-applicable cells. A small representative sample is insufficient.
2. Freeze the actual pre-refactor implementation, including relevant uncommitted and untracked source/assets needed to reproduce the current app. Record the commit, source/fixture/lockfile hashes, build commands, generated assets and browser/native bundle digests. A commit ID alone does not identify this dirty worktree. Use an isolated reproducible baseline build without reverting or stashing unrelated work; keep it available until acceptance.
3. Capture from that unmodified production UI and its existing component stories. The Field Terminal mockup, a reconstructed replica or the refactored app cannot produce the existing-theme baseline. Any fixture seam must only stabilize inputs and state; do not change production CSS, fonts, layout or theme behavior to improve captures.
4. Capture three repetitions of each required scene under identical conditions. Resolve instability before freezing the baseline; do not discard unfavorable runs. Review contact sheets and focused views to ensure controls are present, content is loaded and the intended states are visible.
5. Freeze image bytes, scenario manifests, environment definitions and any narrow predeclared noise exceptions together. Hashes make the reference immutable. All applicable baseline phases must complete before changing shared theme runtime/styles or migrating package definitions. If a host is unavailable, the baseline remains incomplete; a later image from already-refactored code is not a substitute.

Store plan-owned artifacts under `_assets/visual-baseline/`, with distinct `before/`, `comparisons/`, `fixtures/` and `environment/` areas. The scenario ID includes theme/variant, route, section/control, state, viewport, device scale, environment and fixture version. Keep originals lossless PNGs; review thumbnails are supplemental. Do not store credentials or user data. After acceptance, retain the baseline, harness and reports in durable test assets or a versioned immutable artifact store before retiring the plan. A screenshot hidden in a temporary directory or chat is not acceptance evidence.

## Required screenshot matrix

- **Every production route, every existing theme/accent:** whole-page captures at 1280 px and 390 px; use fixed viewport heights recorded in the manifest. Capture every additional scroll region explicitly because a whole-page capture does not reveal internally scrolled or collapsed content. Include root and `/acorn/` entry/loading and deep-link cases with local assets.
- **Every settings section:** closed and expanded, nested and conditionally rendered. Capture each control's applicable default, hover, pressed, selected/checked, keyboard-focus, disabled, read-only, invalid, busy and long-content states as focused crops at a standard viewport. A whole-page percentage must not conceal a small broken control. Include result-count branches, native-unavailable states and all native-only settings families.
- **Responsive behavior:** full settings/component coverage at 320, 390, 768 and 1280 px where the surface supports those widths. Native windows use their actual supported minimum (currently 360 px), rather than claiming impossible 320 px native coverage. Include 200% zoom and representative long labels/Unicode at the supported widths. Repeat the same device scale in each before/after pair.
- **Component and workflow inventory:** all 19 current catalog families, five composed workflow pattern families, editor diagnostics, forms, tables, result views, menus/tooltips, disclosures, selection indicators, empty states, alerts/toasts, dialogs/drawers, chat/Oakley states and launcher. State coverage supplements production-route coverage; Storybook alone is insufficient.
- **Specialized surfaces:** graph canvas and entity/relationship lists, map layer/provider/legend/attribution UI, local-data/CZML settings, code blocks and live editor gutters/selection/diagnostics, detached editor windows, boot/recovery UI, settings thumbnails, branding/favicon assets and Grid accent effects. Capture static keyframes for motion plus separate behavior checks; a paused screenshot does not prove animation correctness.
- **Preference paths:** fresh/default, saved choice/reload, URL override, `system` in both schemes, all Grid accents, auto and every explicit syntax choice on applicable light/dark surfaces, theme switching and cross-window synchronization.
- **Environment coverage:** Chromium, Firefox and WebKit have separate browser baselines for the route/variant matrix and applicable settings/state captures. The actual macOS ARM64 and selected supported Linux packaged webviews have their own baselines, particularly for desktop-only settings and controls. An engine's screenshot must not be compared against another engine's reference. Record deferred Windows/Intel macOS as unverified, not passed.

MTH-01 resolves and enumerates this matrix, including any justified equivalent-state reductions, before capture. It may not silently drop routes, themes, accents, settings sections or state categories to hit an image-count or time target. If the matrix exceeds a five-hour slice, add bounded capture phases by route family or environment.

## Deterministic capture conditions

Pin browser/webview version, OS/build/architecture, rendering environment/GPU where relevant, viewport, device pixel ratio, zoom, color profile, locale, timezone, font files and font-rendering configuration. Wait for fonts, images, stylesheet/application readiness and explicit component readiness signals. Before and after use identical fixture inputs, selected record, settings values, focus, pointer location, scroll offsets and window size.

Use synthetic local records, fixed clocks/IDs and stable local/network-response fixtures. Wait for asynchronous results. Fix graph layout/seed/camera and map camera/data/imagery using the same fixture state in both versions. Pause animation at documented frames and hide only the blinking caret when it is not itself under test; inspect focus indicators and selection normally. Do not rely on arbitrary sleeps to prove readiness.

Prefer deterministic content over masks. A mask is allowed only for a precisely identified, irreducibly volatile non-theme region, fixed in the baseline manifest before refactoring. Never mask text, icons, controls, selected indicators, borders, focus rings, dialogs, settings or theme-sensitive chart/map UI. Do not blur, rescale, auto-align, broadly crop or normalize colors to make different renderings look equivalent. Crop coordinates are identical and recorded for each pair.

If an engine/font/OS update changes rendering, rerun the preserved **old implementation** in the new environment and establish a separately identified baseline. Never overwrite the original or derive the new reference solely from the migrated implementation. Keep environment changes separate from refactor acceptance.

Concurrent product changes must not silently invalidate comparison scenes. Either keep the migration on the frozen feature baseline, or apply the independently reviewed feature change to the preserved old-theme implementation and capture a separately versioned before baseline for the affected scenes. Update the route/state inventory and retain the earlier references. Do not mix unrelated feature diffs into theme acceptance or treat them as permissible visual noise.

## Near-pixel-perfect acceptance

The default target is **zero differing unmasked pixels** in a same-environment comparison. Before and after image dimensions must match. Typography, line wrapping, control size/position, spacing, borders, radii, shadows, icons, selected/disabled/focus styling and scroll geometry must remain unchanged. No one-pixel layout shift is excused as raster noise.

Only subvisual raster noise demonstrated by the three pre-refactor repeat captures may receive a predeclared per-scene exception. Such an exception is limited to two intensity levels per 8-bit RGB channel and at most the lesser of 25 pixels or 0.01% of the unmasked image area; count differing pixels rather than hiding them behind a broad perceptual threshold. Apply the same rule independently to focused control crops. The exception cannot cover a changed color token, missing glyph, edge movement or semantic state. If the baseline is noisier, stabilize capture or mark the comparison unresolved instead of increasing tolerances after observing the refactor. These are plan acceptance limits, not claims about the current harness's capabilities.

For every scene, retain expected/before PNG, actual/after PNG, an absolute-difference heatmap, an overlay or side-by-side view, dimensions, changed-pixel count and ratio, maximum channel delta, masks/exceptions and pass/fail. Produce contact sheets organized by theme, route and state and focused views for all nonzero differences. Automated thresholds plus human review of differences are required; a low whole-page mismatch ratio cannot excuse a visibly wrong checkbox or label.

Prove the comparator detects deliberate fixture-only perturbations: a one-pixel control shift, a color change, a missing focus outline, changed text wrapping and a removed settings control. These negative checks do not mutate product code or the frozen baseline.

**Acceptance is per existing theme and variant, then aggregate.** Missing baseline/after images, uncovered states, environment mismatch, unexplained differences, a widened tolerance or automatically refreshed snapshots fail the migration. Do not run snapshot-update mode as the fix for a refactor regression. If the owner wants a visual improvement or correction, record it as a separately reviewed design change with exact affected references; it cannot be smuggled into the preservation refactor. Existing defects may be documented without authorizing a redesign.

## Interaction and new-theme boundaries

Screenshots are necessary but do not prove behavior. Retain keyboard/focus-return, hit-target, selection, persistence, native-authorization, reduced-motion and accessibility checks. Refactoring cannot change actions or stored data to achieve visual parity.

Retro has no production before baseline. Its first visual acceptance is against the owner-reviewed Retro design and complete settings inventory. Once accepted, freeze its production screenshots for future regressions. Any shared component adjustment made for Retro must also pass all affected existing-theme comparisons.
