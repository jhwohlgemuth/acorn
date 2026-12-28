---
type: Plan
title: "Simplify the RADS schema fields"
description: "Let authors write each RADS metadata field as plain text or as an object, and replace the overlapping fields outright, with no support for old names."
created: "2026-12-27"
updated: "2026-12-27"
difficulty: high
impact: high
package: [acorn-schema, acorn-lib, acorn-analysis, acorn-cli, acorn-export, acorn-host, acorn-service, acorn-wasm, acorn-web]
tags: [schema, rads, research-activity, crosswalk, validation]
status: ready
execution: phased
phase_budget_hours: 5
---

# Outcome

Authors can write RADS `meta` in short plain text by default and add detail only where they want it. Overlapping fields become one field each, and RAiD and DataCite exports carry the added detail. Old names stop working when their replacement lands, and no code remains for them.

# Current evidence

Checked 2026-12-27 against `main` at `b875e0b1`, which equals GitLab `origin/main` and is 43 commits past the `d341831` the proposal was written against. The parsing results come from running `acorn check` on small records with a debug build from the same day.

| Finding | Result | Evidence |
| --- | --- | --- |
| Documented detailed `contributors` and `organizations` examples are rejected | Confirmed | Both fail with `data did not match any variant of untagged enum OneOrMany`. `affiliations` and `roles` have builder defaults but no serde default in `standard/rads/common.rs`. |
| A spatial entry with only `id` is rejected | Confirmed | Same error; `SpatialCoverage::place` in `pid/raid/mod.rs` is required. |
| A misspelled key gives a generic error | Confirmed | `rightsIdentifer` reports only `meta.rights` and the untagged-enum message. |
| `related` works as input, but both names together fail | Confirmed | `duplicate field relatedResources`. Serde aliases can't merge two fields. |
| A term in both `keywords` and `subjects` is exported to RAiD twice | Confirmed | `export_subjects` in `crosswalk/rads/mod.rs` chains both lists without removing duplicates. |
| Plain keywords become incomplete RAiD subjects | Confirmed | `export_subjects` writes the word itself as `id` and no `schemaUri`, without a warning. [RAiD](https://metadata.raid.org/en/latest/extended/subjects.html) (updated 2026-09-03, opened 2026-12-27) requires both for every subject and takes `id` from the chosen scheme. It lists ANZSRC 2020 Fields of Research (FoR) and Socio-Economic Objectives (SEO), and registration agencies can nominate others. The older v1.6 page listed Library of Congress Subject Headings, which the current page no longer does. |
| `rights` and `access` share a type, and an embargo date can't be recorded | Confirmed | Both use `StructuredRights`; `export_access` always writes `embargo_expiry: None`. An embargo without a date passes `acorn check`. |
| Default RAiD export fails for any record with `meta.raid` | Confirmed | `export_identifier` returns `MissingRequiredField("options.identifier")` unless the caller supplies registry data or allows inference. |
| Unknown hardware and misspelled hardware properties are silent | Confirmed | `GPUU` becomes `Resource::Other`; `{"GPU": {"cuont": 4}}` drops the key. Neither is reported. |
| A bare RAiD reads as a DOI | Confirmed | `10.83962/fb5be317` passes as both `raid` and `doi`. RAiDs are DOIs, so the text alone can't tell them apart. |
| License IDs are not checked against SPDX | Confirmed; the check was removed | `4161dfcf` (2026-03-26) looked names up in the local `licenses` table. `fc3c6631` (2026-08-31) dropped that when validation became portable. `is_license` now accepts any non-empty text, so `NOPE-1` passes. The table and its download remain. |
| Nothing in the repository sets `meta.additionalType` | Confirmed here only | Exports drop it with a warning, and browser search matches it because it searches all of `meta`. Records outside this repository were not checked. |

Related facts that shape the work:

- RADS has almost no consumers outside this repository (owner, 2026-12-27), so the schema can change without a transition period.
- `crates/acorn-lib/src/io/adapter/migrate.rs` warns about four older names (`href`, `url`, `profile` and `outcomes`) and can rewrite files for `acorn download`. This plan doesn't add to it or depend on it.
- The browser reads record fields by name. The dashboard's Coverage, Identifiers and Top topics tiles, the map, the research index and media captions all depend on names this plan changes.

# Decisions

## Field changes

| Today | New | Rule |
| --- | --- | --- |
| `spatialCoverage` | `spatial` | Rename. |
| `relatedResources` | `related` | Rename; `related` becomes the written name. |
| `keywords` and `subjects` | `keywords` | One list. A repeated term appears once. |
| `rights` and `access` | `rights` | One list, with `embargoExpiry` added. |
| `resources` and `infrastructure` | `infrastructure` | `requires` holds the old `resources`; `environments` holds the old `infrastructure`. |
| `raid` | `raid` | Text, or an object that uses RAiD's own names. One value; other RAiDs go in `related`. |
| `doi`, `handle`, `swhid` and other identifier fields | `pid` | Only the activity's own identifiers. |
| `additionalType` | `organizations[].type` | Defaults to `organization`, and describes one organization instead of the whole activity (owner, 2026-12-27). |

## Shared rules

- Every changed field accepts text or an object, and a list may mix the two. A list field also accepts one value without brackets.
- An entry that holds only its text is written back as text.
- **Clean break (owner, 2026-12-27):** an old name is an unknown field. Don't add aliases, a conversion step, deprecation warnings, a migration command or readers that accept both names.
- The phase that replaces a field deletes the old one and updates every reader, example, template and fixture in the repository with it. Afterwards, a search of `crates/`, `docs/src/` and `tests/` finds the old RADS name nowhere.
- Old and new fields may exist side by side only inside one merge request, never on `main`.

## Keywords

- Text behaves as it does today: `"AI"` becomes `"artificial-intelligence"`, `"machne learning"` becomes `"machine-learning"`, and unknown terms stay as written.
- An object with no scheme or URI, or with `subjectScheme: "ACORN"`, has only `subject` matched. Its other fields don't change.
- An object with another scheme, such as `ANZSRC`, or a non-ACORN `valueUri` is left alone.
- Matching for `partners`, `technology` and funder names doesn't change.

## Keywords in RAiD exports

RAiD has no field for keywords outside a subject, so the export turns every keyword into a subject (owner, 2026-12-27).

| Keyword | `subject.id` and `subject.schemaUri` | Warning |
| --- | --- | --- |
| Text, or an object with no scheme or the `ACORN` scheme, that the mapping covers | The mapped ANZSRC subject and its scheme | No |
| Object with a `valueUri` in a scheme RAiD lists | Its own `valueUri` and that scheme, filled in from the URI when `schemeUri` is missing | No |
| Object with a `valueUri` in any other scheme | Its own `valueUri` and `schemeUri` | Yes |
| Anything else | The keyword as written, and `schemeUri` when given | Yes |

- `subject.keyword.text` always holds the keyword as written.
- The mapping is looked up by exact vocabulary term or alias, so `AI` uses the entry for `artificial-intelligence`. An export never uses fuzzy matching.
- No keyword is dropped, and no URI is made up. A warning names the entry, such as `meta.keywords[0]`, because a RAiD service may reject that subject. `--strict` fails on it as it does on others.
- Keywords that share a subject become one subject with several keyword texts, as in RAiD's own example. A term given as both text and an object is exported once, from the object.
- Import reverses this: a keyword comes back as plain text when its subject is the one the mapping gives or when `id` equals the text. Any other comes back as an object.

## Keyword mapping

This mapping covers 45 of the 54 terms in `keywords.csv`. Codes and labels come from the published ANZSRC 2020 data, read 2026-12-27. The owner approved the matches, and the terms left out, on 2026-12-27. A match is either the same topic or a broader one that contains it. FoR subjects start with `https://linked.data.gov.au/def/anzsrc-for/2020/` and use the scheme `https://vocabs.ardc.edu.au/viewById/316`. SEO subjects start with `https://linked.data.gov.au/def/anzsrc-seo/2020/` and use `https://vocabs.ardc.edu.au/viewById/317`.

| Keyword | Subject | Label |
| --- | --- | --- |
| `alternative-fuels` | SEO 17 | Energy |
| `artificial-intelligence` | FoR 4602 | Artificial intelligence |
| `automation` | FoR 400702 | Automation engineering |
| `biology` | FoR 31 | Biological sciences |
| `blockchain` | FoR 4606 | Distributed computing and systems software |
| `building-technology` | FoR 330206 | Building science, technologies and systems |
| `chemistry` | FoR 34 | Chemical sciences |
| `computer-science` | FoR 46 | Information and computing sciences |
| `computer-vision` | FoR 460304 | Computer vision |
| `cyber` | FoR 4604 | Cybersecurity and privacy |
| `data-governance` | FoR 461004 | Information governance, policy and ethics |
| `data-science` | FoR 4605 | Data management and data science |
| `decentralized-systems` | FoR 4606 | Distributed computing and systems software |
| `defense` | SEO 14 | Defence |
| `earth-science` | FoR 37 | Earth sciences |
| `energy` | SEO 17 | Energy |
| `engineering` | FoR 40 | Engineering |
| `fission` | FoR 510601 | Nuclear physics |
| `fusion` | FoR 510602 | Plasma physics; fusion plasmas; electrical discharges |
| `geospatial` | FoR 401302 | Geospatial information systems and geospatial data modelling |
| `grid` | FoR 400805 | Electrical energy transmission, networks and systems |
| `high-performance-computing` | FoR 460607 | High performance computing |
| `information-science` | FoR 4610 | Library and information studies |
| `machine-learning` | FoR 4611 | Machine learning |
| `manufacturing` | FoR 4014 | Manufacturing engineering |
| `materials` | FoR 4016 | Materials engineering |
| `mathematics` | FoR 49 | Mathematical sciences |
| `medical` | FoR 32 | Biomedical and clinical sciences |
| `microelectronics` | FoR 400908 | Microelectronics |
| `modeling` | FoR 460207 | Modelling and simulation |
| `nanoscale` | FoR 4018 | Nanotechnology |
| `national-security` | SEO 140109 | National security |
| `neutron` | FoR 5106 | Nuclear and plasma physics |
| `nuclear` | FoR 5106 | Nuclear and plasma physics |
| `physics` | FoR 51 | Physical sciences |
| `plant-science` | FoR 3108 | Plant biology |
| `plasma` | FoR 510602 | Plasma physics; fusion plasmas; electrical discharges |
| `quantum` | FoR 5108 | Quantum physics |
| `remote-sensing` | FoR 401304 | Photogrammetry and remote sensing |
| `simulation` | FoR 460207 | Modelling and simulation |
| `software-correctness` | FoR 461207 | Software quality, processes and metrics |
| `statistics` | FoR 4905 | Statistics |
| `transportation` | SEO 27 | Transport |
| `visualization` | FoR 460807 | Information visualisation |
| `water-power` | SEO 170803 | Hydro-electric energy |

These 9 are too general or have no close subject, so they export with a warning: `computational`, `critical-infrastructure`, `electrification`, `isotope`, `nonproliferation`, `security`, `uranium`, `user-facility`, `workflow`.

- The mapping is a data file beside `keywords.csv`, embedded like the other vocabularies, so the browser and offline use have it too.
- Every vocabulary term has a row, with an empty subject when there is no match. A test fails when a new keyword has none.
- ANZSRC is © Commonwealth of Australia and Crown Copyright New Zealand. A notice beside the file records the source, date and license, as `ISO-639-3-NOTICE.md` does. If the license doesn't allow labels to be redistributed, keep only the codes.

## Rights

- The text decides how a plain entry is read, never the downloaded catalog. `open` and `embargoed` are access terms, any other single word is a license ID, and text with spaces is a rights statement.
- `MIT OR Apache-2.0` therefore needs the object form, and a single word such as `MIT`, exported today as a rights statement, is exported as a license ID.
- A record has at most one `access`. Embargoed access requires `embargoExpiry`.
- RAiD also requires a statement when access isn't open. A strict RAiD export reports a missing one; RADS itself doesn't require it.

## License check

- `acorn check` looks license IDs up in the existing `licenses` table. Don't add a second list.
- Unknown and deprecated IDs are warnings. `LicenseRef-*` is allowed.
- Without a downloaded catalog, the check says the license wasn't checked and the record still passes. The version removed in August failed the record instead.
- The browser keeps the non-empty rule, because it has no such table.

## Organization type

- `type` on an `organizations` entry uses the `OrganizationType` values, such as `ffrdc`, `division` and `group`. When it's left out, or the entry is plain text, it defaults to `organization` (owner asked for a default, 2026-12-27).
- `organization` is a new, general value that also fits a university or company. None of the existing values is a safe default, because each makes a specific claim. It ranks with the other top-level types in `OrganizationType::order`.
- The default isn't written back, so `"Example University"` stays plain text. A misspelled type is an error and never falls back to the default.
- The built-in organization list keeps its own `additionalType` on `Organization`, which orders ORNL units and finds a unit's parent.
- RAiD and DataCite have no field for it, so their exports report that a specific type was dropped, as they do for `meta.additionalType` today. They say nothing about the default.

## Infrastructure

- Text entries and objects keyed by a hardware name mean `requires`. A list of objects with an `identifier` means `environments`. One bare list that mixes the two is rejected, with a message that asks for the two-part form.
- Environment identifiers stay unique.
- Unknown hardware names and unknown hardware properties are warnings, because custom names are allowed.

## Identifiers

- The text of a bare `10.x/y` value never proves it's a RAiD. A `scheme`, a `https://raid.org/` prefix or a match with the record's own `raid` makes it one; anything else is a DOI.
- Papers, books, patents and software move to `related` or `outputs`, and `ror` moves to `organizations`.
- Each `doi` value in this repository's records is sorted by hand. The field is documented as related work, while DataCite export treats it as the project's own DOI, so a scripted choice isn't safe.
- `pid` is also the list that [dPID support](../../features/dpid-research-object-support.md) needs. It replaces the separate `identifiers` field that plan proposed.

## Sample data

The bundled samples follow the new fields and show the range of licenses, access and identifiers a real portfolio has (owner, 2026-12-27). Each phase that replaces a field converts the samples with their values unchanged. RSF-24 and RSF-25 add the new content once the fields are final, so each record is written once.

Today the 14 records in the sample bucket have no `rights`, and each has one DOI and one ROR. Their data licenses are only `CC-BY-4.0`, `CC0-1.0` and `MIT`. The three valid tool examples repeat the same rights and identifiers.

| Bucket record | `rights` | Identifiers besides its DOI |
| --- | --- | --- |
| `amaterasu-mirror-garden` | `CC-BY-4.0`, `open` | None, as the shortest form |
| `bamboo-shoots-after-rain` | `CC0-1.0`, `open` | ISNI for the contributor |
| `chang-e-moon-ledger` | `CC-BY-SA-4.0`, `open` | ARK in `pid` |
| `inari-foxfire-trails` | `CC-BY-4.0` for data and `Apache-2.0` for software, `open` | SWHID in `pid` |
| `jade-hare-observatory` | `CC-BY-NC-4.0` as an object, `open` | RAiD as text |
| `jade-river-crossing` | `CC-BY-4.0`, `embargoed` with a date and statement | RAiD as an object |
| `kaguya-bamboo-signal` | `MIT OR Apache-2.0` as an object, `open` | Handle in `pid` |
| `kitsune-lantern-atlas` | `MIT`, `open` | URN in `related` |
| `moonlit-bamboo-grove` | `ODbL-1.0`, `open` | arXiv ID in `related` |
| `nuwa-stone-bridges` | `GPL-3.0-or-later`, `open` | RRID in `related` |
| `seven-rivers-one-sea` | `CC-BY-NC-ND-4.0`, `open` | ISBN in `related` |
| `susanoo-storm-loom` | `LicenseRef-Example-Data-Use-Agreement` and a statement on how to request access | Handle in `pid` |
| `thousand-mile-wayfinder` | `LicenseRef-Example-Proprietary` and "All rights reserved" | Patent in `related` or `outputs`, wherever RSF-21 puts patents |
| `torii-wind-compass` | `BUSL-1.1`, `open` | Two versions of its DOI in `pid` |

- **Tool examples:** `summary.json` uses the short form, `publications.json` the mixed form and `computing.json` the detailed form. Their outputs cover gold, green and closed access, with a license that fits each. `validation-review.json` adds an embargo without a date, two access entries and a malformed identifier in `pid`, and still parses.
- **No closed access value:** `access` stays `open` or `embargoed`. [RAiD](https://metadata.raid.org/en/latest/core/access.html) (opened 2026-12-27) accepts only those two, and they describe the RAiD record, not the data. Restricted and closed records leave `access` out and say so with a `LicenseRef-` ID, a statement and the `aspect.data` availability. A RAiD export of them already stops and asks for the access value unless the caller allows inference, so they are never exported as open by accident. SPDX has no ID for "proprietary".
- **Consistent facts:** a record's `aspect.data` licenses and availability agree with its `rights`. `thousand-mile-wayfinder` lists `CC0-1.0` for unavailable data today, which changes.
- **Identifiers a fictional record claims as its own are placeholders:** DOIs and RAiDs use the test prefix `10.5072`, ARKs use `12345`, which is [reserved for examples](https://arks.org/about/ark-namespaces), and SWHIDs are computed from the sample's own files. Handles keep the `20.500.12345` form already used in the samples. A real identifier appears only in `related`, as something cited.
- **Fictional people don't carry a real person's ORCID:** use `0000-0000-0000-0001`, or [`0000-0002-1825-0097`](https://orcid.org/0000-0002-1825-0097), which belongs to ORCID's fictional example researcher. The tool examples now give fictional people `0000-0002-2057-9115`, which `CITATION.cff` lists for this repository's author, and `0000-0001-5109-3700`. Four templates use `0000-0001-9034-3389` for "Sample Partner", which RSF-21 replaces while it converts them. Contributors without a placeholder become plain text, which also shows the short form.
- **Current license IDs only:** every SPDX ID above was in the SPDX list and not deprecated on 2026-12-27. Deprecated and unknown IDs, such as `GPL-3.0` and `NOPE-1`, belong in the tests of the license check.
- **Templates get the new structure but no new licenses or identifiers.** People start real records from them, and a prefilled license could be published by mistake.

## Examples

*Short form*

```json
{
  "meta": {
    "identifier": "watershed-simulation",
    "spatial": "Oak Ridge, Tennessee",
    "keywords": ["machine learning", "hydrology"],
    "rights": ["CC-BY-4.0", "open"],
    "infrastructure": ["CPU", "GPU"],
    "raid": "https://raid.org/10.83962/fb5be317",
    "pid": "10.5281/zenodo.1234",
    "related": ["10.1038/nature12373", "calibration-study"]
  }
}
```

*Mixed form*

```json
{
  "meta": {
    "identifier": "ridge-drone-survey",
    "spatial": ["Example Ridge, Tennessee", { "id": "geo:35.9312,-84.3101" }],
    "keywords": [
      "hydrology",
      { "subject": "machine learning", "valueUri": "https://example.org/subjects/machine-learning" }
    ],
    "rights": ["CC-BY-4.0", { "access": "embargoed", "embargoExpiry": "2027-12-31" }],
    "infrastructure": ["CPU", { "GPU": { "count": 4 } }],
    "related": [
      "10.1038/nature12373",
      { "identifier": { "value": "regional-water-study" }, "relationType": "IsPartOf" }
    ]
  }
}
```

*Detailed form. The RAiD owner, agency and service point are placeholders.*

```json
{
  "meta": {
    "identifier": "watershed-simulation",
    "spatial": [
      {
        "id": "geo:35.9312,-84.3101",
        "place": [{ "text": "Oak Ridge test site", "language": { "id": "eng" } }]
      }
    ],
    "keywords": [
      "hydrology",
      {
        "subject": "machine learning",
        "subjectScheme": "ACORN",
        "schemeUri": "https://example.org/subjects",
        "valueUri": "https://example.org/subjects/machine-learning"
      }
    ],
    "rights": [
      {
        "rights": "Creative Commons Attribution 4.0 International",
        "rightsIdentifier": "CC-BY-4.0",
        "rightsIdentifierScheme": "SPDX",
        "rightsUri": "https://creativecommons.org/licenses/by/4.0/"
      },
      {
        "access": "embargoed",
        "embargoExpiry": "2027-12-31",
        "rights": "Available after publication"
      }
    ],
    "infrastructure": {
      "requires": [
        { "CPU": { "cores": 64, "memory": "256GB" } },
        { "GPU": { "vendor": "NVIDIA", "count": 8, "memory": "80GB" } }
      ],
      "environments": [
        {
          "identifier": "cluster-a",
          "name": "Cluster A",
          "platforms": [
            { "identifier": "gpu-node", "name": "GPU node", "resources": ["CPU", "GPU"] }
          ]
        }
      ]
    },
    "raid": {
      "id": "https://raid.org/10.83962/fb5be317",
      "owner": { "id": "https://ror.org/01qz5mb56", "servicePoint": 20000003 },
      "registrationAgency": { "id": "https://ror.org/038sjwq14" },
      "raidAgencyUrl": "https://raid.org/",
      "license": "CC0-1.0",
      "version": 1
    },
    "pid": [
      { "value": "10.5281/zenodo.1234", "scheme": "DOI" },
      { "value": "https://hdl.handle.net/10013/epic.10033", "scheme": "Handle" }
    ],
    "related": [
      {
        "identifier": { "value": "10.1038/nature12373", "scheme": "DOI" },
        "relationType": "References",
        "resourceTypeGeneral": "JournalArticle"
      },
      {
        "identifier": { "value": "https://raid.org/10.26259/0e59e9a5", "scheme": "RAiD" },
        "relationType": "IsPartOf"
      }
    ]
  }
}
```

# Acceptance criteria

- The short, mixed and detailed examples parse and validate in JSON, YAML and TOML, on the host and in the browser.
- Every old name is rejected as an unknown field, and no alias, conversion, warning or dual-name reader for it exists in the code.
- RAiD and DataCite exports are tested for each changed field. A record with a RAiD object exports to RAiD with default options, and no term is exported twice.
- Every keyword appears as a RAiD subject. Each approved mapping exports with a listed scheme and no warning, and each keyword that RAiD's rules don't accept has a warning.
- An error in a list names its entry and key, such as `meta.rights[1]: unknown field "rightsIdentifer"`. Existing checks report the new paths, so `meta.subjects[1].valueUri` becomes `meta.keywords[1].valueUri`.
- `acorn check` warns about `NOPE-1`, accepts `LicenseRef-Example`, and passes with a notice when no license catalog is downloaded.
- An organization without a `type` loads as `organization` and is written back without it, and `meta.additionalType` is rejected.
- Dashboard tiles, the map, the research index and media captions show the same values before and after each conversion. RSF-24 and RSF-25 then change the sample values on purpose.
- The sample bucket and tool examples cover open, limited, embargoed, restricted and closed rights, and every identifier kind ACORN supports. A test checks this.
- Docs, the [standards field matrix](../../_assets/standards-field-matrix.md), examples and templates use only the new names.

# Risks

| Risk | Impact | Mitigation |
| --- | --- | --- |
| Browser views silently show nothing after a change, because they read fields by name. | High | Each phase updates the readers with the field and compares the values shown before and after. |
| Existing `doi` values are moved to the wrong place. | Medium | Sort them by hand and review them in the merge request. |
| Other browser work edits the same files while this plan runs. | Medium | Run this plan beside work outside `crates/acorn-web`. The dashboard work landed in `730bf783` on 2026-12-27; recheck the browser write sets against it when RSF-05, RSF-06 and RSF-21 start. |
| Records saved earlier, in a local database or a browser workspace, may stop loading. | Low | List every changed name in the changelog, and ingest or import those records again. |
| A keyword is mapped to the wrong subject and published in a RAiD. | Medium | The owner approved the table on 2026-12-27, and unclear terms stay unmapped. |
| Someone mistakes sample identifiers or licenses for real ones. | Low | Use reserved placeholders, and say in both sample READMEs that they are fictional. |
| The license table is out of date. | Low | Report warnings only. |

# Related plans

- [Structured research-activity enrichment](research-activity-enrichment-integration.md) and [automatic RAD enrichment](../../features/automatic-rad-enrichment.md) start after RSF-17, so their merge rules use the final fields.
- [dPID support](../../features/dpid-research-object-support.md) stores dPIDs in the `pid` list from RSF-15.
- [RADS v1 reasoning](../../features/rads-ontology-reasoning.md) completes its field crosswalk (RDO-05) after RSF-17. Its vocabulary and evaluator phases don't wait.
- [Persistent names for research activities](../../features/rad-activity-identifiers.md) edits the same crosswalk files in AID-04. Take turns; neither blocks the other.
- [Browser RADS templates](../../features/browser-rads-templates.md) owns the templates that RSF-05, RSF-06 and RSF-21 convert. Take turns.
- [Sponsor highlights](../../features/sponsor-highlights-clarity.md) and [image captions](../../features/automated-caption-enrichment.md) edit `standard/rads/mod.rs` or its tests but use none of these fields. Take turns.

# Execution phases

RSF-02 to RSF-10, with RSF-22 and RSF-23, are the first merge request, RSF-11 to RSF-14 the second and RSF-15 to RSF-18, with RSF-26 and RSF-21 before RSF-17 and RSF-24 and RSF-25 after it, the third. Each merge request lands whole. Every phase that changes a schema type also runs `make check-wasm`. Recheck the write set when a phase starts; snapshots that record a changed field change with it. IDs RSF-01, RSF-04, RSF-19 and RSF-20 covered old-name support and its removal, and were dropped before any work started.

## RSF-02 — Make detail fields optional

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/pid/raid/mod.rs`, `crates/acorn-schema/src/pid/raid/tests.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`
- Primary integration lock: research-activity schema
- Outcome: Contributors and organizations load without `affiliations` or `roles`, and a spatial entry loads with only an `id`.
- Focused validation: `cargo nextest run -p acorn-schema validation_regressions raid`; the documented detailed examples parse; existing RAiD fixtures keep their results.
- Handoff: Remove RSF-02 and mark RSF-03 ready.

## RSF-03 — Name the entry and key in list errors

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-02
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`, `crates/acorn-lib/src/io/document/tests/mod.rs`
- Primary integration lock: research-activity schema
- Outcome: A bad entry in a text-or-object list is reported by its position and key instead of the generic untagged-enum message.
- Focused validation: Test a misspelled key, a wrong type, a single value and a mixed list for every text-or-object field; line and column numbers remain in host errors.
- Handoff: Remove RSF-03 and mark RSF-05 ready.

## RSF-05 — Rename spatial and related, and move the organization type

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-03
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/types.rs`, `crates/acorn-schema/src/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/graph.rs`, `crates/acorn-schema/src/standard/rads/tests/graph_rdf.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`, `crates/acorn-schema/src/standard/crosswalk/rrid.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-analysis/src/constants/fair.rs`, `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-service/src/tests/mod.rs`, `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/deck/tests.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/scripts/graph-sources-smoke.mjs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`, `crates/acorn-web/assets/templates/drone-campaign/index.json`, `crates/acorn-web/assets/templates/drone-campaign/index.yaml`, `crates/acorn-web/assets/templates/drone-dataset/index.json`, `crates/acorn-web/assets/templates/drone-dataset/index.yaml`, `crates/acorn-web/assets/templates/multi-site-campaign/example-ridge.json`, `crates/acorn-web/assets/templates/multi-site-campaign/example-ridge.yaml`, `crates/acorn-web/assets/templates/multi-site-campaign/second-site.json`, `crates/acorn-web/assets/templates/multi-site-campaign/second-site.yaml`, `tests/fixtures/data/valid_project_datacite/index.json`, `tests/fixtures/data/invalid_project_datacite/index.json`
- Primary integration lock: research-activity schema
- Outcome: `spatial` and `related` replace the old names everywhere, the `related` alias is gone because it is now the field itself, and an `organizations` entry has a `type`, `organization` by default, in place of `meta.additionalType`, which no longer exists.
- Focused validation: `cargo nextest run -p acorn-schema rads`; exports of the converted records match the exports from before; the old names are rejected; an organization loads with each type; text and objects without a type get the default and are written back unchanged; an unknown type is rejected; both exports report a dropped specific type and not the default; the built-in organization tests keep their results; the map and research index show the same entries; the browser build and browser-test steps pass.
- Handoff: Remove RSF-05 and mark RSF-06 and RSF-08 ready. Take them one at a time under the lock.

## RSF-06 — Merge subjects into keywords

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-05
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/standard/rads/logbook.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/toml.rs`, `crates/acorn-schema/src/tests/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-analysis/src/check.rs`, `crates/acorn-lib/src/analyzer/fix/execution.rs`, `crates/acorn-lib/src/analyzer/host/discovery/mod.rs`, `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-export/src/deck/activity/tests.rs`, `crates/acorn-export/examples/render_deck.rs`, `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/geospatial.rs`, `crates/acorn-web/src/media.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/workspace.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/scripts/drone-image-smoke.mjs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`, `crates/acorn-web/assets/templates/drone-campaign/index.json`, `crates/acorn-web/assets/templates/drone-campaign/index.yaml`, `tests/fixtures/data/valid_project_datacite/index.json`, `tests/fixtures/data/invalid_project_datacite/index.json`
- Primary integration lock: research-activity schema
- Outcome: `keywords` holds text and detailed terms in one list, each term is exported to RAiD and DataCite once, and `subjects` no longer exists.
- Focused validation: `cargo nextest run -p acorn-schema rads`; `cargo nextest run -p acorn-export activity`; text entries are written back as text; plain keywords are matched exactly as before; the Top topics tile, map, media captions and index show the same terms; the browser build and browser-test steps pass.
- Handoff: Remove RSF-06 and mark RSF-07 ready, and RSF-22 when RSF-23 is also done.

## RSF-07 — Match detailed keywords by scheme

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-06
- Exact write set: `crates/acorn-analysis/src/check.rs`, `crates/acorn-analysis/src/tests/mod.rs`, `crates/acorn-lib/src/analyzer/fix/execution.rs`, `crates/acorn-lib/src/analyzer/fix/tests.rs`, `crates/acorn-lib/src/analyzer/host/runtime/tests/mod.rs`
- Primary integration lock: Analyzer/check contract
- Outcome: The vocabulary check and its automatic fix handle detailed keywords by the rules above and change only `subject`.
- Focused validation: Test no scheme, `ACORN`, `ANZSRC`, ACORN and other value URIs, a duplicate created by a fix, and unchanged results for partners, technology and funders.
- Handoff: Remove RSF-07.

## RSF-23 — Add the keyword mapping

- Status: ready
- Budget: 5 active hours maximum
- Prerequisites: none
- Exact write set: `crates/acorn-schema/assets/constants/subjects.csv` (new), `crates/acorn-schema/assets/constants/ANZSRC-NOTICE.md` (new), `crates/acorn-schema/src/vocabulary/mod.rs`, `crates/acorn-schema/src/vocabulary/tests.rs`, `crates/acorn-schema/src/util/assets/tests/mod.rs`
- Primary integration lock: Schema roots
- Outcome: The approved table is embedded data with a lookup that returns a keyword's subject URI and scheme.
- Focused validation: `cargo nextest run -p acorn-schema vocabulary assets`; every term in `keywords.csv` has exactly one row; each code and label matches the published ANZSRC data; aliases resolve and near-misses don't; `make check-wasm`.
- Handoff: Remove RSF-23 and mark RSF-22 ready when RSF-06 is also done.

## RSF-22 — Export every keyword as a RAiD subject

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-06, RSF-23
- Exact write set: `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-cli/src/commands/export/tests/mod.rs`
- Primary integration lock: research-activity schema
- Outcome: A RAiD export turns each keyword into a subject by the rules above and warns about each one that RAiD's rules don't accept.
- Focused validation: `cargo nextest run -p acorn-schema crosswalk`; a mapped term, its alias, an unmapped term and an unknown one; objects with an ANZSRC URI with and without `schemeUri`, the ACORN scheme, an unlisted scheme and no URI; two terms with one subject, and one term in both forms; a strict export fails on the warning; keywords survive export to RAiD and import back.
- Handoff: Remove RSF-22.

## RSF-08 — Merge access into rights

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-05
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/huwise.rs`, `crates/acorn-schema/src/standard/crosswalk/dublin_core.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/output.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-cli/src/commands/export/tests/mod.rs`, `crates/acorn-web/src/tests/operations_wasm.rs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`, `tests/fixtures/data/valid_project_datacite/index.json`, `tests/fixtures/data/invalid_project_datacite/index.json`, `tests/fixtures/schema/rads/valid.yaml`
- Primary integration lock: research-activity schema
- Outcome: `rights` holds licenses, statements and one access condition with an embargo date, RAiD exports carry that date, and `access` no longer exists as a field of its own.
- Focused validation: `cargo nextest run -p acorn-schema rads`; each text rule; two access entries; an embargo with and without a date; a strict RAiD export with and without a statement; the browser build and browser-test steps pass.
- Handoff: Remove RSF-08 and mark RSF-09 ready.

## RSF-09 — Check license IDs against the SPDX table

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-08
- Exact write set: `crates/acorn-lib/src/analyzer/host/license/mod.rs` (new), `crates/acorn-lib/src/analyzer/host/license/tests.rs` (new), `crates/acorn-lib/src/analyzer/host/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/tests/mod.rs`
- Primary integration lock: Analyzer/check contract
- Outcome: `acorn check` warns about unknown and deprecated license IDs from the downloaded catalog and never fails a record because the catalog is missing.
- Focused validation: Use a temporary database for known, lower-case, deprecated, unknown and `LicenseRef-*` IDs, an empty table and no database; no network request is made.
- Handoff: Remove RSF-09.

## RSF-10 — Document the renamed and merged fields

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-07, RSF-09, RSF-22
- Exact write set: `docs/src/concepts/acorn.md`, `docs/src/packages/acorn-schema.md`, `docs/src/concepts/rads-ontology.md`, `.wiki/_assets/standards-field-matrix.md`, `CHANGELOG.md`, `crates/acorn-web/README.md`
- Primary integration lock: Documentation generation
- Outcome: Docs describe only the new fields, and the changelog lists each old name with its replacement as a breaking change.
- Focused validation: A search finds no old RADS name outside the changelog; documentation links resolve; `make lint` and `make test` pass.
- Handoff: Remove RSF-10. The first merge request is complete; mark RSF-11 and RSF-13 ready, one at a time under the lock.

## RSF-11 — Split infrastructure into requires and environments

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-10
- Exact write set: `crates/acorn-schema/src/infrastructure.rs`, `crates/acorn-schema/src/tests/infrastructure.rs`, `crates/acorn-schema/src/hardware/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`, `crates/acorn-schema/src/standard/rads/ontology/tests.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/validation_regressions.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/analyzer/host/service/tests/mod.rs`, `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-web/src/tests/operations_wasm.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/validation-review.json`, `tests/fixtures/data/valid_project/index.json`, `tests/fixtures/data/valid_project/index.jsonc`, `tests/fixtures/data/invalid_project_b/index.yaml`, `tests/fixtures/schema/rads/valid.yaml`, `fuzz/corpus/research_activity/valid_project.json`, `fuzz/corpus/research_activity/invalid_project_b.yaml`
- Primary integration lock: research-activity schema
- Outcome: One field records what an activity needs and where it ran, without mixing the two facts, and `resources` no longer exists as a field of its own.
- Focused validation: `cargo nextest run -p acorn-schema infrastructure rads`; a bare hardware list, a bare environment list, a mixed list and duplicate environments; the ontology triples and GPU check give the same answers as before.
- Handoff: Remove RSF-11 and mark RSF-12 ready.

## RSF-12 — Warn about unknown hardware

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-11
- Exact write set: `crates/acorn-schema/src/hardware/mod.rs`, `crates/acorn-schema/src/hardware/tests/mod.rs`, `crates/acorn-analysis/src/check.rs`, `crates/acorn-analysis/src/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/analyzer/host/runtime/tests/mod.rs`
- Primary integration lock: Analyzer/check contract
- Outcome: An unknown hardware name or property is reported as a warning with its path, and the record still passes.
- Focused validation: Test `GPUU`, `{"GPU": {"cuont": 4}}`, a deliberate custom name, every known name and nested environment resources.
- Handoff: Remove RSF-12.

## RSF-13 — Accept RAiD metadata in the raid field

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-10
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`
- Primary integration lock: research-activity schema
- Outcome: `raid` takes one value, as text or as an object with its owner and agency, and a record with the object exports to RAiD with default options.
- Focused validation: Text and object forms; a list is rejected; an imported RAiD exports again with the same owner and agency; the text form gives a clear error in a strict export.
- Handoff: Remove RSF-13.

## RSF-14 — Document infrastructure and RAiD

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-12, RSF-13
- Exact write set: `docs/src/concepts/acorn.md`, `docs/src/packages/acorn-schema.md`, `docs/src/concepts/persistent-identifiers.md`, `.wiki/_assets/standards-field-matrix.md`, `CHANGELOG.md`
- Primary integration lock: Documentation generation
- Outcome: Docs describe the two-part infrastructure field and the RAiD object, and the changelog lists the breaking changes.
- Focused validation: Documentation links; `make lint` and `make test`.
- Handoff: Remove RSF-14. The second merge request is complete; mark RSF-15 ready.

## RSF-15 — Add the pid list

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-14
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/common.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/pid/mod.rs`, `crates/acorn-schema/src/pid/tests.rs`
- Primary integration lock: research-activity schema
- Outcome: `pid` holds the activity's own identifiers as text or typed values in a stable order, and a bare RAiD is recognized by the rules above.
- Focused validation: `cargo nextest run -p acorn-schema pid rads`; documents without `pid` round-trip unchanged; exact duplicates collapse; several versions of one identifier and unrecognized named schemes are kept.
- Handoff: Remove RSF-15 and mark RSF-16 ready. The dPID plan can store its identifiers here.

## RSF-16 — Move enrichment, transfer and slides to pid

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-15
- Exact write set: `crates/acorn-lib/src/io/enrichment/rads.rs`, `crates/acorn-lib/src/io/config/transfer.rs`, `crates/acorn-lib/src/analyzer/host/runtime/mod.rs`, `crates/acorn-lib/src/util/constants/app.rs`, `crates/acorn-lib/src/io/tests/mod.rs`, `crates/acorn-lib/src/io/tests/enrichment/ror_cases.rs`, `crates/acorn-lib/src/io/workflow/tests/mod.rs`, `crates/acorn-lib/src/io/adapter/tests/laws.rs`, `crates/acorn-lib/src/io/document/tests/mod.rs`, `crates/acorn-host/src/command/local/enrichment/tests.rs`, `crates/acorn-host/src/command/local/remote/tests.rs`, `crates/acorn-export/src/deck/activity/mod.rs`, `crates/acorn-export/src/deck/references/mod.rs`, `crates/acorn-export/src/deck/references/tests.rs`, `crates/acorn-export/src/deck/reveal/tests.rs`, `crates/acorn-export/examples/render_deck.rs`, `crates/acorn-cli/src/commands/format/tests/mod.rs`, `crates/acorn-cli/src/commands/gather/tests/mod.rs`, `crates/acorn-cli/tests/registry/gather.rs`
- Primary integration lock: API/config roots
- Outcome: Enrichment, bucket transfer, link checks and presentations read and write `pid`, `related`, `outputs` and `organizations` instead of the old identifier fields.
- Focused validation: `cargo nextest run -p acorn-lib enrichment transfer`; `cargo nextest run -p acorn-export references activity`; equivalent records give equal lookups, links and references.
- Handoff: Remove RSF-16 and mark RSF-26 ready. Keep it on the merge request branch until RSF-17 is done.

## RSF-26 — Move gather, templates and the WebAssembly examples to pid

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-16
- Exact write set: `crates/acorn-lib/src/analyzer/host/discovery/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/tests/mod.rs`, `crates/acorn-lib/src/analyzer/host/discovery/tests/drafts.rs`, `crates/acorn-lib/src/io/export/rads.rs`, `crates/acorn-lib/src/io/database/candidate/tests.rs`, `crates/acorn-wasm/src/tests.rs`, `crates/acorn-wasm/examples/webmcp/index.html`, `crates/acorn-wasm/examples/webmcp/smoke.js`
- Primary integration lock: Analyzer/check contract
- Outcome: Records drafted by `acorn gather` hold their own identifiers in `pid`, found papers, books and patents in `related`, and RORs in `organizations`. The citation in report templates comes from `pid`, and the WebAssembly examples use the new fields.
- Focused validation: `cargo nextest run -p acorn-lib discovery candidate export`; `cargo nextest run -p acorn-wasm`; each identifier kind that gather finds lands in the right field and the draft validates; the WebMCP example smoke test passes.
- Handoff: Remove RSF-26 and mark RSF-21 ready. Keep it on the merge request branch until RSF-17 is done.

## RSF-21 — Convert the records and browser views to pid

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-26
- Exact write set: `crates/acorn-web/src/dashboard/data/mod.rs`, `crates/acorn-web/src/dashboard/data/tests.rs`, `crates/acorn-web/src/session.rs`, `crates/acorn-web/src/sample.rs`, `crates/acorn-web/src/research_index.rs`, `crates/acorn-web/src/deck/tests.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/scripts/graph-smoke.mjs`, `crates/acorn-web/scripts/repository-feedback-smoke.mjs`, `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`, `crates/acorn-web/assets/examples/bucket/amaterasu-mirror-garden/index.json`, `crates/acorn-web/assets/examples/bucket/bamboo-shoots-after-rain/index.md`, `crates/acorn-web/assets/examples/bucket/chang-e-moon-ledger/index.json`, `crates/acorn-web/assets/examples/bucket/inari-foxfire-trails/index.json`, `crates/acorn-web/assets/examples/bucket/jade-hare-observatory/index.json`, `crates/acorn-web/assets/examples/bucket/jade-river-crossing/index.json`, `crates/acorn-web/assets/examples/bucket/kaguya-bamboo-signal/index.json`, `crates/acorn-web/assets/examples/bucket/kitsune-lantern-atlas/index.yaml`, `crates/acorn-web/assets/examples/bucket/moonlit-bamboo-grove/index.json`, `crates/acorn-web/assets/examples/bucket/nuwa-stone-bridges/index.json`, `crates/acorn-web/assets/examples/bucket/seven-rivers-one-sea/index.json`, `crates/acorn-web/assets/examples/bucket/susanoo-storm-loom/index.md`, `crates/acorn-web/assets/examples/bucket/thousand-mile-wayfinder/index.json`, `crates/acorn-web/assets/examples/bucket/torii-wind-compass/index.json`, `crates/acorn-web/assets/templates/collaboration-project/index.json`, `crates/acorn-web/assets/templates/collaboration-project/index.yaml`, `crates/acorn-web/assets/templates/drone-campaign/index.json`, `crates/acorn-web/assets/templates/drone-campaign/index.yaml`, `crates/acorn-web/assets/templates/drone-dataset/index.json`, `crates/acorn-web/assets/templates/drone-dataset/index.yaml`, `crates/acorn-web/assets/templates/drone-software/index.json`, `crates/acorn-web/assets/templates/drone-software/index.yaml`, `crates/acorn-web/assets/templates/kbase-collaboration/index.json`, `crates/acorn-web/assets/templates/kbase-collaboration/index.yaml`, `crates/acorn-web/assets/templates/kbase-genome-model/index.json`, `crates/acorn-web/assets/templates/kbase-genome-model/index.yaml`, `crates/acorn-web/assets/templates/kbase-narrative/index.json`, `crates/acorn-web/assets/templates/kbase-narrative/index.yaml`, `crates/acorn-web/assets/templates/kbase-private-draft/index.json`, `crates/acorn-web/assets/templates/kbase-private-draft/index.yaml`, `crates/acorn-web/assets/templates/single-activity/index.json`, `crates/acorn-web/assets/templates/single-activity/index.yaml`, `crates/acorn-web/assets/templates/university-joint-project/index.json`, `crates/acorn-web/assets/templates/university-joint-project/index.yaml`, `crates/acorn-web/assets/templates/university-student-project/index.json`, `crates/acorn-web/assets/templates/university-student-project/index.yaml`, `crates/acorn-web/assets/templates/university-subaward/index.json`, `crates/acorn-web/assets/templates/university-subaward/index.yaml`, `crates/acorn-web/assets/templates/multi-site-campaign/example-ridge.json`, `crates/acorn-web/assets/templates/multi-site-campaign/example-ridge.yaml`, `crates/acorn-web/assets/templates/multi-site-campaign/second-site.json`, `crates/acorn-web/assets/templates/multi-site-campaign/second-site.yaml`, `crates/acorn-web/assets/templates/publication-project/activity-1.json`, `crates/acorn-web/assets/templates/publication-project/activity-1.yaml`, `crates/acorn-web/assets/templates/publication-project/activity-2.json`, `crates/acorn-web/assets/templates/publication-project/activity-2.yaml`, `tests/fixtures/bag/data/highlight/hecate/index.json`, `tests/fixtures/bag/data/invalid_highlight/index.json`, `tests/fixtures/bag/data/invalid_project_a/index.json`, `tests/fixtures/bag/data/valid_highlight/index.json`, `tests/fixtures/bag/data/valid_project/index.json`, `tests/fixtures/data/highlight/hecate/index.json`, `tests/fixtures/data/invalid_highlight/index.json`, `tests/fixtures/data/invalid_project_a/index.json`, `tests/fixtures/data/invalid_project_c/index.md`, `tests/fixtures/data/valid_highlight/index.json`, `tests/fixtures/data/valid_project/index.json`, `tests/fixtures/data/valid_project/index.jsonc`, `tests/fixtures/data/valid_project/index.zonf`, `tests/fixtures/data/format/rad.zonf`, `crates/acorn-web/design-system/index.html`, `tests/fixtures/export/reproducible.json`, `tests/fixtures/schema/rads/valid.yaml`, `fuzz/corpus/research_activity/valid_project.json`, `tests/fixtures/bag/manifest-sha256.txt`
- Primary integration lock: browser dashboard
- Outcome: Every example, template and fixture uses the new identifier fields, each `doi` value is sorted by hand, and browser views read the new fields.
- Focused validation: `acorn check` gives each record the same result as before; the archive fixture checksums are regenerated; the sample bucket test expects one ROR in each record, where it expects two today; the Coverage and Identifiers tiles show the same values; the browser build and browser-test steps pass.
- Handoff: Remove RSF-21 and mark RSF-17 ready.

## RSF-17 — Delete the old identifier fields

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-21
- Exact write set: `crates/acorn-schema/src/standard/rads/mod.rs`, `crates/acorn-schema/src/standard/rads/graph.rs`, `crates/acorn-schema/src/standard/rads/ontology/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/mod.rs`, `crates/acorn-schema/src/standard/rads/tests/graph.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/mod.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/datacite.rs`, `crates/acorn-schema/src/standard/crosswalk/rads/tests/mod.rs`, `crates/acorn-service/src/tests/mod.rs`
- Primary integration lock: research-activity schema
- Outcome: `doi`, `handle`, `books`, `patents`, `publications`, `swhid` and `ror` no longer exist on `meta`, and DataCite takes the project DOI from `pid`.
- Focused validation: `make test` and `make check-wasm`; each old field is rejected; DataCite export with no project DOI, one and several in `pid`; a search finds no reader of the old fields.
- Handoff: Remove RSF-17. The field shapes are final, so mark RSF-24, RSF-25, ENR-01 and AEN-01 ready, taking RSF-24 and RSF-25 one at a time, and check RDO-05's other prerequisite.

## RSF-24 — Vary the licenses and identifiers in the sample bucket

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-17
- Exact write set: `crates/acorn-web/assets/examples/bucket/amaterasu-mirror-garden/index.json`, `crates/acorn-web/assets/examples/bucket/bamboo-shoots-after-rain/index.md`, `crates/acorn-web/assets/examples/bucket/chang-e-moon-ledger/index.json`, `crates/acorn-web/assets/examples/bucket/inari-foxfire-trails/index.json`, `crates/acorn-web/assets/examples/bucket/jade-hare-observatory/index.json`, `crates/acorn-web/assets/examples/bucket/jade-river-crossing/index.json`, `crates/acorn-web/assets/examples/bucket/kaguya-bamboo-signal/index.json`, `crates/acorn-web/assets/examples/bucket/kitsune-lantern-atlas/index.yaml`, `crates/acorn-web/assets/examples/bucket/moonlit-bamboo-grove/index.json`, `crates/acorn-web/assets/examples/bucket/nuwa-stone-bridges/index.json`, `crates/acorn-web/assets/examples/bucket/seven-rivers-one-sea/index.json`, `crates/acorn-web/assets/examples/bucket/susanoo-storm-loom/index.md`, `crates/acorn-web/assets/examples/bucket/thousand-mile-wayfinder/index.json`, `crates/acorn-web/assets/examples/bucket/torii-wind-compass/index.json`, `crates/acorn-web/assets/examples/bucket/README.md`, `crates/acorn-web/src/sample.rs`, `crates/acorn-web/scripts/pages-smoke.mjs`
- Primary integration lock: browser sample data
- Outcome: The 14 bucket records have the rights and identifiers in the table above, and a test fails if one of those cases disappears.
- Focused validation: A test parses and validates all 14 records, including the YAML and Markdown ones that only have their text checked today; it checks each record against the table, and that rights agree with `aspect.data`; `acorn check` reports no license warning with a downloaded catalog; every record exports to DataCite; every record with an `access` exports to RAiD when inference is allowed, and `jade-river-crossing` does with default options; the restricted and closed records are refused by a default RAiD export, with an error that asks for the access value; no test compares the embargo date with today; the browser build and browser-test steps pass with the new tile values.
- Handoff: Remove RSF-24, and mark RSF-18 ready when RSF-25 is also done.

## RSF-25 — Vary the tool examples

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-17
- Exact write set: `crates/acorn-web/assets/examples/computing.json`, `crates/acorn-web/assets/examples/publications.json`, `crates/acorn-web/assets/examples/summary.json`, `crates/acorn-web/assets/examples/validation-review.json`, `crates/acorn-web/assets/examples/README.md`, `crates/acorn-web/src/tests/operations_wasm.rs`, `crates/acorn-web/src/tests/mod.rs`, `crates/acorn-web/scripts/parity-smoke.mjs`
- Primary integration lock: browser sample data
- Outcome: The valid tool examples show the short, mixed and detailed forms with different licenses and output access, the invalid one shows the new errors, and no fictional person has a real person's ORCID.
- Focused validation: The three valid examples validate and export; `validation-review.json` parses and reports each new error within the test's limit of 25 errors; the FAIR finding count is updated on purpose; the browser build and browser-test steps pass.
- Handoff: Remove RSF-25, and mark RSF-18 ready when RSF-24 is also done.

## RSF-18 — Document the identifiers and retire

- Status: planned
- Budget: 5 active hours maximum
- Prerequisites: RSF-24, RSF-25
- Exact write set: `docs/src/concepts/acorn.md`, `docs/src/packages/acorn-schema.md`, `docs/src/concepts/persistent-identifiers.md`, `docs/src/concepts/enrichment.md`, `docs/src/cli-reference/commands/gather.md`, `.wiki/_assets/standards-field-matrix.md`, `CHANGELOG.md`, `.wiki/refactors/core/rads-schema-fields.md`, `.wiki/refactors/core/index.md`, `.wiki/refactors/index.md`, `.wiki/index.md`, `.wiki/plan-network.md`, `.wiki/parallel-execution.md`
- Primary integration lock: Documentation generation
- Outcome: Docs explain `pid`, `related` and `outputs`, the changelog lists the breaking changes, and nothing is left for a later release to remove.
- Focused validation: A search finds no old RADS name outside the changelog; documentation links; `make lint`, `make test`, `make check-wasm`, the browser test steps and wiki validation.
- Handoff: Delete this plan and its index, network and lane entries.
