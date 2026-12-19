# ACORN browser component catalog

For a searchable component test UI with individual stories, controls, themes, viewport presets, interaction tests, and accessibility inspection, use the [ACORN Storybook](storybook/README.md). Start it with `make storybook` after installing its isolated dependencies.

Run `make design-preview` to serve the catalog on port 8000 and open it in your default browser. Set `DESIGN_SYSTEM_PORT` to use another port. The page also opens as a local file. It uses the production `assets/app.css` and local catalog layout CSS. Each section shows its `#<id>` beside its title, and each example has a `#<section>-<example>` label. Hover a label for its full name. Section IDs are also the component IDs in `components.json`. Switch appearance at the top to inspect Dark, Light, Retro, USWDS, and Grid. Use Tab to inspect focus styles. At 390px, the catalog becomes one column.

The **Agent avatar** specimen shows Oakley's static states and links to the interactive [Oakley preview](oakley/README.md) in `oakley/` (`make oakley-preview` opens it directly), which holds the avatar's design spec, SVG generator, and SVGs. `npm --prefix crates/acorn-web run test:design-system` runs the catalog and Oakley checks. This folder and those tests are excluded from Cargo packages.

The catalog contains synthetic visual examples. Interactive Dioxus, editor, drawer, map, and dashboard behavior is exercised by `scripts/parity-smoke.mjs` against the built application. A static specimen does not establish keyboard or screen-reader behavior.

## Foundations package

`node crates/acorn-web/design-system/build.mjs` regenerates the design-system foundations from the production workspace: `tokens/foundations.json` (tokens, assets and licenses), `tokens/tokens.css` (one custom-property block per theme and Grid accent), `themes/themes.json`, and unchanged copies of the artwork and license texts in `assets/` and `licenses/`. Do not edit those outputs by hand. `build.mjs --check` fails when they are stale, break the schemas in `schema/`, or name a remote host. `scripts/design-system-foundations.test.mjs` also checks in Chromium that `tokens.css` resolves the same values as `assets/app.css` for every theme and accent. Theme-specific component rules (Grid glows, Retro and USWDS square corners on every element) stay in `app.css` until the WDS-04 component recipes describe them.

## Recipes, agent guidance and consumers

`components.json` is the schema 1.0.0 recipe catalog. It holds the component recipes and workflow patterns, and each one links to its Storybook Docs page. `build.mjs --check` validates it, checks that every CSS selector and Dioxus symbol it cites still exists in the source, and validates `agent-manifest.json`. [`AGENTS.md`](AGENTS.md) explains how to build ACORN-like pages from package files alone. `examples/html/` and `examples/dioxus/` are clean-room consumers that use only `tokens/`, `assets/` and the example styles. Test them with `node --test design-system/examples/html/consumer.test.mjs` from `crates/acorn-web`, and run `cargo test` inside `examples/dioxus/` (it is a standalone crate, not part of the workspace).
