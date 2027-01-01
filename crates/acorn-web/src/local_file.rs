//! Rename and delete for single files that live in ACORN: those in dated folders, template projects and older loose files.
//!
//! Repository files and folders remembered from this device have an original elsewhere that a refresh reads again, so they get no buttons here.
use crate::abbreviation::Abbreviated;
use crate::assistant::capability::Workbench;
use crate::local_source::loaded;
use crate::script;
use crate::ui::Icon;
use acorn_web::file_changes::name_parts;
use acorn_web::session::Workspace;
use acorn_web::util::constants::session::FILE_NAME_LIMIT;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use strum::Display;

/// The file waiting for a new name or for its deletion to be confirmed.
static FILE_PROMPT: GlobalSignal<Option<FilePrompt>> = Signal::global(|| None);
/// What a button does to its file; the text form starts the button's element identifier.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq)]
#[strum(serialize_all = "lowercase")]
enum FileAction {
    Delete,
    Rename,
}
/// Where a file's buttons are, which decides their look and keeps their element identifiers apart.
#[derive(Clone, Copy, Debug, Display, Eq, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum FilePlace {
    /// The details drawer's footer.
    Drawer,
    /// A row of the loaded file tree.
    Tree,
}
/// One file to rename or delete.
#[derive(Clone, Debug, PartialEq)]
struct FilePrompt {
    action: FileAction,
    path: String,
    place: FilePlace,
}
impl FilePrompt {
    /// Element identifier of the button that opens this prompt.
    fn trigger(&self) -> String {
        format!("{}-{}-file-{}", self.place, self.action, self.path)
    }
}
/// Keys of the local sources whose files can be renamed and deleted here; empty until the browser says which folders it remembers.
pub(crate) fn use_created_sources() -> BTreeSet<String> {
    let workspace = use_context::<crate::WorkspaceContent>().0;
    let remembered = use_resource(move || async move {
        let _files = workspace.read().files.len();
        script::local_sources().await
    });
    let sources = remembered.read().as_deref().map(|folders| loaded(&workspace.read(), folders));
    sources
        .unwrap_or_default()
        .into_iter()
        .filter(|source| source.kind.is_created())
        .map(|source| source.key)
        .collect()
}
/// Rename and Delete buttons for the file at `path`.
#[component]
pub(crate) fn FileButtons(path: String, place: FilePlace) -> Element {
    let name = file_name(&path).to_owned();
    let labeled = place == FilePlace::Drawer;
    let choices = [(FileAction::Rename, "Rename", "edit"), (FileAction::Delete, "Delete", "delete")];
    rsx! {
        div { class: "file-actions", "data-place": "{place}",
            for (action, label, icon) in choices {
                {
                    let prompt = FilePrompt { action, path: path.clone(), place };
                    let look = match (labeled, action) {
                        | (true, FileAction::Delete) => "danger",
                        | (true, FileAction::Rename) => "",
                        | (false, _) => "file-action",
                    };
                    rsx! {
                        button { id: prompt.trigger(), r#type: "button", class: look, "data-action": "{action}", title: "{label} {name}", "aria-label": "{label} {name}", "aria-haspopup": "dialog",
                            onclick: move |_| *FILE_PROMPT.write() = Some(prompt.clone()),
                            Icon { name: icon }
                            if labeled { "{label}…" }
                        }
                    }
                }
            }
        }
    }
}
/// The open rename or delete dialog, while its file is still loaded.
#[component]
pub(crate) fn FileDialogs() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let prompt = FILE_PROMPT
        .read()
        .clone()
        .filter(|asked| workspace.read().files.iter().any(|file| file.path == asked.path));
    rsx! {
        if let Some(prompt) = prompt {
            match prompt.action {
                | FileAction::Delete => rsx! { DeleteFileDialog { key: "{prompt.path}", prompt: prompt.clone() } },
                | FileAction::Rename => rsx! { RenameFileDialog { key: "{prompt.path}", prompt: prompt.clone() } },
            }
        }
    }
}
/// Ask before deleting a file, since ACORN may hold its only copy.
#[component]
fn DeleteFileDialog(prompt: FilePrompt) -> Element {
    let bench = Workbench::use_current();
    let trigger = prompt.trigger();
    let path = prompt.path;
    let name = file_name(&path).to_owned();
    let close = use_callback(move |()| close_prompt(&trigger));
    let deleted = name.clone();
    let delete = move |_| {
        bench.delete_file(&path);
        close_prompt("");
        script::notify_dashboard(&format!("Deleted {deleted}."), "success");
    };
    rsx! {
        dialog { id: "file-dialog", class: "source-name-dialog", "aria-labelledby": "file-dialog-title", "aria-describedby": "file-dialog-help",
            onmounted: move |_| script::open_prompt_dialog("file-dialog", "file-dialog-focus"),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            h2 { id: "file-dialog-title", "Delete {name}?" }
            p { id: "file-dialog-help", class: "small muted", Abbreviated { text: "ACORN may hold the only copy of this file, and this cannot be undone. Files that refer to it are not changed." } }
            div { class: "actions source-name-actions",
                button { id: "file-dialog-focus", r#type: "button", onclick: move |_| close.call(()), "Keep" }
                button { r#type: "button", class: "danger", onclick: delete, "Delete file" }
            }
        }
    }
}
#[component]
fn RenameFileDialog(prompt: FilePrompt) -> Element {
    let bench = Workbench::use_current();
    let mut error = use_signal(String::new);
    let extension = name_parts(&prompt.path).1.to_owned();
    let mut draft = use_signal(|| name_parts(&prompt.path).0.to_owned());
    let trigger = prompt.trigger();
    let close = use_callback(move |()| close_prompt(&trigger));
    let rename = move |event: FormEvent| {
        event.prevent_default();
        match bench.rename_file(&prompt.path, &draft.peek()) {
            | Ok(path) if path == prompt.path => close.call(()),
            | Ok(path) => {
                close_prompt(
                    &FilePrompt {
                        path: path.clone(),
                        ..prompt.clone()
                    }
                    .trigger(),
                );
                script::notify_dashboard(&format!("Renamed {} to {}.", file_name(&prompt.path), file_name(&path)), "success");
            }
            | Err(message) => error.set(message),
        }
    };
    rsx! {
        dialog { id: "file-dialog", class: "source-name-dialog", "aria-labelledby": "file-dialog-title",
            onmounted: move |_| script::open_prompt_dialog("file-dialog", "file-dialog-focus"),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            form { onsubmit: rename,
                h2 { id: "file-dialog-title", "Rename file" }
                p { id: "file-dialog-help", class: "small muted", "The file stays in its folder and keeps its type ({extension}). Files that refer to it by its old name are not changed." }
                div { class: "field",
                    label { r#for: "file-dialog-focus", "File name" }
                    div { class: "file-name-field",
                        input { id: "file-dialog-focus", r#type: "text", value: "{draft}", maxlength: "{FILE_NAME_LIMIT}", autocapitalize: "off", autocomplete: "off", spellcheck: "false",
                            "aria-invalid": !error().is_empty(), "aria-describedby": "file-dialog-help file-dialog-error",
                            oninput: move |event| { draft.set(event.value()); error.set(String::new()); }
                        }
                        span { class: "file-name-type", "aria-hidden": "true", "{extension}" }
                    }
                }
                p { id: "file-dialog-error", class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
                div { class: "actions source-name-actions",
                    button { r#type: "button", onclick: move |_| close.call(()), "Cancel" }
                    button { r#type: "submit", class: "primary", disabled: draft().trim().is_empty(), "Rename" }
                }
            }
        }
    }
}
/// Close the dialog, then focus the element `focus` once the page is redrawn, or the file list when there is none.
fn close_prompt(focus: &str) {
    script::close_file_dialog(focus);
    *FILE_PROMPT.write() = None;
}
/// Last part of a workspace path.
fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
