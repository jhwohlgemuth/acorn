# Troubleshooting and installation

## Common errors

- **Unknown field or invalid enum** — Generate the relevant schema and correct the data shape; do not silence schema validation.
- **No files selected** — Check the resolved path, standard, Git selection, and include/exclude regexes.
- **Website, API, or download failure** — Check global `--offline`, credentials, connectivity, and the command's network-specific flags.
- **No GGUF files found** — Allow fallback discovery, use `--interactive`, or provide an intentional regex filter; use `--no-fallback` only deliberately.
- **Export reports success but no usable file exists** — Resolve the output path, confirm file creation, inspect its signature/package structure, and reproduce with verbose logging.
- **PowerPoint cannot be opened or repaired** — Inspect the OOXML ZIP layout and relationship targets; passing helper tests alone is insufficient.
- **PDF is not saved** — Confirm the final path and PDF header; do not rely on a success banner.
- **Command or flag is rejected** — Run `acorn <command> --help` or consult the checkout's `CommandLineHelp.md`; the installed binary and repository may differ.
- **Behavior changes under `--offline`** — Report which network-backed checks or downloads were unavailable instead of presenting reduced coverage as full success.

## Installation

Use a release channel appropriate to the user's platform and verify it immediately:

```shell
cargo install --locked acorn-cli
acorn --version
```

For repository development:

```shell
cargo install --locked --path ./crates/acorn-cli
acorn --version
```

Consult the current repository documentation for binary, Scoop, and container locations rather than hardcoding release-version URLs in this skill.
