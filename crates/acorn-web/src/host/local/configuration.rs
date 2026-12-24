//! Offline configuration-copy review.
use super::selected_file;
use crate::{
    script,
    syntax::{CodeBlock, DiffReview},
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Configuration() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let mut source = use_signal(String::new);
    let mut source_file = use_signal(|| None::<SuppliedFile>);
    let mut format = use_signal(|| "json".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut cancelled = use_signal(|| false);
    let mut accepted = use_signal(|| false);
    let mut result = use_signal(|| None::<Value>);
    let mut stale = use_signal(|| false);
    let selected = use_memo(move || selected_file(&workspace.read()));
    let source_changed = move || source_file().is_some_and(|file| selected_file(&workspace.read()).as_ref() != Some(&file));
    use_effect(move || {
        if source_changed() {
            stale.set(true);
            accepted.set(false);
        }
    });
    let fresh = !stale() && !source_changed();
    let current = result().filter(|_| fresh);
    let filename = format!("acorn-formatted.{}", format());
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "code" } "Format configuration" } }
            p { "Preview ACRE formatting offline. RON formatting removes comments and normalizes field order." }
            button { r#type: "button", disabled: busy() || selected().is_none(), onclick: move |_| {
                if let Some(file) = selected_file(&workspace.read()) {
                    let syntax = MimeType::from(file.path.as_str());
                    if matches!(syntax, MimeType::Json | MimeType::Jsonc | MimeType::Yaml | MimeType::Ron) {
                        format.set(syntax.file_type().to_string());
                    }
                    source.set(file.content.to_string());
                    source_file.set(Some(file));
                    stale.set(false);
                    accepted.set(false);
                    result.set(None);
                    cancelled.set(false);
                    error.set(String::new());
                }
            }, "Use selected content" }
            p { if let Some(file) = source_file() { "Source: {file.path}" } else { "Source: configuration text below" } }
            ChoiceField { label: "Source format", value: format(), disabled: busy(), choices: [("json", "JSON"), ("jsonc", "JSONC"), ("yaml", "YAML"), ("ron", "RON")].into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(), width: 50, widths: Vec::new(), onchange: move |value: String| {
                format.set(value);
                accepted.set(false);
                result.set(None);
                cancelled.set(false);
                error.set(String::new());
            } }
            label { "Configuration" textarea { value: source(), disabled: busy(), rows: "8", maxlength: "262144", spellcheck: "false", oninput: move |event| {
                source.set(event.value());
                source_file.set(None);
                stale.set(false);
                accepted.set(false);
                result.set(None);
                cancelled.set(false);
                error.set(String::new());
            } } }
            p { class: "small muted", "Maximum 256 KiB. Review any embedded secrets before saving a copy." }
            button { r#type: "button", disabled: busy() || stale() || source_changed() || source().is_empty() || source().len() > 256 * 1024, onclick: move |_| {
                if !busy() && !stale() && !source_changed() {
                    let request = json!({"kind": "configuration", "request": {"content": source(), "format": format()}});
                    busy.set(true);
                    error.set(String::new());
                    result.set(None);
                    accepted.set(false);
                    cancelled.set(false);
                    spawn(async move {
                        let reply = script::run_desktop_local(&request).await;
                        match (cancelled(), reply) {
                            | (true, _) => {}
                            | (false, Ok(value)) => result.set(Some(value)),
                            | (false, Err(why)) => error.set(why),
                        }
                        busy.set(false);
                    });
                }
            }, "Preview formatting" }
            if busy() {
                p { role: "status", "Formatting private copy…" }
                button { r#type: "button", disabled: cancelled(), onclick: move |_| {
                    cancelled.set(true);
                    script::cancel_desktop_ask();
                }, "Cancel formatting" }
            }
            if stale() || source_changed() {
                p { role: "status", "The selected source changed. Use selected content again or enter new configuration text." }
            }
            if cancelled() && !busy() { p { role: "status", "Configuration formatting cancelled." } }
            if let Some(value) = current {
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    if value.get("changed").and_then(Value::as_bool) == Some(false) { p { "The configuration is already formatted." } }
                    DiffReview { before: source(), after: content, before_label: "source", after_label: "formatted-copy", language: format(), label: "Copy configuration diff" }
                    details { summary { Icon { name: "code" } "Formatted copy" } CodeBlock { text: content.to_string(), language: format(), label: "Copy formatted configuration" } }
                    p { "Choose a Save destination for {filename} after accepting the copy." }
                    ToggleField { label: "Accept this formatted copy", checked: accepted(), disabled: busy(), onchange: move |value: bool| accepted.set(value) }
                    button { r#type: "button", disabled: busy() || !accepted(), onclick: {
                        let content = content.to_string();
                        move |_| {
                            if !busy() && accepted() && !stale() && !source_changed() {
                                script::download_result(&content, &filename, "text/plain");
                            } else {
                                error.set("Review and accept the current preview before saving.".into());
                            }
                        }
                    }, "Save formatted copy…" }
                }
            }
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
