//! Offline configuration-copy review; configuration is never activated here.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use acorn_core::util::MimeType;
use acorn_web::session::Workspace;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Configuration() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let mut source = use_signal(String::new);
    let mut format = use_signal(|| "json".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut accepted = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let identity = json!({"content": source(), "format": format()}).to_string();
    let current = result().filter(|(key, _)| key == &identity);
    rsx! {
        details {class:"desktop-section settings-section",
            summary {class:"settings-section-summary",h2 {Icon {name:"code"}"Format configuration"}}
            p {"Preview ACRE formatting offline. Paste configuration text or use a selected workspace file. This does not activate configuration, run hooks, install models or replace an existing file. RON output removes comments and normalizes field order; review the diff before saving."}
            button {disabled:busy()||workspace.read().selected.is_none(),onclick:move |_|{
                let selected=workspace.read().files.iter().find(|file|Some(&file.path)==workspace.read().selected.as_ref()).cloned();
                if let Some(file)=selected {
                    let syntax=MimeType::from(file.path.as_str());
                    if matches!(syntax,MimeType::Json|MimeType::Jsonc|MimeType::Yaml|MimeType::Ron){format.set(syntax.file_type().to_string());}
                    source.set(file.content.to_string());accepted.set(String::new());result.set(None);error.set(String::new());
                }
            },"Use selected content"}
            ChoiceField {label:"Source format",value:format(),disabled:busy(),choices:[("json","JSON"),("jsonc","JSONC"),("yaml","YAML"),("ron","RON")].into_iter().map(|(value,label)|(value.into(),label.into(),"")).collect(),width:50,widths:Vec::new(),onchange:move |value:String|{format.set(value);accepted.set(String::new());}}
            label {"Configuration" textarea {value:source(),disabled:busy(),rows:"8",maxlength:"262144",spellcheck:"false",oninput:move |event|{source.set(event.value());accepted.set(String::new());}}}
            p {class:"small muted","Configuration text stays on this device. Review any embedded secrets before saving or sharing a copy. Maximum 256 KiB."}
            button {disabled:busy()||source().is_empty()||source().len()>256*1024,onclick:{let identity=identity.clone();move |_|{
                let request=json!({"kind":"configuration","request":{"content":source(),"format":format()}});
                let identity=identity.clone();busy.set(true);error.set(String::new());result.set(None);accepted.set(String::new());
                spawn(async move {match script::run_desktop_local(&request).await {Ok(value)=>result.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
            }},"Preview formatting"}
            if busy(){p {role:"status","Formatting private copy…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel formatting"}}
            if result().is_some()&&current.is_none(){p {role:"status","Source or format changed. Prepare a new preview."}}
            if let Some((_,value))=current {
                if let Some(content)=value.get("content").and_then(Value::as_str){
                    if value.get("changed").and_then(Value::as_bool)==Some(false){p {"The configuration is already formatted."}}
                    CodeBlock {text:acorn_diff::unified_diff(&source(),content,"source","formatted-copy"),language:"diff",label:"Copy configuration diff"}
                    details {summary {Icon { name: "code" } "Formatted copy"}CodeBlock {text:content.to_string(),language:format(),label:"Copy formatted configuration"}}
                    ToggleField {label:"Accept this formatted copy",checked:accepted()==identity,disabled:busy(),onchange:{let identity=identity.clone();move |value:bool|accepted.set(if value{identity.clone()}else{String::new()})}}
                    button {disabled:busy()||accepted()!=identity,onclick:{let identity=identity.clone();let content=content.to_string();move |_|{
                        let current_identity=json!({"content":source(),"format":format()}).to_string();
                        if accepted()==identity && current_identity==identity {
                            script::download_result(&content,&format!("acorn-formatted.{}",format()),"text/plain");
                        }else{error.set("Review and accept the current preview before saving.".into());}
                    }},"Save formatted copy…"}
                }
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
