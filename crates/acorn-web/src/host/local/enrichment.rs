//! Source-bound provider lookup preview with separately accepted copies.
use super::selected_file;
use crate::{
    abbreviation::Abbreviated,
    script,
    source_naming::added_folder,
    syntax::{CodeBlock, DiffReview},
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::{
    enrichment::{Proposal, Review},
    session::{SuppliedFile, Workspace},
    util::constants::session::ASSET_PREFIX,
};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Enrichment() -> Element {
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let selected = selected_file(&workspace.read());
    let mut providers = use_signal(|| vec!["ror".to_string()]);
    let mut openalex_profile = use_signal(|| "default".to_string());
    let mut orcid_profile = use_signal(|| "default".to_string());
    let mut assisted = use_signal(|| false);
    let mut origin = use_signal(|| "http://127.0.0.1:11434".to_string());
    let mut model = use_signal(String::new);
    let mut mode = use_signal(|| "chat-completions".to_string());
    let mut local_only = use_signal(|| true);
    let mut credential = use_signal(|| false);
    let mut model_profile = use_signal(|| "default".to_string());
    let mut evidence = use_signal(String::new);
    let mut chosen = use_signal(Vec::<String>::new);
    let mut consent = use_signal(String::new);
    let mut accepted = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut cancelled = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let mut stale = use_signal(|| false);
    let credentials_ready = (!providers().iter().any(|provider| provider == "openalex") || !openalex_profile().trim().is_empty())
        && (!providers().iter().any(|provider| provider == "orcid") || !orcid_profile().trim().is_empty());
    let profiles = move || {
        json!({
            "openalex_profile":providers().iter().any(|provider|provider=="openalex").then_some(openalex_profile()),
            "orcid_profile":providers().iter().any(|provider|provider=="orcid").then_some(orcid_profile()),
        })
    };
    let evidence_file = move || {
        let current = workspace.read();
        let selected = current.selected.clone();
        let mut files = current.files.iter().filter(|file| Some(&file.path) != selected.as_ref());
        files.find(|file| file.path == evidence()).cloned()
    };
    let assistant = move || {
        assisted().then(|| {
            json!({
                "endpoint": {"origin": origin(), "model": model(), "mode": mode(), "offline": local_only()},
                "evidence": evidence_file().map(|file| file.content),
                "profile": credential().then_some(model_profile()),
            })
        })
    };
    let assistant_ready =
        !assisted() || (!model().trim().is_empty() && evidence_file().is_some() && (!credential() || !model_profile().trim().is_empty()));
    let current_identity =
        move || json!({"source":selected_file(&workspace.read()),"providers":providers(),"profiles":profiles(),"assistant":assistant()}).to_string();
    let identity = current_identity();
    use_effect(move || {
        let identity = current_identity();
        let consent_changed = !consent.peek().is_empty() && *consent.peek() != identity;
        let acceptance_changed = !accepted.peek().is_empty() && *accepted.peek() != identity;
        let preview_changed = result.peek().as_ref().is_some_and(|(key, _)| key != &identity);
        if consent_changed {
            consent.set(String::new());
        }
        if acceptance_changed {
            accepted.set(String::new());
        }
        if preview_changed {
            chosen.set(Vec::new());
            result.set(None);
            stale.set(true);
        }
    });
    let current = result().filter(|(key, _)| key == &identity);
    let consent_label = match assisted() {
        | true => "Allow these provider lookups and CLI cache/audit updates, and share the evidence with the displayed model",
        | false => "Allow these provider lookups and CLI cache/audit updates",
    };
    let documents = {
        let open = workspace.read();
        let others = open.files.iter().filter(|file| Some(&file.path) != open.selected.as_ref());
        let texts = others.filter(|file| !file.content.starts_with(ASSET_PREFIX) && !file.content.starts_with("data:"));
        texts.map(|file| file.path.clone()).collect::<Vec<_>>()
    };
    let review = current
        .as_ref()
        .and_then(|(_, preview)| preview.get("review").cloned())
        .map(Review::from)
        .unwrap_or_default();
    let proposals = review.proposals();
    let reviewed = {
        let content = current.as_ref().and_then(|(_, preview)| preview.get("content"));
        let enriched = content.and_then(Value::as_str).unwrap_or_default();
        let picked = proposals
            .iter()
            .filter(|proposal| chosen().contains(&proposal.path))
            .cloned()
            .collect::<Vec<_>>();
        let format = selected.as_ref().map(|file| MimeType::from(file.path.as_str())).unwrap_or(MimeType::Json);
        match picked.is_empty() {
            | true => Ok(enriched.to_string()),
            | false => Proposal::accept_all(&picked, enriched, &format),
        }
    };
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon {name:"search"}"Enrich metadata"}}
            p {Abbreviated { text: "Look up organization, software and citation metadata using selected providers. ACORN formats and enriches a private copy. Review the result and the diff before adding or saving that copy. No model is used unless you turn it on." }}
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
            ToggleField {label:"Ask a model about empty text fields",checked:assisted(),disabled:busy(),onchange:move|value:bool|assisted.set(value)}
            if assisted() {
                p {"After the lookups, the model gets the names of fields that are still empty and the evidence document you choose, but not this research activity. ACORN drops proposals that the document does not support. Proposals stay out of the copy until you accept them."}
                label {"Evidence document" select {value:evidence(),disabled:busy(),onchange:move|event|evidence.set(event.value()),
                    option {value:"","Choose a workspace file"}
                    for path in documents.iter() {option {value:path.clone(),selected:*path==evidence(),"{path}"}}
                }}
                label {"Model endpoint origin" input {value:origin(),maxlength:"512",disabled:busy(),oninput:move|event|origin.set(event.value())}}
                label {"Model" input {value:model(),maxlength:"256",disabled:busy(),oninput:move|event|model.set(event.value())}}
                ChoiceField {label:"Protocol",value:mode(),disabled:busy(),choices:vec![("chat-completions".into(),"Chat completions".into(),""),("responses".into(),"Responses".into(),"")],width:120,widths:Vec::new(),onchange:move|value:String|mode.set(value)}
                ToggleField {label:"Local endpoint only",checked:local_only(),disabled:busy(),onchange:move|value:bool|local_only.set(value)}
                ToggleField {label:"Use saved Endpoint credential",checked:credential(),disabled:busy(),onchange:move|value:bool|credential.set(value)}
                if credential() {label {"Model credential profile" input {value:model_profile(),maxlength:"64",disabled:busy(),oninput:move|event|model_profile.set(event.value())}}}
                p {class:"small muted","A remote endpoint needs a saved credential for its exact origin and profile."}
            }
            p {class:"small muted","Lookups share identifiers and queries with the selected services and may update CLI caches and audit records. Public lookups may follow linked resources. OpenAlex and ORCID use only their displayed origins with protected bearer credentials; their requests refuse redirects. Credentials stay native. Configured scripts are not run."}
            ToggleField {label:consent_label,checked:consent()==identity,disabled:busy()||!credentials_ready||!assistant_ready,onchange:{let identity=identity.clone();move|value:bool|consent.set(if value{identity.clone()}else{String::new()})}}
            button {disabled:busy()||!credentials_ready||!assistant_ready||selected.is_none()||providers().is_empty()||consent()!=identity,onclick:{let source=selected.clone();let identity=identity.clone();move |_|{
                if busy() || consent()!=identity || current_identity()!=identity {error.set("Confirm lookups for the current source and providers.".into());}
                else if let Some(source)=source.clone(){
                    let request=json!({"kind":"enrich","request":{"content":source.content,"format":MimeType::from(source.path.as_str()),"providers":providers(),"consent":true,"openalex_profile":providers().iter().any(|provider|provider=="openalex").then_some(openalex_profile()),"orcid_profile":providers().iter().any(|provider|provider=="orcid").then_some(orcid_profile()),"assistant":assistant()}});
                    let identity=identity.clone();busy.set(true);cancelled.set(false);error.set(String::new());message.set(String::new());stale.set(false);result.set(None);chosen.set(Vec::new());accepted.set(String::new());consent.set(String::new());
                    spawn(async move {
                        let reply = script::run_desktop_local(&request).await;
                        let unchanged = current_identity() == identity;
                        match (cancelled(), unchanged, reply) {
                            | (true, _, _) => message.set("Enrichment cancelled.".into()),
                            | (false, true, Ok(value)) => result.set(Some((identity, value))),
                            | (false, false, Ok(_)) => stale.set(true),
                            | (false, _, Err(why)) => error.set(why),
                        }
                        busy.set(false);
                    });
                }
            }},"Preview enrichment"}
            if busy() {
                p { role: "status", "Looking up metadata…" }
                button { r#type: "button", disabled: cancelled(), onclick: move |_| {
                    cancelled.set(true);
                    script::cancel_desktop_ask();
                }, "Cancel enrichment" }
            }
            if stale() || (result().is_some() && current.is_none()) { p {role:"status","Source, provider or model selection changed. Prepare a new preview."} }
            if let (Some((_,preview)),Some(source))=(current,selected.clone()) {
                if preview.get("content").is_some_and(Value::is_string) {
                    {review_sections(&review)}
                    if !proposals.is_empty() {
                        fieldset {class:"skip-checks desktop-categories",disabled:busy(),legend {"Proposals from the model"}
                            for proposal in proposals.iter().cloned() {
                                div {
                                    p {strong {"{proposal.path}"}" · {proposal.basis()}"}
                                    for value in proposal.values.iter() {p {"{value}"}}
                                    if let Some(excerpt)=&proposal.excerpt {p {class:"small muted","Evidence: {excerpt}"}}
                                    ToggleField {label:proposal.accept_label(),checked:chosen().contains(&proposal.path),disabled:busy(),onchange:{let path=proposal.path.clone();move|value:bool|{
                                        let others=chosen().into_iter().filter(|other|*other!=path);
                                        let next=others.chain(value.then(||path.clone())).collect();
                                        chosen.set(next);accepted.set(String::new());
                                    }}}
                                }
                            }
                        }
                    }
                    if let Err(why)=&reviewed {p {role:"alert","{why}"}}
                    if let Ok(content)=reviewed.clone() {
                    if content==*source.content {p {"No content changes were returned. Read the result above for failed lookups and empty fields."}}
                    DiffReview {before:source.content.to_string(),after:content.clone(),before_label:source.path.clone(),after_label:"enriched-copy",language:MimeType::from(source.path.as_str()).file_type(),label:"Copy enrichment diff"}
                    details {summary {Icon { name: "search" } "Lookup diagnostics"}CodeBlock {text:preview.get("diagnostics").and_then(Value::as_str).filter(|text|!text.is_empty()).unwrap_or("No diagnostics.").to_string(),language:"text",label:"Copy enrichment diagnostics"}}
                    p { "Add the accepted copy to the workspace or choose a Save destination for enriched-copy.{MimeType::from(source.path.as_str()).file_type()}." }
                    ToggleField {label:"Accept this enriched copy",checked:accepted()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|value:bool|accepted.set(if value{identity.clone()}else{String::new()})}}
                    for action in ["add","save"] {
                        button {disabled:busy()||accepted()!=identity,onclick:{let identity=identity.clone();let source=source.clone();let content=content.clone();move |_|{
                            if busy() || accepted()!=identity || current_identity()!=identity {error.set("Review and accept the current source before creating a copy.".into());}
                            else{
                                let format=MimeType::from(source.path.as_str());let name=format!("enriched-copy.{}",format.file_type());
                                if action=="save" {script::download_result(&content,&name,&format.to_string());}
                                else{let file=SuppliedFile {path:source.copy_path("enriched-copy"),content:content.as_str().into()};busy.set(true);spawn_forever(async move{let folder=added_folder().await;let next=workspace.peek().with_local_file(file, &folder);if let Ok(next)=&next{session.set(next.content());workspace.set(next.clone());}
                            if message.try_peek().is_ok(){match next{
                                    Ok(next)=>{result.set(None);accepted.set(String::new());message.set(format!("Added {}. The original source remains in the workspace.",next.selected.unwrap_or_default()));},Err(why)=>error.set(why)
                                }busy.set(false);}});}
                            }
                        }},if action=="save"{"Save enriched copy…"}else{"Add enriched copy"}}
                    }
                    }
                }
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
fn review_sections(review: &Review) -> Element {
    rsx! {
        for (title, entries) in review.sections() {
            p { strong { "{title}" } }
            ul { for entry in entries { li { "{entry}" } } }
        }
    }
}
