//! Separate capability inspection, evaluation consent and reviewed proposal application.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Effects() -> Element {
    let mut hook = use_signal(|| "format".to_string());
    let mut network = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let current = result().filter(|(selected, _)| selected == &hook()).map(|(_, value)| value);
    let id = current.as_ref().and_then(|value| value.get("id")).and_then(Value::as_u64);
    let stage = current
        .as_ref()
        .and_then(|value| value.get("stage"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let key = format!("{stage}:{id:?}:{}", network());
    let applicable = current
        .as_ref()
        .and_then(|value| value.pointer("/report/applicable"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let consent_label = if stage == "inspected" {
        "Authorize this evaluation"
    } else {
        "Accept these exact file changes"
    };
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "shield" } "Manifest-authorized effects"}
            p {"Select a common filesystem root, script, manifest and input. Inspection does not evaluate the script. Manifest read/write roots and the input must be beneath the selected root. Evaluation can read only the declared capabilities and produces proposals; Apply is a separate confirmation and never reruns the script."}
            ChoiceField {label:"Workflow hook",value:hook(),disabled:busy(),choices:["check","enrich","format","link","validate"].into_iter().map(|name|(name.into(),name.into(),"")).collect(),width:100,widths:Vec::new(),onchange:move|value|{hook.set(value);consent.set(String::new());}}
            button {disabled:busy(),onclick:move |_|{
                let selected=hook();busy.set(true);error.set(String::new());result.set(None);consent.set(String::new());network.set(false);
                spawn(async move {
                    match script::review_desktop_hook(&json!({"action":"select","hook":selected})).await {
                        Ok(value) if value!=Value::Null=>result.set(Some((selected,value))),Ok(_)=>{},Err(why)=>error.set(why),
                    }
                    busy.set(false);
                });
            },"Select files and inspect capabilities…"}
            if let Some(current)=current {
                CodeBlock {text:serde_json::to_string_pretty(&current).unwrap_or_default(),language:"json",label:"Copy hook review"}
                if stage=="inspected" {
                    ToggleField {label:"Permit the manifest's declared HTTPS reads",checked:network(),disabled:busy(),onchange:move|allow|{network.set(allow);consent.set(String::new());}}
                }
                if stage=="evaluated" && !applicable {p {role:"alert","Hook findings include failures. These proposals cannot be applied."}}
                if stage=="inspected" || stage=="evaluated" {
                    p {if stage=="inspected" {"Review the exact script identity, filesystem roots and network hosts above. Evaluation may perform permitted reads; cancelling cannot undo completed network reads."}else{"Review every before/after proposal above. Applying replaces only those files, refuses changed sources or destinations, and uses the existing workflow transaction. Inspect files after a failed or cancelled apply; rollback may be incomplete."}}
                    ToggleField {label:consent_label,checked:consent()==key,disabled:busy()||(stage=="evaluated"&&!applicable),onchange:{let key=key.clone();move|allow|consent.set(if allow{key.clone()}else{String::new()})}}
                    button {disabled:busy()||id.is_none()||consent()!=key||(stage=="evaluated"&&!applicable),onclick:{let stage=stage.clone();let key=key.clone();move |_|{
                        if consent()==key {if let Some(id)=id {
                            let selected=hook();let request=if stage=="inspected"{json!({"action":"evaluate","id":id,"consent":true,"network":network()})}else{json!({"action":"apply","id":id,"consent":true})};
                            busy.set(true);consent.set(String::new());error.set(String::new());result.set(None);
                            spawn(async move {
                                match script::review_desktop_hook(&request).await {Ok(value)=>result.set(Some((selected,value))),Err(why)=>error.set(why)}
                                busy.set(false);
                            });
                        }}
                    }},if stage=="inspected"{"Evaluate and preview changes"}else{"Apply reviewed changes"}}
                    button {disabled:busy(),onclick:move |_|{result.set(None);consent.set(String::new());spawn(async move{let _=script::review_desktop_hook(&json!({"action":"discard"})).await;});},"Discard review"}
                }
            }
            if busy(){p {role:"status","Processing hook operation…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel hook operation"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
