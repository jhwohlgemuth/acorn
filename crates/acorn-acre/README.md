# acorn-acre

Portable data model for Application Configuration for Research Enablement (ACRE), the versioned configuration format used by [ACORN](https://acorn.ornl.gov).

The crate has no filesystem, network, or async dependencies and builds for `wasm32-unknown-unknown`. Its features:

| Feature | Default | Effect |
| --- | --- | --- |
| `std` | yes | Standard-library support; implies `alloc` |
| `alloc` | no | Allocation-only builds such as WebAssembly |
| `ron` | no | Reserved for RON parsing |

The data model is moving here from `acorn-lib` in stages. The schema version is available now:

```rust
use acorn_acre::AcreSchemaVersion;

let version: AcreSchemaVersion = serde_json::from_str(r#""2.0.0""#).expect("supported version");
assert_eq!(version, AcreSchemaVersion::default());
```

See the [ACRE specification](./ACRE_SPEC.md) for the file format and the [ACRE guide](https://acorn.ornl.gov/concepts/acre.html) for an overview.
