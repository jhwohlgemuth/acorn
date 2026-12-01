//! Target-bound review and explicit authorization for native GitLab runner setup.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Runner() -> Element {
    let mut origin = use_signal(|| "https://code.ornl.gov".to_string());
    let mut project = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut name = use_signal(|| "acorn-runner".to_string());
    let mut description = use_signal(|| "ACORN desktop runner".to_string());
    let mut tags = use_signal(|| "acorn".to_string());
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let mut plan = use_signal(|| None::<(String, Value)>);
    let request = json!({"consent":false,"description":description(),"name":name(),"origin":origin(),"profile":profile(),"project":project().parse::<u64>().unwrap_or_default(),"tags":tags().split(',').map(str::trim).filter(|value| !value.is_empty()).collect::<Vec<_>>()});
    let identity = request.to_string();
    let current = plan().filter(|(key, _)| key == &identity);
    let confirmed = consent() == identity && current.is_some();
    rsx! {
        details { class: "settings-section",
            summary { Icon { name: "database" } "GitLab project runner" }
            p { "Create and register a persistent Docker runner for one project. Save a GitLab credential for the exact origin and profile in Protected credentials first. Preview performs no network or container actions." }
            label { "GitLab origin" input { value: origin(), disabled: busy(), maxlength: "512", oninput: move |event| {origin.set(event.value());consent.set(String::new());} } }
            label { "Project ID" input { value: project(), disabled: busy(), inputmode: "numeric", maxlength: "20", oninput: move |event| {project.set(event.value());consent.set(String::new());} } }
            label { "Credential profile" input { value: profile(), disabled: busy(), maxlength: "64", oninput: move |event| {profile.set(event.value());consent.set(String::new());} } }
            label { "Container prefix" input { value: name(), disabled: busy(), maxlength: "40", oninput: move |event| {name.set(event.value());consent.set(String::new());} } }
            label { "Description" input { value: description(), disabled: busy(), maxlength: "128", oninput: move |event| {description.set(event.value());consent.set(String::new());} } }
            label { "Tags" input { value: tags(), disabled: busy(), maxlength: "519", placeholder: "acorn,research", oninput: move |event| {tags.set(event.value());consent.set(String::new());} } }
            p { "Use 1–8 comma-separated tags with letters, digits, hyphens or underscores. Untagged jobs are disabled." }
            button { disabled: busy(), onclick: {
                let request = request.clone(); let identity = identity.clone();
                move |_| {let request=request.clone();let identity=identity.clone();busy.set(true);error.set(String::new());plan.set(None);result.set(None);consent.set(String::new());
                    spawn(async move {match script::desktop_provision_runner(&request,true).await {Ok(value)=>plan.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                }
            }, "Preview runner setup" }
            if let Some((_, value)) = current {
                CodeBlock { text: serde_json::to_string_pretty(&value).unwrap_or_default(), language: "json", label: "Copy runner plan" }
                p { "The runner receives Docker socket access and can run project jobs with control of the local Docker engine. Creation can download an image and persists after this window closes. Cancellation cannot undo completed GitLab or Docker changes." }
                ToggleField { label: "Authorize this project's runner and local Docker changes", checked: confirmed, disabled: busy(), onchange: {let identity=identity.clone();move |allow:bool| consent.set(if allow {identity.clone()}else{String::new()})} }
                button { disabled: busy() || !confirmed, onclick: {
                    let request = request.clone(); let identity = identity.clone();
                    move |_| { let mut request=request.clone();if let Some(fields)=request.as_object_mut(){fields.insert("consent".into(),json!(true));}let identity=identity.clone();busy.set(true);error.set(String::new());result.set(None);consent.set(String::new());
                        spawn(async move {match script::desktop_provision_runner(&request,false).await {Ok(value)=>result.set(Some((identity,value))),Err(why)=>error.set(why)}busy.set(false);});
                    }
                }, "Create and register runner" }
            }
            if let Some((key,value)) = result() {if key == identity {p {role:"status",{value.get("message").and_then(Value::as_str).unwrap_or_default()}}}}
            if busy() {p {role:"status","Preparing runner request…"}button {onclick:move |_| script::cancel_desktop_ask(),"Cancel runner request"}}
            if !error().is_empty() {p {role:"alert","{error}"}}
        }
    }
}
