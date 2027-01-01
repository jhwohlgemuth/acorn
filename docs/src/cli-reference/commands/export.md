# 📤 Export
<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Turn one RAD source into a shareable artifact with <code>acorn export &lt;PATH&gt; --format &lt;FORMAT&gt;</code>.</p>
</blockquote>

`acorn export` converts one RAD record or a directory of records into formats such as CFF, PDF, PowerPoint, RevealJS, Markdown, JSON, JSON Lines, YAML, or ZON.

Markdown, `.zonf`, `.jsonl`, and `.ndjson` RAD are accepted as inputs for their supported RAD export targets alongside JSON and YAML. Exported Markdown uses YAML frontmatter with `schema: acorn/research-activity`; its generated `## ASPECT` section includes nested data and model details.

The command creates each selected artifact from the same source record, so a project can maintain its data once and regenerate its public outputs when that data changes.

```pikchr
scale = 0.8
Start: circle radius 0.07in fill 0x00662C thickness 0
arrow right 0.653in thick color 0x00662C
JSON: box wid 1.5in ht 0.52in rad 0.08in fill 0xF3F0FF thickness 0
arrow right 0.653in thick color 0x00662C
Export: box wid 0.8in ht 0.52in rad 0.08in fill 0x00662C color 0x00662C
text "Export" color white at Export
arrow right 0.85in thick color 0x00662C
PDF: box wid 1.5in ht 0.52in rad 0.08in fill 0xFCE8E6 thickness 0
arrow right 0.653in thick color 0x00662C
End: circle radius 0.1in fill white thickness 0
circle radius 0.05in fill 0x00662C thickness 0 at End
PPTX: box wid 1.5in ht 0.52in rad 0.08in fill 0xFBE9E2 thickness 0 at PDF+(0,-0.72in)
CFF: box wid 1.5in ht 0.52in rad 0.08in fill 0xE7F3E9 thickness 0 at PDF+(0,-1.44in)
Project: box wid 1.5in ht 0.52in rad 0.08in fill 0xE8F1FB thickness 0 at PDF+(0,-2.16in)
Bag: box wid 1.5in ht 0.52in rad 0.08in fill 0xFFF4D6 thickness 0 at PDF+(0,-2.88in)
YAML: box wid 1.5in ht 0.52in rad 0.08in fill 0xFFF0F0 thickness 0 at JSON+(0,-0.72in)
Markdown: box wid 1.5in ht 0.52in rad 0.08in fill 0xF2F2F2 thickness 0 at JSON+(0,-1.44in)
arrow from Start.e right 0.3265in then down until even with YAML then to YAML.w thick color 0x00662C
arrow from YAML.e right 0.3265in then up until even with Export then to Export.w thick color 0x00662C
arrow from Start.e right 0.3265in then down until even with Markdown then to Markdown.w thick color 0x00662C
arrow from Markdown.e right 0.3265in then up until even with Export then to Export.w thick color 0x00662C
arrow from Export.e right 0.3265in then down until even with PPTX then to PPTX.w thick color 0x00662C
arrow from PPTX.e right 0.3265in then up until even with End then to End.w thick color 0x00662C
arrow from Export.e right 0.3265in then down until even with CFF then to CFF.w thick color 0x00662C
arrow from CFF.e right 0.3265in then up until even with End then to End.w thick color 0x00662C
arrow from Export.e right 0.3265in then down until even with Project then to Project.w thick color 0x00662C
arrow from Project.e right 0.3265in then up until even with End then to End.w thick color 0x00662C
arrow from Export.e right 0.3265in then down until even with Bag then to Bag.w thick color 0x00662C
arrow from Bag.e right 0.3265in then up until even with End then to End.w thick color 0x00662C
```

<div id="export-workflow-logos" data-logo-base="../../_assets/logos" data-pikchr-fit hidden></div>

> [!TIP]
> You can see some export command results by visiting the [ORNL Research Activity Index](https://research.ornl.gov), which features a variety of research activity data presented in different formats.

## Example usage
```sh
# Export research activity data to PDF fact sheet
acorn export /path/to/index.json --format pdf

# Create PowerPoint presentations from all research activity data in a directory
acorn export /path/to/project/ --format powerpoint

# Create one presentation that opens in a browser from every project in a directory
acorn export /path/to/project/ --format revealjs --combine

# Present a plan or an Epic
acorn export .wiki/features/my-plan.md --format revealjs

# Create a CITATION.cff file from a research activity index
acorn export /path/to/project/index.json --format cff

# Convert a JSON array or JSON Lines batch to canonical .jsonl output
acorn export /path/to/project/activities.json --format jsonl

# Print the Application Configuration for Research Enablement JSON Schema
acorn export --schema --standard acre

# Print the RAiD schema as YAML
acorn export --schema --standard raid --format yaml

# Print the native Dublin Core graph schema
acorn export --schema --standard dcmi --format json

# Print the schema of what the browser workspace keeps in local storage
acorn export --schema --browser-storage
```

Schema mode defaults to JSON without changing the ordinary export default of PDF. ACRE, RAD/RADS, CFF, CKAN, DataCite, DCAT, Dublin Core, HuWise, InvenioRDM, Kitfile, ModelKit, RAiD, document, and text are supported. Schema output is limited to JSON and YAML.

`--browser-storage` takes the place of `--standard` and prints the schema of every `acorn.` key that the browser workspace keeps in local storage. Local storage holds only text, so parse each value as JSON before you validate it, except those that the schema lists as strings. The schema does not cover IndexedDB, session storage or the limits on how long a stored text may be.

> [!NOTE]
> Most export formats use the `--output` option to specify the output file or directory path. If not provided, ACORN will generate a default output path based on the input path and selected format. For example, `--format pdf` and `--format powerpoint` will generate files in the default export location (`./export/`) with names based on the project parent folder(s), `--format bag` will add `.zip` to the output path (i.e., `--output ./export` will create `./export.zip` and `--output /path/to/bag` will create `/path/to/bag.zip`). CFF output is the exception described below.

BagIt export supports 7z, ZIP, TAR, and TAR.GZ containers. A recognized `--output` suffix selects the format, while an output without an archive suffix defaults to ZIP. Use `--archive-format 7z|zip|tar|tar.gz` as an explicit override:

```sh
acorn export ./research --format bag --output ./deposit.tar.gz
acorn export ./research --format bag --output ./deposit.7z
acorn export ./research --format bag --archive-format tar --output ./deposit
```

An explicit format that conflicts with an output suffix is rejected. `--archive-format` is not accepted for non-BagIt exports.

## JSON Lines batches

Use `--format jsonl` to write newline-delimited JSON. `--format ndjson` is an alias for the same format; output always uses the canonical `.jsonl` suffix.

```sh
# Convert a JSON array to one compact JSON object per line
acorn export activities.json --format jsonl

# Normalize an .ndjson batch to the canonical .jsonl suffix
acorn export activities.ndjson --format jsonl

# Convert a JSON Lines RAD batch to a JSON array
acorn export activities.jsonl --format json
```

Each nonblank physical line must contain exactly one complete JSON record. LF and CRLF line endings are accepted, the final newline is optional on input, and output always ends with one newline. Empty input, blank record lines, malformed JSON, and records that do not match the selected schema fail the entire export with a one-based line number.

Record order and cardinality are preserved when converting among JSON Lines, JSON, YAML, and ZON batch representations. Directory export still writes one output file per source file; it does not combine unrelated sources into one batch. Export discovery recognizes both `.jsonl` and `.ndjson`, while commands such as `check` and `format` keep their existing input sets.

## Standard crosswalks

Use `--to` with JSON, JSON Lines, YAML, or ZON export to convert metadata between supported metadata standards. Dublin Core may also use JSON-LD, RDF/XML, or Turtle. ACORN can infer the source standard from recognizable fields, but `--from` is recommended for repeatable scripts and for records with an ambiguous shape.

```sh
# Convert one DataCite JSON record to DCAT JSON
acorn export datacite.json --format json --from datacite --to dcat --output ./export

# Convert DCAT JSON to DataCite YAML
acorn export dataset.json --format yaml --from dcat --to datacite --output ./export

# Convert DataCite ZON to DCAT ZON; output uses .zonf
acorn export datacite.zonf --format zon --from datacite --to dcat --output ./export

# Convert an ordered DataCite JSON Lines batch to DCAT JSON Lines
acorn export datacite.ndjson --format jsonl --from datacite --to dcat --output ./export

# Convert a CKAN package_show record or successful Action API response to a DCAT Dataset
acorn export package.json --format json --from ckan --to dcat --output ./export

# Preview a directory conversion without writing files
acorn export ./metadata --format json --from invenio --to dcat --dry-run

# Export DataCite as deterministic Turtle
acorn export datacite.json --format turtle --from datacite --to dcmi --output ./export

# Import Dublin Core into RAD with required local context
acorn export metadata.ttl --format json --from dcmi --to rads \
  --crosswalk-contact contact.json \
  --local-identifier imported-dataset \
  --output ./export
```

Reusable import defaults can be stored in ACRE configuration and selected with `--config`:

```yaml
options:
  crosswalk:
    contact: contacts/default.yaml
    localIdentifier: imported-dataset
```

The command-line contact and identifier override configured values. A configured relative contact path is resolved from the directory containing the ACRE file.

The crosswalk graph includes RAD/RADS, RAiD, DataCite, Dublin Core (`dcmi`), DCAT, InvenioRDM, HuWise, and the CKAN source adapter. Some conversions use DataCite as an intermediate representation:

| Source | Direct targets | Targets routed through DataCite |
|---|---|---|
| CKAN | DCAT | None |
| RAD/RADS | DataCite, RAiD | Dublin Core |
| RAiD | RAD/RADS | None |
| DataCite | DCAT, Dublin Core, InvenioRDM, HuWise | None |
| Dublin Core | DataCite, RAD/RADS | DCAT, InvenioRDM, HuWise |
| DCAT | DataCite | Dublin Core, InvenioRDM, HuWise |
| InvenioRDM | DataCite | DCAT, Dublin Core, HuWise |
| HuWise | DataCite | DCAT, Dublin Core, InvenioRDM |

Crosswalk export has these constraints:

- The input and output must be JSON, JSON Lines, YAML, or ZON unless the Dublin Core source or target uses JSON-LD, RDF/XML, or Turtle. PDF, PowerPoint, CFF, BagIt, and Markdown are not crosswalk targets.
- A single object, an array of objects, or one object per JSON Lines record is accepted. Directory export writes one target file for each resolved source file.
- Dublin Core describes one RDF default graph rather than a JSON Lines batch. ACORN preserves unknown predicates inside that graph.
- Dublin Core to RAD requires a JSON or YAML `ContactPoint` file through `--crosswalk-contact` and a kebab-case `--local-identifier`. Missing local context fails before output is written.
- CKAN input may be an unwrapped `package_show` result or a successful `{ "success": true, "result": ... }` Action API response. Package-search result envelopes are not supported.
- Source-standard inference checks every JSON Lines record. A batch containing mixed standards fails at the first conflicting record and reports its record index and physical line.
- Conversion can be lossy because the standards have different fields and cardinalities. Normal direct conversions report field-level crosswalk warnings when ACORN has a mapping for that pair.
- CKAN metadata-record timestamps, administrative fields, plugin extensions, malformed resource URLs, and service simplification are reported as warnings. `--strict` fails before writing when any warning is present; `--dry-run` reports the same warnings without writing.
- CKAN conversion emits ACORN's flexible DCAT Dataset representation. It does not claim DCAT-US conformance, create a DCAT Catalog or CatalogRecord, or support DCAT-to-CKAN publishing.
- Warning collection for conversions routed through DataCite remains incomplete; use direct pairs when loss accounting is required.

Run `acorn check --standard <target> <output>` after conversion when the target artifact must pass ACORN's schema and validation checks.

## Citation File Format (`CITATION.cff`)

Use `--format cff` to convert research activity data (RAD) conforming to RADS into a CFF 1.2.0 citation file:

```sh
acorn export /path/to/project/index.json --format cff
```

The generated `/path/to/project/CITATION.cff` includes the RAD title, contact information as author and contact metadata, keywords, and DOI information when available. When narrative sections are present, the research purpose is used as the abstract. ACORN also supplies the CFF version and default citation message.

For CFF export:

- The input must be RAD in JSON, JSONC, YAML, ZON, or canonical/legacy ACORN Markdown. Existing `.cff` input is skipped because it is already in the target format.
- The output is always named `CITATION.cff` and written beside its source RAD file. `--output` does not relocate CFF output.
- ACORN generates at most one `CITATION.cff` per source directory. When several discovered RAD files share a directory, they resolve to the same output path and only one is exported.

Run `acorn check /path/to/project/CITATION.cff` after export to validate the generated citation metadata.

## Chrome selection for PDF export

Use `--chrome-path` to select an installed Chrome or Chromium executable. `CHROME_PATH` provides the same setting through the environment, and an explicit command-line value takes precedence.

```sh
# macOS
acorn --offline export /path/to/index.json --format pdf \
    --chrome-path "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"

# Linux
CHROME_PATH=/usr/bin/google-chrome-stable \
    acorn --offline export /path/to/index.json --format pdf
```

```powershell
# Windows
acorn --offline export C:\path\to\index.json --format pdf `
    --chrome-path "$env:ProgramFiles\Google\Chrome\Application\chrome.exe"
```

When configured, this path is validated and used without checking ACORN's browser cache or downloading Chrome. Without it, offline export uses the cached pinned browser when available and otherwise lets `chromiumoxide` detect an installed browser. Connected export retains the pinned browser download fallback.

Draft PDF and PowerPoint exports do not require authored media. When a RAD has no usable image, ACORN inserts its embedded 1920 × 1280 pixel (3:2) acorn placeholder so the layout remains meaningful. A media path that was explicitly authored but cannot be read is still reported as an error.

## RevealJS presentations
`--format revealjs` writes one HTML file that presents in a browser without a network. It accepts RAD records, or a plan or Epic under a `.wiki` folder. See [Presentations](../../concepts/presentations.md) for slide templates, themes and what each source shows.

| Option | Effect |
| --- | --- |
| `--template ID` or `PATH` | Slide template, or your own as a `.json` file; without it ACORN chooses one for the source |
| `--theme ID` | `acorn-dark`, `acorn-light`, `ornl` (ORNL brand colors, with ORNL and DOE logos) or `uswds` |
| `--combine` | One presentation of every selected project, `acorn-combined.html` |
| `--no-notes` | Leave out speaker notes and source paths, which anyone with the file can otherwise read |
| `--plugins IDS` | Built-in plugins the slides may use, separated by commas: `menu`, `simplemenu`, `verticator`, `search`, `pointer`, `zoom`, `copycode`, `glossary`, `references`, `sequence`, `tablechart`, `math`, `highlight`, `markdown`; without it, all but `simplemenu` |
| `--no-plugins` | Leave every built-in plugin out |
| `--plugin-file PATH` | Add a [third-party plugin](../../concepts/presentations.md#plugins); repeat for each `.js`, `.css` or `.json` settings file |
| `--dry-run` | With `-v`, list the diagram files and presentations an export would write |

Pikchr and Mermaid diagrams are drawn in the same browser that PDF export uses, so `--chrome-path`, `CHROME_PATH` and the offline rules above apply. ACORN saves each drawing beside its source and adds a project's drawings to its `media`, then reuses them until the source changes. A presentation whose diagrams are all saved needs no browser. A diagram that cannot be drawn leaves a labeled placeholder; add `-v` to see why.

## PowerPoint reference template
Use the `--reference` option to provide a PowerPoint template with the styles, layouts, and branding for the exported presentation.

```sh
acorn export /path/to/index.json \
    --format powerpoint \
    --reference /path/to/reference.pptx
```

Place text such as `{{ PLACEHOLDER_NAME }}` in the template where ACORN should insert a RAD value. An example PowerPoint reference template is available in the [ACORN GitLab repository](https://code.ornl.gov/research-enablement/acorn/-/blob/main/tests/fixtures/data/highlight/reference.pptx?ref_type=heads).

### Available placeholders

The following placeholders can be used in your PowerPoint reference template:

#### String values
- `caption` - First image caption
- `challenge` - Challenge description
- `citation` - DOI citation
- `email` - Contact email
- `first` - Contact first name
- `focus` - Research focus area
- `last` - Contact last name
- `managers` - Manager names (joined with `"and"`)
- `mission`
- `notes` - Presentation notes (intended to be added PowerPoint speaker notes)
- `partners` - Partner names (joined with `", "`)
- `programs` - Program names (joined with `"and"`)
- `subtitle`
- `title`

#### Lists (bullet points)
- `achievement`
- `areas` - Research areas
- `impact`
- `technical` - Technical approach

## Export pipeline internals

ACORN's HTML and PowerPoint export renderers share one immutable `ResearchActivity` projection and one replacement contract, so both artifact families stay semantically identical. Every OOXML mutation is fallible, parser-backed, staged, and fuzzed: an externally supplied template either produces a validated artifact or fails before a partial output is committed.

### Projection

`ExportContext::project(&ResearchActivity)` (in `acorn-lib/src/io/export`) builds the renderer-independent projection without touching media or rendering markup. It carries the `contact`, the `identifier`, the `image_source`, and the `replacements` plan. A non-draft activity without sections is a projection error, while sectionless drafts are accepted. `ImageSource` is either `Authored(url)`, resolved by the host renderer, or `DraftFallback`, the embedded 1920 x 1280 placeholder used when no image was authored.

### Replacement plan

`acorn_core::util::interpolation` defines the values renderers consume:

| Type | Meaning |
|---|---|
| `ReplacementValue::Scalar(String)` | One raw text value |
| `ReplacementValue::List(Vec<String>)` | Raw values in presentation order |
| `ReplacementValue::Absent` | A known placeholder without content |

`ReplacementPlan` stores named values in a deterministic `BTreeMap`. Registered names cover titles, sections, contact, citation, aspect portability, notes, managers, programs, and partners; renderers own escaping so the plan stays markup-agnostic.

```rust
let rendered = plan.replace_scalars("<h1>{{ title }}</h1>");
```

Scalar substitution replaces contiguous `{{ name }}` placeholders with raw values, removes `Absent` placeholders, and leaves unknown names and list placeholders intact for the renderer to handle.

### Fallible OOXML transforms

The PowerPoint layer (`acorn-lib/src/io/powerpoint`) rewrites template parts as `quick_xml` events instead of string interpolation:

- `interpolate_xml` is paragraph-scoped, joins placeholders split across multiple `a:t` runs, fans a list placeholder out one paragraph per item, and rejects paragraphs that name two different lists.
- `add_slide_to_presentation_xml` appends an `<p:sldId>` entry and validates the `p:sldIdLst` end event, so unmatched tags error instead of returning malformed slides.
- `update_relationship_target` rewrites targets through the parsed relationship model and rejects an absent current target.
- `ensure_png_content_type` declares PNG media in `[Content_Types].xml` and is idempotent.
- `replace_aspect_placeholders_with_picture` swaps each `{{ aspect }}` shape for an ASPECT rose-chart picture at the same bounds and preserves unrelated shapes. The chart is the one [presentations](../../concepts/presentations.md) show.
- `validate_xml_well_formed` revalidates every successful transform output.

Each function is a total `Result` with part-qualified errors citing the failed file.

### Staged publication

The `acorn export --format powerpoint` handler in `acorn-cli` extracts the reference template (a sibling `reference.pptx` by default, `-r` to override) into a private staging tree, then applies slide, media, relationship, content-type, and ASPECT chart mutations. New media is materialized under `ppt/media/` from the same context's image choice, and an authored but unreadable image is a hard error before publication. Every staged part is revalidated (`validate_ooxml_files`) before the finished package replaces the destination, leaving the previous output intact when a late media failure occurs.

### Fuzzing

`fuzz/fuzz_targets/powerpoint.rs` drives every transform with structured and raw input under `cargo-fuzz`, capped at 64 KiB per input. Run `make fuzz FUZZ_TARGET=powerpoint`, `make fuzz-repro FUZZ_TARGET=powerpoint FUZZ_CRASH=path`, or `make fuzz-smoke` for a bounded smoke pass over all targets. Between runs it asserts the invariants renderers rely on: successful mutations stay well formed, unrelated events and attributes are preserved, requested replacements are applied and removed, and the content-type transform is idempotent. `tests/fixtures/export/reproducible.json` is the deterministic end-to-end fixture whose generated presentations import without repair in LibreOffice, Chrome, and macOS QuickLook.

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Practice the complete loop in the <a href="../../learn/quick-quest.md">Quick Quest</a>.</p>
