//! Frozen local report review and separately confirmed GitLab package publication.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use acorn_web::session::Workspace;
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Reports() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut project = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut package = use_signal(|| "acorn-reports".to_string());
    let mut project_id = use_signal(String::new);
    let mut commit = use_signal(String::new);
    let mut pipeline = use_signal(String::new);
    let mut job = use_signal(String::new);
    let mut from = use_signal(String::new);
    let mut through = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut consent = use_signal(|| false);
    let mut prepared = use_signal(Vec::<Value>::new);
    let mut receipts = use_signal(BTreeMap::<u64, Value>::new);
    let mut cancelled = use_signal(|| false);
    let mut loaded = use_signal(|| false);
    use_future(move || async move {
        match script::desktop_list_reports().await {
            | Ok(values) => {
                receipts.set(
                    values
                        .iter()
                        .filter_map(|value| {
                            value
                                .get("id")
                                .and_then(Value::as_u64)
                                .zip(value.get("receipt").filter(|receipt| !receipt.is_null()).cloned())
                        })
                        .collect(),
                );
                prepared.set(values);
            }
            | Err(why) => error.set(why),
        }
        loaded.set(true);
    });
    let request = json!({"content":selected.as_ref().map(|file|&*file.content).unwrap_or_default(),"commit":commit(),"origin":origin(),"project":project().parse::<u64>().unwrap_or_default(),"profile":profile(),"package":package(),"project_id":project_id(),"pipeline_id":pipeline().parse::<u64>().unwrap_or_default(),"job_id":job().parse::<u64>().unwrap_or_default(),"from":if from().is_empty(){None}else{Some(from())},"through":through()});
    let pending = prepared()
        .iter()
        .filter_map(|value| {
            value
                .get("id")
                .and_then(Value::as_u64)
                .zip(value.pointer("/review/sha256").and_then(Value::as_str))
                .filter(|(id, _)| !receipts.read().contains_key(id))
                .map(|(id, sha)| (id, sha.to_string()))
        })
        .collect::<Vec<_>>();
    rsx! {
        section {class:"card",
            h2 {class:"section-heading",Icon{name:"upload"}"Publish reports"}
            p {"Prepare each selected JSON activity with its own source identity and destination, then review and publish the queued reports together. Preparation is offline. Empty windows produce a no-change manifest without a PDF; other windows need Chromium."}
            p {if let Some(file)=&selected {"Source: {file.path}"}else{"Select a JSON research activity above."}}
            details {class:"settings-section",open:true,
                summary {"Settings for next report"}
                label {"GitLab origin" input {value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(false);}}}
                label {"GitLab project ID" input {value:project(),disabled:busy(),inputmode:"numeric",maxlength:"20",oninput:move|e|{project.set(e.value());consent.set(false);}}}
                label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(false);}}}
                label {"Package" input {value:package(),disabled:busy(),maxlength:"64",oninput:move|e|{package.set(e.value());consent.set(false);}}}
                label {"Report project" input {value:project_id(),disabled:busy(),maxlength:"64",oninput:move|e|{project_id.set(e.value());consent.set(false);}}}
                label {"Source commit" input {value:commit(),disabled:busy(),maxlength:"40",placeholder:"Full 40-character commit",oninput:move|e|{commit.set(e.value());consent.set(false);}}}
                label {"Pipeline ID" input {value:pipeline(),disabled:busy(),inputmode:"numeric",maxlength:"20",oninput:move|e|{pipeline.set(e.value());consent.set(false);}}}
                label {"Job ID" input {value:job(),disabled:busy(),inputmode:"numeric",maxlength:"20",oninput:move|e|{job.set(e.value());consent.set(false);}}}
                label {"From (inclusive)" input {value:from(),disabled:busy(),maxlength:"64",placeholder:"RFC3339 timestamp, or blank for full history",oninput:move|e|{from.set(e.value());consent.set(false);}}}
                label {"Through (exclusive)" input {value:through(),disabled:busy(),maxlength:"64",placeholder:"2026-12-01T00:00:00Z",oninput:move|e|{through.set(e.value());consent.set(false);}}}
                p {Abbreviated { text: "Use the real pipeline and job identifiers associated with this source. ACORN records the supplied identifiers but does not verify their relationship to the local snapshot. Save a GitLab credential for this exact origin/profile before publishing. Publication sends the PDF and manifest only; it sends no callbacks. The queue holds up to 500 reports, 2 MiB of source JSON and 8 MiB of PDFs. Changing these settings does not alter queued reports. Disable duplicate Generic package files in the GitLab group settings to protect against concurrent publishers." }}
            }
            button {disabled:busy()||!loaded()||selected.is_none(),onclick:{let request=request.clone();move |_|{
                let request=request.clone();busy.set(true);error.set(String::new());message.set(String::new());consent.set(false);cancelled.set(false);
                spawn(async move {match script::desktop_prepare_report(&request).await {Ok(value)=>prepared.write().push(value),Err(why)=>error.set(why)}busy.set(false);});
            }},"Prepare and add report"}
            if !prepared().is_empty(){
                h3 {"Review queue ({prepared().len()})"}
                p {"Queued sources are frozen snapshots. To change one, discard it and prepare it again. Queued reports survive page navigation for this app session."}
            }
            for value in prepared(){
                if let Some(id)=value.get("id").and_then(Value::as_u64){
                    article {key:"{id}",class:"card",
                        h4 {{value.pointer("/review/manifest/projectId").and_then(Value::as_str).unwrap_or("Report")}}
                        p {"Destination: "code {{value.pointer("/review/manifest/authenticatedUrl").and_then(Value::as_str).unwrap_or_default()}}}
                        if value.pointer("/review/has_pdf").and_then(Value::as_bool)==Some(true){
                            p {"PDF: "{value.pointer("/review/pdf_bytes").and_then(Value::as_u64).unwrap_or_default().to_string()}" bytes"}
                            button {disabled:busy(),onclick:move |_|{busy.set(true);error.set(String::new());spawn(async move{match script::desktop_save_report(id).await{Ok(true)=>message.set("Prepared PDF saved. The retained bytes remain available for publication.".into()),Ok(false)=>message.set("Save cancelled.".into()),Err(why)=>error.set(why)}busy.set(false);});},"Save PDF for review…"}
                        }else{p {"No changes in this window. Only the manifest will be published."}}
                        details {summary {"Source, checksum and planned manifest"}p {"Manifest status describes the intended publication; it is not a publication receipt."}CodeBlock {text:serde_json::to_string_pretty(value.get("review").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy report review"}}
                        if let Some(text)=value.pointer("/review/manifest_json").and_then(Value::as_str){
                            button {disabled:busy(),onclick:{let text=text.to_string();move |_|script::download_result(&text,&format!("report-{id}-manifest.json"),"application/json")},"Save manifest…"}
                        }
                        if let Some(receipt)=receipts.read().get(&id){
                            p {role:"status","Published."}
                            CodeBlock {text:serde_json::to_string_pretty(receipt).unwrap_or_default(),language:"json",label:"Copy publication receipt"}
                        }
                        button {disabled:busy(),onclick:move |_|{busy.set(true);consent.set(false);spawn(async move{match script::desktop_discard_report(id).await{Ok(())=>{prepared.write().retain(|value|value.get("id").and_then(Value::as_u64)!=Some(id));message.set("Prepared report discarded. Existing remote publications are unchanged.".into());},Err(why)=>error.set(why)}busy.set(false);});},"Discard report"}
                    }
                }
            }
            if !pending.is_empty(){
                ToggleField {label:"Publish all pending reports to their displayed destinations",checked:consent(),disabled:busy(),onchange:move|allow:bool|consent.set(allow)}
                button {disabled:busy()||!consent(),onclick:move |_|{
                    let pending=pending.clone();busy.set(true);error.set(String::new());message.set(String::new());consent.set(false);cancelled.set(false);
                    spawn(async move{
                        let mut completed=0;
                        let mut failed=false;
                        for (id,sha) in pending {
                            if !failed&&!cancelled(){
                                match script::desktop_publish_report(id,&sha).await{
                                    Ok(receipt)=>{receipts.write().insert(id,receipt);completed+=1;},
                                    Err(why)=>{error.set(format!("Stopped at report {id}: {why}"));failed=true;},
                                }
                            }
                        }
                        message.set(format!("{completed} report(s) published in this attempt. {}",if cancelled(){"Cancelled; remaining reports were not started."}else if failed{"Remaining reports were not started."}else{"Completed."}));
                        busy.set(false);
                    });
                },"Publish reviewed reports"}
            }
            if busy(){p {role:"status","Processing reports…"}button {onclick:move |_|{cancelled.set(true);script::cancel_desktop_ask();},"Cancel report request"}}
            p {"Cancellation cannot undo completed uploads. Publication stops on the first failure; keep the queue to retry pending reports with the same bytes after inspecting any partial upload. The queue and publication receipts remain available for this app session. Pending reports require fresh consent after navigation, and matching remote bytes are reused on retry."}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
