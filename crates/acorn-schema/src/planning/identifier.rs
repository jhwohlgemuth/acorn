//! Phase identifiers and the naming standard they enforce.
use crate::util::constants::app::PHASE_IDENTIFIER_PATTERN;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use core::str::FromStr;
use derive_more::Display;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_with::{DeserializeFromStr, SerializeDisplay};

/// Identifier of an executable phase.
///
/// Every identifier has one of three forms, and parsing rejects anything else:
/// - a plan code, a hyphen, a number, and an optional uppercase suffix, such as `PWB-10A`;
/// - `Phase` and a number, such as `Phase 2` (any capitalization of `phase` is rendered as `Phase`);
/// - a bare number, such as `2`.
///
/// Serialized identifiers match [`PHASE_IDENTIFIER_PATTERN`].
/// ### Example
/// ```rust
/// use acorn_schema::planning::PhaseIdentifier;
///
/// let coded: Result<PhaseIdentifier, _> = "PWB-10A".parse();
/// let numbered: Result<PhaseIdentifier, _> = "phase 2".parse();
/// assert_eq!(coded.map(|id| id.to_string()), Ok("PWB-10A".to_string()));
/// assert_eq!(numbered.map(|id| id.to_string()), Ok("Phase 2".to_string()));
/// assert!("pwb-10".parse::<PhaseIdentifier>().is_err());
/// ```
#[derive(Clone, Debug, DeserializeFromStr, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, SerializeDisplay)]
#[schemars(schema_with = "PhaseIdentifier::schema")]
pub struct PhaseIdentifier(String);
impl FromStr for PhaseIdentifier {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::heading(value.trim())
            .filter(|(_, rest)| rest.is_empty())
            .map(|(id, _)| id)
            .ok_or_else(|| format!("`{value}` is not a phase identifier such as `PWB-10A`, `Phase 2`, or `2`"))
    }
}
impl PhaseIdentifier {
    /// Return the identifier text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// A plan-coded identifier such as `PWB-10A` at the start of `text`, and the text after it.
    pub(super) fn coded(text: &str) -> Option<(Self, &str)> {
        let prefix = text
            .chars()
            .take_while(|character| character.is_ascii_uppercase() || character.is_ascii_digit())
            .count();
        let starts_upper = text.starts_with(|character: char| character.is_ascii_uppercase());
        let after_prefix = text.get(prefix..).unwrap_or_default();
        let digits = after_prefix
            .strip_prefix('-')
            .map(|rest| rest.chars().take_while(char::is_ascii_digit).count())
            .unwrap_or_default();
        let number_end = prefix.saturating_add(1).saturating_add(digits);
        let after_number = text.get(number_end..).unwrap_or_default();
        let next = after_number.get(1..).unwrap_or_default();
        let suffixed = after_number.starts_with(|character: char| character.is_ascii_uppercase())
            && !next.starts_with(|character: char| character.is_alphanumeric());
        let end = match suffixed {
            | true => number_end.saturating_add(1),
            | false => number_end,
        };
        let boundary = !text
            .get(end..)
            .unwrap_or_default()
            .starts_with(|character: char| character.is_alphanumeric());
        (starts_upper && digits > 0 && boundary)
            .then(|| text.get(..end).zip(text.get(end..)))
            .flatten()
            .map(|(id, rest)| (Self(id.to_string()), rest))
    }
    /// The identifier that starts a phase heading (`Phase 2`, `PWB-10A`, or `2`) and the rest of the heading.
    pub(super) fn heading(heading: &str) -> Option<(Self, &str)> {
        let lowered = heading.to_ascii_lowercase();
        let after_word = lowered
            .strip_prefix("phase")
            .filter(|rest| rest.starts_with([' ', '\t']))
            .map(str::trim_start);
        let digits = after_word
            .map(|rest| rest.chars().take_while(char::is_ascii_digit).count())
            .filter(|digits| *digits > 0);
        match digits {
            | Some(digits) => {
                let start = heading.len().saturating_sub(after_word.map(str::len).unwrap_or_default());
                let end = start.saturating_add(digits);
                heading
                    .get(start..end)
                    .zip(heading.get(end..))
                    .and_then(|(number, rest)| Self::numbered(number).map(|id| (id, rest)))
            }
            | None => Self::coded(heading).or_else(|| {
                let digits = heading.chars().take_while(char::is_ascii_digit).count();
                let boundary = heading
                    .get(digits..)
                    .is_some_and(|rest| !rest.starts_with(|character: char| character.is_alphanumeric()));
                (digits > 0 && boundary)
                    .then(|| heading.get(..digits).zip(heading.get(digits..)))
                    .flatten()
                    .map(|(number, rest)| (Self(number.to_string()), rest))
            }),
        }
    }
    /// `Phase <number>` for a numbered list item; `None` unless `number` is ASCII digits.
    pub(super) fn numbered(number: &str) -> Option<Self> {
        let digits = !number.is_empty() && number.chars().all(|character| character.is_ascii_digit());
        digits.then(|| Self(format!("Phase {number}")))
    }
    /// Plan-coded identifiers such as `PWB-10A` that start at a word boundary anywhere in `text`.
    /// ### Example
    /// ```rust
    /// use acorn_schema::planning::PhaseIdentifier;
    ///
    /// let found: Vec<String> = PhaseIdentifier::scan("PWB-02 and an accepted ACK-10A").iter().map(ToString::to_string).collect();
    /// assert_eq!(found, ["PWB-02", "ACK-10A"]);
    /// ```
    pub fn scan(text: &str) -> Vec<Self> {
        text.char_indices()
            .filter(|(index, character)| {
                let previous = text.get(..*index).and_then(|before| before.chars().next_back());
                character.is_ascii_uppercase() && !previous.is_some_and(|previous| previous.is_alphanumeric() || previous == '-')
            })
            .filter_map(|(index, _)| text.get(index..).and_then(Self::coded).map(|(id, _)| id))
            .collect()
    }
    fn schema(_: &mut SchemaGenerator) -> Schema {
        Schema::try_from(serde_json::json!({"type": "string", "pattern": PHASE_IDENTIFIER_PATTERN})).unwrap_or_default()
    }
}
