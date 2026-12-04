//! Source-bound provider lookup preview with separately accepted copies.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Enrichment() -> Element {
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let mut providers = use_signal(|| vec!["ror".to_string()]);
    let mut openalex_profile = use_signal(|| "default".to_string());
    let mut orcid_profile = use_signal(|| "default".to_string());
    let mut consent = use_signal(String::new);
    let mut accepted = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let credentials_ready = (!providers().iter().any(|provider| provider == "openalex") || !openalex_profile().trim().is_empty())
        && (!providers().iter().any(|provider| provider == "orcid") || !orcid_profile().trim().is_empty());
    let profiles = json!({
        "openalex_profile":providers().iter().any(|provider|provider=="openalex").then_some(openalex_profile()),
        "orcid_profile":providers().iter().any(|provider|provider=="orcid").then_some(orcid_profile()),
    });
    let identity = json!({"source":selected,"providers":providers(),"profiles":profiles}).to_string();
    let current = result().filter(|(key, _)| key == &identity);
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon {name:"search"}"Enrich metadata"}}
            p {"Look up organization, software and citation metadata using selected providers. ACORN formats and enriches a private copy. Review the diff and diagnostics before adding or saving that copy."}
            p {if let Some(source)=&selected {"Source: {source.path}"}else{"Select a research activity first."}}
            fieldset {class:"skip-checks desktop-categories",disabled:busy(),legend {"Providers"}
                div {class:"skip-check-choices",
                    for (name,label) in [("citeas","CiteAs"),("openalex","OpenAlex"),("orcid","ORCID"),("osti","OSTI"),("ror","ROR")] {
                        button {r#type:"button","aria-pressed":providers().iter().any(|provider|provider==name),onclick:move |_|{
                            let present=providers().iter().any(|provider|provider==name);
                            let next=providers().into_iter().filter(|provider|provider!=name).chain((!present).then(||name.to_string())).collect();
                            providers.set(next);consent.set(String::new());accepted.set(String::new());
                        },"{label}"}
                    }
                }
            }
            if providers().iter().any(|provider|provider=="openalex") {
                p {"Save the OpenAlex API key as an Endpoint credential for https://api.openalex.org in Protected credentials."}
                label {"OpenAlex profile" input {value:openalex_profile(),maxlength:"64",disabled:busy(),oninput:move|event|{openalex_profile.set(event.value());consent.set(String::new());accepted.set(String::new());}}}
            }
            if providers().iter().any(|provider|provider=="orcid") {
                p {"Save the ORCID read-public access token as an Endpoint credential for https://pub.orcid.org in Protected credentials."}
                label {"ORCID profile" input {value:orcid_profile(),maxlength:"64",disabled:busy(),oninput:move|event|{orcid_profile.set(event.value());consent.set(String::new());accepted.set(String::new());}}}
            }
            p {class:"small muted","Lookups share identifiers and queries with the selected services and may update CLI caches and audit records. Public lookups may follow linked resources. OpenAlex and ORCID use only their displayed origins with protected bearer credentials; their requests refuse redirects. Credentials stay native. Configured scripts are not run."}
            ToggleField {label:"Allow these provider lookups and CLI cache/audit updates",checked:consent()==identity,disabled:busy()||!credentials_ready,onchange:{let identity=identity.clone();move|value:bool|consent.set(if value{identity.clone()}else{String::new()})}}
            button {disabled:busy()||!credentials_ready||selected.is_none()||providers().is_empty()||consent()!=identity,onclick:{let source=selected.clone();let identity=identity.clone();move |_|{
                if consent()!=identity {error.set("Confirm lookups for the current source and providers.".into());}
                else if let Some(source)=source.clone(){
                    let request=json!({"kind":"enrich","request":{"content":source.content,"format":MimeType::from(source.path.as_str()),"providers":providers(),"consent":true,"openalex_profile":providers().iter().any(|provider|provider=="openalex").then_some(openalex_profile()),"orcid_profile":providers().iter().any(|provider|provider=="orcid").then_some(orcid_profile())}});
                    let identity=identity.clone();busy.set(true);error.set(String::new());message.set(String::new());result.set(None);accepted.set(String::new());consent.set(String::new());
                    spawn(async move{match script::run_desktop_local(&request).await{Ok(value)=>result.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                }
            }},"Preview enrichment"}
            if busy(){p {role:"status","Looking up metadata…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel enrichment"}}
            if result().is_some()&&current.is_none(){p {role:"status","Source or provider selection changed. Prepare a new preview."}}
            if let (Some((_,preview)),Some(source))=(current,selected.clone()) {
                if let Some(content)=preview.get("content").and_then(Value::as_str) {
                    if preview.get("changed").and_then(Value::as_bool)==Some(false){p {"No content changes were returned. Review diagnostics for lookup failures or missing identifiers."}}
                    CodeBlock {text:acorn_diff::unified_diff(&source.content,content,&source.path,"enriched-copy"),language:"diff",label:"Copy enrichment diff"}
                    details {summary {Icon { name: "search" } "Lookup diagnostics"}CodeBlock {text:preview.get("diagnostics").and_then(Value::as_str).unwrap_or("No diagnostics.").to_string(),language:"text",label:"Copy enrichment diagnostics"}}
                    ToggleField {label:"Accept this enriched copy",checked:accepted()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|value:bool|accepted.set(if value{identity.clone()}else{String::new()})}}
                    for action in ["add","save"] {
                        button {disabled:busy()||accepted()!=identity,onclick:{let identity=identity.clone();let source=source.clone();let content=content.to_string();move |_|{
                            let unchanged=workspace.read().selected.as_ref()==Some(&source.path)&&workspace.read().files.iter().any(|file|file==&source);
                            if accepted()!=identity||!unchanged{error.set("Review and accept the current source before creating a copy.".into());}
                            else{
                                let format=MimeType::from(source.path.as_str());let name=format!("enriched-copy.{}",format.file_type());
                                if action=="save" {script::download_result(&content,&name,&format.to_string());}
                                else{match workspace().with_local_file(SuppliedFile {path:name.clone(),content:content.as_str().into()}){
                                    Ok(next)=>{session.set(next.content());workspace.set(next);result.set(None);accepted.set(String::new());message.set(format!("Added {name}. The original source remains in the workspace."));},Err(why)=>error.set(why)
                                }}
                            }
                        }},if action=="save"{"Save enriched copy…"}else{"Add enriched copy"}}
                    }
                }
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
