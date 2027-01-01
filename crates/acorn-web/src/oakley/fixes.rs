//! Oakley's fixes in the editors: what is marked there, and what the person accepts or declines there.
use super::exchange::Entry;
use super::OakleyState;
use crate::assistant::capability::{edit, Workbench};
use crate::assistant::display::{apply_edits, ProposalView};
use crate::assistant::fixes::FileFixes;
use crate::assistant::reviewed_file;
use crate::script;
use crate::ui::ToolSessions;
use acorn_web::session::SuppliedFile;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// A fix that became an unsaved change. Undo and redo in the editor bring back one of its texts.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct AcceptedFix {
    /// Text of the file with the fix.
    pub(super) after: String,
    /// Text of the file that the fix was made to.
    pub(super) before: String,
    /// Key of the proposal, see [`ProposalView::key`].
    pub(super) fix: String,
    /// Workspace path of the file.
    pub(super) path: String,
    /// Saved text of the file at that time. The fix is gone when the file has only this again.
    pub(super) saved: String,
}
/// What a person decided about a fix that Oakley proposed.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FixDecision {
    pub(super) accepted: bool,
    /// Key of the proposal, see [`ProposalView::key`].
    pub(super) fix: String,
}
impl AcceptedFix {
    /// How many of `fixes`, which were made to one file in this order, its `text` has. Nothing for a text that is not known.
    fn applied(fixes: &[&Self], text: &str) -> Option<usize> {
        let made = fixes.iter().enumerate().rev().find_map(|(index, entry)| {
            let with = (entry.after == text).then(|| index.saturating_add(1));
            with.or_else(|| (entry.before == text).then_some(index))
        });
        made.or_else(|| fixes.iter().position(|entry| entry.saved == text))
    }
    /// Add this after `all`, without the fixes to the same file that were undone before.
    pub(super) fn keep(self, all: &mut Vec<Self>) {
        let made = all.iter().filter(|entry| entry.path == self.path).collect::<Vec<_>>();
        let count = Self::applied(&made, &self.before).unwrap_or(made.len());
        let undone = made.into_iter().skip(count).map(|entry| entry.fix.clone()).collect::<BTreeSet<_>>();
        all.retain(|entry| entry.fix != self.fix && !undone.contains(&entry.fix));
        all.push(self);
    }
    /// The decisions after undo and redo: a fix that its file no longer has waits for a decision again.
    /// `text` finds what the file at a path holds now, with its unsaved changes.
    pub(super) fn settled(all: &[Self], decided: &[(String, bool)], text: impl Fn(&str) -> Option<String>) -> Vec<(String, bool)> {
        let paths = all.iter().map(|entry| entry.path.as_str()).collect::<BTreeSet<_>>();
        let states = paths.into_iter().flat_map(|path| {
            let made = all.iter().filter(|entry| entry.path == path).collect::<Vec<_>>();
            let count = text(path).and_then(|text| Self::applied(&made, &text));
            let state = |count: usize| {
                made.iter()
                    .enumerate()
                    .map(|(index, entry)| (entry.fix.as_str(), index < count))
                    .collect::<Vec<_>>()
            };
            count.map(state).unwrap_or_default()
        });
        let (made, undone): (Vec<_>, Vec<_>) = states.partition(|(_, is_made)| *is_made);
        let has = |fixes: &[(&str, bool)], key: &str| fixes.iter().any(|(fix, _)| *fix == key);
        let kept = decided.iter().filter(|(key, accepted)| !*accepted || !has(&undone, key));
        let current = kept.map(|(key, accepted)| (key.clone(), *accepted || has(&made, key)));
        let missing = made.iter().filter(|(fix, _)| !decided.iter().any(|(key, _)| key == fix));
        current.chain(missing.map(|(fix, _)| ((*fix).to_owned(), true))).collect()
    }
}
impl OakleyState {
    /// Do what the person decided. An accepted fix becomes an unsaved change, as when Oakley edits the file itself.
    pub(super) fn decide(self, bench: &Workbench, decision: FixDecision) -> Result<(), String> {
        let Self {
            accepted: mut made,
            mut decisions,
            turns,
            ..
        } = self;
        let FixDecision { accepted, fix } = decision;
        let entries = turns.peek();
        let found = open_proposals(&entries)
            .find(|(key, _)| *key == fix)
            .map(|(_, proposal)| proposal.clone());
        drop(entries);
        let files = bench.workspace.peek().clone();
        let file = found
            .as_ref()
            .and_then(|proposal| reviewed_file(&files, &proposal.label, &proposal.fingerprint));
        let gone = || "The file changed since, so this fix no longer applies.".to_owned();
        // The reason that `editable` gives is for the model.
        let outdated =
            |_| "The unsaved changes to this file were made from an earlier version of it. Discard them before you accept this fix.".to_owned();
        let apply = |file: &SuppliedFile, proposal: &ProposalView| {
            let texts = bench.editable(file).map_err(outdated).and_then(|before| {
                let edited = apply_edits(&before, &proposal.edits).ok_or_else(gone);
                edited.map(|after| (before, after))
            });
            texts.and_then(|(before, after)| {
                let entry = AcceptedFix {
                    after: after.clone(),
                    before,
                    fix: fix.clone(),
                    path: file.path.clone(),
                    saved: file.content.to_string(),
                };
                edit::draft(bench, file, after).map(|_| Some(entry))
            })
        };
        let result = match (file, &found) {
            | (Some(file), Some(proposal)) if accepted => apply(file, proposal),
            | (Some(_), _) => Ok(None),
            | (None, _) => Err(gone()),
        };
        result.map(|entry| {
            if let Some(entry) = entry {
                made.with_mut(|all| entry.keep(all));
            }
            decisions.with_mut(|all| {
                all.retain(|(key, _)| *key != fix);
                all.push((fix.clone(), accepted));
            });
        })
    }
}
/// Proposals that were made for the text that was sent, each after its key.
fn open_proposals(entries: &[Entry]) -> impl Iterator<Item = (String, &ProposalView)> {
    let replies = entries.iter().enumerate().filter_map(|(turn, entry)| match entry {
        | Entry::Oakley { view, .. } => Some((turn, view)),
        | _ => None,
    });
    replies.flat_map(|(turn, view)| {
        let current = view.proposals.iter().filter(|proposal| proposal.current);
        current.map(move |proposal| (proposal.key(turn), proposal))
    })
}
/// Mark the fixes that wait for a decision and those that Oakley made as unsaved changes, and take decisions from the editors.
///
/// An editor in a window of its own gets its marks from here, whatever page this window shows, and sends its decisions back.
pub(crate) fn use_fixes() {
    let bench = Workbench::use_current();
    let (sessions, workspace) = (bench.sessions, bench.workspace);
    let oakley = use_context::<OakleyState>();
    let OakleyState {
        accepted,
        mut decisions,
        mut draft,
        turns,
        ..
    } = oakley;
    // Unsaved text of the file that the chat's draft is for: its path and the text.
    let mut unsaved_text = use_signal(|| None::<(String, String)>);
    let found = use_memo(move || {
        let (decided, drafts, files) = (decisions.read(), sessions.drafts(), workspace.read());
        let reviewed = draft.read().as_ref().map(|draft| draft.accepted.clone()).unwrap_or_default();
        let entries = turns.read();
        let proposed = open_proposals(&entries).flat_map(|(key, proposal)| {
            let decision = decided.iter().find(|(name, _)| *name == key).map(|(_, accepted)| *accepted);
            // A fix accepted into the chat's draft is open again once that draft is gone. One made here waits again when it is undone.
            let is_made = decision == Some(true) && accepted.read().iter().any(|entry| entry.fix == key);
            let is_open = decision != Some(false) && !is_made && !reviewed.contains(&key);
            let file = reviewed_file(&files, &proposal.label, &proposal.fingerprint);
            let in_file = file
                .filter(|_| is_open)
                .and_then(|file| FileFixes::proposed(&file.path, &file.content, &key, proposal));
            let unsaved = file.and_then(|file| drafts.get(&file.path).map(|(_, text)| (file, text)));
            let in_draft = unsaved
                .filter(|_| is_open)
                .and_then(|(file, text)| FileFixes::proposed(&file.path, text, &key, proposal));
            in_file.into_iter().chain(in_draft)
        });
        proposed.chain(edit::unsaved_fixes(&drafts)).collect::<Vec<_>>()
    });
    use_effect(move || {
        let fixes = found();
        script::share_editor_fixes(&fixes);
        sessions.show_fixes(fixes);
    });
    use_effect(move || {
        let (drafts, files) = (sessions.drafts(), workspace.read());
        let text = |path: &str| {
            let unsaved = drafts.get(path).map(|(_, text)| text.clone());
            unsaved.or_else(|| files.files.iter().find(|file| file.path == path).map(|file| file.content.to_string()))
        };
        let decided = decisions();
        let settled = AcceptedFix::settled(&accepted.read(), &decided, text);
        if settled != decided {
            decisions.set(settled);
        }
    });
    // Saving the file's other changes leaves the chat's draft behind, so it is made again from what was saved.
    use_effect(move || {
        let (drafts, files) = (sessions.drafts(), workspace.read());
        if let Some(kept) = draft() {
            match kept.original_in(&files) {
                | Some(file) => {
                    let current = drafts.get(&file.path).map(|(_, text)| (file.path.clone(), text.clone()));
                    if current.is_some() && *unsaved_text.peek() != current {
                        unsaved_text.set(current);
                    }
                }
                | None => {
                    let known = unsaved_text.peek().clone();
                    let saved = known.and_then(|(path, text)| files.files.iter().find(|file| file.path == path && *file.content == *text));
                    if let Some(next) = saved.and_then(|file| kept.rebased(file)) {
                        draft.set(Some(next));
                    }
                }
            }
        }
    });
    use_future(move || {
        let bench = bench.clone();
        async move {
            let mut channel = script::editor_fix_channel();
            while let Ok(decision) = channel.recv::<FixDecision>().await {
                if let Err(why) = oakley.decide(&bench, decision) {
                    script::notify_dashboard(&why, "warning");
                }
            }
        }
    });
}
/// Show the fixes that the window that opened this editor sends. It has the conversation with Oakley.
pub(crate) fn use_opener_fixes() {
    let sessions = use_context::<ToolSessions>();
    use_future(move || async move {
        let mut channel = script::editor_fixes_channel();
        while let Ok(fixes) = channel.recv::<Vec<FileFixes>>().await {
            sessions.show_fixes(fixes);
        }
    });
}
