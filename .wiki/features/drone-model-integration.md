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
- **RAD fields.** `meta.spatialCoverage` uses the RAiD `SpatialCoverage` shape (`id` nonempty, optional `schemaUri` URL, `place[].text`); a plain string becomes the `id`. `meta.subjects` takes `ControlledSubject` (`subject`, `subjectScheme`, `schemeUri`, `valueUri`; both URIs pass `#[validate(url)]`). RAD has no aircraft or coordinate field. The DataCite crosswalk keeps only the first place text and warns when `schemaUri` is set.
- **Templates.** `assets/templates/catalog.json` has three "Remote sensing and drones" templates (`drone-campaign`, `drone-dataset`, `drone-software`). `drone-campaign` uses free-text `spatialCoverage: Example Ridge, Tennessee` and the generic `illustrations/research.svg` image.
- **History.** ABW-37 was narrowed by the owner to the ORNL pin and retired; no plan owns other models on the globe. On 2026-12-21 the owner moved the Browser Workspace geospatial phases (project-aware maps, local CZML and the map resource budget) into this plan as DRN-01 to DRN-03, ahead of the drone work. BWA-03 (responsive matrix) still edits the same map files.

# Boundary and design

- **Catalog reference.** A model is named as `acorn:<catalog id>`, for example `acorn:drone/dji-matrice-350-rtk`. Only IDs in the generated runtime manifest resolve. Anything else is still rejected. The same form is used in CZML (`model.gltf`) and in RAD (`subjects[].valueUri`).
- **Runtime manifest.** The map build copies only the runtime allowlist (initially all `category: drone` assets) from the catalog and writes `Assets/Models/runtime.json` with ID, label, relative path, SHA-256, bytes and whether a `pedestal` node exists. GLBs are fetched only when an entity uses them, through `new URL(path, base)` so `/` and `/acorn/` both work. Recipes, previews and concept sheets are never staged.
- **Display.** Hide `pedestal` with a node transformation (scale 0) instead of shipping second GLB variants. Use an illustrative scale with `minimumPixelSize`, and say on the map that sizes are illustrative, as the ORNL pin already does. Carry the catalog `label` as the entity name. Attribution and license come from the catalog.
- **Campaign site encoding (no schema change).** The aircraft is a `meta.subjects` entry with `subjectScheme: "ACORN model"` and `valueUri: "acorn:drone/..."`. The site is a `meta.spatialCoverage` entry whose `id` is an RFC 5870 `geo:` URI (`geo:<lat>,<lon>`), with `place[].text` as the readable name and no `schemaUri` (so the DataCite crosswalk warning does not fire). A record with a site and no aircraft shows a site point. A record with an aircraft and no site does not invent a location.
- **Map DTO.** Add an optional `sites` array beside `markers`: site ID (record ID plus coverage index), record ID, title, latitude, longitude, place text and optional model ID. Rust and the map ship in one bundle, so the DTO stays version 1 with `sites` optional. Keep the existing ROR rules unchanged.
- **Flight logs.** GPX 1.1 track points (`trkpt` with `time`) convert in the browser to a CZML document with a sampled position, a path and the chosen catalog model. Other log formats are out of scope until an owner names one.
- **Out of scope.** Real-size aircraft, terrain clamping, animated propellers, mission planning, live telemetry, models outside the drone category, and emitting DataCite `geoLocationPoint` from `geo:` coverage (a separate crosswalk change).

# Dependencies and acceptance

DRN-01 to DRN-03 come first and take priority: DRN-01 project maps → DRN-02 local CZML → DRN-03 map budget acceptance. DRN-04 freezes the reference form, runtime allowlist and RAD encoding. Staging (DRN-05) precedes every globe consumer. The CZML path (DRN-06, then DRN-12) and the record path (DRN-08 → DRN-09 → DRN-10 → DRN-11) are independent after DRN-05. DRN-07 template images have no prerequisite. DRN-13 measures the combined result.

This plan is a child of the [Browser Workspace](acorn-browser-workspace/index.md) Epic and does not wait on its other children. Its own phases serialize edits to `map.tsx`, `bridge.ts`, `czml.tsx`, `vite.config.ts` and `geospatial_page.rs`; BWA-03 and BWP-04 hold the same files when active. Template edits serialize with TPL-06 acceptance.

Acceptance: a CZML file that references a catalog drone animates it with no request outside the bundle. A validated drone-campaign record with an aircraft subject and a `geo:` site shows that aircraft at the site, selectable, with the same row in the accessible table and the details drawer. Unknown model IDs, other URIs and oversized input are rejected without changing the prior state. Both work at `/` and `/acorn/`. Staged bytes match catalog hashes. Measured load and interaction time with many sites stays within the budget recorded in the browser README.

# Validation

Run `npm --prefix crates/acorn-web/geospatial test`, the map build, `node crates/acorn-web/scripts/czml-smoke.mjs` and `landmark-smoke.mjs` at both base paths, focused `cargo test -p acorn-web` geospatial tests, focused `acorn-schema` RAD tests, template tests, and inspect rendered captures. Network inspection must show no external request and no GLB fetch before a model is used.

# Execution phases

## DRN-01 — Visualize the loaded project buckets on Cesium

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: verified multi-bucket state and controls; existing index projection and organization/ROR bridge; multi-bucket acceptance is not a gate; exclusive geospatial owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: Make the primary workflow explicit and complete: **Home loads files, Portfolio validates projects, and Geospatial displays every unique ROR referenced by each validated project on the globe**. A validated project contributes all of its distinct resolved ROR organizations and preserves the project-to-organization membership for filtering and selection. Deduplicate repeated ROR values across files and projects, retain every distinct ROR without silently truncating the validated-project set, keep unresolved or locationless RORs visible in the equivalent table with an explanation, and never add RORs from invalid or unvalidated files. Accept the implemented source-aware project maps, selection, accessible fallback and corresponding worksheet/platform matrix; open a bounded repair phase for defects rather than claiming an unchecked pass.
- Focused validation: Load mixed/duplicate files on Home, validate them in Portfolio, then verify Geospatial contains one map point for every distinct resolved ROR referenced by every validated project. Cover projects spanning organizations, one organization used by multiple projects, one project with more than 1,000 referenced organizations, invalid/unvalidated and locationless records excluded from map points but reported correctly, duplicate HTTP/HTTPS/bare ROR forms, filter/selection and table/marker parity, replacement/restoration, no-network default, and bounded rendering that preserves complete membership/results rather than dropping validated project RORs. BWA-05 owns accessible-table equivalence.
- Handoff: Record the implemented project DTO and fallback contract; continue DRN-02. Preserve final test/resource obligations under DRN-03.

## DRN-02 — Load local CZML on the Cesium globe

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-01 project-map contract implemented; retain the specified 2 MiB/1,000-packet bounds; budget measurements come later; exclusive geospatial owner
- Exact write set: `crates/acorn-desktop/acceptance/capability-matrix.md`, `crates/acorn-desktop/acceptance/abw-checklist.md`, `crates/acorn-desktop/README.md`, `crates/acorn-web/README.md`, this plan, and the existing focused tests named under validation; product repairs require a separately bounded write set.
- Primary integration lock: Cesium viewer data-source and local drop lifecycle
- Outcome: Accept the implemented bounded local CZML loading, playback, replacement, rejection and cleanup against the corresponding worksheet and platform matrix. Record actual observations and unsupported rows; open a bounded repair phase for any defect rather than claiming an unchecked pass.
- Focused validation: Geospatial unit tests for static/time-varying CZML, size/packet bounds, malformed JSON, external resource references, and replacement/clear; built Chromium drag/drop and picker smoke at root and `/acorn/` base paths, visible status and route-away/remount cleanup, WebGL failure, marker/table parity, and network inspection proving no request from dropped content. Record viewer memory and interaction response against DRN-03's measured budget; a budget failure becomes a bounded repair phase. BWA-05 owns keyboard and announced-status acceptance.
- Handoff: Preserve the local-file contract, limits, accessible summary, and observed budget in the browser README; remove DRN-02 and make its geospatial row eligible for BWA-03.

## DRN-03 — Accept project-aware map resource and performance budgets

- Status: planned
- Scheduling: Final testing/acceptance stage, after capability and UX implementation.
- Budget: 5 active hours maximum
- Prerequisites: Capability/UX implementation batch complete, including DRN-01 and DRN-02; exclusive geospatial/build acceptance owner
- Exact write set: `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`, `crates/acorn-web/geospatial/tests/home.test.mjs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/README.md`, `.wiki/features/drone-model-integration.md`, `.wiki/features/acorn-browser-workspace/_assets/acorn-browser-geospatial-preview.svg`
- Primary integration lock: Resium/CesiumJS project rendering and measured resource budget
- Outcome: Prove that the project-aware offline map remains complete for **every unique ROR referenced by validated projects**, including project sets larger than 1,000 markers, while meeting measured timing and memory budgets. Use progressive/batched/clustered rendering or another bounded presentation strategy when all simultaneous globe entities would exceed the viewer budget, but do not use the bridge/render limit to discard ROR membership or table results. Complete lazy-index failure/retry and remaining browser selection/fallback acceptance. Native-webview acceptance belongs to DSH-01 and DWN-02/DRP-03/DRP-04.
- Focused validation: Exercise the 500-file workspace, a validated project with more than 1,000 distinct ROR references, absent/corrupt local index, duplicate/unresolved/locationless organizations, full membership counts versus table/map projections, table/marker selection, filtering, WebGL failure, and replacement/restoration across available engines; measure memory and interaction response at each presentation batch/cluster and preserve the no-network and Fast Refresh checks. Any displayed-marker truncation must be visible and navigable, but the underlying validated-project ROR set must remain complete. BWA-05 owns keyboard selection acceptance.
- Handoff: Remove DRN-03 after preserving the project DTO, bridge schema, measured budget, no-network configuration, and accessible fallback in `crates/acorn-web/README.md`; feed BWA-03 and native release acceptance. DRN-02 and DSH-01 implementation do not wait for these measurements.

## DRN-04 — Freeze the runtime model and campaign-site contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assets/models/README.md`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`
- Primary integration lock: model runtime contract
- Outcome: Record the `acorn:<catalog id>` reference form, the drone-only runtime allowlist, `runtime.json` fields, pedestal and scale handling, and the RAD encoding (aircraft subject, `geo:` site, no `schemaUri`) in a "Runtime integration" section of the model README. Add RAD tests proving a record with an `acorn:` subject `valueUri` and a `geo:` spatial coverage validates and round-trips, and that the DataCite crosswalk emits no simplification warning for it.
- Focused validation: `cargo test -p acorn-schema` filtered to the new RAD tests; README links resolve.
- Handoff: Remove this phase and make DRN-05 and DRN-08 ready.

## DRN-05 — Stage catalog drone models and a runtime manifest into the map build

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-04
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

## DRN-07 — Use drone renders as drone template illustrations

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assets/templates/catalog.json`, `crates/acorn-web/assets/templates/illustrations/`, `crates/acorn-web/src/templates.rs`
- Primary integration lock: RADS template catalog
- Outcome: The three drone templates ship a drone illustration taken from the existing renders (or an SVG derived from one) in place of `illustrations/research.svg`, with the same `00.*` image path contract and alt text that names it as an illustrative model.
- Focused validation: `node --test crates/acorn-web/scripts/template-zip.test.mjs`, `cargo test -p acorn-web` template tests, and a look at the Portfolio card for each template.
- Handoff: Remove this phase.

## DRN-08 — Project campaign sites from validated records into the map DTO

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-04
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
- Primary integration lock: map resource budget (extends the DRN-03 budget)
- Outcome: The budget smoke adds runs with many sites sharing a few models, every allowlisted model at once, and a long drone overlay. Initial load, selection, replacement, disposal, GLB bytes fetched and memory are recorded beside the existing 500-project/1,000-marker numbers. Any budget failure becomes a new repair phase.
- Focused validation: `node crates/acorn-web/scripts/map-budget-smoke.mjs` at `/` and `/acorn/`; offline network check.
- Handoff: Record the measured budget and retire the plan when no phase remains.
