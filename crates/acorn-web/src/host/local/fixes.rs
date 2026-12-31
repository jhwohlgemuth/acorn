//! Source-bound non-Needle fix review and explicit creation of a separate local copy.
use crate::{
    script,
    source_naming::added_folder,
    syntax::{CodeBlock, DiffReview},
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::session::{SuppliedFile, Workspace};
use dioxus::core::spawn_forever;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Fixes() -> Element {
    const CATEGORIES: [(&str, &str, &str); 7] = [
        ("schema", "Schema", "shield"),
        ("link", "Links", "link"),
        ("prose", "Prose", "book"),
        ("quality", "Quality", "check"),
        ("compute", "Compute", "code"),
        ("fair", "FAIR", "shield"),
        ("readability", "Readability", "chart"),
    ];
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let selected = workspace
        .read()
        .files
        .iter()
        .find(|file| Some(&file.path) == workspace.read().selected.as_ref())
        .cloned();
    let format = selected.as_ref().map(|file| MimeType::from(file.path.as_str())).unwrap_or(MimeType::Json);
    let copy_name = format!("reviewed-copy.{}", format.file_type());
    let copy_mime = format.to_string();
    let mut backend = use_signal(|| "endpoint".to_string());
    let mut origin = use_signal(|| "http://127.0.0.1:11434".to_string());
    let mut model = use_signal(String::new);
    let mut mode = use_signal(|| "chat-completions".to_string());
    let mut profile = use_signal(|| "default".to_string());
    let mut offline = use_signal(|| true);
    let mut credential = use_signal(|| false);
    let mut skip = use_signal(|| vec!["link".to_string(), "prose".to_string(), "crosswalk".to_string()]);
    let mut websites = use_signal(|| false);
    let mut network_consent = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut accept = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut review = use_signal(|| None::<(String, Value)>);
    let mut choice = use_signal(|| 0_usize);
    let endpoint = json!({"origin":origin(),"model":model(),"mode":mode(),"profile":profile(),"use_saved_credential":credential()});
    let checks = json!({"skip":skip(),"websites":websites()});
    let local_only = backend() == "endpoint" && offline();
    let links = !skip().iter().any(|category| category == "link");
    let needs_network_consent = links && !local_only;
    let no_categories = CATEGORIES.iter().all(|(category, _, _)| skip().iter().any(|value| value == category));
    let identity = json!({"source":selected,"backend":backend(),"endpoint":endpoint,"offline":offline(),"checks":checks}).to_string();
    let current = review().filter(|(key, _)| key == &identity);
    let proposal = current
        .as_ref()
        .and_then(|(_, value)| value.get("proposals").and_then(Value::as_array))
        .and_then(|values| values.get(choice()))
        .cloned();
    let acceptance = json!({"review":identity,"proposal":proposal}).to_string();
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon{name:"filecheck"}"Review suggested fixes"}}
            p {"Request metadata-check suggestions for the selected JSON, JSONC, YAML, Markdown or ZON research activity from an installed non-Needle agent or explicit endpoint. Findings and source excerpts are shared only after confirmation. Review one document change at a time, then add or save a separate copy. Adding a copy preserves original sources; Save writes to the destination you choose."}
            p {if let Some(file)=&selected {"Source: {file.path}"}else{"Select a research activity first."}}
            ChoiceField {label:"Provider",value:backend(),disabled:busy(),choices:vec![("endpoint".into(),"Endpoint".into(),""),("claude".into(),"Claude".into(),""),("codex".into(),"Codex".into(),""),("copilot".into(),"GitHub Copilot".into(),""),("opencode".into(),"OpenCode".into(),"")],width:90,widths:Vec::new(),onchange:move|v:String|{backend.set(v);websites.set(false);consent.set(String::new());accept.set(String::new());}}
            if backend()=="endpoint" {
            label {"Endpoint origin" input {value:origin(),disabled:busy(),maxlength:"512",oninput:move|e|{origin.set(e.value());consent.set(String::new());accept.set(String::new());}}}
            label {"Model" input {value:model(),disabled:busy(),maxlength:"256",oninput:move|e|{model.set(e.value());consent.set(String::new());accept.set(String::new());}}}
            ChoiceField {label:"Protocol",value:mode(),disabled:busy(),choices:vec![("chat-completions".into(),"Chat completions".into(),""),("responses".into(),"Responses".into(),"")],width:120,widths:Vec::new(),onchange:move|v:String|{mode.set(v);consent.set(String::new());accept.set(String::new());}}
            ToggleField {label:"Local endpoint only",checked:offline(),disabled:busy(),onchange:move|v:bool|{offline.set(v);websites.set(false);consent.set(String::new());accept.set(String::new());}}
            ToggleField {label:"Use saved Endpoint credential",checked:credential(),disabled:busy(),onchange:move|v:bool|{credential.set(v);consent.set(String::new());accept.set(String::new());}}
            if credential(){label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"64",oninput:move|e|{profile.set(e.value());consent.set(String::new());accept.set(String::new());}}}}
            }else{p {"The selected installed ACP agent uses its existing native authentication and may contact its provider. It runs against a private temporary source snapshot with mutation denied."}}
            p {"Remote endpoints require a saved credential for the exact origin and profile. Select the checks to run. Scripts, manual instructions and registered recipes are never executed. The request has a two-minute limit."}
            fieldset {class:"skip-checks desktop-categories",disabled:busy(),legend {"Categories to run"}
                div {class:"skip-check-choices",role:"group","aria-label":"Fix check categories",
                    for (category,label,icon) in CATEGORIES {
                        button {r#type:"button","aria-pressed":!skip().iter().any(|value|value==category),onclick:move |_|{
                            let skipped=skip().iter().any(|value|value==category);
                            let values=skip().into_iter().filter(|value|value!=category).chain((!skipped).then(||category.to_string())).collect();skip.set(values);
                            if category=="link"{websites.set(false);}
                        },Icon {name:icon}span {class:"skip-check-label","{label}"}}
                    }
                }
            }
            p {"Prose opens a native picker for an existing Vale installation and .vale.ini. Link checks stay offline in local-endpoint-only mode; online checks require separate permission to contact URLs from this source. Crosswalk is unsupported for RAD and remains skipped."}
            ToggleField {label:"Check websites",checked:websites(),disabled:busy()||local_only||!links,onchange:move|v:bool|websites.set(v)}
            if needs_network_consent {ToggleField {label:"Allow link checks to contact URLs in this source",checked:network_consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|v:bool|network_consent.set(if v{identity.clone()}else{String::new()})}}}
            ToggleField {label:"Share these findings with the displayed provider",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|v:bool|consent.set(if v{identity.clone()}else{String::new()})}}
            button {disabled:busy()||selected.is_none()||no_categories||(backend()=="endpoint"&&model().is_empty())||consent()!=identity||(needs_network_consent&&network_consent()!=identity),onclick:{let selected=selected.clone();let identity=identity.clone();let endpoint=endpoint.clone();let format=format.clone();move |_|{
                if consent()!=identity { error.set("Confirm sharing with the current provider before requesting suggestions.".into()); }
                else if needs_network_consent&&network_consent()!=identity {error.set("Confirm network access for the current source and check settings.".into());}
                else if let Some(file)=&selected {
                    let request=json!({"content":file.content,"source_format":format,"endpoint":if backend()=="endpoint"{Some(endpoint.clone())}else{None},"agent":if backend()=="endpoint"{None}else{Some(backend())},"offline":backend()=="endpoint"&&offline(),"consent":true,"checks":{"skip":skip(),"websites":websites(),"consent":network_consent()==identity}});
                    let identity=identity.clone();busy.set(true);error.set(String::new());message.set(String::new());review.set(None);accept.set(String::new());consent.set(String::new());choice.set(0);
                    spawn(async move{match script::desktop_suggest_fixes(&request).await{Ok(value) if value.is_null()=>message.set("Vale selection cancelled. No suggestions requested.".into()),Ok(value)=>review.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                }
            }},"Suggest fixes"}
            if busy(){p {role:"status","Checking and requesting suggestions…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel suggestions"}}
            if review().is_some()&&current.is_none(){p {role:"status","Source, provider or check settings changed. Request suggestions again."}}
            if let Some((_,value))=&current {
                details {summary {Icon { name: "filecheck" } "All findings, suggestions and diagnostics"}CodeBlock {text:serde_json::to_string_pretty(value.get("report").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy fix report"}}
                p {{value.get("effects").and_then(Value::as_str).unwrap_or_default()}}
                if let Some(proposals)=value.get("proposals").and_then(Value::as_array){
                    if proposals.is_empty(){p {"No unambiguous document change is available. Review the findings and diagnostics above."}}
                    else{label {"Change" select {value:choice().to_string(),disabled:busy(),onchange:move|e|{choice.set(e.value().parse().unwrap_or_default());accept.set(String::new());},
                        for (index,proposal) in proposals.iter().enumerate(){option {value:index.to_string(),{proposal.pointer("/fix/summary").and_then(Value::as_str).unwrap_or("Suggested change")}}}
                    }}}
                }
            }
            if let (Some(proposal),Some(source))=(proposal,selected.clone()){
                if let Some(proposed)=proposal.get("proposed").and_then(Value::as_str){
                    DiffReview {before:source.content.to_string(),after:proposed,before_label:source.path.clone(),after_label:copy_name.clone(),language:MimeType::from(source.path.as_str()).file_type(),label:"Copy proposed diff"}
                    details {summary {Icon { name: "filecheck" } "Rationale and provenance"}CodeBlock {text:serde_json::to_string_pretty(proposal.get("fix").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy fix provenance"}}
                    ToggleField {label:"Accept this exact change as a separate copy",checked:accept()==acceptance,disabled:busy(),onchange:{let acceptance=acceptance.clone();move|v:bool|accept.set(if v{acceptance.clone()}else{String::new()})}}
                    button {disabled:busy()||accept()!=acceptance,onclick:{let source=source.clone();let proposed=proposed.to_string();let acceptance=acceptance.clone();move |_|{
                        let unchanged=workspace.read().files.iter().any(|file|file==&source)&&workspace.read().selected.as_ref()==Some(&source.path);
                        if accept()!=acceptance {error.set("Accept the current reviewed change first.".into());}
                        else if unchanged {let file=SuppliedFile{path:source.copy_path("reviewed-copy"),content:proposed.as_str().into()};busy.set(true);spawn_forever(async move{let folder=added_folder().await;let next=workspace.peek().with_local_file(file, &folder);if let Ok(next)=&next{session.set(next.content());workspace.set(next.clone());}
                            if message.try_peek().is_ok(){match next{
                            Ok(next)=>{review.set(None);accept.set(String::new());message.set(format!("Added and selected {}. The original source remains in the workspace.",next.selected.unwrap_or_default()));},Err(why)=>error.set(why)
                        }busy.set(false);}});}else{error.set("Source changed; request and review suggestions again.".into());}
                    }},"Add reviewed copy"}
                    button {disabled:busy()||accept()!=acceptance,onclick:{let proposed=proposed.to_string();let source=source.clone();let acceptance=acceptance.clone();let copy_name=copy_name.clone();let copy_mime=copy_mime.clone();move |_|{if accept()!=acceptance {error.set("Accept the current reviewed change first.".into());}else if workspace.read().files.iter().any(|file|file==&source)&&workspace.read().selected.as_ref()==Some(&source.path){script::download_result(&proposed,&copy_name,&copy_mime)}else{error.set("Source changed; request and review suggestions again.".into());}}},"Save reviewed copy…"}
                }
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
