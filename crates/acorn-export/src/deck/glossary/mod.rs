//! Glossary: abbreviations and terms on the slides, with what they mean.
use crate::util::constants::{BUILTIN_TERMS, MAX_ABBREVIATION};
use acorn_core::prelude::alloc::{String, ToString, Vec};
use acorn_core::util::assets::EmbeddedAssets;
use acorn_schema::util::assets::Constant;
use acorn_schema::vocabulary::{VocabularyKind, VocabularyOptions, VocabularyOutcome, VocabularyResolver};
use alloc::collections::{BTreeMap, BTreeSet};

/// Terms that occur in a presentation, by their meaning.
///
/// A meaning comes from the first of these that has one: the slide template, the text itself where it spells an
/// abbreviation out, the sponsors ACORN knows, a short list of explained terms, and ACORN's list of acronyms.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Glossary(BTreeMap<String, String>);
/// A part of a text, which may be a term.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Passage<'a> {
    /// Meaning, for a term.
    pub(super) meaning: Option<&'a str>,
    pub(super) text: &'a str,
}
impl Glossary {
    /// Whether no term was found.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Meaning of a term.
    pub fn meaning(&self, term: &str) -> Option<&str> {
        self.0.get(term).map(String::as_str)
    }
    /// Find the terms of a presentation: `own` has the meanings that a slide template gives, `source` is everything the
    /// source says, and `shown` is what the slides show.
    /// ### Example
    /// ```rust
    /// use acorn_export::deck::Glossary;
    ///
    /// let source = ["Discontinuous Galerkin (DG) methods", "DG scales"].map(String::from);
    /// let glossary = Glossary::new(&Default::default(), &source, &source[1..]);
    /// assert_eq!(glossary.meaning("DG"), Some("Discontinuous Galerkin"));
    /// ```
    pub fn new(own: &BTreeMap<String, String>, source: &[String], shown: &[String]) -> Self {
        let spelled = source.iter().flat_map(|text| spelled_out(text));
        let builtin = serde_json::from_str::<BTreeMap<String, String>>(BUILTIN_TERMS).unwrap_or_default();
        let owned = own.iter().map(|(term, meaning)| (term.clone(), meaning.clone()));
        let sources = owned.chain(spelled).chain(sponsors(shown)).chain(builtin).chain(acronyms());
        let terms = sources.fold(BTreeMap::new(), |mut terms, (term, meaning)| {
            terms.entry(term).or_insert(meaning);
            terms
        });
        let used = |term: &String| shown.iter().any(|text| places(text, term).next().is_some());
        Self(terms.into_iter().filter(|(term, _)| used(term)).collect())
    }
    /// Divide text at the first use of each term that is not in `seen`, and add those to it.
    pub(super) fn passages<'a>(&'a self, text: &'a str, seen: &mut BTreeSet<String>) -> Vec<Passage<'a>> {
        let unseen = self.0.iter().filter(|(term, _)| !seen.contains(*term));
        let mut found: Vec<(usize, &str, &str)> = unseen
            .filter_map(|(term, meaning)| places(text, term).next().map(|start| (start, term.as_str(), meaning.as_str())))
            .collect();
        // Of terms that start together or overlap, the longer or earlier one counts.
        found.sort_by_key(|(start, term, _)| (*start, usize::MAX.saturating_sub(term.len())));
        let (mut passages, end) = found.into_iter().fold((Vec::new(), 0), |(mut passages, end), (start, term, meaning)| {
            let before = text.get(end..start);
            match (before, text.get(start..start.saturating_add(term.len()))) {
                | (Some(before), Some(named)) => {
                    passages.push(Passage { meaning: None, text: before });
                    passages.push(Passage {
                        meaning: Some(meaning),
                        text: named,
                    });
                    seen.insert(term.to_string());
                    (passages, start.saturating_add(term.len()))
                }
                | _ => (passages, end),
            }
        });
        passages.push(Passage {
            meaning: None,
            text: text.get(end..).unwrap_or_default(),
        });
        passages.into_iter().filter(|passage| !passage.text.is_empty()).collect()
    }
}
/// ACORN's list of acronyms, without the names in it that stand for nothing.
fn acronyms() -> impl Iterator<Item = (String, String)> {
    let rows = Constant::csv("acronyms").into_iter();
    rows.filter_map(|row| row.split_last().map(|(term, meaning)| (term.trim().to_string(), meaning.join(", "))))
        .filter(|(_, meaning)| !meaning.is_empty())
}
/// Whether a word reads as an abbreviation: short, with at least two capital letters.
fn is_abbreviation(word: &str) -> bool {
    let letters = |letter: char| letter.is_alphanumeric() || letter == '-';
    let capitals = word.chars().filter(|letter| letter.is_uppercase()).count();
    capitals > 1 && word.chars().count() <= MAX_ABBREVIATION && word.chars().all(letters) && word.starts_with(char::is_alphanumeric)
}
/// The words before an abbreviation that it stands for: its letters occur in them in order, the first one at the start.
fn long_form<'a>(before: &'a str, abbreviation: &str) -> Option<&'a str> {
    let letters: Vec<char> = abbreviation
        .chars()
        .filter(|letter| letter.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    let most = letters.len().saturating_add(5).min(letters.len().saturating_mul(2));
    let start = before.split_inclusive(char::is_whitespace).rev().take(most).map(str::len).sum::<usize>();
    let words = before.get(before.len().saturating_sub(start)..).unwrap_or_default();
    let indexed: Vec<(usize, char)> = words.char_indices().collect();
    let starts = |place: usize| place == 0 || indexed.get(place.saturating_sub(1)).is_some_and(|(_, letter)| !letter.is_alphanumeric());
    let same = |place: usize, letter: char| indexed.get(place).is_some_and(|(_, found)| found.to_lowercase().eq([letter]));
    let first = letters.first().copied();
    let place = letters.iter().enumerate().rev().try_fold(indexed.len(), |end, (index, letter)| {
        (0..end).rev().find(|place| same(*place, *letter) && (index > 0 || starts(*place)))
    });
    let from = place
        .filter(|_| first.is_some())
        .and_then(|place| indexed.get(place))
        .map(|(index, _)| *index);
    let form = from.and_then(|from| words.get(from..)).map(str::trim);
    form.filter(|form| form.chars().count() > abbreviation.chars().count() && !form.contains(abbreviation))
}
/// Where a term stands in a text as a word of its own, apart from where the text spells it out.
fn places<'a>(text: &'a str, term: &'a str) -> impl Iterator<Item = usize> + 'a {
    let joins = |letter: char| letter.is_alphanumeric() || matches!(letter, '-' | '_' | '/' | '.' | '@');
    text.match_indices(term).map(|(start, _)| start).filter(move |start| {
        let (before, rest) = text.split_at_checked(*start).unwrap_or_default();
        let after = rest.strip_prefix(term).unwrap_or_default();
        let ends = after.starts_with(char::is_alphanumeric) || after.starts_with(['-', '_', '@']);
        let bracketed = before.ends_with('(') && after.starts_with(')');
        !before.ends_with(joins) && !ends && !bracketed
    })
}
/// Abbreviations a text spells out where it first uses them, as in `high-performance computing (HPC)`.
fn spelled_out(text: &str) -> Vec<(String, String)> {
    let opened = text.match_indices('(').filter_map(|(start, bracket)| {
        let (before, rest) = text.split_at_checked(start).unwrap_or_default();
        let named = rest.strip_prefix(bracket).and_then(|rest| rest.split_once(')')).map(|(named, _)| named);
        // The meaning is in the same sentence.
        let sentence = before.rsplit(['.', ';', ':', '(', ')', '\n']).next().unwrap_or_default().trim_end();
        let named = named.filter(|named| is_abbreviation(named));
        named.and_then(|named| long_form(sentence, named).map(|meaning| (named.to_string(), meaning.to_string())))
    });
    opened.collect()
}
/// Names of the sponsors whose abbreviations are on the slides.
fn sponsors(shown: &[String]) -> Vec<(String, String)> {
    let words = shown
        .iter()
        .flat_map(|text| text.split(|letter: char| !letter.is_alphanumeric() && letter != '-'));
    let named: BTreeSet<&str> = words.filter(|word| is_abbreviation(word)).collect();
    let resolver = (!named.is_empty())
        .then(|| VocabularyResolver::embedded(VocabularyKind::Sponsors).ok())
        .flatten();
    let report = resolver.and_then(|resolver| resolver.resolve(named, VocabularyOptions::default()).ok());
    let resolved = report.map(|report| report.resolutions).unwrap_or_default();
    let known = resolved
        .into_iter()
        .filter(|resolution| resolution.outcome == VocabularyOutcome::ExactAlias);
    known
        .filter_map(|resolution| resolution.canonical.map(|meaning| (resolution.input, meaning)))
        .collect()
}

#[cfg(test)]
mod tests;
