# ACORN Workspace Design System publication audit

Reviewed 2026-12-12 for WDS-01.

## Evidence scope

Repository evidence was inspected from `HEAD` `3dcc01a0a2c7c18be84e298b7be580b372376994` plus the existing uncommitted PWB-06/PWB-07 work. The audit did not modify PWB files. The component catalog records baseline `44cdd382767cf497da07fd41e148f717987bea28` from 2026-11-23; that baseline is 122 commits behind `HEAD`.

Published evidence was observed at:

- <https://www.jasonwohlgemuth.com/acorn/>
- <https://www.jasonwohlgemuth.com/acorn/settings>
- <https://www.jasonwohlgemuth.com/acorn/about>
- <https://www.jasonwohlgemuth.com/acorn/design/>
- <https://www.jasonwohlgemuth.com/acorn/design/index.json>
- the Buttons story and Docs deep links under `/acorn/design/`

The live application exposed hashed main script `assets/acorn-web-dxhe6eb20a1999ee2d.js`. Neither the application UI nor Storybook index exposed a source revision or immutable release version, so the exact deployed commit is unresolved. Storybook's index format reported `v: 5`.

## Claim verdicts

| Claim | Verdict | Evidence |
| --- | --- | --- |
| The published app and Storybook are reachable under `/acorn/`. | verified | Root, Settings, About, Storybook, a story deep link, and a Docs deep link rendered on 2026-12-12. |
| The current Storybook contains 151 stories. | verified | Published and freshly built `design/index.json` each contain 151 `story` entries. |
| Storybook provides one Docs entry per story title. | verified | Both indexes contain 25 Docs entries for 25 distinct titles; the focused source test passed. |
| Storybook covers five component appearances. | verified | The live toolbar offered dark, light, USWDS, Grid, and Retro; switching the Buttons story to Retro updated `data-theme`. |
| The machine-readable catalog is current. | incorrect | `components.json` records only dark/light/USWDS and baseline `44cdd382`; current catalog/Storybook expose Grid and Retro, and current source includes Planning surfaces. |
| Catalog source locators form a reliable implementation contract. | incorrect | Most recorded line numbers now point at unrelated statements or selectors because the source moved. |
| Static stories prove production Dioxus behavior. | incorrect | `story.js` and `scenario.js` explicitly use synthetic HTML/native controls and exclude Dioxus state, file, network, WASM, map/editor, and host behavior. |
| The published package has an immutable version, checksums, and consumer install path. | unresolved | No public package or release manifest exists yet; WDS-06 owns this work. |
| Storybook has no accessibility defects. | unresolved | The inspected Buttons story reported 0 violations, 11 passes, and 0 inconclusive findings; `preview.js` configures axe as `test: "todo"`, and no global manual assistive-technology result exists. |

## Published application review

The published navigation exposed Home, Portfolio, Review, Format, Discover, Inspect, Compare, Convert, Geospatial, Graph, Software, Install, ACORN Skill, Settings, and About. Direct Settings and About routes loaded beneath the `/acorn` base path. The root page loaded local application assets and exposed the expected local-first file/folder/template entry points.

The current source additionally contains a typed `/planning` route and Planning navigation entry (`crates/acorn-web/src/ui.rs:78`, `:1194`, and `:1246` in the reviewed worktree). The published navigation did not expose Planning. This is expected deployment drift while PWB is uncommitted, but it means the published site cannot be treated as the current production-route inventory.

Current source also conditionally exposes Desktop, Bot, and Export behavior when the native host is available. Those surfaces are not portable web-package behavior.

### Application-private capabilities

The following requirements remain outside the design-system package:

| Capability | Current owner/source | Why it is private |
| --- | --- | --- |
| Routing and query state | `src/ui.rs::Route`, Dioxus router | Owns application URLs, navigation history, and page registration. |
| Workspace/session state | `src/session.rs`, `src/workspace.rs`, Dioxus context signals | Contains files, buckets, selection, validation, provenance, and planning projections. |
| Drawer focus and content | `src/details.rs` plus shell state | Requires route selection, focus return, application records, and Escape handling. |
| Editor | Dioxus components plus CodeMirror/script bridges | Requires text synchronization, diagnostics, save authority, and popout state. |
| Graph and map | `research_graph.rs`, graph scripts, geospatial React/Cesium bridge | Requires domain data, layout/controller state, local assets, and application events. |
| Theme persistence | `assets/effects.js` | Uses local storage, URL override, BroadcastChannel, DOM mutation, and application-specific asset swapping. |
| Oakley chat | browser shell plus Desktop companion | Context review, endpoint policy, consent, send/cancel, and native agent execution are application behavior. |
| Native file/save/repository operations | Desktop commands and browser loader/storage scripts | Carries filesystem, credential, repository, and host authority. |

Recipes may document the presentation and required consumer behavior for these surfaces. They may not claim to ship the private capability.

## Storybook and catalog coverage

The published and fresh local indexes agree on this inventory:

| Story title | Stories |
| --- | ---: |
| Agent / Agent avatar (Oakley) | 7 |
| Agent / Oakley playground | 10 |
| Containers / Cards | 4 |
| Containers / Disclosure | 3 |
| Controls / Buttons | 8 |
| Controls / Choice bars | 8 |
| Controls / Fields | 8 |
| Controls / Links | 4 |
| Controls / Slide controls | 10 |
| Data / Tables | 3 |
| Feedback / Status and alerts | 6 |
| Foundations / Icons | 3 |
| Foundations / Type and color | 8 |
| Navigation / Navigation and tabs | 5 |
| Overlays / Details drawer | 5 |
| Patterns / Details dialog | 5 |
| Patterns / Portfolio explorer | 8 |
| Patterns / Research intake form | 7 |
| Patterns / Validation report | 8 |
| Patterns / Workspace navigator | 6 |
| Workspace / Editor diagnostics | 6 |
| Workspace / Map controls | 7 |
| Workspace / Portfolio tiles and list | 4 |
| Workspace / Results and charts | 4 |
| Workspace / Workspace tree | 4 |

Total: 151 stories, 25 Docs entries, 19 catalog component families, five composed pattern families, and the Oakley playground.

The current source build uses Storybook 10.6.9 with `@storybook/html-vite`, Docs, and accessibility addons. Global controls provide five appearances, paused/animated motion, and 390 px, 768 px, and 1280 px viewports. Catalog component stories expose source locator, selectors, semantics, keyboard contract, inventory states, selected example, and bounded interaction events. Pattern stories expose synthetic local workflows and explicitly disclaim file, network, WASM, and Dioxus state.

The live Buttons check established:

- the story rendered its five named specimens and inventory facts;
- clicking Primary appended a bounded local interaction event;
- the Accessibility panel reported 0 violations, 11 passes, and 0 inconclusive findings for that story;
- the toolbar offered all five appearances and successfully selected Retro; and
- generated Docs rendered the component description, controls, stories, source locator, semantics, and keyboard contract.

The freshly built source suite passed all 151 story play checks, 53 mobile examples, dialog focus trapping/return, disclosure and workspace keyboard behavior, five component appearances, six Oakley preview themes, generated Docs, failed-resource detection, and `/acorn/design` trailing-slash/base-path handling. This is current-source evidence, not proof that the hosted deployment ran the same test revision.

The existing static-catalog suite also passed seven tests: catalog ID/specimen coverage, local production assets/source paths, offline desktop/mobile rendering, animated and reduced-motion Oakley timing, the catalog-to-preview link, all offline Oakley preview states/actions/themes/launcher behavior, and catalog appearance propagation.

## Drift and gap register

| ID | Finding | Classification | Required owner |
| --- | --- | --- | --- |
| WDS-A01 | `components.json` lists three themes while the catalog and Storybook expose five. | stale metadata | WDS-02/WDS-03 |
| WDS-A02 | `design-system/README.md` still says the static catalog switches among Dark, Light, and USWDS, while `index.html` includes Grid and Retro. | stale documentation | WDS-03/WDS-04 |
| WDS-A03 | The catalog baseline is 122 commits behind the reviewed `HEAD`. | stale baseline | WDS-03 |
| WDS-A04 | Most `components.json` line-number locators point at unrelated current source. CSS selectors are more durable but are not a complete source contract. | broken locator | WDS-04 |
| WDS-A05 | Planning route, Overview, Phase Tracker, Planning-specific styling, and `.wiki` navigation are absent from the published app and design catalog. | missing current surface | PWB, then WDS-04 |
| WDS-A06 | Static component records omit required responsive constraints, assets, token dependencies, portability limits, and complete behavior ownership. | incomplete contract | WDS-02/WDS-04 |
| WDS-A07 | Storybook axe is advisory (`test: "todo"`); one clean story cannot establish catalog-wide or screen-reader accessibility. | evidence limit | WDS-04/WDS-08 |
| WDS-A08 | No package-specific asset allowlist, license manifest, or asset-to-license mapping exists. `assets/NOTICE.md` and local vendor licenses are useful source evidence but broader than a distributable package. | publication blocker | WDS-03/WDS-06 |
| WDS-A09 | No public tokens/theme/component/agent schemas exist. | missing contract | WDS-02 |
| WDS-A10 | No clean-room HTML or Dioxus proof consumer exists. | missing consumer proof | WDS-05 |
| WDS-A11 | No deterministic public package, immutable version metadata, checksum set, changelog, or install path exists. | publication blocker | WDS-06 |
| WDS-A12 | No automated drift gate reconciles production CSS, themes, catalog, stories, assets, and package exports. | drift risk | WDS-07 |
| WDS-A13 | The hosted app exposes hashed assets but no source revision/build identity in its public UI; the Storybook index also lacks a deploy revision. | evidence gap | WDS-06/WDS-08 |

Publication audit findings are bounded follow-up work. They do not expand WDS-01 into implementation repairs.

## Asset and provenance boundary

`crates/acorn-web/assets/NOTICE.md` records ACORN artwork, theme icons/banners, USWDS 3.14.0 assets, technology marks, installer marks, Lucide paths, Driver.js, the AI-use badge, and agent marks. Local vendor license files exist for USWDS, Simple Icons, Prism, Lucide, KaTeX, Driver.js, and Devicon. Canonical banner artwork lives under `docs/src/_assets/`; generated web copies are not authoring sources.

The initial package must select a strict subset of those assets. WDS-03 must copy the applicable notice/license material into package-owned metadata and reject any selected asset without a local path, source, license, and checksum. Application model libraries, repository/session data, generated production build directories, and private source paths remain excluded.

## Frozen decisions

- Publish presentation, recipes, assets, and semantics—not ACORN runtime behavior.
- Version the design system independently from the application.
- Require a canonical static directory and deterministic archive; defer npm versus OCI channel selection to WDS-06.
- Prove plain HTML and small Dioxus consumers under `design-system/examples/`.
- Do not publish a Dioxus component crate in this plan.
- Treat Storybook as a browsable conformance reference, not a runtime dependency or proof of Dioxus/native behavior.
- Preserve accessibility semantics and consumer-owned behavior as versioned compatibility surface.

These decisions are normative in [`contract.md`](contract.md) and machine-readable in [`consumers.json`](consumers.json).
