# 🌾 Gather

<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Discover identifiers and candidate records from documents, URLs, or text with <code>acorn gather &lt;INPUT&gt;</code>.</p>
</blockquote>

<div style="height: 3rem" aria-hidden="true"></div>

```pikchr
scale = 0.72
Start: circle radius 0.07in fill 0x00662C thickness 0
arrow right 0.4in thick color 0x00662C
Input: box "Documents, URLs," "or text" wid 1.25in ht 0.52in rad 0.08in fill 0xF3F0FF thickness 0
arrow right 0.4in thick color 0x00662C
Discover: box "Discover" "identifiers" wid 1.05in ht 0.52in rad 0.08in fill 0xE8F1FB thickness 0
arrow right 0.4in thick color 0x00662C
Normalize: box "Normalize and" "deduplicate" wid 1.15in ht 0.52in rad 0.08in fill 0xE7F3E9 thickness 0
arrow right 0.4in thick color 0x00662C
Resolve: box "--resolve?" wid 0.9in ht 0.52in rad 0.08in fill 0x00662C color 0x00662C
text "--resolve?" color white at Resolve
arrow right 0.65in thick color 0x00662C
Report: box "Render" "report" wid 0.95in ht 0.52in rad 0.08in fill 0xFFF4D6 thickness 0
arrow right 0.4in thick color 0x00662C
End: circle radius 0.1in fill white thickness 0
circle radius 0.05in fill 0x00662C thickness 0 at End
History: box "Discovery" "history" wid 1.05in ht 0.52in rad 0.08in fill 0xF2F2F2 thickness 0 at Normalize+(0,-0.82in)
Providers: box "Query supported" "providers" wid 1.15in ht 0.52in rad 0.08in fill 0xFCE8E6 thickness 0 at Resolve+(0,-0.82in)
Candidates: box "Create or enrich" "candidates" wid 1.15in ht 0.52in rad 0.08in fill 0xFBE9E2 thickness 0 at Report+(0,-0.82in)
arrow from Normalize.s to History.n thick color 0x00662C
arrow from Resolve.s to Providers.n thick color 0x00662C
arrow from Providers.e to Candidates.w thick color 0x00662C
arrow from Candidates.n to Report.s thick color 0x00662C
text "no" color 0x00662C at Resolve+(0.775in,0.13in)
text "yes" color 0x00662C at Resolve+(0.2in,-0.41in)
```

<div id="gather-workflow" data-pikchr-fit hidden></div>

<div style="height: 3rem" aria-hidden="true"></div>

> Discover persistent identifiers in files, documents, URLs, standard input, and literal text.

## Directory traversal

Directory inputs are searched recursively by default, including files in every descendant directory. When no input, `--text`, or standard input is supplied, `gather` recursively searches the current directory.

Use `--max-depth` to limit traversal. Direct children of an input directory have depth 1, grandchildren have depth 2, and so on. A depth of 0 processes no directory descendants but does not exclude explicitly supplied files.

```sh
# Search the complete directory tree
acorn gather path/to/project

# Search only files directly inside the directory
acorn gather path/to/project --max-depth 1

# Include one nested directory level
acorn gather path/to/project --max-depth 2
```

`--filter` and `--ignore` are applied to the paths found within the selected depth.

## Other inputs

```sh
acorn gather report.docx
acorn gather --text "doi:10.1234/example hdl:10013/epic.10033 RRID:SCR_012345"
printf 'https://ror.org/01qz5mb56' | acorn gather
```

Non-empty standard input is gathered automatically and can be combined with positional inputs. arXiv identifiers may use modern or legacy `arXiv:` forms or `arxiv.org/abs/` and `/pdf/` URLs. ISNI and ORCID have the same number shape, so discovery requires an explicit `ISNI` or `ORCID` label or the corresponding registry URL; an unlabeled compatible value is not guessed. RRIDs require an explicit `RRID:` label or an approved `n2t.net` or SciCrunch resolver URL; an unlabeled registry payload is not discovered. Generic [URNs](../../concepts/urn.md) are discovered by RFC 8141 syntax; a more specific parser wins, so `urn:isbn:...` is reported once as an ISBN. Remote URLs require network access. Global `--offline` mode rejects remote input and cannot be combined with `--resolve`.

## Extract fields from web pages

Use `--scrape` with one or more `--selector FIELD=CSS` mappings to copy specific values from HTML pages into research activity fields. Every input must be an `http` or `https` page URL.

```sh
acorn gather https://example.org/project --scrape \
  --selector "title=h1" \
  --selector "sections.mission=.project-summary" \
  --selector "sections.impact=#impact li" \
  --require sections.mission
```

| Option | Purpose |
|---|---|
| `--selector FIELD=CSS` | Map a field to a CSS selector. Repeat it for other fields; each field accepts one mapping. The text before the first `=` is the field, so CSS may contain `=` and `:`. |
| `--attribute FIELD=NAME` | Read an HTML attribute instead of the element's text, such as `--selector "title=meta[name='citation_title']" --attribute "title=content"`. |
| `--require FIELD` | Fail when the selector finds no value. Other fields are optional. |

The supported fields are `title`, `subtitle`, `sections.achievement`, `sections.approach`, `sections.capabilities`, `sections.challenge`, `sections.impact`, and `sections.mission`. `title`, `subtitle`, `sections.challenge`, and `sections.mission` hold one value, so a selector that matches several different values is rejected rather than guessed. The other fields keep every distinct match in page order. Whitespace is normalized, and each value must satisfy the same rules that `acorn check` applies to research activity data.

ACORN reads the HTML that the server returns. It does not run scripts, follow links in the page, or sign in. Field names and selectors are checked before any request. One command accepts up to 64 pages of 8 MiB each. Every request allows 30 seconds, 5 redirects, and 2 retries, sends no credentials, accepts only UTF-8 HTML or XHTML, and refuses private network addresses. If one page cannot be fetched, the command fails and reports nothing. A page whose values are ambiguous or invalid fails on its own; the other pages are still reported.

The report lists each extracted value beside the identifiers found on the same page. JSON and YAML reports add an `extractions` entry for each page with the assembled `data`, the selector and match behind each value, and the page's final URL, content digest, and retrieval time. Unless `--no-local-database` is set, a page with every required field is stored as a [candidate](#research-activity-candidates) identified by its final URL. Gathering an unchanged page again leaves the candidate unchanged.

`--scrape` can be combined with `--resolve`, `--watch`, `--format`, and `--output`. It cannot be combined with `--raw`, `--text`, `--enrich`, `--osti`, `--merge-request`, `--standard`, or file filters, and it does not read standard input.

### Propose missing fields with a model

Add `--inference` to ask a model about required fields that the selectors left empty. No model is called without this option.

```sh
acorn gather https://example.org/project --scrape \
  --selector "title=h1" \
  --selector "sections.mission=.project-summary" \
  --require sections.mission \
  --inference ollama --model llama3.2
```

With `--scrape`, `--inference` accepts `ollama`, `openai` or `acp` and requires at least one `--require` field. `ollama` and `openai` also require `--model`. `acp` asks a [coding agent on this computer](format.md#ask-a-model-about-empty-fields), which you choose with `--agent`. `--base-url`, `--endpoint-mode`, and `--timeout` work as they do for [`acorn infer`](infer.md). The readable text of each incomplete page is sent to that provider, so use a local model for pages that must not leave your machine.

A page is sent only when it was extracted successfully and still lacks a required value. The model sees only the missing fields. Its answer cannot replace an extracted value, and each proposal must pass the same field rules. Accepted proposals appear with the status `proposed`; JSON and YAML reports record the provider, model, prompt revision, parameters, and request and response fingerprints. Proposals are never saved to the local database, and neither is the page that needed them. If the provider fails or a proposal is rejected, the field stays unresolved, the extracted values are kept, and the command fails.

With `--watch`, answers are kept in memory until you stop watching. An unchanged page reuses its answer; a change to the page, fields, model, prompt, or settings sends a new request.

## Enrich RAD inputs

Use `--enrich` to enrich valid RAD inputs in memory before identifier discovery. It runs the same vocabularies and providers as [`format --enrich`](format.md), always all of them, but does not rewrite source files. With `--raw --enrich`, enriched RAD candidates are emitted as JSON Lines for downstream processing.

ACORN shows what it added to each research activity, what conflicts, which lookups failed and which text fields are still empty. The text appears before a console report, or on the screen when `--output` writes the report to a file. Raw, JSON and YAML output to standard output leave it out. Add `--report <PATH>` to write the same result to a JSON file with any output. It replaces the report of an earlier run, but never a file that the command reads, the `--output` file or the local database. A failed lookup still makes the command fail, after the other results are reported.

To get proposals for the empty text fields, add `--inference` and an `--evidence` document. The [rules](format.md#ask-a-model-about-empty-fields) are the same as for `format`. Gather never saves a proposal: it is not in the JSON Lines, the gather report or the local database. Use `format --interactive` to accept one. Output that cannot show proposals needs `--report`. With `--watch`, a change to the evidence document gathers again.

`--enrich` and `--resolve` operate at different stages: enrichment augments RAD documents before discovery, while resolution looks up identifiers discovered from any supported input. See [Metadata enrichment](../../concepts/enrichment.md) for provider configuration and the broader workflow.

```sh
acorn gather path/to/project --enrich
acorn gather path/to/project --raw --enrich --report found.json > enriched.jsonl
acorn gather path/to/project/index.json --enrich --inference ollama --model gemma3 --evidence notes.pdf
acorn gather report.docx --resolve
acorn gather --text "ISNI: 0000 0004 9229 9539" --raw --resolve
acorn gather --osti projects "ACORN" --fuzzy relaxed
```

## Watch mode

Use the global `--watch` flag to run immediately and gather again only when effective source content changes:

```sh
acorn --watch gather path/to/project
acorn gather --watch --watch-mode poll https://example.org/report.json
acorn gather --watch --osti projects "ACORN"
```

`--watch-mode auto` uses native filesystem notifications for local-only inputs and polling for HTTP(S), resolved identifiers, DOE CODE searches, and merge-request selections. Use `--watch-mode poll` for network-mounted paths or environments where native events are unreliable. `--poll-interval` (`-p`) accepts durations such as `500ms` or `5s`. Press `q` or `Ctrl+C` to stop watching. Standard input cannot be replayed and is therefore rejected in watch mode; repeated `--text` values remain static inputs.

## Output formats

Gather supports `console`, `json`, `markdown`, and `yaml` output. When `--format` is omitted, an interactive terminal receives a table containing only discoveries and remote provider matches; piped or file output uses JSON. Resolution checks are rendered separately using the same detailed format as `acorn check`. Use `--terse` to render compact checks without the discovery table. Warning and error states are visible by default, while `-vv` also shows informational transitions such as `found`, `resolved`, `created`, `enriched`, and `unchanged`.

Use `--raw` to print only the normalized identifiers, one per line, for piping to another command. Raw stdout remains machine-readable: check diagnostics are suppressed unless `-v` is present, and verbose diagnostics are written to stderr without a table. With `--raw --resolve`, arXiv and DOI lines become citations, ISNI lines become `Public Name (https://isni.org/isni/...)`, and ORCID lines become `Given Family (https://orcid.org/...)`; other PID types retain their normalized form. An ISNI response without a usable public name uses its canonical URL. Use `--citation-format` to select `apa`, `chicago`, `harvard`, `ieee`, `mla`, or `vancouver`. The CLI option takes precedence over `ACORN_CITATION_FORMAT`, and the default is IEEE. Unsupported environment values produce a warning and use IEEE; unsupported CLI values are rejected. Use `-q` or `--quiet` to suppress output.

```sh
acorn gather report.docx --format console
acorn gather report.docx --format yaml --output discoveries.yaml
acorn gather report.docx --terse
acorn gather report.docx --raw | sort -u
acorn gather report.docx --raw --resolve --citation-format apa
```

Resolved raw output remains machine-readable: successful values use one line each. Load or resolution failures retain a nonzero exit status; they are silent by default and are rendered to stderr when verbosity is enabled. A DOI without the selected citation style and an ORCID without public given/family or credit-name data falls back to its normalized identifier. ISNI resolution queries the public registry once per unique normalized value, preserves the typed registry record as provenance, and leaves the local ISNI intact when the registry is unavailable, malformed, ambiguous, or has no assigned match. An assigned ISNI record confirms registry status only; it does not establish legal identity, ownership, affiliation, or a project relationship.

## Research activity candidates

Unless global `--no-local-database` is set, ordinary gather appends every discovered identifier to discovery history and persists project-like discoveries as evolving research activity candidates. arXiv, DOI, RAiD, ISBN, patent, and ARK values can independently identify a candidate. arXiv revisions retain their versioned evidence but match the same unversioned candidate. Handle, ISNI, ORCID, ROR, PIDINST, RRID, generic URNs, unknown identifiers, and arbitrary URLs remain in the report and discovery history but do not create or merge candidates by themselves. `--resolve` reports generic URNs as unsupported and never sends them over the network. Unstructured Handle discovery requires an explicit `hdl:` label or `hdl.handle.net` URL.

See the [persistent identifier lifecycle](../../concepts/persistent-identifiers.md) for how ACORN finds, parses, validates, normalizes, classifies, and persists this evidence.

Candidates merge only when they share an exact normalized project identity. A new identity creates a row with a portable NanoID; one matching row gains missing fields and unique array values; repeated evidence is unchanged. Conflicting populated fields keep their stored value and record the observation as provenance. Evidence matching multiple rows is reported as a conflict without merging those rows.

### Enrichment mapping

Enrichment is additive and evidence-driven. ACORN starts with the identifiers found locally or returned by the selected provider, calls only the resolvers applicable to that entity and URL, and maps explicitly asserted values into candidate fields. Identifiers are normalized before use; arrays are deduplicated; and websites are deduplicated by URL. Keywords and technologies are resolved to canonical values from ACORN's embedded controlled vocabularies, including known aliases. `--fuzzy strict` is the default; `relaxed` lowers the automatic acceptance gates, while `off` disables fuzzy scoring and retains exact and normalized lookup. Values with no accepted vocabulary match are omitted from mapped candidate fields but remain in provider provenance. At database persistence, a new scalar fills an empty field, while a conflict with an existing populated scalar preserves the stored value and records the new observation as provenance. Dates, people, organizations, funding and rights follow the [rules below](#merge-rules-for-typed-fields). Unmapped values are not coerced into unrelated fields. Failure of an optional ORCID, GitHub, or GitLab lookup leaves the original provider result intact.

| Source and trigger | Candidate mapping | Guardrails |
|---|---|---|
| CiteAs for a DOI found with `--resolve` | DOI, title, canonical project URL, and categories to `meta.keywords` | Empty title and URL values are ignored. |
| CiteAs for an arXiv identifier found with `--resolve` | arXiv ID, any returned DOI, title, canonical project URL, and categories to `meta.keywords` | Resolution uses the canonical arXiv abstract URL; empty title and URL values are ignored. |
| Handle proxy record found with `--resolve` | Normalized Handle to `meta.pid`; direct HTTP(S) `URL` string values to `meta.websites` | The Handle is supporting evidence for a project identifier found in the same source and never creates or merges a candidate independently. The complete record remains provenance; `10320/loc` and non-string values are not interpreted. |
| RAiD metadata found with `--resolve` | Primary title, primary or brief description to `notes`, supported alternate identifiers, alternate URLs to `meta.websites`, organization RORs, names and dated roles to `meta.organizations`, activity start and end to `meta.typedDates`, credited people and their dated roles to `meta.contributors`, subject keywords to `meta.keywords`, normalized related RAiDs to `meta.related`, and one explicitly flagged contact to `contact` | A primary title is preferred, with the first non-empty title as fallback. Organization names are added only through the role-aware ROR mapping described below. A contributor is never inferred to be the contact; if zero or multiple distinct contributors are flagged as contacts, no singular contact is selected. A RAiD holds no personal names, so a person is added only when `--resolve` also finds the name for their ORCID or ISNI in the same input. A start or end that is only a year or month is left out. The access condition, and the dates on which the RAiD was registered and updated, describe the registry record, so they stay in provenance. |
| DOE CODE project search | `osti-project:<code_id>` identity, DOI, title, description to `notes`, repository and related links to `meta.websites`, sponsor names and their primary awards to `meta.funders`, research, contributing, and developing organization names to `meta.partners`, developers and contributors to `meta.contributors`, and the release date to `meta.typedDates` as `Issued` | A role is added only for a person with a valid ORCID. Roles of other people, affiliation names, incomplete dates and awards without a sponsor name stay in provenance. DOE CODE people and organization results remain report-only. |
| `--lab` with a DOE CODE project search | The selected laboratory's canonical ROR to `meta.organizations` | The ROR must match the laboratory entry in ACORN's embedded partner or sponsor vocabulary. |
| ORCID on a DOE CODE person result | Preferred display name, ORCID, public email when DOE CODE has none, and the union of public institutions and existing affiliations | Applies only to a valid ORCID on a person result and does not create a research activity candidate. |
| GitHub or GitLab repository on a project candidate | Provider-reported programming language names to `meta.technology` | ACORN checks the canonical URL and additional repository websites. GitHub requires an overt `github.com` repository URL. GitLab requires the configured GitLab domain and credentials. |

A drafted record keeps its own DOIs, ARKs, Handles, and SWHIDs in `meta.pid`. Papers, books, patents, and RRIDs go in `meta.related`.

RAiD organization classification is driven by the explicit organization role, not by the organization's name. `Funder` maps to `meta.funders`; lead or other research organization, partner, contractor, facility, and other organization roles map to `meta.partners`. An organization carrying both funder and non-funder roles is represented in both lists. A single roleless organization is treated as the default lead organization and therefore as a partner; roleless entries in a multi-organization record are not classified. ACORN resolves a display name only when the ROR exists in its embedded sponsor or partner vocabulary. Otherwise, the normalized ROR remains in `meta.organizations` without an invented name.

### Merge rules for typed fields

ACORN decides whether two entries describe the same thing before it merges them.

| Field | Entries are the same when |
|---|---|
| `typedDates` | The `dateType` matches. `Collected`, `Coverage` and `Valid` dates also need the same time, and `Other` dates the same time and `information`. |
| `contributors`, `organizations`, `funders` | They share an identifier. Without a shared identifier, the names match and neither entry has a different identifier of the same type. For people, `Doe, Jane` matches `Jane Doe`. |
| `roles` | The role name matches and neither period ends before the other starts. |
| `awards` | The award number or DOI matches. DOE contract numbers match with or without a leading `DE-`. |
| `rights` | The license ID, URI or statement matches, or both state an access condition. An SPDX license page counts as its license ID. |

- Names, award numbers and license IDs match in any letter case, dates match by instant or, when the provider gives only a day, by calendar day, and identifiers match in any accepted spelling.
- A matching entry gains missing details and keeps the values it has. Each value that differs is added to provenance as a `field-conflict` with its `path`, the `existing` value and the `observed` value.
- A date, role, award or right that conflicts takes nothing from the new evidence, so a stored start date never gets the note of a different one.
- A second license does not join a stored one. It is recorded as a conflict, and so is an award that the record credits to a different funder.
- A name that matches several stored people or organizations is recorded as a conflict and changes none of them.
- Gathering the same evidence again changes nothing.

RAiD evidence in provenance has a `losses` list that names each value ACORN left out or changed, with the reason.

The [persistent identifier lifecycle](../../concepts/persistent-identifiers.md#6-resolve-and-enrich-optional-metadata) describes field precedence, identity matching, CFF intake, and provenance in more detail. JSON and YAML reports include each persisted candidate's `iid` and `action`, plus `created`, `enriched`, `unchanged`, and `conflicts` totals under `summary.candidates`.

```sh
# Discover identifiers without writing discovery history or candidates
acorn --no-local-database gather --text "doi:10.1234/example" --format json

# Resolve supported metadata and create or enrich candidates
acorn gather report.docx --resolve --format yaml
acorn gather report.docx --raw --resolve
```

Candidates are internal evolving records. Database-backed candidate export and completeness scoring are not currently available.

## DOE CODE searches

Use `--osti` to search DOE CODE for projects or to aggregate credited people and organizations from matching projects.

```sh
acorn gather --osti projects "ACORN"
acorn gather --osti people https://orcid.org/0000-0002-2057-9115
acorn gather --osti projects --organization ORNL --organization-role site-owner
acorn gather --osti organizations ORNL --all --format json
acorn gather --osti projects --lab ORNL --all
```

`--lab` restricts results to projects submitted by one of DOE's 17 national laboratories. Laboratory acronyms are case-insensitive. It sets the organization role to `site-owner` and cannot be combined with `--organization` or `--organization-role`. Each persisted project candidate is enriched with the laboratory's canonical ROR from ACORN's partner and sponsor vocabularies.

DOE CODE searches return one page by default. `--limit` controls the upstream page size, `--offset` selects a later page, and `--all` retrieves every page sequentially. DOI and ORCID resolver URLs are normalized to the bare identifier expected by DOE CODE. `--organization-role` can restrict organization matching to `site-owner`, `research`, `sponsor`, `contributor`, or `developer`; the default matches any credited role.

Project matches create or enrich candidates using the DOE CODE project ID and DOI when available. Gather retains the project title and description, repository and related websites, sponsoring organizations, and research, contributing, and developing partner organizations. When the repository overtly uses `github.com`, gather queries the GitHub API for programming languages. A repository on the configured GitLab domain receives equivalent enrichment when GitLab credentials are available. Language names are recorded in `meta.technology`.

With `--resolve`, people searches enrich valid ORCID matches with the preferred name, public email, and institution data returned by the ORCID API; project repository links are checked and enriched with provider-reported languages when available. Canonical and additional provider links are also checked for liveness during this optional online stage. A failed lookup retains the original provider data. People and organization searches are report-only. Global `--no-local-database` keeps all DOE CODE results report-only.

OSTI mode treats positional inputs and `--text` values as direct queries rather than files or URLs. It requires network access and is incompatible with file filtering, merge-request gathering, and schema analysis options. With `--resolve`, project DOIs and person ORCIDs use the same raw rendering and structured resolution metadata as local discoveries.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Validate a gathered candidate with <a href="check.md">Check</a>.</p>
