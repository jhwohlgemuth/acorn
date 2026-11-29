//! Explicit configuration selection and consent for named outbound MCP tools.
use crate::script;
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn McpTools() -> Element {
    let mut busy = use_signal(|| false);
    let mut trusted = use_signal(|| false);
    let mut configuration = use_signal(|| Value::Null);
    let mut server = use_signal(String::new);
    let mut tool = use_signal(String::new);
    let mut arguments = use_signal(|| "{}".to_string());
    let mut offline = use_signal(|| true);
    let mut profile = use_signal(|| "default".to_string());
    let mut use_credential = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let mut error = use_signal(String::new);
    let mut status = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, String)>);
    let current = configuration();
    let id = current.get("id").and_then(Value::as_u64);
    let servers = current.get("servers").and_then(Value::as_array).cloned().unwrap_or_default();
    let selected = servers
        .iter()
        .find(|item| item.get("name").and_then(Value::as_str) == Some(server().as_str()));
    let tools = selected
        .and_then(|item| item.get("tools"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let origin = selected.and_then(|item| item.get("origin")).and_then(Value::as_str).map(str::to_string);
    let parsed = serde_json::from_str::<Value>(&arguments()).ok().filter(Value::is_object);
    let identity = json!({"id":id,"server":server(),"tool":tool(),"arguments":arguments(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
    let confirmed = consent() == identity;
    let report = result().filter(|(snapshot, _)| snapshot == &identity).map(|(_, text)| text);
    rsx! {
        h2 { "Outbound MCP tools" }
        p { "Select a trusted ACRE JSON configuration. ACORN lists and calls its allowlisted tools; mutation approval is disabled. Tool arguments are shared only after confirmation. Configurations stay in native memory until replaced or the app closes." }
        label { input { r#type: "checkbox", checked: trusted(), disabled: busy(), onchange: move |event| trusted.set(event.checked()) } "Trust this configuration to launch its configured processes or contact its servers" }
        button { disabled: busy() || !trusted(), onclick: move |_| {
            busy.set(true); error.set(String::new()); status.set(String::new()); result.set(None);
            spawn(async move {
                match script::desktop_mcp(&json!({"kind":"select","trusted":true})).await {
                    Ok(Value::Null) => status.set("MCP configuration selection cancelled".into()),
                    Ok(value) => {
                        let first = value.get("servers").and_then(Value::as_array).and_then(|servers| servers.first());
                        server.set(first.and_then(|server| server.get("name")).and_then(Value::as_str).unwrap_or("").into());
                        tool.set(first.and_then(|server| server.get("tools")).and_then(Value::as_array).and_then(|tools| tools.first()).and_then(Value::as_str).unwrap_or("").into());
                        configuration.set(value); consent.set(String::new()); use_credential.set(false);
                    },
                    Err(message) => error.set(message),
                }
                trusted.set(false); busy.set(false);
            });
        }, "Select MCP configuration" }
        if id.is_some() {
            p { "Configuration: " {current.get("name").and_then(Value::as_str).unwrap_or("")} }
            label { "Server" select { "aria-label": "MCP server", value: server(), disabled: busy(), onchange: move |event| { server.set(event.value()); tool.set(String::new()); consent.set(String::new()); result.set(None); },
                for item in &servers { option { value: item.get("name").and_then(Value::as_str).unwrap_or(""), {item.get("name").and_then(Value::as_str).unwrap_or("")} } }
            } }
            if let Some(origin) = origin { p { "Server origin: {origin}" } }
            label { "Tool" select { "aria-label": "MCP tool", value: tool(), disabled: busy(), onchange: move |event| { tool.set(event.value()); consent.set(String::new()); },
                option { value: "", "Select a tool" }
                for item in tools { option { value: item.as_str().unwrap_or(""), {item.as_str().unwrap_or("")} } }
            } }
            label { "JSON arguments" textarea { "aria-label": "MCP arguments", value: arguments(), maxlength: "65536", disabled: busy(), oninput: move |event| { arguments.set(event.value()); consent.set(String::new()); } } }
            if parsed.is_none() { p { role: "alert", "Tool arguments must be a JSON object." } }
            label { input { r#type: "checkbox", checked: offline(), disabled: busy(), onchange: move |event| { offline.set(event.checked()); consent.set(String::new()); } } "MCP offline mode" }
            p { "Offline mode permits eligible local process tools. HTTP servers are unavailable offline." }
            label { input { r#type: "checkbox", checked: use_credential(), disabled: busy(), onchange: move |event| { use_credential.set(event.checked()); consent.set(String::new()); } } "Use saved MCP endpoint credential" }
            if use_credential() { label { "Credential profile" input { "aria-label": "MCP credential profile", value: profile(), maxlength: "64", disabled: busy(), oninput: move |event| { profile.set(event.value()); consent.set(String::new()); } } } }
            label { input { r#type: "checkbox", checked: confirmed, disabled: busy(), onchange: move |event| consent.set(if event.checked() {identity.clone()} else {String::new()}) } "Allow this MCP server to receive the displayed tool arguments" }
            for kind in ["list", "call"] {
                button { disabled: busy() || !confirmed || (kind == "call" && (parsed.is_none() || tool().is_empty())), onclick: move |_| {
                    let snapshot = json!({"id":id,"server":server(),"tool":tool(),"arguments":arguments(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
                    let operation = if kind == "list" { json!({"kind":"list","server":server()}) } else {json!({"kind":"call","server":server(),"tool":tool(),"arguments":serde_json::from_str::<Value>(&arguments()).unwrap_or(Value::Null)})};
                    let request = json!({"kind":"run","request":{"id":id,"consent":true,"offline":offline(),"credential_profile":use_credential().then_some(profile()),"operation":operation}});
                    busy.set(true); error.set(String::new()); status.set(String::new()); result.set(None);
                    spawn(async move {
                        match script::desktop_mcp(&request).await {
                            Ok(value) => result.set(Some((snapshot, serde_json::to_string_pretty(&value).unwrap_or_default()))),
                            Err(message) => error.set(message),
                        }
                        busy.set(false);
                    });
                }, if kind == "list" { "List MCP tools" } else { "Call MCP tool" } }
            }
        }
        if busy() { p { role: "status", "Running MCP operation…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel MCP operation" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
        if !status().is_empty() { p { role: "status", "{status}" } }
        if let Some(report) = report { details { open: true, summary { "MCP result" } pre { "{report}" } } }
    }
}
