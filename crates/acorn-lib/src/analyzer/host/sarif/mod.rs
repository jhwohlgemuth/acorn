//! SARIF 2.1.0 presentation of analyzer checks.
//!
//! The model covers only the subset of the Static Analysis Results Interchange Format that ACORN emits: one run, the
//! ACORN driver with deduplicated rule descriptors, and one result per observable diagnostic. A [`Check`] carrying
//! validator or Vale payloads expands into one result per embedded issue. Physical regions come from the same
//! [`DocumentIndex`] queries used by terminal rendering and are omitted, never guessed, when a source cannot be
//! resolved uniquely. Columns count Unicode code points, which the run declares through `columnKind`.
//!
//! | ACORN check | SARIF `kind` | SARIF `level` |
//! | --- | --- | --- |
//! | successful (any severity) | `pass` | `none` |
//! | unsuccessful [`CheckSeverity::Error`] | `fail` | `error` |
//! | unsuccessful [`CheckSeverity::Warning`] | `fail` | `warning` |
//! | unsuccessful [`CheckSeverity::Suggestion`] or [`CheckSeverity::Info`] | `fail` | `note` |
//!
//! SARIF requires `level: none` for every non-`fail` kind, so unsuccessful advisory checks are `fail` results at
//! `note` level rather than `informational` results.
use crate::{
    analyzer::{
        check::{Check, CheckCategory, CheckKind, CheckSeverity},
        error::{DocumentTarget, ErrorKind, ValidatorIssue, ValidatorIssues},
        host::{
            render::{CheckRender, DocumentIndexes},
            DocumentTargetQuery,
        },
        vale::ValeOutputItem,
    },
    io::document::{DocumentIndex, DocumentMatch, DocumentQuery, DocumentSpan},
    util::{
        constants::app::{APPLICATION, DOCUMENTATION_URL, SARIF_COLUMN_KIND, SARIF_SCHEMA, SARIF_VERSION},
        StringConversion,
    },
};
use acorn_core::{Location as SourceLocation, Scheme};
use color_eyre::eyre::{eyre, Report};
use serde::Serialize;

/// SARIF result kind.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ResultKind {
    /// The rule was evaluated and a problem was found.
    Fail,
    /// The rule was evaluated and no problem was found.
    Pass,
}
/// SARIF result level.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum ResultLevel {
    /// A serious problem.
    Error,
    /// No problem level applies.
    None,
    /// A minor problem or an opportunity for improvement.
    Note,
    /// A problem that should be addressed.
    Warning,
}
#[derive(Debug, Serialize)]
struct ArtifactLocation {
    uri: String,
}
/// One expanded diagnostic before rule registration.
struct Diagnostic {
    logical: Option<String>,
    message: String,
    region: Option<Region>,
    rule: Rule,
    severity: CheckSeverity,
}
/// Every observable diagnostic expanded from one check.
struct Diagnostics(Vec<Diagnostic>);
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Driver {
    information_uri: &'static str,
    name: &'static str,
    rules: Vec<Rule>,
    semantic_version: &'static str,
    version: &'static str,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Location {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    logical_locations: Vec<LogicalLocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    physical_location: Option<PhysicalLocation>,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct LogicalLocation {
    fully_qualified_name: String,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Message {
    text: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct PhysicalLocation {
    artifact_location: ArtifactLocation,
    #[serde(skip_serializing_if = "Option::is_none")]
    region: Option<Region>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Region {
    end_column: usize,
    end_line: usize,
    start_column: usize,
    start_line: usize,
}
#[derive(Debug, Serialize)]
struct ResultProperties {
    category: String,
    severity: String,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct Rule {
    id: String,
    properties: RuleProperties,
    short_description: Message,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
struct RuleProperties {
    category: String,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Run {
    column_kind: &'static str,
    results: Vec<SarifResult>,
    tool: Tool,
}
#[derive(Debug, Serialize)]
struct SarifLog {
    #[serde(rename = "$schema")]
    schema: &'static str,
    runs: Vec<Run>,
    version: &'static str,
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct SarifResult {
    kind: ResultKind,
    level: ResultLevel,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    locations: Vec<Location>,
    message: Message,
    properties: ResultProperties,
    rule_id: String,
    rule_index: usize,
}
#[derive(Debug, Serialize)]
struct Tool {
    driver: Driver,
}
impl From<&str> for ArtifactLocation {
    /// Normalize a check source into a SARIF artifact URI, keeping qualified references unchanged.
    fn from(value: &str) -> Self {
        let location = SourceLocation::from(value);
        let portable = value.replace('\\', "/");
        let is_rooted = portable.starts_with('/');
        let is_drive = location.is_absolute() && !is_rooted;
        let encoded = portable
            .split('/')
            .enumerate()
            .map(|(index, segment)| match is_drive && index == 0 {
                | true => segment.to_string(),
                | false => segment.percent_encode(),
            })
            .collect::<Vec<_>>()
            .join("/");
        let scheme = value.split_once(':').map_or(Scheme::Unsupported, |(prefix, _)| Scheme::from(prefix));
        let is_qualified = !matches!(scheme, Scheme::Unsupported);
        let uri = match (is_qualified, is_drive, is_rooted) {
            | (true, _, _) => value.to_string(),
            | (false, true, _) => format!("file:///{encoded}"),
            | (false, false, true) => format!("file://{encoded}"),
            | (false, false, false) => encoded,
        };
        Self { uri }
    }
}
impl Diagnostic {
    /// Build the single diagnostic for a check without embedded validator or Vale payloads.
    fn general(check: &Check, explicit: Option<String>, document: Option<&DocumentIndex>) -> Self {
        let fair = check.fair_details();
        let text = |value: Option<&str>| value.map(str::trim).filter(|value| !value.is_empty()).map(str::to_string);
        let stated = text(Some(&check.message)).or_else(|| text(check.context.as_deref()));
        let detailed = text(check.context.as_deref()).or_else(|| text(Some(&check.message)));
        let message = match (&check.category, fair, &check.errors) {
            | (CheckCategory::Fair, Some(finding), _) => text(Some(&finding.remediation)).or(stated),
            | (CheckCategory::Compute | CheckCategory::Quality | CheckCategory::Schema, _, _) => detailed,
            | (CheckCategory::Readability, _, Some(ErrorKind::Readability(_))) => {
                stated.map(|score| format!("Simplify language for a general audience — {score}"))
            }
            | (CheckCategory::Link, _, _) => match check.status_code.as_deref().filter(|code| !code.is_empty()) {
                | Some(code) => stated.map(|message| format!("{message} ({code})")),
                | None => stated,
            },
            | _ => stated,
        }
        .unwrap_or_else(|| check.category.message().to_string());
        let logical = fair
            .and_then(|finding| finding.locator.clone())
            .filter(|locator| !locator.is_empty())
            .or_else(|| check.locator.clone())
            .filter(|locator| !locator.is_empty());
        let query = match (&check.category, &check.kind, fair) {
            | (CheckCategory::Link, CheckKind::Standard, _) => {
                let context = check.context.as_deref().map(str::trim).unwrap_or("No URL");
                let needle = if context.is_empty() { " " } else { context };
                Some(DocumentQuery::located(check.locator.as_deref(), needle))
            }
            | (CheckCategory::Fair, _, Some(finding)) => {
                let needle = finding.evidence.as_deref().unwrap_or(&finding.remediation);
                Some(DocumentQuery::located(finding.locator.as_deref(), needle))
            }
            | _ => None,
        };
        let region = document.zip(query).and_then(|(document, query)| Region::resolve(document, &query));
        let derived = || (format!("acorn.{}", check.category), check.category.message().to_string());
        Self {
            logical,
            message,
            region,
            rule: Rule::resolve(explicit, derived, &check.category),
            severity: check.severity.clone(),
        }
    }
    fn into_result(self, check: &Check, rule_index: usize) -> SarifResult {
        let kind = ResultKind::from(check.success);
        let level = match kind {
            | ResultKind::Fail => ResultLevel::from(&self.severity),
            | ResultKind::Pass => ResultLevel::None,
        };
        let physical = check.uri.as_deref().filter(|uri| !uri.is_empty()).map(|uri| PhysicalLocation {
            artifact_location: ArtifactLocation::from(uri),
            region: self.region,
        });
        let logical_locations = self
            .logical
            .into_iter()
            .map(|fully_qualified_name| LogicalLocation { fully_qualified_name })
            .collect::<Vec<_>>();
        let locations = match (physical.is_some(), logical_locations.is_empty()) {
            | (false, true) => Vec::new(),
            | _ => vec![Location {
                logical_locations,
                physical_location: physical,
            }],
        };
        let properties = ResultProperties {
            category: check.category.to_string(),
            severity: self.severity.to_string(),
        };
        SarifResult {
            kind,
            level,
            locations,
            message: Message { text: self.message },
            properties,
            rule_id: self.rule.id,
            rule_index,
        }
    }
    /// Build the diagnostic for one Vale item at `index` within a prose check.
    fn vale(check: &Check, index: usize, item: &ValeOutputItem, explicit: Option<String>, document: Option<&DocumentIndex>) -> Self {
        let region = document.and_then(|document| check.prose_span(document, item).and_then(|span| Region::new(document, &span)));
        let code = item.check.clone();
        let derived = || (format!("acorn.prose.{}", normalize_rule_segment(&code)), code);
        let rule = Rule::resolve(explicit, derived, &check.category);
        Self {
            logical: check.prose_locators.get(index).cloned().flatten(),
            message: item.message.clone(),
            region,
            rule,
            severity: CheckSeverity::from(item.severity.clone()),
        }
    }
    /// Build the diagnostic for one schema validator issue.
    fn validator(check: &Check, issue: &ValidatorIssue, explicit: Option<String>, document: Option<&DocumentIndex>) -> Self {
        let locator = issue.locator();
        let region = document.and_then(|document| Region::resolve(document, &issue.query()));
        let code = issue.code().to_string();
        let derived = || (format!("acorn.schema.{}", normalize_rule_segment(&code)), code);
        Self {
            logical: Some(locator).filter(|locator| !locator.is_empty()),
            message: issue.message().to_string(),
            region,
            rule: Rule::resolve(explicit, derived, &check.category),
            severity: check.severity.clone(),
        }
    }
}
impl Diagnostics {
    /// Expand one check into its observable diagnostics, falling back to a single general diagnostic.
    fn new(check: &Check, documents: Option<&DocumentIndexes>) -> Self {
        let document = check.document_from(documents).filter(|document| document.is_physical());
        let explicit = check.rule_id.clone().filter(|id| !id.is_empty());
        let expanded = match (&check.category, &check.errors) {
            | (CheckCategory::Schema, Some(ErrorKind::Validator(report))) => {
                let prefix = check.context.as_deref().or(check.locator.as_deref()).unwrap_or(&check.message);
                ValidatorIssues::from(report.clone())
                    .with_prefix(prefix)
                    .iter()
                    .map(|issue| Diagnostic::validator(check, issue, explicit.clone(), document))
                    .collect()
            }
            | (CheckCategory::Prose, Some(ErrorKind::Vale(items))) => items
                .iter()
                .enumerate()
                .map(|(index, item)| Diagnostic::vale(check, index, item, explicit.clone(), document))
                .collect(),
            | _ => Vec::new(),
        };
        match expanded.is_empty() {
            | true => Self(vec![Diagnostic::general(check, explicit, document)]),
            | false => Self(expanded),
        }
    }
}
impl IntoIterator for Diagnostics {
    type Item = Diagnostic;
    type IntoIter = alloc::vec::IntoIter<Diagnostic>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
impl Region {
    /// Convert a byte span into a one-based line and code-point column region.
    fn new(document: &DocumentIndex, span: &DocumentSpan) -> Option<Self> {
        document
            .position(span.0.start)
            .zip(document.position(span.0.end))
            .map(|(start, end)| Self {
                end_column: end.column,
                end_line: end.line,
                start_column: start.column,
                start_line: start.line,
            })
    }
    /// Resolve a query to a region only when it matches exactly one span.
    fn resolve(document: &DocumentIndex, query: &DocumentQuery) -> Option<Self> {
        match document.resolve(query) {
            | DocumentMatch::Unique(span) => Self::new(document, &span),
            | DocumentMatch::Ambiguous | DocumentMatch::Missing => None,
        }
    }
}
impl From<bool> for ResultKind {
    /// Map check success to a SARIF result kind.
    fn from(success: bool) -> Self {
        match success {
            | true => Self::Pass,
            | false => Self::Fail,
        }
    }
}
impl From<&CheckSeverity> for ResultLevel {
    /// Map the severity of an unsuccessful check to a SARIF result level.
    fn from(severity: &CheckSeverity) -> Self {
        match severity {
            | CheckSeverity::Error => Self::Error,
            | CheckSeverity::Warning => Self::Warning,
            | CheckSeverity::Info | CheckSeverity::Suggestion => Self::Note,
        }
    }
}
impl Rule {
    /// Build a descriptor, preferring an explicit check rule over the derived identity and description.
    fn resolve(explicit: Option<String>, derived: impl FnOnce() -> (String, String), category: &CheckCategory) -> Self {
        let (id, description) = match explicit {
            | Some(id) => (id, category.message().to_string()),
            | None => derived(),
        };
        Self {
            id,
            properties: RuleProperties {
                category: category.to_string(),
            },
            short_description: Message { text: description },
        }
    }
}
impl SarifLog {
    /// Build one run from checks, registering rules in first-seen order and rejecting conflicting descriptors.
    fn new(checks: &[Check], documents: Option<&DocumentIndexes>) -> Result<Self, Report> {
        let initial: Result<(Vec<Rule>, Vec<SarifResult>), Report> = Ok((Vec::new(), Vec::new()));
        checks
            .iter()
            .flat_map(|check| Diagnostics::new(check, documents).into_iter().map(move |diagnostic| (check, diagnostic)))
            .fold(initial, |state, (check, diagnostic)| {
                state.and_then(|(mut rules, mut results)| {
                    let existing = rules.iter().position(|rule| rule.id == diagnostic.rule.id);
                    let index = match existing {
                        | Some(index) if rules.get(index) == Some(&diagnostic.rule) => Ok(index),
                        | Some(_) => Err(eyre!("SARIF rule '{}' has conflicting descriptors", diagnostic.rule.id)),
                        | None => {
                            rules.push(diagnostic.rule.clone());
                            Ok(rules.len().saturating_sub(1))
                        }
                    };
                    index.map(|index| {
                        results.push(diagnostic.into_result(check, index));
                        (rules, results)
                    })
                })
            })
            .map(|(rules, results)| {
                let schema = SARIF_SCHEMA;
                let column_kind = SARIF_COLUMN_KIND;
                let driver = Driver {
                    information_uri: DOCUMENTATION_URL,
                    name: APPLICATION,
                    rules,
                    semantic_version: env!("CARGO_PKG_VERSION"),
                    version: env!("CARGO_PKG_VERSION"),
                };
                let tool = Tool { driver };
                Self {
                    schema,
                    runs: vec![Run { column_kind, results, tool }],
                    version: SARIF_VERSION,
                }
            })
    }
}
/// Serialize already-filtered checks as one pretty-printed SARIF 2.1.0 log.
///
/// `documents` supplies the host source indexes used to resolve physical regions;
/// without them every result keeps only its artifact and logical locations. Results follow check order and embedded diagnostic order.
pub fn to_sarif(checks: &[Check], documents: Option<&DocumentIndexes>) -> Result<String, Report> {
    SarifLog::new(checks, documents).and_then(|log| serde_json::to_string_pretty(&log).map_err(Report::new))
}
/// Normalize a derived rule identifier to dot-separated slugs.
fn normalize_rule_segment(value: &str) -> String {
    let normalized = value
        .split('.')
        .map(|segment| segment.sluggify())
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join(".");
    match normalized.is_empty() {
        | true => "unknown".to_string(),
        | false => normalized,
    }
}

#[cfg(test)]
mod tests;
