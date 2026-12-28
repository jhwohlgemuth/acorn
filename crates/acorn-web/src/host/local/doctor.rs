//! Review one registered host repair and require its exact plan digest on apply.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Repairs() -> Element {
    let mut busy = use_signal(|| false);
    let mut plans = use_signal(|| None::<Vec<Value>>);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "filecheck" } "Review diagnostic repairs"}
            p {Abbreviated { text: "Inspect ACORN's registered prerequisite repairs without applying them. A repair may install software or use the network. Review its commands and effects, then authorize one repair. ACORN checks the plan again before running it." }}
            button {disabled:busy(),onclick:move |_|{
                busy.set(true);plans.set(None);consent.set(String::new());error.set(String::new());message.set(String::new());
                spawn(async move {match script::run_desktop_local(&json!({"kind":"doctorplan"})).await{
                    Ok(value)=>match value.get("plans").and_then(Value::as_array){Some(values)=>plans.set(Some(values.clone())),None=>error.set("The companion returned an incomplete repair preview".into())},
                    Err(why)=>error.set(why),
                }busy.set(false);});
            },"Preview host repairs"}
            if let Some(values)=plans(){
                if values.is_empty(){p {role:"status","No registered host repairs are currently proposed. Use the diagnostic report for manual prerequisites."}}
                for value in values {
                    if let (Some(id),Some(sha))=(value.get("id").and_then(Value::as_str),value.get("sha256").and_then(Value::as_str)) {
                        details {key:"{id}-{sha}",open:true,
                            summary {Icon { name: "filecheck" } {value.pointer("/review/fix/summary").and_then(Value::as_str).unwrap_or("Registered host repair")}}
                            CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy host repair plan"}
                            ToggleField {label:"Authorize these host and network effects",checked:consent()==sha,disabled:busy(),onchange:{let sha=sha.to_string();move |allow:bool|consent.set(if allow{sha.clone()}else{String::new()})}}
                            button {disabled:busy()||consent()!=sha,onclick:{let id=id.to_string();let sha=sha.to_string();move |_|{
                                let request=json!({"kind":"doctorfix","id":id,"sha256":sha,"consent":true});busy.set(true);error.set(String::new());message.set(String::new());consent.set(String::new());plans.set(None);
                                spawn(async move {match script::run_desktop_local(&request).await{Ok(value)=>message.set(value.get("message").and_then(Value::as_str).unwrap_or_default().to_string()),Err(why)=>error.set(why)}busy.set(false);});
                            }},"Apply reviewed repair"}
                        }
                    }
                }
            }
            p {"Cancellation stops the request but does not uninstall completed packages or undo downloads. Refresh the preview after any repair, cancellation or host change."}
            if busy(){p {role:"status","Processing diagnostic repair…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel repair request"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
