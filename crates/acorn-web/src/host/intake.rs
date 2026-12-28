//! Offline native-selected document intake without provider resolution or persistence.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

mod capture;
mod delivery;
mod drafts;
mod gather;
mod graduation;
mod remote;
mod resolve;
mod search;

#[component]
fn BatchInspection() -> Element {
    let mut consent = use_signal(String::new);
    let mut staging_consent = use_signal(|| false);
    let mut batch = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut report = use_signal(|| None::<(String, Value)>);
    let valid = batch().len() == 64 && batch().bytes().all(|byte| byte.is_ascii_hexdigit());
    rsx! {
        details {class:"settings-section",
            summary {Icon {name:"filecheck"}"Stage and review intake batch"}
            p {"Select an ACRE configuration and an existing JSONL file to stage local review records. This leaves project indexes unchanged. Keep both original files available until applying. Limits: 256 KiB configuration, 10 MiB source and two minutes per operation."}
            ToggleField {label:"Create local review records beside the selected configuration", checked:staging_consent(), disabled:busy(), onchange:move|value:bool|staging_consent.set(value)}
            button {disabled:busy()||!staging_consent(),onclick:move |_|{
                staging_consent.set(false);consent.set(String::new());busy.set(true);error.set(String::new());message.set(String::new());report.set(None);
                spawn(async move{match script::desktop_stage_intake().await {
                    Ok(Some(value))=>match value.get("batch_id").and_then(Value::as_str){
                        Some(id)=>{let id=id.to_string();batch.set(id.clone());report.set(Some((id,value)));},
                        None=>error.set("Staged batch has no ID".into()),
                    },
                    Ok(None)=>message.set("Intake selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            },"Select files and stage…"}
            p {Abbreviated { text: "Review a batch previously staged by ACORN, including source-line outcomes, project routes, proposed diffs and stale/partial/completed state. Select its original ACRE configuration. Inspection stays offline and does not apply changes or send callbacks." }}
            remote::RemoteStage {batch, report, busy, review_consent:consent}
            label {"Batch ID" input {value:batch(),disabled:busy(),maxlength:"64",placeholder:"64-character batch digest",oninput:move|event|{batch.set(event.value());message.set(String::new());consent.set(String::new());}}}
            button {disabled:busy()||!valid,onclick:move |_|{
                let id=batch();consent.set(String::new());busy.set(true);error.set(String::new());message.set(String::new());report.set(None);
                spawn(async move{match script::desktop_inspect_intake(&id).await{
                    Ok(Some(value))=>report.set(Some((id,value))),Ok(None)=>message.set("Configuration selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            },"Select configuration and inspect…"}
            if let Some((id,value))=report(){
                if id==batch(){
                    p {{value.get("effects").and_then(Value::as_str).unwrap_or_default()}}
                    if let Some(text)=value.get("report").and_then(Value::as_str){
                        CodeBlock{text:text.to_string(),language:"diff",label:"Copy intake inspection"}
                        button{disabled:busy(),onclick:{let text=text.to_string();move |_|script::download_result(&text,"intake-inspection.txt","text/plain")},"Save inspection…"}
                    }
                    if let (Some(generation),Some(sha))=(value.get("id").and_then(Value::as_u64),value.get("sha256").and_then(Value::as_str)) {
                        p {"Applying writes the displayed local project changes and batch receipts. A later failure or cancellation can leave earlier projects applied; inspect again before retrying. This action sends no callbacks."}
                        ToggleField {label:"Apply these reviewed local project changes",checked:consent()==sha,disabled:busy(),onchange:{let sha=sha.to_string();move|allow:bool|consent.set(if allow{sha.clone()}else{String::new()})}}
                        button {disabled:busy()||consent()!=sha,onclick:{let sha=sha.to_string();move |_|{let sha=sha.clone();busy.set(true);error.set(String::new());message.set(String::new());consent.set(String::new());report.set(None);spawn(async move{match script::desktop_apply_intake(generation,&sha).await{Ok(value)=>message.set(value.get("message").and_then(Value::as_str).unwrap_or_default().to_string()),Err(why)=>error.set(why)}busy.set(false);});}},"Apply reviewed batch"}
                    }
                }else{p {role:"status","Batch ID changed. Inspect again to refresh the report."}}
            }
            if busy(){p {role:"status","Processing local intake batch…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel intake request"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
#[component]
pub(super) fn FolderIntake() -> Element {
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut report = use_signal(|| None::<String>);
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "folder-open" } "Document intake" } }
            p { "Gather persistent identifiers from a selected folder using the CLI's document readers. This uses a private snapshot, stays offline, and does not resolve identifiers, enrich metadata or save candidates to the database. Review and save the JSON report when ready." }
            p { "Limits: 500 regular files, 2 MiB each, 32 MiB total, 20 path components and two minutes. Linked, unreadable or excluded entries stop preparation. The report includes document-loading failures. For text already in the workspace, use Discover." }
            button { disabled: busy(), onclick: move |_| {
                busy.set(true); error.set(String::new()); message.set(String::new()); report.set(None);
                spawn(async move {
                    match script::run_desktop_folder_checks(&json!({"kind":"gather"})).await {
                        Ok(Value::Null) => message.set("Folder selection cancelled.".into()),
                        Ok(value) => match serde_json::to_string_pretty(&value) {
                            Ok(text) => report.set(Some(text)),
                            Err(_) => error.set("Cannot display the gather report".into()),
                        },
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }, "Gather identifiers from folder" }
            if let Some(text) = report() {
                if let Ok(value)=serde_json::from_str::<Value>(&text){drafts::Drafts {report:value}}
                p { "This report describes the captured folder snapshot. Gather again after changing its files." }
                CodeBlock { text: text.clone(), language: "json", label: "Copy gather report" }
                button { disabled: busy(), onclick: move |_| script::download_result(&text, "gather-report.json", "application/json"), "Save gather report…" }
            }
            if busy() { p { role: "status", "Gathering identifiers…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel gathering" } }
            gather::RemoteGather {}
            search::Search {}
            resolve::ResolveIdentifiers { report:report().and_then(|text|serde_json::from_str::<Value>(&text).ok()) }
            BatchInspection {}
            graduation::Graduation {}
            remote::RemoteReview {}
            capture::Capture {}
            delivery::Delivery {}
            if !error().is_empty() { p { role: "alert", "{error}" } }
            if !message().is_empty() { p { role: "status", "{message}" } }
        }
    }
}
