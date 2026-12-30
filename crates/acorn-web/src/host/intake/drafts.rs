//! Explicit review and workspace copies of partial project discoveries.
use crate::{
    script,
    source_naming::added_folder,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use serde_json::Value;

mod admission;

fn drafts(report: &Value) -> Vec<Value> {
    ["/drafts", "/report/drafts", "/report/report/drafts"]
        .into_iter()
        .find_map(|path| report.pointer(path).and_then(Value::as_array))
        .into_iter()
        .flatten()
        .filter(|draft| {
            draft.get("data").is_some_and(Value::is_object)
                && draft.get("identities").and_then(Value::as_array).is_some_and(|values| !values.is_empty())
                && draft.get("provenance").is_some_and(Value::is_array)
        })
        .cloned()
        .collect()
}
#[component]
pub(super) fn Drafts(report: Value) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut session = use_context::<Signal<String>>();
    let mut selected = use_signal(|| 0usize);
    let mut accepted = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let values = drafts(&report);
    let identity = format!("{}:{}", selected(), report);
    let current = values.get(selected()).cloned();
    rsx! {
        if !values.is_empty() {
            details {class:"settings-section",
                summary {Icon { name: "filecheck" } "Review project drafts ({values.len()})"}
                p {"These are partial drafts mapped from discovery evidence. Required fields may be missing. Review each draft before adding it to the workspace or saving it, then complete and validate it in the editor. Adding a draft does not admit it to an index or database. Enrich metadata can look up additional fields after you complete a research activity."}
                label {"Draft" select {style:"width:100%;min-width:0;max-width:100%",value:selected().to_string(),onchange:move|event|{selected.set(event.value().parse().unwrap_or_default());accepted.set(String::new());error.set(String::new());message.set(String::new());},
                    for (index,value) in values.iter().enumerate() {
                        option {value:index.to_string(),"{index + 1}: " {value.pointer("/data/title").and_then(Value::as_str).or_else(||value.pointer("/identities/0").and_then(Value::as_str)).unwrap_or("Project draft")}}
                    }
                }}
                if let Some(value)=current {
                    if let Some(data)=value.get("data") {
                        {
                            let content=serde_json::to_string_pretty(data).unwrap_or_default();
                            rsx! {
                                CodeBlock {text:content.clone(),language:"json",label:"Copy partial project draft"}
                                details {summary {Icon { name: "filecheck" } "Source evidence"}CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy draft evidence"}}
                                admission::Admission { draft:value.clone() }
                                ToggleField {disabled:false,label:"Accept this partial draft",checked:accepted()==identity,onchange:{let identity=identity.clone();move|allow:bool|accepted.set(if allow{identity.clone()}else{String::new()})}}
                                for action in ["add","save"] {
                                    button {disabled:accepted()!=identity,onclick:{let identity=identity.clone();let content=content.clone();move |_|{
                                        if accepted()==identity {
                                            if action=="save" {script::download_result(&content,"discovered-project.json","application/json");}
                                            else {let file=SuppliedFile {path:"discovered-project/index.json".into(),content:content.as_str().into()};spawn_forever(async move{let folder=added_folder().await;let next=workspace.peek().with_local_file(file, &folder);if let Ok(next)=&next{session.set(next.content());workspace.set(next.clone());}
                            if message.try_peek().is_ok(){match next {
                                                Ok(_)=>{message.set("Added and selected the partial draft. Complete required fields before validation or enrichment.".into());},
                                                Err(why)=>error.set(why),
                                            }}});}
                                            accepted.set(String::new());
                                        }
                                    }},if action=="add"{"Add draft to workspace"}else{"Save draft…"}}
                                }
                            }
                        }
                    }
                }
                if !error().is_empty(){p {role:"alert","{error}"}}
                if !message().is_empty(){p {role:"status","{message}"}}
            }
        }
    }
}

#[cfg(test)]
mod tests;
