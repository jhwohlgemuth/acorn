//! Fix proposals, checked against the exact source text that was sent. Nothing here applies a change to a file.
use crate::contract::{is_text, Answer, Card, ChatRequest, Edit, Proposal};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::Value;

/// Longest text on either side of an edit, in characters.
const MAX_EDIT_TEXT: usize = 4096;
/// Most edits in one proposal.
const MAX_EDITS: usize = 8;
/// Most model proposals considered in one reply.
const MAX_PROPOSALS: usize = 4;
/// Longest proposal summary, in characters.
const MAX_SUMMARY: usize = 512;
impl Answer {
    /// Drop the proposals that do not apply to the sent source.
    #[must_use]
    pub fn with_applicable_proposals(self, request: &ChatRequest) -> Self {
        let cards = self
            .cards
            .into_iter()
            .filter(|card| match card {
                | Card::Finding(_) => true,
                | Card::Proposal(proposal) => proposal.fits(request),
            })
            .collect();
        Self { cards, ..self }
    }
}
impl Edit {
    fn from_model(value: &Value) -> Option<Self> {
        text(value, "expected", 1, MAX_EDIT_TEXT)
            .zip(text(value, "replacement", 0, MAX_EDIT_TEXT))
            .map(|(expected, replacement)| Self { expected, replacement })
    }
}
impl Proposal {
    /// Apply the edits in order, or return `None` when an `expected` text does not occur exactly once at that point.
    #[must_use]
    pub fn apply(&self, content: &str) -> Option<String> {
        self.edits.iter().try_fold(content.to_string(), |text, edit| {
            let once = text.matches(edit.expected.as_str()).count() == 1;
            once.then(|| text.replacen(&edit.expected, &edit.replacement, 1))
        })
    }
    /// Whether the proposal was made against the sent source, applies cleanly to it and changes it.
    #[must_use]
    pub fn fits(&self, request: &ChatRequest) -> bool {
        request.source.as_ref().is_some_and(|source| {
            let matches_source = source.format.document_format().is_some() && self.fingerprint == source.fingerprint;
            matches_source && self.apply(&source.content).is_some_and(|applied| applied != source.content)
        })
    }
    /// Read proposals from `{"proposals": [{"summary", "diagnostic"?, "edits": [{"expected", "replacement"}]}]}`.
    ///
    /// Any other field is ignored, so a model cannot name a path, command or tool. Only proposals that fit the request are kept.
    #[must_use]
    pub fn from_model(reply: &Value, request: &ChatRequest) -> Vec<Self> {
        let items = reply.get("proposals").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
        items
            .iter()
            .zip(1_usize..=MAX_PROPOSALS)
            .filter_map(|(item, position)| Self::from_item(item, position, request))
            .filter(|proposal| proposal.fits(request))
            .collect()
    }
    fn from_item(item: &Value, position: usize, request: &ChatRequest) -> Option<Self> {
        let sent = request.diagnostics().len();
        let edits = item
            .get("edits")
            .and_then(Value::as_array)
            .filter(|edits| (1..=MAX_EDITS).contains(&edits.len()))
            .and_then(|edits| edits.iter().map(Edit::from_model).collect::<Option<Vec<_>>>());
        let summary = text(item, "summary", 1, MAX_SUMMARY);
        edits.zip(summary).zip(request.source.as_ref()).map(|((edits, summary), source)| Self {
            diagnostic: index(item).filter(|diagnostic| *diagnostic < sent),
            edits,
            fingerprint: source.fingerprint.clone(),
            id: format!("proposal-{position}"),
            summary,
        })
    }
}
/// Read the `diagnostic` index of a model-supplied object.
pub(crate) fn index(value: &Value) -> Option<usize> {
    value
        .get("diagnostic")
        .and_then(Value::as_u64)
        .and_then(|index| usize::try_from(index).ok())
}
fn text(value: &Value, name: &str, min: usize, max: usize) -> Option<String> {
    value
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| is_text(text, min, max))
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests;
