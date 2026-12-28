//! Explicit controls for desktop-owned authenticated loopback servers.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, NumberStepper, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Servers() -> Element {
    let mut protocol = use_signal(|| "rpc".to_string());
    let mut port = use_signal(|| "8001".to_string());
    let mut profile = use_signal(|| "default".to_string());
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut status = use_signal(|| None::<Value>);
    let valid_port = port().parse::<u16>().ok().filter(|value| *value >= 1024);
    let identity = json!({"protocol":protocol(),"port":port(),"profile":profile()}).to_string();
    let confirmed = consent() == identity;
    let active = status().is_some_and(|value| value.get("active").and_then(Value::as_bool) == Some(true));
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "database" } "Local protocol server" } }
            p { Abbreviated { text: "Start an authenticated, read-only server on this computer. It stops when this desktop window closes. Other ACORN tools work independently." } }
            ChoiceField { label: "Protocol", value: protocol(), disabled: busy() || active, choices: vec![("rpc".into(), "JSON-RPC".into(), ""), ("grpc".into(), "gRPC".into(), "")], width: 100, widths: Vec::new(), onchange: move |value: String| { port.set(if value == "grpc" {"50051"} else {"8001"}.into()); protocol.set(value); consent.set(String::new()); } }
            label { "Port" NumberStepper { label: "Local server port", value: port(), fallback: 8001.0, min: Some(1024.0), max: Some(65535.0), disabled: busy() || active, onchange: move |value| {port.set(value); consent.set(String::new());} } }
            label { "Credential profile" input { "aria-label": "Local server credential profile", maxlength: "64", value: profile(), disabled: busy() || active, oninput: move |event| {profile.set(event.value()); consent.set(String::new());} } }
            p { "Save an Endpoint bearer credential in Protected credentials for origin http://127.0.0.1:{port} and this profile. Clients must use the same token. It is never shown in status or logs." }
            p { class: "muted small", "Only loopback binding is available. Mutation, inference and external-system operations are disabled. MCP uses stdio through a client configuration; bot hosting needs its separate deployment configuration." }
            ToggleField { label: "Start the displayed listener using this saved credential", checked: confirmed, disabled: busy() || active, onchange: move |checked: bool| consent.set(if checked {identity.clone()} else {String::new()}) }
            div { class: "actions",
                for action in ["start", "status", "stop"] {
                    button { disabled: busy() || (action == "start" && (active || !confirmed || valid_port.is_none() || profile().is_empty())), onclick: move |_| {
                        let request = if action == "start" { json!({"kind":action,"consent":true,"protocol":protocol(),"port":valid_port,"profile":profile()}) } else { json!({"kind":action}) };
                        busy.set(true); error.set(String::new());
                        spawn(async move {
                            match script::desktop_server(&request).await {
                                Ok(value) => status.set(Some(value)),
                                Err(message) => error.set(message),
                            }
                            consent.set(String::new()); busy.set(false);
                        });
                    }, match action { "start" => "Start server", "stop" => "Stop server", _ => "Refresh status" } }
                }
            }
            if busy() { p { role: "status", "Updating server state…" } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            if let Some(status) = status() { CodeBlock { text: serde_json::to_string_pretty(&status).unwrap_or_default(), language: "json", label: "Copy server status" } }
        }
    }
}
