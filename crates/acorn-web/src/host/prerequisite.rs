//! User-started prerequisite inspection and acquisition.
use crate::{
    script,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Prerequisites() -> Element {
    let mut tool = use_signal(|| "chromium".to_string());
    let mut status = use_signal(|| None::<Value>);
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let current = status().filter(|value| value.get("tool").and_then(Value::as_str) == Some(tool().as_str()));
    let destination = current
        .as_ref()
        .and_then(|value| value.get("destination"))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let consent_key = json!({"tool":tool(),"destination":destination}).to_string();
    let confirmed = consent() == consent_key;
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "download" } "Native prerequisites" } }
            p { "Inspect Chromium for PDF exports or Vale for prose checks using the offline CLI resolver. Inspection never downloads software; it may initialize managed cache metadata." }
            ChoiceField { label: "Prerequisite", value: tool(), disabled: busy(), choices: vec![("chromium".into(),"Chromium".into(),"PDF renderer"),("vale".into(),"Vale".into(),"Prose checker")], width: 100, widths: Vec::new(), onchange: move |value| {tool.set(value); status.set(None); consent.set(String::new()); error.set(String::new());} }
            button { disabled: busy(), onclick: move |_| {
                let selected = tool();
                busy.set(true); error.set(String::new()); status.set(None); consent.set(String::new());
                spawn(async move {
                    let request = json!({"kind":"prerequisite","request":{"tool":selected,"action":"inspect","consent":false}});
                    match script::run_desktop_local(&request).await { Ok(value) => status.set(Some(value)), Err(why) => error.set(why) }
                    busy.set(false);
                });
            }, "Inspect installed prerequisite" }
            if let Some(value) = current {
                p { role: "status", if value.get("available").and_then(Value::as_bool) == Some(true) { "Available through the companion." } else { "Not resolved. Check the message below before installing." } }
                p { {value.get("message").and_then(Value::as_str).unwrap_or_default()} }
                p { "Managed cache destination: " code { "{destination}" } }
                p { "Installation uses the CLI's pinned upstream version and download policy. Download size is not estimated here; Chromium can require substantial disk space. Upstream software and rule-package licenses apply. No model or inference session is started." }
                ToggleField { label: "Allow downloading this prerequisite to the displayed cache", checked: confirmed, disabled: busy(), onchange: move |allow| consent.set(if allow { consent_key.clone() } else { String::new() }) }
                button { disabled: busy() || !confirmed || destination.is_empty(), onclick: move |_| {
                    let selected = tool();
                    busy.set(true); error.set(String::new()); consent.set(String::new());
                    spawn(async move {
                        let request = json!({"kind":"prerequisite","request":{"tool":selected,"action":"install","consent":true}});
                        match script::run_desktop_local(&request).await { Ok(value) => status.set(Some(value)), Err(why) => {status.set(None); error.set(why);} }
                        busy.set(false);
                    });
                }, "Install or resolve prerequisite" }
            }
            p { "After Chromium installation, use Check PDF renderer on the Export page. For prose checks, select an existing Vale folder containing its executable and .vale.ini when prompted." }
            if busy() { p { role: "status", "Inspecting or acquiring prerequisite… Installation can take up to ten minutes." } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel prerequisite operation" } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
