//! Values shared by the crate's tests, read from the wire contract's JSON Schema.
use crate::contract::ChatRequest;
use serde_json::{json, Value};

/// The contract's machine-readable form.
const SCHEMA: &str = include_str!("../../acorn-web/assistant/bridge.schema.json");
/// Return the value at a JSON pointer that must exist.
pub(crate) fn at<'a>(value: &'a Value, pointer: &str) -> &'a Value {
    value.pointer(pointer).expect(pointer)
}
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
/// Parse a JSON value as a chat request.
pub(crate) fn parse(value: &Value) -> Option<ChatRequest> {
    ChatRequest::parse(value.to_string().as_bytes())
}
/// Replace the value at a JSON pointer that must exist.
pub(crate) fn replace(value: &mut Value, pointer: &str, new: Value) {
    *value.pointer_mut(pointer).expect(pointer) = new;
}
/// Return the schema's grounded example request with another message.
pub(crate) fn request(message: &str) -> ChatRequest {
    let mut request = parse(&example("ChatRequest", 1)).expect("example request");
    request.message = message.to_string();
    request
}
fn schema() -> Value {
    serde_json::from_str(SCHEMA).expect("schema is JSON")
}
