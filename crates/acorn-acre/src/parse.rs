//! Parse an ACRE document from JSON, JSONC, YAML, or TOML.
//!
//! RON stays behind the `ron` feature and is not parsed here yet.
use crate::AcreConfiguration;
use acorn_core::util::{decode_toml_value, MimeType, ParseOptionsExt};
use alloc::{format, string::String, vec::Vec};
use jsonc_parser::{parse_to_serde_value, ParseOptions};

/// Failure to read an ACRE document, without host error types.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseFailure {
    message: String,
}
impl core::error::Error for ParseFailure {}
impl core::fmt::Display for ParseFailure {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(&self.message)
    }
}
impl ParseFailure {
    /// Return the explanation, including a field path when the parser provided one.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
    fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}
impl AcreConfiguration {
    /// Parse a document in one known syntax.
    pub fn parse(content: &str, format: MimeType) -> Result<Self, ParseFailure> {
        match format {
            | MimeType::Json => Self::parse_json(content),
            | MimeType::Jsonc => Self::parse_jsonc(content),
            | MimeType::Yaml => Self::parse_yaml(content),
            | MimeType::Toml => Self::parse_toml(content),
            | _ => Err(ParseFailure::new(format!("{format} is not a supported ACRE syntax"))),
        }
    }
    fn parse_json(content: &str) -> Result<Self, ParseFailure> {
        eserde::json::from_str(content).map_err(|errors| {
            let details = errors
                .iter()
                .map(|error| format!("{}: {}", error.path().map_or("root".into(), |path| path.to_string()), error.message()))
                .collect::<Vec<_>>()
                .join("\n");
            ParseFailure::new(details)
        })
    }
    fn parse_jsonc(content: &str) -> Result<Self, ParseFailure> {
        let options = ParseOptions::strict_jsonc();
        parse_to_serde_value(content, &options).map_err(|why| ParseFailure::new(format!("JSONC parse error — {why}")))
    }
    fn parse_toml(content: &str) -> Result<Self, ParseFailure> {
        decode_toml_value(content)
            .map_err(|why| format!("Failed to parse ACRE TOML configuration — {why}"))
            .and_then(|value| serde_json::to_string(&value).map_err(|why| format!("Failed to adapt ACRE TOML data — {why}")))
            .and_then(|json| Self::parse_json(&json).map_err(|why| format!("Failed to deserialize ACRE TOML configuration.\n{}", why.message())))
            .map_err(ParseFailure::new)
    }
    fn parse_yaml(content: &str) -> Result<Self, ParseFailure> {
        serde_norway::from_str(content).map_err(|why| ParseFailure::new(format!("YAML error: {why}")))
    }
}
