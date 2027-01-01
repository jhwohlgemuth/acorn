//! Oakley's settings: its connection, what it shares, what it is allowed to receive and its notes.
use super::{ask_service, available, connections, keep_running, setup, OakleyState, OakleyToggle, OakleyView};
use crate::abbreviation::Abbreviated;
use crate::assistant::capability::Workbench;
use crate::assistant::notes::{Notes, OakleyNotes};
use crate::assistant::{service_origin, transport_error, Service};
use crate::syntax::CodeBlock;
use crate::ui::{ChoiceField, Icon};
use acorn_web::session::Workspace;
use acorn_web::util::constants::assistant::CONTEXT_LIMIT;
use dioxus::prelude::*;
use serde_json::{json, Value};

/// The assistant service Oakley is connected to, and how to set one up.
#[component]
fn OakleyService() -> Element {
    let native = available();
    let oakley = use_context::<OakleyState>();
    let OakleyState {
        mut access,
        mut browser_consent,
        mut busy,
        mut error,
        offline,
        mut service,
        mut service_input,
        mut turns,
        ..
    } = oakley;
    let working = busy();
    rsx! {
        section {
            class: "oakley-chat-section oakley-service",
            h3 { "Assistant service" }
            label { "Service origin" input { "aria-label": "Oakley service origin", value: service_input(), placeholder: "https://assistant.example.org", disabled: working, maxlength: "512",
                oninput: move |event| { service_input.set(event.value()); if service.peek().is_some() { service.set(None); browser_consent.set(None); turns.set(Vec::new()); } } } }
            label { "Access bearer" input { r#type: "password", autocomplete: "off", "aria-label": "Oakley access bearer", value: access(), disabled: working, maxlength: "4096", oninput: move |event| access.set(event.value()) } }
            button { r#type: "button", disabled: working || service_origin(&service_input()).is_none() || access().len() < 32, onclick: move |_| {
                let origin = service_origin(&service_input()).unwrap_or_default();
                let request = json!({"origin": origin, "path": "/v1/sessions", "bearer": access(), "offline": offline(), "body": {}});
                service.set(None); browser_consent.set(None); turns.set(Vec::new()); error.set(String::new()); busy.set(true);
                // Not bound to this page: leaving Settings while it connects must not leave Oakley busy for good.
                keep_running(async move {
                    let reply = ask_service(native, &request).await.map_err(|why| transport_error(&why));
                    let status = reply.as_ref().ok().and_then(|reply| reply.get("status")).and_then(Value::as_u64).and_then(|status| u16::try_from(status).ok()).unwrap_or_default();
                    match reply.and_then(|reply| Service::from_reply(&origin, status, reply.get("body").unwrap_or(&Value::Null))) {
                        | Ok(next) => {
                            service.set(Some(next));
                            oakley.wake();
                        }
                        | Err(why) => error.set(why),
                    }
                    busy.set(false);
                });
            }, Icon { name: "link" } "Connect" }
            if let Some(connected) = service() {
                p { class: "oakley-service-status", role: "status", "Connected · {connected.provider} · {connected.model}" }
                p { class: "oakley-data-handling", strong { "Data handling: " } "{connected.data_handling}" }
            }
            if !error().is_empty() { p { role: "alert", "{error}" } }
            setup::ServiceSetup { working }
        }
    }
}
/// Oakley's connection, research context and permission settings, shown in the Settings page's Oakley section.
#[component]
pub(crate) fn OakleySettings() -> Element {
    let native = available();
    let workspace = use_context::<Signal<Workspace>>();
    let state = use_context::<OakleyState>();
    let OakleyState {
        mut agent,
        mut browser_consent,
        busy,
        mut consent,
        mut endpoint_mode,
        mut endpoint_model,
        mut endpoint_origin,
        mut endpoint_profile,
        mut offline,
        mut saved_credential,
        service,
        mut share,
        mut transport,
        mut turns,
        ..
    } = state;
    let count = workspace.read().files.len();
    let OakleyView {
        confirmed,
        connection_count,
        connection_index,
        consent_key,
        current_consent,
        is_service,
        shares,
        ..
    } = state.view(native);
    let working = busy();
    let (agent_setup, agent_command) = setup::Source::from(agent().as_str()).prepare();
    rsx! {
        div { class: "oakley-settings",
                div { class: "oakley-chat-intro",
                if native {
                    p { "Ask about your research data, or have Oakley work in the workspace for you, with an installed agent, a named endpoint or an assistant service. Its edits stay unsaved until you or, when you ask for it, Oakley saves them. It asks before it deletes or renames a file or replaces your unsaved changes." }
                } else {
                    p { id: "oakley-capabilities", Abbreviated { text: "Browser · Chat goes to an ACORN assistant service you connect to. Nothing is sent until you connect and allow it. Oakley can then also work in the workspace for you; its edits stay unsaved until they are saved, and it asks before it deletes or renames a file or replaces your unsaved changes. The service can answer through a model or an installed agent; Claude and Codex each need an extra npm package. Direct agents, endpoints and saved credentials require ACORN Desktop." } }
                    Link { to: crate::ui::Route::Page { page: "host".into() }, "View Desktop capabilities" }
                }
                }
                if !native { OakleyService {} }
                section { class: "oakley-chat-section",
                h3 { "Connection" }
                div { class: "vocabulary-choices oakley-connection", role: "group", "aria-label": "Oakley connection", style: "--choice-count:{connection_count};--choice-index:{connection_index}",
                    for (value, label, title) in connections(native) {
                        button { r#type: "button", title, "aria-pressed": transport() == value, disabled: working || (!native && value != "browser"), onclick: move |_| { if transport() != value { transport.set(value.to_owned()); consent.set(String::new()); turns.set(Vec::new()); if value == "needle" { share.set(false); offline.set(true); } } }, Icon { name: match value { "browser" => "home", "acp" => "users", "service" => "shield", _ => "link" } } "{label}" }
                    }
                }
                if transport() == "acp" {
                    ChoiceField { label: "Agent", value: agent(), disabled: working,
                        choices: [("claude", "Claude"), ("codex", "Codex"), ("copilot", "GitHub Copilot"), ("opencode", "OpenCode")].into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(),
                        width: 90, widths: Vec::new(), onchange: move |value| { agent.set(value); consent.set(String::new()); turns.set(Vec::new()); }
                    }
                    div { class: "oakley-agent-setup",
                        p { "{agent_setup}" }
                        if let Some(text) = agent_command { CodeBlock { text, language: "bash", label: "Copy agent setup commands" } }
                        p { "The agent answers without its tools, so it cannot read files or run commands." }
                    }
                } else if transport() == "endpoint" {
                    label { "Endpoint origin" input { "aria-label": "Oakley endpoint origin", value: endpoint_origin(), disabled: working, maxlength: "512", oninput: move |event| { endpoint_origin.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    label { "Model" input { "aria-label": "Oakley model", value: endpoint_model(), disabled: working, maxlength: "256", oninput: move |event| { endpoint_model.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    label { "Protocol" select { "aria-label": "Oakley endpoint protocol", value: endpoint_mode(), disabled: working, onchange: move |event| { endpoint_mode.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); }, option { value: "chat-completions", "Chat completions" } option { value: "responses", "Responses" } } }
                    label { "Profile" input { "aria-label": "Oakley endpoint profile", value: endpoint_profile(), disabled: working, maxlength: "64", oninput: move |event| { endpoint_profile.set(event.value()); consent.set(String::new()); turns.set(Vec::new()); } } }
                    OakleyToggle { icon: "save", label: "Use saved endpoint credential", checked: saved_credential(), disabled: working, onchange: move |checked| { saved_credential.set(checked); consent.set(String::new()); turns.set(Vec::new()); } }
                    p { "Save endpoint credentials on the Desktop page using the same origin and profile. Remote endpoints require a saved credential; local endpoints can run without one." }
                }
                if transport() == "needle" { p { "Preview one route with an existing local Needle model. Choose its folder after Send. Only your current message is used; no conversation history or selected file is shared, and no proposed operation runs." } }
                OakleyToggle { icon: "globe", label: "Offline (local endpoints only)", checked: offline(), disabled: working || !native || transport() == "needle", onchange: move |checked| { offline.set(checked); consent.set(String::new()); turns.set(Vec::new()); } }
                }
                if native && is_service { OakleyService {} }
                section { class: "oakley-chat-section",
                h3 { "Permissions" }
                OakleyToggle { icon: "shield", label: "Allow this agent to receive my messages and what I share", checked: confirmed, disabled: working || (is_service && service().is_none()), onchange: move |checked| { if is_service { browser_consent.set(current_consent.clone().filter(|_| checked)); } else { consent.set(if checked { consent_key.clone() } else { String::new() }); } } }
                }
                section { class: "oakley-chat-section",
                h3 { "Research context" }
                OakleyToggle { icon: "file", label: "Share what is loaded in the workspace", checked: share(), disabled: working || transport() == "needle", onchange: move |checked| share.set(checked) }
                p { class: "small muted", "Oakley gets what you have open, what is connected to it, your unsaved changes and its own notes. On pages about the whole portfolio it gets all of the loaded data. What does not fit is listed by name, and Oakley can read it when it needs to. Images and PDFs are never sent." }
                p { class: "oakley-shared-summary", {match (shares, count) { (false, _) => "Nothing loaded is shared.".to_owned(), (true, 1) => "1 loaded file can be shared.".to_owned(), (true, count) => format!("{count} loaded files can be shared.") }} }
                if shares { SharedPreview {} }
                }
                SavedNotes {}
        }
    }
}
/// What Oakley noted for later chats, with a way to delete it.
#[component]
fn SavedNotes() -> Element {
    let notes = use_context::<OakleyNotes>();
    let mut failure = use_signal(String::new);
    let saved = (notes.0)();
    let count = saved.iter().count();
    rsx! {
        section { class: "oakley-chat-section oakley-notes",
            h3 { "Notes" }
            p { class: "small muted", "Oakley keeps short notes in this browser and gets them back in later chats that share content. Ask it to remember or forget something, or delete notes here." }
            if count == 0 { p { class: "oakley-shared-summary", "Oakley has no notes." } }
            else {
                ul { "aria-label": "Oakley's notes",
                    for note in saved.iter().cloned() {
                        li { key: "{note.id}",
                            div { p { "{note.text}" } span { class: "oakley-card-meta", "Note {note.id} · {note.saved}" } }
                            button { r#type: "button", class: "editor-icon-action", "aria-label": "Delete note {note.id}", title: "Delete this note", onclick: move |_| { let next = notes.0.peek().without(note.id); failure.set(notes.keep(next).err().unwrap_or_default()); }, Icon { name: "delete" } }
                        }
                    }
                }
                button { r#type: "button", onclick: move |_| failure.set(notes.keep(Notes::default()).err().unwrap_or_default()), Icon { name: "delete" } "Delete all notes" }
            }
            if !failure().is_empty() { p { role: "alert", "{failure}" } }
        }
    }
}
/// What Oakley would receive now. Its own component, so that it starts closed whenever sharing is turned on.
#[component]
fn SharedPreview() -> Element {
    let bench = Workbench::use_current();
    let mut is_open = use_signal(|| false);
    rsx! {
        // The browser reports quick toggles only once, so the state is kept here and not counted from its events.
        details { open: is_open(),
            summary { onclick: move |event| { event.prevent_default(); is_open.toggle(); }, "Review content to share" }
            if is_open() { pre { tabindex: "0", {bench.preview(CONTEXT_LIMIT)} } }
        }
    }
}
