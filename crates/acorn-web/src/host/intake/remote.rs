//! Retrieval of an admitted GitLab submission's exact branch diff and receipt.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn RemoteReview() -> Element {
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut profile = use_signal(|| "default".to_string());
    let mut submission = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut review = use_signal(|| None::<(String, Value)>);
    let request = json!({"origin":origin(),"profile":profile(),"submission_id":submission()});
    let identity = request.to_string();
    let current = review().filter(|(key, _)| key == &identity);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "download" } "Remote intake review"}
            p {"Retrieve a durably admitted submission's current GitLab branch diff and receipt. Select its original ACRE configuration and existing operation database. This uses a submission UUID, not a local batch digest."}
            label {"GitLab origin" input {value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(String::new());}}}
            label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(String::new());}}}
            label {"Submission UUID" input {value:submission(),disabled:busy(),maxlength:"36",oninput:move|e|{submission.set(e.value());consent.set(String::new());}}}
            p {Abbreviated { text: "ACORN uses the saved GitLab credential for this exact origin/profile. Opening the selected database may initialize queue schema metadata. The operation does not update a branch, merge, apply a project index or deliver callbacks. Limits: 256 KiB configuration, 1 MiB diff, 64 KiB receipt and two minutes." }}
            ToggleField {label:"Allow GitLab review retrieval and access to the selected operation database",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
            button {disabled:busy()||consent()!=identity,onclick:{let request=request.clone();let identity=identity.clone();move |_|{
                let request=request.clone();let identity=identity.clone();busy.set(true);error.set(String::new());message.set(String::new());review.set(None);consent.set(String::new());
                spawn(async move{match script::desktop_export_intake_review(&request).await{
                    Ok(Some(value))=>review.set(Some((identity,value))),Ok(None)=>message.set("Intake source selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            }},"Select configuration/database and retrieve…"}
            if review().is_some()&&current.is_none(){p {role:"status","Source settings changed. Retrieve the review again."}}
            if let Some((_,value))=current {
                p {{value.get("effects").and_then(Value::as_str).unwrap_or_default()}}
                if let Some(diff)=value.get("diff").and_then(Value::as_str){
                    CodeBlock {text:diff.to_string(),language:"diff",label:"Copy intake review diff"}
                    button {disabled:busy(),onclick:{let diff=diff.to_string();move |_|script::download_result(&diff,"intake-review.diff","text/plain")},"Save diff…"}
                }
                if let Some(receipt)=value.get("receipt"){
                    CodeBlock {text:serde_json::to_string_pretty(receipt).unwrap_or_default(),language:"json",label:"Copy intake review receipt"}
                    button {disabled:busy(),onclick:{let text=serde_json::to_string_pretty(receipt).unwrap_or_default();move |_|script::download_result(&text,"intake-review.receipt.json","application/json")},"Save receipt…"}
                }
                p {"Keep both files together. The receipt binds this diff to its source, project and exact base/head revisions; retrieve again after branch changes."}
            }
            if busy(){p {role:"status","Retrieving intake review…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel review request"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
#[component]
pub(super) fn RemoteStage(
    mut batch: Signal<String>,
    mut report: Signal<Option<(String, Value)>>,
    mut busy: Signal<bool>,
    mut review_consent: Signal<String>,
) -> Element {
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut profile = use_signal(|| "default".to_string());
    let mut project = use_signal(String::new);
    let mut revision = use_signal(String::new);
    let mut file = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let request = json!({"origin":origin(),"profile":profile(),"project":project(),"revision":revision(),"file":file()});
    let identity = request.to_string();
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "download" } "Stage from GitLab"}
            p {"Capture one JSONL file at an exact commit, then stage its entries for local review. The selected ACRE configuration must route to local project indexes. Snapshot and provenance files remain beside it for later offline application."}
            label {"GitLab origin" input {value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(String::new());}}}
            label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(String::new());}}}
            label {"Repository" input {value:project(),disabled:busy(),maxlength:"1024",placeholder:"namespace/project",oninput:move|e|{project.set(e.value());consent.set(String::new());}}}
            label {"Commit" input {value:revision(),disabled:busy(),maxlength:"64",placeholder:"Full commit SHA",oninput:move|e|{revision.set(e.value());consent.set(String::new());}}}
            label {"JSONL path" input {value:file(),disabled:busy(),maxlength:"1024",placeholder:"intake/logbook.jsonl",oninput:move|e|{file.set(e.value());consent.set(String::new());}}}
            p {"Limits: 10 MiB source, 64 KiB records and two minutes for capture/staging. No remote branch updates, index application or callbacks occur. Cancellation can leave captured sources or review records; retain them for inspection."}
            ToggleField {label:"Retrieve this source and create local snapshot/review records",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
            button {disabled:busy()||consent()!=identity,onclick:{let request=request.clone();move |_|{
                let request=request.clone();busy.set(true);error.set(String::new());message.set(String::new());consent.set(String::new());review_consent.set(String::new());report.set(None);
                spawn(async move{match script::desktop_stage_remote_intake(&request).await{
                    Ok(Some(value))=>match value.get("batch_id").and_then(Value::as_str){
                        Some(id)=>{let id=id.to_string();batch.set(id.clone());report.set(Some((id,value)));message.set("Source captured. Review the batch below before applying.".into());},
                        None=>error.set("Staged batch has no ID".into()),
                    },Ok(None)=>message.set("Configuration selection cancelled.".into()),Err(why)=>error.set(why),
                }busy.set(false);});
            }},"Select configuration and stage…"}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
