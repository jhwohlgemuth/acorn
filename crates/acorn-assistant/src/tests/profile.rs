//! Values shared by the tests of profiles, read from its JSON Schema.
use super::at;
use crate::contract::profile::{ProfileDescription, ProfileKind};
use serde_json::{json, Value};

/// The contract's machine-readable form.
const SCHEMA: &str = include_str!("../../contract/profiles.schema.json");
/// Return one of the schema's examples for a definition.
pub(crate) fn example(name: &str, index: usize) -> Value {
    examples(name).into_iter().nth(index).expect(name)
}
/// Return the schema's examples for one definition.
pub(crate) fn examples(name: &str) -> Vec<Value> {
    at(&schema(), &format!("/$defs/{name}/examples")).as_array().cloned().unwrap_or_default()
}
/// Whether `value` is valid against one definition of the schema.
pub(crate) fn matches_schema(name: &str, value: &Value) -> bool {
    let root = json!({"$ref": format!("#/$defs/{name}"), "$defs": at(&schema(), "/$defs")});
    jsonschema::validator_for(&root).expect("schema compiles").is_valid(value)
}
/// A profile of this kind with the default limits.
pub(crate) fn profile(kind: ProfileKind) -> ProfileDescription {
    ProfileDescription {
        data_bytes: 65_536,
        deadline_ms: 120_000,
        kind,
        lookups: false,
        message_bytes: 8192,
        name: kind.to_string(),
        title: kind.to_string(),
    }
}
/// Return the whole schema.
pub(crate) fn schema() -> Value {
    serde_json::from_str(SCHEMA).expect("schema is JSON")
}
