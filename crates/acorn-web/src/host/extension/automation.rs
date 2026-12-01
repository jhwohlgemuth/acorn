//! Review the native-retained script snapshot before a one-use trusted automation run.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Automation() -> Element {
    let mut selected = use_signal(|| None::<Value>);
    let mut arguments = use_signal(|| "[]".to_string());
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut message = use_signal(String::new);
    let parsed = serde_json::from_str::<Vec<String>>(&arguments()).ok();
    let identity = json!({"sha256":selected().and_then(|value|value.get("sha256").cloned()),"arguments":arguments()}).to_string();
    let confirmed = consent() == identity;
    rsx! {
        details { class: "settings-section",
            summary { Icon { name: "code" } "Trusted automation" }
            p { "Run a local Rhai automation script you trust with your account's host permissions. It can write files and run native programs, including programs that access the network. This is not a sandbox. Use restricted checks in this section for inspection without host effects." }
            button { disabled: busy(), onclick: move |_| {
                busy.set(true);error.set(String::new());message.set(String::new());selected.set(None);consent.set(String::new());
                spawn(async move {match script::select_desktop_automation().await {Ok(value)=>selected.set(value),Err(why)=>error.set(why)}busy.set(false);});
            }, "Select local automation for review…" }
            if let Some(value) = selected() {
                p { "Selected: " {value.get("name").and_then(Value::as_str).unwrap_or_default()} }
                CodeBlock {text:value.get("content").and_then(Value::as_str).unwrap_or_default().to_string(),language:"text",label:"Copy selected automation source"}
                details {summary {Icon { name: "code" } "Source digest and host effects"}CodeBlock {text:serde_json::to_string_pretty(&json!({"sha256":value.get("sha256"),"effects":value.get("effects"),"working_directory":value.get("working_directory"),"limits":value.get("limits")})).unwrap_or_default(),language:"json",label:"Copy automation review"}}
                label {"Arguments (JSON array)" textarea {value:arguments(),disabled:busy(),maxlength:"16384",rows:3,spellcheck:"false",oninput:move |event|{arguments.set(event.value());consent.set(String::new());}}}
                p {"Use up to 16 literal string arguments. Relative paths resolve in a private temporary workspace, which is removed afterward. Scripts needing persistent files must use explicit paths. The selected source is captured once; later disk edits require reselection."}
                if parsed.is_none(){p {role:"alert","Arguments must be a JSON array of strings, for example [\"value\"]."}}
                ToggleField {label:"I reviewed this source and trust its host effects",checked:confirmed,disabled:busy()||parsed.is_none(),onchange:{let identity=identity.clone();move |allow:bool|consent.set(if allow{identity.clone()}else{String::new()})}}
                button {disabled:busy()||!confirmed||parsed.is_none(),onclick:move |_|{
                    let request=json!({"sha256":value.get("sha256"),"arguments":parsed,"consent":true});
                    busy.set(true);error.set(String::new());message.set(String::new());consent.set(String::new());selected.set(None);
                    spawn(async move {match script::run_desktop_automation(&request).await {
                        Ok(Some(value))=>message.set(value.get("message").and_then(Value::as_str).unwrap_or_default().to_string()),
                        Ok(None)=>message.set("Automation cancelled. Select the script again before another run.".into()),
                        Err(why)=>error.set(why),
                    }busy.set(false);});
                },"Confirm and run trusted automation…"}
                p {"A separate native confirmation is required. Each selection can run once. The two-minute deadline and cancellation stop the managed request but cannot reverse completed effects. Script output is withheld because it may contain private data."}
            }
            if busy(){p {role:"status","Waiting for automation…"}button {onclick:move |_|script::cancel_desktop_ask(),"Cancel automation"}}
            if !error().is_empty(){p {role:"alert","{error}"}}
            if !message().is_empty(){p {role:"status","{message}"}}
        }
    }
}
