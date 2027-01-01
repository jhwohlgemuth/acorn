# Libraries and integrations

These pages are for building your own software with ACORN. ACORN publishes separate packages for its portable schemas, host services, CLI, and WebAssembly bindings. The Python bindings are maintained in a companion project. To use ACORN without writing code, start with the [browser workspace](../browser/).

Browse the [Rust Crates](rust-crates.md) section for crate APIs and development guides. The remaining pages cover shared workflows, optional features, external Python bindings, and MCP Bundles.

```mermaid
graph LR
    CORE["acorn-core</br>portable values"] --> H["acorn-host</br>native adapters"]
    DIFF["acorn-diff</br>portable diffs"] --> A
    M["acorn-cmd</br>native commands"] --> H
    S["acorn-schema</br>portable Rust schemas"] --> ANALYSIS["acorn-analysis</br>portable findings and metrics"]
    ANALYSIS --> SERVICE["acorn-service</br>application operations"]
    S --> SERVICE
    S --> A["acorn-lib</br>native services"]
    ANALYSIS --> A
    S --> EXPORT["acorn-export</br>RevealJS presentations"]
    EXPORT --> B
    CORE --> SDK["acorn-sdk</br>shared images and app parts"]
    H --> SDK
    SDK --> EXPORT
    SDK --> B
    H --> A
    M --> A
    A --> B["acorn-cli</br>command-line application"]
    A -.-> PY["acorn-py</br>companion project"]
    SERVICE --> D["acorn-wasm</br>JavaScript package"]
    SERVICE --> SERVER["acorn-server</br>JSON-RPC and typed gRPC"]
```

Use [`acorn-diff`](acorn-diff.md) for in-memory diffs, [`acorn-schema`](acorn-schema.md) for data models and validation, [`acorn-analysis`](acorn-analysis.md) for portable findings and readability, and [`acorn-service`](acorn-service.md) for supplied-content application operations. Small native tools can use [`acorn-cmd`](acorn-cmd.md) and [`acorn-host`](acorn-host.md), and new command-line apps can start from [`acorn-sdk`](acorn-sdk.md). Use [`acorn-lib`](acorn-lib.md) for native discovery, persistence, providers, documents, and artifact workflows.

Use the [LEAF package](leaf.md) to give another web app the look and accessible behavior of the ACORN browser workspace.

Use an [ACORN MCP Bundle](mcpb.md) to install the target-specific CLI and its static, read-only MCP tool declaration as one validated archive.
