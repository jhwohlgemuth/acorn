//! Browser review draft. Accept and Decline are app-owned actions; accepted edits change only an unsaved draft that the user
//! may download. ACORN Desktop can also save it, and only then takes it into the workspace.
use super::context::validate_activity;
use super::display::{apply_edits, ProposalView};
use super::{fingerprint, SharedSource, LABEL_LIMIT};
use crate::ui::saved_editor_workspace;
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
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
    /// Applies one proposal to the draft (or to a new draft of `source`); the proposal must be made against that source.
    pub(crate) fn accept(current: Option<&Self>, source: &SharedSource, key: &str, proposal: &ProposalView) -> Result<Self, String> {
        let base = current.filter(|draft| draft.original == source.fingerprint);
        let content = base.map_or(source.content.as_str(), |draft| draft.content.as_str());
        let is_current = proposal.current && proposal.fingerprint == source.fingerprint;
        let fresh = is_current && base.is_none_or(|draft| !draft.accepted.iter().any(|accepted| accepted == key));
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
            validation: MimeType::from(&source.label).is_json().then(|| validate_activity(&content)).flatten(),
            content,
            label: source.label.clone(),
            original: source.fingerprint.clone(),
        };
        applied
            .map(draft)
            .ok_or_else(|| "This proposal no longer applies to the shared file or the draft, so nothing changed.".into())
    }
    /// The draft without the messages its changes came from, for a new conversation that numbers its messages from one again.
    pub(crate) fn detached(self) -> Self {
        Self {
            accepted: self.accepted.iter().map(|_| String::new()).collect(),
            ..self
        }
    }
    /// File name offered when the draft is saved or downloaded.
    pub(crate) fn file_name(&self) -> String {
        self.label
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("draft.txt")
            .to_owned()
    }
    /// The workspace with the draft in place of the original file, or nothing when that file changed or was removed.
    pub(crate) fn replaced_in(&self, workspace: &Workspace) -> Option<(Workspace, SuppliedFile)> {
        let is_shortened = self.label.chars().count() == LABEL_LIMIT;
        let is_reviewed = |file: &&SuppliedFile| fingerprint(&file.content) == self.original;
        let is_named = |file: &&SuppliedFile| is_shortened && file.path.ends_with(&self.label);
        let exact = workspace.files.iter().find(|file| file.path == self.label);
        let original = exact
            .or_else(|| workspace.files.iter().filter(is_named).find(is_reviewed))
            .filter(is_reviewed);
        saved_editor_workspace(workspace, original, &self.content, usize::MAX)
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
mod tests;
