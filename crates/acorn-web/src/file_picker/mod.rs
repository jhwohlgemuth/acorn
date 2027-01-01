//! Files opened on Home: the app frame receives them, so that a load in progress carries on when Home is left.
use crate::script;
use crate::source_naming::{added_folder, name_new_sources};
use crate::ui::{validate_files, ToolSessions};
use crate::workspace::{LoadTone, PickedSelection};
use acorn_web::acre_buckets::ConfiguredBucket;
use acorn_web::session::{Selection, Workspace};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use dioxus::prelude::*;
use serde_json::json;

/// What the browser reports about files opened or dropped on Home.
#[derive(Clone, Debug, serde::Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PickerEvent {
    /// The files are read.
    Read(PickedSelection),
    /// Files are chosen and the browser starts to read them.
    Reading,
}
/// Where opened files go, and what Home shows about them.
#[derive(Clone, Copy)]
pub(crate) struct FilePicker {
    /// An opened ACRE configuration, by name, that Home has not shown yet.
    pub(crate) configuration: Signal<Option<(String, Vec<ConfiguredBucket>)>>,
    /// Whether Home is the page shown.
    pub(crate) home: Signal<bool>,
    /// Text of the load status on Home; empty when there is none.
    pub(crate) message: Signal<String>,
    session: Signal<String>,
    sessions: ToolSessions,
    /// Outcome that the load status shows.
    pub(crate) tone: Signal<LoadTone>,
    workspace: Signal<Workspace>,
}
/// The workspace when files were chosen, to notice work done while they were being read.
#[derive(Clone, Debug, Default)]
pub(crate) struct WorkBefore {
    buckets: BTreeSet<String>,
    files: BTreeMap<String, Arc<str>>,
    texts: BTreeSet<String>,
}
impl FilePicker {
    /// Note that Home is left. The status of a load that has ended goes with it.
    pub(crate) fn leave_home(mut self) {
        self.home.set(false);
        let ended = *self.tone.peek() != LoadTone::Loading;
        if ended {
            self.message.set(String::new());
        }
    }
    /// Replace the workspace with `selection`, then validate its activities and report how the load ended.
    ///
    /// Work done on another page since `before` stays, and the files are not loaded.
    pub(crate) async fn load(self, selection: Selection, before: WorkBefore) {
        let Self {
            home,
            mut message,
            mut session,
            sessions,
            mut tone,
            mut workspace,
            ..
        } = self;
        let overtaken = !*home.peek() && before.is_overtaken(&workspace.peek(), &sessions.typed_texts(&session.peek()));
        if overtaken {
            let text = "The opened files were not loaded, because you changed the workspace while they were being read. Open them again on Home to replace it.";
            self.report(text, LoadTone::Warning);
        } else {
            tone.set(LoadTone::Loading);
            message.set("Loading and validating research activities…".into());
            script::remember_opened_folders().await;
            let folder = added_folder().await;
            let next = name_new_sources(workspace.peek().replace(selection.dated(&folder)));
            let files = next.files.clone();
            session.set(next.content());
            workspace.set(next);
            let selected = files.iter().filter(|file| file.is_checked_on_load()).cloned().collect();
            let validations = validate_files(selected)
                .await
                .into_iter()
                .map(|(path, result)| (path, result.unwrap_or_else(|message| json!({"valid":false,"error":message}))))
                .collect();
            let unchanged = workspace.peek().files == files;
            if unchanged {
                workspace.write().validations = validations;
                let skipped = workspace.peek().skipped;
                let outcome = if skipped > 0 { LoadTone::Warning } else { LoadTone::Success };
                let count = files.len();
                self.report(
                    &format!("{count} files loaded; {skipped} entries skipped. Explore activities in Portfolio."),
                    outcome,
                );
            }
        }
    }
    /// Share the picker with every page and receive opened files for as long as the app runs.
    pub(crate) fn provide(session: Signal<String>, workspace: Signal<Workspace>) {
        let sessions = use_context::<ToolSessions>();
        let picker = use_context_provider(|| Self {
            configuration: Signal::new(None),
            home: Signal::new(false),
            message: Signal::new(String::new()),
            session,
            sessions,
            tone: Signal::new(LoadTone::Loading),
            workspace,
        });
        use_future(move || async move {
            let mut channel = script::workspace_picker_channel();
            let mut before = None;
            while let Ok(event) = channel.recv::<PickerEvent>().await {
                match event {
                    | PickerEvent::Read(picked) => picker.receive(picked, before.take().unwrap_or_else(|| picker.work_now())),
                    | PickerEvent::Reading => before = Some(picker.work_now()),
                }
            }
        });
    }
    fn receive(mut self, picked: PickedSelection, before: WorkBefore) {
        let (recognized, batch) = picked.split();
        if let Some((name, buckets)) = recognized {
            let text = format!(
                "{name} is an ACRE configuration, so it was not loaded as a file. Review its buckets and wikis on Home, under Open a GitHub or GitLab bucket."
            );
            self.configuration.set(Some((name, buckets)));
            self.report(&text, LoadTone::Success);
        } else if batch.files.is_empty() {
            let skipped = batch.skipped;
            let text = format!("No files loaded; {skipped} entries skipped or unreadable. Your previous session is unchanged.");
            self.report(&text, LoadTone::Error);
        } else {
            spawn(self.load(batch, before));
        }
    }
    /// Say how a load ended: in a notification on every page, and in the load status while Home is shown.
    fn report(mut self, text: &str, outcome: LoadTone) {
        script::notify_dashboard(text, outcome.name());
        let shown = if *self.home.peek() { text } else { "" };
        self.tone.set(outcome);
        self.message.set(shown.to_owned());
    }
    /// Note that Home is shown.
    pub(crate) fn show_home(mut self) {
        self.home.set(true);
    }
    /// The workspace as it is now.
    pub(crate) fn work_now(self) -> WorkBefore {
        WorkBefore::new(&self.workspace.peek(), self.sessions.typed_texts(&self.session.peek()))
    }
}
impl WorkBefore {
    /// Whether replacing `workspace` and the `texts` that people typed would lose files or text that were not there before.
    ///
    /// Files that arrive late for a bucket loaded before are not new work, and neither is showing another file.
    pub(crate) fn is_overtaken(&self, workspace: &Workspace, texts: &BTreeSet<String>) -> bool {
        let is_new = |path: &str, content: &Arc<str>| match self.files.get(path) {
            | Some(known) => known != content,
            | None => !self.buckets.iter().any(|scope| path.starts_with(scope.as_str())),
        };
        let has_new_file = workspace.files.iter().any(|file| is_new(&file.path, &file.content));
        has_new_file || !texts.is_subset(&self.texts)
    }
    pub(crate) fn new(workspace: &Workspace, texts: BTreeSet<String>) -> Self {
        Self {
            buckets: workspace.buckets.keys().map(|prefix| format!("{prefix}/")).collect(),
            files: workspace.file_contents(),
            texts,
        }
    }
}

#[cfg(test)]
mod tests;
