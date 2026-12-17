# ACRE configuration

`acorn-acre` is the portable home of [ACRE](../concepts/acre.md), ACORN's versioned application configuration format. It has no filesystem, network, or async dependencies, so other applications and WebAssembly builds can read ACRE without the rest of ACORN.

Its default `std` feature supports native applications. Disable default features and enable `alloc` for WebAssembly and other allocation-only consumers:

```toml
[dependencies]
acorn-acre = { version = "0.8.1", default-features = false, features = ["alloc"] }
```

The `ron` feature is reserved for RON parsing and does nothing yet.

The crate provides:

- `AcreSchemaVersion`, the supported `schemaVersion` values.
- The daemon job vocabulary: `JobId`, `JobSchedule` and `WorkflowAction`.
- `Bucket` and `BucketSource`, including the rules that classify a bucket source string as a local, GitHub or GitLab repository.
- `Folder`, `FolderOptions`, `BucketReference`, `VariableReferences` and `WhitelistLookup`.
- Authorization profiles and SharePoint sources: `AuthConfiguration`, `AuthProfile`, `AuthResource` and `SharePointSource`, including their validation. Host sign-in stays outside this crate.

`AcreConfiguration` parses and validates JSON, JSONC, YAML and TOML. RON parsing is not part of the crate yet. Use `acorn check` for file discovery and host checks.
