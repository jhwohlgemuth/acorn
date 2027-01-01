# ✅ Check
<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Validate research metadata structure, links, FAIR evidence, and prose with <code>acorn check &lt;PATH&gt;</code>.</p>
</blockquote>

## Example Use
```sh
# Check a specific research activity index
acorn check path/to/project/index.json

# Check Markdown research activity data
acorn check path/to/project/index.md

# Check ZON research activity data
acorn check path/to/project/index.zonf

# Check a Citation File Format file
acorn check path/to/project/CITATION.cff

# Check Dublin Core in any supported RDF syntax
acorn check path/to/metadata.jsonld
acorn check path/to/metadata.rdf
acorn check path/to/metadata.ttl

# Check a KitOps authoring file or resolved ModelKit configuration
acorn check path/to/model/Kitfile
acorn check path/to/model/modelkit.json

# Check a remote OCI model artifact
acorn check oci://registry.example.org/models/qwen:latest

# Validate canonical or custom ACRE configuration
acorn check path/to/project/.acorn.jsonc
acorn check path/to/project/settings.yaml --standard acre
acorn check path/to/project/.acorn.ron
acorn check path/to/project/settings.ron --standard acre
printf '{"schemaVersion":"2.0.0"}' | acorn check --format ron --standard acre

# Check prose, readability, and links extracted from a PDF
acorn check path/to/report.pdf

# Check all research activity data in a directory
acorn check path/to/project/

# Check a remote document
acorn check https://example.org/project.json

# Check text from standard input
printf 'Text to check' | acorn check

# Check text copied to the system clipboard
acorn check --paste

# Force clipboard content to YAML and validate it as RAD
acorn check --paste --format yaml --standard rads
```

HTTP and HTTPS inputs are downloaded to a temporary file and checked using content-based format detection, with the URL extension as a fallback. This supports extensionless PDF URLs. Remote inputs require network access and are rejected in global `--offline` mode.

## Computation complexity

Checking a complete Research Activity document validates every `aspect.computation[*].stages[*].complexity.bounds[*]` time or space expression. Syntax errors, undeclared names when a `variables` map is present, empty bounds, and repeated time or space resources retain the existing schema-check category and appear at the nested metadata path. For example:

```sh
acorn check path/to/project/index.json --output json
```

The JSON check envelope reports unsuccessful schema findings for invalid bounds; the human output shows the same metadata location. A valid document keeps its authored expressions unchanged. This checks notation and declarations, not whether the claimed algorithmic bound is correct. See [Computation](../../concepts/aspect/computation.md) for the accepted grammar.

## Bounded fix suggestions

`--suggest-fixes` analyzes the input once and sends normalized failing checks to the selected inference backend. Suggestions are reviewable data only; this command never builds or executes a fix plan. ACP through OpenCode is the default. Use `--backend ollama --model MODEL` for a local Ollama server, or `--backend openai --model MODEL` for another OpenAI-compatible endpoint. Use `--output json` for a single object containing normalized checks and the grouped fix report. Suggestion mode cannot be combined with `--watch`, and check failures retain their normal exit status.

ACORN recognizes `.md` and `.markdown` research activity files by their `schema: acorn/research-activity` frontmatter discriminator, in YAML front matter between `---` lines or TOML front matter between `+++` lines. Legacy Markdown previously exported by ACORN is also accepted. Ordinary Markdown remains plain text and is not selected by RAD directory discovery.

## SARIF output

`--output sarif` writes one [SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html) log with a single run for code-scanning tools and CI dashboards:

```sh
acorn check path/to/project/index.json --output sarif > acorn.sarif
```

Standard output contains only the log: status banners and external tool output are suppressed, and errors stay on standard error. The selected checks, `--all`, `--no-fail`, and the exit status are the same as for `--output json`.

- **Results.** A schema check produces one result per validation issue, and a prose check produces one result per Vale finding. Other checks produce one result each. Results follow check order.
- **Rules.** A check's own rule ID, such as `vocabulary.canonical-change`, is kept exactly. Otherwise ACORN derives `acorn.prose.<vale-rule>`, `acorn.schema.<error-code>`, or `acorn.<category>`. Each rule appears once in `tool.driver.rules`, and a result's `ruleIndex` points at it.
- **Levels.** Failed errors and warnings are `fail` results at `error` and `warning` level. Failed suggestions and informational checks are `fail` results at `note` level. Successful checks, shown with `--all`, are `pass` results at level `none`.
- **Locations.** The artifact URI is the reported check path with `/` separators; absolute paths become `file://` URIs. A metadata path such as `meta.identifier` is a logical location. A physical region is included only when the finding resolves to one place in the source. Lines and columns are one-based and count Unicode code points (`columnKind: unicodeCodePoints`). Extracted text from PDF and other binary documents never receives a region.

SARIF output does not include fix suggestions; `--suggest-fixes --output sarif` fails before analysis starts. Logs contain no command line, environment, working directory, credentials, or source text.

## Controlled-vocabulary checks

For Research Activity Data, prose checks also compare authored values in `meta.keywords`, `meta.technology`, `meta.partners`, `meta.funders[*].name`, `contact.organization`, and `contact.affiliation` with ACORN's embedded vocabularies. The default `--fuzzy relaxed` profile reports high-precision relaxed-only canonical changes as warnings. Use strict matching or disable these findings without disabling other prose checks:

```sh
acorn check activity.json --fuzzy strict --all
acorn check activity.json --fuzzy off
acorn check activity.json --fuzzy relaxed --output json
```

The three modes retain the same exact lookup policy:

- `off` emits no vocabulary findings.
- `strict` emits non-failing Info checks for exact alias, identifier, uniquely normalized, and strict fuzzy canonical changes. Info checks follow the existing `--all` visibility rule.
- `relaxed` emits the same Info checks and Warning checks for changes accepted only by the relaxed profile. Ambiguous and resource-limited evaluations are Warnings in both active modes.

Warnings use the normal check failure rules, so they are visible by default and produce the usual nonzero result unless `--no-fail` is selected. Unmatched and invalid values do not produce vocabulary findings; schema and other prose rules still apply.

The stable rule IDs are `vocabulary.canonical-change`, `vocabulary.relaxed-match`, `vocabulary.ambiguous`, and `vocabulary.resource-limited`. Human output names replacements or bounded ambiguity candidates without displaying numeric scores. JSON and YAML output attach a versioned `vocabulary_advisory` with the original value, source locator, effective mode, vocabulary and policy revisions, completeness, method and algorithm variant, similarity evidence, and up to three candidates.

When `--suggest-fixes` is enabled, a complete and unambiguous accepted result becomes a deterministic `safe-automatic` replacement generated by ACORN. The inference backend cannot alter that replacement. Ambiguous and resource-limited findings are context only and do not receive document-change proposals.

## Checking text from standard input or the clipboard

When no file, directory, Git selector, filter, or ignore pattern is supplied, `acorn check` reads non-empty piped standard input automatically. Use `--paste` to read text from the system clipboard instead. ACORN infers JSON, JSONC, RAD Markdown, RAD YAML, RAD TOML, and ZON; other content is checked as plain text.

Use `--format` to override inference with `cff`, `json`, `jsonc`, `jsonld`, `markdown`, `rdfxml`, `ron`, `text`, `toml`, `turtle`, `yaml`, or `zon`. Combine it with `--standard` to select the schema or analyzer independently:

```sh
cat metadata.jsonc | acorn check --format jsonc --standard datacite
acorn check --paste --format cff --standard cff
printf '# Notes\n\nText to check.' | acorn check --format markdown --standard text
cat activity.zonf | acorn check --format zon --standard rads
cat settings.yaml | acorn check --format yaml --standard acre
cat metadata.ttl | acorn check --format turtle --standard dcmi
```

The aliases `json-ld`, `md`, `rdf-xml`, `ttl`, `txt`, `yml`, and `zonf` are accepted. `--format` applies only to piped standard input and clipboard content and conflicts with filesystem, Git, filter, and merge-request selectors. The option selects the input serialization only; check reports retain their existing output formats.

An explicit filesystem selection or `--paste` takes precedence over piped standard input. Empty implicit standard input preserves the existing behavior of checking the current directory. Clipboard input must contain non-whitespace text, and clipboard or standard-input checks cannot be combined with `--watch`.

Application Configuration for Research Enablement is auto-detected only for the exact filenames `.acorn.json`, `.acorn.jsonc`, `.acorn.yaml`, `.acorn.yml`, `.acorn.ron`, and `.acorn.toml`. Use `--standard acre` for custom filenames, standard input, or clipboard content. ACRE runs schema validation only; prose, readability, link, FAIR, quality, and crosswalk checks are not applicable.

## Checking Dublin Core

ACORN accepts its native normalized graph JSON, compact or expanded JSON-LD, RDF/XML, and Turtle. The standard names `dcmi` and `dublin-core` are equivalent. Files ending in `.jsonld`, `.rdf`, `.rdfxml`, or `.ttl` are detected by syntax and extension; use `--standard dcmi` when ordinary `.json` contains the native graph form.

Dublin Core checks validate absolute term and resource IRIs, language tags, registered DCMI syntax, blank-node structure, and literal datatype rules. Prose and readability use `title`, `alternative`, `description`, `abstract`, `tableOfContents`, and `subject` literals. Link checks visit IRI-valued objects unless offline mode or `--disable-website-checks` suppresses them. FAIR assessment projects the graph into the common evidence model. Quality suggestions report declared DCMI domain or range guidance without treating that guidance as a schema error.

ACORN rejects remote JSON-LD contexts, relative IRIs, RDF-star quoted triples, and named graphs. This keeps decoding local and deterministic. Unknown absolute extension predicates and their values are preserved.

## Checking OCI model artifacts

An explicit `oci://registry/repository:tag` or `oci://registry/repository@sha256:...` source selects the OCI model-artifact profile automatically. `--standard oci` is accepted but optional for these sources. A conflicting standard is rejected.

OCI checks resolve a tag to an immutable digest and inspect the registry descriptor, one unambiguous index child when present, the manifest, and a ModelKit or ModelPack configuration blob when required. Schema findings cover malformed references and distribution structures. Quality findings cover the supported artifact convention and declared model inventory. Use `--all` to display the resolved digest, package format, and selected or ignored layer counts.

The check is deliberately manifest-level. It does not transfer model-weight layers, inspect GGUF bytes, create an installation destination, verify signatures or attestations, or establish publisher identity. Deep layer verification remains part of model materialization. OCI checks require ORAS and network access; `--offline` rejects the target before invoking ORAS.

OCI sources cannot be combined with clipboard or standard-input content, local or HTTP paths, Git revision selectors, merge-request selection, watch mode, filters, configured workflow hooks, or fix suggestions. Only schema and quality categories apply, so selecting OCI does not install or synchronize Vale.

## Checking Kitfiles and ModelKits

ACORN recognizes files named `Kitfile` as KitOps authoring YAML and resolved ModelKit JSON by its layer identity fields. A file named `modelkit.json` is treated as a ModelKit even when malformed, so validation errors use the correct schema. Directory and Git-change discovery include `Kitfile` alongside supported JSON files.

Kitfile and ModelKit checks reject unknown fields, duplicate keys, empty content placeholders, blank content paths, invalid path kinds, path collisions, malformed layer digests, and other modeled-value errors. Resolved ModelKit JSON must include a compressed `digest` for every local layer. An uncompressed `diffId` remains optional, but missing values are reported as quality warnings because ACORN cannot verify uncompressed layer integrity without them.

For an authoring `Kitfile`, quality checks also verify that every local content path exists, cannot traverse or resolve outside the Kitfile directory, and is ready to package. Referenced `.mcpb` files must be valid ZIP archives with a root `manifest.json`, required manifest identity and server fields, and an in-archive `server.entry_point`. Remote model and dataset references are not treated as local files.

Compatibility conditions remain warnings rather than schema errors: an unrecognized `manifestVersion`, a `remoteHash` ignored for a ModelKit dataset reference, and missing resolved `diffId` values. A standalone `modelkit.json` does not contain its OCI manifest, so `acorn check` can validate its structure and layer identity fields but cannot cross-check its config or layer descriptors against a registry manifest. ACORN performs those descriptor checks when downloading a ModelKit artifact.

Use `--standard kitfile` or `--standard modelkit` when a file uses an unconventional name or its content is too malformed for automatic detection. Use `--skip quality` to run format and schema validation without package-readiness or compatibility warnings.

## Checking PDF documents

PDF files are discovered in directories and Git changes and are automatically analyzed as document text. ACORN extracts each text-bearing page once, caches the result for the duration of the process, and applies prose, readability, link, and extraction-quality checks. Diagnostics rendered against extracted text include the original one-based PDF page number when the matched text can be located.

Prose diagnostic line and column coordinates refer to the complete source file, not the subset of prose sent to the analyzer. For converted binary documents, coordinates refer to the complete extracted Markdown. When ACORN cannot map a finding to one unambiguous source location, it reports the finding without a line number.

The `document` standard can also be selected explicitly. The previous `docx` name and `pdf` are retained as aliases:

```sh
acorn check report.pdf --standard document
```

PDF extraction is limited to 100 MiB and 1,000 pages. Encrypted, malformed, and wholly image-based PDFs fail with a specific diagnostic. OCR is not bundled; when only some pages require OCR, ACORN checks the extractable pages and reports the skipped page numbers as quality warnings. Filenames are matched case-insensitively, including `.PDF`.

## Watch mode

Use the global `--watch` flag to run immediately and repeat the check whenever the effective input changes:

```sh
acorn --watch check path/to/project/
acorn check --watch --watch-mode poll https://example.org/project.json
```

`--watch-mode auto` uses native filesystem notifications for local inputs and polling for remote inputs, with polling as a fallback when native notifications fail. Use `--watch-mode poll` for network-mounted paths, containers, WSL-mounted paths, or other filesystems where native events are unreliable. Configure polling with `--poll-interval` (`-p`), such as `--poll-interval 5s`. Press `q` or `Ctrl+C` to stop watching.

Before checking, ACORN synchronizes the extensions used by the selected prose analyzer and tries up to three times when synchronization fails. Both one-shot and watch-mode checks use the configured `--poll-interval` between attempts; it defaults to one second. Watch mode does not repeat synchronization on later file changes. If all attempts fail, the check exits; use `--ignore-sync-failure` to let watch mode continue with locally available analyzer extensions instead. Use `--skip prose` to skip prose analyzer synchronization and analysis entirely.

## Checking `CITATION.cff`

ACORN recognizes a directly supplied `.cff` file as [Citation File Format (CFF)](https://citation-file-format.github.io/) data. You do not need to select the standard explicitly:

```sh
acorn check ./CITATION.cff
```

Use `--standard cff` when CFF data is stored with a `.yaml` or `.json` extension:

```sh
acorn check ./citation.yaml --standard cff
```

For CFF input, ACORN checks:

- **Schema**: Parses the YAML or JSON, rejects unknown fields, and validates modeled values such as dates, DOIs, URLs, identifiers, licenses, and nested author or reference data.
- **Prose and readability**: Analyzes the `title`, `abstract`, and `message` text.
- **Links**: Checks repository, license, landing-page, DOI, URL identifier, and reference links.

Link checks require network access. Use `acorn --offline check ./CITATION.cff` or `--disable-website-checks` to skip them.

> [!NOTE]
> Directory and Git-change discovery selects RAD `.json`, `.jsonc`, `.yaml`, `.yml`, `.md`, and `.zonf` files, but not `.cff` or `.toml` files. Pass each `CITATION.cff` or TOML RAD path directly.

## Check categories

The command can validate data against its schema, assess evidence of support for the FAIR principles, analyze prose and readability, check links, find inconsistent or incomplete data, and enforce naming or organization-specific conventions.[^metrics]

FAIR checks evaluate all 41 indicators in the RDA FAIR Data Maturity Model. They report an evidence profile rather than a compliance grade. Native assessment is available for RADS records, DataCite, DCAT, Dublin Core, Huwise, InvenioRDM, and RAiD metadata. See [FAIR evidence assessment](../../concepts/fair-assessment.md) for the evidence states and output contract.

## Customization options
Use command options to select or skip checks and to control when the command exits.

Include `--exit-on-first-error` to stop execution upon encountering the first error.

Bypass verifying the checksum of downloaded artifacts with `--skip-verify-checksum`[^warn]

### Configure Vale

By default, ACORN uses a `vale` executable on `PATH`, reuses an ACORN-managed executable when available, or downloads its pinned Vale release into the platform cache directory. Generated configuration, synchronized styles, and vocabularies are stored alongside the managed installation rather than in the checked project.

Use `--vale-directory <PATH>` to select an existing installation containing `vale` (or `vale.exe` on Windows) and `.vale.ini`. ACORN treats this directory as read-only: it does not download, rewrite configuration, or run `vale sync` there.

In `--offline` mode, ACORN can use a custom, system, or previously cached installation, but it never performs release discovery, downloads, or synchronization. If no installation is available, the command reports how to provide one.

### Skip checks
- `--skip schema` : Skip schema validation checks
- `--skip fair` : Skip FAIR evidence assessment
- `--skip prose` : Skip prose quality checks
- `--skip readability` : Skip readability checks
- `--skip schema,prose` : Skip both schema validation and prose quality checks (this works for any combination of categories)
- `--disable-website-checks` : Disable all website-related checks (link integrity, etc.)

> [!NOTE]
> `--disable-website-checks` is redundant when `acorn --offline` is used for commands that need to be run in offline environments.

### Configure readability
Readability can be configured for desired metric and level by passing options directly to the command line or via a `.env` file. Command line options override `.env` settings.
- `--readability-metric <METRIC>` : Specify which readability metric to use
- Set `READABILITY_METRIC` in your `.env` file to choose the readability metric. Default metric is [`fkgl`](https://docs.rs/acorn-analysis/latest/acorn_analysis/readability/enum.ReadabilityType.html#variant.FKGL) (Flesch-Kincaid Grade Level).
- Set `MAX_ALLOWED_FKGL` in your `.env` file to define the maximum acceptable FKGL score. Each metric has its own corresponding maximum score variable (e.g., `MAX_ALLOWED_ARI` for Automated Readability Index).

#### Example `.env` file
Configure ACORN to use the Coleman-Liau Index (CLI) readability metric with a maximum allowed score of 14.0 ([default value](https://docs.rs/acorn-lib/latest/acorn/util/constants/app/constant.MAX_ALLOWED_CLI.html) is `12.0`):
```env
READABILITY_METRIC=cli
MAX_ALLOWED_CLI=14.0
```

[^metrics]: See the [readability module documentation](https://docs.rs/acorn-analysis/latest/acorn_analysis/readability/enum.ReadabilityType.html) for a full list of available readability metrics.

[^warn]: ⚠️ Skipping checksum verification may expose you to security risks. Use this option with caution.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Normalize a checked record with <a href="format.md">Format</a>.</p>
