//! Reviewable configuration export for existing local models.
use crate::{
    script,
    syntax::{CodeBlock, DiffReview},
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

mod metadata;

#[component]
pub(super) fn Models() -> Element {
    let mut mode = use_signal(|| "new".to_string());
    let mut consent = use_signal(String::new);
    let mut receipt = use_signal(|| None::<Value>);
    let mut target = use_signal(|| "llama-swap".to_string());
    let mut result = use_signal(|| None::<Value>);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "settings" } "Local model setup" } }
            p { "Select up to 32 existing GGUF files and preview a new configuration or a merge into existing client settings. Preparation stays offline and does not load weights or start inference. Existing settings change only after you review and apply the proposed update." }
            ChoiceField { label: "Settings", value: mode(), disabled: busy(), choices: vec![("new".into(),"New configuration".into(),"Save a new client configuration"),("merge".into(),"Update existing".into(),"Review a merge into a selected settings file")], width: 100, widths: Vec::new(), onchange: move |value| {mode.set(value);result.set(None);receipt.set(None);consent.set(String::new());error.set(String::new());message.set(String::new());} }
            ChoiceField { label: "Client", value: target(), disabled: busy(), choices: vec![("goose".into(),"Goose".into(),"Local endpoint"),("llama-swap".into(),"llama-swap".into(),"Local model server"),("opencode".into(),"OpenCode".into(),"Local endpoint"),("vscode".into(),"VS Code".into(),"Language models")], width: 100, widths: Vec::new(), onchange: move |value| {target.set(value);result.set(None);receipt.set(None);consent.set(String::new());error.set(String::new());message.set(String::new());} }
            button { disabled: busy(), onclick: move |_| {
                busy.set(true);result.set(None);receipt.set(None);consent.set(String::new());error.set(String::new());message.set(String::new());
                let selected = target();
                let merge = mode() == "merge";
                spawn(async move {
                    let prepared = if merge {
                        script::desktop_review_model_config(&json!({"action":"preview","target":selected})).await
                    } else { script::desktop_model_config(&selected).await };
                    match prepared {
                        Ok(Some(value)) => result.set(Some(value)),
                        Ok(None) => message.set("Selection cancelled.".into()),
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }, if mode()=="merge" {"Select models and existing settings…"}else{"Select models and prepare configuration…"} }
            if let Some(value) = result() {
                if let Some(models) = value.get("models").and_then(Value::as_array) {
                    ul { for model in models { li { code { {model.get("path").and_then(Value::as_str).unwrap_or_default()} } " — " {model.get("bytes").and_then(Value::as_u64).unwrap_or_default().to_string()} " bytes on disk" } } }
                }
                if let (Some(content), Some(filename)) = (value.get("content").and_then(Value::as_str),value.get("filename").and_then(Value::as_str)) {
                    p { "Review the endpoint and executable settings before use. Model paths are specific to this computer. Model binaries and client software are not installed by this action." }
                    if let Some(review) = value.get("review").and_then(Value::as_str) {
                        p {"Settings: " code {{value.get("path").and_then(Value::as_str).unwrap_or_default()}}}
                        p {"Backup: " code {{value.get("backup").and_then(Value::as_str).unwrap_or_default()}}}
                        DiffReview {before:value.get("before").and_then(Value::as_str).unwrap_or_default(),after:content,before_label:filename,after_label:"updated-settings",language:if filename.ends_with("yaml")||filename.ends_with("yml"){"yaml"}else{"json"},label:"Copy settings diff"}
                        if value.get("changed").and_then(Value::as_bool)==Some(false) {p {"The selected settings already match this configuration."}}
                        else {
                            ToggleField {label:"Apply this exact update and preserve the original backup",checked:consent()==review,disabled:busy(),onchange:{let review=review.to_string();move|value:bool|consent.set(if value{review.clone()}else{String::new()})}}
                            button {disabled:busy()||consent()!=review,onclick:{let review=review.to_string();move |_|{
                                if consent()==review {
                                    let request=json!({"action":"apply","review":review,"consent":true});busy.set(true);error.set(String::new());message.set(String::new());consent.set(String::new());result.set(None);
                                    spawn(async move {match script::desktop_review_model_config(&request).await {
                                        Ok(Some(value))=>{receipt.set(Some(value));message.set("Settings updated. The original is preserved at the backup path below.".into());},
                                        Ok(None)=>error.set("No receipt returned; inspect the selected settings before retrying.".into()),
                                        Err(why)=>error.set(why),
                                    }busy.set(false);});
                                }
                            }},"Apply reviewed update"}
                        }
                        button {disabled:busy(),onclick:move |_|{
                            busy.set(true);result.set(None);consent.set(String::new());
                            spawn(async move {if let Err(why)=script::desktop_review_model_config(&json!({"action":"discard"})).await{error.set(why);}busy.set(false);});
                        },"Discard review"}
                        details {summary {Icon { name: "settings" } "Updated configuration"}CodeBlock { text:content.to_string(),language:if filename.ends_with("yaml")||filename.ends_with("yml"){"yaml"}else{"json"},label:"Copy model configuration" }}
                    } else {
                        p {"This is a new configuration; saving over an existing file replaces it."}
                        CodeBlock { text: content.to_string(), language: if filename.ends_with("yaml") { "yaml" } else { "json" }, label: "Copy model configuration" }
                    }
                    button { disabled: busy(), onclick: {
                        let content = content.to_string(); let filename = filename.to_string();
                        move |_| script::download_result(&content, &filename, "text/plain")
                    }, if mode()=="merge" {"Save updated copy…"}else{"Save configuration…"} }
                }
            }
            if let Some(value)=receipt() {CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy settings receipt"}}
            if busy() { p { role: "status", "Working on configuration…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel operation" } }
            metadata::Metadata {}
            if !error().is_empty() { p { role: "alert", "{error}" } }
            if !message().is_empty() { p { role: "status", "{message}" } }
        }
    }
}
