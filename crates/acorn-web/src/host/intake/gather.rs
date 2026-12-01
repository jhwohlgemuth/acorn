//! Explicit remote fetch consent followed by an offline identifier report.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn RemoteGather() -> Element {
    let mut url = use_signal(String::new);
    let mut format = use_signal(|| "txt".to_string());
    let mut private = use_signal(|| false);
    let mut profile = use_signal(|| "default".to_string());
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let selection = json!({"url":url(),"format":format(),"profile":private().then_some(profile())});
    let identity = selection.to_string();
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "search" } "Gather from a remote document"}
            p {"Fetch one HTTPS document (up to 2 MiB), then discover identifiers offline using the CLI readers. Use a direct file URL: redirects are refused. Public sources receive no saved credentials; private GitLab sources use only the selected origin's profile."}
            label {"Document URL" input {value:url(),maxlength:"4096",disabled:busy(),placeholder:"https://example.org/document.pdf",oninput:move|event|{url.set(event.value());consent.set(String::new());}}}
            ChoiceField {label:"Document format",value:format(),disabled:busy(),choices:vec![("txt".into(),"Text".into(),""),("md".into(),"Markdown".into(),""),("html".into(),"HTML".into(),""),("json".into(),"JSON".into(),""),("pdf".into(),"PDF".into(),""),("docx".into(),"Word".into(),"")],width:100,widths:Vec::new(),onchange:move|value|{format.set(value);consent.set(String::new());}}
            ToggleField {label:"Use a protected GitLab credential",checked:private(),disabled:busy(),onchange:move|value|{private.set(value);consent.set(String::new());}}
            if private(){label {"GitLab profile" input {value:profile(),maxlength:"64",disabled:busy(),oninput:move|event|{profile.set(event.value());consent.set(String::new());}}}p {"Save the GitLab credential for the exact HTTPS origin of this URL in Protected credentials. Use a raw-file or API file URL."}}
            ToggleField {label:"Allow this fetch and offline discovery",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move|allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
            button {disabled:busy()||url().is_empty()||consent()!=identity,onclick:{let identity=identity.clone();let selection=selection.clone();move |_|{
                if consent()==identity {let request=json!({"consent":true,"offline":false,"url":selection.get("url"),"format":selection.get("format"),"profile":selection.get("profile")});let identity=identity.clone();busy.set(true);error.set(String::new());result.set(None);consent.set(String::new());
                    spawn(async move {match script::desktop_gather_remote(&request).await {Ok(value)=>result.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                }
            }},"Fetch and gather identifiers"}
            if let Some((key,value))=result(){if key==identity{
                p {"The report includes the captured source hash and document-loading results. Identifiers were not resolved, enriched or added to a database."}
                super::drafts::Drafts {report:value.clone()}
                super::resolve::ResolveIdentifiers { report:Some(value.clone()) }
                CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy remote discovery report"}
                button {onclick:move |_|script::download_result(&serde_json::to_string_pretty(&value).unwrap_or_default(),"remote-gather-report.json","application/json"),"Save report…"}
            }}
            if busy(){p {role:"status","Fetching and gathering identifiers…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel gathering"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
