//! Shared Oakley interface with context review and native agent capabilities.
use crate::{script, ui::Icon};
use acorn_web::session::{Selection, Workspace};
use dioxus::prelude::*;
use serde_json::{json, Value};

pub(crate) fn available() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &"__TAURI_INTERNALS__".into()).unwrap_or(false)
}

#[component]
pub(crate) fn DesktopFiles() -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut busy = use_signal(|| false);
    rsx! {
        button { disabled: busy(), onclick: move |_| {
            busy.set(true);
            spawn(async move {
                match script::open_desktop_folder().await {
                    Ok(Some(selection)) => { let loaded = workspace.read().replace(selection); workspace.set(loaded); },
                    Ok(None) => {},
                    Err(why) => script::notify_workspace_save_failure(&why),
                }
                busy.set(false);
            });
        }, "Open folder" }
        button { disabled: busy(), onclick: move |_| {
            busy.set(true);
            spawn(async move {
                match script::open_desktop_text().await {
                    Ok(Some(file)) => {
                        let loaded = workspace.read().replace(Selection { files: vec![file], skipped: 0 });
                        workspace.set(loaded);
                    },
                    Ok(None) => {},
                    Err(why) => script::notify_workspace_save_failure(&why),
                }
                busy.set(false);
            });
        }, "Open file" }
    }
}
#[component]
pub(crate) fn OakleyChat() -> Element {
    let native = available();
    let workspace = use_context::<Signal<Workspace>>();
    let mut open = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut news = use_signal(|| false);
    let mut message = use_signal(String::new);
    let mut agent = use_signal(|| "opencode".to_string());
    let mut transport = use_signal(|| if native { "acp" } else { "browser" }.to_string());
    let mut endpoint_origin = use_signal(|| "http://localhost:11434".to_string());
    let mut endpoint_model = use_signal(String::new);
    let mut endpoint_mode = use_signal(|| "chat-completions".to_string());
    let mut endpoint_profile = use_signal(|| "default".to_string());
    let mut saved_credential = use_signal(|| false);
    let mut offline = use_signal(|| false);
    let mut consent = use_signal(String::new);
    let mut share = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut turns = use_signal(Vec::<Value>::new);
    let snapshot = workspace.read();
    let selected = snapshot.files.iter().find(|file| Some(&file.path) == snapshot.selected.as_ref());
    let working = busy();
    let context = if share() {
        selected
            .map(|file| json!({"file":file.path,"content":file.content,"validation":snapshot.validations.get(&file.path)}).to_string())
            .unwrap_or_default()
    } else {
        String::new()
    };
    let endpoint = (transport() == "endpoint").then(|| json!({"origin":endpoint_origin(),"model":endpoint_model(),"mode":endpoint_mode(),"profile":endpoint_profile(),"use_saved_credential":saved_credential()}));
    let consent_key = json!({"agent":agent(),"endpoint":endpoint,"offline":offline(),"context":context}).to_string();
    let confirmed = consent() == consent_key;
    let connection_count = if native { 2 } else { 3 };
    let connection_index = match transport().as_str() {
        | "acp" => usize::from(!native),
        | "endpoint" => {
            if native {
                1
            } else {
                2
            }
        }
        | _ => 0,
    };
    let too_large = context.len() > 128 * 1024;
    let state = if busy() {
        "Thinking"
    } else if news() {
        "New reply"
    } else {
        "Research assistant"
    };
    let avatar = if working {
        include_str!("../design-system/oakley/svg/oakley-thinking.svg")
    } else {
        include_str!("../design-system/oakley/svg/oakley-idle.svg")
    };
    rsx! {
        button { id: "oakley-launcher", class: "oakley-preview oakley-launcher", "aria-label": "Chat with Oakley", "aria-expanded": open(), "aria-controls": "oakley-chat",
            onclick: move |_| { let next = !open(); open.set(next); news.set(false); script::focus_desktop_chat(next); },
            span { class: "oakley-chat-avatar", "aria-hidden": "true", dangerous_inner_html: avatar }
            span { class: "oakley-avatar-pixel", "aria-hidden": "true", dangerous_inner_html: include_str!("../design-system/oakley/svg/pixel/oakley-pixel-idle.svg") }
            span { class: "oakley-preview-label", strong { "Oakley" } small { "{state}" } }
        }
        if open() {
            section { id: "oakley-chat", class: "oakley-chat", role: "region", "aria-label": "Oakley metadata chat",
                onkeydown: move |event| { if event.key() == Key::Escape { open.set(false); script::focus_desktop_chat(false); } },
                div { class: "oakley-chat-header",
                    div { class: "oakley-chat-title", h2 { "Oakley" } span { "Research assistant" } }
                    button { class: "details-close", "aria-label": "Close Oakley chat", title: "Close Oakley chat (Esc)", onclick: move |_| { open.set(false); script::focus_desktop_chat(false); }, Icon { name: "x" } }
                }
                div { class: "oakley-chat-body",
                if !native {
                    div { class: "oakley-desktop-notice", role: "note", "aria-label": "Desktop required",
                        Icon { name: "alert" }
                        div {
                            strong { "Chat requires ACORN Desktop" }
                            p { a { href: "#oakley-settings", onclick: move |event| { event.prevent_default(); script::open_oakley_settings(); }, "See settings" } " for available features." }
                        }
                    }
                }
                details { id: "oakley-settings", class: "oakley-settings",
                summary { span { class: "oakley-control-label", Icon { name: "settings" } "Settings" } }
                div { class: "oakley-settings-body",
                div { class: "oakley-chat-intro",
                if native {
                    p { "Explain research metadata and validation findings with an installed agent or a named endpoint. Replies cannot change files." }
                } else {
                    p { id: "oakley-capabilities", "Browser · Context review is available. Agent chat, endpoint connections and saved credentials require ACORN Desktop. Nothing is sent from this panel in the browser." }
                    Link { to: crate::ui::Route::Page { page: "host".into() }, "View Desktop capabilities" }
                }
                }
                section { class: "oakley-chat-section",
                h3 { "Research context" }
                p { class: "oakley-selected-file", span { "Selected file" } strong { {selected.map_or("No file selected", |file| file.path.as_str())} } }
                OakleyToggle { icon: "file", label: "Share selected file and its validation findings", checked: share(), disabled: working || selected.is_none(), onchange: move |checked| { share.set(checked); consent.set(String::new()); turns.set(Vec::new()); } }
                if share() { details { summary { "Review content to share" } pre { "{context}" } } }
                }
                section { class: "oakley-chat-section",
                h3 { "Connection" }
                div { class: "vocabulary-choices oakley-connection", role: "group", "aria-label": "Oakley connection", style: "--choice-count:{connection_count};--choice-index:{connection_index}",
                    for (value, label, title) in [("browser", "Local", "Browser local tools"), ("acp", "Agent", "Installed ACP agent (Desktop)"), ("endpoint", "Endpoint", "OpenAI-compatible endpoint / Ollama (Desktop)")].into_iter().filter(|(value, _, _)| !native || *value != "browser") {
                        button { r#type: "button", title, "aria-pressed": transport() == value, disabled: working || (!native && value != "browser"), onclick: move |_| { if transport() != value { transport.set(value.to_owned()); consent.set(String::new()); turns.set(Vec::new()); } }, Icon { name: match value { "browser" => "home", "acp" => "users", _ => "link" } } "{label}" }
                    }
                }
                if transport() == "acp" { label { "Agent"
                    select { "aria-label": "Agent", value: agent(), disabled: working, onchange: move |event| { agent.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); },
                        option { value: "claude", "Claude" } option { value: "codex", "Codex" } option { value: "opencode", "OpenCode" }
                    }
                } } else if transport() == "endpoint" {
                    label { "Endpoint origin" input { "aria-label": "Oakley endpoint origin", value: endpoint_origin(), disabled: working, maxlength: "512", oninput: move |event| { endpoint_origin.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    label { "Model" input { "aria-label": "Oakley model", value: endpoint_model(), disabled: working, maxlength: "256", oninput: move |event| { endpoint_model.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    label { "Protocol" select { "aria-label": "Oakley endpoint protocol", value: endpoint_mode(), disabled: working, onchange: move |event| { endpoint_mode.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); }, option { value: "chat-completions", "Chat completions" } option { value: "responses", "Responses" } } }
                    label { "Profile" input { "aria-label": "Oakley endpoint profile", value: endpoint_profile(), disabled: working, maxlength: "64", oninput: move |event| { endpoint_profile.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    OakleyToggle { icon: "save", label: "Use saved endpoint credential", checked: saved_credential(), disabled: working, onchange: move |checked| { saved_credential.set(checked); consent.set(String::new()); turns.set(Vec::new()); } }
                    p { "Save endpoint credentials on the Desktop page using the same origin and profile. Remote endpoints require a saved credential; local endpoints can run without one." }
                }
                OakleyToggle { icon: "globe", label: "Offline (local endpoints only)", checked: offline(), disabled: working || !native, onchange: move |checked| { offline.set(checked); consent.set(String::new()); turns.set(Vec::new()); } }
                }
                section { class: "oakley-chat-section",
                h3 { "Permissions" }
                OakleyToggle { icon: "shield", label: "Allow this agent to receive my messages and the displayed context", checked: confirmed, disabled: working || too_large || !native, onchange: move |checked| { consent.set(if checked { consent_key.clone() } else { String::new() }); } }
                }
                }
                }
                }
                section { class: "oakley-chat-section oakley-conversation",
                h3 { "Conversation" }
                if native && !confirmed { p { class: "oakley-chat-intro", "Review your connection and allow messages in Settings to chat." } }
                if too_large { p { role: "alert", "Selected context exceeds 128 KiB. Choose a smaller file or turn off sharing." } }
                div { class: "oakley-chat-transcript", role: "log", "aria-live": "polite", "aria-relevant": "additions",
                    for turn in turns().iter() {
                        p { strong { {turn.get("role").and_then(Value::as_str).unwrap_or("")} ": " } {turn.get("text").and_then(Value::as_str).unwrap_or("")} }
                        if let Some(provenance) = turn.get("provenance").filter(|value| !value.is_null()) { details { summary { "Agent provenance" } pre { "{provenance}" } } }
                    }
                }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                if busy() { p { role: "status", "Oakley is thinking…" } }
                }
                div { class: "oakley-chat-composer",
                label { r#for: "oakley-message", "Message" }
                textarea { id: "oakley-message", value: message(), maxlength: "8192", disabled: working, oninput: move |event| message.set(event.value()) }
                div { class: "oakley-chat-actions",
                    button { class: "primary", disabled: working || !native || !confirmed || too_large || message().trim().is_empty() || (transport() == "endpoint" && endpoint_model().trim().is_empty()) || (transport() == "acp" && offline()), onclick: move |_| {
                        let text = message();
                        let request = json!({"agent":agent(),"endpoint":endpoint,"offline":offline(),"consent":true,"message":text,"context":context,"turns":turns().into_iter().rev().take(18).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>()});
                        turns.set(turns().into_iter().rev().take(18).collect::<Vec<_>>().into_iter().rev().chain([json!({"role":"user","text":text})]).collect());
                        message.set(String::new()); error.set(String::new()); busy.set(true);
                        spawn(async move {
                            match script::ask_desktop(&request).await {
                                Ok(reply) => { turns.write().push(json!({"role":"Oakley","text":reply.get("text").and_then(Value::as_str).unwrap_or("No reply text"), "provenance":reply.get("provenance")})); if !open() { news.set(true); } },
                                Err(why) => error.set(why),
                            }
                            busy.set(false);
                        });
                    }, Icon { name: "play" } "Send" }
                    button { disabled: !native || !busy(), onclick: move |_| script::cancel_desktop_ask(), Icon { name: "x" } "Cancel" }
                    button { class: "oakley-clear", disabled: working, onclick: move |_| { turns.set(Vec::new()); message.set(String::new()); consent.set(String::new()); error.set(String::new()); }, Icon { name: "reset" } "Clear conversation" }
                }
                }
            }
        }
    }
}

#[component]
fn OakleyToggle(icon: &'static str, label: &'static str, checked: bool, disabled: bool, onchange: EventHandler<bool>) -> Element {
    rsx! {
        div { class: "oakley-toggle-row",
            span { class: "oakley-control-label", Icon { name: icon } "{label}" }
            div { class: "vocabulary-choices oakley-toggle", role: "group", "aria-label": label, "data-selected": if checked { "on" } else { "off" },
                button { r#type: "button", disabled, "aria-pressed": !checked, onclick: move |_| { if checked { onchange.call(false); } }, "OFF" }
                button { r#type: "button", disabled, "aria-pressed": checked, onclick: move |_| { if !checked { onchange.call(true); } }, "ON" }
            }
        }
    }
}
