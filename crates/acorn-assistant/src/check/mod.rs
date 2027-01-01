//! What ACORN itself can tell about identifiers, metadata and Big-O expressions, without a network.
//!
//! The service runs these checks on every research request, whether or not the model asks for a tool. Findings about the request go into the
//! prompt, and a [`Check`] goes beside each suggested value that ACORN has a rule for.
use crate::{
    contract::profile::{ChatRequest, Check, ItemKind},
    util::constants::check::{DATE_ENDINGS, KEYWORDS, MAX_CANDIDATES, MAX_EXPRESSIONS, MAX_IDENTIFIER, MAX_SCAN},
    util::constants::contract::profile::MAX_FINDINGS,
};
use acorn_core::big_o::{ComparisonInput, ComparisonOutput, Dominance, Expression, MAX_INPUT_BYTES};
use acorn_schema::{
    namespaces::DEFAULT_ROR_SCHEMA_URI,
    pid::{Identifier, PID},
    validation::rules,
    vocabulary::{VocabularyFuzzyMode, VocabularyKind},
};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::fmt;
use serde_json::Value;

/// What ACORN found in the documents and the message of a request.
#[derive(Debug, Default)]
pub(crate) struct Findings {
    growth: Vec<ComparisonOutput>,
    identifiers: Vec<Check>,
    /// Whether there were more identifiers or expressions than are listed.
    is_partial: bool,
}
impl Check {
    fn date(text: &str) -> Self {
        let is_valid = |ending: &&str| rules::parse_timestamp(&format!("{text}{ending}")).is_ok();
        Self {
            scheme: None,
            valid: DATE_ENDINGS.iter().any(is_valid),
            value: None,
        }
    }
    /// Check the value of an item. Returns nothing when ACORN has no rule for it, which says nothing against the value.
    pub(crate) fn find(kind: ItemKind, text: &str, quotes: &[&str]) -> Option<Self> {
        match kind {
            | ItemKind::Date => Some(Self::date(text)),
            | ItemKind::Identifier => Self::identifier(text, quotes),
            | ItemKind::Keyword => Self::keyword(text),
            | _ => None,
        }
    }
    /// Check an identifier. A quote can hold the label that says what a bare number is, as in `ORCID: 0000-0002-1825-0097`.
    fn identifier(text: &str, quotes: &[&str]) -> Option<Self> {
        let is_named = |check: &Self| check.value.as_deref().is_some_and(|value| value.contains(text));
        let labeled = || quotes.iter().flat_map(|quote| Self::identifiers(quote)).find(is_named);
        let own = Self::identifiers(text).into_iter().next();
        own.clone().filter(|check| check.scheme.is_some()).or_else(labeled).or(own)
    }
    /// Check every identifier that `text` holds.
    pub(crate) fn identifiers(text: &str) -> Vec<Self> {
        let ambiguous = Identifier::find_ambiguous(text).into_iter().map(|value| Self {
            scheme: None,
            valid: true,
            value: Some(value),
        });
        Identifier::find_all(text)
            .into_iter()
            .filter_map(Self::of_identifier)
            .chain(ambiguous)
            .filter(|check| check.value.as_ref().is_some_and(|value| value.len() <= MAX_IDENTIFIER))
            .collect()
    }
    fn keyword(text: &str) -> Option<Self> {
        let known = VocabularyKind::Keywords.resolve([text], VocabularyFuzzyMode::Off);
        known.into_iter().next().map(|term| Self {
            scheme: Some(KEYWORDS.into()),
            valid: true,
            value: Some(term),
        })
    }
    /// Check a typed identifier. An address is one only when it belongs to ROR, which ACORN reads as an address when its check digits are wrong.
    fn of_identifier(identifier: Identifier) -> Option<Self> {
        let is_ror = identifier.kind.is_url() && identifier.value.starts_with(DEFAULT_ROR_SCHEMA_URI);
        let kind = if is_ror { PID::ROR } else { identifier.kind.clone() };
        (!kind.is_url()).then(|| Self {
            scheme: Some(kind.label().into()),
            valid: !is_ror && identifier.normalized().is_some_and(|found| found.kind == kind),
            value: Some(identifier.value),
        })
    }
}
impl Findings {
    /// Compare every two different expressions.
    fn compare(expressions: &[String]) -> Vec<ComparisonOutput> {
        let pairs = expressions
            .iter()
            .enumerate()
            .flat_map(|(index, left)| expressions.iter().skip(index.saturating_add(1)).map(move |right| (left, right)));
        let compared = pairs.map(|(left, right)| ComparisonInput {
            assumptions: BTreeMap::new(),
            left: left.clone(),
            right: right.clone(),
        });
        compared.filter_map(|input| input.compare().ok()).collect()
    }
    /// Return the identifiers that were found.
    pub(crate) fn into_identifiers(self) -> Vec<Check> {
        self.identifiers
    }
    /// Look through the start of each text, which bounds the work on a long message.
    pub(crate) fn new(texts: &[String]) -> Self {
        let start = |text: &'_ String| text.floor_char_boundary(MAX_SCAN);
        let starts = texts.iter().filter_map(|text| text.get(..start(text))).collect::<Vec<_>>();
        let found = starts.iter().flat_map(|text| Check::identifiers(text)).fold(Vec::new(), once);
        let written = starts
            .iter()
            .flat_map(|text| expressions(text))
            .map(ToOwned::to_owned)
            .fold(Vec::new(), once);
        let is_cut = texts.iter().any(|text| start(text) < text.len());
        let is_long = found.len() > MAX_FINDINGS || written.len() > MAX_EXPRESSIONS;
        Self {
            growth: Self::compare(written.get(..MAX_EXPRESSIONS).unwrap_or(&written)),
            identifiers: found.into_iter().take(MAX_FINDINGS).collect(),
            is_partial: is_cut || is_long,
        }
    }
}
impl fmt::Display for Findings {
    /// Write one line for each finding, or nothing. Values are quoted, because they come from the request.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let identifiers = self.identifiers.iter().map(|check| {
            let scheme = check.scheme.as_deref().unwrap_or("ORCID or ISNI");
            let value = Value::from(check.value.as_deref().unwrap_or_default());
            let result = if check.valid { "is well-formed" } else { "is NOT valid" };
            format!("- {scheme} {value} {result}")
        });
        let growth = self.growth.iter().map(|compared| {
            let [left, right] = [&compared.left, &compared.right].map(|side| Value::from(side.as_str()));
            match compared.dominance {
                | Dominance::Equivalent => format!("- {left} and {right} grow at the same rate"),
                | Dominance::Incomparable => format!("- neither {left} nor {right} always grows faster"),
                | Dominance::Left => format!("- {left} grows faster than {right}"),
                | Dominance::Right => format!("- {right} grows faster than {left}"),
                | Dominance::Undetermined => format!("- ACORN cannot tell which of {left} and {right} grows faster"),
            }
        });
        let rest = self.is_partial.then(|| "- There is more that ACORN did not check.".into());
        let lines = identifiers.chain(growth).chain(rest).collect::<Vec<String>>();
        formatter.write_str(&lines.join("\n"))
    }
}
impl ChatRequest {
    /// Return the texts that ACORN checks before a model reads them.
    pub(crate) fn checked_texts(&self) -> Vec<String> {
        let documents = self.documents().iter().map(|document| document.text.clone());
        documents.chain([self.message.clone()]).collect()
    }
}
/// Find the Big-O expressions in `text` that ACORN can read.
fn expressions(text: &str) -> impl Iterator<Item = &str> {
    let starts = text.match_indices("O(").filter(|(start, _)| {
        let last = text.get(..*start).and_then(|before| before.chars().next_back());
        !last.is_some_and(|letter| letter.is_alphanumeric() || letter == '_')
    });
    let closed = starts.take(MAX_CANDIDATES).filter_map(|(start, _)| {
        let rest = text.get(start..).unwrap_or_default();
        let brackets = rest.char_indices().take(MAX_INPUT_BYTES).scan(0_usize, |depth, (index, letter)| {
            *depth = match letter {
                | '(' => depth.saturating_add(1),
                | ')' => depth.saturating_sub(1),
                | _ => *depth,
            };
            Some((index, letter == ')' && *depth == 0))
        });
        let end = brackets.filter(|(_, is_end)| *is_end).map(|(index, _)| index).next();
        end.and_then(|end| rest.get(..=end))
    });
    closed.filter(|notation| !is_prose(notation) && Expression::parse(notation).is_ok())
}
/// Whether `notation` has two words in a row, such as `O(see below)`. ACORN would read them as two variables multiplied, and a document
/// could pass its own wording off as a result.
fn is_prose(notation: &str) -> bool {
    let is_word = |part: &str| part.len() > 1 && part.chars().all(|letter| letter.is_alphanumeric() || letter == '_') && !part.contains("log");
    let parts = notation.trim_start_matches("O(").trim_end_matches(')').split_whitespace();
    let words = parts.map(is_word).collect::<Vec<_>>();
    words.windows(2).any(|pair| pair == [true, true])
}
/// Add `value` to `kept` unless it is there.
fn once<T: PartialEq>(mut kept: Vec<T>, value: T) -> Vec<T> {
    if !kept.contains(&value) && kept.len() <= MAX_FINDINGS {
        kept.push(value);
    }
    kept
}

#[cfg(test)]
mod tests;
