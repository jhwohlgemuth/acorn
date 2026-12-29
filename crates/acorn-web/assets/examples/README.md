# Browser examples

These are illustrative teaching records, not claims that the named institutions,
people or identifiers belong to one real project. Contact and project links use
example domains. The browser checks syntax locally without resolving identifiers.

| Example | What it exercises |
| --- | --- |
| `summary.json` | Valid multi-site research in the short form: identifiers, rights, a CPU requirement, keywords, related works and most organizations are plain text. |
| `publications.json` | Valid multi-institution RAD in the mixed form, where plain text and detailed entries share a list, with project and output DOIs, authors, affiliations, funding, languages, rights, CPU and GPU requirements, geography and logbook milestones. Also the Convert and FAIR input. |
| `computing.json` | Valid RAD in the detailed form, with an embargo, a RAiD owner and agency, heterogeneous CPU/GPU/TPU/FPGA resources, multiple compute environments, software provenance, real and synthetic data. |
| `validation-review.json` | Intentionally invalid RAD for Research Activity and Metadata standard. A focused set of issues covers a malformed `pid` entry, an embargo without a date, two access entries, required text, contact details, dates, chronology, languages, rights, geography, hardware/vendor consistency, duplicate IDs, data licenses and logbook ownership. Other records contain corrected values for comparison. It parses successfully so schema errors and local FAIR suggestions and information appear together. |
| `discovery.txt` | Multiple distinct examples of all 13 supported PID kinds, varied forms, duplicate aliases, and malformed lookalikes. |
| `diff-before.json` / `diff-after.json` | Nested metadata changes, added and removed fields, modified arrays, new datasets and outputs, and changed licensing. **Use example** selects JSON Patch for semantic diff; the same pair also works as unified text diff. Key order and whitespace alone do not create JSON Patch operations. |
| `readability.txt` | Several paragraphs mixing accessible explanations with technical methods and dense prose. |

The Home sample loads `bucket/`, a fictional bucket with a layout similar to an
NSSD research bucket: project folders with `index.json`, `index.yaml`, or
`index.md` and optional sibling images. It contains eleven JSON records, one YAML
record and two Markdown records with varied licenses, access and identifiers; its
[README](bucket/README.md) lists them. Every project title and person is fictional;
no NSSD record text or imagery is bundled. Project cards show illustrations for
validated JSON records, with a placeholder for Jade River Crossing's missing
image; the other files remain available in the file tree.

The same sample adds two synthetic OKF planning wikis. `bucket/.wiki/` belongs
to the bucket, so Planning treats it as a project wiki and its plans link to the
neighbouring project records. `planning/.wiki/` loads as the separate folder
`okf-sample-planning/`, a standalone wiki attached to no project. Both wikis
include fictional SVG, JPEG, PNG, WebP, PDF, Pikchr, and CSV assets so Planning
search can filter and preview those types. The standalone wiki also includes
JSONL, HTML, and a patch.

The inspection example uses a qualified Software Heritage content identifier with
origin, revision anchor, path and line range. Big-O compares composite growth
expressions. Validation tool examples are
deliberately flawed and labeled in the button tooltip and document title.

Vocabulary matching defaults to Off. Select Strict or Relaxed to enable vocabulary advisories. Local FAIR findings
are included in every successfully parsed RAD, including records with schema errors.
The real-WASM tests exercise the same requests loaded by the UI, verify multiple
identifiers per PID kind, and check representative diagnostics across nested categories.
