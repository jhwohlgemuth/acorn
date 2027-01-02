//! Oakley's dock at the edge of the window, and the chat that slides out of it.
use super::connection::{sharing, ConnectionOverview, Readiness};
use super::dock::{Alertness, Mood, Reaction, Signs};
use super::reply::EntryView;
use super::window::{Order, Place};
use super::{available, keep_running, OakleyDock, OakleyState, OakleyView};
use crate::assistant::capability::Workbench;
use crate::assistant::review::Draft;
use crate::script;
use crate::ui::{Icon, Route, ToolSessions};
use crate::window_sync::popout_noun;
use acorn_web::session::Workspace;
use acorn_web::util::constants::assistant::MESSAGE_LIMIT;
use acorn_web::util::constants::oakley::{AWAKE_MS, CANCELLED, DRAFT_NOT_KEPT, DRAFT_WAITS, STARTER_QUESTIONS};
use dioxus::prelude::*;

impl OakleyState {
    /// Allow sending messages over the connection that the person was `asked` about, unless it changed since.
    pub(super) fn allow(self, asked: &str) {
        let OakleyState {
            mut browser_consent,
            mut consent,
            ..
        } = self;
        let view = self.view(available());
        match (view.asked() == asked, view.is_service) {
            | (true, true) => browser_consent.set(view.current_consent),
            | (true, false) => consent.set(view.consent_key),
            | (false, _) => {}
        }
    }
    /// Be glad that everything the person checked is valid.
    pub(crate) fn cheer(self) {
        self.wake();
        self.react(Reaction::Wiggle);
    }
    /// Do something short, in place of an earlier reaction, and then go back to the state that Oakley is in.
    pub(super) fn react(self, reaction: Reaction) {
        let Self {
            mut reacted,
            reaction: mut current,
            ..
        } = self;
        let turn = reacted.peek().wrapping_add(1);
        reacted.set(turn);
        current.set(Some(reaction));
        keep_running(async move {
            script::wait(reaction.duration()).await.unwrap_or_default();
            if *reacted.peek() == turn {
                current.set(None);
            }
        });
    }
    /// Open or close the chat and move the keyboard focus along. A chat in its own window comes to the front instead.
    pub(super) fn show(self, is_open: bool) {
        let Self {
            mut news, mut open, place, ..
        } = self;
        let is_away = *place.peek() == Place::Away;
        if is_away && is_open {
            script::focus_oakley_window();
        } else if !is_away {
            if *open.peek() != is_open {
                self.react(if is_open { Reaction::Hop } else { Reaction::Wink });
            }
            open.set(is_open);
            script::focus_oakley(is_open);
        }
        news.set(false);
        self.wake();
        if is_open {
            script::follow_chat(true);
        }
    }
    /// What decides the avatar's state.
    fn signs(self) -> Signs {
        Signs {
            alertness: (self.alertness)(),
            asking: self.pending.read().is_some(),
            busy: (self.busy)(),
            failed: ![CANCELLED, ""].contains(&self.error.read().as_str()),
            running: self.running.read().is_some(),
            speaking: (self.speaking)(),
            unread: (self.news)(),
        }
    }
    /// Let Oakley sleep until someone uses it again.
    pub(super) fn sleep(self) {
        let Self { mut alertness, .. } = self;
        alertness.set(Alertness::Asleep);
    }
    /// What the chat's header and the dock say Oakley is doing.
    fn state(self, mood: Mood) -> &'static str {
        let is_connected = !self.view(available()).is_service || self.service.read().is_some();
        let is_resting = matches!(mood, Mood::Bored | Mood::Idle | Mood::Sleeping);
        if is_resting && !is_connected {
            "Not connected"
        } else {
            mood.label()
        }
    }
    /// Wake Oakley, unless nobody can see it. It stretches first if it was seen asleep. Once nothing happened for a while, it falls asleep or is bored.
    pub(super) fn wake(self) {
        let Self {
            mut alertness,
            reaction,
            mut stirred,
            ..
        } = self;
        stirred.with_mut(|count| *count = count.wrapping_add(1));
        if *alertness.peek() != Alertness::Awake && !script::is_page_hidden() {
            if Mood::from(self.signs()) == Mood::Sleeping && reaction.peek().is_none() {
                self.react(Reaction::Stretch);
            }
            alertness.set(Alertness::Awake);
            keep_running(async move {
                let mut seen = None;
                while seen != Some(*stirred.peek()) {
                    seen = Some(*stirred.peek());
                    script::wait(AWAKE_MS).await.unwrap_or_default();
                }
                // A page that was hidden meanwhile has put it to sleep already.
                if *alertness.peek() == Alertness::Awake {
                    alertness.set(Alertness::left_alone(js_sys::Math::random()));
                }
            });
        }
    }
}
/// The chat: beside the workspace, or all that its own window shows.
#[component]
pub(super) fn ChatPanel() -> Element {
    let bench = Workbench::use_current();
    let oakley = use_context::<OakleyState>();
    let OakleyState {
        busy,
        draft,
        error,
        evidence,
        files,
        mut message,
        offline,
        open,
        pending,
        running,
        service,
        turns,
        ..
    } = oakley;
    let view = oakley.view(available());
    let asked = view.asked();
    let OakleyView {
        confirmed,
        is_service,
        shares,
        ..
    } = view;
    let is_connected = !is_service || service().is_some();
    let is_waiting = pending().is_some();
    let is_window = oakley.is_window();
    let working = busy();
    let state = oakley.state(Mood::from(oakley.signs()));
    let is_too_long = message().len() > MESSAGE_LIMIT;
    let route = oakley.route(is_service);
    let readiness = route.readiness(confirmed, offline());
    let can_send = readiness == Readiness::Ready && !working && !is_too_long && !message().trim().is_empty();
    let can_check = readiness == Readiness::Ready && !working && evidence.read().is_some();
    // ACORN's window shares its own files, whatever this one could restore.
    let files = if is_window { files() } else { bench.workspace.read().files.len() };
    let shared = match files {
        | 0 => "and what you load in this workspace".to_owned(),
        | 1 => "and the file loaded in this workspace".to_owned(),
        | count => format!("and the {count} files loaded in this workspace"),
    };
    let place = popout_noun();
    let order = use_callback(move |given: Order| oakley.order(bench.clone(), given));
    let answer = move |question: String, is_allowed: bool| {
        move |_| {
            order(Order::Answer {
                is_allowed,
                question: question.clone(),
            });
        }
    };
    // Whatever changes the conversation or what is under it can move its end out of view.
    use_effect(move || {
        let _ = (turns.read(), busy.read(), pending.read(), error.read(), draft.read());
        script::follow_chat(false);
    });
    rsx! {
        section { id: "oakley-chat", class: "oakley-chat", role: "region", "aria-label": "Oakley metadata chat", inert: (!open()).then_some(""),
            onkeydown: move |event| { if event.key() == Key::Escape && !is_window { oakley.show(false); } },
            div { class: "oakley-chat-header",
                div { class: "oakley-chat-title", h2 { "Oakley" } span { "{state}" } }
                div { class: "oakley-chat-controls",
                    button { r#type: "button", class: "details-close", "aria-label": "New conversation", title: "New conversation", onclick: move |_| { order(Order::StartOver); script::focus_oakley(true); }, Icon { name: "plus" } }
                    if is_window {
                        button { r#type: "button", class: "details-close", "aria-label": "Move chat back to ACORN", title: "Move chat back to ACORN", onclick: move |_| { order(Order::Return { message: message() }); script::leave_oakley_window(); }, Icon { name: "panel-open" } }
                    } else {
                        button { r#type: "button", class: "details-close", "aria-label": "Open chat in new {place}", title: "Open chat in new {place}", onclick: move |_| oakley.detach(), Icon { name: "external" } }
                        button { r#type: "button", class: "details-close", "aria-label": "Close Oakley chat", title: "Close Oakley chat (Esc)", onclick: move |_| oakley.show(false), Icon { name: "x" } }
                    }
                }
            }
            div { id: "oakley-conversation", class: "oakley-chat-body",
                if !is_connected {
                    div { class: "oakley-desktop-notice", role: "note", "aria-label": "Assistant service required",
                        Icon { name: "alert" }
                        div {
                            strong { "Chat needs an assistant service" }
                            p { SettingsLink { label: "See settings" } " for available features." }
                        }
                    }
                }
                if is_connected && !confirmed {
                    div { class: "oakley-consent", role: "group", "aria-label": "Allow Oakley to receive messages",
                        p { "Allow this agent to receive your messages" if shares { " " strong { "{shared}" } } "?" }
                        p { class: "small muted", "Oakley can work here for you. Its edits stay unsaved until they are saved, and it asks before it deletes or renames a file or replaces your unsaved changes." }
                        div { class: "oakley-chat-actions",
                            button { r#type: "button", class: "primary", disabled: working, onclick: move |_| { order(Order::Allow { asked: asked.clone() }); script::focus_oakley(true); }, Icon { name: "shield" } "Allow" }
                            SettingsLink { label: "Review in Settings" }
                        }
                    }
                }
                if turns().is_empty() {
                    div { class: "oakley-starters", role: "group", "aria-label": "Starter questions",
                        for prompt in STARTER_QUESTIONS {
                            button { r#type: "button", disabled: working, onclick: move |_| { message.set(prompt.to_owned()); script::focus_oakley(true); }, "{prompt}" }
                        }
                    }
                }
                div { id: "oakley-transcript", class: "oakley-chat-transcript", role: "log", tabindex: "-1", "aria-live": "polite", "aria-relevant": "additions",
                    for (index, entry) in turns().into_iter().enumerate() {
                        EntryView { key: "{index}", entry, index }
                    }
                }
                // Outside the log, so that a screen reader reads the answer and not its button.
                if can_check {
                    div { class: "oakley-chat-actions",
                        button { r#type: "button", title: "Have Oakley compare its last answer with what it read for it", onclick: move |_| { order(Order::Check); script::focus_oakley_transcript(); }, Icon { name: "search" } "Check this answer" }
                    }
                }
                if let Some(question) = pending() {
                    div { class: "oakley-consent oakley-question", role: "group", "aria-label": "Oakley asks before it goes on",
                        p { role: "alert", "{question.text}" }
                        div { class: "oakley-chat-actions",
                            button { r#type: "button", class: "primary", onclick: answer(question.id.clone(), true), Icon { name: "check" } "Allow" }
                            button { r#type: "button", onclick: answer(question.id.clone(), false), Icon { name: "x" } "Decline" }
                        }
                    }
                }
                if let Some(current) = draft() { ReviewDraft { current } }
                if is_too_long { p { role: "alert", "Messages are limited to 8 KiB." } }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                if working && !is_waiting { p { class: "oakley-progress", role: "status", {running().unwrap_or_else(|| "Oakley is thinking".into())} "…" } }
            }
            div { class: "oakley-chat-composer",
                label { r#for: "oakley-message", "Message" }
                textarea { id: "oakley-message", value: message(), maxlength: "8192", disabled: working, "aria-keyshortcuts": "Control+Enter Meta+Enter", placeholder: "Ask about what you have open, or say what to do",
                    oninput: move |event| message.set(event.value()),
                    onkeydown: move |event| {
                        let is_submit = event.key() == Key::Enter && (event.modifiers().ctrl() || event.modifiers().meta());
                        if is_submit {
                            event.prevent_default();
                            if can_send { order(Order::Send { text: message() }); }
                        }
                    }
                }
                ConnectionOverview { readiness, route, sharing: sharing(shares, files) }
                div { class: "oakley-chat-actions",
                    button { r#type: "button", class: "primary", disabled: !can_send, title: "Send (Ctrl+Enter)", onclick: move |_| order(Order::Send { text: message() }), Icon { name: "play" } "Send" }
                    button { r#type: "button", disabled: !working, onclick: move |_| order(Order::Stop), Icon { name: "x" } "Cancel" }
                    span { class: "oakley-hint small muted", "aria-hidden": "true", kbd { "Ctrl" } "+" kbd { "Enter" } " sends" }
                }
            }
        }
    }
}
/// The dock with Oakley's avatar, which says what Oakley is doing, and the chat.
#[component]
pub(crate) fn OakleyChat() -> Element {
    let dock = use_context::<OakleyDock>().0;
    let oakley = use_context::<OakleyState>();
    let OakleyState { open, place, reaction, .. } = oakley;
    let mood = Mood::from(oakley.signs());
    let reacting = reaction().and_then(|reaction| reaction.during(mood));
    let (smooth, pixel) = reacting.map_or_else(|| mood.drawings(), Reaction::drawings);
    let state = oakley.state(mood);
    let is_away = place() == Place::Away;
    let (label, title) = if is_away {
        let place = popout_noun();
        ("Show Oakley's chat", format!("Oakley: {state}. The chat is open in another {place}."))
    } else {
        ("Chat with Oakley", format!("Oakley: {state}"))
    };
    use_effect(move || script::follow_oakley_gaze(open()));
    rsx! {
        div { class: "oakley-dock", "data-position": dock().as_ref(), "data-open": open(), "data-oakley-state": mood.as_ref(), "data-oakley-reaction": reacting.map(|reaction| reaction.as_ref().to_owned()),
            onfocusin: move |_| oakley.wake(),
            onkeydown: move |_| oakley.wake(),
            onpointerenter: move |_| oakley.wake(),
            div { class: "oakley-tab",
                button { id: "oakley-launcher", r#type: "button", class: "oakley-launcher", "aria-label": label, "aria-describedby": "oakley-state", "aria-expanded": (!is_away).then_some(open()), "aria-controls": (!is_away).then_some("oakley-chat"), title,
                    onclick: move |_| oakley.show(!open()),
                    span { class: "oakley-chat-avatar", "aria-hidden": "true", dangerous_inner_html: smooth }
                    span { class: "oakley-avatar-pixel", "aria-hidden": "true", dangerous_inner_html: pixel }
                }
                span { id: "oakley-state", class: "oakley-spoken", role: "status", "{state}" }
            }
            ChatPanel {}
        }
    }
}
/// The changes that the person accepted from proposals, until they are saved or discarded.
#[component]
fn ReviewDraft(current: Draft) -> Element {
    let native = available();
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let OakleyState { mut draft, mut error, .. } = use_context::<OakleyState>();
    let sessions = use_context::<ToolSessions>();
    let mut saving = use_signal(|| false);
    let (keep_icon, keep_label) = if native {
        ("save", "Save draft")
    } else {
        ("download", "Download draft")
    };
    // The draft while the file it was made from is still loaded as it was then.
    let fresh = move || {
        let kept = draft.peek().clone();
        kept.filter(|kept| kept.original_in(&workspace.peek()).is_some())
    };
    // Saving over the file would drop its other unsaved changes.
    let waits = move || {
        let (kept, files) = (draft.peek().clone(), workspace.peek());
        let path = kept.and_then(|kept| kept.original_in(&files).map(|file| file.path.clone()));
        path.is_some_and(|path| sessions.draft(&path).is_some())
    };
    let mut put = move |current: &Draft| {
        let replaced = current.replaced_in(&workspace.peek());
        let is_replaced = replaced.is_some();
        if let Some((next, file)) = replaced {
            if next.selected.as_deref() == Some(file.path.as_str()) {
                session.set(file.content.to_string());
            }
            workspace.set(next);
        }
        is_replaced
    };
    rsx! {
        section { class: "oakley-card oakley-draft", role: "region", "aria-label": "Review draft",
            p { strong { "Review draft" } span { class: "oakley-card-meta", " · {current.label} · {current.accepted.len()} accepted" } }
            p { role: "status", "{current.status()}" }
            p { class: "oakley-card-meta", {if native { "The loaded file is unchanged. Save the draft over it or as a new file to keep it." } else { "The loaded file is unchanged. Save the draft to the workspace or download it to keep it." }} }
            details { summary { "Preview draft" } pre { tabindex: "0", "{current.content}" } }
            div { class: "oakley-chat-actions",
                if !native {
                    button { r#type: "button", class: "primary", onclick: move |_| {
                        let is_saved = !waits() && fresh().is_some_and(|current| put(&current));
                        if is_saved { draft.set(None); error.set(String::new()); script::notify_dashboard("Draft saved to the workspace.", "success"); } else { error.set(if waits() { DRAFT_WAITS } else { DRAFT_NOT_KEPT }.into()); }
                    }, Icon { name: "save" } "Save to workspace" }
                }
                // Disabling the button would drop its focus while the native dialog is open.
                button { r#type: "button", class: if native { "primary" }, "aria-busy": saving(), "aria-disabled": saving(), onclick: move |_| {
                    match fresh() {
                        | _ if saving() => {}
                        | _ if native && waits() => error.set(DRAFT_WAITS.into()),
                        | Some(current) if native => {
                            error.set(String::new()); saving.set(true);
                            spawn(async move {
                                match script::save_desktop_draft(&current.content, &current.file_name(), &current.original).await {
                                    | Ok(Some(true)) => {
                                        let is_replaced = put(&current);
                                        let text = if is_replaced { "Draft saved. The workspace now holds the saved version." } else { "Draft saved. The workspace still holds the earlier version." };
                                        script::notify_dashboard(text, "success");
                                        draft.with_mut(|kept| { kept.take_if(|_| is_replaced); });
                                    }
                                    | Ok(Some(false)) => script::notify_dashboard("Draft saved as a new file. The loaded file is unchanged.", "success"),
                                    | Ok(None) => {}
                                    | Err(why) => error.set(why),
                                }
                                saving.set(false);
                            });
                        }
                        | Some(current) => script::download_result(&current.content, &current.file_name(), "application/json;charset=utf-8"),
                        | None => error.set(DRAFT_NOT_KEPT.into()),
                    }
                }, Icon { name: keep_icon } "{keep_label}" }
                button { r#type: "button", disabled: saving(), onclick: move |_| draft.set(None), Icon { name: "x" } "Discard draft" }
            }
        }
    }
}
/// Link to Oakley's section on the Settings page, which closes the chat beside the workspace.
#[component]
pub(super) fn SettingsLink(label: &'static str) -> Element {
    let bench = Workbench::use_current();
    let oakley = use_context::<OakleyState>();
    rsx! {
        if oakley.is_window() {
            button { r#type: "button", class: "plan-markdown-link", onclick: move |_| oakley.order(bench.clone(), Order::OpenSettings), "{label}" }
        } else {
            Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { oakley.show(false); script::open_settings_section("assistant-settings"); }, "{label}" }
        }
    }
}
