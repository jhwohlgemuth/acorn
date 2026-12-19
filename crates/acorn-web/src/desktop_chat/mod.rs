//! Shared Oakley interface with context review and native agent capabilities.
use crate::{
    assistant::context::missing_validation,
    assistant::display::{ProposalView, ReplyCards, ReplyView},
    assistant::review::Draft,
    assistant::{chat_body, fingerprint, service_origin, transport_error, ChatOutcome, Consent, Service, SharedSource, SourceRef, MESSAGE_LIMIT},
    script,
    ui::{ChoiceField, Icon, Route},
};
use acorn_web::session::Workspace;
use dioxus::prelude::*;
use serde_json::{json, Value};
mod setup;

/// The example exchange an empty chat shows: speaker, then text.
const SAMPLE_CONVERSATION: [(&str, &str); 3] = [
    (
        "Oakley",
        "Hi, I'm Oakley. I explain research metadata and validation findings. My replies never change your files.",
    ),
    ("user", "Why is my selected file flagged?"),
    (
        "Oakley",
        "Share the file in Settings, then ask. I'll go through each finding and suggest fixes you can review before keeping any.",
    ),
];
/// Questions an empty chat offers to put in the message box.
const STARTER_QUESTIONS: [&str; 3] = ["Explain the selected file", "Why is this file flagged?", "What metadata is missing?"];
/// Whether the user chose to hide the Oakley launcher and chat.
#[derive(Clone, Copy)]
pub(crate) struct OakleyHidden(pub(crate) Signal<bool>);
/// Oakley's connection, sharing and permission choices and its conversation, shared by the chat panel and Settings.
#[derive(Clone, Copy)]
pub(crate) struct OakleyState {
    access: Signal<String>,
    agent: Signal<String>,
    browser_consent: Signal<Option<Consent>>,
    busy: Signal<bool>,
    consent: Signal<String>,
    decisions: Signal<Vec<(String, bool)>>,
    draft: Signal<Option<Draft>>,
    endpoint_mode: Signal<String>,
    endpoint_model: Signal<String>,
    endpoint_origin: Signal<String>,
    endpoint_profile: Signal<String>,
    error: Signal<String>,
    offline: Signal<bool>,
    saved_credential: Signal<bool>,
    selected_ref: Memo<Option<SourceRef>>,
    service: Signal<Option<Service>>,
    service_input: Signal<String>,
    share: Signal<bool>,
    transport: Signal<String>,
    turns: Signal<Vec<Value>>,
}
/// Values both the chat panel and Settings derive from [`OakleyState`] and the workspace.
struct OakleyView {
    confirmed: bool,
    connection_count: usize,
    connection_index: usize,
    consent_key: String,
    context: String,
    current_consent: Option<Consent>,
    endpoint: Option<Value>,
    shared_preview: Option<String>,
    shared_source: Option<SharedSource>,
    shared_summary: Option<String>,
    too_large: bool,
}
impl OakleyState {
    /// Create the state for this window and provide it to the chat panel and the Settings page.
    pub(crate) fn provide() -> Self {
        let native = available();
        let mut workspace = use_context::<Signal<Workspace>>();
        let selected_ref = use_memo(move || {
            workspace.read().selected_file().map(|file| SourceRef {
                fingerprint: fingerprint(&file.content),
                label: file.path.clone(),
            })
        });
        let state = Self {
            access: use_signal(String::new),
            agent: use_signal(|| "opencode".to_string()),
            browser_consent: use_signal(|| None::<Consent>),
            busy: use_signal(|| false),
            consent: use_signal(String::new),
            decisions: use_signal(Vec::<(String, bool)>::new),
            draft: use_signal(|| None::<Draft>),
            endpoint_mode: use_signal(|| "chat-completions".to_string()),
            endpoint_model: use_signal(String::new),
            endpoint_origin: use_signal(|| "http://localhost:11434".to_string()),
            endpoint_profile: use_signal(|| "default".to_string()),
            error: use_signal(String::new),
            offline: use_signal(|| false),
            saved_credential: use_signal(|| false),
            selected_ref,
            service: use_signal(|| None::<Service>),
            service_input: use_signal(String::new),
            share: use_signal(|| true),
            transport: use_signal(|| if native { "acp" } else { "browser" }.to_string()),
            turns: use_signal(Vec::<Value>::new),
        };
        let Self {
            mut turns,
            mut consent,
            mut browser_consent,
            mut draft,
            mut decisions,
            share,
            ..
        } = state;
        use_effect(move || {
            selected_ref.read();
            turns.set(Vec::new());
            consent.set(String::new());
            browser_consent.set(None);
            draft.set(None);
            decisions.set(Vec::new());
        });
        use_effect(move || {
            let missing = (share() && !native).then(|| missing_validation(&workspace.read())).flatten();
            let current = workspace.peek().clone();
            let next = missing
                .map(|(path, content, value)| current.with_validation(&path, &content, value))
                .filter(|next| *next != current);
            if let Some(next) = next {
                workspace.set(next);
            }
        });
        use_context_provider(|| state)
    }
    /// What the current choices share and whether the user has allowed sending it.
    fn view(&self, snapshot: &Workspace, native: bool) -> OakleyView {
        let selected = snapshot.selected_file();
        let share = (self.share)();
        let transport = (self.transport)();
        let shared = (share && !native)
            .then(|| selected.map(|file| SharedSource::project(file, snapshot.validations.get(&file.path))))
            .flatten();
        let shared_summary = shared.as_ref().map(|result| match result {
            | Ok(source) => {
                let validation = source.validation.as_ref().map_or_else(
                    || "no current validation".to_owned(),
                    |validation| format!("{} of {} findings", validation.diagnostics.len(), validation.diagnostic_count),
                );
                format!(
                    "{} · {} · {} bytes · {validation}",
                    source.format,
                    source.fingerprint,
                    source.content.len()
                )
            }
            | Err(why) => why.clone(),
        });
        let shared_preview = shared
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .map(|source| serde_json::to_string_pretty(source).unwrap_or_default());
        let context = if share && native {
            selected
                .map(|file| json!({"file":file.path,"content":file.content,"validation":snapshot.validations.get(&file.path)}).to_string())
                .unwrap_or_default()
        } else {
            String::new()
        };
        let endpoint = (transport == "endpoint").then(|| json!({"origin":(self.endpoint_origin)(),"model":(self.endpoint_model)(),"mode":(self.endpoint_mode)(),"profile":(self.endpoint_profile)(),"use_saved_credential":(self.saved_credential)()}));
        let consent_key =
            json!({"agent":(self.agent)(),"endpoint":endpoint,"offline":(self.offline)(),"context":context,"needle":transport == "needle"})
                .to_string();
        let shared_source = shared.as_ref().and_then(|result| result.as_ref().ok()).cloned();
        let current_consent = (self.service)().map(|service| Consent {
            origin: service.origin,
            model: service.model,
            provider: service.provider,
            source: shared_source.as_ref().map(SharedSource::reference),
        });
        let confirmed = if native {
            (self.consent)() == consent_key
        } else {
            current_consent.is_some() && (self.browser_consent)() == current_consent
        };
        let connection_index = match transport.as_str() {
            | "acp" => usize::from(!native),
            | "needle" => {
                if native {
                    2
                } else {
                    3
                }
            }
            | "endpoint" => {
                if native {
                    1
                } else {
                    2
                }
            }
            | _ => 0,
        };
        let too_large = context.len() > 128 * 1024 || matches!(shared, Some(Err(_)));
        OakleyView {
            confirmed,
            connection_count: if native { 3 } else { 4 },
            connection_index,
            consent_key,
            context,
            current_consent,
            endpoint,
            shared_preview,
            shared_source,
            shared_summary,
            too_large,
        }
    }
}
pub(crate) fn available() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &"__TAURI_INTERNALS__".into()).unwrap_or(false)
}
/// Whether Oakley starts hidden: a saved choice wins; otherwise it is shown only in the native desktop shell.
pub(crate) fn initially_hidden(saved: Option<bool>, native: bool) -> bool {
    saved.unwrap_or(!native)
}
#[component]
pub(crate) fn OakleyChat() -> Element {
    let native = available();
    let workspace = use_context::<Signal<Workspace>>();
    let state = use_context::<OakleyState>();
    let OakleyState {
        agent,
        mut browser_consent,
        mut busy,
        mut consent,
        mut decisions,
        mut draft,
        endpoint_model,
        mut error,
        offline,
        selected_ref,
        mut service,
        share,
        transport,
        mut turns,
        ..
    } = state;
    let mut open = use_signal(|| false);
    let mut news = use_signal(|| false);
    let mut message = use_signal(String::new);
    let snapshot = workspace.read();
    let OakleyView {
        confirmed,
        consent_key,
        context,
        current_consent,
        endpoint,
        shared_source,
        too_large,
        ..
    } = state.view(&snapshot, native);
    let shared_file = snapshot
        .selected_file()
        .filter(|_| share() && transport() != "needle")
        .map(|file| file.path.clone());
    let working = busy();
    let message_too_large = message().len() > MESSAGE_LIMIT;
    let thinking = (
        "thinking",
        "Thinking",
        include_str!("../../design-system/oakley/svg/oakley-thinking.svg"),
        include_str!("../../design-system/oakley/svg/pixel/oakley-pixel-thinking.svg"),
    );
    let unread = (
        "news",
        "New reply",
        include_str!("../../design-system/oakley/svg/oakley-news.svg"),
        include_str!("../../design-system/oakley/svg/pixel/oakley-pixel-news.svg"),
    );
    let idle = (
        "idle",
        "Research assistant",
        include_str!("../../design-system/oakley/svg/oakley-idle.svg"),
        include_str!("../../design-system/oakley/svg/pixel/oakley-pixel-idle.svg"),
    );
    let (oakley_state, state, avatar, pixel) = match (working, news()) {
        | (true, _) => thinking,
        | (false, true) => unread,
        | (false, false) => idle,
    };
    rsx! {
        button { id: "oakley-launcher", class: "oakley-preview oakley-launcher", "aria-label": "Chat with Oakley", "aria-expanded": open(), "aria-controls": "oakley-chat", "data-oakley-state": oakley_state,
            onclick: move |_| { let next = !open(); open.set(next); news.set(false); script::focus_desktop_chat(next); },
            span { class: "oakley-chat-avatar", "aria-hidden": "true", dangerous_inner_html: avatar }
            span { class: "oakley-avatar-pixel", "aria-hidden": "true", dangerous_inner_html: pixel }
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
                if !native && service().is_none() {
                    div { class: "oakley-desktop-notice", role: "note", "aria-label": "Assistant service required",
                        Icon { name: "alert" }
                        div {
                            strong { "Chat needs an assistant service" }
                            p { Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { open.set(false); script::open_oakley_settings(); }, "See settings" } " for available features." }
                        }
                    }
                }
            }
                section { class: "oakley-chat-section oakley-conversation",
                h3 { "Conversation" }
                if (native || service().is_some()) && !confirmed {
                    div { class: "oakley-consent", role: "group", "aria-label": "Allow Oakley to receive messages",
                        p {
                            "Allow this agent to receive your messages"
                            if let Some(path) = shared_file.as_ref() { " and " strong { "{path}" } " with its validation findings" }
                            "?"
                        }
                        div { class: "oakley-chat-actions",
                            button { r#type: "button", class: "primary", disabled: working || too_large, onclick: move |_| { if native { consent.set(consent_key.clone()); } else { browser_consent.set(current_consent.clone()); } }, Icon { name: "shield" } "Allow" }
                            Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { open.set(false); script::open_oakley_settings(); }, "Review in Settings" }
                        }
                    }
                }
                if message_too_large { p { role: "alert", "Messages are limited to 8 KiB." } }
                if too_large { p { role: "alert", {if native { "Selected context exceeds 128 KiB. Choose a smaller file or turn off sharing." } else { "Selected file exceeds 120 KiB. Choose a smaller file or turn off sharing." }} } }
                if turns().is_empty() {
                    div { class: "oakley-sample", role: "group", "aria-label": "Example conversation",
                        p { class: "oakley-sample-caption", "Example conversation · not sent" }
                        for (speaker, text) in SAMPLE_CONVERSATION { OakleyTurn { speaker, text } }
                        div { class: "oakley-starters", role: "group", "aria-label": "Starter questions",
                            for prompt in STARTER_QUESTIONS {
                                button { r#type: "button", disabled: working, onclick: move |_| { message.set(prompt.to_owned()); script::focus_desktop_chat(true); }, "{prompt}" }
                            }
                        }
                    }
                }
                div { class: "oakley-chat-transcript", role: "log", "aria-live": "polite", "aria-relevant": "additions",
                    for (index, turn) in turns().iter().enumerate() {
                        OakleyTurn { speaker: turn.get("role").and_then(Value::as_str).unwrap_or("").to_owned(), text: turn.get("text").and_then(Value::as_str).unwrap_or("").to_owned() }
                        if let Some(provenance) = turn.get("provenance").filter(|value| !value.is_null()) { details { summary { "Agent provenance" } pre { "{provenance}" } } }
                        if let Some(view) = turn.get("view").and_then(|view| serde_json::from_value::<ReplyView>(view.clone()).ok()) {
                            ReplyCards { view, turn: index, decisions: decisions(),
                                on_accept: move |(key, proposal): (String, ProposalView)| {
                                    let current = workspace.peek().clone();
                                    let source = current.selected_file().filter(|_| share()).map(|file| SharedSource::project(file, current.validations.get(&file.path)));
                                    let result = source.unwrap_or_else(|| Err("Share the file again to review this proposal.".to_owned())).and_then(|source| Draft::accept(draft.peek().as_ref(), &source, &key, &proposal));
                                    match result {
                                        | Ok(next) => { draft.set(Some(next)); decisions.write().push((key, true)); error.set(String::new()); }
                                        | Err(why) => error.set(why),
                                    }
                                },
                                on_decline: move |key: String| decisions.write().push((key, false)),
                            }
                        }
                    }
                }
                if let Some(current) = draft() {
                    section { class: "oakley-card oakley-draft", role: "region", "aria-label": "Review draft",
                        p { strong { "Review draft" } span { class: "oakley-card-meta", " · {current.label} · {current.accepted.len()} accepted" } }
                        p { role: "status", "{current.status()}" }
                        p { class: "oakley-card-meta", "The loaded file is unchanged. Download the draft to keep it." }
                        details { summary { "Preview draft" } pre { "{current.content}" } }
                        div { class: "oakley-chat-actions",
                            button { r#type: "button", class: "primary", onclick: move |_| {
                                let selected = selected_ref.peek().as_ref().map(|reference| reference.fingerprint.clone());
                                match draft.peek().as_ref().filter(|current| !current.is_stale(selected.as_deref())) {
                                    | Some(current) => script::download_result(&current.content, &current.file_name(), "application/json;charset=utf-8"),
                                    | None => error.set("The file changed after the draft was made, so the draft was not downloaded.".into()),
                                }
                            }, Icon { name: "download" } "Download draft" }
                            button { r#type: "button", onclick: move |_| draft.set(None), Icon { name: "x" } "Discard draft" }
                        }
                    }
                }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                if busy() { p { role: "status", "Oakley is thinking…" } }
                }
                div { class: "oakley-chat-composer",
                label { r#for: "oakley-message", "Message" }
                textarea { id: "oakley-message", value: message(), maxlength: "8192", disabled: working, oninput: move |event| message.set(event.value()) }
                div { class: "oakley-chat-actions",
                    button { class: "primary", disabled: working || !confirmed || too_large || message_too_large || message().trim().is_empty() || (transport() == "endpoint" && endpoint_model().trim().is_empty()) || (transport() == "acp" && offline()), onclick: move |_| {
                        let text = message();
                        if let Some(connected) = service().filter(|_| !native) {
                            let sent = shared_source.clone();
                            let request = json!({"origin": connected.origin, "path": "/v1/chat", "bearer": connected.session, "body": chat_body(&text, &turns(), shared_source.as_ref())});
                            turns.write().push(json!({"role":"user","text":text}));
                            message.set(String::new()); error.set(String::new()); busy.set(true);
                            spawn(async move {
                                let reply = script::ask_service(&request).await;
                                let status = reply.as_ref().ok().and_then(|reply| reply.get("status")).and_then(Value::as_u64).and_then(|status| u16::try_from(status).ok()).unwrap_or_default();
                                let outcome = reply.map(|reply| ChatOutcome::from_reply(status, reply.get("body").unwrap_or(&Value::Null), sent.as_ref(), &connected));
                                match outcome {
                                    | Ok(ChatOutcome::Reply(view)) => { turns.write().push(json!({"role":"Oakley","text":view.text,"view":view})); if !open() { news.set(true); } }
                                    | Ok(ChatOutcome::Failed(why)) => error.set(why),
                                    | Ok(ChatOutcome::Expired) => { service.set(None); browser_consent.set(None); turns.set(Vec::new()); error.set("The session expired. Connect again in Settings.".into()); }
                                    | Ok(ChatOutcome::ServiceChanged) => { browser_consent.set(None); error.set("The service changed its provider or model, so the reply was discarded. Review and allow again.".into()); }
                                    | Err(why) => { turns.write().pop(); message.set(text); error.set(transport_error(&why)); }
                                }
                                busy.set(false);
                            });
                        } else {
                        let request = json!({"agent":agent(),"endpoint":endpoint,"needle":transport() == "needle","offline":offline(),"consent":true,"message":text,"context":context,"turns":if transport() == "needle" { Vec::new() } else { turns().into_iter().rev().take(18).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>() }});
                        turns.set(turns().into_iter().rev().take(18).collect::<Vec<_>>().into_iter().rev().chain([json!({"role":"user","text":text})]).collect());
                        message.set(String::new()); error.set(String::new()); busy.set(true);
                        spawn(async move {
                            match script::ask_desktop(&request).await {
                                Ok(reply) => { turns.write().push(json!({"role":"Oakley","text":reply.get("text").and_then(Value::as_str).unwrap_or("No reply text"), "provenance":reply.get("provenance")})); if !open() { news.set(true); } },
                                Err(why) => error.set(why),
                            }
                            busy.set(false);
                        });
                        }
                    }, Icon { name: "play" } "Send" }
                    button { disabled: !busy(), onclick: move |_| if native { script::cancel_desktop_ask() } else { script::cancel_service_ask() }, Icon { name: "x" } "Cancel" }
                    button { class: "oakley-clear", disabled: working, onclick: move |_| { turns.set(Vec::new()); message.set(String::new()); consent.set(String::new()); browser_consent.set(None); draft.set(None); decisions.set(Vec::new()); error.set(String::new()); }, Icon { name: "reset" } "Clear conversation" }
                }
                }
            }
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
        mut access,
        mut agent,
        mut browser_consent,
        mut busy,
        mut consent,
        mut endpoint_mode,
        mut endpoint_model,
        mut endpoint_origin,
        mut endpoint_profile,
        mut error,
        mut offline,
        mut saved_credential,
        mut service,
        mut service_input,
        mut share,
        mut transport,
        mut turns,
        ..
    } = state;
    let snapshot = workspace.read();
    let selected = snapshot.selected_file();
    let OakleyView {
        confirmed,
        connection_count,
        connection_index,
        consent_key,
        context,
        current_consent,
        shared_preview,
        shared_summary,
        too_large,
        ..
    } = state.view(&snapshot, native);
    let working = busy();
    rsx! {
        div { class: "oakley-settings",
                div { class: "oakley-chat-intro",
                if native {
                    p { "Explain research metadata and validation findings with an installed agent or a named endpoint. Replies cannot change files." }
                } else {
                    p { id: "oakley-capabilities", "Browser · Chat goes to an ACORN assistant service you connect to. Nothing is sent until you connect and allow it. Installed agents, endpoints and saved credentials require ACORN Desktop." }
                    Link { to: crate::ui::Route::Page { page: "host".into() }, "View Desktop capabilities" }
                }
                }
                if !native {
                    section { class: "oakley-chat-section oakley-service",
                    h3 { "Assistant service" }
                    label { "Service origin" input { "aria-label": "Oakley service origin", value: service_input(), placeholder: "https://assistant.example.org", disabled: working, maxlength: "512",
                        oninput: move |event| { service_input.set(event.value()); if service.peek().is_some() { service.set(None); browser_consent.set(None); turns.set(Vec::new()); } } } }
                    label { "Access bearer" input { r#type: "password", autocomplete: "off", "aria-label": "Oakley access bearer", value: access(), disabled: working, maxlength: "4096", oninput: move |event| access.set(event.value()) } }
                    button { r#type: "button", disabled: working || service_origin(&service_input()).is_none() || access().len() < 32, onclick: move |_| {
                        let origin = service_origin(&service_input()).unwrap_or_default();
                        let request = json!({"origin": origin, "path": "/v1/sessions", "bearer": access(), "body": {}});
                        service.set(None); browser_consent.set(None); turns.set(Vec::new()); error.set(String::new()); busy.set(true);
                        spawn(async move {
                            let reply = script::ask_service(&request).await.map_err(|why| transport_error(&why));
                            let status = reply.as_ref().ok().and_then(|reply| reply.get("status")).and_then(Value::as_u64).and_then(|status| u16::try_from(status).ok()).unwrap_or_default();
                            match reply.and_then(|reply| Service::from_reply(&origin, status, reply.get("body").unwrap_or(&Value::Null))) {
                                | Ok(next) => service.set(Some(next)),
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
                section { class: "oakley-chat-section",
                h3 { "Connection" }
                div { class: "vocabulary-choices oakley-connection", role: "group", "aria-label": "Oakley connection", style: "--choice-count:{connection_count};--choice-index:{connection_index}",
                    for (value, label, title) in [("browser", "Local", "Browser local tools"), ("acp", "Agent", "Installed ACP agent (Desktop)"), ("endpoint", "Endpoint", "OpenAI-compatible endpoint / Ollama (Desktop)"), ("needle", "Needle", "Offline one-shot route preview (Desktop)")].into_iter().filter(|(value, _, _)| !native || *value != "browser") {
                        button { r#type: "button", title, "aria-pressed": transport() == value, disabled: working || (!native && value != "browser"), onclick: move |_| { if transport() != value { transport.set(value.to_owned()); consent.set(String::new()); turns.set(Vec::new()); if value == "needle" { share.set(false); offline.set(true); } } }, Icon { name: match value { "browser" => "home", "acp" => "users", _ => "link" } } "{label}" }
                    }
                }
                if transport() == "acp" {
                    ChoiceField { label: "Agent", value: agent(), disabled: working,
                        choices: [("claude", "Claude"), ("codex", "Codex"), ("opencode", "OpenCode")].into_iter().map(|(value, label)| (value.into(), label.into(), "")).collect(),
                        width: 90, widths: Vec::new(), onchange: move |value| { agent.set(value); consent.set(String::new()); turns.set(Vec::new()); }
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
                section { class: "oakley-chat-section",
                h3 { "Permissions" }
                OakleyToggle { icon: "shield", label: "Allow this agent to receive my messages and the displayed context", checked: confirmed, disabled: working || too_large || (!native && service().is_none()), onchange: move |checked| { if native { consent.set(if checked { consent_key.clone() } else { String::new() }); } else { browser_consent.set(current_consent.clone().filter(|_| checked)); } } }
                }
                section { class: "oakley-chat-section",
                h3 { "Research context" }
                p { class: "oakley-selected-file", span { "Selected file" } strong { {selected.map_or("No file selected", |file| file.path.as_str())} } }
                OakleyToggle { icon: "file", label: "Share selected file and its validation findings", checked: share(), disabled: working || selected.is_none() || transport() == "needle", onchange: move |checked| { share.set(checked); consent.set(String::new()); } }
                if let Some(summary) = shared_summary { p { class: "oakley-shared-summary", "{summary}" } }
                if share() { details { summary { "Review content to share" } pre { {shared_preview.clone().unwrap_or_else(|| context.clone())} } } }
                }
        }
    }
}
/// An OFF/ON slide control with an icon and label; `onchange` receives the new state.
#[component]
pub(crate) fn OakleyToggle(icon: &'static str, label: &'static str, checked: bool, disabled: bool, onchange: EventHandler<bool>) -> Element {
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
/// One chat message, aligned by who sent it.
#[component]
fn OakleyTurn(speaker: String, text: String) -> Element {
    let user = speaker == "user";
    rsx! {
        p { class: "oakley-turn", "data-speaker": if user { "user" } else { "oakley" },
            if user {
                span { class: "oakley-turn-badge", "aria-hidden": "true", "You" }
            } else {
                span { class: "oakley-turn-badge", "aria-hidden": "true",
                    span { class: "oakley-chat-avatar", dangerous_inner_html: include_str!("../../design-system/oakley/svg/oakley-idle.svg") }
                    span { class: "oakley-avatar-pixel", dangerous_inner_html: include_str!("../../design-system/oakley/svg/pixel/oakley-pixel-idle.svg") }
                }
            }
            span { class: "oakley-turn-bubble",
                span { class: "oakley-turn-speaker", {if user { "You" } else { speaker.as_str() }} }
                span { class: "oakley-turn-text", "{text}" }
            }
        }
    }
}

#[cfg(test)]
mod tests;
