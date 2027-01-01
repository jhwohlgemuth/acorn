# ACORN component Storybook

This is an actual Storybook HTML/Vite installation with a group for every catalog component family, the composed workflow examples, and the complete interactive Oakley playground. It reads specimens from `../index.html`, metadata from `../components.json`, and the production app/map styles. The original offline catalog remains available.

From the repository root:

```sh
npm --prefix crates/acorn-web/design-system/storybook ci
make storybook
```

Open http://localhost:6006. This package has its own npm manifest and lockfile; it does not modify Cargo dependencies or the application's npm dependency graph. Use a Node version supported by the pinned Storybook and Vite releases (validated with Node 26.12.1).

## Inspect components

- Browse foundations, controls, feedback, containers, navigation, workspace, patterns, and Oakley. Each family has an **All States** story plus individual examples. Component Docs pages link to the patterns that compose them, and pattern Docs pages link back to their components.
- Use **Appearance** for Dark, Light, USWDS, and Grid, and the viewport toolbar for 390px, 768px, and 1280px layouts. **Motion** pauses animations by default for inspection; choose Animated to inspect motion.
- **Controls → Toggle groups** covers every selection control: segmented choice bars (including OFF/ON toggles), three-option and two-state equal-width groups, icon options, sort key and direction, filter chips, multi-select icon groups and Grid accent swatches. Equal-width groups place their sliding highlight from `--choice-index` and `--choice-count`. Choice bars run the production `assets/scripts/scroll-choice*.js` layout, so they switch to mobile chevron mode (three options per page with previous and next arrows) below 700px or whenever the options are wider than their container. The **Chevron Overflow** story shows that mode at any width; **Mobile Chevron** and the 390px viewport show the touch layout.
- **Workspace → Editor diagnostics** shows the production code editor control bars. **Controls** and **New Tab Controls** are the in-page and new-tab toolbars at desktop width. **Mobile Controls** and **Mobile New Tab Controls** open at 390px, where the editing, font size (decrease, increase, reset) and window buttons share one scrolling row with an overflow fade, issue navigation and fix navigation take their own rows with the current message in the color of its mark, and in a new tab Run and Save sit at the right of the first row.
- **Controls → Search fields** shows the shared search, filter and find input: Aa (match case), .* (regular expression) and ab (whole word) toggles inside the field, compact and invalid-regex states, and the code editor Find field with its one/all replace slide.
- Use **Controls** to select an example, disable its native controls, or replace the first editable text field/plain button label. Buttons and fields include dedicated disabled and long-content stories, and **Controls → Fields → Number Stepper** shows the touch stepper at 390px.
- Inspect each story's source locator, CSS selectors, semantic role, keyboard contract, inventory states, and bounded event log. Link clicks are recorded locally instead of navigating away.
- Open **Interactions** to inspect/replay render, disabled-state, button activation, field editing, and disclosure checks where applicable. **Accessibility** displays axe findings, passes, and checks needing manual review. The **Docs** pages describe each family and expose its controls.

These are synthetic HTML specimens with production CSS, not mounted Dioxus components. Native inputs, buttons, links and disclosures are interactive. Drawer lifecycle, editor behavior, navigation routing, agent tools and the map engine still require the application's `scripts/parity-smoke.mjs`. Accessibility findings are reported for review (`a11y.test: "todo"`); this does not claim that every specimen passes WCAG or screen-reader acceptance.

## Composed workflow examples

The **Patterns** group adds examples with controls, documentation and replayable interaction tests:

| Group | Examples and behavior |
| --- | --- |
| Research intake form | Complete, required-empty, invalid URL, optional-empty, Unicode/long text, disabled and read-only drafts. Native constraint validation, inline errors, focus on the first invalid field, keyboard submission and reset. |
| Portfolio explorer | Mixed/active statuses, selected activity, tiles/list, 30 records, empty workspace, no matches and long titles. Search and status filtering, live counts, layout switching and keyboard selection. |
| Workspace navigator | Nested/collapsed folders, selected file, 24 files, empty workspace and long paths. Native keyboard disclosure, file selection and adjacent source preview. |
| Validation report | Mixed/filtered findings, all passed, not run, 30 findings, collapsed diagnostics, long messages and no findings at a severity. Filterable results, expandable correction advice and bars with a text equivalent. |
| Details dialog | Closed/open, long title/content and unavailable details. Native modal behavior, accessible naming, scrollable content, Escape dismissal and focus restoration; Docs uses nonmodal previews. |

These examples use synthetic data and local transitions; they do not invoke ACORN validation, load files or call a backend. Storybook tests check the demonstrations, while application smoke tests cover the real workspace and domain operations. Use the Appearance toolbar and viewport presets to compare themes and responsive layouts. The browser suite checks every pattern example and every catalog overview at 390px.

## Oakley playground

Open **Agent → Oakley playground → Interactive Preview** for the original preview site embedded directly in Storybook. The static build copies that source folder, so there is no second implementation to maintain. Its four states, nine one-shot actions, anatomy, size comparisons, ink selection, status-colored antenna, six themes (including System and Retro), Smooth/Pixel switch, validation simulations, news bubble/badge and working chat launcher remain available. Nine additional stories start at Thinking, Speaking, Has News, Light, Neutral Ink, Pixel, Retro Pixel, Status Antenna and USWDS. The catalog link returns to the Oakley component stories.

Use Storybook Controls to set the initial theme, style, state, ink and antenna colors, or use the controls inside the playground. Each story starts with explicit settings so persisted preferences do not make examples inconsistent. Storybook's Appearance/Motion toolbar applies to catalog and pattern stories; the playground retains its native reduced-motion support. The original `make oakley-preview` remains unchanged, and its existing browser regression suite still runs through `npm --prefix crates/acorn-web run test:design-system`.

## Validate and build

```sh
npm --prefix crates/acorn-web/design-system/storybook run build
npm --prefix crates/acorn-web/design-system/storybook test
```

The test command uses the existing parent `acorn-web` Playwright installation and its Chromium browser. If needed, install the parent's dependencies with `npm --prefix crates/acorn-web ci` and Chromium with `crates/acorn-web/node_modules/.bin/playwright install chromium`. The test creates an ephemeral loopback server, closes it and Chromium on completion, visits every built story, waits for its interaction assertions, checks native disclosure keyboard behavior, tests four themes and controls, inspects every family at mobile width, opens the Storybook manager and Docs page, and exercises the embedded Oakley themes, styles, ink, antenna, validation simulations, chat open/close and reset. Build again after changing stories or production styles; tests consume the built output.

Set `ACORN_STORYBOOK_SCREENSHOT` to a local PNG path to capture the manager. `storybook-static/` contains the standalone static build and is ignored by Git.

## GitHub mirror publication

`make web-pages` builds the browser first, then installs the locked Storybook dependencies and builds Storybook into the same Pages artifact at `design/`. The GitHub mirror publishes Storybook only at `/acorn/design/`; its workflow rejects any Pages base path other than `/acorn` before building or uploading the site. The complete Oakley preview is included at `/acorn/design/oakley/index.html` and embedded in its Storybook story. Story and Docs links stay beneath `/acorn/design/`.

To rebuild and check only the design portion of a Pages artifact:

```sh
make storybook-build
make storybook-test WEB_BASE_PATH=/acorn
```

`WEB_PUBLIC` selects the artifact directory. `make web-test-pages` includes the Storybook test before deployment. It mounts only the design directory at the configured prefix and checks every story, Docs, Oakley, failed asset responses, and the trailing-slash redirect. For a standalone build, the npm test command still serves `storybook-static/` at the root; `ACORN_STORYBOOK_ROOT` and `ACORN_STORYBOOK_BASE` override its artifact directory and URL prefix.

## Add or change a story

Keep specimen markup in the existing catalog and metadata in `components.json`. Add a named CSF export to the corresponding `stories/*.stories.js`, with `args.specimen` set to the catalog item's ID. The shared renderer applies controls and namespaces IDs/ARIA/SVG references so multiple Docs examples do not collide. Add a new family file with a literal title and `...metadata("component-id")`; export `AllStates` and its individual specimens. The coverage test checks every catalog family and specimen against the built index.

For a composed workflow, use a literal `Patterns/...` title and spread `scenario(...)` from `scenario.js` into its default export. Provide the description, source references, controls, a DOM renderer and an interaction check. Keep fixture data local, exercise meaningful recovery and keyboard paths, and restore the configured example after checks. Use unique IDs for labels and descriptions so multiple Docs examples can render together.
