//! Research replies: every quote is looked up in the document it names, and every item needs one.
//!
//! A model writes the quotes and the service returns the document's own words, so a quote that is returned is always in the document.
use crate::{
    contract::profile::{Answer, ChatRequest, Check, Citation, Item, ItemKind, Task},
    util::constants::{
        contract::{
            profile::{MAX_CITATIONS, MAX_ITEMS, MAX_ITEM_CITATIONS, MAX_ITEM_TEXT, MAX_QUOTE},
            REPLY_TEXT,
        },
        provider::MAX_MODEL_CITATIONS,
    },
};
use alloc::{string::String, vec, vec::Vec};
use serde::Deserialize;
use serde_json::Value;

/// A document in which every run of white space is one space.
struct Passages<'text> {
    /// Position in `source` of each byte of `text`.
    positions: Vec<usize>,
    source: &'text str,
    text: String,
}
/// The quotes that were found, and where each quote of the model ended up.
struct Quotes<'reply> {
    found: Vec<Citation>,
    /// Each citation the model gave, with its position in `found`.
    given: Vec<(&'reply Value, Option<usize>)>,
    /// How many of `given` come from the reply's own list, which items can name by position.
    listed: usize,
}
impl Answer {
    /// Read a model's reply to a research task. Quotes that are not in the documents and items without evidence are left out, and the
    /// answer says how many items were.
    pub(crate) fn from_research(reply: &Value, request: &ChatRequest) -> Option<Self> {
        let task = request.task.unwrap_or_default();
        let items = if task.has_items() { list(reply, "items") } else { &[] };
        let quotes = Quotes::find(list(reply, "citations"), items, request);
        let supported = task.has_items().then(|| {
            let read = items.iter().filter_map(|item| Item::from_model(item, task, &quotes));
            read.take(MAX_ITEMS).collect::<Vec<_>>()
        });
        let omitted = supported.as_ref().map(|kept| items.len().saturating_sub(kept.len()));
        text(reply).map(|text| Self::Research {
            citations: quotes.found,
            identifiers: vec![],
            items: supported,
            omitted,
            text: text.chars().take(REPLY_TEXT).collect(),
            tools: vec![],
        })
    }
}
impl Item {
    /// Read one item whose kind suits the task and whose evidence was found.
    fn from_model(item: &Value, task: Task, quotes: &Quotes<'_>) -> Option<Self> {
        let kind = item.get("kind").and_then(|given| ItemKind::deserialize(given).ok());
        let citations = list(item, "citations")
            .iter()
            .filter_map(|citation| quotes.position(citation))
            .fold(vec![], |kept: Vec<usize>, position| {
                if kept.contains(&position) || kept.len() == MAX_ITEM_CITATIONS {
                    kept
                } else {
                    kept.into_iter().chain([position]).collect()
                }
            });
        let words = text(item).filter(|found| found.chars().count() <= MAX_ITEM_TEXT);
        kind.filter(|kind| task.accepts(*kind))
            .zip(words)
            .map(|(kind, text)| {
                let own = citations.iter().filter_map(|index| quotes.found.get(*index));
                let words = own.map(|citation| citation.quote.as_str()).collect::<Vec<_>>();
                Self {
                    check: Check::find(kind, text, &words),
                    citations,
                    kind,
                    text: text.into(),
                }
            })
            .filter(|item| item.is_supported(&quotes.found))
    }
}
impl<'text> Passages<'text> {
    /// Return the document's own text for `quote`, whatever white space the model wrote.
    fn find(&self, quote: &str) -> Option<&'text str> {
        let wanted = quote.split_whitespace().collect::<Vec<_>>().join(" ");
        let start = self.text.find(&wanted).filter(|_| !wanted.is_empty());
        start.and_then(|start| {
            let first = self.positions.get(start).copied();
            let last = self.positions.get(start.saturating_add(wanted.len()).saturating_sub(1)).copied();
            first
                .zip(last)
                .and_then(|(first, last)| self.source.get(first..=last))
                .filter(|found| found.chars().count() <= MAX_QUOTE)
        })
    }
    fn new(source: &'text str) -> Self {
        let mut text = String::with_capacity(source.len());
        let mut positions = Vec::with_capacity(source.len());
        source.char_indices().for_each(|(position, letter)| {
            if !letter.is_whitespace() {
                text.push(letter);
                positions.extend((position..).take(letter.len_utf8()));
            } else if !text.ends_with(' ') {
                text.push(' ');
                positions.push(position);
            }
        });
        Self { positions, source, text }
    }
}
impl<'reply> Quotes<'reply> {
    /// Look up each citation of the reply and of its items in the document it names, keeping each passage once.
    fn find(citations: &'reply [Value], items: &'reply [Value], request: &ChatRequest) -> Self {
        let documents = request
            .documents()
            .iter()
            .map(|document| Passages::new(&document.text))
            .collect::<Vec<_>>();
        let resolve = |citation: &Value| {
            let document = citation.get("document").and_then(position);
            let quote = citation.get("quote").and_then(Value::as_str);
            document.zip(quote).and_then(|(document, quote)| {
                let found = documents.get(document).and_then(|passages| passages.find(quote));
                found.map(|quote| Citation {
                    document,
                    quote: quote.into(),
                })
            })
        };
        let own = items
            .iter()
            .flat_map(|item| list(item, "citations"))
            .filter(|citation| citation.is_object());
        let empty = Self {
            found: vec![],
            given: vec![],
            listed: citations.len().min(MAX_MODEL_CITATIONS),
        };
        citations.iter().chain(own).take(MAX_MODEL_CITATIONS).fold(empty, |mut quotes, written| {
            let citation = resolve(written);
            let known = citation
                .as_ref()
                .and_then(|citation| quotes.found.iter().position(|kept| kept == citation));
            let added = citation.filter(|_| known.is_none() && quotes.found.len() < MAX_CITATIONS);
            quotes
                .given
                .push((written, known.or_else(|| added.is_some().then_some(quotes.found.len()))));
            quotes.found.extend(added);
            quotes
        })
    }
    /// Return where the evidence of an item ended up. A model gives it as a quote, or as a position in the reply's own list.
    fn position(&self, evidence: &Value) -> Option<usize> {
        let named = position(evidence).filter(|position| *position < self.listed);
        let given = named.or_else(|| self.given.iter().position(|(written, _)| *written == evidence));
        given.and_then(|position| self.given.get(position)).and_then(|(_, found)| *found)
    }
}
/// Return a list field of a model's reply, or nothing when it has another form.
fn list<'reply>(reply: &'reply Value, name: &str) -> &'reply [Value] {
    reply.get(name).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}
fn position(value: &Value) -> Option<usize> {
    value.as_u64().and_then(|position| usize::try_from(position).ok())
}
/// Return a text field of a model's reply without the space around it, when it is not blank.
fn text(reply: &Value) -> Option<&str> {
    reply.get("text").and_then(Value::as_str).map(str::trim).filter(|text| !text.is_empty())
}

#[cfg(test)]
mod tests;
