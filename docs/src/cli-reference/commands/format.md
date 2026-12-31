# 🤖 Format
<blockquote class="blockquote-tag acorn-nutshell">
<p class="blockquote-tag-title acorn-nutshell-title">In a nutshell</p>
<p>Normalize RAD fields and controlled vocabulary values with <code>acorn format &lt;PATH&gt;</code>.</p>
</blockquote>

## Example usage
```sh
# Format a specific research activity index
acorn format path/to/project/index.json

# Format canonical or legacy Markdown RAD
acorn format path/to/project/index.md

# Format canonical ZON RAD in place
acorn format path/to/project/index.zonf

# Format all research activity data in a directory
acorn format path/to/project/

# Perform a dry-run to see proposed changes without modifying files
acorn format path/to/project/index.json --dry-run

# Keep exact aliases but disable fuzzy typo correction
acorn format path/to/project/index.json --fuzzy off

# Preview formatting and provider enrichment together
acorn format path/to/project/index.json --enrich --dry-run

# Format an ACRE configuration file while preserving comments and property order
acorn format .acorn.jsonc --standard acre

# Preview canonical RON formatting, including comment removal
acorn format .acorn.ron --standard acre --dry-run

# Canonicalize a Dublin Core graph while retaining Turtle syntax
acorn format metadata.ttl --standard dcmi
```

## ACRE configuration

Use `--standard acre` to format Application Configuration for Research Enablement files. JSON and JSONC use two-space indentation, LF line endings, and a final newline while retaining property order, comments, and existing trailing commas. YAML uses the same indentation and line-ending policy and retains comments. RON sorts map keys except ordered `auth.profiles`, uses two-space indentation, LF line endings, and a final newline; it removes comments and source layout. A dry run shows the exact rewrite without writing. Formatting validates the file first and preserves an omitted `schemaVersion` field.

TOML is validated and left unchanged, so its comments are kept. When the path is a directory, only `.acorn.json`, `.acorn.jsonc`, `.acorn.yaml`, `.acorn.yml`, `.acorn.ron`, and `.acorn.toml` are selected. An explicit file may use any supported JSON, JSONC, YAML, YML, RON, or TOML filename. ACRE formatting does not invoke configured workflows and rejects `--config`, `--enrich`, and `--provider`.

## Dublin Core

Dublin Core formatting parses the complete graph, normalizes statement order and repeated values, and writes deterministic native JSON, JSON-LD, RDF/XML, Turtle, or YAML according to the source extension. A dry run shows the resulting textual change without writing the file.

Formatting preserves unknown absolute extension predicates. It does not resolve remote JSON-LD contexts or add inferred statements. Because Dublin Core has no ACORN enrichment or format-hook pipeline, `--enrich`, explicit configuration, and configured format hooks are rejected for this standard.

## Example output
```diff
  meta:
    keywords:
-   - automatin
+   - automation
    technology:
-   - JavaScript
-   - TypeSpec
    - astro
+   - javascript
    - react
-   - rs
+   - rust
+   - typespec
    sponsors:
-   - DOD
+   - Department of Defense
    ...
  contact:
    jobTitle: Primary Investigator
    givenName: Jasdrey
    familyName: Wohlson
    email: me@example.com
-   telephone: '(123) 456-7890'
+   telephone: '123.456.7890'
    url: https://www.ornl.gov/staff-profile/jason-h-wohlgemuth
-   organization: GSHS
+   organization: Geospatial Science and Human Security Division
+   affiliation: National Security Sciences Directorate
```

## Features

Markdown formatting rewrites the document into ACORN's canonical representation and keeps the source's front matter format: `---` YAML or `+++` TOML. The front matter retains structured metadata and ASPECT data, while the body contains the title, prose sections, research fields, contact details, and a generated ASPECT summary. This also upgrades Markdown produced by older ACORN releases. ZON formatting uses ACORN's deterministic strict profile and keeps the `.zonf` extension. TOML formatting writes canonical TOML, removes comments, drops null keys, and rejects nulls inside arrays; see [TOML support](../../concepts/toml.md).
- 🛠️ **Auto-fixing**: Automatically fix common inconsistencies in RAD structure and prose
- 🎨 **Consistent Formatting**: Ensure consistent JSON formatting across all data files
- 🩹 **Resolve Values**: Resolve certain values against controlled vocabularies to ensure correct meaning 
- 🖼️ **Resolve missing images**: Find first image in associated RAD folders and add to metadata if missing

## Fuzzy matching policy

`--fuzzy strict` is the default and applies high-precision vocabulary-specific score and runner-up separation gates. Use `--fuzzy relaxed` to accept more typo and truncation matches, or `--fuzzy off` to retain only exact canonical, declared alias, typed identifier, and normalized matches. Ambiguous, unmatched, and resource-limited values are preserved rather than erased. The selected policy also applies when `--enrich` or configured format hooks run.

## Enrichment

Use `--enrich` to normalize RAD and fill missing metadata through ACORN's ordered provider pipeline. All providers run by default; use repeated or comma-delimited `--provider` values to select OSTI, OpenAlex, CiteAs, ORCID, or ROR. Enrichment requires network access and is rejected in global `--offline` mode before files are written.

```sh
acorn format index.json --enrich
acorn format index.json --enrich --provider openalex,citeas
acorn format index.json --enrich --provider orcid --provider ror --dry-run
```

Existing populated values are preserved, ambiguous identity matches remain unchanged, and successful provider results survive later provider failures.

After a research activity is enriched, ACORN shows what it added, what conflicts, which lookups failed, which text fields are still empty and what you can do next. Add `--report <PATH>` to write the same result to a JSON file. It is written before any review and also with `--dry-run`. `--report` cannot replace a file that the command reads or the local database. The report of an earlier run is replaced and never formatted, so you can keep it in the folder that you format.

```sh
acorn format index.json --enrich --dry-run --report found.json
```

### Ask a model about empty fields

No model is used unless you ask for one. Add `--inference` and an `--evidence` document to get proposals for text fields that are still empty: `title`, `sections.mission`, `sections.challenge`, `sections.approach` and `sections.impact`.

```sh
acorn format index.json --enrich --inference ollama --model gemma3 --evidence notes.pdf --interactive
acorn format index.json --enrich --inference acp --agent copilot --evidence notes.pdf --interactive
```

`--inference` accepts:

| Value | What answers | Needs |
| --- | --- | --- |
| `ollama` | An Ollama server | `--model` |
| `openai` | An OpenAI-compatible endpoint | `--model` |
| `acp` | A coding agent installed on this computer: OpenCode, Claude, Codex or GitHub Copilot | `--agent`, unless you use OpenCode |

An agent uses its own sign-in and its default model, unless you name one with `--model`. It runs without tools in an empty temporary folder, so it sees only the text that ACORN sends. An answer made with a tool is dropped. [`acorn infer`](infer.md#backends) explains how to install each agent. Codex needs version 2.17.0 of its adapter, OpenCode 2.2.6 and GitHub Copilot 1.0.120, or later.

- ACORN sends the provider the text and file name of the evidence document and the names of the empty fields. It does not send your file.
- A proposal is shown only when the document supports it. Each one names the passage behind it when the model gives one.
- Proposals are never saved by themselves. With `--interactive` you accept or decline each one.
- If the model cannot answer, enrichment finishes as it would without one. A wrong option or an unreadable document is an error, and nothing is written.
- `--inference` works on one research activity file at a time. The evidence can be text, Markdown, HTML, PDF or an office document with up to 256 KiB of text.

`--base-url`, `--endpoint-mode` and `--timeout` work as they do for [`acorn gather`](gather.md). The time limit is 30 seconds unless you set `--timeout`. A model on your own computer often needs longer, above all for its first answer, so try `--timeout 5m`. If an agent gives no usable answer, ask it something with `acorn infer run --agent <AGENT>`, which shows why, for example that you are not signed in.

See [Metadata enrichment](../../concepts/enrichment.md) for provider behavior, environment variables, provenance, and the complete workflow.

## Interactive review

`acorn format --interactive` reviews uncertain formatting and enrichment decisions in the current terminal. Both standard input and standard output must be terminals. Deterministic formatting and accepted high-confidence values apply without a prompt. When a value is ambiguous, such as several matching ORCID or ROR records or an uncertain vocabulary term, you choose one of up to five candidates. Each candidate shows its value and evidence source, followed by **Skip** to leave the field unchanged. A field with no candidates stays unchanged and its diagnostic explains why. Each choice is validated against the original source before it enters the plan. Configured format hooks run before the reviewed plan is applied through the usual transaction and rollback. Escape cancels without writing.

```sh
acorn format --interactive --enrich activity.json
acorn format --interactive --enrich --dry-run activities/
```

With `--dry-run`, the session shows each diff and decision but writes nothing. Proposals from a model come first, each with **Decline** and **Accept**. An accepted text must fit an empty field and its rules. Without `--interactive`, enrichment writes only what the vocabularies and providers found, and shows proposals without saving them.

## Resolved values
- `meta.keywords`: Resolve keywords against [ACORN Keywords Vocabulary](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/keywords.csv)
- `meta.technology`: Resolve technology against [ACORN Technology Vocabulary](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/technology.csv)
- `meta.partners`: Resolve partner names against [ACORN Partners Vocabulary](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/partners.csv)
- `meta.funders`: Resolve funder names against [ACORN Sponsors Vocabulary](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-schema/assets/constants/sponsors.csv)
- `contact.organization`: Resolve organization name against a given org chart (currently only supports ORNL org chart)
- `contact.affiliation`: Resolve organization name against a given org chart (currently only supports ORNL org chart)

### Examples
- **Keywords**: `"ai"` → *resolves* to `"artificial-intelligence"`
- **Partners**: `"NREL"` → *resolves* to `"National Renewable Energy Laboratory"`
- **Technologies**: `"rs"` → *resolves* to `"rust"`
- **Sponsors**: `"Dept. of Energy"` → *resolves* to `"Department of Energy"`

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Create a shareable artifact with <a href="export.md">Export</a>.</p>
