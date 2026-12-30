//! Convert TOML documents to and from JSON values
//!
//! TOML reaches typed ACORN values through [`serde_json::Value`], so JSON diagnostics and validation rules apply to every format.
use crate::prelude::alloc::{format, String, ToString, Vec};
use ::toml::Table;
use serde_json::{Map, Number, Value};

/// Largest TOML document, in bytes, that [`decode_toml_value`] parses.
///
/// One mebibyte is about fifty times the largest RAD fixture (about 20 KB) and bounds untrusted input before parsing.
pub const MAX_TOML_BYTES: usize = 1024 * 1024;
/// Decode a TOML document into a JSON value.
/// ### Note
/// Date-times become strings in TOML's own notation (RFC 3339 for offset date-times).
/// Input larger than [`MAX_TOML_BYTES`] is rejected before parsing, and so are floats JSON cannot represent (NaN and infinities).
pub fn decode_toml_value(content: &str) -> Result<Value, String> {
    let size = content.len();
    match size > MAX_TOML_BYTES {
        | true => Err(format!("TOML input is {size} bytes, above the {MAX_TOML_BYTES}-byte limit")),
        | false => {
            let parsed = ::toml::from_str::<Table>(content).map_err(|why| why.to_string());
            parsed.and_then(|table| from_toml(toml::Value::Table(table)))
        }
    }
}
/// Encode a JSON object as a TOML document.
/// ### Note
/// Object keys whose value is null are dropped at any depth. A null inside an array, a root that is not an object, and an unsigned integer above `i64::MAX` are rejected.
pub fn encode_toml_value(value: &Value) -> Result<String, String> {
    match value {
        | Value::Object(fields) => to_table(fields).and_then(|table| ::toml::to_string(&table).map_err(|why| why.to_string())),
        | _ => Err("TOML documents must be a table at the root".to_string()),
    }
}
// Recursion depth is bounded by the parser's nesting limit of 80.
fn from_toml(value: toml::Value) -> Result<Value, String> {
    match value {
        | toml::Value::Array(items) => items.into_iter().map(from_toml).collect::<Result<Vec<_>, _>>().map(Value::Array),
        | toml::Value::Boolean(flag) => Ok(Value::Bool(flag)),
        | toml::Value::Datetime(datetime) => Ok(Value::String(datetime.to_string())),
        | toml::Value::Float(number) => {
            let finite = Number::from_f64(number).map(Value::Number);
            finite.ok_or_else(|| format!("TOML float {number} has no JSON representation"))
        }
        | toml::Value::Integer(number) => Ok(Value::from(number)),
        | toml::Value::String(text) => Ok(Value::String(text)),
        | toml::Value::Table(table) => {
            let fields = table.into_iter().map(|(key, value)| from_toml(value).map(|value| (key, value)));
            fields.collect::<Result<Map<_, _>, _>>().map(Value::Object)
        }
    }
}
fn to_table(fields: &Map<String, Value>) -> Result<Table, String> {
    fields
        .iter()
        .filter(|(_, value)| !value.is_null())
        .map(|(key, value)| to_toml(value).map(|value| (key.clone(), value)))
        .collect()
}
fn to_toml(value: &Value) -> Result<toml::Value, String> {
    match value {
        | Value::Array(items) => items.iter().map(to_toml).collect::<Result<Vec<_>, _>>().map(toml::Value::Array),
        | Value::Bool(flag) => Ok(toml::Value::Boolean(*flag)),
        | Value::Number(number) => match (number.as_i64(), number.is_u64()) {
            | (Some(integer), _) => Ok(toml::Value::Integer(integer)),
            | (None, false) => {
                let float = number.as_f64().map(toml::Value::Float);
                float.ok_or_else(|| format!("TOML cannot represent the number {number}"))
            }
            | (None, true) => Err(format!("TOML integers cannot exceed {}; found {number}", i64::MAX)),
        },
        | Value::Object(fields) => to_table(fields).map(toml::Value::Table),
        | Value::String(text) => Ok(toml::Value::String(text.clone())),
        | Value::Null => Err("TOML cannot represent null inside an array".to_string()),
    }
}

#[cfg(test)]
mod tests;
