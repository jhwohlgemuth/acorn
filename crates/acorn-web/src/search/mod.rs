//! Shared literal and regular expression matching for browser search fields, and the field component that drives it.
use regex::{Regex, RegexBuilder};
use serde::{Deserialize, Serialize};

pub mod ui;

/// Search field toggles shared by every filter input: exact letter case, regular expression and whole word.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SearchOptions {
    /// Match uppercase and lowercase exactly.
    pub case_sensitive: bool,
    /// Treat the query as a regular expression.
    pub regex: bool,
    /// Match only text bounded by non-word characters.
    pub whole_word: bool,
}
/// A search pattern with explicit regex, case sensitivity and whole word options.
pub struct SearchPattern {
    query: String,
    folded: String,
    regex: Option<Regex>,
    case_sensitive: bool,
    whole_word: bool,
}
impl SearchPattern {
    /// Compile a search pattern, returning a readable error for invalid regular expressions.
    pub fn new(query: &str, regex: bool, case_sensitive: bool) -> Result<Self, String> {
        Self::with_options(
            query,
            SearchOptions {
                case_sensitive,
                regex,
                whole_word: false,
            },
        )
    }
    /// Compile a search pattern from field toggles; an empty whole word regex still matches everything.
    pub fn with_options(query: &str, options: SearchOptions) -> Result<Self, String> {
        let query = if options.regex { query.to_owned() } else { query.trim().to_owned() };
        let bounded = options.whole_word && !query.is_empty();
        let source = if bounded { format!(r"\b(?:{query})\b") } else { query.clone() };
        let compiled = if options.regex {
            RegexBuilder::new(&source)
                .case_insensitive(!options.case_sensitive)
                .build()
                .map(Some)
                .map_err(|error| error.to_string())
        } else {
            Ok(None)
        };
        compiled.map(|regex| Self {
            folded: query.to_lowercase(),
            query,
            regex,
            case_sensitive: options.case_sensitive,
            whole_word: options.whole_word,
        })
    }
    /// Literal containment, limited to whole words when that option is on.
    fn contains(&self, text: &str, term: &str) -> bool {
        match self.whole_word {
            | true => term.is_empty() || contains_word(text, term),
            | false => text.contains(term),
        }
    }
    /// Return whether the pattern matches a single text value.
    pub fn matches(&self, text: &str) -> bool {
        match &self.regex {
            | Some(regex) => regex.is_match(text),
            | None if self.case_sensitive => self.contains(text, &self.query),
            | None => self.contains(&text.to_lowercase(), &self.folded),
        }
    }
    /// Match every whitespace-separated literal term, or the full regular expression.
    pub fn matches_terms(&self, text: &str) -> bool {
        if self.regex.is_some() {
            self.matches(text)
        } else if self.case_sensitive {
            self.query.split_whitespace().all(|term| self.contains(text, term))
        } else {
            let folded_text = text.to_lowercase();
            self.folded.split_whitespace().all(|term| self.contains(&folded_text, term))
        }
    }
    pub(crate) fn relevance_terms(&self) -> Vec<String> {
        if self.regex.is_some() {
            Vec::new()
        } else {
            let query = if self.case_sensitive { &self.query } else { &self.folded };
            query.split_whitespace().map(str::to_owned).collect()
        }
    }
    pub(crate) fn case_sensitive(&self) -> bool {
        self.case_sensitive
    }
}
/// Whether `term` occurs in `text` with no word character directly before or after it.
fn contains_word(text: &str, term: &str) -> bool {
    text.match_indices(term).any(|(start, found)| {
        let before = text.get(..start).and_then(|head| head.chars().next_back());
        let after = text
            .get(start..)
            .and_then(|tail| tail.get(found.len()..))
            .and_then(|tail| tail.chars().next());
        !before.is_some_and(word_character) && !after.is_some_and(word_character)
    })
}
/// Letters, digits and underscore, matching the regular expression `\w` class.
fn word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
