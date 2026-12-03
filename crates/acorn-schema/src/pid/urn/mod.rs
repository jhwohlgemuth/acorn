//! [Uniform Resource Name (URN)](https://www.rfc-editor.org/rfc/rfc8141) parsing and formatting.
use crate::pid::{PersistentIdentifier, PersistentIdentifierParse};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::trim_unmatched_trailing_parentheses;
use core::fmt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A generic RFC 8141 Uniform Resource Name (URN).
/// ## Note
/// Validation covers generic URN syntax only.
/// It does not establish namespace registration, namespace-specific assignment, existence, or resolution.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct URN {
    /// Namespace identifier (NID), normalized to lowercase.
    pub namespace_identifier: String,
    /// Namespace-specific string (NSS), with percent-triplet hex digits normalized to uppercase.
    pub namespace_specific_string: String,
    /// Optional resolution component without its `?+` delimiter.
    pub r_component: Option<String>,
    /// Optional query component without its `?=` delimiter.
    pub q_component: Option<String>,
    /// Optional fragment component without its `#` delimiter.
    pub f_component: Option<String>,
}
struct UrnComponents<'value> {
    namespace_identifier: &'value str,
    namespace_specific_string: &'value str,
    r_component: Option<&'value str>,
    q_component: Option<&'value str>,
    f_component: Option<&'value str>,
}
impl fmt::Display for URN {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.complete_name())
    }
}
impl PersistentIdentifier for URN {
    fn new() -> Self {
        Self::default()
    }
    fn schema_uri(&self) -> String {
        "urn".to_string()
    }
    fn identifier(&self) -> String {
        match (self.namespace_identifier.is_empty(), self.namespace_specific_string.is_empty()) {
            | (false, false) => format!("{}:{}", self.namespace_identifier, self.namespace_specific_string),
            | _ => String::new(),
        }
    }
    fn prefix(&self) -> Option<String> {
        (!self.namespace_identifier.is_empty()).then(|| self.namespace_identifier.clone())
    }
    fn suffix(&self) -> Option<String> {
        (!self.namespace_specific_string.is_empty()).then(|| self.namespace_specific_string.clone())
    }
}
impl PersistentIdentifierParse for URN {
    fn find_all(value: impl ToString) -> Vec<Self> {
        let value = value.to_string();
        let lowercase = value.to_ascii_lowercase();
        lowercase
            .match_indices("urn:")
            .filter(|(start, _)| is_candidate_boundary(&value, *start))
            .filter_map(|(start, _)| value.get(start..))
            .filter_map(candidate)
            .filter_map(|candidate| parse(candidate).or_else(|| parse(candidate.trim_end_matches('?'))))
            .collect()
    }
    fn format(value: impl ToString) -> String {
        parse(value.to_string().trim()).map_or_else(String::new, |urn| urn.to_string())
    }
    fn from_string(value: impl ToString) -> Self {
        parse(value.to_string().trim()).unwrap_or_default()
    }
    fn is_valid(value: impl ToString) -> bool {
        parse(value.to_string().trim()).is_some()
    }
}
impl URN {
    /// Return the normalized assigned name, excluding r-, q-, and f-components.
    pub fn assigned_name(&self) -> String {
        match self.identifier().is_empty() {
            | true => String::new(),
            | false => format!("urn:{}", self.identifier()),
        }
    }
    /// Return the RFC 8141 generic equivalence key.
    ///
    /// Generic equivalence compares the normalized assigned name and ignores r-, q-, and f-components.
    pub fn equivalence_key(&self) -> String {
        self.assigned_name()
    }
    fn complete_name(&self) -> String {
        let assigned_name = self.assigned_name();
        match assigned_name.is_empty() {
            | true => String::new(),
            | false => format!(
                "{assigned_name}{}{}{}",
                self.r_component.as_ref().map_or_else(String::new, |value| format!("?+{value}")),
                self.q_component.as_ref().map_or_else(String::new, |value| format!("?={value}")),
                self.f_component.as_ref().map_or_else(String::new, |value| format!("#{value}"))
            ),
        }
    }
}
fn candidate(value: &str) -> Option<&str> {
    let end = value
        .char_indices()
        .skip(4)
        .find(|(_, character)| !is_candidate_character(*character))
        .map_or(value.len(), |(index, _)| index);
    value.get(..end).map(trim_candidate).filter(|candidate| !candidate.is_empty())
}
fn is_candidate_boundary(value: &str, start: usize) -> bool {
    value
        .get(..start)
        .and_then(|prefix| prefix.chars().next_back())
        .is_none_or(|character| character.is_whitespace() || matches!(character, '"' | '\'' | '<' | '>' | '[' | ']' | '{' | '}' | '(' | ')' | ','))
}
fn is_candidate_character(character: char) -> bool {
    character.is_ascii() && (is_pchar(character as u8) || matches!(character, '/' | '?' | '#'))
}
fn is_pchar(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
        || matches!(
            byte,
            b'-' | b'.' | b'_' | b'~' | b'%' | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=' | b':' | b'@'
        )
}
fn normalize_percent_triplets(value: &str) -> String {
    let bytes = value.as_bytes();
    bytes
        .iter()
        .enumerate()
        .map(|(index, byte)| {
            let follows_percent = bytes.get(index.saturating_sub(1)).is_some_and(|previous| *previous == b'%')
                || bytes.get(index.saturating_sub(2)).is_some_and(|previous| *previous == b'%');
            char::from(if follows_percent { byte.to_ascii_uppercase() } else { *byte })
        })
        .collect()
}
fn parse(value: &str) -> Option<URN> {
    value
        .get(..4)
        .filter(|scheme| scheme.eq_ignore_ascii_case("urn:"))
        .and_then(|_| value.get(4..))
        .and_then(split_fragment)
        .and_then(|(value, f_component)| {
            split_rq_components(value).and_then(|(assigned_name, r_component, q_component)| {
                assigned_name
                    .split_once(':')
                    .and_then(|(namespace_identifier, namespace_specific_string)| {
                        let components = UrnComponents {
                            namespace_identifier,
                            namespace_specific_string,
                            r_component,
                            q_component,
                            f_component,
                        };
                        valid_components(&components).then(|| URN {
                            namespace_identifier: namespace_identifier.to_ascii_lowercase(),
                            namespace_specific_string: normalize_percent_triplets(namespace_specific_string),
                            r_component: r_component.map(ToString::to_string),
                            q_component: q_component.map(ToString::to_string),
                            f_component: f_component.map(ToString::to_string),
                        })
                    })
            })
        })
}
fn split_fragment(value: &str) -> Option<(&str, Option<&str>)> {
    match value.split_once('#') {
        | Some((assigned_and_rq, fragment)) if !fragment.contains('#') => Some((assigned_and_rq, Some(fragment))),
        | None => Some((value, None)),
        | _ => None,
    }
}
fn split_rq_components(value: &str) -> Option<(&str, Option<&str>, Option<&str>)> {
    match value.find('?') {
        | Some(index) => value.get(index..index.saturating_add(2)).and_then(|delimiter| {
            let assigned_name = value.get(..index);
            let component = value.get(index.saturating_add(2)..);
            match (delimiter, assigned_name, component) {
                | ("?+", Some(assigned_name), Some(component)) => match component.find("?=") {
                    | Some(query_index) => {
                        let resolution = component.get(..query_index);
                        let query = component.get(query_index.saturating_add(2)..);
                        match (resolution, query) {
                            | (Some(resolution), Some(query)) => Some((assigned_name, Some(resolution), Some(query))),
                            | _ => None,
                        }
                    }
                    | None => Some((assigned_name, Some(component), None)),
                },
                | ("?=", Some(assigned_name), Some(component)) => Some((assigned_name, None, Some(component))),
                | _ => None,
            }
        }),
        | None => Some((value, None, None)),
    }
}
fn trim_candidate(value: &str) -> &str {
    let trimmed = value.trim_end_matches(['.', ',', ';', ':', '!']);
    trim_unmatched_trailing_parentheses(trimmed)
}
fn valid_component(value: &str, allow_empty: bool, allow_question: bool) -> bool {
    let bytes = value.as_bytes();
    let length_is_valid = allow_empty || !bytes.is_empty();
    let first_is_valid = bytes.first().is_none_or(|byte| is_pchar(*byte));
    let characters_are_valid = bytes
        .iter()
        .all(|byte| is_pchar(*byte) || *byte == b'/' || (allow_question && *byte == b'?'));
    length_is_valid && first_is_valid && characters_are_valid && valid_percent_encoding(value)
}
fn valid_components(components: &UrnComponents<'_>) -> bool {
    valid_nid(components.namespace_identifier)
        && valid_component(components.namespace_specific_string, false, false)
        && components.r_component.is_none_or(|value| valid_component(value, false, true))
        && components.q_component.is_none_or(|value| valid_component(value, false, true))
        && components.f_component.is_none_or(|value| valid_component(value, true, true))
}
fn valid_nid(value: &str) -> bool {
    let bytes = value.as_bytes();
    matches!(bytes.len(), 2..=32)
        && bytes.first().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.last().is_some_and(u8::is_ascii_alphanumeric)
        && bytes.iter().all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
}
fn valid_percent_encoding(value: &str) -> bool {
    let bytes = value.as_bytes();
    value.is_ascii()
        && bytes.iter().enumerate().all(|(index, byte)| {
            *byte != b'%'
                || bytes.get(index.saturating_add(1)).is_some_and(u8::is_ascii_hexdigit)
                    && bytes.get(index.saturating_add(2)).is_some_and(u8::is_ascii_hexdigit)
        })
}

#[cfg(all(test, feature = "std"))]
mod tests;
