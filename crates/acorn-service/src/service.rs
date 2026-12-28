//! Canonical application service implementation.
use crate::model::{
    CheckReadabilityRequest, CheckReadabilityResponse, Diagnostic, ParseAcreConfigurationRequest, ParseAcreConfigurationResponse,
    ProcessRepositoryRequest, ProcessRepositoryResponse, ValidateResearchActivityRequest, ValidateResearchActivityResponse, ValidateStandardRequest,
};
use crate::repository::process_repository;
use crate::{ServiceError, ServiceErrorKind, ServiceResult};
use acorn_acre::AcreConfiguration;
use acorn_analysis::readability::{score::ReadabilityScore, ReadabilityType};
use acorn_analysis::{check_readability_for_text_with_threshold, Check, CheckBatch, CheckCategory, CheckSeverity, FairEvidence};
use acorn_core::prelude::{format, vec, String, ToString, Vec};
use acorn_core::util::{MimeType, ToProse};
use acorn_schema::codec::DocumentCodec;
use acorn_schema::pid::raid;
use acorn_schema::standard::modelkit::kitfile::Kitfile;
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::standard::{cff::Cff, ckan, czml, datacite, dublin_core::DublinCoreDocument, invenio, text, Standard};
#[cfg(feature = "std")]
use acorn_schema::standard::{dcat, huwise};
use acorn_schema::validation::{Validate, ValidationReport};
use acorn_schema::vocabulary::{VocabularyFuzzyMode, VocabularyResolver};

const ACRE_CONTENT_LIMIT: usize = 256 * 1024;
const ACRE_DIAGNOSTIC_LIMIT: usize = 100;
/// Stateless portable ACORN application service.
#[derive(Clone, Copy, Debug, Default)]
pub struct AcornService;
impl AcornService {
    /// Validate caller-supplied research activity data and return every diagnostic.
    pub fn validate_research_activity(&self, request: ValidateResearchActivityRequest) -> ServiceResult<ValidateResearchActivityResponse> {
        self.validate_research_activity_with_skip(request, &[])
    }
    /// Validate research activity data while omitting selected check categories.
    pub fn validate_research_activity_with_skip(
        &self,
        request: ValidateResearchActivityRequest,
        skip: &[CheckCategory],
    ) -> ServiceResult<ValidateResearchActivityResponse> {
        self.validate_research_activity_with_readability(request, skip, ReadabilityType::default(), None)
    }
    /// Validate research activity data with selected readability metric and threshold.
    pub fn validate_research_activity_with_readability(
        &self,
        request: ValidateResearchActivityRequest,
        skip: &[CheckCategory],
        metric: ReadabilityType,
        threshold: Option<f64>,
    ) -> ServiceResult<ValidateResearchActivityResponse> {
        let threshold_validation = if !skip.contains(&CheckCategory::Readability) && threshold.is_some_and(|value| !value.is_finite()) {
            Err(ServiceError::new(ServiceErrorKind::InvalidInput, "Readability threshold must be finite").with_path("readabilityThreshold"))
        } else {
            Ok(())
        };
        threshold_validation.and_then(|()| {
            let source = request.source_uri.as_deref();
            match ResearchActivity::decode(&request.content, &request.format) {
                | Ok(value) => {
                    let schema = if skip.contains(&CheckCategory::Schema) {
                        None
                    } else {
                        Some(value.validate())
                    };
                    let valid = schema.as_ref().is_some_and(Result::is_ok);
                    let schema = schema.and_then(Result::err).map(validation_diagnostics).unwrap_or_default();
                    let vocabulary = if skip.contains(&CheckCategory::Prose) {
                        CheckBatch::empty()
                    } else {
                        CheckBatch::resolve_research_activity_vocabulary(
                            &value,
                            request.vocabulary_fuzzy,
                            source.unwrap_or("input"),
                            VocabularyResolver::embedded,
                        )
                    };
                    let hardware = if skip.contains(&CheckCategory::Schema) {
                        CheckBatch::empty()
                    } else {
                        CheckBatch::unknown_hardware(&request.content, &request.format, source.unwrap_or("input"))
                    };
                    let fair = if skip.contains(&CheckCategory::Fair) {
                        Ok(Vec::new())
                    } else {
                        serde_json::to_value(&value).map_err(ServiceError::from).map(|metadata| {
                            FairEvidence::from_value(
                                source.unwrap_or("memory://metadata"),
                                Standard::ResearchActivityData.to_string(),
                                &metadata,
                            )
                            .assess()
                            .into_iter()
                            .map(Check::from)
                            .map(Diagnostic::from)
                            .collect()
                        })
                    };
                    fair.map(|fair| {
                        let readability = if skip.contains(&CheckCategory::Readability) {
                            CheckBatch::empty()
                        } else {
                            check_readability_for_text_with_threshold(
                                &value.to_prose(),
                                metric,
                                threshold.unwrap_or_else(|| metric.maximum_allowed()),
                                None,
                            )
                        };
                        let diagnostics = schema
                            .into_iter()
                            .chain(hardware.combine(vocabulary).into_iter().map(Diagnostic::from))
                            .chain(fair)
                            .chain(readability.into_iter().map(|check| Diagnostic {
                                path: Some("prose".to_string()),
                                ..Diagnostic::from(check)
                            }))
                            .collect();
                        ValidateResearchActivityResponse {
                            diagnostics: with_source(diagnostics, source),
                            valid,
                            vocabulary_fuzzy: Some(request.vocabulary_fuzzy),
                        }
                    })
                }
                | Err(diagnostics) => Ok(ValidateResearchActivityResponse {
                    diagnostics: with_source(diagnostics.into_iter().map(Diagnostic::from).collect(), source),
                    valid: false,
                    vocabulary_fuzzy: None,
                }),
            }
        })
    }

    /// Validate caller-supplied data against a selected portable metadata standard.
    pub fn validate_standard(&self, request: ValidateStandardRequest) -> ServiceResult<ValidateResearchActivityResponse> {
        self.validate_standard_with_skip(request, &[])
    }
    /// Validate metadata while omitting selected Research Activity check categories.
    pub fn validate_standard_with_skip(
        &self,
        request: ValidateStandardRequest,
        skip: &[CheckCategory],
    ) -> ServiceResult<ValidateResearchActivityResponse> {
        let source = request.source_uri.as_deref();
        match request.standard {
            | Standard::ApplicationConfigurationResearchEnablement => Ok(validate_acre(&request.content, request.format.clone(), source)),
            | Standard::CitationFileFormat => validate_decoded::<Cff>(&request.content, &request.format, source),
            | Standard::Ckan => validate_decoded::<ckan::Package>(&request.content, &request.format, source),
            | Standard::Czml => validate_decoded::<czml::Document>(&request.content, &request.format, source),
            | Standard::Datacite => validate_decoded::<datacite::Record>(&request.content, &request.format, source),
            #[cfg(feature = "std")]
            | Standard::Dcat => validate_decoded::<dcat::Dataset>(&request.content, &request.format, source),
            | Standard::Document | Standard::Text => validate_decoded::<text::Text>(&request.content, &request.format, source),
            | Standard::DublinCore => validate_decoded::<DublinCoreDocument>(&request.content, &request.format, source),
            #[cfg(feature = "std")]
            | Standard::Huwise => validate_decoded::<huwise::Dataset>(&request.content, &request.format, source),
            | Standard::Invenio => validate_decoded::<invenio::Record>(&request.content, &request.format, source),
            | Standard::Kitfile | Standard::ModelKit => validate_decoded::<Kitfile>(&request.content, &request.format, source),
            | Standard::Raid => validate_decoded::<raid::Metadata>(&request.content, &request.format, source),
            | Standard::ResearchActivityData => self.validate_research_activity_with_skip(
                ValidateResearchActivityRequest {
                    content: request.content,
                    format: request.format,
                    source_uri: request.source_uri,
                    vocabulary_fuzzy: VocabularyFuzzyMode::Relaxed,
                },
                skip,
            ),
            | standard => Err(ServiceError::new(
                ServiceErrorKind::Unsupported,
                format!("Validation is not available for '{standard}' at the portable service boundary"),
            )),
        }
    }
    /// Calculate and assess one readability metric over supplied text.
    pub fn check_readability(&self, request: CheckReadabilityRequest) -> ServiceResult<CheckReadabilityResponse> {
        let threshold = request.threshold.unwrap_or_else(|| request.metric.maximum_allowed());
        match (request.text.trim().is_empty(), threshold.is_finite()) {
            | (true, _) => Err(ServiceError::new(ServiceErrorKind::InvalidInput, "Readability text cannot be empty").with_path("text")),
            | (false, false) => Err(ServiceError::new(ServiceErrorKind::InvalidInput, "Readability threshold must be finite").with_path("threshold")),
            | (false, true) => {
                let score = ReadabilityScore::new(request.metric, request.metric.calculate(&request.text), threshold);
                Ok(CheckReadabilityResponse {
                    acceptable: !score.is_excessive(),
                    metric: score.metric(),
                    source_uri: request.source_uri,
                    threshold: score.threshold(),
                    value: score.value(),
                })
            }
        }
    }
    /// Parse and validate ACRE, returning canonical JSON only when the document is valid.
    pub fn parse_acre_configuration(&self, request: ParseAcreConfigurationRequest) -> ParseAcreConfigurationResponse {
        parse_acre(&request.content, request.format, request.source_uri.as_deref())
    }
    /// Process a supplied repository snapshot without reading or writing the host filesystem.
    pub fn process_repository(&self, request: ProcessRepositoryRequest) -> ServiceResult<ProcessRepositoryResponse> {
        process_repository(request)
    }
}
impl From<Check> for Diagnostic {
    fn from(check: Check) -> Self {
        let message = match check.fair_details() {
            | Some(details) if !check.message.contains(&details.indicator.description) => {
                format!("{} — {}", details.indicator.description, check.message)
            }
            | _ => check.message,
        };
        Diagnostic {
            category: check.category,
            code: check.rule_id.unwrap_or_else(|| "analysis.advisory".to_string()),
            message,
            path: check.locator,
            severity: check.severity,
        }
    }
}
impl From<acorn_core::Diagnostic> for Diagnostic {
    fn from(diagnostic: acorn_core::Diagnostic) -> Self {
        Diagnostic {
            category: CheckCategory::Schema,
            code: diagnostic.code,
            message: diagnostic.message,
            path: diagnostic.path,
            severity: CheckSeverity::from(diagnostic.severity),
        }
    }
}
fn acre_diagnostic(message: String) -> Diagnostic {
    Diagnostic {
        category: CheckCategory::Schema,
        code: "acre.parse".to_string(),
        message,
        path: None,
        severity: CheckSeverity::Error,
    }
}
fn acre_document(document: AcreConfiguration, source: Option<&str>) -> ParseAcreConfigurationResponse {
    let schema_version = Some(document.schema_version);
    match document.validate() {
        | Ok(()) => match serde_json::to_string(&document) {
            | Ok(configuration) => acre_valid(configuration, schema_version),
            | Err(why) => acre_invalid(bounded_diagnostics(vec![acre_diagnostic(why.to_string())], source), schema_version),
        },
        | Err(report) => acre_invalid(bounded_diagnostics(validation_diagnostics(report), source), schema_version),
    }
}
fn acre_invalid(diagnostics: Vec<Diagnostic>, schema_version: Option<acorn_acre::AcreSchemaVersion>) -> ParseAcreConfigurationResponse {
    ParseAcreConfigurationResponse {
        configuration: None,
        diagnostics,
        schema_version,
        valid: false,
    }
}
fn acre_valid(configuration: String, schema_version: Option<acorn_acre::AcreSchemaVersion>) -> ParseAcreConfigurationResponse {
    ParseAcreConfigurationResponse {
        configuration: Some(configuration),
        diagnostics: Vec::new(),
        schema_version,
        valid: true,
    }
}
fn bounded_diagnostics(diagnostics: Vec<Diagnostic>, source: Option<&str>) -> Vec<Diagnostic> {
    with_source(diagnostics, source).into_iter().take(ACRE_DIAGNOSTIC_LIMIT).collect()
}
fn decode_validated<T: DocumentCodec + Validate>(
    content: &str,
    format: &MimeType,
    source: Option<&str>,
) -> Result<T, ValidateResearchActivityResponse> {
    T::decode(content, format)
        .map_err(|diagnostics| diagnostics.into_iter().map(Diagnostic::from).collect())
        .map_err(|diagnostics| ValidateResearchActivityResponse {
            diagnostics: with_source(diagnostics, source),
            valid: false,
            vocabulary_fuzzy: None,
        })
        .and_then(|value| {
            value.validate().map(|()| value).map_err(|report| ValidateResearchActivityResponse {
                diagnostics: with_source(validation_diagnostics(report), source),
                valid: false,
                vocabulary_fuzzy: None,
            })
        })
}
fn parse_acre(content: &str, format: MimeType, source: Option<&str>) -> ParseAcreConfigurationResponse {
    let size = content.len();
    match size > ACRE_CONTENT_LIMIT {
        | true => {
            let message = format!("ACRE content is {size} bytes; the limit is {ACRE_CONTENT_LIMIT} bytes");
            acre_invalid(bounded_diagnostics(vec![acre_diagnostic(message)], source), None)
        }
        | false => match AcreConfiguration::parse(content, format) {
            | Ok(document) => acre_document(document, source),
            | Err(why) => acre_invalid(bounded_diagnostics(vec![acre_diagnostic(why.message().to_string())], source), None),
        },
    }
}
fn validate_acre(content: &str, format: MimeType, source: Option<&str>) -> ValidateResearchActivityResponse {
    let parsed = parse_acre(content, format, source);
    ValidateResearchActivityResponse {
        diagnostics: parsed.diagnostics,
        valid: parsed.valid,
        vocabulary_fuzzy: None,
    }
}
fn validate_decoded<T: DocumentCodec + Validate>(
    content: &str,
    format: &MimeType,
    source: Option<&str>,
) -> ServiceResult<ValidateResearchActivityResponse> {
    decode_validated::<T>(content, format, source)
        .map(|_| ValidateResearchActivityResponse {
            diagnostics: Vec::new(),
            valid: true,
            vocabulary_fuzzy: None,
        })
        .or_else(Ok)
}
fn validation_diagnostics(report: ValidationReport) -> Vec<Diagnostic> {
    report
        .into_issues()
        .into_iter()
        .map(|issue| Diagnostic {
            category: CheckCategory::Schema,
            code: issue.error.code,
            message: issue.error.message.unwrap_or_else(|| "Validation failed".to_string()),
            path: (!issue.path.is_empty()).then_some(issue.path),
            severity: CheckSeverity::Error,
        })
        .collect()
}
fn with_source(diagnostics: Vec<Diagnostic>, source: Option<&str>) -> Vec<Diagnostic> {
    diagnostics
        .into_iter()
        .map(|diagnostic| Diagnostic {
            path: match (source, diagnostic.path) {
                | (Some(source), Some(path)) => Some(format!("{source}:{path}")),
                | (Some(source), None) => Some(source.to_string()),
                | (None, path) => path,
            },
            ..diagnostic
        })
        .collect()
}
