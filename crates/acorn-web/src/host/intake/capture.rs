//! Explicit read-only remote capture followed by exact local queue admission.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Capture() -> Element {
    let mut origin = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut kind = use_signal(|| "jsonl".to_string());
    let mut after = use_signal(String::new);
    let mut before = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut selected = use_signal(Vec::<String>::new);
    let mut review = use_signal(|| None::<(String, Value)>);
    let mut result = use_signal(|| None::<String>);
    let source = json!({"origin":origin(),"kind":kind(),"after":after(),"before":before()});
    let identity = json!([source, profile()]).to_string();
    let current = review().filter(|(key, _)| key == &identity);
    let approval = json!([current, selected()]).to_string();
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon{name:"download"}"Remote intake"}}
            p {"Capture one configured inbox or a bounded note window, review the items, then admit your selection to the local operation queue. These actions do not start workers, deliver callbacks or change GitLab. A worker already watching the queue may process newly admitted items."}
            label {"GitLab origin" input {r#type:"url",placeholder:"https://code.ornl.gov",value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(String::new());}}}
            label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(String::new());}}}
            ChoiceField {label:"Intake source",value:kind(),disabled:busy(),width:130,widths:Vec::new(),
                choices:vec![("jsonl".into(),"JSONL inbox".into(),"Capture the configured JSONL inbox"),("notes".into(),"MR notes".into(),"Capture a bounded merge-request note window")],
                onchange:move|value:String|{kind.set(value);consent.set(String::new());}}
            if kind()=="notes" {
                label {"After" input {r#type:"date",value:after(),disabled:busy(),oninput:move|e|{after.set(e.value());consent.set(String::new());}}}
                label {"Before" input {r#type:"date",value:before(),disabled:busy(),oninput:move|e|{before.set(e.value());consent.set(String::new());}}}
                p {"Choose a window of at most 31 days. Captures exceeding 500 events are refused; narrow the dates and try again."}
            }
            button {disabled:busy()||origin().is_empty()||profile().is_empty(),onclick:{let identity=identity.clone();let source=source.clone();move |_| {
                busy.set(true);error.set(String::new());consent.set(String::new());selected.set(Vec::new());review.set(None);result.set(None);
                let identity=identity.clone();let request=json!({"action":"select","source":source,"profile":profile()});
                spawn(async move {match script::desktop_reviewed_intake(&request).await {
                    Ok(value) if !value.is_null()=>review.set(Some((identity,value))),Ok(_)=>{},Err(why)=>error.set(why),
                }busy.set(false);});
            }},"Select configuration and database…"}
            if review().is_some()&&current.is_none(){p {role:"status","Source settings changed. Select and inspect the source again."}}
            if let Some((key,value))=&current {
                if value.pointer("/view/captured").and_then(Value::as_bool)==Some(false) {
                    h3 { class: "section-heading", Icon { name: "eye" } "Source preview" }
                    CodeBlock {text:serde_json::to_string_pretty(value.pointer("/view/review/source").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy source details"}
                    p {"Inspection stays offline. Capture reads the displayed source using the protected GitLab credential. Nothing is admitted yet."}
                    ToggleField {label:"Fetch this source from GitLab",checked:consent()==approval,disabled:busy(),onchange:{let approval=approval.clone();move|enabled:bool|consent.set(if enabled{approval.clone()}else{String::new()})}}
                    button {disabled:busy()||consent()!=approval,onclick:{let id=value.get("id").and_then(Value::as_u64);let key=key.clone();let approval=approval.clone();move |_| {
                        if consent()==approval {if let Some(id)=id {
                            busy.set(true);error.set(String::new());consent.set(String::new());review.set(None);let key=key.clone();
                            spawn(async move {match script::desktop_reviewed_intake(&json!({"action":"capture","id":id,"consent":true})).await {
                                Ok(value)=>review.set(Some((key,value))),Err(why)=>error.set(why),
                            }busy.set(false);});
                        }}
                    }},"Capture source"}
                } else if let Some(records)=value.pointer("/view/review/records").and_then(Value::as_array) {
                    h3 { class: "section-heading", Icon { name: "list" } "Captured items" }
                    p {"{records.len()} items captured. Select the items to queue. Captures expire after 15 minutes; changed configuration or database identity requires a new capture."}
                    for record in records {
                        if let Some(id)=record.get("id").and_then(Value::as_str) {
                            label {class:"checkbox-row",
                                input {r#type:"checkbox",disabled:busy()||!record.get("disabled_reason").is_some_and(Value::is_null),checked:selected().iter().any(|item|item==id),onchange:{let id=id.to_string();move|event:Event<FormData>| {
                                    let mut next=selected();next.retain(|item|item!=&id);if event.checked(){next.push(id.clone());}selected.set(next);consent.set(String::new());
                                }}}
                                span {{record.get("label").and_then(Value::as_str).unwrap_or(id)}}
                                if let Some(reason)=record.get("disabled_reason").and_then(Value::as_str){span {"{reason}"}}
                            }
                        }
                    }
                    details {summary {Icon { name: "download" } "Source revisions and content digests"}CodeBlock {text:serde_json::to_string_pretty(value.pointer("/view/review").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy capture metadata"}}
                    ToggleField {label:"Admit these exact items to the selected local queue",checked:consent()==approval,disabled:busy()||selected().is_empty(),onchange:{let approval=approval.clone();move|enabled:bool|consent.set(if enabled{approval.clone()}else{String::new()})}}
                    button {disabled:busy()||selected().is_empty()||consent()!=approval,onclick:{let id=value.get("id").and_then(Value::as_u64);let approval=approval.clone();move |_| {
                        if consent()==approval {if let Some(id)=id {
                            let ids=selected();busy.set(true);error.set(String::new());consent.set(String::new());review.set(None);
                            spawn(async move {match script::desktop_reviewed_intake(&json!({"action":"admit","id":id,"ids":ids,"consent":true})).await {
                                Ok(value)=>result.set(Some(serde_json::to_string_pretty(&value).unwrap_or_default())),Err(why)=>error.set(why),
                            }busy.set(false);});
                        }}
                    }},"Admit selected items"}
                }
            }
            if current.is_some(){button {disabled:busy(),onclick:move |_| {
                review.set(None);selected.set(Vec::new());consent.set(String::new());
                spawn(async move {if let Err(why)=script::desktop_reviewed_intake(&json!({"action":"discard"})).await {error.set(why);}});
            },"Discard capture"}}
            if busy(){p {role:"status","Processing remote intake…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel"}}
            if let Some(text)=result(){
                p {"Completed admissions remain queued. Uncertain receipts require queue inspection before retrying. Admission does not run queued work."}
                CodeBlock {text:text.clone(),language:"json",label:"Copy intake receipts"}
                button {onclick:move |_|script::download_result(&text,"intake-receipts.json","application/json"),"Save receipts…"}
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
