//! Shared Oakley interface with context review and native agent capabilities.
use crate::{
    abbreviation::Abbreviated,
    assistant::context::{unvalidated_selection, validate_activity},
    assistant::display::{ProposalView, ReplyCards, ReplyView},
    assistant::review::Draft,
    assistant::{chat_body, fingerprint, service_origin, transport_error, ChatOutcome, Consent, Service, SharedSource, SourceRef, MESSAGE_LIMIT},
    script,
    ui::{off_on_choices, ChoiceField, Icon, Route, SegmentedChoice},
};
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::oakley::{CONNECTIONS, LATE_REPLY, LOCAL_SERVICE, SAMPLE_CONVERSATION, STARTER_QUESTIONS};
use core::str::FromStr;
use dioxus::prelude::*;
use serde_json::{json, Value};
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};
mod setup;

/// Which drawing of Oakley shows in the corner and in the chat.
#[derive(AsRefStr, Clone, Copy, Debug, Default, EnumIter, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum AvatarStyle {
    /// The drawing that the theme uses: retro in the Retro and Grid themes, smooth in the others.
    #[default]
    Theme,
    /// The smooth drawing in every theme.
    Smooth,
    /// The pixel drawing in every theme.
    Retro,
}
/// The avatar that the user chose.
#[derive(Clone, Copy)]
pub(crate) struct OakleyAvatar(pub(crate) Signal<AvatarStyle>);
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
    /// The selected file and its validation, when the workspace holds no current one.
    checked: Memo<Option<(SuppliedFile, Value)>>,
    consent: Signal<String>,
    /// Changes with the selected file, so a late reply can tell that its conversation is gone.
    conversation: Signal<u64>,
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
    is_service: bool,
    shared_preview: Option<String>,
    shared_source: Option<SharedSource>,
    shared_summary: Option<String>,
    too_large: bool,
}
impl AvatarStyle {
    /// The option for this style: its value, label and tooltip.
    fn choice(self) -> (String, String, String) {
        let (label, title) = match self {
            | Self::Theme => ("Theme", "Follow the theme: retro in the Retro and Grid themes, smooth in the others"),
            | Self::Smooth => ("Smooth", "Smooth in every theme"),
            | Self::Retro => ("Retro", "Retro pixels in every theme"),
        };
        (self.as_ref().to_owned(), label.to_owned(), title.to_owned())
    }
    /// The saved style, or the theme's when nothing valid was saved.
    pub(crate) fn saved(value: Option<&str>) -> Self {
        value.and_then(|value| Self::from_str(value).ok()).unwrap_or_default()
    }
}
impl OakleyState {
    /// Create the state for this window and provide it to the chat panel and the Settings page.
    pub(crate) fn provide() -> Self {
        let native = available();
        let workspace = use_context::<Signal<Workspace>>();
        let selected_ref = use_memo(move || {
            workspace.read().selected_file().map(|file| SourceRef {
                fingerprint: fingerprint(&file.content),
                label: file.path.clone(),
            })
        });
        let share = use_signal(|| true);
        let transport = use_signal(|| if native { "acp" } else { "browser" }.to_string());
        let unchecked = use_memo(move || {
            let shares = share() && uses_service(native, &transport());
            shares.then(|| unvalidated_selection(&workspace.read())).flatten()
        });
        let checked = use_memo(move || unchecked().and_then(|file| validate_activity(&file.content).map(|result| (file, result))));
        let state = Self {
            access: use_signal(String::new),
            agent: use_signal(|| "opencode".to_string()),
            browser_consent: use_signal(|| None::<Consent>),
            busy: use_signal(|| false),
            checked,
            consent: use_signal(String::new),
            conversation: use_signal(|| 0),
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
            service_input: use_signal(|| LOCAL_SERVICE.to_owned()),
            share,
            transport,
            turns: use_signal(Vec::<Value>::new),
        };
        let Self {
            mut turns,
            mut consent,
            mut conversation,
            mut browser_consent,
            mut draft,
            mut decisions,
            ..
        } = state;
        use_effect(move || {
            selected_ref.read();
            conversation.with_mut(|count| *count = count.wrapping_add(1));
            turns.set(Vec::new());
            consent.set(String::new());
            browser_consent.set(None);
            draft.set(None);
            decisions.set(Vec::new());
        });
        use_effect(move || {
            // Decisions name a proposal by its message number, and a new conversation counts from one again.
            if turns.read().is_empty() {
                decisions.set(Vec::new());
                let kept = draft.peek().clone().map(Draft::detached);
                draft.set(kept);
            }
        });
        use_context_provider(|| state)
    }
    /// The part of `file` to share, with its validation: Oakley's own when the workspace holds no current one.
    fn project(&self, file: &SuppliedFile, snapshot: &Workspace) -> Result<SharedSource, String> {
        let checked = self.checked.read();
        let own = checked.as_ref().filter(|(source, _)| source == file).map(|(_, result)| result);
        SharedSource::project(file, own.or_else(|| snapshot.validations.get(&file.path)))
    }
    /// What the current choices share and whether the user has allowed sending it.
    fn view(&self, snapshot: &Workspace, native: bool) -> OakleyView {
        let selected = snapshot.selected_file();
        let share = (self.share)();
        let transport = (self.transport)();
        let is_service = uses_service(native, &transport);
        let shared = (share && is_service).then(|| selected.map(|file| self.project(file, snapshot))).flatten();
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
        let context = if share && !is_service {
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
        let confirmed = if is_service {
            current_consent.is_some() && (self.browser_consent)() == current_consent
        } else {
            (self.consent)() == consent_key
        };
        let connections = connections(native);
        let connection_index = connections.iter().position(|(value, _, _)| *value == transport).unwrap_or_default();
        let too_large = context.len() > 128 * 1024 || matches!(shared, Some(Err(_)));
        OakleyView {
            confirmed,
            connection_count: connections.len(),
            connection_index,
            consent_key,
            context,
            current_consent,
            endpoint,
            is_service,
            shared_preview,
            shared_source,
            shared_summary,
            too_large,
        }
    }
}
/// Send one request to the assistant service, through ACORN Desktop when it is the host.
async fn ask_service(native: bool, request: &Value) -> Result<Value, String> {
    if native {
        script::ask_desktop_service(request).await
    } else {
        script::ask_service(request).await
    }
}
pub(crate) fn available() -> bool {
    js_sys::Reflect::has(&js_sys::global(), &"__TAURI_INTERNALS__".into()).unwrap_or(false)
}
/// Connections to show in a browser or in ACORN Desktop.
fn connections(native: bool) -> Vec<(&'static str, &'static str, &'static str)> {
    let hidden = if native { "browser" } else { "service" };
    CONNECTIONS.into_iter().filter(|(value, _, _)| *value != hidden).collect()
}
/// Whether Oakley starts hidden: a saved choice wins; otherwise it is shown only in the native desktop shell.
pub(crate) fn initially_hidden(saved: Option<bool>, native: bool) -> bool {
    saved.unwrap_or(!native)
}
/// A choice between the theme's drawing of Oakley and one that stays the same in every theme.
#[component]
pub(crate) fn OakleyAvatarChoice() -> Element {
    let mut avatar = use_context::<OakleyAvatar>().0;
    rsx! {
        div { class: "oakley-toggle-row",
            span { class: "oakley-control-label", Icon { name: "image" } "Oakley's look" }
            SegmentedChoice { label: "Oakley's look", class: "vocabulary-choices oakley-avatar-choices", value: avatar().as_ref().to_owned(),
                choices: AvatarStyle::iter().map(AvatarStyle::choice).collect::<Vec<_>>(),
                onchange: move |value: String| {
                    avatar.set(AvatarStyle::saved(Some(&value)));
                    script::set_oakley_avatar(&value);
                }
            }
        }
    }
}
#[component]
pub(crate) fn OakleyChat() -> Element {
    let native = available();
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let oakley = use_context::<OakleyState>();
    let OakleyState {
        agent,
        mut browser_consent,
        mut busy,
        mut consent,
        conversation,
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
    } = oakley;
    let mut open = use_signal(|| false);
    let mut news = use_signal(|| false);
    let mut message = use_signal(String::new);
    let mut saving = use_signal(|| false);
    let snapshot = workspace.read();
    let OakleyView {
        confirmed,
        consent_key,
        context,
        current_consent,
        endpoint,
        is_service,
        shared_source,
        too_large,
        ..
    } = oakley.view(&snapshot, native);
    let shared_file = snapshot
        .selected_file()
        .filter(|_| share() && transport() != "needle")
        .map(|file| file.path.clone());
    let working = busy();
    let (keep_icon, keep_label) = if native {
        ("save", "Save draft")
    } else {
        ("download", "Download draft")
    };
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
                if is_service && service().is_none() {
                    div { class: "oakley-desktop-notice", role: "note", "aria-label": "Assistant service required",
                        Icon { name: "alert" }
                        div {
                            strong { "Chat needs an assistant service" }
                            p { Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { open.set(false); script::open_settings_section("assistant-settings"); }, "See settings" } " for available features." }
                        }
                    }
                }
            }
                section { class: "oakley-chat-section oakley-conversation",
                h3 { "Conversation" }
                if (!is_service || service().is_some()) && !confirmed {
                    div { class: "oakley-consent", role: "group", "aria-label": "Allow Oakley to receive messages",
                        p {
                            "Allow this agent to receive your messages"
                            if let Some(path) = shared_file.as_ref() { " and " strong { "{path}" } " with its validation findings" }
                            "?"
                        }
                        div { class: "oakley-chat-actions",
                            button { r#type: "button", class: "primary", disabled: working || too_large, onclick: move |_| { if is_service { browser_consent.set(current_consent.clone()); } else { consent.set(consent_key.clone()); } }, Icon { name: "shield" } "Allow" }
                            Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { open.set(false); script::open_settings_section("assistant-settings"); }, "Review in Settings" }
                        }
                    }
                }
                if message_too_large { p { role: "alert", "Messages are limited to 8 KiB." } }
                if too_large { p { role: "alert", {if is_service { "Selected file exceeds 120 KiB. Choose a smaller file or turn off sharing." } else { "Selected context exceeds 128 KiB. Choose a smaller file or turn off sharing." }} } }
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
                                    let source = current.selected_file().filter(|_| share()).map(|file| oakley.project(file, &current));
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
                        p { class: "oakley-card-meta", {if native { "The loaded file is unchanged. Save the draft over it or as a new file to keep it." } else { "The loaded file is unchanged. Download the draft to keep it." }} }
                        details { summary { "Preview draft" } pre { "{current.content}" } }
                        div { class: "oakley-chat-actions",
                            // Disabling the button would drop its focus while the native dialog is open.
                            button { r#type: "button", class: "primary", "aria-busy": saving(), "aria-disabled": saving(), onclick: move |_| {
                                let selected = selected_ref.peek().as_ref().map(|reference| reference.fingerprint.clone());
                                let current = draft.peek().clone().filter(|current| !current.is_stale(selected.as_deref()));
                                match current {
                                    | _ if saving() => {}
                                    | Some(current) if native => {
                                        error.set(String::new()); saving.set(true);
                                        spawn(async move {
                                            match script::save_desktop_draft(&current.content, &current.file_name(), &current.original).await {
                                                | Ok(Some(true)) => {
                                                    let replaced = current.replaced_in(&workspace.peek());
                                                    let text = if replaced.is_some() { "Draft saved. The workspace now holds the saved version." } else { "Draft saved. The workspace still holds the earlier version." };
                                                    if let Some((next, file)) = replaced {
                                                        if next.selected.as_deref() == Some(file.path.as_str()) { session.set(file.content.to_string()); }
                                                        workspace.set(next);
                                                    }
                                                    script::notify_dashboard(text, "success");
                                                }
                                                | Ok(Some(false)) => script::notify_dashboard("Draft saved as a new file. The loaded file is unchanged.", "success"),
                                                | Ok(None) => {}
                                                | Err(why) => error.set(why),
                                            }
                                            saving.set(false);
                                        });
                                    }
                                    | Some(current) => script::download_result(&current.content, &current.file_name(), "application/json;charset=utf-8"),
                                    | None => error.set("The file changed after the draft was made, so the draft was not kept.".into()),
                                }
                            }, Icon { name: keep_icon } "{keep_label}" }
                            button { r#type: "button", disabled: saving(), onclick: move |_| draft.set(None), Icon { name: "x" } "Discard draft" }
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
                        let asked = *conversation.peek();
                        if let Some(connected) = service().filter(|_| is_service) {
                            let sent = shared_source.clone();
                            let request = json!({"origin": connected.origin, "path": "/v1/chat", "bearer": connected.session, "offline": offline(), "body": chat_body(&text, &turns(), shared_source.as_ref())});
                            turns.write().push(json!({"role":"user","text":text}));
                            message.set(String::new()); error.set(String::new()); busy.set(true);
                            spawn(async move {
                                let reply = ask_service(native, &request).await;
                                let status = reply.as_ref().ok().and_then(|reply| reply.get("status")).and_then(Value::as_u64).and_then(|status| u16::try_from(status).ok()).unwrap_or_default();
                                let outcome = reply.map(|reply| ChatOutcome::from_reply(status, reply.get("body").unwrap_or(&Value::Null), sent.as_ref(), &connected));
                                match outcome {
                                    | Ok(ChatOutcome::Reply(_)) if *conversation.peek() != asked => error.set(LATE_REPLY.into()),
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
                                Ok(_) if *conversation.peek() != asked => error.set(LATE_REPLY.into()),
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
/// The assistant service Oakley is connected to, and how to set one up.
#[component]
fn OakleyService() -> Element {
    let native = available();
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
    } = use_context::<OakleyState>();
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
                spawn(async move {
                    let reply = ask_service(native, &request).await.map_err(|why| transport_error(&why));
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
    let snapshot = workspace.read();
    let selected = snapshot.selected_file();
    let OakleyView {
        confirmed,
        connection_count,
        connection_index,
        consent_key,
        context,
        current_consent,
        is_service,
        shared_preview,
        shared_summary,
        too_large,
        ..
    } = state.view(&snapshot, native);
    let working = busy();
    let (agent_setup, agent_command) = setup::Source::from(agent().as_str()).prepare();
    rsx! {
        div { class: "oakley-settings",
                div { class: "oakley-chat-intro",
                if native {
                    p { "Explain research metadata and validation findings with an installed agent, a named endpoint or an assistant service. Replies cannot change files. With a service, you can review suggested changes and save them yourself." }
                } else {
                    p { id: "oakley-capabilities", Abbreviated { text: "Browser · Chat goes to an ACORN assistant service you connect to. Nothing is sent until you connect and allow it. The service can answer through a model or an installed agent; Claude and Codex each need an extra npm package. Direct agents, endpoints and saved credentials require ACORN Desktop." } }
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
                        if let Some(command) = agent_command { pre { "{command}" } }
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
                OakleyToggle { icon: "shield", label: "Allow this agent to receive my messages and the displayed context", checked: confirmed, disabled: working || too_large || (is_service && service().is_none()), onchange: move |checked| { if is_service { browser_consent.set(current_consent.clone().filter(|_| checked)); } else { consent.set(if checked { consent_key.clone() } else { String::new() }); } } }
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
            SegmentedChoice { label, class: "vocabulary-choices oakley-toggle", value: String::from(if checked { "on" } else { "off" }), choices: off_on_choices(), disabled, onchange: move |value: String| { let next = value == "on"; if next != checked { onchange.call(next); } } }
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
/// Whether messages go to the assistant service: always in a browser, and by choice in ACORN Desktop.
fn uses_service(native: bool, transport: &str) -> bool {
    !native || transport == "service"
}

#[cfg(test)]
mod tests;
