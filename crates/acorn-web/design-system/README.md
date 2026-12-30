# ACORN browser component catalog

This folder is the source of **LEAF** (Layouts and Elements for Accessible Frontends), the ACORN Workspace Design System. LEAF is a code name for people; the package ID stays `acorn-workspace-design-system`.

For a searchable component test UI with individual stories, controls, themes, viewport presets, interaction tests, and accessibility inspection, use the [ACORN Storybook](storybook/README.md). Start it with `make storybook` after installing its isolated dependencies.

Run `make design-preview` to serve the catalog on port 8000 and open it in your default browser. Set `DESIGN_SYSTEM_PORT` to use another port. The page also opens as a local file. It uses the production `assets/app.css` and local catalog layout CSS. Each section shows its `#<id>` beside its title, and each example has a `#<section>-<example>` label. Hover a label for its full name. Section IDs are also the component IDs in `components.json`. Switch appearance at the top to inspect Dark, Light, Retro, USWDS, and Grid. Use Tab to inspect focus styles. At 390px, the catalog becomes one column.

The **Agent avatar** specimen shows Oakley's static states and links to the interactive [Oakley preview](oakley/README.md) in `oakley/` (`make oakley-preview` opens it directly), which holds the avatar's design spec, SVG generator, and SVGs. `npm --prefix crates/acorn-web run test:design-system` runs the catalog and Oakley checks. This folder and those tests are excluded from Cargo packages.

The catalog contains synthetic visual examples. Interactive Dioxus, editor, drawer, map, and dashboard behavior is exercised by `scripts/parity-smoke.mjs` against the built application. A static specimen does not establish keyboard or screen-reader behavior.

## Foundations package

`node crates/acorn-web/design-system/build.mjs` regenerates the design-system foundations from the production workspace: `tokens/foundations.json` (tokens, assets and licenses), `tokens/tokens.css` (one custom-property block per theme and Grid accent), `themes/themes.json`, and unchanged copies of the artwork and license texts in `assets/` and `licenses/`. Do not edit those outputs by hand. `build.mjs --check` fails when they are stale, break the schemas in `schema/`, or name a remote host. `scripts/design-system-foundations.test.mjs` also checks in Chromium that `tokens.css` resolves the same values as `assets/app.css` for every theme and accent. Theme-specific component rules (Grid glows, Retro and USWDS square corners on every element) stay in `app.css`.

## Recipes, agent guidance and consumers

`components.json` is the schema 1.0.0 recipe catalog. It holds the component recipes and workflow patterns, and each one links to its Storybook Docs page. `build.mjs --check` validates it, checks that every CSS selector and Dioxus symbol it cites still exists in the source, and validates `agent-manifest.json`. [`AGENTS.md`](AGENTS.md) explains how to build ACORN-like pages from package files alone. `examples/html/` and `examples/dioxus/` are clean-room consumers that use only `tokens/`, `assets/` and the example styles. Test them with `node --test design-system/examples/html/consumer.test.mjs` from `crates/acorn-web`, and run `cargo test` inside `examples/dioxus/` (it is a standalone crate, not part of the workspace).

If you are reading this inside the package: `index.html`, `storybook/` sources, `build.mjs` and `scripts/` stay in the ACORN repository. A recipe's `recipe.html` names that repository page; `recipe.story` opens in the packaged `storybook/`.

## When the workspace UI changes

Storybook and LEAF are built from the workspace, but only part of that is automatic. Storybook loads `assets/app.css` and the map styles directly, so style changes reach it at the next build. Its component examples come from `index.html`, which is a hand-written copy of the Dioxus markup.

| You changed | Update in the same change |
| --- | --- |
| Theme values in `themes/*/tokens.css`, or shared artwork | Run `make web-themes`, then `node crates/acorn-web/design-system/build.mjs`. If a theme color changed, also update the previews in `docs/src/concepts/leaf.md`. |
| A component's markup, classes, states, ARIA or keyboard behavior | Its specimen in `index.html`, its recipe in `components.json`, and the HTML and Dioxus examples if they use it |
| A composed page, such as Portfolio or the details drawer | Its pattern in `components.json` and its story in `storybook/stories/` |
| A new or removed component, pattern or theme | The rows above, plus its story and the theme lists. `make design-check` names what is missing. |
| Anything LEAF users will notice | An entry in [`CHANGELOG.md`](CHANGELOG.md), and the version if the last one is already published |

Then run `make design-check`, rebuild Storybook, and look at the changed component there in every theme. The checks find stale tokens, missing stories and selectors that no longer exist. They cannot tell that a specimen's markup or a recipe's wording is out of date, so compare those with the app yourself.

A change that stays inside ACORN, such as routing, storage or validation logic, needs none of this.

## Checks and compatibility

`make design-check` needs no browser and runs as part of `make web-check`, `make web-pages-check` and `make design-package`. It runs `build.mjs --check`, then `scripts/check-drift.mjs`, which fails when:

- the themes in `assets/app.css`, the catalog, Storybook and the HTML example differ from `themes/themes.json`;
- the catalog sections or Storybook stories differ from `components.json`;
- a file here is neither exported by `scripts/package.mjs` nor listed as private in `check-drift.mjs`; or
- `package.json` declares a smaller version increase than the changes since the last release need, under the policy in [`contract.md`](contract.md).

`npm --prefix crates/acorn-web run test:design-system` runs the browser tests, including a temporary downstream page that is updated by replacing only the package. `make web-test-pages` runs it too.

## Release

1. Set the version in `package.json` and `agent-manifest.json`, and add its entry to [`CHANGELOG.md`](CHANGELOG.md). A version with a suffix such as `-candidate` cannot be published.
2. Merge to `main`. The `build-design-system` job builds and checks the package, and also runs on merge requests. To check it first, run `make design-package` and `make design-package-check DIOXUS_CHECK=1` on committed files.
3. Start the manual `publish-design-system` job. It signs the archive with the acornd release key, uploads the archive, its `.minisig` signature, the OCI layout and `SHA256SUMS` to the GitLab package registry, copies the image to the project's container registry, then downloads and checks everything. It needs the protected `ACORND_SIGNING_KEY` and `ACORND_SIGNING_PASSPHRASE` variables, so `main` must be a protected branch. The image itself is not signed; its only layer is the signed archive. It refuses to replace a published version.
4. Run `node crates/acorn-web/design-system/scripts/check-drift.mjs --baseline <downloaded archive> --record` and commit `released.json`. Later changes are compared with it.
