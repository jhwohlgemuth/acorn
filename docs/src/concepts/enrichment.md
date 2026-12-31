# Metadata enrichment

ACORN enrichment uses trusted metadata services to fill gaps in research activity data (RAD). It is additive: populated values are preserved, arrays are deduplicated, ambiguous identity matches are left unchanged, and provider failures do not discard successful results from earlier providers.

Enrichment is opt-in because it performs network requests and may add externally asserted metadata. Preview changes before writing when possible:

```sh
acorn format path/to/project/index.json --enrich --dry-run
acorn format path/to/project/index.json --enrich
```

Global `--offline` mode cannot be combined with enrichment. For a configured bucket, download or copy its files locally before running the enrichment workflow; enrichment does not enumerate bucket configuration.

## What runs, and in what order

Enrichment first does everything that needs no model:

1. ACORN matches keywords, technologies, partners, funders and organizations to its built-in vocabularies. This step uses no network.
2. The selected [providers](#providers) run one after another. Each one sees the result of the one before.
3. When a provider changed the record, the vocabularies run again so that added terms use the same notation.
4. ACORN checks the record and lists the text fields that are still empty.
5. Only then, and only if you ask for it, [a model proposes text](#proposals-from-a-model) for those fields.

The same record, options and provider answers always give the same result, apart from the model's proposals. The result shows:

| Part | What it tells you |
|---|---|
| Added or changed | Each field that changed, with the step that changed it |
| Conflicts | Values that differ from yours. Yours stay |
| Not used | Results that were dropped because they would replace a value |
| Failed lookups | Services that did not answer. Results from the others are kept |
| Choices | Fields with several candidates, for you to decide |
| Still empty | Text fields without a value |
| Proposals | Text from a model, with the passage behind it |
| Next steps | What you can do about each of the above |

`format --enrich` and `gather --enrich` print this result, and `--report` writes it to a JSON file. **Enrich metadata** in ACORN Desktop shows the same parts. The report also names the version of each step and a digest of the input. It holds no credentials. The [capability contract](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-lib/src/io/enrichment/capability-contract.md) defines every step and outcome.

### What each command changes

| Command | Your file | Proposals |
|---|---|---|
| `format --enrich` | Gets what the vocabularies and providers found | Shown, never saved |
| `format --enrich --interactive` | The same, plus each proposal that you accept | One question each |
| `format --enrich --dry-run` | Unchanged | Shown |
| `gather --enrich` | Unchanged | Shown, never saved |
| Desktop, **Enrich metadata** | Unchanged. You add or save a copy | One switch each, off at first |

## Providers

Without `--provider`, `acorn format --enrich` runs every provider in this deterministic order: OSTI, OpenAlex, CiteAs, ORCID, then ROR. Use repeated or comma-delimited `--provider` values to select a subset:

```sh
acorn format index.json --enrich --provider openalex,citeas
acorn format index.json --enrich --provider orcid --provider ror
```

Provider names are case-insensitive.

| Provider | When it applies | Data it can add | Environment variables |
|---|---|---|---|
| OSTI | `meta.identifier` is `osti-<code>` or the RAD has a DOI | A missing subtitle, the DOI, the release date, credited people with their ORCIDs and roles, and sponsors with award numbers | None |
| OpenAlex | The RAD has one or more DOIs | Structured research outputs: OpenAlex ID, DOI, title, type, publication date, contributors and affiliations, funding, locations, keywords, and access metadata | `OPENALEX_API_KEY` is optional but recommended. `OPENALEX_API_HOST` optionally overrides `api.openalex.org`. |
| CiteAs | A DOI is not already represented in `meta.outputs` | A basic research output with identifier, DOI, title, type, publication year, and CiteAs URL | `CITEAS_API_TOKEN` is optional. `CITEAS_SERVER_HOST` optionally overrides `api.citeas.org`. |
| ORCID | The contact has complete names but no identifier, or an identifier with a missing given or family name | An ORCID for one unambiguous exact name match, or missing names from an exact ORCID profile | `ORCID_API_TOKEN` is optional. `ORCID_SERVER_HOST` optionally overrides `pub.orcid.org`. |
| ROR | No entry in `meta.organizations` has a ROR and the contact has an affiliation or organization | A ROR for one unambiguous active organization match | `ROR_API_TOKEN` is optional. `ROR_SERVER_HOST` optionally overrides `api.ror.org`. |

The public defaults work without provider environment variables. Tokens are sent only when configured. Host overrides are mainly useful for proxies, compatible deployments, and tests.

In the default order, OpenAlex supplies the richer scholarly-output record and CiteAs acts as a fallback when OpenAlex does not produce an output for a DOI. `gather --enrich` always uses the complete default provider sequence; provider selection is available on `format --enrich`.

```env
# Recommended for OpenAlex usage
OPENALEX_API_KEY=replace-with-your-key

# Optional public-API tokens
CITEAS_API_TOKEN=replace-with-your-token
ORCID_API_TOKEN=replace-with-your-token
ROR_API_TOKEN=replace-with-your-token
```

Do not commit secrets in `.env` files. Environment variables set by the shell take effect through the same provider configuration.

## Matching and conflict safeguards

OSTI looks up a record by its `osti-<code>` identifier, or by DOI. When your record and the DOE CODE record both have a DOI, they must have one in common. Otherwise nothing is added, and a record found by its code is reported as a conflict. Its dates, people and awards follow the [merge rules](../cli-reference/commands/gather.md#merge-rules-for-typed-fields) that `acorn gather` uses: your values stay, a matching entry gains missing details, and a person or award that the record lacks is added. Each value that differs is reported as a conflict. Use `--dry-run` to see the result before anything is written.

OpenAlex merges missing metadata into an existing output with the same normalized DOI. CiteAs adds an output only when that DOI is not already represented. Existing non-empty scalar values and non-empty collections win over provider candidates.

ORCID identifier discovery requires an exact normalized given-name and family-name match. After OSTI has added or completed people in `meta.contributors`, ACORN no longer looks up contributors of that record by name, because a name alone could match a stranger. To look up your own contributors first, run `--provider orcid` before OSTI. When several records match, ACORN uses the contact email or organization to disambiguate; otherwise it reports a conflict and leaves the identifier unchanged. When an identifier is already present, ACORN uses its exact profile to fill only blank given or family names; populated local names are preserved, and the public credit name is not split or inferred. ROR similarly requires an exact active display name or alias and uses the contact email domain when several organizations match.

When a provider changes `title`, `subtitle`, `contact.familyName`, `contact.givenName`, `contact.identifier`, `meta.pid`, `meta.contributors`, `meta.funders`, `meta.organizations`, `meta.outputs`, or `meta.typedDates`, ACORN records the provider, lookup source, and changed field paths in `meta.enrichment`. ORCID provenance uses the identifier for profile-based name enrichment and the full name for identifier discovery. Provider failures are retained and the remaining providers continue. A provider result that would replace one of your values is dropped and reported. Successful changes can therefore be applied even when the command ultimately reports a nonzero status for one or more provider failures.

## Proposals from a model

Enrichment itself never uses a model. When you add `--inference` to `format --enrich` or `gather --enrich`, ACORN asks one model, or one coding agent on your computer, about the text fields that are still empty after every provider has run. The model gets the names of those fields and one document that you choose with `--evidence`, not your record. ACORN drops a proposal that the document does not support, and shows the rest beside the unchanged result. Nothing is saved until you accept it with `format --interactive`, or in **Enrich metadata** in ACORN Desktop. A model that does not answer is not an error: you get the same result as without one. See [Ask a model about empty fields](../cli-reference/commands/format.md#ask-a-model-about-empty-fields).

## How enrichment fits the workflow

The reusable workflow engine follows this shape:

```text
read → check → format → enrich → format → check → link → plan → apply
```

Planning is separated from writing, which lets callers preview a complete change and keeps `--dry-run` non-mutating. The engine is generic over supported metadata standards through ACORN's input/output, validation, serialization, and enrichment traits. The current CLI enrichment mappings target RAD; additional standards can opt in without making the workflow engine schema-specific.

In the command-line workflow:

1. [`gather`](../cli-reference/commands/gather.md) discovers identifiers and candidate evidence from documents, URLs, and text. `--resolve` resolves discovered identifiers, while `--enrich` enriches valid RAD inputs in memory before discovery. Gather never rewrites those source files.
2. [`check`](../cli-reference/commands/check.md) validates the RAD structure and content.
3. [`format --enrich`](../cli-reference/commands/format.md) normalizes the local RAD, runs the selected providers, normalizes the enriched result, previews or applies the combined change, and records enrichment provenance.
4. [`link`](../cli-reference/commands/link.md) and [`export`](../cli-reference/commands/export.md) create linked or presentation artifacts from the maintained RAD.

A review-oriented sequence is:

```sh
acorn gather path/to/project --resolve
acorn check path/to/project/index.json
acorn format path/to/project/index.json --enrich --dry-run
acorn format path/to/project/index.json --enrich
acorn check path/to/project/index.json
```

Use `gather --raw --enrich` when a pipeline needs enriched RAD candidates as JSON Lines without modifying inputs. Use `format --enrich` when the maintained local RAD itself should be updated.

A provider lookup is evidence of discovery, not of authorship or identifier ownership. The [RADS v1 ontology](rads-ontology.md#which-provider-found-an-event-and-when) models that boundary with `DiscoveryEvidence`. Local, offline reasoning suggestions that a reviewer must approve before any write are planned.
