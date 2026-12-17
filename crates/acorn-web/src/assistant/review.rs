//! Browser review draft. Accept and Decline are app-owned actions; accepted edits change only an unsaved draft that the user
//! may download. The selected file in the workspace is never modified.
use super::context::validate_activity;
use super::display::{apply_edits, ProposalView};
use super::{format_of, SharedSource};
use serde_json::Value;

/// An unsaved copy of the shared file with the accepted proposals applied.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
    /// Proposal keys accepted into this draft, in order.
    pub accepted: Vec<String>,
    /// Draft text.
    pub content: String,
    /// Workspace path of the original file.
    pub label: String,
    /// Fingerprint of the original file the proposals were made against.
    pub original: String,
    /// ACORN validation of the draft text, when the format supports it.
    pub validation: Option<Value>,
}
impl Draft {
    /// Applies one proposal to the draft (or to a new draft of `source`); the original fingerprint must still match.
    pub(crate) fn accept(current: Option<&Self>, source: &SharedSource, key: &str, proposal: &ProposalView) -> Result<Self, String> {
        let base = current.filter(|draft| draft.original == source.fingerprint);
        let content = base.map_or(source.content.as_str(), |draft| draft.content.as_str());
        let fresh = proposal.current && base.is_none_or(|draft| !draft.accepted.iter().any(|accepted| accepted == key));
        let applied = fresh
            .then(|| apply_edits(content, &proposal.edits))
            .flatten()
            .filter(|applied| applied != content);
        let accepted = base
            .map(|draft| draft.accepted.clone())
            .unwrap_or_default()
            .into_iter()
            .chain([key.to_owned()])
            .collect::<Vec<_>>();
        let draft = |content: String| Self {
            accepted,
            validation: (format_of(&source.label) == "json").then(|| validate_activity(&content)).flatten(),
            content,
            label: source.label.clone(),
            original: source.fingerprint.clone(),
        };
        applied
            .map(draft)
            .ok_or_else(|| "This proposal no longer applies to the shared file or the draft, so nothing changed.".into())
    }
    /// File name offered for download.
    pub(crate) fn file_name(&self) -> String {
        self.label
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("draft.txt")
            .to_owned()
    }
    /// Whether the draft no longer matches the selected file.
    pub(crate) fn is_stale(&self, fingerprint: Option<&str>) -> bool {
        fingerprint != Some(self.original.as_str())
    }
    /// Short revalidation summary.
    pub(crate) fn status(&self) -> String {
        let count = self
            .validation
            .as_ref()
            .and_then(|value| value.get("diagnostics"))
            .and_then(Value::as_array)
            .map_or(0, Vec::len);
        match self.validation.as_ref().and_then(|value| value.get("valid")).and_then(Value::as_bool) {
            | Some(true) => format!("Draft validates · {count} findings"),
            | Some(false) => format!("Draft does not validate · {count} findings"),
            | None => "Draft not revalidated in this format".into(),
        }
    }
}

#[cfg(test)]
#[path = "../tests/review.rs"]
mod tests;
