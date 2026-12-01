//! Review integration artifacts before explicitly saving or deploying them.
use crate::{
    script,
    syntax::CodeBlock,
    ui::{Icon, ToggleField},
};
use dioxus::prelude::*;
use serde_json::{json, Value};

pub(super) mod bot;
mod runner;

#[component]
pub(super) fn Provision() -> Element {
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut consent = use_signal(|| false);
    let mut saved = use_signal(|| None::<Value>);
    let mut message = use_signal(String::new);
    let mut plan = use_signal(|| None::<Value>);
    rsx! {
        details { class: "desktop-section settings-section",
            summary { class: "settings-section-summary", h2 { Icon { name: "folder-open" } "Integration setup" } }
            p { "Preview the MCP bundle manifest for this app's verified CLI companion. Review its tools, runtime and platform compatibility before saving the manifest or creating a complete bundle." }
            p { "Preview stays offline and does not create a bundle, update a Kitfile, start a server or install anything. Bundle creation packages the pinned companion for this computer’s platform. Generate service secrets in Protected credentials. Review GitLab runner setup below; configure bots on the Bot page." }
            button { disabled: busy(), onclick: move |_| {
                busy.set(true); error.set(String::new()); plan.set(None); consent.set(false); saved.set(None); message.set(String::new());
                spawn(async move {
                    match script::run_desktop_local(&json!({"kind":"mcpplan"})).await {
                        Ok(value) => plan.set(Some(value)),
                        Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }, "Preview MCP bundle" }
            if let Some(value) = plan() {
                if let Some(manifest) = value.get("manifest") {
                    if let Ok(content) = serde_json::to_string_pretty(manifest) {
                        CodeBlock { text: content.clone(), language: "json", label: "Copy MCP manifest" }
                        button { disabled: busy(), onclick: move |_| script::download_result(&content, "manifest.json", "application/json"), "Save manifest…" }
                    }
                }
                if let Some(content) = value.get("content").and_then(Value::as_str) {
                    details { summary { Icon { name: "folder-open" } "Bundle plan" } CodeBlock { text: content.to_owned(), language: "text", label: "Copy MCP bundle plan" } }
                }
                p { "The complete bundle includes this manifest and the pinned executable. It is platform-specific and may be large (maximum 512 MiB). Creation stays offline, takes at most two minutes, and does not install or start a server." }
                ToggleField { label: "Package the reviewed companion into an MCP bundle", checked: consent(), disabled: busy(), onchange: move |value| consent.set(value) }
                button { disabled: busy() || !consent(), onclick: move |_| {
                    busy.set(true); error.set(String::new()); saved.set(None); message.set(String::new()); consent.set(false);
                    spawn(async move {
                        match script::desktop_mcp_bundle().await {
                            Ok(Some(value)) => saved.set(Some(value)),
                            Ok(None) => message.set("Bundle save cancelled.".into()),
                            Err(why) => error.set(why),
                        }
                        busy.set(false);
                    });
                }, "Create and save MCP bundle…" }
            }
            if let Some(value) = saved() {
                p { role: "status", {value.get("message").and_then(Value::as_str).unwrap_or_default()} }
                p { "Saved " {value.get("bytes").and_then(Value::as_u64).unwrap_or_default().to_string()} " bytes." }
                CodeBlock { text: value.get("sha256").and_then(Value::as_str).unwrap_or_default().to_string(), language: "text", label: "Copy bundle SHA-256" }
            }
            if !message().is_empty() { p { role: "status", "{message}" } }
            if busy() { p { role: "status", "Preparing MCP bundle…" } button { onclick: move |_| script::cancel_desktop_ask(), "Cancel preview" } }
            runner::Runner {}
            if !error().is_empty() { p { role: "alert", "{error}" } }
        }
    }
}
