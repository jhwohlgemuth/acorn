//! Oakley browser assistant: the selected-source projection and consent record of the version 1 contract (`assistant/contract.md`).
use acorn_web::session::SuppliedFile;
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Most diagnostics one request may carry.
pub(crate) const DIAGNOSTIC_LIMIT: usize = 50;
/// Largest serialized `source` object, in bytes.
pub(crate) const SOURCE_LIMIT: usize = 120 * 1024;
const CATEGORIES: [&str; 8] = ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"];
const KINDS: [&str; 2] = ["parse", "validation"];
const LABEL_LIMIT: usize = 256;
const SEVERITIES: [&str; 4] = ["error", "warning", "info", "suggestion"];

/// One diagnostic as the contract projects it; free-form parameters are never sent.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct SharedDiagnostic {
    /// Check category.
    pub category: String,
    /// Diagnostic code, if any.
    pub code: Option<String>,
    /// Parse or validation.
    pub kind: String,
    /// Human-readable message.
    pub message: String,
    /// Document path, if any.
    pub path: Option<String>,
    /// Severity.
    pub severity: String,
}
/// The `source` object of a chat request: exactly the selected text and its bounded validation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct SharedSource {
    /// The selected file's exact text.
    pub content: String,
    /// `sha256:` and the lowercase hex digest of `content`.
    pub fingerprint: String,
    /// Document format, from the path extension.
    pub format: &'static str,
    /// Workspace path, used as a name only.
    pub label: String,
    /// Current validation result, when one exists and is not stale.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub validation: Option<SharedValidation>,
}
/// Bounded validation projection.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct SharedValidation {
    /// Real number of diagnostics, including any left out.
    pub diagnostic_count: usize,
    /// The first diagnostics that fit.
    pub diagnostics: Vec<SharedDiagnostic>,
    /// Whether any diagnostic was left out.
    pub truncated: bool,
    /// Whether the file validated.
    pub valid: bool,
}
/// Identity of a shared file for consent: its name and content fingerprint.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SourceRef {
    /// Content fingerprint.
    pub fingerprint: String,
    /// Workspace path.
    pub label: String,
}
impl SharedDiagnostic {
    /// Projects one WASM diagnostic, or `None` when a field is outside the contract's enumerations.
    pub(crate) fn from_value(value: &Value) -> Option<Self> {
        let text = |name: &str| value.get(name).and_then(Value::as_str).unwrap_or_default();
        let optional = |name: &str, limit: usize| value.get(name).and_then(Value::as_str).map(|item| clip(item, limit));
        let known = CATEGORIES.contains(&text("category")) && KINDS.contains(&text("kind")) && SEVERITIES.contains(&text("severity"));
        (known && !text("message").is_empty()).then(|| Self {
            category: text("category").to_owned(),
            code: optional("code", 128),
            kind: text("kind").to_owned(),
            message: clip(text("message"), 1024),
            path: optional("path", 512),
            severity: text("severity").to_owned(),
        })
    }
}
impl SharedSource {
    /// Projects the selected file and its current validation; `Err` when the text alone exceeds the source budget.
    pub(crate) fn project(file: &SuppliedFile, validation: Option<&Value>) -> Result<Self, String> {
        let bare = Self {
            content: file.content.to_string(),
            fingerprint: fingerprint(&file.content),
            format: format_of(&file.path),
            label: label_of(&file.path),
            validation: None,
        };
        let current = validation.filter(|value| value.get("stale") != Some(&Value::Bool(true)) && value.get("valid").is_some_and(Value::is_boolean));
        let fits = bare.size() <= SOURCE_LIMIT;
        match (fits, current) {
            | (true, Some(value)) => Ok(bare.with_validation(value)),
            | (true, None) => Ok(bare),
            | (false, _) => Err(format!(
                "{} is larger than the 120 KiB that can be shared. Choose a smaller file or turn off sharing.",
                file.path
            )),
        }
    }
    /// Serialized size in bytes.
    pub(crate) fn size(&self) -> usize {
        serde_json::to_vec(self).map_or(usize::MAX, |bytes| bytes.len())
    }
    fn with_validation(self, value: &Value) -> Self {
        let raw = value.get("diagnostics").and_then(Value::as_array).cloned().unwrap_or_default();
        let projected = raw
            .iter()
            .filter_map(SharedDiagnostic::from_value)
            .take(DIAGNOSTIC_LIMIT)
            .collect::<Vec<_>>();
        let empty = Self {
            validation: Some(SharedValidation {
                diagnostic_count: raw.len(),
                diagnostics: Vec::new(),
                truncated: true,
                valid: value.get("valid").and_then(Value::as_bool).unwrap_or(false),
            }),
            ..self
        };
        let room = SOURCE_LIMIT.saturating_sub(empty.size());
        let sizes = projected
            .iter()
            .map(|item| serde_json::to_vec(item).map_or(usize::MAX, |bytes| bytes.len().saturating_add(1)));
        let kept = sizes
            .scan(0usize, |total, size| {
                *total = total.saturating_add(size);
                Some(*total)
            })
            .take_while(|total| *total <= room)
            .count();
        let diagnostics = projected.into_iter().take(kept).collect::<Vec<_>>();
        let validation = empty.validation.clone().map(|base| SharedValidation {
            truncated: diagnostics.len() < raw.len(),
            diagnostics,
            ..base
        });
        Self { validation, ..empty }
    }
}
fn clip(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}
/// `sha256:` followed by the lowercase hex SHA-256 of the UTF-8 bytes.
pub(crate) fn fingerprint(content: &str) -> String {
    format!("sha256:{:x}", Sha256::digest(content.as_bytes()))
}
/// Contract document format for a workspace path.
pub(crate) fn format_of(path: &str) -> &'static str {
    let extension = path
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        | "json" => "json",
        | "jsonc" => "jsonc",
        | "yaml" | "yml" => "yaml",
        | "md" | "markdown" => "markdown",
        | "zon" => "zon",
        | _ => "other",
    }
}
/// The path, keeping its last 256 characters when it is longer.
fn label_of(path: &str) -> String {
    let count = path.chars().count();
    path.chars().skip(count.saturating_sub(LABEL_LIMIT)).collect()
}

#[cfg(test)]
#[path = "tests/assistant.rs"]
mod tests;
