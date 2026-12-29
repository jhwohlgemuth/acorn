//! Whether the licenses that an activity records in `rights` make it open source, closed source or neither.
use acorn_schema::standard::rads::StructuredRights;
use alloc::collections::BTreeSet;
use serde_json::Value;

/// Words that say a statement keeps the source closed.
const CLOSED_PHRASES: [&str; 3] = ["all rights reserved", "closed source", "closed-source"];
/// Words that a license name can have or leave out.
const FILLER_WORDS: [&str; 5] = ["gnu", "licence", "license", "the", "version"];
/// Parts of common license names and what an SPDX ID has in their place. A longer name comes before one that it contains.
const NAME_PARTS: [(&str, &str); 11] = [
    ("affero-general-public", "agpl"),
    ("lesser-general-public", "lgpl"),
    ("library-general-public", "lgpl"),
    ("general-public", "gpl"),
    ("mozilla-public", "mpl"),
    ("eclipse-public", "epl"),
    ("european-union-public", "eupl"),
    ("boost-software", "bsl"),
    ("sil-open-font", "ofl"),
    ("-new-or-revised", ""),
    ("-simplified", ""),
];
/// Words that join the licenses of an expression.
const OPERATORS: [&str; 3] = ["AND", "OR", "WITH"];
/// Label of activities whose rights name no license or statement.
pub(super) const NOT_STATED: &str = "Not stated";
/// Licenses that the Open Source Initiative approved, from the SPDX license list of 2026-12-27.
///
/// A trailing `+` is removed before an ID is looked up, so the list has no such IDs.
const OPEN_SOURCE_LICENSES: [&str; 149] = [
    "0BSD",
    "AAL",
    "AFL-1.1",
    "AFL-1.2",
    "AFL-2.0",
    "AFL-2.1",
    "AFL-3.0",
    "AGPL-3.0",
    "AGPL-3.0-only",
    "AGPL-3.0-or-later",
    "ALGLIB-Documentation",
    "Apache-1.1",
    "Apache-2.0",
    "APL-1.0",
    "APSL-1.0",
    "APSL-1.1",
    "APSL-1.2",
    "APSL-2.0",
    "Artistic-1.0",
    "Artistic-1.0-cl8",
    "Artistic-1.0-Perl",
    "Artistic-2.0",
    "BlueOak-1.0.0",
    "BSD-1-Clause",
    "BSD-2-Clause",
    "BSD-2-Clause-Patent",
    "BSD-3-Clause",
    "BSD-3-Clause-LBNL",
    "BSD-3-Clause-Open-MPI",
    "BSD-ask-to-endorse",
    "BSL-1.0",
    "CAL-1.0",
    "CAL-1.0-Combined-Work-Exception",
    "CATOSL-1.1",
    "CDDL-1.0",
    "CDDL-1.1",
    "CECILL-2.1",
    "CERN-OHL-P-2.0",
    "CERN-OHL-S-2.0",
    "CERN-OHL-W-2.0",
    "CNRI-Python",
    "CNRI-Python-GPL-Compatible",
    "CPAL-1.0",
    "CPL-1.0",
    "CUA-OPL-1.0",
    "curl",
    "ECL-1.0",
    "ECL-2.0",
    "EFL-1.0",
    "EFL-2.0",
    "Entessa",
    "EPL-1.0",
    "EPL-2.0",
    "EUDatagrid",
    "EUPL-1.1",
    "EUPL-1.2",
    "Fair",
    "Frameworx-1.0",
    "GPL-2.0",
    "GPL-2.0-only",
    "GPL-2.0-or-later",
    "GPL-3.0",
    "GPL-3.0-only",
    "GPL-3.0-or-later",
    "GPL-3.0-with-GCC-exception",
    "HPND",
    "ICU",
    "Intel",
    "IPA",
    "IPL-1.0",
    "ISC",
    "Jam",
    "LGPL-2.0",
    "LGPL-2.0-only",
    "LGPL-2.0-or-later",
    "LGPL-2.1",
    "LGPL-2.1-only",
    "LGPL-2.1-or-later",
    "LGPL-3.0",
    "LGPL-3.0-only",
    "LGPL-3.0-or-later",
    "LiLiQ-P-1.1",
    "LiLiQ-R-1.1",
    "LiLiQ-Rplus-1.1",
    "LPL-1.0",
    "LPL-1.02",
    "LPPL-1.3c",
    "MirOS",
    "MIT",
    "MIT-0",
    "MIT-Modern-Variant",
    "Motosoto",
    "MPL-1.0",
    "MPL-1.1",
    "MPL-2.0",
    "MPL-2.0-no-copyleft-exception",
    "MS-PL",
    "MS-RL",
    "MulanPSL-2.0",
    "Multics",
    "NASA-1.3",
    "Naumen",
    "NCSA",
    "NGPL",
    "Nokia",
    "NPOSL-3.0",
    "NTP",
    "OCLC-2.0",
    "OFL-1.1",
    "OFL-1.1-no-RFN",
    "OFL-1.1-RFN",
    "OGTSL",
    "OLDAP-2.8",
    "OLFL-1.3",
    "OSC-1.0",
    "OSET-PL-2.1",
    "OSL-1.0",
    "OSL-2.0",
    "OSL-2.1",
    "OSL-3.0",
    "PHP-3.0",
    "PHP-3.01",
    "PostgreSQL",
    "Python-2.0",
    "Python-2.0.1",
    "QPL-1.0",
    "RPL-1.1",
    "RPL-1.5",
    "RPSL-1.0",
    "RSCPL",
    "SimPL-2.0",
    "SISSL",
    "Sleepycat",
    "SPL-1.0",
    "UCL-1.0",
    "Unicode-3.0",
    "Unicode-DFS-2016",
    "Unlicense",
    "UPL-1.0",
    "VSL-1.0",
    "W3C",
    "W3C-20150513",
    "Watcom-1.0",
    "WordNet",
    "wxWindows",
    "Xnet",
    "Zlib",
    "ZPL-2.0",
    "ZPL-2.1",
];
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
