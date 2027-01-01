//! Whether the licenses that an activity records in `rights` make it open source, closed source or neither.
use acorn_schema::standard::rads::StructuredRights;
use acorn_web::util::constants::license::{CLOSED_PHRASES, FILLER_WORDS, NAME_PARTS, NOT_STATED, OPEN_SOURCE_LICENSES, OPERATORS};
use alloc::collections::BTreeSet;
use serde_json::Value;

/// What one license or statement means for the source. A work under several at once follows the last of them in this order.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Terms {
    /// Terms that are not an open-source license and do not close the source either, such as Creative Commons.
    Other,
    /// A license that the Open Source Initiative approved.
    Open,
    /// A custom `LicenseRef-` license, or a statement that keeps the source closed.
    Closed,
}
/// The part of a license expression between two parentheses.
#[derive(Clone, Copy, Debug, Default)]
struct Group {
    /// The best of the alternatives before the last `OR`.
    choice: Option<Terms>,
    /// Every license since the last `OR`, which all apply together.
    together: Option<Terms>,
}
impl Group {
    /// Start another alternative.
    fn alternative(self) -> Self {
        Self {
            choice: self.terms(),
            together: None,
        }
    }
    /// Terms of the whole group, for someone who takes the most open alternative.
    fn terms(self) -> Option<Terms> {
        let alternatives = [self.choice, self.together].into_iter().flatten();
        alternatives.max_by_key(|terms| terms.openness())
    }
    /// Add a license that applies as well.
    fn with(self, terms: Option<Terms>) -> Self {
        Self {
            together: self.together.max(terms),
            ..self
        }
    }
}
impl Terms {
    /// Terms of an SPDX license expression, or nothing when it names no license.
    fn from_expression(expression: &str) -> Option<Self> {
        let spaced = expression.replace('(', " ( ").replace(')', " ) ");
        let start = (vec![Group::default()], "");
        let (groups, _) = spaced.split_whitespace().fold(start, |(mut groups, previous), word| {
            let group = groups.pop().unwrap_or_default();
            match word.to_ascii_uppercase().as_str() {
                | "(" => groups.extend([group, Group::default()]),
                | ")" => {
                    let outer = groups.pop().unwrap_or_default();
                    groups.push(outer.with(group.terms()));
                }
                | "AND" | "WITH" => groups.push(group),
                | "OR" => groups.push(group.alternative()),
                | _ if previous.eq_ignore_ascii_case("WITH") => groups.push(group),
                | _ => groups.push(group.with(Some(Self::from_license(word)))),
            }
            (groups, word)
        });
        groups.into_iter().filter_map(Group::terms).max()
    }
    /// Terms of one license ID, in any letter case.
    fn from_license(identifier: &str) -> Self {
        let name = identifier.trim_end_matches('+');
        let custom = name.to_ascii_lowercase().contains("licenseref-");
        if Self::is_open_source(name) {
            Self::Open
        } else if custom || name.eq_ignore_ascii_case("proprietary") {
            Self::Closed
        } else {
            Self::Other
        }
    }
    /// Terms of an open-source license given by its common name, such as "Apache License, Version 2.0", or nothing for any other text.
    ///
    /// The whole text has to be the name, so a sentence that mentions a license does not count.
    fn from_name(name: &str) -> Option<Self> {
        let plain = name.to_lowercase().replace(['"', '\'', '“', '”', ','], " ");
        let words = plain.split_whitespace().flat_map(|word| {
            // `v3` and `gplv3` give their version after the last `v`.
            let versioned = word
                .rsplit_once('v')
                .filter(|(_, version)| version.starts_with(|letter: char| letter.is_ascii_digit()));
            let (start, version) = versioned.unwrap_or((word, ""));
            [start.trim_end_matches('-'), version]
        });
        let kept = words.filter(|word| !word.is_empty() && !FILLER_WORDS.contains(word)).collect::<Vec<_>>();
        let identifier = NAME_PARTS.iter().fold(kept.join("-"), |text, (part, id)| text.replace(part, id));
        let short = identifier.trim_end_matches('+');
        let parts = short.split('-').map(|part| match part.parse::<u8>() {
            | Ok(version) => format!("{version}.0"),
            | Err(_) => part.to_owned(),
        });
        let full = parts.collect::<Vec<_>>().join("-");
        (Self::is_open_source(short) || Self::is_open_source(&full)).then_some(Self::Open)
    }
    /// Terms of one entry in `rights`, or nothing when it only gives an access condition.
    ///
    /// The license ID decides, then the address of the license, then the statement. An ID or address that says nothing by itself still counts
    /// as other terms.
    fn from_rights(rights: &StructuredRights) -> Option<Self> {
        let scheme = rights.rights_identifier_scheme.as_deref();
        let spdx = scheme.is_none_or(|scheme| scheme.eq_ignore_ascii_case("SPDX"));
        let identifier = rights.rights_identifier.as_deref();
        let license = identifier
            .filter(|_| spdx)
            .and_then(|text| Self::from_name(text).or_else(|| Self::from_expression(text)));
        let address = rights.rights_uri.as_deref().and_then(Self::from_uri);
        let statement = rights.rights.as_deref().and_then(Self::from_statement);
        let mut references = [identifier, rights.rights_uri.as_deref()].into_iter().flatten();
        let given = references.any(|text| !text.trim().is_empty());
        license.or(address).or(statement).or(given.then_some(Self::Other))
    }
    /// Terms of a statement, which can be a license name or an expression such as `MIT OR Apache-2.0`.
    fn from_statement(statement: &str) -> Option<Self> {
        let text = statement.trim().to_lowercase();
        let closed = CLOSED_PHRASES.iter().any(|phrase| text.contains(phrase));
        let expression = Some(statement).filter(|statement| Self::is_expression(statement));
        let stated = (!text.is_empty()).then_some(if closed { Self::Closed } else { Self::Other });
        expression
            .and_then(Self::from_expression)
            .or_else(|| Self::from_name(statement))
            .or(stated)
    }
    /// Terms of a license named by its address at the Open Source Initiative or SPDX.
    fn from_uri(uri: &str) -> Option<Self> {
        let full = uri.trim().split_once("://").map_or("", |(_, address)| address);
        let address = full.strip_prefix("www.").unwrap_or(full);
        if address.starts_with("opensource.org/license") {
            Some(Self::Open)
        } else {
            let license = address.strip_prefix("spdx.org/licenses/");
            license.and_then(|name| Self::from_expression(name.trim_end_matches('/').trim_end_matches(".html")))
        }
    }
    /// Whether `statement` only has license IDs joined by operators, so prose such as "Fair and reasonable" is not one.
    fn is_expression(statement: &str) -> bool {
        let spaced = statement.replace(['(', ')'], " ");
        let words = spaced.split_whitespace().collect::<Vec<_>>();
        let joined = words.iter().enumerate().all(|(index, word)| {
            let operator = OPERATORS.iter().any(|operator| word.eq_ignore_ascii_case(operator));
            let previous = index.checked_sub(1).and_then(|index| words.get(index));
            let exception = previous.is_some_and(|previous| previous.eq_ignore_ascii_case("WITH"));
            // An ID that is not on the list still has a version, as in `CC-BY-4.0`.
            let license = Self::from_license(word) != Self::Other || word.contains(|letter: char| letter.is_ascii_digit());
            if index % 2 == 1 {
                operator
            } else {
                !operator && (exception || license)
            }
        });
        joined && words.len() % 2 == 1
    }
    /// Whether the Open Source Initiative approved the license with this ID, in any letter case.
    fn is_open_source(identifier: &str) -> bool {
        OPEN_SOURCE_LICENSES.iter().any(|license| license.eq_ignore_ascii_case(identifier))
    }
    /// Label of an activity with these `rights`, each an object or its short text.
    pub(super) fn label(rights: &[&Value]) -> &'static str {
        let entries = rights.iter().filter_map(|value| match value.as_str() {
            | Some(text) => Some(StructuredRights::from(text.to_owned())),
            | None => serde_json::from_value((*value).clone()).ok(),
        });
        let terms = entries.filter_map(|entry| Self::from_rights(&entry)).collect::<BTreeSet<_>>();
        match (terms.contains(&Self::Open), terms.contains(&Self::Closed)) {
            | (true, true) => "Open and closed source",
            | (true, false) => "Open source",
            | (false, true) => "Closed source",
            | (false, false) if terms.is_empty() => NOT_STATED,
            | (false, false) => "Other terms",
        }
    }
    /// Rank among alternatives, of which people can take the most open one.
    const fn openness(self) -> u8 {
        match self {
            | Self::Closed => 0,
            | Self::Other => 1,
            | Self::Open => 2,
        }
    }
}

#[cfg(test)]
mod tests;
