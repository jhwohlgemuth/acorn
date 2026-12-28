//! Manual local daemon observation and reviewed job controls.
use crate::{
    abbreviation::Abbreviated,
    script,
    syntax::CodeBlock,
    ui::{ChoiceField, Icon, NumberStepper, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

#[component]
pub(super) fn Daemon() -> Element {
    let mut action = use_signal(|| "list".to_string());
    let mut port = use_signal(|| "8001".to_string());
    let mut job = use_signal(String::new);
    let mut limit = use_signal(|| "20".to_string());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut consent = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let mutation = ["pause", "reload", "resume", "run"].contains(&action().as_str());
    let needs_job = !["list", "reload"].contains(&action().as_str());
    let parsed_port = port().parse::<u16>().ok().filter(|port| *port > 0);
    let parsed_limit = limit().parse::<u8>().ok().filter(|limit| (1..=100).contains(limit));
    let key = json!({"action":action(),"port":port(),"job":if needs_job {job()} else {String::new()},"limit":if action() == "history" {Some(limit())} else {None}}).to_string();
    let confirmed = consent() == key;
    rsx! {
        details { class: "desktop-section settings-section", open: true,
            summary { class: "settings-section-summary", h2 { Icon { name: "settings" } "Local daemon" } }
            p { "Connect to an existing acornd service under your account on macOS or Linux. The CLI uses its owner-verified local socket and protected token; no token enters this page." }
            ServiceControls {}
            h3 { class: "section-heading", Icon { name: "list" } "Jobs" }
            p { "Nothing connects automatically. Read job state or explicitly authorize an action below." }
            label { class: "field", "Configured RPC port" NumberStepper { label: "Configured RPC port", value: port(), fallback: 8001.0, min: Some(1.0), max: Some(65535.0), disabled: busy(), onchange: move |value| port.set(value) } }
            ChoiceField { label: "Daemon action", value: action(), choices: [("list", "List jobs"), ("status", "Job status"), ("history", "Run history"), ("run", "Run job"), ("pause", "Pause job"), ("resume", "Resume job"), ("reload", "Reload jobs")].into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(), width: 90, widths: Vec::new(), disabled: busy(), onchange: move |value: String| action.set(value) }
            if needs_job { label { class: "field", "Job identifier" input { value: job(), maxlength: "128", disabled: busy(), oninput: move |event| job.set(event.value()) } } }
            if action() == "history" { label { class: "field", "History entries" NumberStepper { label: "History entries", value: limit(), fallback: 20.0, min: Some(1.0), max: Some(100.0), disabled: busy(), onchange: move |value| limit.set(value) } } }
            if mutation {
                p { "Review: {action} on local port {port}." if needs_job { " Job: {job}." } }
                p { "Run and resume may execute configured jobs that access files or external services. Reload uses the running daemon's existing configuration. Cancelling the request does not undo an accepted action; inspect status before retrying." }
                ToggleField { label: "I reviewed and authorize this daemon action", checked: confirmed, disabled: busy(), onchange: { let key = key.clone(); move |allow: bool| consent.set(if allow {key.clone()} else {String::new()}) } }
            }
            button { disabled: busy() || parsed_port.is_none() || (needs_job && job().trim().is_empty()) || (action() == "history" && parsed_limit.is_none()) || (mutation && !confirmed), onclick: {
                let key = key.clone();
                move |_| {
                    let key = key.clone();
                    let mut operation = json!({"action":action()});
                    if let Some(fields) = operation.as_object_mut() {
                        if needs_job { fields.insert("job".into(), json!(job())); }
                        if mutation { fields.insert("consent".into(), json!(confirmed)); }
                        if action() == "history" { fields.insert("limit".into(), json!(parsed_limit)); }
                    }
                    let request = json!({"kind":"daemon","request":{"port":parsed_port,"operation":operation}});
                    busy.set(true); error.set(String::new()); result.set(None); consent.set(String::new());
                    spawn(async move {
                        match script::run_desktop_local(&request).await {
                            Ok(value) => result.set(Some((key, value))),
                            Err(why) => error.set(why),
                        }
                        busy.set(false);
                    });
                }
            }, if mutation { "Apply reviewed action" } else { "Read daemon state" } }
            if let Some((captured, value)) = result() {
                if captured == key {
                    p { role: "status", "Daemon response received. Refresh to read current state." }
                    CodeBlock { text: serde_json::to_string_pretty(&value).unwrap_or_default(), language: "json", label: "Copy daemon response" }
                } else { p { class: "muted", "Connection or operation changed. Run the current request for an updated response." } }
            }
            if busy() { p { role: "status", "Contacting local daemon…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel daemon request" } }
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
#[component]
fn ServiceControls() -> Element {
    let mut action = use_signal(|| "status".to_string());
    let mut consent = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut result = use_signal(|| None::<(String, Value)>);
    let capabilities = use_resource(|| async { script::desktop_daemon_service(&json!({"action":"capabilities","consent":false})).await });
    let capabilities = capabilities.read().clone();
    let platform = capabilities
        .as_ref()
        .and_then(|value| value.as_ref().ok())
        .and_then(|value| value.as_ref());
    let changes_supported = platform.and_then(|value| value.get("mutations")).and_then(Value::as_bool) == Some(true);
    let status_supported = platform.and_then(|value| value.get("status")).and_then(Value::as_bool) == Some(true);
    let mutation = action() != "status";
    let confirmed = consent() == action();
    let choices = if changes_supported {
        vec![
            ("status", "Service status"),
            ("install", "Install and start"),
            ("start", "Start"),
            ("stop", "Stop"),
            ("restart", "Restart"),
            ("uninstall", "Uninstall"),
        ]
    } else {
        vec![("status", "Service status")]
    };
    rsx! {
        h3 { class: "section-heading", Icon { name: "database" } "Service" }
        p { "Uses the version-matched daemon bundled with this app. Reading status does not start a service." }
        if platform.and_then(|value| value.get("platform")).and_then(Value::as_str) == Some("macos") {
            p { Abbreviated { text: "macOS uses a system LaunchDaemon running as your unprivileged account. Service changes request administrator authorization through macOS; ACORN never receives the administrator password. Existing owner-only configuration and daemon token files are required for installation." } }
        } else if changes_supported {
            p { "Linux uses your user service manager." }
        }
        if changes_supported {
            p { "Installation selects an existing private ACRE configuration and starts its configured listeners and jobs. Keep the installed application at its current location while the service is registered." }
        }
        ChoiceField { label: "Service action", value: action(), choices: choices.into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(), width: 100, widths: Vec::new(), disabled: busy() || !status_supported, onchange: move |value: String| {action.set(value); consent.set(String::new());} }
        if mutation {
            p { "Review: {action}. This changes the registered daemon service. Start, install and restart may run configured jobs that access files and external services. Uninstall removes the service registration and leaves your configuration and data in place. Cancelling does not undo an accepted action." }
            ToggleField { label: "I authorize this service action", checked: confirmed, disabled: busy(), onchange: move |allow: bool| consent.set(if allow {action()} else {String::new()}) }
        }
        button { disabled: busy() || !status_supported || (mutation && (!changes_supported || !confirmed)), onclick: move |_| {
            let captured = action();
            let request = json!({"action":captured,"consent":confirmed});
            busy.set(true); error.set(String::new()); result.set(None); consent.set(String::new());
            spawn(async move {
                match script::desktop_daemon_service(&request).await {
                    Ok(Some(value)) => result.set(Some((captured, value))),
                    Ok(None) => {},
                    Err(why) => error.set(why),
                }
                busy.set(false);
            });
        }, if mutation { "Apply service action" } else { "Read service status" } }
        if busy() { p { role: "status", "Waiting for service manager…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel service request" } }
        if let Some((captured, value)) = result() {
            if captured == action() { p { role: "status", "{value[\"message\"].as_str().unwrap_or_default()}" } }
        }
        if let Some(Err(why)) = capabilities { p { role: "alert", "{why}" } }
        if !error().is_empty() { p { role: "alert", "{error}" } }
    }
}
