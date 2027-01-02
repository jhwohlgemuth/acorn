# Bundled theme packages

Every physical appearance is discovered from `*/theme.json`. `system` is a saved preference that resolves to the `dark` or `light` package. Package directory names are independent of persisted IDs. The browser and the Tauri frontend use the same generated assets; packages do not supply executable JavaScript or replace Dioxus components.

Run `make web-themes` after an edit. Cargo, the map/editor builds and Storybook also generate before consuming the registry. `make web-dev` watches additions, removals and edits; Storybook's Vite plugin watches the same inputs. An incomplete edit reports an error and retains the last valid outputs while the watcher waits for the next edit. Production generation fails on invalid input.

## Package files

- `theme.json` describes the stable ID, label, group, note, saved-mode description, display order, resolved color scheme, syntax default, branding capability, preview status, optional shared effect, accent choices and local assets. The schema version is `1`. IDs use lowercase letters, digits and hyphens; `system` is reserved. `ACORN` groups the system/light/dark picker; other packages get a tile. Accent metadata selects the existing Grid accent controls and persistence behavior.
- `tokens.css` owns token values. `contract.json` lists the required surface, text, border, interaction and status roles. Declare the complete palette on `.workspace[data-theme=your-id]`; the generator also exposes these values on the document root and derives an initial loading surface and thumbnail. Preserve native input semantics when styling controls.
- Optional `overrides.css` owns scoped presentation that needs more than token values. Keep selectors under the package's theme root or its thumbnail class. Preserve control visibility, accessible names and interaction behavior. The existing icon, Oakley and Grid effects implementations remain shared application capabilities.
- Optional local images and fonts are listed in `assets`. CSS URLs name those paths relative to the package. Generation validates containment and supported formats, then embeds the bytes as data URLs, which work under `/`, `/acorn/` and offline. Remote imports/URLs and undeclared files fail generation.

To add a package, create a directory with the manifest and complete token declarations. Use an existing manifest as a reference, change its ID, label and picker class, and use an empty `group` and `accents` for a standalone appearance. Copy token declarations into a new scoped rule, rather than copying legacy cascade markers. Generate, run the checks below, and review production controls at mobile and desktop widths. No application theme list, Rust match arm, map union, catalog menu or Storybook list needs editing.

The published LEAF package still needs three manual edits, because it states facts that a manifest does not hold. `make design-check` fails until the first two are done:

1. Add the theme to `THEMES` in `design-system/build.mjs` with its summary, artwork, accessibility notes and nonportable behavior, then run `node crates/acorn-web/design-system/build.mjs`.
2. Add an option to the theme menu in `design-system/examples/html/index.html`.
3. Add a color preview to `docs/src/concepts/leaf.md`; `design-system/scripts/check-drift.test.mjs` compares it with the published values.

Two lists in Rust also name themes. `acorn-schema` is published without these packages, so add a new theme or accent ID to `STORED_VALUES` in `crates/acorn-schema/src/browser_storage/mod.rs`; `test_stored_values_match_the_browser_scripts` fails until it matches. Add the theme to `Theme` in `src/assistant/capability/settings.rs` if Oakley should be able to choose it.

## Cascade preservation

`assets/app.template.css`, `geospatial/src/map.template.css` and `index.template.html` retain shared structure. Existing package rules have numbered `slot` comments; matching `theme-slot` comments preserve their original cascade positions. These markers relocate existing rules without changing their priority. New packages need no slots: their scoped CSS is appended automatically. Unknown or duplicate slots fail generation. Dark and Light remain required because system preference depends on them; deleting another package removes its metadata and slotted styles.

Generated `assets/app.css`, `geospatial/src/map.css`, `index.html`, `src/themes_generated.rs` and `assets/generated/themes/*` must not be edited directly. Generation validates the whole input set first, replaces output files atomically and leaves unchanged files untouched. Build callers wait for generation before compilation; `--check` reports missing or stale outputs. Generated registries and styles are committed so review can inspect the concrete result.

The first extraction retained exact app/map CSS bytes. The following integration replaces shared light-theme name lists with `data-color-scheme`, propagates package branding and default syntax, and supplies generic previews. Legacy overrides intentionally retain their existing selectors and values. Further token normalization is a separate presentation change requiring matched screenshots.

## Checks

```sh
python3 crates/acorn-web/scripts/build-themes.py --check
python3 crates/acorn-web/scripts/test-build-themes.py
node --test crates/acorn-web/assets/effects.test.mjs crates/acorn-web/geospatial/tests/bridge.test.mjs
node --test crates/acorn-web/scripts/theme-visual.test.mjs
make web-build
```

`theme-visual-capture.mjs` captures three fresh contexts for each declared scene and records source/build, browser, viewport, fixture, protocol and image hashes. It rejects missing assets, external requests and application errors. `theme-visual-matrix-compare.mjs` pairs matching environments and fixtures and compares original PNG pixels exactly. Differences and unstable captures require investigation; they are not automatically accepted. Browser screenshots do not establish native WKWebView or WebKitGTK acceptance.
