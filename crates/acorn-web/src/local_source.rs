//! Home's list of folders and wikis loaded from this device, each with refresh and remove controls.
//!
//! The browser remembers each loaded folder's name and load mode. Where it supports directory handles (Chromium), it
//! also keeps read access, so **Refresh** re-reads the folder in one click, asking once for permission after a reload.
//! Elsewhere **Refresh…** asks the user to choose the folder again. Either way only that folder's files are replaced;
//! other folders and repository buckets stay loaded. **Remove** unloads only that folder's files and forgets it; nothing
//! on the device changes. Success and failure are notifications, not text on the page.
use crate::script;
use crate::ui::{validate_files, Icon};
use acorn_core::util::MimeType;
use acorn_web::session::{Selection, Workspace};
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

/// A remembered local folder.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct LocalSource {
    /// Whether the browser can re-read it without asking the user to choose it again.
    pub live: bool,
    /// Load mode: `folder` or `wiki`.
    pub mode: String,
    /// Top-level folder name in workspace paths.
    pub root: String,
}
/// A folder read again, under the name it now has.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct RefreshedFolder {
    /// Top-level folder name of the files read.
    pub root: String,
    /// Files read from the folder.
    pub selection: Selection,
}
/// Remembered folders still present in the workspace, with their file counts.
pub(crate) fn loaded(workspace: &Workspace, remembered: &[LocalSource]) -> Vec<(LocalSource, usize)> {
    remembered
        .iter()
        .map(|source| {
            let scope = format!("{}/", source.root);
            let count = workspace
                .files
                .iter()
                .filter(|file| file.path.starts_with(&scope) && workspace.source_for(&file.path).is_none())
                .count();
            (source.clone(), count)
        })
        .filter(|(_, count)| *count > 0)
        .collect()
}
/// Loaded local folders and wikis with refresh and remove buttons each; hidden when none are remembered.
#[component]
pub(crate) fn LocalSources() -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let mut busy = use_signal(String::new);
    let remembered = use_resource(move || async move {
        let _files = workspace.read().files.len();
        script::local_sources().await
    });
    let sources = remembered
        .read()
        .as_ref()
        .map(|remembered| loaded(&workspace.read(), remembered))
        .unwrap_or_default();
    let label = match sources.len() {
        | 1 => "1 folder".to_owned(),
        | count => format!("{count} folders"),
    };
    let refresh = move |root: String| async move {
        busy.set(root.clone());
        let result = match script::refresh_local_source(&root).await {
            | Ok(fresh) => {
                let checked = workspace.peek().with_refreshed_folder(&root, fresh.selection);
                let finished = script::finish_local_refresh(&root, checked.is_ok()).await;
                match (checked, finished) {
                    | (Ok(next), Ok(())) => Ok((fresh.root, next)),
                    | (Err(error), _) | (Ok(_), Err(error)) => Err(error),
                }
            }
            | Err(error) => Err(error),
        };
        match result {
            | Ok((name, next)) => {
                let pending = next
                    .files
                    .iter()
                    .filter(|file| matches!(MimeType::from(file.path.as_str()), MimeType::Json) && !next.validations.contains_key(&file.path))
                    .cloned()
                    .collect::<Vec<_>>();
                let count = next.files.iter().filter(|file| file.path.starts_with(&format!("{name}/"))).count();
                let skipped = next.skipped;
                let text = match skipped {
                    | 0 => format!("Refreshed {name}: {count} files."),
                    | _ => format!("Refreshed {name}: {count} files; {skipped} entries skipped."),
                };
                let kind = if skipped == 0 { "success" } else { "warning" };
                input.set(next.content());
                workspace.set(next);
                script::notify_dashboard(&text, kind);
                let validations = validate_files(pending).await;
                let mut current = workspace.write();
                validations.into_iter().for_each(|(path, result)| {
                    let value = result.unwrap_or_else(|error| json!({"valid": false, "error": error}));
                    current.validations.insert(path, value);
                });
            }
            | Err(error) => script::notify_dashboard(&error, "error"),
        }
        busy.set(String::new());
    };
    let mut remove = move |root: String| {
        let next = workspace.peek().without_folder(&root);
        input.set(next.content());
        workspace.set(next);
        script::forget_local_source(&root);
        script::notify_dashboard(
            &format!("Removed {root} from the workspace. Files on your device are unchanged."),
            "success",
        );
    };
    rsx! {
        if !sources.is_empty() {
            details { class: "card bucket-sources local-sources", open: true, "aria-label": "Loaded local sources",
                summary { class: "bucket-sources-summary",
                    h2 { Icon { name: "folder-open" } "Local sources" }
                    span { class: "bucket-sources-count", "{label}" }
                }
                div { class: "bucket-sources-body",
                    for (source, count) in sources {
                        div { class: "bucket-source", key: "{source.root}",
                            div { class: "bucket-source-heading",
                                div { class: "bucket-source-identity",
                                    strong { "{source.root}" }
                                    p { class: "bucket-source-provenance",
                                        span { if source.mode == "wiki" { "Wiki only" } else { "Folder" } }
                                        span { if source.live { "Refreshes in place" } else { "Choose the folder again to refresh" } }
                                    }
                                }
                                span { class: "bucket-source-size", "{count} files" }
                            }
                            div { class: "actions bucket-source-actions",
                                button { r#type: "button", disabled: !busy().is_empty(), "aria-busy": busy() == source.root,
                                    title: if source.live { "Read this folder again from your device" } else { "Choose this folder again; this browser cannot keep folder access" },
                                    onclick: {
                                        let root = source.root.clone();
                                        move |_| refresh(root.clone())
                                    },
                                    Icon { name: "reset" }
                                    if source.live { "Refresh" } else { "Refresh…" }
                                }
                                button { r#type: "button", class: "danger", disabled: !busy().is_empty(), title: "Unload this folder's files; nothing on your device changes",
                                    onclick: {
                                        let root = source.root.clone();
                                        move |_| remove(root.clone())
                                    },
                                    Icon { name: "x" }
                                    "Remove"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
