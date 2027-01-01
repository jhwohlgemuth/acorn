//! Home's list of local sources: folders and wikis from this device, projects created from templates, loose files and the
//! bundled sample, each with rename and remove controls.
//!
//! The browser remembers each loaded folder's name and load mode. Where it supports directory handles (Chromium), it
//! also keeps read access, so **Refresh** re-reads the folder in one click, asking once for permission after a reload.
//! Elsewhere **Refresh…** asks the user to choose the folder again. Either way only that folder's files are replaced;
//! other folders and repository buckets stay loaded. **Remove** unloads only that folder's files and forgets it; nothing
//! on the device changes. It asks first when ACORN holds the only copy. Success and failure are notifications, not text on the page.
use crate::abbreviation::Abbreviated;
use crate::script;
use crate::source_naming::{rename_id, rename_source};
use crate::ui::{storage_size, validate_files, Icon};
use acorn_web::date_folder::is_date_folder;
use acorn_web::session::{Selection, Workspace};
use acorn_web::source_name::source_key;
use acorn_web::util::constants::sample::SAMPLE_FOLDER;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use serde::Deserialize;
use serde_json::json;

/// What a loaded local source is, which decides its description and whether it can be read again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LocalKind {
    /// A folder or wiki the browser remembers; `live` ones are read again without choosing them.
    Remembered { live: bool, wiki: bool },
    /// Files opened, converted or created on one day, in the folder named for that date.
    Dated,
    /// Files without a folder, saved before added files went into dated ones.
    Loose,
    /// A folder the browser has no original for: a project created from a template, or one whose device folder it no longer remembers.
    Project,
    /// The bundled sample.
    Sample,
}
/// One local source in the workspace, as Home lists it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LoadedSource {
    /// Bytes of those files.
    pub bytes: usize,
    /// Files it holds.
    pub count: usize,
    /// Source key: its top-level workspace folder, or empty for loose files.
    pub key: String,
    /// What it is.
    pub kind: LocalKind,
    /// Visible name.
    pub name: String,
}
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
impl LocalKind {
    /// Short description of where the files came from.
    fn description(self) -> &'static str {
        match self {
            | Self::Dated => "Added on this date",
            | Self::Loose => "Files",
            | Self::Project => "Only in ACORN",
            | Self::Remembered { wiki: true, .. } => "Wiki only",
            | Self::Remembered { wiki: false, .. } => "Folder",
            | Self::Sample => "Bundled with ACORN",
        }
    }
    /// Where the original is and what only ACORN's saved data holds.
    pub(crate) fn place(self) -> &'static str {
        match self {
            | Self::Dated => "Opened, converted or created in ACORN on this date. Edits and new files are saved only here.",
            | Self::Loose => "Opened from this device or a link. A copy, with your edits, is saved here.",
            | Self::Project => "Created or edited in ACORN. The only copy is saved here.",
            | Self::Remembered { .. } => "Folder on this device, which ACORN does not change. A copy, with your edits, is saved here.",
            | Self::Sample => "Bundled with ACORN. A copy, with your edits, is saved here.",
        }
    }
    /// Whether its files live in ACORN, so each can be renamed and deleted here; the others are read again from their original.
    pub(crate) fn is_created(self) -> bool {
        matches!(self, Self::Dated | Self::Loose | Self::Project)
    }
    /// Whether removing the source can delete files that are saved nowhere else.
    fn only_copy(self) -> bool {
        matches!(self, Self::Dated | Self::Project)
    }
    /// How the source is read again, when it can be.
    fn refresh_note(self) -> Option<&'static str> {
        match self {
            | Self::Remembered { live: true, .. } => Some("Refreshes in place"),
            | Self::Remembered { live: false, .. } => Some("Choose the folder again to refresh"),
            | Self::Dated | Self::Loose | Self::Project | Self::Sample => None,
        }
    }
}
/// Local sources present in the workspace: remembered folders, then every other local folder and any loose files, so none is hidden.
pub(crate) fn loaded(workspace: &Workspace, remembered: &[LocalSource]) -> Vec<LoadedSource> {
    let folders = remembered.iter().map(|source| {
        let kind = LocalKind::Remembered {
            live: source.live,
            wiki: source.mode == "wiki",
        };
        (source.root.as_str(), kind)
    });
    let local = workspace
        .files
        .iter()
        .filter(|file| workspace.source_for(&file.path).is_none())
        .collect::<Vec<_>>();
    let others = local
        .iter()
        .map(|file| source_key(&file.path))
        .filter(|key| !remembered.iter().any(|source| source.root == *key))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|key| {
            let kind = match key {
                | "" => LocalKind::Loose,
                | SAMPLE_FOLDER => LocalKind::Sample,
                | folder if is_date_folder(folder) => LocalKind::Dated,
                | _ => LocalKind::Project,
            };
            (key, kind)
        });
    folders
        .chain(others)
        .map(|(key, kind)| {
            let (count, bytes) = local
                .iter()
                .filter(|file| source_key(&file.path) == key)
                .fold((0_usize, 0_usize), |(count, bytes), file| {
                    (count.saturating_add(1), bytes.saturating_add(file.size()))
                });
            LoadedSource {
                bytes,
                count,
                key: key.to_owned(),
                kind,
                name: match workspace.source_name(key) {
                    | name if name.is_empty() => "Files".to_owned(),
                    | name => name,
                },
            }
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
    // A source that is asked about before it is deleted.
    let mut asked = use_signal(|| None::<LoadedSource>);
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
                    .filter(|file| file.is_checked_on_load() && !next.validations.contains_key(&file.path))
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
    let mut remove = move |root: String, kind: LocalKind| {
        let name = workspace.peek().source_name(&root);
        let next = workspace.peek().without_folder(&root);
        input.set(next.content());
        workspace.set(next);
        script::forget_local_source(&root);
        let kept = match kind {
            | LocalKind::Dated => "Files on your device are unchanged; edits and new files were saved only here.",
            | LocalKind::Project => "Its only copy was in this workspace.",
            | LocalKind::Loose | LocalKind::Remembered { .. } | LocalKind::Sample => "Files on your device are unchanged.",
        };
        script::notify_dashboard(&format!("Removed {name} from the workspace. {kept}"), "success");
    };
    rsx! {
        if let Some(source) = asked() {
            RemoveDialog { key: "{source.key}", source: source.clone(), onkeep: move |()| asked.set(None), onremove: move |()| { asked.set(None); remove(source.key.clone(), source.kind); } }
        }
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
                                        span { Abbreviated { text: source.kind.description() } }
                                        if source.name != source.key && !source.key.is_empty() { span { "Folder " code { "{source.key}" } } }
                                        if let Some(note) = source.kind.refresh_note() { span { "{note}" } }
                                    }
                                }
                                span { class: "bucket-source-size", if source.count == 1 { "1 file" } else { "{source.count} files" } " · {storage_size(source.bytes as u64)}" }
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
                                button { id: remove_id(&source.key), r#type: "button", class: "danger", disabled: !busy().is_empty(), "aria-haspopup": source.kind.only_copy().then_some("dialog"), title: if source.kind.only_copy() { "Delete these files; ACORN may hold the only copy" } else { "Unload this source's files; nothing on your device changes" },
                                    onclick: {
                                        let source = source.clone();
                                        move |_| match source.kind {
                                            | kind if kind.only_copy() => asked.set(Some(source.clone())),
                                            | kind => remove(source.key.clone(), kind),
                                        }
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
/// Element identifier of the button that removes the source `key`.
fn remove_id(key: &str) -> String {
    format!("remove-source-{key}")
}
/// Ask before deleting a source whose only copy is in ACORN.
#[component]
fn RemoveDialog(source: LoadedSource, onkeep: EventHandler<()>, onremove: EventHandler<()>) -> Element {
    let files = match source.count {
        | 1 => "Its file is".to_owned(),
        | count => format!("Its {count} files are"),
    };
    let trigger = remove_id(&source.key);
    let keep = use_callback(move |()| {
        script::close_remove_source(&trigger);
        onkeep.call(());
    });
    rsx! {
        dialog { id: "remove-source-dialog", class: "source-name-dialog", "aria-labelledby": "remove-source-title", "aria-describedby": "remove-source-help",
            onmounted: move |_| script::open_prompt_dialog("remove-source-dialog", "keep-source"),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); keep.call(()); } },
            h2 { id: "remove-source-title", "Delete {source.name}?" }
            p { id: "remove-source-help", class: "small muted", Abbreviated { text: "{files} saved only in ACORN, so this cannot be undone. To keep a copy, choose Keep and download the open workspace under Settings → Your data." } }
            div { class: "actions source-name-actions",
                button { id: "keep-source", r#type: "button", onclick: move |_| keep.call(()), "Keep" }
                button { r#type: "button", class: "danger", onclick: move |_| { script::close_remove_source("home-source-trigger"); onremove.call(()); }, if source.kind == LocalKind::Dated { "Delete files" } else { "Delete project" } }
            }
        }
    }
}
