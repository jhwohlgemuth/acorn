//! Portable diagnostics shared by codecs, parsers, and validators.
use crate::util::MimeType;
use alloc::format;
use alloc::string::{String, ToString};
use bon::Builder;
use core::fmt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

/// Diagnostic severity.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum Severity {
    /// Input is invalid; the affected value was rejected, omitted, or defaulted.
    #[default]
    Error,
    /// Input is usable but incomplete or ambiguous.
    Warning,
    /// Informational finding.
    Info,
}
/// One located finding produced while decoding, encoding, parsing, or validating a document.
///
/// Every location field is optional so the same value serves codecs (which know a field path), file parsers (which know a source, file path, and line), and validators.
/// The value stays within clippy's `result_large_err` bound so codecs can return it directly.
/// ### Example
/// ```rust
/// use acorn_core::diagnostic::{Diagnostic, Severity};
///
/// let diagnostic = Diagnostic::invalid_field("status", "must be one of: planned, ready").with_line(Some(4));
/// assert_eq!(diagnostic.code, "invalid-field");
/// assert_eq!(diagnostic.severity, Severity::Error);
/// assert_eq!(diagnostic.to_string(), "status (line 4): `status` must be one of: planned, ready");
/// let located = diagnostic.with_path(Some(".wiki/plan.md".to_string()));
/// assert_eq!(located.to_string(), ".wiki/plan.md (line 4): `status` must be one of: planned, ready");
/// ```
#[derive(Builder, Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields)]
pub struct Diagnostic {
    /// Stable kebab-case diagnostic code.
    pub code: String,
    /// One-based line, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// Human-readable explanation.
    pub message: String,
    /// Where the finding is: a field path such as `meta.title` for codecs, or a file path relative to
    /// [`Diagnostic::source`] for file parsers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Severity.
    #[builder(default)]
    #[serde(default)]
    pub severity: Severity,
    /// Logical source, such as a workspace bucket or document name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}
impl Diagnostic {
    /// Create a decoding diagnostic.
    pub fn decode(message: impl Into<String>) -> Self {
        Self::init().code("deserialize").message(message).build()
    }
    /// Create an encoding diagnostic.
    pub fn encode(message: impl Into<String>) -> Self {
        Self::init().code("serialize").message(message).build()
    }
    /// Create a diagnostic for a document-count mismatch.
    pub fn expected_one(label: &str, count: usize) -> Self {
        Self::init()
            .code("document-count")
            .message(format!("Expected one {label} but found {count}"))
            .build()
    }
    /// Create a diagnostic for a field whose value is invalid, located at the field.
    pub fn invalid_field(field: &str, message: &str) -> Self {
        Self::init()
            .code("invalid-field")
            .path(field.to_string())
            .message(format!("`{field}` {message}"))
            .build()
    }
    /// Create an unsupported-format diagnostic.
    pub fn unsupported(format: &MimeType, label: &str) -> Self {
        Self::init()
            .code("unsupported-format")
            .message(format!("Unsupported {label} format '{format}'"))
            .build()
    }
    /// Replace the line.
    pub fn with_line(self, line: Option<usize>) -> Self {
        Self { line, ..self }
    }
    /// Replace the location path.
    pub fn with_path(self, path: Option<String>) -> Self {
        Self { path, ..self }
    }
    /// Replace the severity.
    pub fn with_severity(self, severity: Severity) -> Self {
        Self { severity, ..self }
    }
    /// Replace the logical source.
    pub fn with_source(self, source: Option<String>) -> Self {
        Self { source, ..self }
    }
}
impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.path.as_deref(), self.line) {
            | (Some(location), Some(line)) => write!(formatter, "{location} (line {line}): {}", self.message),
            | (Some(location), None) => write!(formatter, "{location}: {}", self.message),
            | (None, Some(line)) => write!(formatter, "line {line}: {}", self.message),
            | (None, None) => formatter.write_str(&self.message),
        }
    }
}
