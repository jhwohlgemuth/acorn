//! Keeps this window's workspace in step with the saved copy that every window shares.
//!
//! One task handles this window's saves and other windows' change notices one at a time, so the baseline always describes
//! what storage held after the last step, and a change made meanwhile is still known to be unsaved.
use crate::{hydrate, script, ui, BodyFetch};
use acorn_web::session::{BodyState, StorageBaseline, StoredChanges, Workspace};
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use serde_json::{Map, Value};

/// A reason to compare this window's workspace with storage.
pub(crate) enum StorageEvent {
    /// This window's workspace changed.
    Changed,
    /// Another window saved, and left this notice of what it wrote.
    Notice(String),
}
/// The signals that saving and synchronizing the workspace read and write.
#[derive(Clone, Copy)]
pub(crate) struct StorageSync {
    /// Bodies being fetched for restored buckets.
    pub(crate) fetches: Signal<BTreeMap<String, BodyFetch>>,
    /// What storage last persisted, so each save sends only what changed and skips saves that would persist nothing.
    pub(crate) persisted: Signal<StorageBaseline>,
    /// A workspace received live from the window that saves it, which this window does not save again.
    pub(crate) received: Signal<Option<Workspace>>,
    /// Content of the selected file, as the tools read it.
    pub(crate) session: Signal<String>,
    /// Stored bytes, whether saving failed, and the browser's usage and quota.
    pub(crate) status: Signal<(usize, bool, Option<u64>, Option<u64>)>,
    /// The open workspace.
    pub(crate) workspace: Signal<Workspace>,
}
impl StorageSync {
    /// Take `stored` as what storage holds, keeping this window's unsaved changes on top of it.
    ///
    /// Setting the workspace saves whatever is still unsaved.
    fn adopt(mut self, stored: &Workspace) {
        let next = self.workspace.peek().rebased(&self.persisted.peek(), stored);
        let baseline = StorageBaseline::from(stored);
        let differs = self.workspace.peek().storage_update(&baseline).is_some();
        let pending = !next.bodies(BodyState::Pending).is_empty();
        self.persisted.set(baseline);
        if next.selected.is_some() || next.files.is_empty() {
            self.show(next.content());
        }
        if differs {
            self.workspace.set(next);
        }
        if pending {
            spawn(hydrate(self.workspace, self.session, self.persisted, self.fetches));
        }
    }
    /// Empty this window after another one deleted the saved workspace.
    fn clear(mut self) {
        let empty = Workspace::default();
        self.persisted.set(StorageBaseline::from(&empty));
        self.show(String::new());
        if *self.workspace.peek() != empty {
            self.workspace.set(empty);
        }
    }
    pub(crate) async fn handle(self, event: StorageEvent) {
        match event {
            | StorageEvent::Changed => self.save().await,
            | StorageEvent::Notice(notice) => self.receive(&notice).await,
        }
    }
    /// Read what another window saved.
    async fn receive(self, notice: &str) {
        // Storage answers with only the records another window wrote when this window holds the revision it replaced, and otherwise with a full snapshot (`null` once storage is cleared).
        let mut answer = match script::restore_workspace_changes(notice).await {
            | Ok(Value::Object(object)) => object,
            | _ => Map::new(),
        };
        let full = answer.remove("full");
        let changes = serde_json::from_value::<StoredChanges>(Value::Object(answer)).ok();
        let held = self.persisted.peek().workspace();
        let applied = held.zip(changes).and_then(|(held, changes)| held.with_stored_changes(changes));
        match (applied, full) {
            | (Some(stored), _) => self.adopt(&stored),
            | (None, Some(full)) => {
                self.replace(full);
            }
            | (None, None) => {
                self.reload().await;
            }
        }
    }
    /// Read the whole saved workspace, returning whether this window now follows it.
    async fn reload(self) -> bool {
        script::restore_saved_workspace().await.is_ok_and(|saved| self.replace(saved))
    }
    /// Follow a full snapshot of storage, returning whether it could be used.
    fn replace(self, saved: Value) -> bool {
        let deleted = saved.is_null();
        let stored = serde_json::from_value::<Workspace>(saved).ok().and_then(Workspace::restored);
        if deleted {
            self.clear();
        } else if let Some(stored) = &stored {
            self.adopt(stored);
        }
        deleted || stored.is_some()
    }
    /// Save what changed since the last save, if anything.
    async fn save(mut self) {
        let received = self.received.peek().as_ref().is_some_and(|received| *received == *self.workspace.peek());
        let update = self.workspace.peek().storage_update(&self.persisted.peek()).filter(|_| !received);
        if let Some(update) = update {
            self.received.set(None);
            let baseline = StorageBaseline::from(&*self.workspace.peek());
            let first = script::save_workspace(&update).await;
            let is =
                |result: &Result<Value, String>, outcome: &str| result.as_ref().is_ok_and(|status| status.get(outcome) == Some(&Value::Bool(true)));
            // Storage lacks a baseline for this update, so the workspace is sent again in full.
            let (result, baseline) = if is(&first, "incomplete") {
                let latest = self.workspace.peek().clone();
                let full = latest.storage_update(&StorageBaseline::default()).unwrap_or_default();
                (script::save_workspace(&full).await, StorageBaseline::from(&latest))
            } else {
                (first, baseline)
            };
            // Another window saved first: its save is read now and this window's changes, put on top of it, are saved next.
            let resolved = is(&result, "conflict") && self.reload().await;
            if let Some(status) = result.ok().filter(|_| !resolved) {
                self.status.set(ui::parse_storage_status(&status));
                if status.get("saved") == Some(&Value::Bool(true)) {
                    self.persisted.set(baseline);
                    // Other windows read storage after the change notice, so no full snapshot is broadcast.
                    script::notify_workspace_changed();
                } else {
                    // Storage and its baseline are as before this save, so everything unsaved stays known.
                    script::notify_workspace_save_failure("Workspace saving stopped. Browser storage may be full, unavailable, or changed in another tab. Your current session remains open.");
                }
            }
        }
    }
    fn show(mut self, content: String) {
        if *self.session.peek() != content {
            self.session.set(content);
        }
    }
}
