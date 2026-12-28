//! Review the exact loaded repository files before explicitly saving a local copy.
use crate::abbreviation::Abbreviated;
use crate::{desktop_chat, script, ui::ToggleField};
use acorn_web::session::{SuppliedFile, Workspace, WorkspaceSource};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(crate) fn SnapshotSave(source: Option<WorkspaceSource>, disabled: bool) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let current = workspace.read();
    let files = current
        .files
        .iter()
        .filter_map(|file| match &source {
            | Some(source) => current
                .source_for(&file.path)
                .filter(|(candidate, _)| *candidate == source)
                .map(|(_, path)| SuppliedFile {
                    path: path.into(),
                    content: file.content.clone(),
                }),
            | None => Some(file.clone()),
        })
        .collect::<Vec<_>>();
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(|| None::<(Option<WorkspaceSource>, Vec<SuppliedFile>)>);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let confirmed = consent
        .read()
        .as_ref()
        .is_some_and(|(origin, reviewed)| origin == &source && reviewed == &files);
    let reviewed = (source.clone(), files.clone());
    let bytes = files.iter().map(SuppliedFile::size).fold(0, usize::saturating_add);
    rsx! {
        details {
            summary { "Review snapshot files" }
            p { "{files.len()} loaded files · {bytes} stored bytes" }
            if let Some(origin) = &source { p { "{origin.host}/{origin.project} · {origin.path} · revision {origin.revision}" } }
            else { p { "All loaded workspace files, preserving repository bucket folders." } }
            p { "Includes only the files loaded into this workspace. Unloaded or filtered repository files and Git history are excluded. Local workspace edits are included; the revision records the original load." }
            ul { for file in &files { li { "{file.path}" } } }
            if desktop_chat::available() {
                p { "Choose a parent directory to create a new acorn-snapshot-* folder. Existing files stay unchanged. Raster images are saved as their original bytes. No network request or repository write occurs." }
                ToggleField { label: "Save these reviewed files as a new local snapshot", checked: confirmed, disabled: disabled || busy(), onchange: move |allow: bool| consent.set(allow.then(|| reviewed.clone())) }
                button { disabled: disabled || busy() || !confirmed || files.is_empty(), onclick: move |_| {
                    let payload = json!(files);
                    busy.set(true); error.set(String::new()); message.set(String::new()); consent.set(None);
                    spawn(async move {
                        match script::save_desktop_snapshot(&payload).await {
                            Ok(Some(value)) => message.set(format!("Saved captured snapshot in {}.", value.get("name").and_then(Value::as_str).unwrap_or("a new folder"))),
                            Ok(None) => message.set("Snapshot save cancelled.".into()),
                            Err(why) => error.set(why),
                        }
                        busy.set(false);
                    });
                }, if busy() { "Saving snapshot…" } else { "Save snapshot folder…" } }
            } else {
                p { Abbreviated { text: "Open this repository in ACORN desktop to save the loaded files as a local folder." } }
            }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            if !message().is_empty() { p { role: "status", "{message}" } }
        }
    }
}
