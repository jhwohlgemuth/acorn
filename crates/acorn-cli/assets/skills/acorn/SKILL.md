---
name: acorn
description: >-
  USE FOR: ACORN CLI and browser;
  create, edit, validate, format, link, gather, download, import, or export research activity data (RAD);
  RAD, RAiD, CFF, DOCX, and crosswalk schemas;
  diagnose installations, download GGUF models, run from source;
  verify ACORN PDF, PowerPoint, BagIt, JSON, YAML, Markdown, CFF artifacts.
  DO NOT USE FOR: Unrelated metadata tools.
  FOR SINGLE OPERATIONS: Read relevant reference; verify results.
---

# ACORN

Treat current CLI help and generated schemas as authoritative; do not invent fields, standards, flags, or output paths. In the ACORN repository, read `AGENTS.md` and follow its required skills and verification rules.

1. Identify the operation, input scope, metadata standard, and network mode.
2. Read the relevant reference below, then check current help or generate a schema.
3. Preview mutations with `--dry-run` when supported; preserve user-authored data.
4. Run the narrowest appropriate operation and inspect its findings, changes, or artifacts.
5. Report commands, affected paths, verification results, skipped checks, and offline limitations.

## Example

To check a local RAD file without network access, inspect `acorn check --help`, run `acorn --offline check metadata.json`, and review the findings without editing the input.

## References

- [CLI workflows](./references/cli.md): invocation, source selection, schema, check, format, link, export, downloads, gather, import, create, serve, and TUI.
- [Browser and desktop](./references/browser.md): workspace operations, hosted WebMCP tools, boundaries, limits, and skill distribution.
- [Troubleshooting and installation](./references/troubleshooting.md): common failures, diagnostics, and installation.

Install the complete skill archive, not just `SKILL.md`, so these references are available.
