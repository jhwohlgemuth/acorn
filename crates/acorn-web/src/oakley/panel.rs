//! Oakley's dock at the edge of the window, and the chat that slides out of it.
use super::connection::{sharing, ConnectionOverview, Readiness};
use super::dock::{Mood, Reaction, Signs};
use super::reply::EntryView;
use super::{available, keep_running, OakleyDock, OakleyState, OakleyView};
use crate::assistant::capability::Workbench;
use crate::assistant::review::Draft;
use crate::script;
use crate::ui::{Icon, Route};
use acorn_web::session::Workspace;
use acorn_web::util::constants::assistant::MESSAGE_LIMIT;
use acorn_web::util::constants::oakley::{AWAKE_MS, CANCELLED, DRAFT_NOT_KEPT, STARTER_QUESTIONS};
use dioxus::prelude::*;

impl OakleyState {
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
    /// Open or close the chat and move the keyboard focus along.
    pub(super) fn show(self, is_open: bool) {
        let Self { mut news, mut open, .. } = self;
        if *open.peek() != is_open {
            self.react(if is_open { Reaction::Hop } else { Reaction::Wink });
        }
        open.set(is_open);
        news.set(false);
        script::focus_oakley(is_open);
        self.wake();
        if is_open {
            script::follow_chat(true);
        }
    }
    /// What decides the avatar's state.
    fn signs(self) -> Signs {
        Signs {
            asking: self.pending.read().is_some(),
            awake: (self.awake)(),
            busy: (self.busy)(),
            failed: ![CANCELLED, ""].contains(&self.error.read().as_str()),
            running: self.running.read().is_some(),
            speaking: (self.speaking)(),
            unread: (self.news)(),
        }
    }
    /// Let Oakley sleep until someone uses it again.
    pub(super) fn sleep(self) {
        let Self { mut awake, .. } = self;
        awake.set(false);
    }
    /// Wake Oakley, unless nobody can see it. It stretches first if it was seen asleep, and falls asleep again once nothing happened for a while.
    pub(super) fn wake(self) {
        let Self {
            mut awake,
            reaction,
            mut stirred,
            ..
        } = self;
        stirred.with_mut(|count| *count = count.wrapping_add(1));
        if !*awake.peek() && !script::is_page_hidden() {
            if Mood::from(self.signs()) == Mood::Sleeping && reaction.peek().is_none() {
                self.react(Reaction::Stretch);
            }
            awake.set(true);
            keep_running(async move {
                let mut seen = None;
                while seen != Some(*stirred.peek()) {
                    seen = Some(*stirred.peek());
                    script::wait(AWAKE_MS).await.unwrap_or_default();
                }
                awake.set(false);
            });
        }
    }
}
/// The dock with Oakley's avatar, which says what Oakley is doing, and the chat.
#[component]
pub(crate) fn OakleyChat() -> Element {
    let native = available();
    let bench = Workbench::use_current();
    let dock = use_context::<OakleyDock>().0;
    let oakley = use_context::<OakleyState>();
    let OakleyState {
        mut browser_consent,
        busy,
        mut consent,
        draft,
        error,
        mut message,
        offline,
        open,
        pending,
        reaction,
        running,
        service,
        turns,
        ..
    } = oakley;
    let OakleyView {
        confirmed,
        consent_key,
        current_consent,
        is_service,
        shares,
        ..
    } = oakley.view(native);
    let is_connected = !is_service || service().is_some();
    let is_waiting = pending().is_some();
    let working = busy();
    let mood = Mood::from(oakley.signs());
    let reacting = reaction().and_then(|reaction| reaction.during(mood));
    let (smooth, pixel) = reacting.map_or_else(|| mood.drawings(), Reaction::drawings);
    let is_resting = matches!(mood, Mood::Idle | Mood::Sleeping);
    let state = if is_resting && !is_connected { "Not connected" } else { mood.label() };
    let is_too_long = message().len() > MESSAGE_LIMIT;
    let route = oakley.route(is_service);
    let readiness = route.readiness(confirmed, offline());
    let can_send = readiness == Readiness::Ready && !working && !is_too_long && !message().trim().is_empty();
    let files = bench.workspace.read().files.len();
    let shared = match files {
        | 0 => "and what you load in this workspace".to_owned(),
        | 1 => "and the file loaded in this workspace".to_owned(),
        | count => format!("and the {count} files loaded in this workspace"),
    };
    let sender = bench.clone();
    let submitter = bench.clone();
    // Whatever changes the conversation or what is under it can move its end out of view.
    use_effect(move || {
        let _ = (turns.read(), busy.read(), pending.read(), error.read(), draft.read());
        script::follow_chat(false);
    });
    use_effect(move || script::follow_oakley_gaze(open()));
    rsx! {
        div { class: "oakley-dock", "data-position": dock().as_ref(), "data-open": open(), "data-oakley-state": mood.as_ref(), "data-oakley-reaction": reacting.map(|reaction| reaction.as_ref().to_owned()),
            onfocusin: move |_| oakley.wake(),
            onkeydown: move |_| oakley.wake(),
            onpointerenter: move |_| oakley.wake(),
            div { class: "oakley-tab",
                button { id: "oakley-launcher", r#type: "button", class: "oakley-launcher", "aria-label": "Chat with Oakley", "aria-describedby": "oakley-state", "aria-expanded": open(), "aria-controls": "oakley-chat", title: "Oakley: {state}",
                    onclick: move |_| oakley.show(!open()),
                    span { class: "oakley-chat-avatar", "aria-hidden": "true", dangerous_inner_html: smooth }
                    span { class: "oakley-avatar-pixel", "aria-hidden": "true", dangerous_inner_html: pixel }
                }
                span { id: "oakley-state", class: "oakley-spoken", role: "status", "{state}" }
            }
            section { id: "oakley-chat", class: "oakley-chat", role: "region", "aria-label": "Oakley metadata chat", inert: (!open()).then_some(""),
                onkeydown: move |event| { if event.key() == Key::Escape { oakley.show(false); } },
                div { class: "oakley-chat-header",
                    div { class: "oakley-chat-title", h2 { "Oakley" } span { "{state}" } }
                    div { class: "oakley-chat-controls",
                        button { r#type: "button", class: "details-close", "aria-label": "New conversation", title: "New conversation", onclick: move |_| { oakley.start_over(); oakley.show(true); }, Icon { name: "edit" } }
                        button { r#type: "button", class: "details-close", "aria-label": "Close Oakley chat", title: "Close Oakley chat (Esc)", onclick: move |_| oakley.show(false), Icon { name: "x" } }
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
                                button { r#type: "button", class: "primary", disabled: working, onclick: move |_| { if is_service { browser_consent.set(current_consent.clone()); } else { consent.set(consent_key.clone()); } script::focus_oakley(true); }, Icon { name: "shield" } "Allow" }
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
                    div { class: "oakley-chat-transcript", role: "log", "aria-live": "polite", "aria-relevant": "additions",
                        for (index, entry) in turns().into_iter().enumerate() {
                            EntryView { key: "{index}", entry, index }
                        }
                    }
                    if let Some(question) = pending() {
                        div { class: "oakley-consent oakley-question", role: "group", "aria-label": "Oakley asks before it goes on",
                            p { role: "alert", "{question.text}" }
                            div { class: "oakley-chat-actions",
                                button { r#type: "button", class: "primary", onclick: { let bench = bench.clone(); move |_| oakley.answer(bench.clone(), true) }, Icon { name: "check" } "Allow" }
                                button { r#type: "button", onclick: { let bench = bench.clone(); move |_| oakley.answer(bench.clone(), false) }, Icon { name: "x" } "Decline" }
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
                                if can_send { oakley.send(submitter.clone()); }
                            }
                        }
                    }
                    ConnectionOverview { readiness, route, sharing: sharing(shares, files) }
                    div { class: "oakley-chat-actions",
                        button { r#type: "button", class: "primary", disabled: !can_send, title: "Send (Ctrl+Enter)", onclick: move |_| oakley.send(sender.clone()), Icon { name: "play" } "Send" }
                        button { r#type: "button", disabled: !working, onclick: move |_| oakley.stop(), Icon { name: "x" } "Cancel" }
                        span { class: "oakley-hint small muted", "aria-hidden": "true", kbd { "Ctrl" } "+" kbd { "Enter" } " sends" }
                    }
                }
            }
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
                        let is_saved = fresh().is_some_and(|current| put(&current));
                        if is_saved { draft.set(None); script::notify_dashboard("Draft saved to the workspace.", "success"); } else { error.set(DRAFT_NOT_KEPT.into()); }
                    }, Icon { name: "save" } "Save to workspace" }
                }
                // Disabling the button would drop its focus while the native dialog is open.
                button { r#type: "button", class: if native { "primary" }, "aria-busy": saving(), "aria-disabled": saving(), onclick: move |_| {
                    match fresh() {
                        | _ if saving() => {}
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
/// Link to Oakley's section on the Settings page, which closes the chat.
#[component]
pub(super) fn SettingsLink(label: &'static str) -> Element {
    let oakley = use_context::<OakleyState>();
    rsx! {
        Link { to: Route::Page { page: "settings".into() }, onclick: move |_| { oakley.show(false); script::open_settings_section("assistant-settings"); }, "{label}" }
    }
}
