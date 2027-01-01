//! Edit loaded files. As in the Review editor, a change is an unsaved draft until someone saves or discards it.
use super::{Capability, CapabilityName, Card, Listing, Outcome, Workbench};
use crate::assistant::context::validate_activity;
use crate::assistant::display::{apply_edits, EditView};
use crate::assistant::fixes::FileFixes;
use acorn_core::util::MimeType;
use acorn_web::session::SuppliedFile;
use acorn_web::util::constants::assistant::WRITTEN_LIMIT;
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) const CAPABILITIES: &[Listing] = &[
    Listing::of::<DiscardChanges>(),
    Listing::of::<EditFile>(),
    Listing::of::<ListChanges>(),
    Listing::of::<SaveFile>(),
    Listing::of::<WriteFile>(),
];
/// What Oakley wrote as the unsaved text of each file, the latest last, so that undoing one change leaves the earlier ones known.
/// Any other unsaved text is the person's.
static WRITTEN: GlobalSignal<BTreeMap<String, Vec<Written>>> = Signal::global(BTreeMap::new);
/// Discard the unsaved changes of a file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DiscardChanges {
    /// Workspace path of the file.
    path: String,
}
/// Replace parts of a file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct EditFile {
    /// Replacements, made in this order.
    edits: Vec<Replacement>,
    /// Workspace path of the file.
    path: String,
}
/// List files with unsaved changes.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListChanges {}
/// One replacement.
#[derive(Deserialize, JsonSchema)]
#[schemars(inline)]
#[serde(deny_unknown_fields)]
struct Replacement {
    /// Text to replace, copied exactly. It must occur once in the current text, which includes unsaved changes.
    expected: String,
    /// Text to put in its place.
    replacement: String,
}
/// Save the unsaved changes of a file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SaveFile {
    /// Workspace path of the file.
    path: String,
}
/// Replace all the text of a file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WriteFile {
    /// All of the new text.
    content: String,
    /// Workspace path of the file.
    path: String,
}
/// Unsaved text that Oakley wrote.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Written {
    /// Unsaved text of the person that it was made from.
    pub(super) base: Option<String>,
    pub(super) text: String,
}
impl Capability for DiscardChanges {
    const DESCRIPTION: &'static str = "Discard the unsaved changes of a file. The person is asked first because the changes may be theirs.";
    const NAME: CapabilityName = CapabilityName::DiscardChanges;
    fn question(&self, bench: &Workbench) -> Option<String> {
        let draft = bench.sessions.draft(&self.path);
        draft.map(|_| format!("Discard the unsaved changes to {}?", self.path))
    }
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        if bench.sessions.discard_draft(&self.path) {
            Ok(Outcome::from(format!("Discarded the unsaved changes to {}.", self.path)))
        } else {
            Err(format!("{} has no unsaved changes.", self.path))
        }
    }
    fn summary(&self) -> String {
        format!("Discard changes to {}", self.path)
    }
}
impl Capability for EditFile {
    const DESCRIPTION: &'static str =
        "Change parts of a loaded file. The new text stays unsaved in the Review editor until you use save_file or the person saves it.";
    const NAME: CapabilityName = CapabilityName::EditFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let edits: Vec<EditView> = self.edits.into_iter().map(EditView::from).collect();
        bench.file(&self.path).and_then(|file| {
            bench.editable(&file).and_then(|current| {
                let changed = edited(&current, &edits).filter(|_| !edits.is_empty());
                changed
                    .ok_or_else(|| {
                        "Nothing changed because each `expected` text must occur exactly once in the file. Read the file again and correct the edits."
                            .to_owned()
                    })
                    .and_then(|text| draft(&bench, &file, text))
            })
        })
    }
    fn summary(&self) -> String {
        format!("Edit {}", self.path)
    }
}
impl EditView {
    /// The edit as it reads in a file with Windows line endings.
    fn with_windows_lines(&self) -> Self {
        Self {
            expected: with_windows_lines(&self.expected),
            replacement: with_windows_lines(&self.replacement),
        }
    }
}
impl From<Replacement> for EditView {
    fn from(edit: Replacement) -> Self {
        Self {
            expected: edit.expected,
            replacement: edit.replacement,
        }
    }
}
impl Capability for ListChanges {
    const DESCRIPTION: &'static str = "List the files with unsaved changes, whether you or the person made them.";
    const NAME: CapabilityName = CapabilityName::ListChanges;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let drafts = bench.sessions.drafts();
        Ok(Outcome::from(json!({"unsaved": drafts.keys().collect::<Vec<_>>()})))
    }
    fn summary(&self) -> String {
        "List unsaved changes".into()
    }
}
impl Capability for SaveFile {
    const DESCRIPTION: &'static str = "Save the unsaved changes of a file to the workspace. Use it only when the person asks you to save.";
    const NAME: CapabilityName = CapabilityName::SaveFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.sessions.save_draft(&self.path, bench.workspace, bench.session).map(|()| {
            Outcome::from(format!(
                "Saved {}. Its last validation is out of date, so use validate_file to check it again.",
                self.path
            ))
        })
    }
    fn summary(&self) -> String {
        format!("Save {}", self.path)
    }
}
impl Workbench {
    /// Whether the file at `path` has unsaved text with changes that are not Oakley's own.
    fn has_unsaved_work(&self, path: &str) -> bool {
        self.own_text(path).is_some()
    }
    /// Unsaved text of the person for the file at `path`, as it was before Oakley changed it.
    fn own_text(&self, path: &str) -> Option<String> {
        let unsaved = self.sessions.draft(path);
        let all = WRITTEN.peek();
        let written = unsaved.as_ref().and_then(|text| Written::find(all.get(path), text));
        own_text(unsaved.clone(), written)
    }
}
impl Capability for WriteFile {
    const DESCRIPTION: &'static str = "Replace all the text of a loaded file. Use edit_file for small changes. The new text stays unsaved until you use save_file or the person saves it.";
    const NAME: CapabilityName = CapabilityName::WriteFile;
    fn question(&self, bench: &Workbench) -> Option<String> {
        let is_at_risk = bench.has_unsaved_work(&self.path);
        is_at_risk.then(|| format!("Replace all of {}, including your unsaved changes?", self.path))
    }
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).and_then(|file| {
            let text = rewritten(&file.content, self.content);
            bench.sessions.discard_draft(&file.path);
            draft(&bench, &file, text)
        })
    }
    fn summary(&self) -> String {
        format!("Rewrite {}", self.path)
    }
}
impl Written {
    /// The latest entry with exactly this `text`.
    pub(super) fn find<'a>(all: Option<&'a Vec<Self>>, text: &str) -> Option<&'a Self> {
        all.and_then(|all| all.iter().rev().find(|entry| entry.text == text))
    }
    /// Add this after `all`, which holds each text once and only the latest ones.
    pub(super) fn keep(self, all: &mut Vec<Self>) {
        all.retain(|entry| entry.text != self.text);
        all.push(self);
        let excess = all.len().saturating_sub(WRITTEN_LIMIT);
        all.drain(..excess);
    }
}
/// Keep `text` as the unsaved text of `file`, and check it when it is a research activity.
pub(crate) fn draft(bench: &Workbench, file: &SuppliedFile, text: String) -> Result<Outcome, String> {
    let kind = MimeType::from(file.path.as_str());
    let checked = kind.is_json().then(|| validate_activity(&text)).flatten();
    let result = checked.map(|value| json!({"valid": value.get("valid"), "diagnostics": value.get("diagnostics")}));
    let check = result.unwrap_or(Value::Null);
    let base = bench.own_text(&file.path);
    match (kind.is_media(), *text == *file.content) {
        | (true, _) => Err(format!("{} is an image or a PDF, which cannot be edited as text.", file.path)),
        | (false, true) => {
            bench.sessions.discard_draft(&file.path);
            Ok(Outcome::from(format!(
                "{} has its saved text again, so there is nothing to save.",
                file.path
            )))
        }
        | (false, false) => {
            bench.sessions.write_draft(file, &text);
            let written = Written {
                base: base.clone(),
                text: text.clone(),
            };
            WRITTEN.with_mut(|all| written.keep(all.entry(file.path.clone()).or_default()));
            Ok(Outcome {
                output: json!({"draft": file.path, "saved": false, "check_as_research_activity": check}).to_string(),
                card: Some(Card::Change {
                    after: text,
                    base,
                    before: file.content.to_string(),
                    path: file.path.clone(),
                }),
            })
        }
    }
}
/// `text` after `edits`. The model reads lines without their endings, so an edit of several lines is made with the ending that the file has.
pub(super) fn edited(text: &str, edits: &[EditView]) -> Option<String> {
    let is_windows = has_windows_lines(text);
    edits.iter().try_fold(text.to_owned(), |current, edit| {
        let given = [edit.clone(), edit.with_windows_lines()];
        let applied = given.map(|edit| apply_edits(&current, &[edit]));
        let [plain, windows] = applied;
        if is_windows {
            windows
        } else {
            plain.or(windows)
        }
    })
}
/// Forget which unsaved text is Oakley's.
pub(crate) fn forget_written() {
    WRITTEN.write().clear();
}
/// Whether every line of `text` has a Windows ending.
fn has_windows_lines(text: &str) -> bool {
    let count = text.matches("\r\n").count();
    count > 0 && count == text.matches('\n').count()
}
/// The person's part of the `unsaved` text of a file: what Oakley's text was made from while that is what Oakley has `written`, or else all of it.
pub(super) fn own_text(unsaved: Option<String>, written: Option<&Written>) -> Option<String> {
    unsaved.and_then(|text| match written {
        | Some(written) if written.text == text => written.base.clone(),
        | _ => Some(text),
    })
}
/// The whole new `text` of a file that holds `content`, with the line endings of the file.
pub(crate) fn rewritten(content: &str, text: String) -> String {
    if has_windows_lines(content) {
        with_windows_lines(&text)
    } else {
        text
    }
}
/// What Oakley changed in the unsaved text of each file, for as long as that text is what Oakley wrote.
/// `drafts` holds unsaved text by path, each after the text it was made from.
pub(crate) fn unsaved_fixes(drafts: &BTreeMap<String, (String, String)>) -> Vec<FileFixes> {
    let all = WRITTEN.read();
    let own = drafts.iter().filter_map(|(path, (original, text))| {
        let written = Written::find(all.get(path), text);
        written.map(|written| FileFixes::changed(path, written.base.as_ref().unwrap_or(original), text))
    });
    own.collect()
}
/// `text` with Windows line endings.
fn with_windows_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\n', "\r\n")
}
