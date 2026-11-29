//! Native capabilities within the shared application; browser tools remain independent.
use crate::{desktop_chat, script};
use dioxus::prelude::*;

mod credentials;
mod export;
mod local;
mod mcp;

#[component]
pub(crate) fn Host() -> Element {
    let mut busy = use_signal(|| false);
    let mut status = use_signal(String::new);
    let mut error = use_signal(String::new);
    rsx! {
        div { class: "card",
            if desktop_chat::available() {
                h2 { "Desktop companion" }
                p { "ACORN uses its bundled command-line companion for native operations. Verify it before troubleshooting an agent connection." }
                button { disabled: busy(), onclick: move |_| {
                    busy.set(true); status.set(String::new()); error.set(String::new());
                    spawn(async move {
                        match script::desktop_companion_status().await {
                            Ok(version) => status.set(format!("ACORN {version}: version and integrity verified.")),
                            Err(message) => error.set(message),
                        }
                        busy.set(false);
                    });
                }, if busy() { "Verifying…" } else { "Verify companion" } }
                if !status().is_empty() { p { role: "status", "{status}" } }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                h2 { "Available now" }
                ul {
                    li { "Open a file or folder and save text using the toolbar’s native dialogs." }
                    li { "Use Oakley to validate the selected research activity and discuss its findings with an installed agent or an OpenAI-compatible endpoint, including local Ollama." }
                    li { "List and call allowlisted MCP tools from a trusted native-selected configuration." }
                }
                p { "Oakley asks before sharing content. Agent replies cannot edit files. Cancel stops the active request." }
                local::LocalChecks {}
                export::NativeExport {}
                credentials::Credentials {}
                mcp::McpTools {}
                h2 { "Still in development" }
                p { "Repository intake, model setup and managed services remain in development." }
            } else {
                h2 { "Desktop features unavailable in this browser" }
                p { "Native file dialogs and installed agents require the ACORN desktop application. The browser’s local tools remain available." }
            }
        }
    }
}
