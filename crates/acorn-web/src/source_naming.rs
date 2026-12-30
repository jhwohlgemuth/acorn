//! Home's dialog for naming a loaded source: asked once for sources that arrive without a usable name, and opened again by **Rename…**.
//!
//! A new source already has a random name when the dialog opens, so closing the dialog keeps a valid name.
use crate::script;
use acorn_web::date_folder::free_date_folder;
use acorn_web::session::Workspace;
use acorn_web::source_name::{random_name, NAME_LIMIT};
use dioxus::prelude::*;

/// Sources waiting for a name, in the order they are asked.
static NAME_PROMPTS: GlobalSignal<Vec<NamePrompt>> = Signal::global(Vec::new);
/// Element that receives focus when a new source has been named.
const LOADER_TRIGGER: &str = "home-source-trigger";
/// One source to name.
#[derive(Clone, Debug, PartialEq)]
struct NamePrompt {
    /// Source key: its top-level workspace folder, or empty for loose files.
    key: String,
    /// Whether the source was just loaded, rather than renamed by the user.
    new: bool,
}
impl NamePrompt {
    /// Element that receives focus when the dialog closes.
    fn trigger(&self) -> String {
        if self.new {
            LOADER_TRIGGER.to_owned()
        } else {
            rename_id(&self.key)
        }
    }
}
/// Give each unnamed source in `workspace` a random name and queue the dialog that offers to change it.
pub(crate) fn name_new_sources(workspace: Workspace) -> Workspace {
    let unnamed = workspace.unnamed_sources();
    let prompts = unnamed.iter().map(|key| NamePrompt { key: key.clone(), new: true }).collect();
    *NAME_PROMPTS.write() = prompts;
    unnamed.iter().fold(workspace, |next, key| next.with_default_name(key, &suggestion()))
}
/// Open the dialog to rename the loaded source `key`.
pub(crate) fn rename_source(key: &str) {
    *NAME_PROMPTS.write() = Vec::from([NamePrompt {
        key: key.to_owned(),
        new: false,
    }]);
}
/// Folder that content added now goes into: today's date, numbered when a folder opened from this device has that name.
pub(crate) async fn added_folder() -> String {
    let remembered = script::local_sources().await;
    free_date_folder(&today(), |name| remembered.iter().any(|source| source.root == name))
}
/// Today's local date as `YYYY-MM-DD`.
fn today() -> String {
    let now = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        now.get_full_year(),
        now.get_month().saturating_add(1),
        now.get_date()
    )
}
/// Element identifier of the button that renames the source `key`.
pub(crate) fn rename_id(key: &str) -> String {
    format!("rename-source-{key}")
}
/// Random name from the browser's random source.
fn suggestion() -> String {
    // The shift leaves random fraction bits lowest, which are the ones that choose the words.
    random_name(usize::try_from(js_sys::Math::random().to_bits() >> 36).unwrap_or_default())
}
#[component]
fn NameDialog(prompt: NamePrompt) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let current = workspace.peek().source_name(&prompt.key);
    let new = prompt.new;
    let offered = use_signal(|| {
        if new {
            current.clone()
        } else {
            workspace.peek().available_name(&prompt.key, &suggestion())
        }
    });
    let mut draft = use_signal(|| if new { String::new() } else { current.clone() });
    let mut error = use_signal(String::new);
    let trigger = prompt.trigger();
    let key = prompt.key;
    let asked = key.clone();
    let close = use_callback(move |()| {
        script::close_source_name(&trigger);
        NAME_PROMPTS.write().retain(|waiting| waiting.key != asked);
    });
    let save = use_callback(move |name: String| {
        let renamed = workspace.peek().with_source_name(&key, &name);
        match renamed {
            | Ok(next) => {
                workspace.set(next);
                close.call(());
            }
            | Err(message) => error.set(message),
        }
    });
    let title = if new { "Name this source" } else { "Rename source" };
    rsx! {
        dialog { id: "source-name-dialog", class: "source-name-dialog", "aria-labelledby": "source-name-title",
            onmounted: move |_| script::open_prompt_dialog("source-name-dialog", "source-name"),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            form {
                onsubmit: move |event| {
                    event.prevent_default();
                    let name = if draft.peek().trim().is_empty() { offered() } else { draft() };
                    save.call(name);
                },
                h2 { id: "source-name-title", "{title}" }
                p { class: "small muted",
                    if new { "These files have no project or folder name to use. Enter one, or keep the random name." }
                    else { "The name appears on Home and in Planning. Files, paths and links stay the same." }
                }
                label { class: "field", "Name"
                    input { id: "source-name", r#type: "text", value: "{draft}", placeholder: "{offered}", maxlength: "{NAME_LIMIT}", autocomplete: "off", spellcheck: "false",
                        "aria-invalid": !error().is_empty(), "aria-describedby": "source-name-error",
                        oninput: move |event| { draft.set(event.value()); error.set(String::new()); }
                    }
                }
                p { id: "source-name-error", class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
                div { class: "actions source-name-actions",
                    if !new { button { r#type: "button", onclick: move |_| close.call(()), "Cancel" } }
                    button { r#type: "button", onclick: move |_| save.call(offered()), "Use {offered}" }
                    button { r#type: "submit", class: "primary", disabled: draft().trim().is_empty(), "Save name" }
                }
            }
        }
    }
}
/// The naming dialog for the first waiting source that is still loaded.
#[component]
pub(crate) fn SourceNaming() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let prompt = NAME_PROMPTS
        .read()
        .iter()
        .find(|prompt| workspace.read().has_source(&prompt.key))
        .cloned();
    rsx! { if let Some(prompt) = prompt { NameDialog { key: "{prompt.key}", prompt: prompt.clone() } } }
}
