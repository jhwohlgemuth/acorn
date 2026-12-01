//! Source-bound metadata review and separately consented native downloads.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Transfers() -> Element {
    let mut provider = use_signal(|| "gitlab".to_string());
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut repository = use_signal(String::new);
    let mut revision = use_signal(String::new);
    let mut files = use_signal(String::new);
    let mut profile = use_signal(String::new);
    let mut name = use_signal(|| "acorn-download".to_string());
    let mut consent = use_signal(String::new);
    let mut acceptance = use_signal(String::new);
    let mut prepared_key = use_signal(String::new);
    let mut preview = use_signal(|| None::<Value>);
    let mut receipt = use_signal(|| None::<Value>);
    let mut error = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let source = json!({"provider":provider(),"origin":origin(),"repository":repository(),"revision":revision(),"files":files().lines().filter(|line|!line.trim().is_empty()).map(str::trim).collect::<Vec<_>>()});
    let selected_profile = if provider() == "gitlab" && !profile().trim().is_empty() {
        Some(profile().trim().to_string())
    } else {
        None
    };
    let key = json!({"source":source,"profile":selected_profile,"name":name()}).to_string();
    let current = preview().filter(|_| prepared_key() == key);
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon {name:"download"}"Downloads"}}
            p {"Review specific repository files or public GGUF models, then download them into a new folder. Metadata preview contacts only the selected provider. Transfers never replace existing files or start inference."}
            ChoiceField {label:"Source",value:provider(),disabled:busy(),choices:vec![("gitlab".into(),"GitLab".into(),"Repository files"),("huggingface".into(),"Hugging Face".into(),"Public GGUF models")],width:100,widths:Vec::new(),onchange:move |value:String|{origin.set(if value=="huggingface"{"https://huggingface.co".into()}else{"https://code.ornl.gov".into()});provider.set(value);consent.set(String::new());acceptance.set(String::new());preview.set(None);}}
            label {"Origin" input {value:origin(),disabled:busy()||provider()=="huggingface",maxlength:"2048",oninput:move|event|{origin.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
            label {"Repository" input {value:repository(),disabled:busy(),placeholder:"namespace/project",maxlength:"2048",oninput:move|event|{repository.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
            label {"Commit" input {value:revision(),disabled:busy(),placeholder:"Exact 40-character lowercase SHA",maxlength:"40",oninput:move|event|{revision.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
            label {"Files" textarea {value:files(),disabled:busy(),rows:"4",maxlength:"131072",placeholder:"One relative path per line",oninput:move|event|{files.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
            if provider()=="gitlab" {
                label {"Credential profile (optional)" input {value:profile(),disabled:busy(),maxlength:"64",placeholder:"Leave blank for public access",oninput:move|event|{profile.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
                p {class:"muted small","Saved GitLab credentials must match this exact origin and profile. GitLab LFS pointers are downloaded as repository files; LFS objects are not expanded."}
            } else {p {class:"muted small","Only public, ungated, non-Needle GGUF files are supported. A declared license, exact size and SHA-256 evidence are required. Review the pinned model card before accepting the license."}}
            label {"New folder name" input {value:name(),disabled:busy(),maxlength:"128",oninput:move|event|{name.set(event.value());consent.set(String::new());acceptance.set(String::new());}}}
            ToggleField {label:"Read metadata for these exact files",checked:consent()==key,disabled:busy(),onchange:{let key=key.clone();move|value:bool|consent.set(if value{key.clone()}else{String::new()})}}
            button {disabled:busy()||consent()!=key,onclick:{let source=source.clone();let profile=selected_profile.clone();let key=key.clone();move |_|{
                let request=json!({"kind":"preview","source":source,"profile":profile,"consent":true});let key=key.clone();
                busy.set(true);error.set(String::new());preview.set(None);receipt.set(None);acceptance.set(String::new());consent.set(String::new());
                spawn(async move{match script::desktop_transfer(&request).await{Ok(value)=>{prepared_key.set(key);preview.set(Some(value));},Err(why)=>error.set(why)}busy.set(false);});
            }},"Preview files"}
            if let Some(value)=current {
                if let Some(reason)=value.get("disabled_reason").and_then(Value::as_str){p {role:"status","{reason}"}}
                p {"Required payload space: "{value.get("bytes").and_then(Value::as_u64).map(|bytes|format!("{bytes} bytes, plus 64 MiB reserve")).unwrap_or_else(||"unknown; transfer disabled".into())}}
                if let Some(license)=value.pointer("/plan/license") .filter(|value|!value.is_null()) {
                    p {"Declared license: "{license.get("identity").and_then(Value::as_str).unwrap_or_default()}" — " a {href:license.get("evidence").and_then(Value::as_str).unwrap_or_default(),target:"_blank",rel:"noopener noreferrer","Pinned model card"}}
                } else {p {class:"muted small","License evidence: unavailable. Repository files retain their original licensing obligations."}}
                details {open:true,summary {Icon { name: "download" } "File and integrity review"}CodeBlock {text:serde_json::to_string_pretty(value.get("plan").unwrap_or(&Value::Null)).unwrap_or_default(),language:"json",label:"Copy transfer review"}}
                button {disabled:busy(),onclick:move |_|{let request=json!({"kind":"destination","name":name()});busy.set(true);acceptance.set(String::new());error.set(String::new());spawn(async move{match script::desktop_transfer(&request).await{Ok(value)=>preview.set(Some(value)),Err(why)=>{preview.set(None);error.set(why)}}busy.set(false);});},"Choose destination…"}
                if let Some(destination)=value.get("destination").and_then(Value::as_str){p {"Destination: " code {"{destination}"}}}
                if let Some(space)=value.get("available_bytes").and_then(Value::as_u64){p {"Available: {space} bytes"}}
                if let Some(why)=value.get("space_error").and_then(Value::as_str){p {role:"alert","{why}"}}
                {
                    let review=value.get("review").and_then(Value::as_str).unwrap_or_default().to_string();
                    let ready=value.get("destination").is_some_and(Value::is_string)&&value.get("bytes").and_then(Value::as_u64).zip(value.get("available_bytes").and_then(Value::as_u64)).is_some_and(|(bytes,space)|space>=bytes.saturating_add(64*1024*1024));
                    rsx! {
                        ToggleField {label:"Download exactly these files to this new folder; I reviewed the license evidence",checked:acceptance()==review,disabled:busy()||!ready,onchange:{let review=review.clone();move|accepted:bool|acceptance.set(if accepted{review.clone()}else{String::new()})}}
                        button {disabled:busy()||!ready||acceptance()!=review,onclick:move |_|{let request=json!({"kind":"apply","review":review,"consent":true});busy.set(true);error.set(String::new());acceptance.set(String::new());preview.set(None);spawn(async move{match script::desktop_transfer(&request).await{Ok(value)=>receipt.set(Some(value)),Err(why)=>error.set(why)}busy.set(false);});},"Download reviewed files"}
                    }
                }
            }
            if busy(){p {role:"status","Working on the reviewed transfer…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel"}}
            if let Some(value)=receipt(){p {role:"status","Transfer complete. Verified files were saved to the new folder."}CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy transfer receipt"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
