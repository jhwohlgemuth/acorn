---
name: acorn
description: >-
  USE FOR: ACORN CLI and browser;
  create, edit, validate, format, link, gather, download, import, export research activity data (RAD), RAiD, CFF, DOCX, crosswalks;
  installations, GGUF models;
  verify ACORN PDF, PowerPoint, BagIt, JSON, YAML, Markdown artifacts,
  start Rust CLI apps to ACORN conventions, build pages with the LEAF design system.
  DO NOT USE FOR: Unrelated metadata tools.
  FOR SINGLE OPERATIONS: Read relevant reference; verify results.
---

# ACORN

Treat current CLI help and generated schemas as authoritative; do not invent fields, standards, flags, or output paths. In the ACORN repository, read `AGENTS.md` and follow its required skills.

1. Identify the operation, input scope, metadata standard, and network mode.
2. Read the relevant reference below, then check current help or generate a schema.
3. Preview mutations with `--dry-run` when supported; preserve user-authored data.
4. Run the narrowest operation and inspect its findings, changes, or artifacts.
5. Report commands, affected paths, verification results, skipped checks, and offline limitations.

## Example

To check a local RAD file offline, read `acorn check --help`, run `acorn --offline check metadata.json`, and review the findings without editing the input.

## References

- [CLI workflows](./references/cli.md): commands, source selection, exports.
- [Browser and desktop](./references/browser.md): workspace operations, WebMCP tools, limits.
- [Troubleshooting and installation](./references/troubleshooting.md)
- [New CLI apps](./references/new-cli.md): `acorn-sdk`, design decisions, quality gates, [starter](./references/cli-starter.md).
- [LEAF design system](./references/leaf.md): themes, tokens, recipes.

Install the complete skill, not just `SKILL.md`, so these references are available. `acorn skill` and the skill archive both include them.
