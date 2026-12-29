# CHANGELOG 🌱
> Wisdom is knowledge of things that don't change, intelligence is the knowledge of things that do

## Unreleased

### Breaking changes

Research activity records use fewer `meta` fields. The old names are no longer read, so edit existing records as shown.

| Old field | Replacement |
| --- | --- |
| `spatialCoverage` | `spatial` |
| `relatedResources` | `related` |
| `subjects` | `keywords`, which takes text and detailed terms in one list |
| `access` | An entry in `rights`: `"open"`, or an object with `access` and, for an embargo, `embargoExpiry` |
| `additionalType` | `type` on an entry in `organizations` |
| `resources` | `infrastructure`, as a list of hardware or as its `requires` part |
| A list of environments in `infrastructure` next to hardware | The `environments` part of `infrastructure` |
| Several values in `raid` | One value; RAiDs of other activities go in `related` |
| `doi`, `handle`, `swhid` | `pid` for identifiers of the activity itself, `related` for papers and other works it names, and `outputs` for what it produced |
| `books`, `patents`, `publications` | `related`, or `outputs` when the activity produced the work |
| `ror` | The `identifiers` of an entry in `organizations` |

- An embargoed record needs an `embargoExpiry` date, and `rights` holds at most one access condition.
- A single word in `rights` is read as a license ID and text with spaces as a statement. Write a license choice such as `MIT OR Apache-2.0` as `{"rightsIdentifier": "MIT OR Apache-2.0"}`.
- A blank keyword is an error.
- `pid` takes text that ACORN recognizes as an identifier, or an object with `value` and `scheme`.
- Enrichment looks up, and presentations and reports cite, the DOIs and arXiv IDs in `pid` and `related`. They skip entries in `related` with the relation `Cites` or `References`.
- Records drafted by `acorn gather` list arXiv IDs in `related`.
- Check results name hardware by its new path, such as `meta.infrastructure.requires[0]`.
- Records and revisions already stored in the local database are not converted. ACORN cannot read those that still use the old names.

### Features

- `acorn check` warns about deprecated and unknown SPDX license IDs. If the license list is not downloaded or cannot be read, it says that they were not checked.
- `acorn check` warns about unknown hardware names and properties.
- `raid` can hold the owner and agency of a RAiD, so a record exports to RAiD without extra options. An imported RAiD keeps them.
- RAiD exports turn keywords into ANZSRC subjects and include the embargo date. They warn about keywords that RAiD does not list.
- Errors in RADS lists name the position of each bad entry.
- DataCite and RAiD exports and the research graph recognize identifiers written as plain text, and a ROR written without a `scheme`.
- RAiD imports leave out identifiers, subject links and embargo dates that they cannot read, and warn about each one.
- `acorn gather` adds typed dates, people, organizations and awards from DOE CODE and RAiD records to research activity candidates. Stored values are kept, and values that differ are recorded in provenance. New drafts name funders in `meta.funders` instead of the older `meta.sponsors`.
- `acorn intake run --index` can promote dates, rights and funding from labelled items in logbook entries. The preview explains each value that contradicts the record, and those entries stay unarchived.
- RAiD imports leave out start dates that are only a year or month, and warn about each one. They used to write an invalid date.

## [0.7.1](https://code.ornl.gov/research-enablement/acorn/compare/v0.7.0..v0.7.1) - 2026-11-26

