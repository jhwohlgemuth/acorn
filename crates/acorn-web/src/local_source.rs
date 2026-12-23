//! Home's list of local sources: folders and wikis from this device, loose files and the bundled sample, each with rename and remove controls.
//!
//! The browser remembers each loaded folder's name and load mode. Where it supports directory handles (Chromium), it
//! also keeps read access, so **Refresh** re-reads the folder in one click, asking once for permission after a reload.
//! Elsewhere **Refresh…** asks the user to choose the folder again. Either way only that folder's files are replaced;
//! other folders and repository buckets stay loaded. **Remove** unloads only that folder's files and forgets it; nothing
//! on the device changes. Success and failure are notifications, not text on the page.
use crate::sample;
use crate::script;
use crate::source_naming::{rename_id, rename_source};
use crate::ui::{validate_files, Icon};
use acorn_core::util::MimeType;
use acorn_web::session::{Selection, Workspace};
use acorn_web::source_name::source_key;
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
/// What a loaded local source is, which decides its description and whether it can be read again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LocalKind {
    /// A folder or wiki the browser remembers; `live` ones are read again without choosing them.
    Remembered { live: bool, wiki: bool },
    /// Files opened, dropped or loaded from a URL on their own.
    Loose,
    /// The bundled sample.
    Sample,
}
/// One local source in the workspace, as Home lists it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadedSource {
    /// Files it holds.
    pub count: usize,
    /// Source key: its top-level workspace folder, or empty for loose files.
    pub key: String,
    /// What it is.
    pub kind: LocalKind,
    /// Visible name.
    pub name: String,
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
impl LocalKind {
    /// Short description of where the files came from.
    fn description(self) -> &'static str {
        match self {
            | Self::Loose => "Files",
            | Self::Remembered { wiki: true, .. } => "Wiki only",
            | Self::Remembered { wiki: false, .. } => "Folder",
            | Self::Sample => "Bundled with ACORN",
        }
    }
    /// How the source is read again, when it can be.
    fn refresh_note(self) -> Option<&'static str> {
        match self {
            | Self::Remembered { live: true, .. } => Some("Refreshes in place"),
            | Self::Remembered { live: false, .. } => Some("Choose the folder again to refresh"),
            | Self::Loose | Self::Sample => None,
        }
    }
}
/// Local sources present in the workspace: remembered folders, then the sample and other named sources the browser cannot read again.
pub(crate) fn loaded(workspace: &Workspace, remembered: &[LocalSource]) -> Vec<LoadedSource> {
    let folders = remembered.iter().map(|source| {
        let kind = LocalKind::Remembered {
            live: source.live,
            wiki: source.mode == "wiki",
        };
        (source.root.as_str(), kind)
    });
    let named = workspace
        .names
        .keys()
        .map(String::as_str)
        .filter(|key| !remembered.iter().any(|source| source.root == *key))
        .map(|key| (key, if key == sample::FOLDER { LocalKind::Sample } else { LocalKind::Loose }));
    folders
        .chain(named)
        .map(|(key, kind)| LoadedSource {
            count: workspace
                .files
                .iter()
                .filter(|file| source_key(&file.path) == key && workspace.source_for(&file.path).is_none())
                .count(),
            key: key.to_owned(),
            kind,
            name: workspace.source_name(key),
        })
        .filter(|source| source.count > 0)
        .collect()
}
/// Loaded local sources with rename and remove buttons each, and refresh for folders; hidden when there are none.
#[component]
pub(crate) fn LocalSources() -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let mut busy = use_signal(String::new);
    let remembered = use_resource(move || async move {
        let _files = workspace.read().files.len();
        script::local_sources().await
    });
    let sources = loaded(&workspace.read(), remembered.read().as_deref().unwrap_or_default());
    let label = match sources.len() {
        | 1 => "1 source".to_owned(),
        | count => format!("{count} sources"),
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
        let name = workspace.peek().source_name(&root);
        let next = workspace.peek().without_folder(&root);
        input.set(next.content());
        workspace.set(next);
        script::forget_local_source(&root);
        script::notify_dashboard(
            &format!("Removed {name} from the workspace. Files on your device are unchanged."),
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
                    for source in sources {
                        div { class: "bucket-source", key: "{source.key}",
                            div { class: "bucket-source-heading",
                                div { class: "bucket-source-identity",
                                    strong { "{source.name}" }
                                    p { class: "bucket-source-provenance",
                                        span { "{source.kind.description()}" }
                                        if source.name != source.key && !source.key.is_empty() { span { "Folder " code { "{source.key}" } } }
                                        if let Some(note) = source.kind.refresh_note() { span { "{note}" } }
                                    }
                                }
                                span { class: "bucket-source-size", "{source.count} files" }
                            }
                            div { class: "actions bucket-source-actions",
                                button { id: rename_id(&source.key), r#type: "button", disabled: !busy().is_empty(), title: "Change the name shown on Home and in Planning",
                                    onclick: {
                                        let key = source.key.clone();
                                        move |_| rename_source(&key)
                                    },
                                    "Rename…"
                                }
                                if let LocalKind::Remembered { live, .. } = source.kind {
                                    button { r#type: "button", disabled: !busy().is_empty(), "aria-busy": busy() == source.key,
                                        title: if live { "Read this folder again from your device" } else { "Choose this folder again; this browser cannot keep folder access" },
                                        onclick: {
                                            let root = source.key.clone();
                                            move |_| refresh(root.clone())
                                        },
                                        Icon { name: "reset" }
                                        if live { "Refresh" } else { "Refresh…" }
                                    }
                                }
                                button { r#type: "button", class: "danger", disabled: !busy().is_empty(), title: "Unload this source's files; nothing on your device changes",
                                    onclick: {
                                        let root = source.key.clone();
                                        move |_| remove(root.clone())
                                    },
                                    Icon { name: "x" }
                                    if source.kind == LocalKind::Sample { "Remove sample data" } else { "Remove" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
