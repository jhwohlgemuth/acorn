# ACORN banner asset guide

This directory is the source of truth for ACORN banner artwork. The web build copies selected files into `crates/acorn-web/assets/generated/`; generated copies are build output and must not be edited directly.

Read this guide before creating, tracing, or changing a banner. Banner work is complete only when the SVG structure remains composable, the rendered result matches its reference artwork at the native canvas size, and the focused web checks pass.

## Asset layout

| Variant | Canonical SVG | Canvas | Composed artwork | Raster reference |
| --- | --- | --- | --- | --- |
| Shared ACORN (Light, dark, retro, and USWDS) | `banner.svg` | `257 13 1403 577` | `acorn.svg`, `leaf.svg`, `themes/uswds/flag.svg` | None |
| Grid | `themes/grid/banner.svg` and `themes/grid/banner-still.svg` | `125 -10 1898 769` | `acorn-pixel.svg`, `leaf.svg` | The animated and still SVGs must retain matching geometry |

The shared vector parts are:

- `acorn.svg`: the single upright, complete acorn drawing used by the shared banner.
- `acorn-pixel.svg`: the upright pixel-art acorn used by both Grid banners.
- `leaf.svg`: the single ORNL leaf drawing used by every banner.
- `themes/uswds/flag.svg`: the isolated flag that the shared banner shows only in the USWDS theme.

`banner-docs.svg` is the self-contained light/dark variant used in the repository README and book. Regenerate it with `node scripts/generate-docs-banner.mjs` after changing the shared banner, acorn, or leaf. It embeds the acorn and leaf so it can render as an image and omits the USWDS-only flag.

## Trimmed canvases

Every banner and shared part is cropped to its drawn content, so its box carries no blank margin. The Canvas column above is each banner's `viewBox`; `width` and `height` repeat its size. A banner keeps the coordinates it was drawn in and moves only its `viewBox` origin, so its letters, images, clip paths, masks, and filter regions are unchanged. The crops are `acorn.svg` `302 224 430 589`, `themes/uswds/flag.svg` `801 124 258 190`, and the already tight `leaf.svg` `0 0 86.01 103.66`.

When a part's `viewBox` changes, refit every `<image>` that shows it so the rendered pixels do not move. For an image at `(x, y, width, height)` showing a part whose `viewBox` changes from `(vx, vy, vw, vh)` to `(nx, ny, nw, nh)`, with `sx = width / vw` and `sy = height / vh`:

```text
x'      = x + (nx - vx) × sx
y'      = y + (ny - vy) × sy
width'  = nw × sx
height' = nh × sy
```

Leave any rotation unchanged: its pivot is in banner coordinates. After artwork changes, rasterize the banner with its parts inlined, find the drawn pixels' bounding box, and set the banner `viewBox` to it. Then update the `--banner-*` values in `crates/acorn-web/assets/app.css` described below.

## Home banner layout

The web Home view inlines both banners: the shared banner for Light, dark, retro, and USWDS, and the Grid banner. An SVG loaded through `<img>` cannot load the external parts it composes. `crates/acorn-web/src/ui.rs` rewrites the relative `themes/uswds/flag.svg`, `acorn.svg`, `acorn-pixel.svg`, and `leaf.svg` references to the bundled assets and prefixes the Grid IDs so the two inlined banners do not collide. Grid needs only `banner.svg` in the app because its own styles stop the scan sweep under reduced motion.

`crates/acorn-web/assets/app.css` positions the trimmed artwork exactly where the original full canvases placed it. Each breakpoint sets `--banner-width`, the width the original canvas spanned, along with the outer `--banner-top` and `--banner-bottom` margins. Each theme sets fractions of `--banner-width`: `--banner-span` (artwork width), `--banner-inset-top` and `--banner-inset-bottom` (the blank space the canvas used to hold), and `--banner-shift` (horizontal offset of the artwork centre). Light, dark, and retro use `1403 / 1930`, `13 / 1930`, `260 / 1930`, and `-6.5 / 1930`. Grid uses `1898 / 2172`, `0`, `0`, and `-12 / 2172`; its enlarged acorn extends past the original canvas, so the banner reserves its full artwork height. Grid multiplies its span and shift by `--grid-banner-scale`, `.832` by default so its wordmark matches the other themes' wordmark size, and `1` at the wide/HD breakpoint, where the larger Grid wordmark is kept. USWDS uses the same banner and values, so its wordmark is exactly the Light wordmark. Its theme rules show `#flag`, let it draw outside the `viewBox` with `overflow:visible`, and set `--banner-shift` to `-199 / 1930` so the wordmark and flag together stay centred.

Do not create theme-specific copies of `acorn.svg`, `acorn-pixel.svg`, or `leaf.svg`. A change to a shared file affects every banner that uses it and must be checked in each.

## Required SVG structure

Every banner must keep the letters addressable as separate elements:

```xml
<path id="a" .../>
<path id="c" .../>
<g id="r" ...>
  <rect id="r-stem" .../>
  <path id="r-shape" .../>
</g>
<path id="n" .../>
```

The `R` must be a complete letter. Do not remove geometry from `r-stem` or `r-shape` to imitate an acorn overlap. Create overlap by ordering complete elements in the banner instead.

Compose shared artwork with `<image>` references. The shared banner uses paths relative to this directory:

```xml
<image id="leaf" href="leaf.svg" ... aria-hidden="true"/>
<image id="acorn" href="acorn.svg" ... aria-hidden="true"/>
```

Theme banners are two directories below the shared files and therefore use:

```xml
<image id="leaf" href="../../leaf.svg" ... aria-hidden="true"/>
<image id="acorn" href="../../acorn.svg" ... aria-hidden="true"/>
```

Grid keeps `image#acorn-art` (`href="../../acorn-pixel.svg"`) in `<defs>`, where it serves only as the alpha mask `#acorn-glyph`. `g#acorn` paints `rect.acorn-fill` with `style="fill:var(--grid-accent, #64dbea)"` through that mask, so the acorn takes the active Grid accent colour in the app and the default cyan when the file is opened alone. The same mask shapes the scanlines and sweep. Preserve the wrapper, the mask, and their internal references in both Grid files, and do not hue-rotate `.banner-grid` for accents. The acorn is scaled 1.3× around the acorn centre `(1072.704, 446.898)` and shifted 30 units right so it fills the gap between `c` and `r`; the acorn mask, glow filter, fill, scanline, and sweep regions all cover `600 -400 1000 1500`. The leaf works the same way: `image#leaf` sits in `<defs>` as the mask `#leaf-glyph`, and `g#leaf-holo` paints `rect.leaf-fill` and the scanlines through it with the same `#holo` glow as the acorn. The leaf's stalk tip, at `(0.905, 0.99)` of its box, sits on the base of the acorn's stem, where the stem meets the cap (pixel `19, 8.5` of the 39 × 52 pixel acorn, after rotation).

The shared banner keeps the USWDS flag as an independent, hidden image after the wordmark:

```xml
<image id="flag" href="themes/uswds/flag.svg" ... display="none" aria-hidden="true"/>
```

The flag lies outside the wordmark `viewBox`, so the banner opened directly or through `<img>` shows only the wordmark. Only the USWDS theme's CSS reveals it. Do not widen the `viewBox` to include the flag; that would add blank space to every other theme.

Do not inline the shared acorn, pixel acorn, leaf, or USWDS flag geometry into a banner, embed it as a data URL, or convert it to a raster image. Keep the literal `themes/uswds/flag.svg`, `acorn.svg`, `acorn-pixel.svg`, and `leaf.svg` references: the web Home view replaces those relative URLs when it inlines the shared banner.

Each banner root must retain its native `viewBox`, `width`, `height`, `role="img"`, `aria-label="ACORN"`, and `<title>ACORN</title>`. Component images are decorative within the labelled banner and remain `aria-hidden="true"`. Preserve `preserveAspectRatio="none"` where it is already used because the placement values were fitted with that behavior.

## Layering

SVG source order is back-to-front: a later sibling is painted over an earlier sibling. Preserve each variant's intentional order instead of normalizing all banners to the same sequence.

The shared wordmark deliberately orders the relevant elements as:

```text
R → leaf → acorn → C
```

This places the acorn behind the `C` and in front of the complete `R`. The acorn must be small and far enough left that the `R` is not visible through the rightmost cap line. The flag follows the `C` and is painted last.

Grid has theme-specific layer order and effects. Retain its existing source order while editing placement, and keep `banner.svg` and `banner-still.svg` geometrically synchronized even when their animation styles differ.

## Current locked placement

These values describe the current fitted artwork and are enforced where noted by `crates/acorn-web/scripts/acceptance.test.mjs`:

| Variant | Leaf | Acorn | Transform |
| --- | --- | --- | --- |
| Shared | `x=948`, `y=13.5`, `width=150`, `height=173` | `x=832.706`, `y=116.867`, `width=380.281`, `height=520.283` | `rotate(29.95 1025.5 290)` |
| Grid animated and still | `x=1027.21`, `y=18.034`, `width=149.24`, `height=202.8` | `acorn-pixel.svg` at `x=834.595`, `y=89.419`, `width=536.218`, `height=714.957`, scaled uniformly so its pixels stay square | `rotate(30 1105.69 336.531)` |

The shared banner places the USWDS flag at `x=1636.75`, `y=200.939`, `width=420.909`, `height=309.959`. `flag.svg` keeps the coordinate space of the original traced USWDS banner, so this placement is that banner's flag, scaled by the ratio of the shared and original `N` heights (≈1.6314) and anchored to the bottom-right of the shared `N`. Treat a requested movement, resize, or rotation as an intentional contract change and update the matching acceptance assertion.

## Moving and resizing rotated artwork

An image rotated around its center must move with its rotation pivot. For an existing image at `(x, y)` with `rotate(angle cx cy)`, a rigid shift of `(dx, dy)` is:

```text
x'  = x  + dx
y'  = y  + dy
cx' = cx + dx
cy' = cy + dy
```

Changing only `x` or `y` while leaving the pivot fixed moves the image along a rotation arc and does not produce a simple pixel shift.

To scale an image around its current visual center `(cx, cy)` by factor `s`:

```text
width'  = width  × s
height' = height × s
x'      = cx - width'  / 2
y'      = cy - height' / 2
```

Keep the pivot at `(cx, cy)`. Scale width and height by the same factor unless a deliberate distortion is part of the reference. Keep banner-specific tilt, scale, and translation on the `<image>` instance; `acorn.svg` itself stays upright and reusable.

## Editing an existing banner

1. Edit the canonical file under `docs/src/_assets/`, never its generated copy.
2. Record the existing canvas, element order, external `href` values, image rectangle, and rotation pivot before changing anything.
3. Make the smallest geometry or placement change that satisfies the request. Do not retrace unaffected letters or reformat long path data.
4. Preserve the complete `R` and use source order for overlaps.
5. If `acorn.svg` changes, inspect the shared banner with and without the USWDS flag. If `acorn-pixel.svg` changes, inspect Grid animated and Grid still. If `leaf.svg` changes, inspect all three.
6. If the shared wordmark changes, refit the flag so it still sits right of the `N`. If Grid geometry changes, make the same geometry change in both Grid banner files.
7. If an asserted placement, layer relationship, or file reference changes intentionally, update the focused assertions in `crates/acorn-web/scripts/acceptance.test.mjs` in the same change.
8. Render at the native canvas size and complete the visual checks below.

## Creating a banner or theme variant

1. Start from the structurally closest existing banner, but replace only theme-specific letter geometry, colors, effects, and placement.
2. Give the new SVG an explicit native canvas and the accessible root metadata described above.
3. Keep `a`, `c`, `r`, and `n` separate; build the full `R` from `r-stem` and `r-shape`.
4. Reference the existing shared `acorn.svg` and `leaf.svg` with the correct relative paths. Add new theme-specific artwork as a separate SVG beside that theme's banner.
5. Establish the layer order in source, then verify every intended overlap. Do not cut letter geometry to create an overlap.
6. Add the canonical-to-generated mapping to `crates/acorn-web/build.rs`. If the theme directory is new, create its generated directory in the same build chain.
7. Add or update the consumer in `crates/acorn-web/src/ui.rs` and extend the banner and staging cases in `crates/acorn-web/scripts/acceptance.test.mjs`.
8. Keep any original reference PNG unless the task explicitly calls for replacing it.

## Pixel-perfect visual checks

Serve the asset directory over HTTP so external relative SVG references resolve consistently:

```powershell
python3 -m http.server 8000 --directory docs/src/_assets
```

Open the relevant SVG through `http://localhost:8000/` and render it at its exact `viewBox` dimensions. Compare it with the theme's raster reference cropped to the same `viewBox` region, such as `257 13 1403 577` of the `1930 × 850` Light PNG, using a 50% opacity overlay or difference blend. Raster anti-aliasing may vary, but silhouettes, baselines, gaps, and overlap boundaries must coincide.

At minimum, inspect:

- every letter edge and baseline;
- the leaf stem and its junction with the cap;
- the acorn size, tilt, cap slots, and body outline;
- the acorn-to-`C` overlap;
- the complete `R`, including the rightmost cap line where no `R` should show through;
- the flag bounds and field/stripe alignment for USWDS;
- clipping at all four canvas edges; and
- both Grid files at the same animation frame or with animation disabled.

After changing a shared component, repeat this inspection for every banner. Do not approve a shared change from only one theme preview.

## Verification

Run staging and focused checks sequentially; the acceptance test compares generated files with their canonical sources, so do not run it while `cargo check` is still copying assets.

From the repository root:

```powershell
cargo check -p acorn-web
Push-Location crates/acorn-web
node --test --test-name-pattern "staged theme|banners isolate" scripts/acceptance.test.mjs
Pop-Location
cargo fmt --check -p acorn-web
git diff --check
```

Also parse every edited SVG as XML. On PowerShell:

```powershell
$files = @(
    "docs/src/_assets/banner.svg",
    "docs/src/_assets/themes/grid/banner-still.svg",
    "docs/src/_assets/themes/grid/banner.svg"
)
$files | ForEach-Object { $null = [xml](Get-Content -Raw $_) }
```

Finish by checking `git status --short` and the focused diff. Confirm that only canonical sources, required code or tests, and intentional documentation changed.
