//! Explicit registry metadata preview followed by a separate catalog import.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Metadata() -> Element {
    let mut repository = use_signal(String::new);
    let mut revision = use_signal(String::new);
    let mut network_consent = use_signal(String::new);
    let mut import_consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let mut preview = use_signal(|| None::<(String, Value)>);
    let request = json!({"repository":repository(),"revision":revision()});
    let identity = request.to_string();
    let reviewed = preview().filter(|(key, _)| key == &identity);
    rsx! {
        details {class:"settings-section",
            summary {Icon { name: "list" } "Model metadata catalog"}
            p {"Preview GGUF metadata from a public Hugging Face repository at an exact source commit. Import updates the local catalog without downloading weights or starting inference. Needle-related model work remains deferred."}
            label {"Repository" input {value:repository(),disabled:busy(),maxlength:"193",placeholder:"organization/model-GGUF",oninput:move |event|{repository.set(event.value());network_consent.set(String::new());import_consent.set(String::new());message.set(String::new());}}}
            label {"Source commit" input {value:revision(),disabled:busy(),maxlength:"40",placeholder:"40-character lowercase commit SHA",oninput:move |event|{revision.set(event.value());network_consent.set(String::new());import_consent.set(String::new());message.set(String::new());}}}
            ToggleField {label:"Allow metadata requests to huggingface.co for this source",checked:network_consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move |allow:bool|network_consent.set(if allow{identity.clone()}else{String::new()})}}
            button {disabled:busy()||network_consent()!=identity,onclick:{let request=request.clone();let identity=identity.clone();move |_|{
                let request=request.clone();let identity=identity.clone();busy.set(true);error.set(String::new());message.set(String::new());preview.set(None);import_consent.set(String::new());
                spawn(async move {match script::desktop_model_metadata(&request,false).await{Ok(value)=>preview.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
            }},"Preview metadata"}
            if let Some((_,value))=reviewed {
                p {"Catalog destination: " code {{value.get("catalog").and_then(Value::as_str).unwrap_or_default()}}}
                CodeBlock {text:serde_json::to_string_pretty(&value).unwrap_or_default(),language:"json",label:"Copy model metadata preview"}
                ToggleField {label:"Import this source's metadata into the displayed catalog",checked:import_consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move |allow:bool|import_consent.set(if allow{identity.clone()}else{String::new()})}}
                button {disabled:busy()||import_consent()!=identity,onclick:{let request=request.clone();move |_|{
                    let request=request.clone();busy.set(true);error.set(String::new());message.set(String::new());import_consent.set(String::new());preview.set(None);
                    spawn(async move {match script::desktop_model_metadata(&request,true).await{Ok(value)=>message.set(value.get("message").and_then(Value::as_str).unwrap_or_default().to_string()),Err(why)=>error.set(why)}busy.set(false);});
                }},"Import metadata"}
                p {"Import reads this same immutable revision again and creates or updates catalog records. Cancellation does not undo records already written. Client configurations are unchanged."}
            }
            if busy(){p {role:"status","Processing model metadata…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel metadata request"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
