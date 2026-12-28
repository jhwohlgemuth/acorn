//! Check result types and helpers for analyzer output
use super::error::ErrorKind;
#[cfg(feature = "analysis")]
use super::error::{DocumentTarget, ValidatorIssues};
use super::fair::{FairDetails, FairIndicatorId, FairState};
use super::readability::score::{ReadabilityScore, ReadabilitySeverity};
use super::readability::ReadabilityType;
use super::vale::ValeOutputItemSeverity;
use crate::{check, check_err, check_ok};
#[cfg(feature = "analysis")]
use acorn_core::util::MimeType;
#[cfg(feature = "analysis")]
use acorn_core::validation::ValidationError as PortableValidationError;
use acorn_core::{
    prelude::{format, vec, Box, String, ToString, Vec},
    Noul, Severity,
};
use acorn_macros::With;
#[cfg(feature = "analysis")]
use acorn_schema::codec::DocumentCodec;
#[cfg(feature = "analysis")]
use acorn_schema::hardware::UnknownHardware;
use acorn_schema::pid::raid;
#[cfg(feature = "analysis")]
use acorn_schema::standard::crosswalk::mapping::{
    datacite_to_dcat, datacite_to_huwise, datacite_to_invenio, dcat_to_datacite, huwise_to_datacite, invenio_to_datacite,
};
#[cfg(feature = "analysis")]
use acorn_schema::standard::crosswalk::{Conversion, ConversionWarning, Crosswalk, CrosswalkError, FieldMapping, Fields, SchemaExtractor};
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::standard::Standard;
#[cfg(feature = "analysis")]
use acorn_schema::standard::{ckan, datacite, dcat, dublin_core::DublinCoreDocument, huwise, invenio};
#[cfg(feature = "analysis")]
use acorn_schema::validation::ValidationReport;
use acorn_schema::vocabulary::{
    VocabularyError, VocabularyFuzzyMode, VocabularyKind, VocabularyOptions, VocabularyOutcome, VocabularyReport, VocabularyResolution,
    VocabularyResolver,
};
#[cfg(feature = "analysis")]
use acorn_schema::{OneOrMany, OneOrManyCodec};
use alloc::borrow::Cow;
use bon::Builder;
use core::str::FromStr;
use derive_more::Display;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{EnumIs, EnumIter, VariantNames};
use validator::{Validate, ValidationError, ValidationErrors, ValidationErrorsKind};

/// Utility type alias for a vector of [`ConversionWarning`]
#[cfg(feature = "analysis")]
pub type ConversionWarnings = Vec<ConversionWarning>;
/// Trait for converting values to an ordered batch of checks.
#[cfg(feature = "analysis")]
pub trait IntoChecks {
    /// Convert to an ordered batch of checks.
    fn to_checks(&self, uri: Option<String>) -> CheckBatch;
}
/// Portable category capabilities implemented by a metadata standard.
pub trait StandardCheckCapabilities {
    /// Return whether the standard supports the selected check category.
    fn supports_check(self, category: &CheckCategory) -> bool;
}
/// Crosswalk behavior implemented for portable metadata standards.
#[cfg(feature = "analysis")]
pub trait StandardCrosswalk {
    /// Convert serialized content to another standard.
    fn crosswalk(&self, content: &str, mime: MimeType, target: Standard, target_mime: MimeType) -> Result<String, CrosswalkError>;
    /// Convert serialized content and return field-level loss warnings.
    fn crosswalk_with_warnings(
        &self,
        content: &str,
        mime: MimeType,
        target: Standard,
        target_mime: MimeType,
    ) -> Result<Conversion<String>, CrosswalkError>;
    #[doc(hidden)]
    fn collect_crosswalk_warnings(&self, content: &str, mime: &MimeType, target: Standard) -> Result<ConversionWarnings, CrosswalkError>;
    #[doc(hidden)]
    fn unsupported_crosswalk(&self, target: Standard) -> CrosswalkError;
}
#[cfg(feature = "analysis")]
/// Convert portable validation reports into analyzer checks.
pub trait ValidationReportExt {
    /// Convert the report into ordered analyzer checks.
    fn checks(self, uri: Option<String>) -> CheckBatch;
}
/// Various check categories available for validating research activity data
#[derive(Clone, Debug, Default, Deserialize, Display, EnumIs, EnumIter, Eq, JsonSchema, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum CheckCategory {
    /// Schema validation check
    #[default]
    #[display("schema")]
    Schema,
    /// Website availability check
    #[display("link")]
    Link,
    /// Static analysis of prose
    #[display("prose")]
    Prose,
    /// Quality control and data consistency check
    #[display("quality")]
    Quality,
    /// Compute resource compatibility check
    #[display("compute")]
    Compute,
    /// FAIR data support assessment
    #[display("fair")]
    Fair,
    /// Readability check using one of several metrics
    #[display("readability")]
    Readability,
    /// Metadata crosswalk conversion warning
    #[display("crosswalk")]
    Crosswalk,
}
#[derive(Clone, Copy, Debug, Default, EnumIs, Eq, PartialEq)]
/// Rendering behavior associated with a check.
pub enum CheckKind {
    /// Standard category-specific rendering.
    #[default]
    Standard,
    /// Identifier discovery and persistence lifecycle rendering.
    Lifecycle,
}
/// Severity level of a check result
#[derive(Clone, Debug, Default, Deserialize, Display, EnumIter, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckSeverity {
    /// Hard error requiring immediate attention
    #[default]
    #[display("error")]
    Error,
    /// Informational message
    #[display("info")]
    Info,
    /// Advisory suggestion to improve content quality
    #[display("suggestion")]
    Suggestion,
    /// Content issue that should be addressed
    #[display("warning")]
    Warning,
}
/// Whether a diagnostic came from parsing or validation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DiagnosticKind {
    /// The document could not be parsed.
    Parse,
    /// The document parsed and broke a rule.
    Validation,
}
/// Data structure for holding the result of a schema validation check
#[derive(Builder, Clone, Debug, With)]
#[builder(start_fn = init, on(String, into))]
#[cfg_attr(not(feature = "analysis"), allow(dead_code))]
pub struct Check {
    /// Position of this issue in rendered output
    #[builder(default = 0)]
    pub index: usize,
    /// Check category
    pub category: CheckCategory,
    /// Optional controlled-vocabulary advisory.
    #[with(some)]
    pub vocabulary_advisory: Option<Box<VocabularyAdvisory>>,
    /// Unified issue location for checks (prose location or schema path)
    pub locator: Option<String>,
    /// Per-item normalized prose locations retained without host document state.
    #[builder(default)]
    pub prose_locators: Vec<Option<String>>,
    /// Textual context of check (e.g., paragraph where prose issues were found)
    #[with(some)]
    pub context: Option<String>,
    /// Internal payload used by check-specific renderers (e.g., prose source text)
    #[with(some)]
    pub data: Option<String>,
    /// Structured FAIR assessment payload.
    #[with(skip)]
    pub(super) fair_details: Option<Box<FairDetails>>,
    /// Rendering behavior associated with this check.
    #[builder(default)]
    pub kind: CheckKind,
    /// Whether or not the check was successful
    #[builder(default = false)]
    pub success: bool,
    /// Severity of the check result
    #[builder(default)]
    pub severity: CheckSeverity,
    /// HTTP status code
    pub status_code: Option<String>,
    /// Errors and issues found during check
    pub errors: Option<ErrorKind>,
    /// Path of file being validated
    pub uri: Option<String>,
    /// Stable rule identifier when supplied by a built-in or extension check.
    #[with(some)]
    pub rule_id: Option<String>,
    /// Message related to or description of validation issue (e.g., key name of invalid value, result of validation, etc.)
    #[builder(default = "".to_string())]
    pub message: String,
}
/// Ordered collection of analyzer checks.
#[derive(Clone, Debug, Default)]
pub struct CheckBatch(Vec<Check>);
/// One diagnostic as Oakley shares it: the record the browser validator reports, without its free-form parameters.
///
/// `code` and `path` are required and may be null.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CheckDiagnostic {
    /// Check category.
    pub category: CheckCategory,
    /// Rule code.
    #[serde(deserialize_with = "Option::deserialize")]
    pub code: Option<String>,
    /// Whether parsing or validation produced the finding.
    pub kind: DiagnosticKind,
    /// Description of the finding.
    pub message: String,
    /// Location in the document.
    #[serde(deserialize_with = "Option::deserialize")]
    pub path: Option<String>,
    /// Severity.
    pub severity: CheckSeverity,
}
/// Additive issue counts for analyzer checks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CheckSummary {
    /// Compute resource compatibility issue count.
    pub compute: usize,
    /// FAIR assessment issue count.
    pub fair: usize,
    /// Schema validation issue count.
    pub schema: usize,
    /// Link issue count.
    pub link: usize,
    /// Prose issue count.
    pub prose: usize,
    /// Quality issue count.
    pub quality: usize,
    /// Readability issue count.
    pub readability: usize,
    /// Metadata crosswalk warning count.
    pub crosswalk: usize,
}
/// Portable analyzer finding emitted by built-in and extension checks.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Finding {
    /// Analyzer category responsible for this finding.
    pub category: CheckCategory,
    /// Textual evidence or source context.
    pub context: Option<String>,
    /// Structured FAIR details when the category is [`CheckCategory::Fair`].
    pub fair: Option<Box<FairDetails>>,
    /// Optional source or metadata locator.
    pub locator: Option<String>,
    /// Human-readable result or remediation.
    pub message: String,
    /// Stable rule identifier.
    pub rule_id: String,
    /// Finding severity.
    pub severity: CheckSeverity,
    /// Whether supplied evidence satisfies the check.
    pub success: bool,
    /// Optional resource URI.
    pub uri: Option<String>,
}
/// Ordered collection of analyzer findings.
#[cfg_attr(feature = "exec", derive(validator::Validate))]
#[cfg_attr(feature = "exec", validate(schema(function = "Findings::is_valid", skip_on_field_errors = false)))]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Findings {
    #[cfg_attr(feature = "exec", validate(nested))]
    values: Vec<Finding>,
}
/// Structured controlled-vocabulary evidence attached to a check.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct VocabularyAdvisory {
    /// At most three distinct canonical candidates.
    pub candidates: Vec<VocabularyAdvisoryCandidate>,
    /// Whether the eligible candidate search completed.
    pub complete: bool,
    /// Edit distance for the leading candidate when available.
    pub edit_distance: Option<usize>,
    /// Exact, alias, identifier, normalized, or fuzzy evidence kind.
    pub evidence: Option<String>,
    /// Effective fuzzy mode.
    pub mode: VocabularyFuzzyMode,
    /// Similarity method or typed lookup for the leading result.
    pub method: Option<String>,
    /// Resolver outcome.
    pub outcome: VocabularyOutcome,
    /// Original authored value.
    pub original: String,
    /// Stable matching-policy revision.
    pub policy_revision: String,
    /// Declared canonical replacement when accepted.
    pub replacement: Option<String>,
    /// Difference from the runner-up distinct canonical candidate.
    pub runner_up_margin: Option<Noul>,
    /// Similarity score for the leading result.
    pub score: Option<Noul>,
    /// Stable source-document locator.
    pub source_locator: String,
    /// Payload schema version.
    pub version: u8,
    /// Controlled-vocabulary identity.
    pub vocabulary: String,
    /// Embedded vocabulary revision.
    pub vocabulary_revision: String,
    /// Stable algorithm or typed-lookup variant for the leading result.
    pub variant: Option<String>,
}
/// Bounded canonical candidate attached to a vocabulary advisory.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct VocabularyAdvisoryCandidate {
    /// Declared canonical value.
    pub canonical: String,
    /// Edit distance when the matching method reports one.
    pub edit_distance: Option<usize>,
    /// Stable vocabulary locator.
    pub locator: String,
    /// Declared term that produced the candidate.
    pub matched: String,
    /// Similarity method or typed lookup.
    pub method: String,
    /// Similarity score from zero through one.
    pub score: Noul,
    /// Stable algorithm or typed-lookup variant.
    pub variant: String,
}
impl Check {
    /// Convert one controlled-vocabulary resolution into an advisory check when action is warranted.
    pub fn from_vocabulary_resolution(
        report: &VocabularyReport,
        resolution: &VocabularyResolution,
        strict: Option<&VocabularyResolution>,
        uri: &str,
    ) -> Option<Self> {
        let original = resolution.input.as_str();
        let details = match resolution.outcome {
            | VocabularyOutcome::ExactAlias | VocabularyOutcome::ExactIdentifier | VocabularyOutcome::FuzzyAccepted => {
                resolution.canonical.as_deref().map(|replacement| {
                    let relaxed_only = report.fuzzy == VocabularyFuzzyMode::Relaxed
                        && !strict.is_some_and(|value| value.outcome.is_accepted() && value.canonical.as_deref() == Some(replacement));
                    let rule_id = match relaxed_only {
                        | true => "vocabulary.relaxed-match",
                        | false => "vocabulary.canonical-change",
                    };
                    let severity = match relaxed_only {
                        | true => CheckSeverity::Warning,
                        | false => CheckSeverity::Info,
                    };
                    (
                        format!("Use canonical vocabulary value '{replacement}' instead of '{original}'."),
                        rule_id,
                        severity,
                    )
                })
            }
            | VocabularyOutcome::ExactCanonical if resolution.canonical.as_deref() != Some(original) => {
                resolution.canonical.as_deref().map(|replacement| {
                    (
                        format!("Use canonical vocabulary value '{replacement}' instead of '{original}'."),
                        "vocabulary.canonical-change",
                        CheckSeverity::Info,
                    )
                })
            }
            | VocabularyOutcome::Ambiguous => {
                let candidates = resolution
                    .candidates
                    .iter()
                    .take(3)
                    .map(|candidate| candidate.canonical.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                Some((
                    format!("Vocabulary value '{original}' is ambiguous; candidates: {candidates}."),
                    "vocabulary.ambiguous",
                    CheckSeverity::Warning,
                ))
            }
            | VocabularyOutcome::ResourceLimited => Some((
                format!("Vocabulary matching did not complete for '{original}' within configured resource limits."),
                "vocabulary.resource-limited",
                CheckSeverity::Warning,
            )),
            | VocabularyOutcome::ExactCanonical | VocabularyOutcome::Invalid | VocabularyOutcome::Unmatched => None,
        };
        details.map(|(message, rule_id, severity)| {
            check!(
                CheckCategory::Prose,
                false,
                context: original.to_string(),
                message: message,
                severity: severity,
                uri: uri.to_string()
            )
            .with_locator(resolution.source_locator.clone())
            .with_rule_id(rule_id)
            .with_vocabulary_advisory(VocabularyAdvisory::new(report, resolution))
        })
    }
    /// Returns whether this check represents a failure (not successful and severity warrants failure)
    pub fn is_failure(&self) -> bool {
        !self.success && self.severity.is_failure()
    }
    /// Returns whether this check is a warning that is reported without failing the record.
    pub fn is_advisory(&self) -> bool {
        self.success && matches!(self.severity, CheckSeverity::Warning)
    }
    /// Returns a function that filters checks based on the given log level threshold
    pub fn is_visible_at(level: Option<u8>) -> impl Fn(&Check) -> bool {
        move |check: &Check| check.severity.is_visible_at(level)
    }
    /// Returns the number of errors
    pub fn issue_count(&self) -> usize {
        match self.category {
            | CheckCategory::Fair => usize::from(!self.success),
            | CheckCategory::Compute | CheckCategory::Link | CheckCategory::Quality | CheckCategory::Readability => 1,
            | CheckCategory::Prose => {
                if let Some(kind) = &self.errors {
                    match kind {
                        | ErrorKind::Vale(values) => values.len(),
                        | _ => 1,
                    }
                } else if !self.message.is_empty() {
                    1
                } else {
                    0
                }
            }
            | CheckCategory::Schema => {
                if let Some(kind) = &self.errors {
                    match kind {
                        | ErrorKind::Validator(content) => content.len(),
                        | _ => 0,
                    }
                } else {
                    0
                }
            }
            | CheckCategory::Crosswalk => {
                if self.success {
                    0
                } else {
                    1
                }
            }
        }
    }
    /// Return the structured FAIR finding associated with this check.
    pub fn fair_details(&self) -> Option<&FairDetails> {
        self.fair_details.as_deref()
    }
}
impl From<FairDetails> for Check {
    fn from(value: FairDetails) -> Self {
        Finding::from(value).into()
    }
}
impl From<Finding> for Check {
    fn from(value: Finding) -> Self {
        Self {
            index: 0,
            category: value.category,
            vocabulary_advisory: None,
            locator: value.locator,
            prose_locators: Vec::new(),
            context: value.context,
            data: None,
            fair_details: value.fair,
            kind: CheckKind::Standard,
            success: value.success,
            severity: value.severity,
            status_code: None,
            errors: None,
            uri: value.uri,
            rule_id: Some(value.rule_id),
            message: value.message,
        }
    }
}
impl CheckBatch {
    /// Create an empty batch.
    pub fn empty() -> Self {
        Self(Vec::new())
    }
    /// Create a batch containing one check.
    pub fn single(check: Check) -> Self {
        Self(vec![check])
    }
    /// Convert schema parse diagnostics into checks.
    #[cfg(feature = "analysis")]
    pub fn schema_parse_failure_checks(diagnostic: impl ToString, uri: Option<String>) -> Self {
        diagnostic
            .to_string()
            .lines()
            .map(|line| check_err!(CheckCategory::Schema, context: line.to_string()).with_uri(uri.clone()))
            .collect()
    }
    /// Resolve located vocabulary values into an ordered batch of advisory checks.
    pub fn resolve_vocabulary(kind: VocabularyKind, values: Vec<(String, String)>, mode: VocabularyFuzzyMode, uri: &str) -> Self {
        match values.is_empty() || mode == VocabularyFuzzyMode::Off {
            | true => Self::empty(),
            | false => match VocabularyResolver::embedded(kind) {
                | Err(error) => CheckCategory::Prose.failure_checks(error, Some(uri.to_string())),
                | Ok(resolver) => Self::resolve_vocabulary_with(&resolver, values, mode, uri),
            },
        }
    }
    /// Resolve located values with a caller-prepared vocabulary.
    pub fn resolve_vocabulary_with(resolver: &VocabularyResolver, values: Vec<(String, String)>, mode: VocabularyFuzzyMode, uri: &str) -> Self {
        match values.is_empty() || mode == VocabularyFuzzyMode::Off {
            | true => Self::empty(),
            | false => match resolver.resolve_located(
                values.clone(),
                VocabularyOptions {
                    fuzzy: mode,
                    ..Default::default()
                },
            ) {
                | Err(error) => CheckCategory::Prose.failure_checks(error, Some(uri.to_string())),
                | Ok(report) => {
                    let strict = match mode {
                        | VocabularyFuzzyMode::Relaxed => resolver
                            .resolve_located(
                                values,
                                VocabularyOptions {
                                    fuzzy: VocabularyFuzzyMode::Strict,
                                    ..Default::default()
                                },
                            )
                            .ok(),
                        | VocabularyFuzzyMode::Off | VocabularyFuzzyMode::Strict => None,
                    };
                    report
                        .resolutions
                        .iter()
                        .enumerate()
                        .filter_map(|(index, resolution)| {
                            let indices = strict.as_ref().and_then(|value| value.resolutions.get(index));
                            Check::from_vocabulary_resolution(&report, resolution, indices, uri)
                        })
                        .collect()
                }
            },
        }
    }
    /// Resolve every authored vocabulary surface using a caller-supplied resolver loader.
    pub fn resolve_research_activity_vocabulary<F>(data: &ResearchActivity, mode: VocabularyFuzzyMode, uri: &str, mut resolver: F) -> Self
    where
        F: FnMut(VocabularyKind) -> Result<VocabularyResolver, VocabularyError>,
    {
        let fields = [
            (
                VocabularyKind::Keywords,
                data.meta
                    .keywords
                    .iter()
                    .enumerate()
                    .filter(|(_, value)| value.is_acorn_term())
                    .map(|(index, value)| (format!("meta.keywords[{index}]"), value.subject.clone()))
                    .collect(),
            ),
            (
                VocabularyKind::Organizations,
                core::iter::once(("contact.organization".to_string(), data.contact.organization.clone()))
                    .chain(
                        data.contact
                            .affiliation
                            .iter()
                            .map(|value| ("contact.affiliation".to_string(), value.clone())),
                    )
                    .collect(),
            ),
            (
                VocabularyKind::Partners,
                data.meta
                    .partners
                    .iter()
                    .flat_map(|values| values.iter())
                    .enumerate()
                    .map(|(index, value)| (format!("meta.partners[{index}]"), value.clone()))
                    .collect(),
            ),
            (
                VocabularyKind::Sponsors,
                data.meta
                    .funders
                    .iter()
                    .flat_map(|values| values.iter())
                    .enumerate()
                    .map(|(index, value)| (format!("meta.funders[{index}].name"), value.name.clone()))
                    .collect(),
            ),
            (
                VocabularyKind::Technology,
                data.meta
                    .technology
                    .iter()
                    .enumerate()
                    .map(|(index, value)| (format!("meta.technology[{index}]"), value.clone()))
                    .collect(),
            ),
        ];
        fields
            .into_iter()
            .map(|(kind, values)| match resolver(kind) {
                | Ok(resolver) => Self::resolve_vocabulary_with(&resolver, values, mode, uri),
                | Err(error) => CheckCategory::Prose.failure_checks(error, Some(uri.to_string())),
            })
            .collect()
    }
    /// Warn about hardware names and properties that ACORN does not know, without failing the record.
    pub fn unknown_hardware(source: &str, format: &MimeType, uri: &str) -> Self {
        let unknown = ResearchActivity::unknown_hardware(source, format).into_iter().map(|unknown| {
            let message = unknown.to_string();
            let (name, path, rule) = match unknown {
                | UnknownHardware::Name { name, path } => (name, path, "hardware.unknown-name"),
                | UnknownHardware::Property { name, path, .. } => (name, path, "hardware.unknown-property"),
            };
            check!(
                CheckCategory::Schema,
                true,
                context: name,
                message: message,
                severity: CheckSeverity::Warning,
                uri: uri.to_string()
            )
            .with_locator(Some(path))
            .with_rule_id(rule)
        });
        unknown.collect()
    }
    /// Combine two batches while preserving their left-to-right order.
    pub fn combine(self, other: Self) -> Self {
        Self(self.0.into_iter().chain(other.0).collect())
    }
    /// Resolve command completion from issue state and failure policy.
    pub fn finish_status(&self, no_fail: bool) -> Result<(), usize> {
        match no_fail || !self.iter().any(Check::is_failure) {
            | true => Ok(()),
            | false => Err(self.len()),
        }
    }
    /// Borrow the checks in this batch as a slice.
    pub fn as_slice(&self) -> &[Check] {
        &self.0
    }
    /// Iterate over borrowed checks in insertion order.
    pub fn iter(&self) -> core::slice::Iter<'_, Check> {
        self.0.iter()
    }
    /// Return the number of checks in this batch.
    pub fn len(&self) -> usize {
        self.0.len()
    }
    /// Return whether this batch contains no checks.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Convert this batch into its ordered vector representation.
    pub fn into_vec(self) -> Vec<Check> {
        self.0
    }
}
impl core::iter::FromIterator<Check> for CheckBatch {
    fn from_iter<T: IntoIterator<Item = Check>>(iter: T) -> Self {
        Self(iter.into_iter().collect())
    }
}
impl core::iter::FromIterator<CheckBatch> for CheckBatch {
    fn from_iter<T: IntoIterator<Item = CheckBatch>>(iter: T) -> Self {
        Self(iter.into_iter().flat_map(CheckBatch::into_iter).collect())
    }
}
impl From<Vec<Check>> for CheckBatch {
    fn from(checks: Vec<Check>) -> Self {
        Self(checks)
    }
}
impl IntoIterator for CheckBatch {
    type Item = Check;
    type IntoIter = alloc::vec::IntoIter<Check>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl<'a> IntoIterator for &'a CheckBatch {
    type Item = &'a Check;
    type IntoIter = core::slice::Iter<'a, Check>;
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
impl CheckCategory {
    /// Convert a category-specific diagnostic into one failed check.
    pub fn failure_checks(self, diagnostic: impl ToString, uri: Option<String>) -> CheckBatch {
        CheckBatch::single(check_err!(self, context: diagnostic.to_string()).with_uri(uri))
    }
    /// Return whether a category name is supported as a validation skip option.
    pub fn is_supported_skip_name<T: AsRef<str> + ?Sized>(value: &T) -> bool {
        matches!(value.as_ref(), "fair" | "prose" | "readability" | "schema")
    }
    /// Returns `true` if this category appears in the given list of category items
    pub fn is_in(&self, items: &[String]) -> bool {
        items.iter().any(|value| Self::from(value.as_str()) == *self)
    }
    /// Return the user-facing category label.
    pub const fn label(&self) -> &'static str {
        match self {
            | Self::Compute => "Compute",
            | Self::Crosswalk => "Crosswalk",
            | Self::Fair => "Fair",
            | Self::Link => "Link",
            | Self::Prose => "Prose",
            | Self::Quality => "Quality",
            | Self::Readability => "Readability",
            | Self::Schema => "Schema",
        }
    }
    #[cfg_attr(not(feature = "analysis"), allow(dead_code))]
    /// Return the default message for this category.
    pub fn message(&self) -> &'static str {
        match self {
            | Self::Compute => "Compute",
            | Self::Link => "URL",
            | Self::Prose => "Prose",
            | Self::Quality => "Quality",
            | Self::Fair => "FAIR support",
            | Self::Readability => "Readability",
            | Self::Schema => "Deserialization error",
            | Self::Crosswalk => "Crosswalk warning",
        }
    }
}
impl From<&str> for CheckCategory {
    fn from(value: &str) -> Self {
        match value.trim().to_lowercase().as_str() {
            | "compute" => Self::Compute,
            | "link" => Self::Link,
            | "prose" => Self::Prose,
            | "quality" => Self::Quality,
            | "fair" => Self::Fair,
            | "readability" => Self::Readability,
            | "crosswalk" => Self::Crosswalk,
            | "schema" => Self::Schema,
            | _ => CheckCategory::default(),
        }
    }
}
impl From<&String> for CheckCategory {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}
impl From<String> for CheckCategory {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}
impl CheckSeverity {
    /// Returns whether this severity should cause check failure.
    pub fn is_failure(&self) -> bool {
        matches!(self, Self::Error | Self::Warning)
    }
    /// Returns whether this severity level is visible at the given log level.
    ///
    /// - [`CheckSeverity::Error`] and [`CheckSeverity::Warning`] are always visible.
    /// - [`CheckSeverity::Suggestion`] is visible at `warn` level and above.
    /// - [`CheckSeverity::Info`] is visible at `info` level and above.
    pub fn is_visible_at(&self, level: Option<u8>) -> bool {
        match self {
            | Self::Error | Self::Warning => true,
            | Self::Suggestion => matches!(level, Some(2..=u8::MAX)),
            | Self::Info => matches!(level, Some(3..=u8::MAX)),
        }
    }
}
impl From<FairDetails> for CheckSeverity {
    fn from(value: FairDetails) -> Self {
        match value.state {
            | FairState::Indeterminate => Self::Suggestion,
            | FairState::NotApplicable | FairState::Supported => Self::Info,
            | FairState::Unsupported => Self::Warning,
        }
    }
}
/// Lossless: every portable [`Severity`] has a check level; [`CheckSeverity::Suggestion`] has no portable counterpart.
impl From<Severity> for CheckSeverity {
    fn from(value: Severity) -> Self {
        match value {
            | Severity::Error => CheckSeverity::Error,
            | Severity::Info => CheckSeverity::Info,
            | Severity::Warning => CheckSeverity::Warning,
        }
    }
}
impl From<ValeOutputItemSeverity> for CheckSeverity {
    fn from(value: ValeOutputItemSeverity) -> Self {
        match value {
            | ValeOutputItemSeverity::Error => CheckSeverity::Error,
            | ValeOutputItemSeverity::Suggestion => CheckSeverity::Suggestion,
            | ValeOutputItemSeverity::Warning => CheckSeverity::Warning,
        }
    }
}
impl FromStr for CheckSeverity {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_lowercase().as_str() {
            | "error" => Ok(Self::Error),
            | "info" => Ok(Self::Info),
            | "suggestion" => Ok(Self::Suggestion),
            | "warning" => Ok(Self::Warning),
            | other => Err(format!("unknown severity `{other}`")),
        }
    }
}
impl CheckSummary {
    /// Create the additive identity containing no issues.
    pub const fn zero() -> Self {
        Self {
            compute: 0,
            fair: 0,
            schema: 0,
            link: 0,
            prose: 0,
            quality: 0,
            readability: 0,
            crosswalk: 0,
        }
    }
    /// Combine two summaries by adding corresponding category counts.
    pub fn combine(self, other: Self) -> Self {
        Self {
            compute: self.compute.saturating_add(other.compute),
            fair: self.fair.saturating_add(other.fair),
            schema: self.schema.saturating_add(other.schema),
            link: self.link.saturating_add(other.link),
            prose: self.prose.saturating_add(other.prose),
            quality: self.quality.saturating_add(other.quality),
            readability: self.readability.saturating_add(other.readability),
            crosswalk: self.crosswalk.saturating_add(other.crosswalk),
        }
    }
    /// Return category counts in stable display order.
    pub fn counts(&self) -> [(CheckCategory, usize); 8] {
        [
            (CheckCategory::Schema, self.schema),
            (CheckCategory::Link, self.link),
            (CheckCategory::Prose, self.prose),
            (CheckCategory::Quality, self.quality),
            (CheckCategory::Compute, self.compute),
            (CheckCategory::Fair, self.fair),
            (CheckCategory::Readability, self.readability),
            (CheckCategory::Crosswalk, self.crosswalk),
        ]
    }
    /// Convert category counts to presentation rows.
    pub fn rows(&self) -> Vec<Vec<String>> {
        self.counts()
            .into_iter()
            .map(|(category, count)| vec![format!("{} items found", category.label()), count.to_string()])
            .collect()
    }
}
impl From<&[Check]> for CheckSummary {
    fn from(checks: &[Check]) -> Self {
        checks.iter().fold(Self::zero(), |summary, check| summary.combine(check.into()))
    }
}
impl From<&Check> for CheckSummary {
    fn from(check: &Check) -> Self {
        let count = check.issue_count();
        match check.category {
            | CheckCategory::Compute => Self {
                compute: count,
                ..Self::zero()
            },
            | CheckCategory::Fair => Self { fair: count, ..Self::zero() },
            | CheckCategory::Schema => Self {
                schema: count,
                ..Self::zero()
            },
            | CheckCategory::Link => Self { link: count, ..Self::zero() },
            | CheckCategory::Prose => Self {
                prose: count,
                ..Self::zero()
            },
            | CheckCategory::Quality => Self {
                quality: count,
                ..Self::zero()
            },
            | CheckCategory::Readability => Self {
                readability: count,
                ..Self::zero()
            },
            | CheckCategory::Crosswalk => Self {
                crosswalk: count,
                ..Self::zero()
            },
        }
    }
}
impl From<&CheckBatch> for CheckSummary {
    fn from(checks: &CheckBatch) -> Self {
        Self::from(checks.as_slice())
    }
}
impl From<CheckBatch> for CheckSummary {
    fn from(checks: CheckBatch) -> Self {
        Self::from(&checks)
    }
}
#[cfg(feature = "analysis")]
impl IntoChecks for ConversionWarnings {
    /// Convert crosswalk conversion warnings into Check objects with Warning severity.
    ///
    /// Each ConversionWarning from a field-level loss during schema crosswalk produces
    /// a single Check with the field name as locator and a human-readable message.
    fn to_checks(&self, uri: Option<String>) -> CheckBatch {
        self.iter()
            .map(|w| {
                let context = format!("{} → {}", w.from, w.to);
                check!(
                    CheckCategory::Crosswalk,
                    false,
                    severity: CheckSeverity::Warning,
                    message: w.to_string(),
                    context: context,
                    locator: w.field.clone(),
                )
                .with_uri(uri.clone())
            })
            .collect()
    }
}
impl From<FairDetails> for Finding {
    fn from(value: FairDetails) -> Self {
        let context = value.evidence.clone();
        let locator = value.locator.clone().or_else(|| Some(value.indicator.id.to_string()));
        let message = value.remediation.clone();
        let rule_id = value.indicator.id.to_string();
        let uri = Some(value.resource.clone());
        let severity = CheckSeverity::from(value.clone());
        let success = value.state.is_supported() || value.state.is_not_applicable();
        Self {
            category: CheckCategory::Fair,
            context,
            fair: Some(Box::new(value)),
            locator,
            message,
            rule_id,
            severity,
            success,
            uri,
        }
    }
}
impl Validate for Finding {
    fn validate(&self) -> Result<(), ValidationErrors> {
        let rule_id_error = match (1..=128).contains(&self.rule_id.chars().count()) {
            | false => Some(ValidationError::new("length")),
            | true => (!FairIndicatorId::validate(&self.rule_id)).then(|| ValidationError::new("rule_id")),
        };
        let data = [
            self.locator
                .as_ref()
                .is_some_and(|value| !(1..=1024).contains(&value.chars().count()))
                .then(|| ("locator", ValidationError::new("length"))),
            (!(1..=4096).contains(&self.message.chars().count())).then(|| ("message", ValidationError::new("length"))),
            rule_id_error.map(|error| ("rule_id", error)),
        ];
        let errors = data
            .into_iter()
            .flatten()
            .map(|(field, error)| (Cow::Borrowed(field), ValidationErrorsKind::Field(vec![error])))
            .collect();
        let errors = ValidationErrors(errors);
        match errors.is_empty() {
            | true => Ok(()),
            | false => Err(errors),
        }
    }
}
impl Findings {
    /// Validate the collection size accepted by executable extensions.
    #[cfg(feature = "exec")]
    pub fn is_valid(&self) -> Result<(), ValidationError> {
        const MAX_FINDINGS: usize = 1024;
        (self.len() <= MAX_FINDINGS)
            .then_some(())
            .ok_or_else(|| ValidationError::new("length").with_message(Cow::Owned(format!("findings exceed {MAX_FINDINGS} entries"))))
    }
    /// Return whether the collection contains no findings.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    /// Iterate over findings in stable output order.
    pub fn iter(&self) -> core::slice::Iter<'_, Finding> {
        self.values.iter()
    }
    /// Return the number of findings.
    pub fn len(&self) -> usize {
        self.values.len()
    }
}
impl From<Vec<Finding>> for Findings {
    fn from(value: Vec<Finding>) -> Self {
        Self { values: value }
    }
}
impl IntoIterator for Findings {
    type Item = Finding;
    type IntoIter = alloc::vec::IntoIter<Finding>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}
impl StandardCheckCapabilities for Standard {
    fn supports_check(self, category: &CheckCategory) -> bool {
        match self {
            | Self::ApplicationConfigurationResearchEnablement | Self::Ckan | Self::Czml => category.is_schema(),
            | Self::CitationFileFormat | Self::Document => {
                category.is_schema() || category.is_link() || category.is_prose() || category.is_quality() || category.is_readability()
            }
            | Self::Datacite | Self::Dcat | Self::DublinCore | Self::Invenio => !category.is_compute() && !category.is_crosswalk(),
            | Self::Huwise => category.is_schema() || category.is_prose() || category.is_quality() || category.is_fair() || category.is_readability(),
            | Self::Kitfile | Self::ModelKit | Self::Oci => category.is_schema() || category.is_quality(),
            | Self::Raid => category.is_schema() || category.is_quality() || category.is_fair(),
            | Self::ResearchActivityData => !category.is_crosswalk(),
            | Self::Text => category.is_schema() || category.is_prose() || category.is_quality() || category.is_readability(),
        }
    }
}
#[cfg(feature = "analysis")]
impl StandardCrosswalk for Standard {
    /// Convert serialized content from one metadata standard to another.
    ///
    /// Parses `content` as the schema identified by `self` (source standard),
    /// converts each record to the `target` standard using `TryFrom` pipeline,
    /// and serializes the result as `output_mime` (JSON or YAML).
    ///
    /// ### Errors
    /// Returns [`CrosswalkError`] when:
    /// - Content cannot be parsed as the source standard
    /// - A required conversion path is not supported
    /// - A record fails conversion
    /// - Output serialization fails
    fn crosswalk(&self, content: &str, mime: MimeType, target: Standard, target_mime: MimeType) -> Result<String, CrosswalkError> {
        let source_mime = mime.clone();
        let label = |index: usize| match source_mime {
            | MimeType::JsonLines => format!("record at index {index} (line {})", index.saturating_add(1)),
            | _ => format!("record at index {index}"),
        };
        match target {
            | Standard::Czml => Err(self.unsupported_crosswalk(target)),
            | _ => match *self {
                | Standard::Ckan => ckan::Package::parse(content, mime).and_then(|source| match target {
                    | Standard::Dcat => {
                        crosswalk_batch::<ckan::Package, dcat::Dataset>(source, &source_mime, target_mime).map(Conversion::into_value)
                    }
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::Datacite => OneOrMany::<datacite::Record>::parse(content, mime).and_then(|source| match target {
                    | Standard::Datacite => source.encode(target_mime),
                    | Standard::DublinCore => crosswalk_to_dublin_core(source, target_mime).map(Conversion::into_value),
                    | Standard::Dcat => source
                        .try_map_with_label(dcat::Dataset::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Invenio => source
                        .try_map_with_label(invenio::Record::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Huwise => source
                        .try_map_with_label(huwise::Dataset::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::Dcat => OneOrMany::<dcat::Dataset>::parse(content, mime).and_then(|source| match target {
                    | Standard::Dcat => source.encode(target_mime),
                    | Standard::DublinCore => crosswalk_to_dublin_core(source, target_mime).map(Conversion::into_value),
                    | Standard::Datacite => source
                        .try_map_with_label(datacite::Record::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Invenio => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(invenio::Record::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Huwise => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(huwise::Dataset::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::DublinCore => DublinCoreDocument::decode(content, &mime)
                    .map_err(CrosswalkError::from)
                    .and_then(|source| match target {
                        | Standard::Datacite => crosswalk_single::<_, datacite::Record>(source, target_mime).map(Conversion::into_value),
                        | Standard::Dcat => crosswalk_single::<_, dcat::Dataset>(source, target_mime).map(Conversion::into_value),
                        | Standard::DublinCore => source.encode(&target_mime).map_err(CrosswalkError::from),
                        | Standard::Huwise => crosswalk_single::<_, huwise::Dataset>(source, target_mime).map(Conversion::into_value),
                        | Standard::Invenio => crosswalk_single::<_, invenio::Record>(source, target_mime).map(Conversion::into_value),
                        | _ => Err(self.unsupported_crosswalk(target)),
                    }),
                | Standard::Invenio => OneOrMany::<invenio::Record>::parse(content, mime).and_then(|source| match target {
                    | Standard::Invenio => source.encode(target_mime),
                    | Standard::Datacite => source
                        .try_map_with_label(datacite::Record::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::DublinCore => crosswalk_to_dublin_core(source, target_mime).map(Conversion::into_value),
                    | Standard::Dcat => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(dcat::Dataset::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Huwise => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(huwise::Dataset::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::Huwise => OneOrMany::<huwise::Dataset>::parse(content, mime).and_then(|source| match target {
                    | Standard::Huwise => source.encode(target_mime),
                    | Standard::Datacite => source
                        .try_map_with_label(datacite::Record::try_from, label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::DublinCore => crosswalk_to_dublin_core(source, target_mime).map(Conversion::into_value),
                    | Standard::Dcat => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(dcat::Dataset::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | Standard::Invenio => source
                        .try_map_with_label(|value| datacite::Record::try_from(value).and_then(invenio::Record::try_from), label)
                        .and_then(|batch| batch.encode(target_mime)),
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::Raid => OneOrMany::<raid::Metadata>::parse(content, mime).and_then(|source| match target {
                    | Standard::Raid => source.encode(target_mime),
                    | Standard::ResearchActivityData => {
                        crosswalk_batch::<raid::Metadata, ResearchActivity>(source, &source_mime, target_mime).map(Conversion::into_value)
                    }
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::ResearchActivityData => OneOrMany::<ResearchActivity>::parse(content, mime).and_then(|source| match target {
                    | Standard::Datacite => {
                        crosswalk_batch::<ResearchActivity, datacite::Record>(source, &source_mime, target_mime).map(Conversion::into_value)
                    }
                    | Standard::DublinCore => crosswalk_to_dublin_core(source, target_mime).map(Conversion::into_value),
                    | Standard::Raid => {
                        crosswalk_batch::<ResearchActivity, raid::Metadata>(source, &source_mime, target_mime).map(Conversion::into_value)
                    }
                    | Standard::ResearchActivityData => source.encode(target_mime),
                    | _ => Err(self.unsupported_crosswalk(target)),
                }),
                | Standard::ApplicationConfigurationResearchEnablement
                | Standard::Czml
                | Standard::Kitfile
                | Standard::ModelKit
                | Standard::Oci
                | Standard::CitationFileFormat
                | Standard::Document
                | Standard::Text => Err(self.unsupported_crosswalk(target)),
            },
        }
    }
    /// Convert serialized content from one metadata standard to another, returning both the converted content and any field-level warnings.
    ///
    /// Warnings indicate optional fields in the source that have no equivalent in the target schema, or fields whose semantics differ between schemas.
    fn crosswalk_with_warnings(
        &self,
        content: &str,
        mime: MimeType,
        target: Standard,
        target_mime: MimeType,
    ) -> Result<Conversion<String>, CrosswalkError> {
        match (*self, target) {
            | (Standard::Datacite, Standard::DublinCore) => {
                OneOrMany::<datacite::Record>::parse(content, mime.clone()).and_then(|source| crosswalk_to_dublin_core(source, target_mime))
            }
            | (Standard::Dcat, Standard::DublinCore) => {
                OneOrMany::<dcat::Dataset>::parse(content, mime.clone()).and_then(|source| crosswalk_to_dublin_core(source, target_mime))
            }
            | (Standard::DublinCore, Standard::Datacite) => DublinCoreDocument::decode(content, &mime)
                .map_err(CrosswalkError::from)
                .and_then(|source| crosswalk_single::<_, datacite::Record>(source, target_mime)),
            | (Standard::DublinCore, Standard::Dcat) => DublinCoreDocument::decode(content, &mime)
                .map_err(CrosswalkError::from)
                .and_then(|source| crosswalk_single::<_, dcat::Dataset>(source, target_mime)),
            | (Standard::DublinCore, Standard::DublinCore) => {
                DublinCoreDocument::decode(content, &mime)
                    .map_err(CrosswalkError::from)
                    .and_then(|source| {
                        source
                            .encode(&target_mime)
                            .map_err(CrosswalkError::from)
                            .map(|content| Conversion::new(content, Vec::new()))
                    })
            }
            | (Standard::DublinCore, Standard::Huwise) => DublinCoreDocument::decode(content, &mime)
                .map_err(CrosswalkError::from)
                .and_then(|source| crosswalk_single::<_, huwise::Dataset>(source, target_mime)),
            | (Standard::DublinCore, Standard::Invenio) => DublinCoreDocument::decode(content, &mime)
                .map_err(CrosswalkError::from)
                .and_then(|source| crosswalk_single::<_, invenio::Record>(source, target_mime)),
            | (Standard::Huwise, Standard::DublinCore) => {
                OneOrMany::<huwise::Dataset>::parse(content, mime.clone()).and_then(|source| crosswalk_to_dublin_core(source, target_mime))
            }
            | (Standard::Invenio, Standard::DublinCore) => {
                OneOrMany::<invenio::Record>::parse(content, mime.clone()).and_then(|source| crosswalk_to_dublin_core(source, target_mime))
            }
            | (Standard::ResearchActivityData, Standard::DublinCore) => {
                OneOrMany::<ResearchActivity>::parse(content, mime.clone()).and_then(|source| crosswalk_to_dublin_core(source, target_mime))
            }
            | (Standard::Ckan, Standard::Dcat) => ckan::Package::parse(content, mime.clone())
                .and_then(|source| crosswalk_batch::<ckan::Package, dcat::Dataset>(source, &mime, target_mime)),
            | (Standard::Raid, Standard::ResearchActivityData) => OneOrMany::<raid::Metadata>::parse(content, mime.clone())
                .and_then(|source| crosswalk_batch::<raid::Metadata, ResearchActivity>(source, &mime, target_mime)),
            | (Standard::ResearchActivityData, Standard::Datacite) => OneOrMany::<ResearchActivity>::parse(content, mime.clone())
                .and_then(|source| crosswalk_batch::<ResearchActivity, datacite::Record>(source, &mime, target_mime)),
            | (Standard::ResearchActivityData, Standard::Raid) => OneOrMany::<ResearchActivity>::parse(content, mime.clone())
                .and_then(|source| crosswalk_batch::<ResearchActivity, raid::Metadata>(source, &mime, target_mime)),
            | _ => self.collect_crosswalk_warnings(content, &mime, target).and_then(|warnings| {
                self.crosswalk(content, mime, target, target_mime)
                    .map(|content| Conversion::new(content, warnings))
            }),
        }
    }
    /// Run the FieldMapping pipeline to detect field-level losses for a given pair.
    fn collect_crosswalk_warnings(&self, content: &str, mime: &MimeType, target: Standard) -> Result<ConversionWarnings, CrosswalkError> {
        match (*self, target) {
            | (Standard::Datacite, Standard::Dcat) => {
                process_crosswalk_warnings::<datacite::Record>(content, mime, "datacite", "dcat", datacite_to_dcat())
            }
            | (Standard::Datacite, Standard::Invenio) => {
                process_crosswalk_warnings::<datacite::Record>(content, mime, "datacite", "invenio", datacite_to_invenio())
            }
            | (Standard::Datacite, Standard::Huwise) => {
                process_crosswalk_warnings::<datacite::Record>(content, mime, "datacite", "huwise", datacite_to_huwise())
            }
            | (Standard::Dcat, Standard::Datacite) => {
                process_crosswalk_warnings::<dcat::Dataset>(content, mime, "dcat", "datacite", dcat_to_datacite())
            }
            | (Standard::Invenio, Standard::Datacite) => {
                process_crosswalk_warnings::<invenio::Record>(content, mime, "invenio", "datacite", invenio_to_datacite())
            }
            | (Standard::Huwise, Standard::Datacite) => {
                process_crosswalk_warnings::<huwise::Dataset>(content, mime, "huwise", "datacite", huwise_to_datacite())
            }
            | _ => Ok(Vec::new()),
        }
    }
    fn unsupported_crosswalk(&self, target: Standard) -> CrosswalkError {
        CrosswalkError::BuildFailed(format!(
            "Unsupported metadata crosswalk pair: {self} -> {target} (supported: ckan, rads, raid, datacite, dcmi, dcat, invenio, huwise)"
        ))
    }
}
impl From<&CheckCategory> for u8 {
    fn from(value: &CheckCategory) -> Self {
        match value {
            | CheckCategory::Schema | CheckCategory::Link => 0,
            | CheckCategory::Prose => 1,
            | CheckCategory::Quality => 2,
            | CheckCategory::Compute => 3,
            | CheckCategory::Fair => 4,
            | CheckCategory::Readability => 5,
            | CheckCategory::Crosswalk => 6,
        }
    }
}
impl From<&CheckSeverity> for u8 {
    fn from(value: &CheckSeverity) -> Self {
        match value {
            | CheckSeverity::Error => 0,
            | CheckSeverity::Warning => 1,
            | CheckSeverity::Suggestion => 2,
            | CheckSeverity::Info => 3,
        }
    }
}
#[cfg(feature = "analysis")]
impl ValidationReportExt for ValidationReport {
    fn checks(self, uri: Option<String>) -> CheckBatch {
        ValidatorIssues::from(self)
            .into_iter()
            .map(|issue| {
                let errors = ValidationReport::from_error(
                    "",
                    PortableValidationError {
                        code: issue.code.to_string(),
                        message: Some(issue.message.clone()),
                        params: issue.params.clone().into_iter().collect(),
                    },
                );
                let prefix = issue.path.clone().unwrap_or_else(|| issue.locator());
                check_err!(
                    CheckCategory::Schema,
                    locator: issue.locator(),
                    context: prefix,
                    message: issue.message,
                    errors: ErrorKind::Validator(errors)
                )
                .with_uri(uri.clone())
            })
            .collect()
    }
}
impl From<CheckBatch> for Vec<Check> {
    fn from(checks: CheckBatch) -> Self {
        checks.into_vec()
    }
}
impl From<Findings> for Vec<Finding> {
    fn from(value: Findings) -> Self {
        value.values
    }
}
impl VocabularyAdvisory {
    /// Build an advisory from one controlled-vocabulary resolution.
    pub fn new(report: &VocabularyReport, resolution: &VocabularyResolution) -> Self {
        Self {
            candidates: resolution
                .candidates
                .iter()
                .take(3)
                .map(|candidate| VocabularyAdvisoryCandidate {
                    canonical: candidate.canonical.clone(),
                    edit_distance: candidate.edit_distance,
                    locator: candidate.locator.clone(),
                    matched: candidate.matched.clone(),
                    method: candidate.method.clone(),
                    score: candidate.score,
                    variant: Self::method_variant(&candidate.method),
                })
                .collect(),
            complete: resolution.complete,
            edit_distance: resolution.edit_distance,
            evidence: resolution
                .method
                .as_deref()
                .filter(|method| method.starts_with("normalized-"))
                .map(|_| "normalized".to_string())
                .or_else(|| resolution.match_kind.map(|kind| kind.to_string())),
            mode: report.fuzzy,
            method: resolution.method.clone(),
            outcome: resolution.outcome,
            original: resolution.input.clone(),
            policy_revision: report.policy_revision.clone(),
            replacement: resolution.canonical.clone(),
            runner_up_margin: resolution.runner_up_margin,
            score: resolution.score,
            source_locator: resolution.source_locator.clone().unwrap_or_default(),
            variant: resolution.method.as_deref().map(Self::method_variant),
            version: 1,
            vocabulary: report.vocabulary.to_string(),
            vocabulary_revision: report.vocabulary_revision.clone(),
        }
    }
    fn method_variant(method: &str) -> String {
        match method {
            | "optimal-string-alignment" => "restricted-optimal-string-alignment",
            | "jaro-winkler" => "conventional-jaro-winkler",
            | "sorensen-dice" => "set-sorensen-dice",
            | value => value,
        }
        .to_string()
    }
}
/// Portable readability check over supplied text (no filesystem or env)
#[cfg(feature = "alloc")]
pub fn check_readability_for_text(text: &str, metric: ReadabilityType, uri: Option<String>) -> CheckBatch {
    check_readability_for_text_with_threshold(text, metric, metric.maximum_allowed(), uri)
}
/// Portable readability check with a caller-selected threshold.
#[cfg(feature = "alloc")]
pub fn check_readability_for_text_with_threshold(text: &str, metric: ReadabilityType, threshold: f64, uri: Option<String>) -> CheckBatch {
    let calculated = metric.calculate(text);
    let assessment = ReadabilityScore::new(metric, calculated, threshold);
    let message = assessment.to_string();
    CheckBatch::from(if assessment.is_excessive() {
        let severity = match assessment.into() {
            | ReadabilitySeverity::Fail => CheckSeverity::Warning,
            | ReadabilitySeverity::Pass => CheckSeverity::Info,
        };
        if let Some(uri_val) = uri {
            vec![check!(
                CheckCategory::Readability,
                false,
                severity: severity,
                uri: uri_val,
                errors: ErrorKind::Readability(assessment),
                message: message,
                data: text.to_string()
            )]
        } else {
            vec![check!(
                CheckCategory::Readability,
                false,
                severity: severity,
                errors: ErrorKind::Readability(assessment),
                message: message,
                data: text.to_string()
            )]
        }
    } else if let Some(uri_val) = uri {
        vec![check_ok!(
            CheckCategory::Readability,
            uri: uri_val,
            message: message,
            data: text.to_string()
        )]
    } else {
        vec![check_ok!(
            CheckCategory::Readability,
            message: message,
            data: text.to_string()
        )]
    })
}
#[cfg(feature = "analysis")]
fn crosswalk_batch<S, T>(source: OneOrMany<S>, source_mime: &MimeType, target_mime: MimeType) -> Result<Conversion<String>, CrosswalkError>
where
    S: Crosswalk<T>,
    T: Serialize,
{
    match source {
        | OneOrMany::One(source) => source.crosswalk().and_then(|(target, warnings)| {
            OneOrMany::One(target)
                .encode(target_mime)
                .map(|content| Conversion::new(content, warnings))
        }),
        | OneOrMany::Many(sources) => sources
            .into_iter()
            .enumerate()
            .map(|(index, source)| {
                let label = match source_mime {
                    | MimeType::JsonLines => format!("record at index {index} (line {})", index.saturating_add(1)),
                    | _ => format!("record at index {index}"),
                };
                source
                    .crosswalk()
                    .map_err(|error| CrosswalkError::BuildFailed(format!("Failed to convert {label} — {error}")))
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|converted| {
                let (targets, warnings): (Vec<_>, Vec<_>) = converted.into_iter().unzip();
                OneOrMany::Many(targets)
                    .encode(target_mime)
                    .map(|content| Conversion::new(content, warnings.into_iter().flatten().collect()))
            }),
    }
}
#[cfg(feature = "analysis")]
fn crosswalk_single<S, T>(source: S, target_mime: MimeType) -> Result<Conversion<String>, CrosswalkError>
where
    S: Crosswalk<T>,
    T: Serialize,
{
    source.crosswalk().and_then(|(target, warnings)| {
        OneOrMany::One(target)
            .encode(target_mime)
            .map(|content| Conversion::new(content, warnings))
    })
}
#[cfg(feature = "analysis")]
fn crosswalk_to_dublin_core<S>(source: OneOrMany<S>, target_mime: MimeType) -> Result<Conversion<String>, CrosswalkError>
where
    S: Crosswalk<DublinCoreDocument>,
{
    let converted = match source {
        | OneOrMany::One(source) => source.crosswalk().map(|value| vec![value]),
        | OneOrMany::Many(sources) => sources
            .into_iter()
            .enumerate()
            .map(|(index, source)| {
                source
                    .crosswalk()
                    .map_err(|error| CrosswalkError::BuildFailed(format!("Failed to convert record at index {index} — {error}")))
            })
            .collect(),
    };
    converted.and_then(|converted| {
        let (documents, warnings): (Vec<_>, Vec<_>) = converted.into_iter().unzip();
        let descriptions = documents.into_iter().flat_map(|document| document.descriptions).collect();
        let document = DublinCoreDocument::new(descriptions);
        document
            .encode(&target_mime)
            .map_err(CrosswalkError::from)
            .map(|content| Conversion::new(content, warnings.into_iter().flatten().collect()))
    })
}
/// Parse source content and apply a FieldMapping to detect missing optional fields.
#[cfg(feature = "analysis")]
fn process_crosswalk_warnings<T>(
    content: &str,
    mime: &MimeType,
    from: &'static str,
    to: &'static str,
    mapping: FieldMapping,
) -> Result<ConversionWarnings, CrosswalkError>
where
    T: serde::de::DeserializeOwned + SchemaExtractor,
{
    OneOrMany::<T>::parse(content, mime.clone()).map(|batch| {
        let mapped_fields: Vec<&str> = mapping.rules.iter().map(|r| r.source).collect();
        let missing_warnings = |fields: &Fields, prefix: &str| -> ConversionWarnings {
            let mut target_fields = Fields::new();
            mapping
                .apply(fields, &mut target_fields)
                .unwrap_or_default()
                .into_iter()
                .map(|field| ConversionWarning::no_equivalent(from, to, format!("{prefix}{field}")))
                .collect()
        };
        let unmapped_warnings = |fields: &Fields, prefix: &str| -> ConversionWarnings {
            fields
                .keys()
                .filter(|key| !mapped_fields.contains(&key.as_str()))
                .map(|key| ConversionWarning::no_equivalent(from, to, format!("{prefix}{key}")))
                .collect()
        };
        match batch {
            | OneOrMany::One(record) => {
                let fields = record.extract_fields();
                [missing_warnings(&fields, ""), unmapped_warnings(&fields, "")].concat()
            }
            | OneOrMany::Many(records) => records
                .into_iter()
                .enumerate()
                .flat_map(|(i, record)| {
                    let fields = record.extract_fields();
                    let prefix = match mime {
                        | MimeType::JsonLines => format!("record[{i}].line[{}].", i.saturating_add(1)),
                        | _ => format!("record[{i}]."),
                    };
                    missing_warnings(&fields, &prefix).into_iter().chain(unmapped_warnings(&fields, &prefix))
                })
                .collect(),
        }
    })
}
