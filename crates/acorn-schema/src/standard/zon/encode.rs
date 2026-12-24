use super::decode::{opens_table, resolves_to_compound};
use super::{validate_encoded, validate_value, Limits, ZonError};
use crate::validation::rules;
use alloc::{format, string::String, string::ToString, vec::Vec};
use serde_json::{Map, Number, Value};

fn canonical_number(value: &Number) -> String {
    let source = value.to_string();
    let lower = source.to_ascii_lowercase();
    match lower.split_once('e') {
        | _ if source.starts_with('-') && source.parse::<f64>().is_ok_and(|value| value == 0.0) => "0".to_string(),
        | None => source,
        | Some((mantissa, exponent)) => expand_exponent(mantissa, exponent.parse::<i32>().unwrap_or_default()),
    }
}
fn encode_compound_value(value: &Value) -> String {
    match value {
        | Value::Array(values) => encode_inline_array(values),
        | Value::Object(fields) => encode_inline_object(fields),
        | _ => encode_inline_value(value),
    }
}
fn encode_csv_string(value: &str) -> String {
    match requires_quotes(value) {
        | false => value.to_string(),
        | true => format!("\"{}\"", escape_csv_string(value)),
    }
}
fn encode_inline_array(values: &[Value]) -> String {
    format!("[{}]", values.iter().map(encode_compound_value).collect::<Vec<_>>().join(","))
}
fn encode_inline_object(fields: &Map<String, Value>) -> String {
    let fields = sorted_fields(fields)
        .into_iter()
        .map(|(key, value)| match value {
            | Value::Object(nested) => format!("{}{}", encode_key(key), encode_inline_object(nested)),
            | _ => format!("{}:{}", encode_key(key), encode_compound_value(value)),
        })
        .collect::<Vec<_>>();
    format!("{{{}}}", fields.join(","))
}
fn encode_inline_value(value: &Value) -> String {
    match value {
        | Value::Array(values) => format!("\"{}\"", escape_outer_compound(&encode_inline_array(values))),
        | Value::Bool(value) => if *value { "T" } else { "F" }.to_string(),
        | Value::Null => "null".to_string(),
        | Value::Number(value) => canonical_number(value),
        | Value::Object(fields) if fields.is_empty() => "\"{}\"".to_string(),
        | Value::Object(fields) => encode_inline_object(fields),
        | Value::String(value) => encode_string(value),
    }
}
fn encode_key(value: &str) -> String {
    match requires_quotes(value) {
        | false => value.to_string(),
        | true => format!("\"{}\"", escape_string(value)),
    }
}
fn encode_root(value: &Value, last_key: Option<&str>) -> String {
    match value {
        | Value::Object(fields) => {
            let fields = sorted_fields(fields);
            fields
                .iter()
                .copied()
                .filter(|(key, _)| Some(key.as_str()) != last_key)
                .chain(fields.iter().copied().filter(|(key, _)| Some(key.as_str()) == last_key))
                .map(|(key, value)| encode_root_field(key, value))
                .collect::<Vec<_>>()
                .join("\n")
        }
        | _ => encode_table(value).unwrap_or_else(|| encode_inline_value(value)),
    }
}
fn encode_root_field(key: &str, value: &Value) -> String {
    let key = encode_key(key);
    match value {
        | Value::Object(fields) if !fields.is_empty() => format!("{key}{}", encode_inline_object(fields)),
        | _ => format!("{key}:{}", encode_table(value).unwrap_or_else(|| encode_inline_value(value))),
    }
}
fn encode_string(value: &str) -> String {
    match resolves_to_compound(value) {
        | true => format!("\"{}\"", escape_string(&format!("\"{}\"", escape_string(value)))),
        | false => encode_key(value),
    }
}
/// Encode an array of uniform flat objects as a table, or return none for any other value.
fn encode_table(value: &Value) -> Option<String> {
    value.as_array().and_then(|rows| {
        table_columns(rows).map(|columns| {
            let names = columns.iter().map(|column| encode_csv_string(column)).collect::<Vec<_>>().join(",");
            let header = format!("@({}):{names}", rows.len());
            let rows = rows.iter().map(|row| {
                columns
                    .iter()
                    .map(|column| encode_table_cell(&row[*column]))
                    .collect::<Vec<_>>()
                    .join(",")
            });
            core::iter::once(header).chain(rows).collect::<Vec<_>>().join("\n")
        })
    })
}
fn encode_table_cell(value: &Value) -> String {
    match value {
        | Value::String(value) => encode_csv_string(value),
        | _ => encode_inline_value(value),
    }
}
pub(super) fn encode_value_with_last_key(value: &Value, last_key: &str, limits: Limits) -> Result<String, ZonError> {
    encode_value_with_limits_and_last_key(value, Some(last_key), limits)
}
pub(super) fn encode_value_with_limits(value: &Value, limits: Limits) -> Result<String, ZonError> {
    encode_value_with_limits_and_last_key(value, None, limits)
}
fn encode_value_with_limits_and_last_key(value: &Value, last_key: Option<&str>, limits: Limits) -> Result<String, ZonError> {
    validate_value(value, 0, limits)
        .and_then(|()| limits.check_table_names(table_name_bytes(value)).map_err(ZonError::from))
        .map(|()| encode_root(value, last_key))
        .and_then(|encoded| validate_encoded(&encoded, limits).map(|()| encoded))
}
fn escape_csv_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
        .replace('"', "\"\"")
}
fn escape_outer_compound(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
fn escape_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}
fn expand_exponent(mantissa: &str, exponent: i32) -> String {
    let negative = mantissa.starts_with('-');
    let unsigned = mantissa.trim_start_matches('-');
    let (whole, fraction) = unsigned.split_once('.').unwrap_or((unsigned, ""));
    let digits = format!("{whole}{fraction}");
    let decimal = whole.len() as i32 + exponent;
    let expanded = if decimal <= 0 {
        format!("0.{}{}", "0".repeat((-decimal) as usize), digits)
    } else if decimal as usize >= digits.len() {
        format!("{}{}", digits, "0".repeat(decimal as usize - digits.len()))
    } else {
        let split = decimal as usize;
        format!("{}.{}", &digits[..split], &digits[split..])
    };
    let normalized = match expanded.contains('.') {
        | true => expanded.trim_end_matches('0').trim_end_matches('.').to_string(),
        | false => expanded,
    };
    let normalized = if normalized.is_empty() { "0".to_string() } else { normalized };
    match negative && normalized != "0" {
        | true => format!("-{normalized}"),
        | false => normalized,
    }
}
fn requires_quotes(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    value.is_empty()
        || value.trim() != value
        || value
            .chars()
            .any(|character| matches!(character, ',' | ':' | '[' | ']' | '{' | '}' | '"' | '\'' | '\\' | '\n' | '\r' | '\t'))
        || matches!(lower.as_str(), "f" | "false" | "nil" | "none" | "null" | "t" | "true")
        || opens_table(value)
        || rules::numeric(value).is_ok()
}
fn sorted_fields(fields: &Map<String, Value>) -> Vec<(&String, &Value)> {
    let mut fields = fields.iter().collect::<Vec<_>>();
    fields.sort_by(|left, right| left.0.cmp(right.0));
    fields
}
/// Return the sorted columns shared by every row, if all rows are flat objects with the same keys.
fn table_columns(rows: &[Value]) -> Option<Vec<&String>> {
    rows.first().and_then(Value::as_object).and_then(|first| {
        let columns = sorted_fields(first).into_iter().map(|(key, _)| key).collect::<Vec<_>>();
        let is_flat = |value: &Value| !value.is_array() && !value.is_object();
        let is_row = |fields: &Map<String, Value>| fields.len() == columns.len() && columns.iter().all(|key| fields.get(*key).is_some_and(is_flat));
        let uniform = rows.iter().all(|row| row.as_object().is_some_and(is_row));
        (!columns.is_empty() && uniform).then_some(columns)
    })
}
/// Count the bytes of column names that decoding the encoded value repeats, once per table row.
fn table_name_bytes(value: &Value) -> usize {
    match value {
        | Value::Array(rows) => table_columns(rows).map_or(0, |columns| rows.len() * columns.iter().map(|column| column.len()).sum::<usize>()),
        | Value::Object(fields) => fields.values().filter(|value| value.is_array()).map(table_name_bytes).sum(),
        | _ => 0,
    }
}
