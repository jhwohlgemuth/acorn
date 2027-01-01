# WebAssembly development

The `acorn-wasm` crate exposes ACORN's portable validation, Big-O comparison, identifier, diff, FAIR, crosswalk, and readability APIs to JavaScript. It operates entirely on supplied in-memory values and does not use filesystems, processes, databases, or networks.

## Installation

Install the Rust toolchain and add the WASM target:

```sh
rustup target add wasm32-unknown-unknown
```

Install `wasm-pack`, clone the ACORN repository, then build and test the package from its root:

```sh
cargo install wasm-pack --locked
make build-wasm
```

The generated web package is written to `target/acorn-wasm/pkg`. A runnable WebMCP demo is staged in `target/acorn-wasm/webmcp`. Maintainers can check the complete native and WASM portability matrix, generated package, JavaScript-facing tests, and host-dependency deny policy with:

```sh
make check-portable
```

The lower-level compile checks are:

```sh
cargo check -p acorn-analysis --no-default-features --features alloc --target wasm32-unknown-unknown
cargo check -p acorn-service --no-default-features --features alloc --target wasm32-unknown-unknown
cargo check -p acorn-wasm --target wasm32-unknown-unknown
```

Rust projects that compile to WASM can select the portable Rust surfaces directly:

```sh
cargo add acorn-analysis --no-default-features --features alloc
cargo add acorn-service --no-default-features --features alloc
```

## JavaScript API

Import the generated web module and initialize it before calling the bindings:

```js
import init, {
    assessFairMetadata,
    checkReadability,
    compareBigO,
    compareBigOList,
    crosswalkMetadata,
    crosswalkMetadataAs,
    diffContent,
    discoverPersistentIdentifiers,
    inspectPersistentIdentifier,
    validateBigOList,
    validateMetadataStandard,
    validateResearchActivity,
} from "./target/acorn-wasm/pkg/acorn.js";

await init();

const validation = validateResearchActivity(JSON.stringify(researchActivity));
const standard = validateMetadataStandard("A plain document.", "text", "text");
const identifiers = discoverPersistentIdentifiers("See DOI 10.1000/182 and RRID:SCR_003512.");
const identifier = inspectPersistentIdentifier("https://doi.org/10.1000/182");
const difference = diffContent('{"title":"Before"}', '{"title":"After"}', "json-patch");
const fair = assessFairMetadata('{"title":"Example","doi":"10.1000/182"}', "datacite", "memory://example");
const readability = checkReadability("Supplied text to assess.", "fkgl");
const comparison = compareBigO({ left: "O(n^2)", right: "O(n log n)" });
const comparisons = compareBigOList([{ left: "O(n^2)", right: "O(n log n)" }]);
const bounds = validateBigOList(["O(n log n)", "O(n - m)"]);
```

`validateResearchActivity` returns `{ valid, value, diagnostics }`. Parse and validation diagnostics retain their original order and include their kind, path, message, and validation details when available.

`compareBigO` takes one object with `left`, `right`, and optional `assumptions`. It returns the original expressions, `dominance`, and the effective assumptions map. Ordinary symbols default to `growing`, named logarithm bases to `fixed-log-base`, and explicit assumptions override those defaults. `left` and `right` mean strictly faster growth on that side; `equivalent`, `incomparable`, and `undetermined` are valid results. `validateBigOList` and `compareBigOList` accept up to 64 ordered items. The former collects expression-validation results; the latter preserves pair order and identifies the first malformed pair by index. Each expression is limited to 256 ASCII bytes and a comparison accepts at most 64 explicit assumptions.

`inspectPersistentIdentifier` classifies, validates, and normalizes one supplied ARK, arXiv, DOI, Handle, ISBN, ISNI, ORCID, patent, RAiD, ROR, RRID, SWHID, or generic URN. Supply the optional second argument to validate against a specific lowercase kind. Without it, a bare value valid as both an ISNI and ORCID returns an ambiguous result with both candidates rather than guessing.

`discoverPersistentIdentifiers` finds the same supported identifier kinds in supplied text, excludes generic URLs, normalizes and deduplicates the results, and returns at most 100 entries with a total count and truncation flag.

Both operations report generic [URNs](../concepts/urn.md) with the `urn` kind. A concrete parser takes precedence, so `urn:isbn:...` is an ISBN and is not reported again as a URN. For a URN, `valid` means only that the value passed local RFC 8141 syntax checks and was normalized; it does not establish namespace registration, assignment, or resolution.

`validateMetadataStandard` accepts content, a standard, and a format. Portable standards are Citation File Format, CKAN, DataCite, Dublin Core, document text, InvenioRDM, Kitfile, ModelKit, RAiD, Research Activity Data, and plain text. Formats are `cff`, `json`, `jsonc`, `json-ld`, `markdown`, `rdf-xml`, `text`, `toml`, `turtle`, `yaml`, and `zon`; each standard still rejects formats its codec does not support. Dublin Core accepts native graph JSON or YAML, JSON-LD, RDF/XML, and Turtle.

`diffContent` returns either a three-line-context unified text diff or a deterministic RFC 6902 JSON Patch. JSON Patch mode requires valid JSON on both sides. Both modes throw when the comparison exceeds a default [`acorn-diff` limit](acorn-diff.md#limits).

`assessFairMetadata` evaluates JSON metadata against all 41 RDA FAIR Data Maturity Model indicators and returns the ordered findings plus per-principle and total counts. It uses only evidence present in the supplied value and does not resolve evidence URIs.

`crosswalkMetadata` returns pretty JSON plus loss warnings for portable typed conversions between RAD, DataCite, RAiD, and Dublin Core. The supported Dublin Core paths are RAD → Dublin Core, DataCite ↔ Dublin Core, Dublin Core → RAD, and Dublin Core syntax-to-syntax conversion. Dublin Core and RAiD imports into RAD require a caller-supplied `ContactPoint` JSON seed because those standards cannot represent all required local contact data; both accept an optional local identifier.

Use `crosswalkMetadataAs(content, inputFormat, source, target, outputFormat, contact?, localIdentifier?)` when the Dublin Core target should be `json`, `json-ld`, `rdf-xml`, `turtle`, or `yaml`. DataCite and RAiD targets accept `json`, `jsonc`, `yaml`, and `zon`; Research Activity Data also accepts `markdown` and `toml`.

Pass `any` as both `source` and `target` to convert data between `json`, `jsonc`, `toml`, `yaml`, and `zon` without applying a metadata standard. Input may also be `json-ld`, read as JSON, or `cff`, read as YAML. With `auto` as both, this also happens when no typed conversion fits the content and output format. The result then reports `any` as its source and target.

`checkReadability` accepts the canonical metrics `ari`, `cli`, `fkgl`, `fres`, `gfi`, `lix`, and `smog`. It returns the ordered checks and the category summary produced from those checks. An optional URI may be supplied as the third argument.

## WebMCP browser tools

The generated package includes an opt-in adapter for the experimental browser WebMCP API. Importing it has no side effects: the application must initialize WASM, create the adapter with the generated bindings, and explicitly install its tools.

```js
import init, {
    assessFairMetadata,
    checkReadability,
    compareBigO,
    crosswalkMetadata,
    diffContent,
    discoverPersistentIdentifiers,
    exportSchema,
    formatMetadata,
    inspectPersistentIdentifier,
    parseAcreMetadata,
    validateMetadataStandard,
    validateResearchActivity,
    validateWorkspaceSettings,
} from "./pkg/acorn.js";
import { createAcornWebMcpAdapter } from "./pkg/webmcp.js";

await init();

const adapter = createAcornWebMcpAdapter({
    assessFairMetadata,
    checkReadability,
    compareBigO,
    crosswalkMetadata,
    diffContent,
    discoverPersistentIdentifiers,
    exportSchema,
    formatMetadata,
    inspectPersistentIdentifier,
    parseAcreMetadata,
    validateMetadataStandard,
    validateResearchActivity,
    validateWorkspaceSettings,
});
const installation = adapter.install(document.modelContext);

console.log(await installation.ready);
// Call installation.dispose() when the page no longer provides the tools.
```

The adapter registers thirteen read-only tools:

| Tool | Input | Result |
|---|---|---|
| `acorn_assess_fair_metadata` | `{ json: string, standard: MetadataStandard, resource?: string }` | All 41 ordered RDA FAIR findings plus profile counts |
| `acorn_check_readability` | `{ text: string, metric: "ari" | "cli" | "fkgl" | "fres" | "gfi" | "lix" | "smog" }` | The selected readability check and category summary |
| `acorn_compare_big_o` | `{ left: string, right: string, assumptions?: Record<string, SymbolGrowth> }` | Dominance and effective assumptions for two Big-O expressions |
| `acorn_crosswalk_metadata` | `{ content, format, source, target, contact?, localIdentifier? }` | Pretty JSON target content and typed data-loss warnings for supported RAD, DataCite, RAiD, and Dublin Core conversions |
| `acorn_diff_content` | `{ before: string, after: string, mode: "json-patch" | "unified" }` | Deterministic RFC 6902 operations or a unified text diff |
| `acorn_discover_persistent_identifiers` | `{ text: string }` | Up to 100 normalized, deduplicated supported identifiers plus count and truncation state |
| `acorn_export_schema` | `{ schema: SchemaSource, format?: "json" | "yaml" }` | The schema that `acorn export --schema` prints for a modeled standard, or for `browser-storage`: what the browser workspace keeps in local storage. JSON comes without indentation |
| `acorn_format_metadata` | `{ content, format, standard, fuzzy? }` | Normalized CFF, DataCite, Dublin Core, Invenio, ACRE, or RAD metadata. ACRE accepts JSON, JSONC, YAML, and TOML; valid TOML is kept |
| `acorn_inspect_persistent_identifier` | `{ value: string, kind?: "ark" | "arxiv" | "doi" | "handle" | "isbn" | "isni" | "orcid" | "patent" | "raid" | "ror" | "rrid" | "swhid" }` | Valid, invalid, or ambiguous status with a canonical value and deterministic candidates |
| `acorn_parse_acre_metadata` | `{ content: string, format: "json" | "jsonc" | "yaml" | "toml" | "ron" }` | Validity, schema version, at most 100 diagnostics, and canonical JSON only when valid |
| `acorn_validate_metadata_standard` | `{ content: string, format: MetadataFormat, standard: MetadataStandard | "acre" }` | Validity plus ordered diagnostics; `acre` uses the portable ACRE parser |
| `acorn_validate_research_activity` | `{ json: string }` | Validity plus ordered diagnostics; parsed research data is never echoed |
| `acorn_validate_workspace_settings` | `{ json: string }` | Whether the browser workspace can import a settings file: an error for each value it cannot use and a warning for each it would leave out. Nothing is imported |

All schemas reject unknown fields. `format: "ron"` returns a structured unsupported-format error when the WASM build lacks the `ron` feature. The adapter limits JSON, metadata, ACRE, and settings documents to 256 KiB, each Big-O expression and assumption name to 256 UTF-8 bytes, each Big-O comparison to 64 assumptions, each diff side to 128 KiB, prose and discovery text to 16 KiB, identifier and resource labels to 2 KiB, output to 256 KiB, discovered identifiers to 100, and returned diagnostics to the first 100. It permits only one active invocation per adapter and returns structured, bounded errors for invalid input, cancellation, contention, or execution failures. ACORN runs all operations locally. Identifier operations and FAIR assessment do not resolve or fetch metadata. The adapter makes no network requests and does not persist supplied content, but a browser agent may send tool inputs and outputs to its configured model provider.

Cancellation is checked before and after each operation. The current WASM bindings are synchronous, so cancellation cannot interrupt a calculation already running on the browser's main thread. On Chrome 156.0.8078.80 on macOS, the nine-tool native smoke recorded maximum warm times of 15.50 ms across 20 identifier calls at 2 KiB, 3.50 ms across 20 validation calls at 256 KiB, and 12.10 ms across 20 readability calls at 16 KiB.

WebMCP is experimental and browser support is limited. In Chrome, enable the WebMCP testing flag before opening the demo. Unsupported browsers can still use all nine tabbed manual controls.

The [browser workspace](../browser/agents.md#webmcp-tools) registers the same tools. Its **WebMCP** page shows whether your browser supports them and links a tool to the page where you can do the same yourself, if there is one.

| Browser | Configuration | Verified behavior |
|---|---|---|
| Chrome 154.0.8037.98 on macOS | `chrome://flags/#enable-webmcp-testing` enabled | Passed native registration, discovery, schema and annotation inspection, execution, cancellation, manual parity, Permissions Policy denial, bounds, timing, and cleanup |
| Chrome 156.0.8078.80 on macOS | `chrome://flags/#enable-webmcp-testing` enabled | Nine-tool native smoke passed registration, discovery, schemas, annotations, execution, serialization, manual parity, Permissions Policy denial, bounds, timing, and cleanup |
| Chrome without the testing flag and browsers without `document.modelContext` | None | Manual WASM controls remain available; no tools are registered |

Chrome 154 exposes discovered schemas as serialized JSON and requires JSON-string arguments for in-page `executeTool()` calls. The smoke supports that implementation as well as the object arguments used by Chrome 155 and the current draft. This compatibility handling is only needed by in-page agents and tests; tool registration and browser-agent invocation use the adapter's normal structured inputs. The `tools` Permissions Policy defaults to same-origin access, and the adapter does not opt into cross-origin exposure.

Build and serve the demo from the repository root:

```sh
make build-wasm
python3 -m http.server 8000 --directory target/acorn-wasm
```

Then open `http://localhost:8000/webmcp/`. Add `?smoke` to run the native browser smoke checks. No model credentials are required. Call `installation.dispose()` when the page no longer owns the registered tools.

## Portable Rust functionality

The WASM build exposes Rust APIs that operate on supplied in-memory values. It currently includes:

| Capability | Available functionality |
|---|---|
| Research metadata | `ResearchActivity` and its supporting metadata, section, linked-data, and media types |
| Metadata standards | Serde-compatible CFF, DataCite, DCAT, Dublin Core, Huwise, Invenio, and text models; Dublin Core graph codecs for JSON-LD, RDF/XML, and Turtle; in-memory schema crosswalk contracts and conversions |
| Persistent identifiers | ARK, arXiv, DOI, Handle, ISBN, ISNI, ORCID, patent, RAiD, ROR, RRID, and SWHID parsing, recognition, normalization, component access, and checksum validation where the identifier defines one |
| Validation | Research schema validation plus helpers for identifiers, dates and timestamps, URLs, semantic versions, geographic coordinates and polygons, language and country codes, phone numbers, and media extensions |
| Big-O analysis | Bounded notation parsing, complete-RAD complexity validation, and pairwise comparison under inferred or explicit growth assumptions |
| Hardware metadata | Architecture, accelerator, processor, memory, sensor, topology, vendor, and computing-resource models |
| Portable domain APIs | `Location`, `Repository`, `Scheme`, `Release`, `AcornError`, and `AcornResult` |
| Portable utilities | MIME and file-extension detection, ZON encoding/decoding, Crockford Base32, constant-time byte comparison, glob matching, regex-to-glob conversion, frontmatter splitting, semantic versions, byte formatting, and string normalization |
| Reference data | Compile-time vocabularies used by portable schema and validation code |
| Analyzer kernel | Check, error, Vale output, readability, and scoring models plus calculations over supplied text through the separate `analyzer` feature |

Schema types implement their normal Serde, JSON Schema, and validation traits in this configuration. Callers provide the strings, bytes, or already-deserialized values; ACORN does not fetch or read them in the WASM build.

For example, a Rust component compiled to WASM can use ACORN's identifier validation directly:

```rust
use acorn_schema::validation::rules::{arxiv, doi, isni, orcid, ror};

assert!(doi("10.11578/dc.20250604.1").is_ok());
assert!(arxiv("arXiv:2106.09685").is_ok());
assert!(isni("https://isni.org/isni/0000000492299539").is_ok());
assert!(orcid("https://orcid.org/0000-0002-2057-9115").is_ok());
assert!(ror("https://ror.org/01qz5mb56").is_ok());
```

## Boundaries

The current `wasm` feature selects allocation-capable APIs without enabling ACORN's native filesystem, process, terminal presentation, database, or network services. The separate `analyzer` feature adds only the portable analyzer kernel. CI compiles both paths and rejects host-only dependencies from the analyzer graph.

The package does not provide:

- browser HTTP or storage adapters
- native file or URL reads and writes
- analyzer host execution, document conversion, database, process, download, or doctor services
- std-only agent definitions and embedded agent assets

Portable crates remain independent of browser-specific dependencies; the WebMCP adapter and browser demo live only in `acorn-wasm`.

## macOS sandbox warnings

Restricted macOS environments may report that `xcrun` could not create a cache file while locating `MacOSX.sdk`. This is a host toolchain warning rather than a WASM compilation failure. If Cargo prints `Finished` and the command exits successfully, the portability check passed.
