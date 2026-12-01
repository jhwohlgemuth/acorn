//! Explicit shared read-only bot observation dashboard.
use crate::{
    desktop_chat, script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(crate) fn Bot() -> Element {
    let native = desktop_chat::available();
    let mut origin = use_signal(String::new);
    let mut profile = use_signal(|| "default".to_string());
    let mut token = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut status = use_signal(|| Value::Null);
    let identity = json!({"origin":origin(),"profile":profile(),"token":token()}).to_string();
    use_future(move || async move {
        loop {
            match script::bot_status().await {
                | Ok(value) => status.set(value),
                | Err(_) => {}
            }
        }
    });
    use_drop(script::disconnect_bot);
    rsx! {
        details {class:"desktop-section settings-section",open:true,summary {class:"settings-section-summary",h2 {Icon {name:"bot"}"Bot status"}}
            p {"Connect to a configured GitLab bot to observe readiness, polling and worker activity. This does not start the bot or run queued work. Connections are manual; reconnect after an expired or interrupted stream to obtain fresh state."}
            label {"Bot origin" input {value:origin(),disabled:busy(),placeholder:"https://bot.example.org",maxlength:"2048",oninput:move |event|{script::disconnect_bot();origin.set(event.value());consent.set(String::new());status.set(Value::Null);}}}
            if native {
                label {"Credential profile" input {value:profile(),disabled:busy(),maxlength:"128",oninput:move |event|{script::disconnect_bot();profile.set(event.value());consent.set(String::new());}}}
                p {class:"muted small","Save the dedicated observation bearer as an Endpoint credential for this exact origin/profile. The token stays native."}
            } else {
                label {"Observation token" input {r#type:"password",value:token(),disabled:busy(),maxlength:"4096",autocomplete:"off",oninput:move |event|{token.set(event.value());consent.set(String::new());}}}
                p {class:"muted small","The token is used only for this connection, cleared from the form and never saved or put in a URL. The bot must allow this browser origin. Redirects are refused."}
            }
            ToggleField {label:"Connect to this bot using the selected observation credential",checked:consent()==identity,disabled:busy(),onchange:{let identity=identity.clone();move |value:bool|consent.set(if value{identity.clone()}else{String::new()})}}
            div {class:"actions",
                button {disabled:busy()||consent()!=identity||origin().is_empty(),onclick:move |_|{
                    let request=if native {json!({"kind":"connect","origin":origin(),"profile":profile(),"consent":true})}else{json!({"kind":"connect","origin":origin(),"token":token(),"consent":true})};
                    busy.set(true);error.set(String::new());consent.set(String::new());token.set(String::new());
                    spawn(async move {match script::control_bot(&request).await {Ok(value)=>status.set(value),Err(why)=>error.set(why)}busy.set(false);});
                },"Connect / reconnect"}
                button {onclick:move |_|{script::disconnect_bot();consent.set(String::new());},"Disconnect"}
            }
            if let Some(message)=status().get("message").and_then(Value::as_str){p {role:"status","{message}"}}
            if let Some(snapshot)=status().get("snapshot").filter(|value|value.is_object()) {
                if status().get("active").and_then(Value::as_bool)!=Some(true){p {class:"muted small","Last received snapshot; this connection is not live."}}
                dl {
                    dt {"Ready"}dd {if snapshot.pointer("/webhook/ready").and_then(Value::as_bool)==Some(true){"Yes"}else{"No"}}
                    dt {"Polling cycles"}dd {{snapshot.get("poll_count").and_then(Value::as_u64).unwrap_or(0).to_string()}}
                    dt {"Processed notes"}dd {{snapshot.get("processed_count").and_then(Value::as_u64).unwrap_or(0).to_string()}}
                    dt {"Active workers"}dd {{snapshot.pointer("/webhook/active_claims").and_then(Value::as_u64).unwrap_or(0).to_string()}}
                }
                if snapshot.get("last_error").is_some_and(|value|!value.is_null()){p {role:"status","A bot operation failed. Inspect bot logs for details."}}
                details {summary {Icon {name:"list"}"Snapshot details"}CodeBlock {text:serde_json::to_string_pretty(snapshot).unwrap_or_default(),language:"json",label:"Copy bot snapshot"}}
            }
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
