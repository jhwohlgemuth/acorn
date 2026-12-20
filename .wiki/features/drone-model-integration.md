---
type: Plan
title: "Use the drone models in the browser workspace globe"
description: "Show catalog drone GLBs on the Geospatial globe through CZML flight overlays and drone-campaign records that name an aircraft and a site."
created: "2026-12-20"
updated: "2026-12-20"
difficulty: medium
impact: medium
package: [acorn-web, acorn-schema]
tags: [feature, browser, geospatial, cesiumjs, resium, czml, glb, drones, templates]
status: planned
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
- **History.** ABW-37 was narrowed by the owner to the ORNL pin and retired; no plan owns other models on the globe. ABW-18 (map resource budget) and ABW-08 (responsive matrix) are deferred acceptance phases that edit the same map files.

# Boundary and design

- **Catalog reference.** A model is named as `acorn:<catalog id>`, for example `acorn:drone/dji-matrice-350-rtk`. Only IDs in the generated runtime manifest resolve. Anything else is still rejected. The same form is used in CZML (`model.gltf`) and in RAD (`subjects[].valueUri`).
- **Runtime manifest.** The map build copies only the runtime allowlist (initially all `category: drone` assets) from the catalog and writes `Assets/Models/runtime.json` with ID, label, relative path, SHA-256, bytes and whether a `pedestal` node exists. GLBs are fetched only when an entity uses them, through `new URL(path, base)` so `/` and `/acorn/` both work. Recipes, previews and concept sheets are never staged.
- **Display.** Hide `pedestal` with a node transformation (scale 0) instead of shipping second GLB variants. Use an illustrative scale with `minimumPixelSize`, and say on the map that sizes are illustrative, as the ORNL pin already does. Carry the catalog `label` as the entity name. Attribution and license come from the catalog.
- **Campaign site encoding (no schema change).** The aircraft is a `meta.subjects` entry with `subjectScheme: "ACORN model"` and `valueUri: "acorn:drone/..."`. The site is a `meta.spatialCoverage` entry whose `id` is an RFC 5870 `geo:` URI (`geo:<lat>,<lon>`), with `place[].text` as the readable name and no `schemaUri` (so the DataCite crosswalk warning does not fire). A record with a site and no aircraft shows a site point. A record with an aircraft and no site does not invent a location.
- **Map DTO.** Add an optional `sites` array beside `markers`: site ID (record ID plus coverage index), record ID, title, latitude, longitude, place text and optional model ID. Rust and the map ship in one bundle, so the DTO stays version 1 with `sites` optional. Keep the existing ROR rules unchanged.
- **Flight logs.** GPX 1.1 track points (`trkpt` with `time`) convert in the browser to a CZML document with a sampled position, a path and the chosen catalog model. Other log formats are out of scope until an owner names one.
- **Out of scope.** Real-size aircraft, terrain clamping, animated propellers, mission planning, live telemetry, models outside the drone category, and emitting DataCite `geoLocationPoint` from `geo:` coverage (a separate crosswalk change).

# Dependencies and acceptance

DRN-01 freezes the reference form, runtime allowlist and RAD encoding. Staging (DRN-02) precedes every globe consumer. The CZML path (DRN-03, then DRN-09) and the record path (DRN-05 → DRN-06 → DRN-07 → DRN-08) are independent after DRN-02. DRN-04 template images have no prerequisite. DRN-10 measures the combined result.

This plan does not wait on ABW. It serializes edits to `map.tsx`, `bridge.ts`, `czml.tsx`, `vite.config.ts` and `geospatial_page.rs` with ABW-18, ABW-08 and BWP-04, which hold the same files when active. Template edits serialize with TPL-06 acceptance.

Acceptance: a CZML file that references a catalog drone animates it with no request outside the bundle. A validated drone-campaign record with an aircraft subject and a `geo:` site shows that aircraft at the site, selectable, with the same row in the accessible table and the details drawer. Unknown model IDs, other URIs and oversized input are rejected without changing the prior state. Both work at `/` and `/acorn/`. Staged bytes match catalog hashes. Measured load and interaction time with many sites stays within the budget recorded in the browser README.

# Validation

Run `npm --prefix crates/acorn-web/geospatial test`, the map build, `node crates/acorn-web/scripts/czml-smoke.mjs` and `landmark-smoke.mjs` at both base paths, focused `cargo test -p acorn-web` geospatial tests, focused `acorn-schema` RAD tests, template tests, and inspect rendered captures. Network inspection must show no external request and no GLB fetch before a model is used.

# Execution phases

## DRN-01 — Freeze the runtime model and campaign-site contract

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assets/models/README.md`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`
- Primary integration lock: model runtime contract
- Outcome: Record the `acorn:<catalog id>` reference form, the drone-only runtime allowlist, `runtime.json` fields, pedestal and scale handling, and the RAD encoding (aircraft subject, `geo:` site, no `schemaUri`) in a "Runtime integration" section of the model README. Add RAD tests proving a record with an `acorn:` subject `valueUri` and a `geo:` spatial coverage validates and round-trips, and that the DataCite crosswalk emits no simplification warning for it.
- Focused validation: `cargo test -p acorn-schema` filtered to the new RAD tests; README links resolve.
- Handoff: Remove this phase and make DRN-02 and DRN-05 ready.

## DRN-02 — Stage catalog drone models and a runtime manifest into the map build

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-01
- Exact write set: `crates/acorn-web/geospatial/vite.config.ts`, `crates/acorn-web/geospatial/src/models.ts`, `crates/acorn-web/geospatial/tests/models.test.mjs`
- Primary integration lock: map model staging
- Outcome: The map build copies the allowlisted GLBs listed in `catalog.json`, verifies each SHA-256, and writes `Assets/Models/runtime.json`. `models.ts` loads the manifest once, resolves `acorn:` IDs to base-relative URLs and reports unknown IDs. Nothing is fetched until a lookup happens.
- Focused validation: Unit tests for manifest generation, hash mismatch failure, unknown and malformed IDs, and base-path resolution; map build; record the added static bytes.
- Handoff: Record staged byte totals for DRN-10; make DRN-03 and DRN-06 eligible.

## DRN-03 — Allow catalog model references in local CZML overlays

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-02
- Exact write set: `crates/acorn-web/geospatial/src/czml.tsx`, `crates/acorn-web/geospatial/tests/czml.test.mjs`, `tests/fixtures/schema/czml/acorn/drone-flight.czml`, `crates/acorn-web/scripts/czml-smoke.mjs`
- Primary integration lock: geospatial CZML overlay
- Outcome: `parsePackets` accepts `model.gltf` only when it is an `acorn:` ID present in the runtime manifest, rewrites it to the staged URL, adds the pedestal node transformation and a minimum pixel size, and keeps rejecting every other resource key and URI string. The fixture flies a drone along a timed path near ORNL.
- Focused validation: Unit tests for accepted, unknown and mixed references; `czml-smoke.mjs` at `/` and `/acorn/` with the drone fixture, playback, Clear and rejected replacement preserving the prior overlay; network inspection shows only the referenced GLB.
- Handoff: Update the CZML paragraph in `crates/acorn-web/README.md` in DRN-08; make DRN-09 eligible.

## DRN-04 — Use drone renders as drone template illustrations

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-web/assets/templates/catalog.json`, `crates/acorn-web/assets/templates/illustrations/`, `crates/acorn-web/src/templates.rs`
- Primary integration lock: RADS template catalog
- Outcome: The three drone templates ship a drone illustration taken from the existing renders (or an SVG derived from one) in place of `illustrations/research.svg`, with the same `00.*` image path contract and alt text that names it as an illustrative model.
- Focused validation: `node --test crates/acorn-web/scripts/template-zip.test.mjs`, `cargo test -p acorn-web` template tests, and a look at the Portfolio card for each template.
- Handoff: Remove this phase.

## DRN-05 — Project campaign sites from validated records into the map DTO

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-01
- Exact write set: `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/tests/mod.rs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: Validated records with a parseable `geo:` spatial coverage produce `sites` entries (ID, record ID, title, latitude, longitude, place text, optional model ID from the first `ACORN model` subject). Invalid coordinates and non-`geo:` coverage are skipped with a reason the table can show. `map_payload` carries `sites`; ROR markers are unchanged.
- Focused validation: Rust tests for valid, out-of-range, malformed and missing coverage, multiple sites per record, records without an aircraft, and payload shape.
- Handoff: Record the `sites` field contract for DRN-06 and DRN-07.

## DRN-06 — Render campaign sites with their aircraft on the globe

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-02, DRN-05
- Exact write set: `crates/acorn-web/geospatial/src/bridge.ts`, `crates/acorn-web/geospatial/src/map.tsx`, `crates/acorn-web/geospatial/src/map.css`, `crates/acorn-web/geospatial/tests/bridge.test.mjs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: `validateState` accepts bounded `sites` (count limit, coordinate checks, known model IDs). Each site renders its aircraft model with the pedestal hidden, or a distinct point when it has no aircraft or the model is unknown. Selecting a site notifies the bridge; the legend gains a campaign-site entry and the illustrative-size note.
- Focused validation: Bridge unit tests for valid and invalid `sites`; map build; a capture of a site with a model and one without at both base paths.
- Handoff: Make DRN-07 eligible.

## DRN-07 — Add campaign sites to the Geospatial table, selection and details

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-06
- Exact write set: `crates/acorn-web/src/geospatial_page.rs`, `crates/acorn-web/src/tests/mod.rs`
- Primary integration lock: project-aware geospatial DTO and Cesium selection state
- Outcome: The Geospatial page lists campaign sites beside organizations, with aircraft label and place, filters and selection kept in sync with the globe, and opens the record in the details drawer. Skipped coverage shows its reason. With WebGL unavailable, the table alone still shows every site.
- Focused validation: Rust tests for selection and filter state; built Chromium check of table/globe selection parity and the WebGL fallback.
- Handoff: Make DRN-08 eligible.

## DRN-08 — Teach the drone-campaign template and documentation the site encoding

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-03, DRN-07
- Exact write set: `crates/acorn-web/assets/templates/drone-campaign/index.json`, `crates/acorn-web/assets/templates/drone-campaign/index.yaml`, `crates/acorn-web/README.md`
- Primary integration lock: RADS template catalog
- Outcome: The drone-campaign template carries a fictional `geo:` site near Oak Ridge and an `ACORN model` subject, so **Try** on the template puts a drone on the globe. The browser README documents the site encoding, the CZML model references and the illustrative scale.
- Focused validation: Template tests; validate the template in Review; load it and confirm the site and aircraft on the globe.
- Handoff: Remove this phase.

## DRN-09 — Convert GPX flight logs into drone CZML overlays

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-03
- Exact write set: `crates/acorn-web/geospatial/src/flightlog.ts`, `crates/acorn-web/geospatial/src/czml.tsx`, `crates/acorn-web/geospatial/tests/flightlog.test.mjs`, `tests/fixtures/schema/czml/acorn/flight.gpx`
- Primary integration lock: geospatial CZML overlay
- Outcome: The overlay picker also accepts a `.gpx` file within the same byte bound. Timed track points become a CZML document with sampled position, path and a chosen catalog drone (a picker limited to the runtime manifest). Tracks without times, more than the packet or sample bound, or unparseable XML are rejected without changing the prior overlay. The converted CZML can be downloaded.
- Focused validation: Unit tests for conversion, missing times, bounds and malformed XML; built check of loading the fixture, playback and download.
- Handoff: Record the supported GPX subset in the browser README.

## DRN-10 — Measure drone sites and overlays against the map budget

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: DRN-06, DRN-07, DRN-09
- Exact write set: `crates/acorn-web/scripts/map-budget-smoke.mjs`, `crates/acorn-web/README.md`
- Primary integration lock: map resource budget (serialize with ABW-18)
- Outcome: The budget smoke adds runs with many sites sharing a few models, every allowlisted model at once, and a long drone overlay. Initial load, selection, replacement, disposal, GLB bytes fetched and memory are recorded beside the existing 500-project/1,000-marker numbers. Any budget failure becomes a new repair phase.
- Focused validation: `node crates/acorn-web/scripts/map-budget-smoke.mjs` at `/` and `/acorn/`; offline network check.
- Handoff: Record the measured budget and retire the plan when no phase remains.
