//! Explicit configuration selection and consent for named outbound MCP tools.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
fn ArgumentFields(schema: Value, arguments: Value, disabled: bool, onchange: EventHandler<(String, Option<Value>)>) -> Element {
    let mut error = use_signal(String::new);
    let properties = schema.get("properties").and_then(Value::as_object).cloned().unwrap_or_default();
    let required = schema.get("required").and_then(Value::as_array).cloned().unwrap_or_default();
    rsx! {
        details { class:"settings-section",
            summary {Icon { name: "code" } "Argument fields"}
            p {class:"small muted","Edit common scalar fields here, or use JSON below for nested and advanced inputs. Fields update when you leave them. The server validates its complete schema."}
            for (name, property) in properties.iter().take(32) {
                {
                    let value=arguments.get(name).cloned();
                    let kind=property.get("type").and_then(Value::as_str).unwrap_or("");
                    let choices=property.get("enum").and_then(Value::as_array).filter(|choices|choices.len()<=128).cloned()
                        .or_else(||(kind=="boolean").then(||vec![json!(false),json!(true)]));
                    let label=if required.iter().any(|value|value.as_str()==Some(name)){format!("{name} (required)")}else{name.clone()};
                    if let Some(choices)=choices {
                        let selected=value.as_ref().map(Value::to_string).unwrap_or_default();
                        let field=name.clone();
                        rsx! {label {"{label}"
                            select {value:selected,disabled,onchange:move|event|{
                                let text=event.value();
                                if text.is_empty(){error.set(String::new());onchange.call((field.clone(),None));}
                                else{match serde_json::from_str::<Value>(&text){Ok(value)=>{error.set(String::new());onchange.call((field.clone(),Some(value)));},Err(_)=>error.set("Choose a value from the field list".into())}}
                            },option {value:"","Not set"}
                            for choice in choices {option {value:choice.to_string(),{choice.as_str().map(str::to_string).unwrap_or_else(||choice.to_string())}}}
                        }}}
                    }else if matches!(kind,"string"|"integer"|"number") {
                        let field=name.clone();
                        let kind=kind.to_string();
                        let text=value.as_ref().map(|value|value.as_str().map(str::to_string).unwrap_or_else(||value.to_string())).unwrap_or_default();
                        rsx! {label {"{label}"
                            input {r#type:if kind=="string"{"text"}else{"number"},step:if kind=="integer"{"1"}else{"any"},value:text,maxlength:"65536",disabled,
                                onchange:move|event|{
                                    let text=event.value();
                                    let parsed=if kind=="string"{Ok(Some(Value::String(text)))}else if text.is_empty(){Ok(None)}else{
                                        serde_json::from_str::<Value>(&text).ok().filter(|value|if kind=="integer"{value.is_i64()||value.is_u64()}else{value.is_number()})
                                            .map(Some).ok_or_else(||format!("{field} requires a valid {kind}; JSON arguments were not changed."))
                                    };
                                    match parsed {Ok(value)=>{error.set(String::new());onchange.call((field.clone(),value));},Err(why)=>error.set(why)}
                                }
                            }
                        }}
                    }else{rsx!{p {"{label}: edit this field in JSON."}}}
                }
                if let Some(description)=property.get("description").and_then(Value::as_str){p {class:"small muted","{description}"}}
                if arguments.get(name).is_some(){button {r#type:"button",disabled,onclick:{let name=name.clone();move |_|{error.set(String::new());onchange.call((name.clone(),None));}},"Remove {name}"}}
            }
            if properties.len()>32 {p {"Additional fields are available in the JSON editor."}}
            if !error().is_empty(){p {role:"alert","{error}"}}
        }
    }
}
fn change_argument(arguments: &str, name: &str, value: Option<Value>) -> Result<String, String> {
    serde_json::from_str::<Value>(arguments)
        .map_err(|_| "Repair the JSON arguments before editing fields".to_string())
        .and_then(|mut arguments| {
            arguments
                .as_object_mut()
                .ok_or_else(|| "Arguments must be a JSON object".to_string())
                .map(|fields| match value {
                    | Some(value) => {
                        fields.insert(name.to_string(), value);
                    }
                    | None => {
                        fields.remove(name);
                    }
                })
                .and_then(|()| serde_json::to_string_pretty(&arguments).map_err(|_| "Cannot encode tool arguments".to_string()))
        })
        .and_then(|text| {
            if text.len() <= 65536 {
                Ok(text)
            } else {
                Err("Tool arguments exceed 64 KiB".into())
            }
        })
}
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
    let mut catalog = use_signal(|| None::<(String, Vec<Value>)>);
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
    let remote = origin.is_some();
    let catalog_identity = json!({"id":id,"server":server(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
    let discovered = catalog().filter(|(scope, _)| scope == &catalog_identity).map(|(_, values)| values);
    let definition = discovered
        .as_ref()
        .and_then(|values| values.iter().find(|value| value["name"].as_str() == Some(tool().as_str())));
    let unavailable = discovered.is_some() && definition.is_none();
    let parsed = serde_json::from_str::<Value>(&arguments()).ok().filter(Value::is_object);
    let schema = definition.and_then(|value| value.get("inputSchema"));
    let missing = schema
        .and_then(|schema| schema.get("required"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| parsed.as_ref().is_none_or(|value| value.get(*name).is_none()))
        .collect::<Vec<_>>();
    let defaults = schema
        .and_then(|schema| schema.get("properties"))
        .and_then(Value::as_object)
        .map(|properties| {
            properties
                .iter()
                .filter_map(|(name, property)| property.get("default").map(|value| (name.clone(), value.clone())))
                .collect::<serde_json::Map<_, _>>()
        })
        .filter(|values| !values.is_empty())
        .and_then(|values| serde_json::to_string_pretty(&values).ok())
        .filter(|value| value.len() <= 65536);
    let identity = json!({"id":id,"server":server(),"tool":tool(),"arguments":arguments(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
    let confirmed = consent() == identity;
    let report = result().filter(|(snapshot, _)| snapshot == &identity).map(|(_, text)| text);
    rsx! {
        details { class: "desktop-section settings-section",
        summary { class: "settings-section-summary", h2 { Icon { name: "link" } "Outbound MCP tools" } }
        p { Abbreviated { text: "Select a trusted ACRE JSON configuration. ACORN lists and calls its allowlisted tools; mutation approval is disabled. Tool arguments are shared only after confirmation. Configurations stay in native memory until replaced or the app closes." } }
        ToggleField { label: "Trust this configuration to launch its configured processes or contact its servers", checked: trusted(), disabled: busy(), onchange: move |checked: bool| trusted.set(checked) }
        button { disabled: busy() || !trusted(), onclick: move |_| {
            busy.set(true); error.set(String::new()); status.set(String::new()); result.set(None);
            spawn(async move {
                match script::desktop_mcp(&json!({"kind":"select","trusted":true})).await {
                    Ok(Value::Null) => status.set("MCP configuration selection cancelled".into()),
                    Ok(value) => {
                        let first = value.get("servers").and_then(Value::as_array).and_then(|servers| servers.first());
                        server.set(first.and_then(|server| server.get("name")).and_then(Value::as_str).unwrap_or("").into());
                        tool.set(first.and_then(|server| server.get("tools")).and_then(Value::as_array).and_then(|tools| tools.first()).and_then(Value::as_str).unwrap_or("").into());
                        configuration.set(value); arguments.set("{}".into()); catalog.set(None); consent.set(String::new()); use_credential.set(false);
                    },
                    Err(message) => error.set(message),
                }
                trusted.set(false); busy.set(false);
            });
        }, "Select MCP configuration" }
        if id.is_some() {
            p { "Configuration: " {current.get("name").and_then(Value::as_str).unwrap_or("")} }
            ChoiceField { label: "MCP server", value: server(), disabled: busy(), choices: servers.iter().filter_map(|item| item.get("name").and_then(Value::as_str)).map(|value| (value.into(), value.into(), "")).collect(), width: 160, widths: Vec::new(), onchange: move |value: String| { server.set(value); tool.set(String::new()); arguments.set("{}".into()); use_credential.set(false); consent.set(String::new()); result.set(None); } }
            if let Some(origin) = origin { p { "Server origin: {origin}" } } else { p { "Transport: local process" } }
            ChoiceField { label: "MCP tool", value: tool(), disabled: busy(), choices: core::iter::once((String::new(), "Select a tool".into(), "")).chain(tools.iter().filter_map(Value::as_str).map(|value| (value.into(), value.into(), ""))).collect(), width: 160, widths: Vec::new(), onchange: move |value: String| { tool.set(value); arguments.set("{}".into()); consent.set(String::new()); result.set(None); } }
            if let Some(values) = &discovered { p { role: "status", "{values.len()} authorized live tools" } }
            if unavailable && !tool().is_empty() { p { role: "status", "This configured tool was not returned by the server. Refresh the list or select another tool." } }
            if let Some(definition) = definition {
                p { {definition.get("description").and_then(Value::as_str).unwrap_or("No description supplied.")} }
                if let Some(schema) = definition.get("inputSchema") {
                    details { summary { Icon { name: "code" } "Review input schema" } CodeBlock { text: serde_json::to_string_pretty(schema).unwrap_or_default(), language: "json" } }
                }
            } else if discovered.is_none() { p { class: "small muted", "List tools to inspect the current server description and input schema before calling." } }
            if let (Some(schema),Some(parsed))=(schema,parsed.as_ref()) {
                ArgumentFields {key:"{catalog_identity}:{tool()}",schema:schema.clone(),arguments:parsed.clone(),disabled:busy(),onchange:move|(name,value):(String,Option<Value>)|{
                    match change_argument(&arguments(),&name,value){Ok(next)=>{arguments.set(next);consent.set(String::new());error.set(String::new());result.set(None);},Err(why)=>error.set(why)}
                }}
            }
            label { "JSON arguments" textarea { "aria-label": "MCP arguments", value: arguments(), maxlength: "65536", disabled: busy(), oninput: move |event| { arguments.set(event.value()); consent.set(String::new()); } } }
            if parsed.is_none() { p { role: "alert", "Tool arguments must be a JSON object." } }
            if !missing.is_empty() { p { role: "status", "Required fields: " {missing.join(", ")} } }
            if let Some(defaults) = defaults {
                button { disabled: busy(), onclick: move |_| { arguments.set(defaults.clone()); consent.set(String::new()); result.set(None); }, "Use schema defaults" }
                p { class: "small muted", "Replaces the arguments with the server's declared defaults. Review them and fill any required fields before confirming." }
            }
            ToggleField { label: "MCP offline mode", checked: offline(), disabled: busy(), onchange: move |checked: bool| { offline.set(checked); consent.set(String::new()); } }
            p { "Offline mode permits eligible local process tools. HTTP servers are unavailable offline." }
            ToggleField { label: "Use saved MCP endpoint credential", checked: use_credential(), disabled: busy() || !remote, onchange: move |checked: bool| { use_credential.set(checked); consent.set(String::new()); } }
            if use_credential() { label { "Credential profile" input { "aria-label": "MCP credential profile", value: profile(), maxlength: "64", disabled: busy(), oninput: move |event| { profile.set(event.value()); consent.set(String::new()); } } } }
            ToggleField { label: "Allow this MCP server to receive the displayed tool arguments", checked: confirmed, disabled: busy(), onchange: move |checked: bool| consent.set(if checked {identity.clone()} else {String::new()}) }
            for kind in ["list", "call"] {
                button { disabled: busy() || !confirmed || (remote && offline()) || (kind == "call" && (parsed.is_none() || !missing.is_empty() || tool().is_empty() || unavailable)), onclick: move |_| {
                    let catalog_scope = json!({"id":id,"server":server(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
                    let snapshot = json!({"id":id,"server":server(),"tool":tool(),"arguments":arguments(),"offline":offline(),"profile":profile(),"credential":use_credential()}).to_string();
                    let operation = if kind == "list" { json!({"kind":"list","server":server()}) } else {json!({"kind":"call","server":server(),"tool":tool(),"arguments":serde_json::from_str::<Value>(&arguments()).unwrap_or(Value::Null)})};
                    let request = json!({"kind":"run","request":{"id":id,"consent":true,"offline":offline(),"credential_profile":use_credential().then_some(profile()),"operation":operation}});
                    busy.set(true); error.set(String::new()); status.set(String::new()); result.set(None);
                    spawn(async move {
                        match script::desktop_mcp(&request).await {
                            Ok(value) => {
                                if kind == "list" { catalog.set(value.as_array().map(|values| (catalog_scope, values.clone()))); }
                                result.set(Some((snapshot, serde_json::to_string_pretty(&value).unwrap_or_default())));
                            },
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
        if let Some(report) = report { details { open: true, summary { Icon { name: "code" } "MCP result" } CodeBlock { text: report, language: "json" } } }
        }
    }
}
