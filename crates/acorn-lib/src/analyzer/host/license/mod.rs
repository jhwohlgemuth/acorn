//! Check license IDs against the SPDX catalog in the local database.
//!
//! The catalog is only read. A missing or empty one is never created or downloaded here, and never fails a record.
use crate::io::database::{resolve_database_path, schema::LicenseRow, Row};
use acorn_analysis::{check, Check, CheckBatch, CheckCategory, CheckSeverity};
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::OneOrMany;
use alloc::collections::BTreeMap;
use std::path::PathBuf;

/// Common license IDs that have no version number.
#[cfg(feature = "agentic")]
const COMMON_LICENSES: [&str; 7] = ["0BSD", "ISC", "MIT", "PostgreSQL", "Unlicense", "Zlib", "curl"];
const DEPRECATED_RULE: &str = "license.deprecated";
/// How SQLite and DuckDB say that a database has no license table yet.
const NO_TABLE: [&str; 2] = ["no such table", "does not exist"];
const UNCHECKED_RULE: &str = "license.unchecked";
const UNKNOWN_RULE: &str = "license.unknown";
/// Result of reading the SPDX license list. Share one between the records of a run, because reading it is slow.
pub(crate) enum LicenseCatalog {
    /// License IDs in lower case, each with whether it is deprecated.
    Listed(BTreeMap<String, bool>),
    /// The list was never downloaded.
    Missing,
    /// The list may exist but could not be read, for this reason.
    Unreadable(String),
}
struct LicenseUse<'a> {
    expression: &'a str,
    locator: String,
}
impl LicenseCatalog {
    /// Whether the text is one SPDX license ID.
    ///
    /// Without a list, only a common ID or one that ends in a version, such as `Apache-2.0`, is accepted.
    #[cfg(feature = "agentic")]
    pub(crate) fn names(&self, identifier: &str) -> bool {
        let is_versioned = identifier
            .split('-')
            .skip(1)
            .any(|part| part.starts_with(|letter: char| letter.is_ascii_digit()));
        let is_plain = identifier
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '.' | '+'));
        match self {
            | Self::Listed(licenses) => licenses.contains_key(&identifier.to_lowercase()),
            | Self::Missing | Self::Unreadable(_) => is_plain && (is_versioned || COMMON_LICENSES.contains(&identifier)),
        }
    }
    /// Read the downloaded catalog. It is missing when there is no database or the database holds no licenses.
    pub(crate) fn read(path: Option<PathBuf>) -> Self {
        let rows = resolve_database_path(path.as_ref()).and_then(|path| match path.is_file() {
            | true => LicenseRow::default().select_all(Some(path)),
            | false => Ok(Vec::new()),
        });
        match rows {
            | Ok(rows) => {
                let licenses = rows.into_iter().filter_map(|row| {
                    let deprecated = row.is_deprecated.unwrap_or_default();
                    row.identifier.map(|identifier| (identifier.to_lowercase(), deprecated))
                });
                let licenses = licenses.collect::<BTreeMap<_, _>>();
                if licenses.is_empty() {
                    Self::Missing
                } else {
                    Self::Listed(licenses)
                }
            }
            | Err(why) => {
                let why = why.to_string();
                let is_missing = NO_TABLE.iter().any(|text| why.contains(text));
                if is_missing {
                    Self::Missing
                } else {
                    Self::Unreadable(why)
                }
            }
        }
    }
    fn check(licenses: &BTreeMap<String, bool>, license: &LicenseUse<'_>, uri: &str) -> Vec<Check> {
        let findings = license.identifiers().filter_map(|identifier| {
            let name = identifier.to_lowercase();
            let deprecated = licenses.get(&name).or_else(|| licenses.get(name.trim_end_matches('+')));
            match deprecated {
                | Some(false) => None,
                | Some(true) => Some((identifier, "is deprecated in the SPDX license list", DEPRECATED_RULE)),
                | None => Some((identifier, "is not in the SPDX license list", UNKNOWN_RULE)),
            }
        });
        findings
            .map(|(identifier, problem, rule)| {
                check!(
                    CheckCategory::Schema,
                    true,
                    context: identifier.to_string(),
                    message: format!("License {identifier} {problem}"),
                    severity: CheckSeverity::Warning,
                    uri: uri.to_string()
                )
                .with_locator(Some(license.locator.clone()))
                .with_rule_id(rule)
            })
            .collect()
    }
}
impl LicenseUse<'_> {
    /// SPDX IDs named by the expression, without operators, exceptions and `LicenseRef-` terms.
    fn identifiers(&self) -> impl Iterator<Item = &str> {
        let words = self
            .expression
            .split(|letter: char| letter.is_whitespace() || matches!(letter, '(' | ')'));
        let words = words.filter(|word| !word.is_empty());
        let named = words.scan("", |previous, word| Some((core::mem::replace(previous, word), word)));
        named.filter_map(|(previous, word)| {
            let operator = ["AND", "OR", "WITH"].iter().any(|operator| word.eq_ignore_ascii_case(operator));
            let exception = previous.eq_ignore_ascii_case("WITH");
            (!operator && !exception && !word.contains("LicenseRef-")).then_some(word)
        })
    }
    fn listed(activity: &ResearchActivity) -> Vec<LicenseUse<'_>> {
        let own = activity.meta.rights.iter().flat_map(OneOrMany::iter).enumerate();
        let own = own.map(|(index, rights)| (format!("meta.rights[{index}]"), rights));
        let outputs = activity.meta.outputs.iter().flat_map(OneOrMany::iter).enumerate();
        let outputs = outputs.flat_map(|(output, value)| {
            let rights = value.rights_list.iter().flatten().enumerate();
            rights.map(move |(index, rights)| (format!("meta.outputs[{output}].rightsList[{index}]"), rights))
        });
        own.chain(outputs)
            .filter(|(_, rights)| {
                let scheme = rights.rights_identifier_scheme.as_deref();
                scheme.is_none_or(|scheme| scheme.eq_ignore_ascii_case("SPDX"))
            })
            .filter_map(|(locator, rights)| rights.rights_identifier.as_deref().map(|expression| LicenseUse { expression, locator }))
            .filter(|license| license.identifiers().next().is_some())
            .collect()
    }
}
/// Warn about unknown and deprecated license IDs without failing the record, or say once that they were not checked.
///
/// The catalog is asked for only when the record names a license.
pub(crate) fn license_checks<'a>(activity: &ResearchActivity, catalog: impl FnOnce() -> &'a LicenseCatalog, uri: &str) -> CheckBatch {
    let licenses = LicenseUse::listed(activity);
    licenses.first().map_or_else(CheckBatch::empty, |first| {
        let unchecked = |reason: &str| {
            let notice = check!(
                CheckCategory::Schema,
                false,
                message: format!("License IDs were not checked because the SPDX license list {reason}"),
                severity: CheckSeverity::Suggestion,
                uri: uri.to_string()
            );
            CheckBatch::single(notice.with_locator(Some(first.locator.clone())).with_rule_id(UNCHECKED_RULE))
        };
        match catalog() {
            | LicenseCatalog::Listed(catalog) => {
                let checks = licenses.iter().flat_map(|license| LicenseCatalog::check(catalog, license, uri));
                checks.collect()
            }
            | LicenseCatalog::Missing => unchecked("is not downloaded"),
            | LicenseCatalog::Unreadable(why) => unchecked(&format!("could not be read: {why}")),
        }
    })
}

#[cfg(test)]
mod tests;
