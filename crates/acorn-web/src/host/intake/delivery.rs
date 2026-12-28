//! Redacted callback selection and separately confirmed exact delivery.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Delivery() -> Element {
    let mut origin = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut selected = use_signal(Vec::<String>::new);
    let mut review = use_signal(|| None::<(String, Value)>);
    let mut result = use_signal(|| None::<String>);
    let scope = json!({"kind":"callback","origin":origin(),"profile":profile()});
    let identity = scope.to_string();
    let current = review().filter(|(key, _)| key == &identity);
    let approval = json!({"review":current,"selected":selected()}).to_string();
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon{name:"upload"}"Callback delivery"}}
            p {"Review ready callbacks from an existing operation database, select the exact items, then confirm Send. Preview stays offline and does not initialize, poll or claim work. Up to 64 ready callbacks can be reviewed."}
            p {"Save the complete HTTPS callback URL as a Callback URL credential in Protected credentials. Enter its origin and profile here. URL paths, authentication queries and full payloads stay native; preview shows destination origins, identity summaries and exact digests."}
            label {"Callback origin" input {r#type:"url",placeholder:"https://callback.example",value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(String::new());}}}
            label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(String::new());}}}
            button {disabled:busy()||origin().is_empty()||profile().is_empty(),onclick:{let identity=identity.clone();let scope=scope.clone();move |_| {
                busy.set(true);error.set(String::new());consent.set(String::new());selected.set(Vec::new());
                let identity=identity.clone();let scope=scope.clone();
                spawn(async move {match script::desktop_preview_delivery(&scope).await {
                    Ok(Some(value))=>{review.set(Some((identity,value)));result.set(None);},
                    Ok(None)=>{},Err(why)=>error.set(why),
                }busy.set(false);});
            }},"Select configuration and database…"}
            if review().is_some()&&current.is_none(){p {role:"status","Credential settings changed. Preview again before sending."}}
            if let Some((_,value))=&current {
                if let Some(records)=value.pointer("/review/plan/records").and_then(Value::as_array) {
                    if records.is_empty(){p {"No eligible callbacks are ready."}}
                    for record in records {
                        if let Some(id)=record.pointer("/snapshot/key").and_then(Value::as_str) {
                            label {class:"checkbox-row",
                                input {r#type:"checkbox",disabled:busy(),checked:selected().iter().any(|item|item==id),onchange:{let id=id.to_string();move|event:Event<FormData>| {
                                    let mut next=selected();next.retain(|item|item!=&id);if event.checked(){next.push(id.clone());}selected.set(next);consent.set(String::new());
                                }}}
                                span {"{id}"}
                                span {{record.get("origin").and_then(Value::as_str).unwrap_or_default()}}
                            }
                        }
                    }
                    details {summary {Icon { name: "upload" } "Payload identities, destination digests and queue revisions"}CodeBlock{text:serde_json::to_string_pretty(value.get("review").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy callback review"}}
                }
                p {Abbreviated { text: "Send processes only the selected IDs in order and stops at the first failure. A changed record, destination or configuration requires a new preview. Completed POSTs cannot be undone; a timeout may leave a durable receipt or an in-flight attempt. After interruption, ACORN attempts an offline receipt refresh. In-flight attempts remain uncertain; inspect the queue before retrying." }}
                ToggleField {label:"Send these exact callbacks to the displayed destinations",checked:consent()==approval,disabled:busy()||selected().is_empty(),onchange:{let approval=approval.clone();move|enabled:bool|consent.set(if enabled{approval.clone()}else{String::new()})}}
                button {disabled:busy()||selected().is_empty()||consent()!=approval,onclick:{let id=value.get("id").and_then(Value::as_u64);let approval=approval.clone();move |_| {
                    if consent()!=approval {error.set("Confirm this exact callback selection first.".into());}
                    else if let Some(id)=id {
                        let ids=selected();busy.set(true);error.set(String::new());consent.set(String::new());review.set(None);result.set(None);
                        spawn(async move {match script::desktop_send_delivery(id,&ids).await {
                            Ok(value)=>result.set(Some(serde_json::to_string_pretty(&value).unwrap_or_default())),Err(why)=>error.set(why),
                        }busy.set(false);});
                    }
                }},"Send selected callbacks"}
            }
            if busy(){p {role:"status","Processing callback review…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel"}}
            if let Some(text)=result(){CodeBlock{text:text.clone(),language:"json",label:"Copy delivery receipts"}button {onclick:move |_|script::download_result(&text,"callback-receipts.json","application/json"),"Save receipts…"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
