//! Convert data between file formats without applying a metadata standard
//!
//! Fields keep their names, values and nesting. JSON, JSONC and YAML also keep their source order; TOML and ZON sort them.
//! Comments are not kept.
use crate::codec::{decode_value, encode_value};
use acorn_core::prelude::{format, String, ToString, Vec};
use acorn_core::util::MimeType;
use acorn_core::Diagnostic;
use serde_norway::Value;

/// Name used in place of a metadata standard when data converts between formats without one.
pub const ANY_STANDARD: &str = "any";
/// Formats [`StructuredData`] reads, in the order [`StructuredData::infer`] tries them.
///
/// JSON-LD is read as JSON and CFF as YAML, so [`StructuredData::infer`] never reports either.
pub const READABLE_FORMATS: [MimeType; 7] = [
    MimeType::Json,
    MimeType::Jsonc,
    MimeType::Toml,
    MimeType::Yaml,
    MimeType::Zon,
    MimeType::LdJson,
    MimeType::Cff,
];
/// Formats [`StructuredData`] writes.
pub const WRITABLE_FORMATS: [MimeType; 5] = [MimeType::Json, MimeType::Jsonc, MimeType::Toml, MimeType::Yaml, MimeType::Zon];
/// A value that an output format cannot represent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DataLoss {
    /// Path of the field, such as `sites[0].name`.
    pub field: String,
    /// What happens to the value.
    pub reason: &'static str,
}
/// An object or a list read from a file format, without a metadata standard.
///
/// ### Examples
/// ```rust
/// use acorn_core::util::MimeType;
/// use acorn_schema::structured_data::StructuredData;
///
/// let yaml = StructuredData::decode(r#"{"name": "Site", "depth": 3}"#, &MimeType::Json).and_then(|data| data.encode(&MimeType::Yaml));
/// assert_eq!(yaml.ok().as_deref(), Some("name: Site\ndepth: 3\n"));
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct StructuredData(Value);
impl StructuredData {
    /// Read `content` as `format`
    pub fn decode(content: &str, format: &MimeType) -> Result<Self, Diagnostic> {
        let decoded = match format {
            | MimeType::Json | MimeType::LdJson => serde_json::from_str(content).map_err(|error| error.to_string()),
            | MimeType::Jsonc => {
                let options = Default::default();
                jsonc_parser::parse_to_serde_value(content, &options).map_err(|error| error.to_string())
            }
            | MimeType::Cff | MimeType::Yaml => decode_yaml(content).map_err(|error| error.to_string()),
            | _ => decode_canonical(content, format),
        };
        decoded.map_err(Diagnostic::decode).and_then(|value| match value {
            | Value::Mapping(_) | Value::Sequence(_) => Ok(Self(value)),
            | _ => Err(Diagnostic::decode("the top level must be an object or a list")),
        })
    }
    /// Write the data as `format`
    pub fn encode(&self, format: &MimeType) -> Result<String, Diagnostic> {
        match format {
            | MimeType::Json | MimeType::Jsonc => serde_json::to_string_pretty(&self.0).map_err(|error| Diagnostic::encode(error.to_string())),
            | MimeType::Yaml => serde_norway::to_string(&self.0).map_err(|error| Diagnostic::encode(error.to_string())),
            | _ => self.to_json().and_then(|value| encode_value(&value, format)),
        }
    }
    /// Find the first of [`READABLE_FORMATS`] that reads `content`, with the data it holds.
    ///
    /// Only JSON may be empty: blank text and lone `#` comments are also valid, empty TOML.
    pub fn infer(content: &str) -> Option<(MimeType, Self)> {
        // Markup can hold a colon and a space, which YAML would read as a field.
        let markup = content.trim_start().starts_with('<');
        READABLE_FORMATS
            .into_iter()
            .filter(|_| !markup)
            .filter_map(|format| Self::decode(content, &format).ok().map(|data| (format, data)))
            .find(|(format, data)| *format == MimeType::Json || !data.is_empty())
    }
    /// Whether the object or list holds nothing.
    pub fn is_empty(&self) -> bool {
        match &self.0 {
            | Value::Mapping(fields) => fields.is_empty(),
            | Value::Sequence(items) => items.is_empty(),
            | _ => true,
        }
    }
    /// List the values that [`StructuredData::encode`] drops or replaces when it writes `format`.
    pub fn losses(&self, format: &MimeType) -> Vec<DataLoss> {
        value_losses(&self.0, String::new(), format)
    }
    fn to_json(&self) -> Result<serde_json::Value, Diagnostic> {
        serde_json::to_value(&self.0).map_err(|error| Diagnostic::encode(error.to_string()))
    }
}
/// Read a format whose fields arrive sorted, through the shared JSON-value codec.
fn decode_canonical(content: &str, format: &MimeType) -> Result<Value, String> {
    decode_value(content, format)
        .map_err(|error| error.to_string())
        .and_then(|value| serde_norway::to_value(value).map_err(|error| error.to_string()))
}
/// Read YAML with its merge keys (`<<`) applied.
fn decode_yaml(content: &str) -> Result<Value, serde_norway::Error> {
    serde_norway::from_str::<Value>(content).and_then(|mut value| value.apply_merge().map(|()| value))
}
fn field_losses(key: &Value, field: &Value, parent: &str, format: &MimeType) -> Vec<DataLoss> {
    let name = match key {
        | Value::String(name) => name.clone(),
        | other => serde_norway::to_string(other).unwrap_or_default().trim().to_string(),
    };
    let path = if parent.is_empty() { name } else { format!("{parent}.{name}") };
    if *format == MimeType::Toml && field.is_null() {
        let reason = "TOML has no null value, so the field is left out";
        [DataLoss { field: path, reason }].into()
    } else {
        value_losses(field, path, format)
    }
}
fn value_losses(value: &Value, path: String, format: &MimeType) -> Vec<DataLoss> {
    match value {
        | Value::Mapping(fields) => {
            let losses = fields.iter().flat_map(|(key, field)| field_losses(key, field, &path, format));
            losses.collect()
        }
        | Value::Number(number) if *format != MimeType::Yaml && !number.is_finite() => {
            let reason = "the format has no value for infinity or not-a-number, so it is treated as null";
            [DataLoss { field: path, reason }].into()
        }
        | Value::Sequence(items) => {
            let indexed = items.iter().enumerate();
            indexed
                .flat_map(|(index, item)| value_losses(item, format!("{path}[{index}]"), format))
                .collect()
        }
        | Value::Tagged(tagged) => value_losses(&tagged.value, path, format),
        | _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
