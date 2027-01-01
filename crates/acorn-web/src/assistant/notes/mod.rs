//! Agent notes: what Oakley saved in browser local storage for later chats. The person sees and deletes them in Settings.
use crate::source_naming::today;
use crate::view_memory;
use acorn_schema::browser_storage::Note;
use acorn_schema::util::constants::workspace::keys::NOTES_OAKLEY;
use acorn_schema::util::constants::workspace::storage::{NOTES_LIMIT, NOTE_COUNT, NOTE_LIMIT};
use acorn_schema::validation::Validate;
use dioxus::prelude::*;

/// Saved notes, oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Notes(Vec<Note>);
/// The notes that the chat, its actions and Settings share.
#[derive(Clone, Copy)]
pub(crate) struct OakleyNotes(pub(crate) Signal<Notes>);
impl Notes {
    /// These notes and one that says `text`, with its number, or why it was not added.
    pub(crate) fn added(&self, text: &str, saved: String) -> Result<(Self, u32), String> {
        let id = self.0.iter().map(|note| note.id).max().unwrap_or_default().saturating_add(1);
        let note = Note {
            id,
            saved,
            text: text.trim().to_owned(),
        };
        let is_known = self.0.iter().any(|known| known.text == note.text);
        match (note.validate().is_ok(), is_known, self.0.len() < NOTE_COUNT) {
            | (true, false, true) => Ok((Self(self.0.iter().cloned().chain([note]).collect()), id)),
            | (true, true, _) => Err("A note already says this.".into()),
            | (true, false, false) => Err(format!("There are already {NOTE_COUNT} notes. Delete one that is out of date first.")),
            | (false, _, _) => Err(format!("A note needs between 1 and {NOTE_LIMIT} characters.")),
        }
    }
    /// The notes, oldest first.
    pub(crate) fn iter(&self) -> core::slice::Iter<'_, Note> {
        self.0.iter()
    }
    /// Notes saved in browser storage; missing or unreadable storage is no notes.
    pub(crate) fn load() -> Self {
        view_memory::remembered_raw(NOTES_OAKLEY, NOTES_LIMIT)
            .map(|raw| Self::parse(&raw))
            .unwrap_or_default()
    }
    /// Notes read from saved JSON, leaving out any that are blank or too long.
    pub(crate) fn parse(raw: &str) -> Self {
        let saved = serde_json::from_str::<Vec<Note>>(raw).unwrap_or_default();
        Self(saved.into_iter().filter(|note| note.validate().is_ok()).take(NOTE_COUNT).collect())
    }
    /// Write these notes to browser storage; false when storage did not keep them.
    pub(crate) fn save(&self) -> bool {
        let text = self.to_json();
        view_memory::remember_raw(NOTES_OAKLEY, &text);
        view_memory::remembered_raw(NOTES_OAKLEY, NOTES_LIMIT).as_deref() == Some(text.as_str())
    }
    /// JSON array saved in browser storage.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_else(|_| "[]".to_owned())
    }
    /// These notes without the one numbered `id`.
    pub(crate) fn without(&self, id: u32) -> Self {
        Self(self.0.iter().filter(|note| note.id != id).cloned().collect())
    }
}
impl OakleyNotes {
    /// Save a note dated today and return its number.
    pub(crate) fn add(self, text: &str) -> Result<u32, String> {
        let added = self.0.peek().added(text, today());
        added.and_then(|(next, id)| self.keep(next).map(|()| id))
    }
    /// Show and save `next`, unless storage refuses it.
    pub(crate) fn keep(mut self, next: Notes) -> Result<(), String> {
        if next.save() {
            self.0.set(next);
            Ok(())
        } else {
            Err("The browser did not save the notes. Its storage may be full or turned off.".into())
        }
    }
}

#[cfg(test)]
mod tests;
