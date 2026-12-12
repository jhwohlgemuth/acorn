# Planning fixture corpus

Synthetic `.wiki` portfolios for the Planning workspace parser (PWB). Every file is invented for tests; none is copied from a private or real planning portfolio. Cases are minimized from the OKF Plan Browser parser, phase, priority, time, link and integrity test concerns and recast for ACORN's source-mode rules.

Each top-level directory below is loaded as one workspace bucket:

| Bucket | Source modes | Covers |
| --- | --- | --- |
| `project-with-wiki` | project with wiki | Root `index.md` priority table, single-file and folder plans, coordination Epic, adjacent document, PDF/SVG/Pikchr assets, dependency/reference/phase-reference/Epic-child links, fenced examples, list phases, explicit `Remaining`/`Budget` estimates, OS labels |
| `standalone-wiki` | standalone wiki | A `.wiki` with no adjacent project content and a link that escapes the bucket |
| `no-wiki-project` | project without wiki | Research files with no planning root |
| `mixed-collection` | all three | One selected parent holding a project with a wiki, a standalone wiki, a research-only folder and a `.wiki-backup` negative case |
| `malformed` | standalone wiki | Invalid YAML, unknown fields, invalid enums and budgets, duplicate phase IDs, unsafe/missing links and assets, an index without a priority table |

CRLF, byte-order-mark and input-limit cases are generated in unit tests because Git normalizes fixture line endings to LF.
