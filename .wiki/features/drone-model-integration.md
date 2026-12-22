---
type: Plan
title: "Use the drone models in the browser workspace globe"
description: "Show catalog drone GLBs on the Geospatial globe through CZML flight overlays and drone-campaign records that name an aircraft and a site."
created: "2026-12-20"
updated: "2026-12-21"
difficulty: medium
impact: medium
package: [acorn-web, acorn-schema]
tags: [feature, browser, geospatial, cesiumjs, resium, czml, glb, drones, templates]
status: ready
execution: phased
phase_budget_hours: 5
---

# Goal

Put the managed drone models to work in the normal browser workflow (load files → Portfolio validates → Geospatial). The end state: a validated drone-campaign record that names its aircraft and its site shows that aircraft at the site on the globe, linked back to the record. A CZML overlay can fly any catalog drone along a timed path, and a GPX flight log can be turned into that overlay. Everything stays local: models are bundled, catalog-listed and loaded only when used, and no external resource enters the map.

The owner asked for this plan on 2026-12-20, after choosing record-driven campaign sites as the end goal, reached through CZML references first.

# Current evidence

Inspected at `bb4c61b` (clean tree) on 2026-12-20.

- **Models.** `crates/acorn-web/assets/models/catalog.json` lists 77 GLBs. 34 have `category: drone` (29 aircraft, three ground stations, a delivery droid and a landing pad), with stable IDs such as `drone/dji-matrice-350-rtk`, SHA-256 hashes, bounds and node names. They total 16,882,092 bytes (160,344 to 826,484 each). Every drone asset has a `body` node and 33 have a separate `pedestal` node; the landing pad has none. Units are meters, +Y up, +Z front, origin at bottom center, and sizes are fitted miniatures rather than real aircraft dimensions. The [model README](../../crates/acorn-web/assets/models/README.md) says authoring assets are not staged into browser releases and that future packaging should copy only catalog-listed runtime files with base-path-safe URLs.
- **Globe.** `crates/acorn-web/geospatial/src/map.tsx` renders one model, the ORNL pin (`Assets/Models/ornl-marker.glb`), as a Resium `Entity` with `minimumPixelSize: 64` and `scale: 1000`. `geospatial/vite.config.ts` copies only that GLB into `public/cesium/Assets/Models/`. Organization markers are Cesium points.
- **Map DTO.** `crates/acorn-web/src/geospatial.rs` builds markers only from ROR references in validated RAD (`map_payload`, `markers_with_identifiers`). `geospatial/src/bridge.ts` `validateState` accepts only ROR marker IDs (`^https://ror.org/0[a-z0-9]{8}$`), at most 1,000 markers and 500 projects.
- **CZML overlay.** `geospatial/src/czml.tsx` `parsePackets` accepts one local file (2 MiB, 1,000 packets, CZML 1.0 document first) and rejects any `billboard`, `gltf`, `href`, `image`, `model`, `uri` or `url` key and any string that looks like a URI. Playback and the timeline already work for time-varying overlays. `scripts/czml-smoke.mjs` uses `tests/fixtures/schema/czml/acorn/scene.czml`.
- **RAD fields.** `meta.spatialCoverage` uses the RAiD `SpatialCoverage` shape (`id` nonempty, optional `schemaUri` URL, `place[].text`); a plain string becomes the `id`. `meta.subjects` takes `ControlledSubject` (`subject`, `subjectScheme`, `schemeUri`, `valueUri`; both URIs pass `#[validate(url)]`). RAD has no aircraft or coordinate field. The DataCite crosswalk keeps only the first place text and warns when `schemaUri` is set. DRN-04 froze the runtime and site contract on 2026-12-21 in the model README's "Runtime integration" section. `cargo nextest run -p acorn-schema drone_campaign` passes two tests. In the first, an `acorn:drone/dji-matrice-350-rtk` subject `valueUri` (which `#[validate(url)]` accepts) and a `geo:` site validate and round-trip canonically, and the DataCite Project crosswalk keeps the place with no `meta.spatialCoverage` or `meta.subjects` warning. In the second, the same site with a `schemaUri` reports the simplification. The 135 RAD-module tests pass.
- **Templates.** `assets/templates/catalog.json` has three "Remote sensing and drones" templates (`drone-campaign`, `drone-dataset`, `drone-software`). `drone-campaign` uses free-text `spatialCoverage: Example Ridge, Tennessee`. Since DRN-07 (2026-12-21), the three drone templates ship SVGs cropped from the catalog renders: `drone-survey-multirotor.svg`, `drone-mapping-fixed-wing.svg` and `drone-dock-station.svg` in `illustrations/`, 56–66 KB each, served as `00.svg`. Each has `<title>`/`<desc>` and a template caption that names it as an illustrative model, not a photograph. The acorn-web template test passed. The Portfolio card thumbnail showed each one, with no page errors, after creating the template from the picker in the `/acorn` build. `template-zip.test.mjs` fails for an unrelated, earlier reason: since a889fee4, `assets/scripts/download-project.js` uses top-level `await`, which the test's classic `runInNewContext` cannot evaluate.
- **History.** ABW-37 was narrowed by the owner to the ORNL pin and retired; no plan owns other models on the globe. On 2026-12-21 the owner moved the Browser Workspace geospatial phases (project-aware maps, local CZML and the map resource budget) into this plan as DRN-01 to DRN-03, ahead of the drone work. BWA-03 (responsive matrix) still edits the same map files.
- **Project map acceptance (2026-12-21).** BWP-04 made the pinned ROR index a local manifest and 191 shards. DRN-14 repaired the old 1,000-row truncation with explicit map/table pages while retaining every validated project ROR and the bounded 1,000-marker bridge. `cargo nextest run -p acorn-web geospatial` passed five tests, including a 500-file/1,000-marker restoration case, mixed canonical RORs/shared projects, and one validated project with 1,201 distinct RORs. `npm --prefix crates/acorn-web/geospatial test` passed ten tests; the `/acorn` release build succeeded. `scripts/project-map-smoke.mjs` in Chromium loaded 1,201 RORs in two map/table pages, selected a second-page organization, reopened that page from an identifier deep link, replaced the workspace with shared-project and invalid-file cases, filtered each project, and saw only local shard requests. Clippy, rustfmt, Oxlint and Praxis changed-line checks passed. The broad parity script stopped before the map on an unrelated sidebar count expectation, so it is not full-route evidence. Native webview, screen-reader and final map timing/memory checks retain their owners.
- **CZML and map acceptance (2026-12-21, DRN-02 and DRN-03, Windows 11, Ryzen 9 7945HX).** The rebuilt map passed 12 geospatial unit tests. `scripts/czml-smoke.mjs` passed in Chromium 158 at `/` and `/acorn/`: picker and drop, static and time-varying overlays, playback, 12 rejected replacements that keep the prior overlay, the 1,000-packet bound, Clear/disposal during a pending read, remount, WebGL 2 failure (no overlay control), and project markers unaffected by overlay load and Clear. No external request. A 999-entity overlay loaded in about 420 ms and added about 10 MB of heap, all released by Clear (12–14 ms). The extended `scripts/project-map-smoke.mjs` against the `/acorn` release build passed in Chromium 158 and Firefox 159: index missing/corrupt/retry, 1,201-ROR paging, second-page selection and deep link, duplicate/unresolved/coordinate-free rows, filters, restoration, WebGL fallback, no external request. WebKit was skipped because the Playwright build was not installed. **The budget failed:** Chromium long tasks were 271 ms (first page), 206 ms (next page), 160 ms (selection) and 377 ms (previous page), against the README's 100 ms selection budget, so DRN-15 repairs it. `make web-pages` and `make web-test-pages` passed at `/acorn`. `parity-smoke.mjs` was not run because it needs a root-base build. The README and desktop acceptance documents hold the full numbers.
- **DRN-15 task-budget repair (2026-12-21).** Chromium traces split each long task into the Dioxus render (127–138 ms), style recalculation over the 1,000-row DOM (70–100 ms) and Resium (up to 180 ms of entity updates per selection). Three fixes landed. First, `map.tsx` keeps markers as Cesium entities changed in one suspended batch, adding or removing only changed markers and restyling only the old and new selected points; map-only selection updates fell from 82–115 ms to 47–60 ms. Second, `OrganizationRow` is a props-compared row component that builds organization and project details only on click; it had pretty-printed every marker and cloned whole projects for all 1,000 rows each render. Its catalog and markers are memoized, so the Dioxus share fell to 30–44 ms. Third, a stylesheet rule, `.diagnostic:has(>.inspect-diagnostic)>:nth-last-child(2)`, made Chrome restyle whole pages on attribute changes; it became an `inspectable` class set by the three result lists (`results/mod.rs`, outside the planned write set), and `.map-focus` now stays mounted and toggles `hidden`. CSS bisection in the built page showed one `aria-pressed` change drop from about 95 ms to 12 ms. At that point full-page selection (121 ms, the modal drawer) and 1,000-row creation (194–204 ms) were still over budget. The owner chose chunked rows and a non-modal drawer. `OrganizationRow`s now render 200 per animation frame after a page change (`script::next_frame`); the globe adds new markers 250 per frame; above 600 px `details.js` opens the drawer with `show()` instead of `showModal()`. Final Chromium longest tasks: full-page selection 50 ms, page-two selection 0 ms, next page 54 ms, previous page 69 ms. Steps that load a workspace still exceed 100 ms: first page 142 ms, replacement 130 ms (65 ms in the previous run) and restoration 103 ms. A trace attributes the first page to Cesium's first frame (127 ms) and WASM workspace ingestion in the window-sync message handler (124 ms). Heap was 24.3 MB before load and 45.9, 33.7 and 48.2 MB after the first page, the second page and replacement. 320 `acorn-web` tests, 12 geospatial tests, CZML smoke, the `/acorn` `make web-pages` and `make web-test-pages`, and Chromium and Firefox project-map runs passed on the final build. On 2026-12-21 the owner chose to repair the load tasks rather than exempt them (DRN-16, removed). Timestamp probes showed that rendering took only 6–10 ms. The cost was `ResearchIndex::from`, which ran all 1,201 `meta.ror` values through full PID type detection (45–84 ms), and the marker join built the index a second time (52–87 ms). Now `meta.ror` values are parsed as RORs first, with detection as the fallback; the test `test_index_parses_ror_fields_as_type_detection_would` pins 1,200 ROR forms to the old keys. Bare ORCIDs keep detection, which leaves an ORCID/ISNI-ambiguous value unclassified. `ResearchIndex::organization_markers` reuses the page's catalog memo, `referenced_identifiers` is memoized, a map click reuses the marker memo, and rows render 100 per frame. Final `/acorn` longest Chromium tasks: first page 120 ms, all other steps 0–50 ms. The first-page task is a compositor commit waiting on `GLES2::ReadPixels` (73–82 ms) of the software-rendered WebGL canvas. Hardware-GPU Chromium (`PROJECT_MAP_GPU=1`, ANGLE D3D11) gives first page 53 ms and no other task over 50 ms. On the final build: 322 `acorn-web` tests, 12 geospatial tests, CZML smoke, `make web-pages`/`make web-test-pages` at `/acorn`, Firefox, clippy (changed files) and `make rubric-check` all pass. One intermediate build failed its single-payload check because a concurrent build wrote a second WASM into the shared `target/dx` output.
- **Map budget acceptance (2026-12-21, DRN-03, same build).** **Pass.** The reference mode is hardware-GPU Chromium (`PROJECT_MAP_GPU=1`). Longest tasks: first page 50–53 ms, and none over 50 ms for selection, paging, replacement or restoration. Heap 24.7/46.2/32.0/47.3 MB. The headless software default gives a 115–120 ms first page (canvas readback); replacement and next page are about 50 ms. Firefox 159 passes the full flow. `map-budget-smoke.mjs`: full update 43.8 ms, selections 45.6–61.9 ms, empty update 81.2 ms, restoration 45.3 ms, peak heap 43.1 MB. No external request. In WebKit 2413 (via `PROJECT_MAP_WEBKIT`, since Playwright's revision 2388 is missing), the table flow passes but Cesium throws on the missing `OffscreenCanvas`. Cesium's own error panel, with its get.webgl.org link, then replaces the app fallback, with four page errors. DRN-17 repaired this.
- **Viewer construction fallback (2026-12-21, DRN-17).** Resium builds the Cesium viewer in an async effect, so a constructor error was an unhandled rejection that the React boundary never saw. `MapView` now listens, from a layout effect, for an unhandled rejection raised from the map bundle (or from Cesium or Resium sources in development) while no viewer exists. It marks the rejection handled, removes the globe and sends the boundary's map-unavailable error. `showRenderLoopErrors={false}` keeps Cesium's own panel and its get.webgl.org link from appearing, and render-loop failures still reach `onRenderError`. The rule lives in `geospatial/src/viewer-failure.ts`, a new file outside the planned write set because the Node tests cannot load JSX; `tests/viewer-failure.test.mjs` covers it. `project-map-smoke.mjs` now asserts that the Cesium panel is absent and that the app message appears when the globe does not start. On the rebuilt `/acorn` build, WebKit 27.2 (2413, via `PROJECT_MAP_WEBKIT`) passes the full project-map flow on the fallback with no page error and no external request. Chromium 158 (software and `PROJECT_MAP_GPU=1`) and Firefox 159 still render the globe, with unchanged task times. DRN-03 recorded this WebKit result in the README and capability matrix and was removed. CZML smoke, `make web-pages`/`make web-test-pages` at `/acorn` and 15 geospatial tests pass.

# Boundary and design

- **Catalog reference.** A model is named as `acorn:<catalog id>`, for example `acorn:drone/dji-matrice-350-rtk`. Only IDs in the generated runtime manifest resolve. Anything else is still rejected. The same form is used in CZML (`model.gltf`) and in RAD (`subjects[].valueUri`).
- **Runtime manifest.** The map build copies only the runtime allowlist (initially all `category: drone` assets) from the catalog and writes `Assets/Models/runtime.json` with ID, label, relative path, SHA-256, bytes and whether a `pedestal` node exists. GLBs are fetched only when an entity uses them, through `new URL(path, base)` so `/` and `/acorn/` both work. Recipes, previews and concept sheets are never staged.
- **Display.** Hide `pedestal` with a node transformation (scale 0) instead of shipping second GLB variants. Use an illustrative scale with `minimumPixelSize`, and say on the map that sizes are illustrative, as the ORNL pin already does. Carry the catalog `label` as the entity name. Attribution and license come from the catalog.
- **Campaign site encoding (no schema change).** The aircraft is a `meta.subjects` entry with `subjectScheme: "ACORN model"` and `valueUri: "acorn:drone/..."`. The site is a `meta.spatialCoverage` entry whose `id` is an RFC 5870 `geo:` URI (`geo:<lat>,<lon>`), with `place[].text` as the readable name and no `schemaUri` (so the DataCite crosswalk warning does not fire). A record with a site and no aircraft shows a site point. A record with an aircraft and no site does not invent a location.
- **Map DTO.** Add an optional `sites` array beside `markers`: site ID (record ID plus coverage index), record ID, title, latitude, longitude, place text and optional model ID. Rust and the map ship in one bundle, so the DTO stays version 1 with `sites` optional. Keep the existing ROR rules unchanged.
- **Flight logs.** GPX 1.1 track points (`trkpt` with `time`) convert in the browser to a CZML document with a sampled position, a path and the chosen catalog model. Other log formats are out of scope until an owner names one.
- **Out of scope.** Real-size aircraft, terrain clamping, animated propellers, mission planning, live telemetry, models outside the drone category, and emitting DataCite `geoLocationPoint` from `geo:` coverage (a separate crosswalk change).

# Dependencies and acceptance

Project maps, local CZML, the map task budget (Chromium, Firefox) and the WebKit fallback are accepted (DRN-01 to DRN-03 and the DRN-14 to DRN-17 repairs are complete). The drone work follows. DRN-04 froze the reference form, runtime allowlist and RAD encoding. Staging (DRN-05) precedes every globe consumer. The CZML path (DRN-06, then DRN-12) and the record path (DRN-08 → DRN-09 → DRN-10 → DRN-11) are independent after DRN-05. DRN-13 measures the combined result.

This plan is a child of the [Browser Workspace](acorn-browser-workspace/index.md) Epic and does not wait on its other children. Its own phases serialize edits to `map.tsx`, `bridge.ts`, `czml.tsx`, `vite.config.ts` and `geospatial_page.rs`; BWA-03 holds the same files when active. Template edits serialize with TPL-06 acceptance.

Acceptance: a CZML file that references a catalog drone animates it with no request outside the bundle. A validated drone-campaign record with an aircraft subject and a `geo:` site shows that aircraft at the site, selectable, with the same row in the accessible table and the details drawer. Unknown model IDs, other URIs and oversized input are rejected without changing the prior state. Both work at `/` and `/acorn/`. Staged bytes match catalog hashes. Measured load and interaction time with many sites stays within the budget recorded in the browser README.

# Validation

Run `npm --prefix crates/acorn-web/geospatial test`, the map build, `node crates/acorn-web/scripts/czml-smoke.mjs` and `landmark-smoke.mjs` at both base paths, focused `cargo test -p acorn-web` geospatial tests, focused `acorn-schema` RAD tests, template tests, and inspect rendered captures. Network inspection must show no external request and no GLB fetch before a model is used.

# Execution phases

## DRN-05 — Stage catalog drone models and a runtime manifest into the map build

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (the runtime contract is frozen in the model README)
- Exact write set: `crates/acorn-web/geospatial/vite.config.ts`, `crates/acorn-web/geospatial/src/models.ts`, `crates/acorn-web/geospatial/tests/models.test.mjs`
- Primary integration lock: map model staging
- Outcome: The map build copies the allowlisted GLBs listed in `catalog.json`, verifies each SHA-256, and writes `Assets/Models/runtime.json`. `models.ts` loads the manifest once, resolves `acorn:` IDs to base-relative URLs and reports unknown IDs. Nothing is fetched until a lookup happens.
- Focused validation: Unit tests for manifest generation, hash mismatch failure, unknown and malformed IDs, and base-path resolution; map build; record the added static bytes.
- Handoff: Record staged byte totals for DRN-13; make DRN-06 and DRN-09 eligible.

## DRN-06 — Allow catalog model references in local CZML overlays

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-05
- Exact write set: `crates/acorn-web/geospatial/src/czml.tsx`, `crates/acorn-web/geospatial/tests/czml.test.mjs`, `tests/fixtures/schema/czml/acorn/drone-flight.czml`, `crates/acorn-web/scripts/czml-smoke.mjs`
- Primary integration lock: geospatial CZML overlay
- Outcome: `parsePackets` accepts `model.gltf` only when it is an `acorn:` ID present in the runtime manifest, rewrites it to the staged URL, adds the pedestal node transformation and a minimum pixel size, and keeps rejecting every other resource key and URI string. The fixture flies a drone along a timed path near ORNL.
- Focused validation: Unit tests for accepted, unknown and mixed references; `czml-smoke.mjs` at `/` and `/acorn/` with the drone fixture, playback, Clear and rejected replacement preserving the prior overlay; network inspection shows only the referenced GLB.
- Handoff: Update the CZML paragraph in `crates/acorn-web/README.md` in DRN-11; make DRN-12 eligible.

## DRN-08 — Project campaign sites from validated records into the map DTO

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none (the runtime contract is frozen in the model README)
- Exact write set: `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/tests/mod.rs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: Validated records with a parseable `geo:` spatial coverage produce `sites` entries (ID, record ID, title, latitude, longitude, place text, optional model ID from the first `ACORN model` subject). Invalid coordinates and non-`geo:` coverage are skipped with a reason the table can show. `map_payload` carries `sites`; ROR markers are unchanged.
- Focused validation: Rust tests for valid, out-of-range, malformed and missing coverage, multiple sites per record, records without an aircraft, and payload shape.
- Handoff: Record the `sites` field contract for DRN-09 and DRN-10.

## DRN-09 — Render campaign sites with their aircraft on the globe

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-05, DRN-08
- Exact write set: `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: `validateState` accepts bounded `sites` (count limit, coordinate checks, known model IDs). Each site renders its aircraft model with the pedestal hidden, or a distinct point when it has no aircraft or the model is unknown. Selecting a site notifies the bridge; the legend gains a campaign-site entry and the illustrative-size note.
- Focused validation: Bridge unit tests for valid and invalid `sites`; map build; a capture of a site with a model and one without at both base paths.
- Handoff: Make DRN-10 eligible.

## DRN-10 — Add campaign sites to the Geospatial table, selection and details

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-09
- Exact write set: `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/src/tests/mod.rs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: The Geospatial page lists campaign sites beside organizations, with aircraft label and place, filters and selection kept in sync with the globe, and opens the record in the details drawer. Skipped coverage shows its reason. With WebGL unavailable, the table alone still shows every site.
- Focused validation: Rust tests for selection and filter state; built Chromium check of table/globe selection parity and the WebGL fallback.
- Handoff: Make DRN-11 eligible.

## DRN-11 — Teach the drone-campaign template and documentation the site encoding

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-06, DRN-10
- Exact write set: `crates/acorn-web/assets/templates/drone-campaign/index.json`, `crates/acorn-web/assets/templates/drone-campaign/index.yaml`, `crates/acorn-web/README.md`
- Primary integration lock: RADS template catalog
- Outcome: The drone-campaign template carries a fictional `geo:` site near Oak Ridge and an `ACORN model` subject, so **Try** on the template puts a drone on the globe. The browser README documents the site encoding, the CZML model references and the illustrative scale.
- Focused validation: Template tests; validate the template in Review; load it and confirm the site and aircraft on the globe.
- Handoff: Remove this phase.

## DRN-12 — Convert GPX flight logs into drone CZML overlays

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-06
- Exact write set: `crates/acorn-web/geospatial/src/flightlog.ts`, `crates/acorn-web/geospatial/src/czml.tsx`, `crates/acorn-web/geospatial/tests/flightlog.test.mjs`, `tests/fixtures/schema/czml/acorn/flight.gpx`
- Primary integration lock: geospatial CZML overlay
- Outcome: The overlay picker also accepts a `.gpx` file within the same byte bound. Timed track points become a CZML document with sampled position, path and a chosen catalog drone (a picker limited to the runtime manifest). Tracks without times, more than the packet or sample bound, or unparseable XML are rejected without changing the prior overlay. The converted CZML can be downloaded.
- Focused validation: Unit tests for conversion, missing times, bounds and malformed XML; built check of loading the fixture, playback and download.
- Handoff: Record the supported GPX subset in the browser README.

## DRN-13 — Measure drone sites and overlays against the map budget

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-09, DRN-10, DRN-12
- Exact write set: `crates/acorn-web/scripts/map-budget-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: map resource budget (extends the accepted project-map budget)
- Outcome: The budget smoke adds runs with many sites sharing a few models, every allowlisted model at once, and a long drone overlay. Initial load, selection, replacement, disposal, GLB bytes fetched and memory are recorded beside the existing 500-project/1,000-marker numbers. Any budget failure becomes a new repair phase.
- Focused validation: `node crates/acorn-web/scripts/map-budget-smoke.mjs` at `/` and `/acorn/`; offline network check.
- Handoff: Record the measured budget and retire the plan when no phase remains.
