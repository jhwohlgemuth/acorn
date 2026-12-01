//! A separate exact review for local candidate database writes.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Admission(draft: Value) -> Element {
    let mut busy = use_signal(|| false);
    let mut review = use_signal(|| None::<(Value, Value)>);
    let mut accepted = use_signal(|| None::<u64>);
    let mut error = use_signal(String::new);
    let mut receipt = use_signal(|| None::<Value>);
    let current = review().filter(|(source, _)| source == &draft).map(|(_, value)| value);
    let id = current.as_ref().and_then(|value| value.get("id")).and_then(Value::as_u64);
    let ambiguous = current.as_ref().and_then(|value| value.pointer("/review/action")).and_then(Value::as_str) == Some("ambiguous");
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "database" } "Admit to candidate database"}
            p {"Choose an existing SQLite database and review the proposed record first. This stores a partial research candidate, not a validated index entry. Existing scalar values are retained on conflict; the receipt and provenance record the conflict. No network, worker or callback runs."}
            button {disabled:busy(),onclick:move |_| {
                let draft=draft.clone();busy.set(true);review.set(None);accepted.set(None);error.set(String::new());receipt.set(None);
                spawn(async move {
                    match script::review_desktop_candidate(&json!({"draft":draft,"id":null,"consent":false})).await {
                        Ok(value) if value!=Value::Null=>review.set(Some((draft,value))),
                        Ok(_)=>{},Err(why)=>error.set(why),
                    }
                    busy.set(false);
                });
            },"Choose database and preview"}
            if let Some(current)=current {
                CodeBlock {text:serde_json::to_string_pretty(&current).unwrap_or_default(),language:"json",label:"Copy candidate admission preview"}
                if ambiguous {p {role:"alert","Multiple records match these identities. Resolve the ambiguity before admission."}}
                ToggleField {label:"Accept this exact database change",checked:id.is_some()&&accepted()==id,disabled:busy()||ambiguous,onchange:move|allow|accepted.set(if allow{id}else{None})}
                button {disabled:busy()||ambiguous||id.is_none()||accepted()!=id,onclick:move |_| {
                    if let Some(id)=id.filter(|id|accepted()==Some(*id)) {
                        busy.set(true);accepted.set(None);review.set(None);error.set(String::new());
                        spawn(async move {
                            match script::review_desktop_candidate(&json!({"draft":null,"id":id,"consent":true})).await {
                                Ok(value)=>receipt.set(Some(value)),Err(why)=>error.set(why),
                            }
                            busy.set(false);
                        });
                    }
                },"Admit reviewed candidate"}
            }
            if busy(){p {role:"status","Processing candidate review…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel candidate operation"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if let Some(value)=receipt(){CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy candidate admission receipt"}}
        }
    }
}
