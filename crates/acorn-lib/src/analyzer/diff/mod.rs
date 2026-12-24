//! Same-standard semantic comparison for supplied ACORN content
use acorn_core::util::{MarkdownDecode, MarkdownSupport, MimeType};
use acorn_diff::{DiffError, JsonDiffOptions, JsonPatch, Limit, UnifiedDiffOptions};
use acorn_schema::{
    codec::DocumentCodec,
    pid::raid,
    standard::rads::ResearchActivity,
    standard::{cff, czml, datacite, dcat, dublin_core::DublinCoreDocument, huwise, invenio, modelkit::kitfile::Kitfile, zon, Standard},
};
use core::{error::Error, fmt};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;

trait StandardDiffExt {
    fn canonical(self, input: &DiffInput<'_>) -> Result<Value, SemanticDiffError>;
    fn detect(input: &DiffInput<'_>) -> Result<Self, SemanticDiffError>
    where
        Self: Sized;
    fn detect_nested_value(value: &Value) -> Option<Self>
    where
        Self: Sized;
    fn render(self, value: &Value, media_type: &MimeType) -> Result<String, SemanticDiffError>;
    fn render_pair(self, before: &Value, after: &Value, media_type: &MimeType) -> Result<(String, String), SemanticDiffError>;
}
/// Semantic diff representation to produce.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum DiffFormat {
    /// RFC 6902 patch over the canonical JSON data model.
    JsonPatch,
    /// Unified text diff of canonical same-standard serialization.
    #[default]
    Unified,
}
/// Result of comparing two inputs.
#[derive(Clone, Debug, PartialEq)]
pub enum SemanticDiff {
    /// RFC 6902 JSON Patch; empty when inputs are semantically equal.
    JsonPatch(JsonPatch),
    /// Unified text diff; empty when inputs are semantically equal.
    Unified(String),
}
/// Failure to perform a requested semantic comparison.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SemanticDiffError {
    /// Input, traversal or output exceeded a default [`acorn_diff`] limit.
    Limit(DiffError),
    /// Content could not be parsed as the selected standard.
    Parse {
        /// Input label.
        label: String,
        /// Parser diagnostic.
        message: String,
    },
    /// Canonical content could not be serialized.
    Serialize(String),
    /// The two inputs use different standards.
    StandardMismatch {
        /// Detected standard of the original input.
        before: Standard,
        /// Detected standard of the revised input.
        after: Standard,
    },
    /// The content's standard could not be detected.
    UnknownStandard {
        /// Input label.
        label: String,
    },
    /// The selected standard does not have a semantic adapter.
    UnsupportedStandard(Standard),
}
/// Supplied text and metadata for one side of a comparison.
#[derive(Clone, Debug)]
pub struct DiffInput<'a> {
    /// Serialized content.
    pub content: &'a str,
    /// Label used in unified diff headers.
    pub label: &'a str,
    /// Serialization format of the content.
    pub media_type: MimeType,
}
impl DiffInput<'_> {
    fn parse_error(&self, message: String) -> SemanticDiffError {
        SemanticDiffError::Parse {
            label: self.label.to_string(),
            message,
        }
    }
    fn parse_typed<T>(&self) -> Result<Value, SemanticDiffError>
    where
        T: DeserializeOwned + Serialize,
    {
        self.parse_untyped().and_then(|value| {
            if value.is_array() {
                serde_json::from_value::<Vec<T>>(value)
                    .map_err(|error| self.parse_error(error.to_string()))
                    .and_then(to_value)
            } else {
                serde_json::from_value::<T>(value)
                    .map_err(|error| self.parse_error(error.to_string()))
                    .and_then(to_value)
            }
        })
    }
    fn parse_untyped(&self) -> Result<Value, SemanticDiffError> {
        let result = match &self.media_type {
            | MimeType::Json | MimeType::LdJson => serde_json::from_str(self.content).map_err(|error| error.to_string()),
            | MimeType::Jsonc => crate::io::jsonc_parse_value(self.content).map_err(|error| error.to_string()),
            | MimeType::JsonLines => self
                .content
                .lines()
                .filter(|line| !line.trim().is_empty())
                .map(serde_json::from_str)
                .collect::<Result<Vec<Value>, _>>()
                .map(Value::Array)
                .map_err(|error| error.to_string()),
            | MimeType::Yaml | MimeType::Cff => serde_norway::from_str(self.content).map_err(|error| error.to_string()),
            | MimeType::Zon => zon::decode_value(self.content).map_err(|error| error.to_string()),
            | _ => Err(format!("unsupported source format {}", self.media_type.file_type())),
        };
        result.map_err(|message| self.parse_error(message))
    }
}
impl SemanticDiff {
    /// Compares two inputs without converting either input to a different standard.
    ///
    /// Automatic unified comparison falls back to a raw text diff when semantic detection or parsing is unavailable.
    /// Explicit-standard and JSON Patch comparisons return the semantic error instead.
    ///
    /// Every path is bounded by the defaults of [`UnifiedDiffOptions`] and [`JsonDiffOptions`]. Each input is checked
    /// against [`UnifiedDiffOptions::max_input_bytes`] before it is parsed. Exceeding any limit returns
    /// [`SemanticDiffError::Limit`]; it never falls back to a raw text diff. Equal texts need no alignment, so they give
    /// an empty unified diff at any line count.
    pub fn compare(before: &DiffInput<'_>, after: &DiffInput<'_>, format: DiffFormat, standard: Option<Standard>) -> Result<Self, SemanticDiffError> {
        let maximum = UnifiedDiffOptions::new().max_input_bytes();
        let limit = Limit::InputBytes;
        let semantic = match before.content.len().max(after.content.len()) > maximum {
            | true => Err(SemanticDiffError::Limit(DiffError::LimitExceeded { limit, maximum })),
            | false => Self::compare_semantic(before, after, format, standard),
        };
        match (format, standard, semantic) {
            | (DiffFormat::Unified, None, Err(why)) if !matches!(why, SemanticDiffError::Limit(_)) => {
                Self::unified(before.content, after.content, before.label, after.label)
            }
            | (_, _, result) => result,
        }
    }
    fn compare_semantic(
        before: &DiffInput<'_>,
        after: &DiffInput<'_>,
        format: DiffFormat,
        requested: Option<Standard>,
    ) -> Result<Self, SemanticDiffError> {
        requested
            .map_or_else(|| Standard::detect(before), Ok)
            .and_then(|before_standard| {
                requested
                    .map_or_else(|| Standard::detect(after), Ok)
                    .map(|after_standard| (before_standard, after_standard))
            })
            .and_then(|(before_standard, after_standard)| match before_standard == after_standard {
                | true => before_standard.canonical(before).and_then(|before_value| {
                    after_standard
                        .canonical(after)
                        .map(|after_value| (before_standard, before_value, after_value))
                }),
                | false => Err(SemanticDiffError::StandardMismatch {
                    before: before_standard,
                    after: after_standard,
                }),
            })
            .and_then(|(standard, before_value, after_value)| match format {
                | DiffFormat::JsonPatch => {
                    let patch = JsonDiffOptions::new().diff(&before_value, &after_value);
                    patch.map(Self::JsonPatch).map_err(SemanticDiffError::Limit)
                }
                | DiffFormat::Unified => standard
                    .render_pair(&before_value, &after_value, &before.media_type)
                    .and_then(|(left, right)| Self::unified(&left, &right, before.label, after.label)),
            })
    }
    fn unified(before: &str, after: &str, before_label: &str, after_label: &str) -> Result<Self, SemanticDiffError> {
        let diff = match before == after {
            | true => Ok(String::new()),
            | false => UnifiedDiffOptions::new().diff(before, after, before_label, after_label),
        };
        diff.map(Self::Unified).map_err(SemanticDiffError::Limit)
    }
}
impl Error for SemanticDiffError {}
impl fmt::Display for SemanticDiffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::Limit(error) => write!(formatter, "could not compare content: {error}"),
            | Self::Parse { label, message } => write!(formatter, "could not parse {label}: {message}"),
            | Self::Serialize(message) => write!(formatter, "could not serialize canonical content: {message}"),
            | Self::StandardMismatch { before, after } => write!(formatter, "standards do not match: {before} and {after}"),
            | Self::UnknownStandard { label } => write!(formatter, "could not detect a metadata standard for {label}"),
            | Self::UnsupportedStandard(standard) => write!(formatter, "semantic diff does not support {standard}"),
        }
    }
}
impl StandardDiffExt for Standard {
    fn canonical(self, input: &DiffInput<'_>) -> Result<Value, SemanticDiffError> {
        match self {
            | Standard::CitationFileFormat => input.parse_typed::<cff::Cff>(),
            | Standard::Czml => input
                .parse_untyped()
                .and_then(|value| serde_json::from_value::<czml::Document>(value).map_err(|error| input.parse_error(error.to_string())))
                .and_then(to_value),
            | Standard::Datacite => input.parse_typed::<datacite::Record>(),
            | Standard::Dcat => input.parse_typed::<dcat::Dataset>(),
            | Standard::DublinCore => DublinCoreDocument::decode(input.content, &input.media_type)
                .map_err(|diagnostics| {
                    input.parse_error(
                        diagnostics
                            .into_iter()
                            .map(|diagnostic| diagnostic.to_string())
                            .collect::<Vec<_>>()
                            .join("\n"),
                    )
                })
                .and_then(to_value),
            | Standard::Huwise => input.parse_typed::<huwise::Dataset>(),
            | Standard::Invenio => input.parse_typed::<invenio::Record>(),
            | Standard::Raid => input.parse_typed::<raid::Metadata>(),
            | Standard::ResearchActivityData if input.media_type.is_markdown() => ResearchActivity::from_markdown(input.content)
                .map_err(|message| input.parse_error(message))
                .and_then(to_value),
            | Standard::ResearchActivityData => input.parse_typed::<ResearchActivity>(),
            | Standard::Kitfile if input.media_type.is_yaml() || input.media_type.is_cff() => Kitfile::from_yaml(input.content)
                .map_err(|error| input.parse_error(error.to_string()))
                .and_then(to_value),
            | Standard::Kitfile | Standard::ModelKit => Kitfile::from_resolved_json(input.content.as_bytes())
                .map_err(|error| input.parse_error(error.to_string()))
                .and_then(to_value),
            | Standard::ApplicationConfigurationResearchEnablement | Standard::Ckan | Standard::Document | Standard::Oci | Standard::Text => {
                Err(SemanticDiffError::UnsupportedStandard(self))
            }
        }
    }
    fn detect(input: &DiffInput<'_>) -> Result<Self, SemanticDiffError> {
        let is_research_activity = input.media_type.is_markdown() && ResearchActivity::is_markdown(input.content);
        let is_dublin_core_format = matches!(input.media_type, MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle);
        let is_dublin_core = is_dublin_core_format && DublinCoreDocument::decode(input.content, &input.media_type).is_ok();
        match (is_research_activity, is_dublin_core) {
            | (true, _) => Ok(Self::ResearchActivityData),
            | (_, true) => Ok(Self::DublinCore),
            | _ => input
                .parse_untyped()
                .ok()
                .and_then(|value| Self::detect_nested_value(&value))
                .ok_or_else(|| SemanticDiffError::UnknownStandard {
                    label: input.label.to_string(),
                }),
        }
    }
    fn detect_nested_value(value: &Value) -> Option<Self> {
        Standard::detect_value(value).or_else(|| match value {
            | Value::Array(values) => {
                let mut standards = values.iter().map(Self::detect_nested_value);
                let first = standards.next().flatten();
                first.filter(|standard| standards.all(|candidate| candidate == Some(*standard)))
            }
            | _ => None,
        })
    }
    fn render(self, value: &Value, media_type: &MimeType) -> Result<String, SemanticDiffError> {
        match (self, media_type) {
            | (Self::DublinCore, _) => serde_json::from_value::<DublinCoreDocument>(value.clone())
                .map_err(|error| SemanticDiffError::Serialize(error.to_string()))
                .and_then(|document| {
                    document
                        .encode(media_type)
                        .map_err(|error| SemanticDiffError::Serialize(error.to_string()))
                }),
            | (Self::ResearchActivityData, MimeType::Markdown) => serde_json::from_value::<ResearchActivity>(value.clone())
                .map_err(|error| SemanticDiffError::Serialize(error.to_string()))
                .map(|activity| activity.to_markdown()),
            | _ => match media_type {
                | MimeType::Json | MimeType::Jsonc | MimeType::LdJson => {
                    serde_json::to_string_pretty(value).map_err(|error| SemanticDiffError::Serialize(error.to_string()))
                }
                | MimeType::JsonLines => value
                    .as_array()
                    .ok_or_else(|| SemanticDiffError::Serialize("JSON Lines requires an array".to_string()))
                    .and_then(|values| {
                        values
                            .iter()
                            .map(serde_json::to_string)
                            .collect::<Result<Vec<_>, _>>()
                            .map(|lines| lines.join("\n") + "\n")
                            .map_err(|error| SemanticDiffError::Serialize(error.to_string()))
                    }),
                | MimeType::Yaml | MimeType::Cff => serde_norway::to_string(value).map_err(|error| SemanticDiffError::Serialize(error.to_string())),
                | MimeType::Zon => zon::encode(value).map_err(|error| SemanticDiffError::Serialize(error.to_string())),
                | _ => Err(SemanticDiffError::Serialize(format!(
                    "unsupported target format {}",
                    media_type.file_type()
                ))),
            },
        }
    }
    fn render_pair(self, before: &Value, after: &Value, media_type: &MimeType) -> Result<(String, String), SemanticDiffError> {
        self.render(before, media_type)
            .and_then(|left| self.render(after, media_type).map(|right| (left, right)))
    }
}
fn to_value<T: Serialize>(value: T) -> Result<Value, SemanticDiffError> {
    serde_json::to_value(value).map_err(|error| SemanticDiffError::Serialize(error.to_string()))
}

#[cfg(test)]
mod tests;
