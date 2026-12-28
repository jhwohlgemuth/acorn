//! Check license IDs against the SPDX catalog in the local database.
//!
//! The catalog is only read. A missing or empty one is never created or downloaded here, and never fails a record.
use crate::io::database::{resolve_database_path, schema::LicenseRow, Row};
use acorn_analysis::{check, Check, CheckBatch, CheckCategory, CheckSeverity};
use acorn_schema::standard::rads::ResearchActivity;
use acorn_schema::OneOrMany;
use alloc::collections::BTreeMap;
use std::path::PathBuf;

const DEPRECATED_RULE: &str = "license.deprecated";
const UNCHECKED_RULE: &str = "license.unchecked";
const UNKNOWN_RULE: &str = "license.unknown";

/// SPDX license IDs in lower case, each with whether it is deprecated.
pub(crate) struct LicenseCatalog(BTreeMap<String, bool>);
struct LicenseUse<'a> {
    expression: &'a str,
    locator: String,
}
impl LicenseCatalog {
    /// Read the downloaded catalog. Returns `None` when there is no database or it holds no licenses.
    pub(crate) fn read(path: Option<PathBuf>) -> Option<Self> {
        let path = resolve_database_path(path.as_ref()).ok().filter(|path| path.is_file());
        let rows = path
            .and_then(|path| LicenseRow::default().select_all(Some(path)).ok())
            .unwrap_or_default();
        let licenses = rows.into_iter().filter_map(|row| {
            let deprecated = row.is_deprecated.unwrap_or_default();
            row.identifier.map(|identifier| (identifier.to_lowercase(), deprecated))
        });
        let licenses = licenses.collect::<BTreeMap<_, _>>();
        (!licenses.is_empty()).then_some(Self(licenses))
    }
    fn check(&self, license: &LicenseUse<'_>, uri: &str) -> Vec<Check> {
        let findings = license.identifiers().filter_map(|identifier| {
            let name = identifier.to_lowercase();
            let deprecated = self.0.get(&name).or_else(|| self.0.get(name.trim_end_matches('+')));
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
/// The catalog is read only when the record names a license.
pub(crate) fn license_checks(activity: &ResearchActivity, catalog: impl FnOnce() -> Option<LicenseCatalog>, uri: &str) -> CheckBatch {
    let licenses = LicenseUse::listed(activity);
    let first = licenses.first();
    match (first.and_then(|_| catalog()), first) {
        | (_, None) => CheckBatch::empty(),
        | (Some(catalog), Some(_)) => licenses.iter().flat_map(|license| catalog.check(license, uri)).collect(),
        | (None, Some(first)) => {
            let notice = check!(
                CheckCategory::Schema,
                false,
                message: "License IDs were not checked because the SPDX license list is not downloaded",
                severity: CheckSeverity::Suggestion,
                uri: uri.to_string()
            );
            CheckBatch::single(notice.with_locator(Some(first.locator.clone())).with_rule_id(UNCHECKED_RULE))
        }
    }
}

#[cfg(test)]
mod tests;
