# Ecosystem

These pages are for building your own software with ACORN. ACORN publishes separate packages for its portable schemas, host services, CLI, and WebAssembly bindings. The Python bindings are maintained in a companion project. To use ACORN without writing code, start with the [browser workspace](../browser/).

Browse the [Rust Crates](rust-crates.md) section for crate APIs and development guides. The remaining pages cover shared workflows, optional features, external Python bindings, and MCP Bundles.

```pikchr
{{#include ecosystem.pikchr}}
```

*Each arrow points from a package to one that uses it. `acorn-web` and `acorn-desktop`, labeled APP ONLY, are applications in the ACORN repository and are not published as crates. The desktop app contains the [browser workspace](../browser/). The dashed arrow leads to `acorn-py`, a separate companion project. The diagram shows the main relationships and leaves out some supporting crates.*

Use [`acorn-diff`](acorn-diff.md) for in-memory diffs, [`acorn-schema`](acorn-schema.md) for data models and validation, [`acorn-analysis`](acorn-analysis.md) for portable findings and readability, and [`acorn-service`](acorn-service.md) for supplied-content application operations. Small native tools can use [`acorn-cmd`](acorn-cmd.md) and [`acorn-host`](acorn-host.md), and new command-line apps can start from [`acorn-sdk`](acorn-sdk.md). Use [`acorn-lib`](acorn-lib.md) for native discovery, persistence, providers, documents, and artifact workflows.

Use the [LEAF package](leaf.md) to give another web app the look and accessible behavior of the ACORN browser workspace.

Let your own web page or program [use the assistant](acorn-assistant.md) that `acorn serve assistant` runs.

Use an [ACORN MCP Bundle](mcpb.md) to install the target-specific CLI and its static, read-only MCP tool declaration as one validated archive.
