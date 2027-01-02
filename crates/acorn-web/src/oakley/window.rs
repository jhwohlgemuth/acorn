//! Oakley's chat in a tab or window of its own.
//!
//! ACORN's window keeps the connection, the conversation and the work, so what Oakley does still happens where the person sees the workspace.
//! It sends the chat's window a copy of what the chat shows, and gets back what the person does there.
//! The tokens of the assistant service are not part of that copy.
use super::exchange::{Entry, Evidence, Question};
use super::fixes::FixDecision;
use super::panel::ChatPanel;
use super::OakleyState;
use crate::assistant::capability::Workbench;
use crate::assistant::review::Draft;
use crate::assistant::{Consent, Service};
use crate::details::{self, Detail};
use crate::script;
use crate::ui::{Icon, Route};
use crate::window_sync::popout_noun;
use acorn_web::util::constants::oakley::{WINDOW_LEFT, WINDOW_REFUSED};
use acorn_web::util::constants::ui::APP_NAME;
use alloc::boxed::Box;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// What the person does in the chat, or with the window that holds it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum Order {
    /// Allow sending messages over the connection that the person was `asked` about.
    Allow { asked: String },
    /// Allow or decline the action that `question` is about.
    Answer { is_allowed: bool, question: String },
    /// Have Oakley check its last answer.
    Check,
    /// The chat's window closed, with `message` in the composer unless it crashed.
    Closed { message: Option<String> },
    /// Accept or decline a fix in the unsaved text of its file.
    Decide(FixDecision),
    /// Show a loaded file.
    OpenFile { path: String },
    /// Show Oakley's settings.
    OpenSettings,
    /// The chat's window is ready for the chat.
    Opened,
    /// Put the chat back beside the workspace, with `message` in the composer.
    Return { message: String },
    /// Keep these decisions about proposals and the draft made from them.
    Review { decided: Vec<(String, bool)>, reviewed: Option<Draft> },
    /// The person looks at the chat's window.
    Seen,
    /// Send `text`.
    Send { text: String },
    /// Start a new conversation.
    StartOver,
    /// Stop answering.
    Stop,
}
/// Where the chat is, as seen from this window.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Place {
    /// In another window; this is ACORN's own.
    Away,
    /// Beside the workspace.
    Dock,
    /// In this window, which shows nothing else.
    Window,
}
/// What ACORN's window tells the one that holds only the chat.
#[derive(Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", content = "mirror", rename_all = "snake_case")]
pub(super) enum Update {
    /// ACORN's window went away or took the chat back.
    Left,
    /// What the chat shows now.
    Shown(Box<Mirror>),
}
/// What the chat shows, for the window that holds only the chat.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Mirror {
    pub(super) agent: String,
    pub(super) browser_consent: Option<Consent>,
    pub(super) busy: bool,
    /// Whether ACORN's window has what Oakley read for its last answer. The results themselves stay there.
    pub(super) can_check: bool,
    pub(super) consent: String,
    pub(super) decisions: Vec<(String, bool)>,
    pub(super) draft: Option<Draft>,
    pub(super) endpoint_mode: String,
    pub(super) endpoint_model: String,
    pub(super) endpoint_origin: String,
    pub(super) endpoint_profile: String,
    pub(super) error: String,
    /// How many files ACORN's window has loaded, and can share.
    pub(super) files: usize,
    pub(super) message: String,
    pub(super) offline: bool,
    /// What Oakley asks before it goes on, after the name of the question.
    pub(super) question: Option<(String, String)>,
    pub(super) running: Option<String>,
    pub(super) saved_credential: bool,
    /// Without its session token, which is never written out.
    pub(super) service: Option<Service>,
    pub(super) share: bool,
    pub(super) speaking: bool,
    pub(super) transport: String,
    pub(super) turns: Vec<Entry>,
}
impl Mirror {
    /// What the chat shows here, where `files` files are loaded.
    fn of(state: OakleyState, files: usize) -> Self {
        Self {
            agent: (state.agent)(),
            browser_consent: (state.browser_consent)(),
            busy: (state.busy)(),
            can_check: state.evidence.read().is_some(),
            consent: (state.consent)(),
            decisions: (state.decisions)(),
            draft: (state.draft)(),
            endpoint_mode: (state.endpoint_mode)(),
            endpoint_model: (state.endpoint_model)(),
            endpoint_origin: (state.endpoint_origin)(),
            endpoint_profile: (state.endpoint_profile)(),
            error: (state.error)(),
            files,
            message: (state.message)(),
            offline: (state.offline)(),
            question: state.pending.read().as_ref().map(|asked| (asked.id.clone(), asked.text.clone())),
            running: (state.running)(),
            saved_credential: (state.saved_credential)(),
            service: (state.service)(),
            share: (state.share)(),
            speaking: (state.speaking)(),
            transport: (state.transport)(),
            turns: (state.turns)(),
        }
    }
    /// Show this in the chat's window. The composer there keeps what the person types until ACORN's window changes its own.
    fn show(self, state: OakleyState, is_new_message: bool) {
        let OakleyState {
            mut agent,
            mut browser_consent,
            mut busy,
            mut consent,
            mut decisions,
            mut draft,
            mut endpoint_mode,
            mut endpoint_model,
            mut endpoint_origin,
            mut endpoint_profile,
            mut error,
            mut evidence,
            mut files,
            mut message,
            mut offline,
            mut pending,
            mut running,
            mut saved_credential,
            mut service,
            mut share,
            mut speaking,
            mut transport,
            mut turns,
            ..
        } = state;
        agent.set(self.agent);
        browser_consent.set(self.browser_consent);
        busy.set(self.busy);
        consent.set(self.consent);
        decisions.set(self.decisions);
        draft.set(self.draft);
        endpoint_mode.set(self.endpoint_mode);
        endpoint_model.set(self.endpoint_model);
        endpoint_origin.set(self.endpoint_origin);
        endpoint_profile.set(self.endpoint_profile);
        error.set(self.error);
        evidence.set(self.can_check.then(Evidence::default));
        files.set(self.files);
        offline.set(self.offline);
        pending.set(self.question.map(|(id, text)| Question::shown(id, text)));
        running.set(self.running);
        saved_credential.set(self.saved_credential);
        service.set(self.service);
        share.set(self.share);
        speaking.set(self.speaking);
        transport.set(self.transport);
        turns.set(self.turns);
        if is_new_message {
            message.set(self.message);
        }
    }
}
impl OakleyState {
    /// Open a window of its own for the chat, which stays here until that window is ready for it.
    pub(super) fn detach(self) {
        let Self { mut error, .. } = self;
        spawn(async move {
            match script::open_oakley_window().await {
                | Ok(true) if *error.peek() == WINDOW_REFUSED => error.set(String::new()),
                | Ok(true) => {}
                | Ok(false) | Err(_) => error.set(WINDOW_REFUSED.into()),
            }
        });
    }
    /// Whether the person sees the chat now.
    pub(super) fn is_seen(self) -> bool {
        match *self.place.peek() {
            | Place::Away => script::is_oakley_window_in_front(),
            | Place::Dock | Place::Window => *self.open.peek(),
        }
    }
    /// Whether this window holds only the chat.
    pub(super) fn is_window(self) -> bool {
        *self.place.peek() == Place::Window
    }
    fn leave_dock(self) {
        let Self { mut open, mut place, .. } = self;
        open.set(false);
        place.set(Place::Away);
    }
    /// Do what the person did in the chat.
    fn obey(self, bench: Workbench, order: Order) {
        let Self {
            busy,
            mut decisions,
            mut draft,
            mut error,
            mut message,
            mut news,
            mut place,
            ..
        } = self;
        match order {
            | Order::Allow { asked } => self.allow(&asked),
            | Order::Answer { is_allowed, question } => self.answer(bench, &question, is_allowed),
            | Order::Check => {
                if !*busy.peek() {
                    self.check(bench);
                }
            }
            | Order::Closed { message: text } => {
                if *place.peek() == Place::Away {
                    place.set(Place::Dock);
                    if let Some(text) = text {
                        message.set(text);
                    }
                }
            }
            | Order::Decide(decision) => {
                error.set(self.decide(&bench, decision).err().unwrap_or_default());
            }
            | Order::OpenFile { path } => {
                let files = bench.workspace.peek();
                let detail = files.files.iter().find(|file| file.path == path).map(|file| Detail::file(file, &files));
                drop(files);
                if let Some(detail) = detail {
                    leave_dashboard(&bench);
                    details::open(bench.drawer, detail);
                }
            }
            | Order::OpenSettings => {
                bench.go(Route::Page { page: "settings".into() });
                script::open_settings_section("assistant-settings");
            }
            | Order::Opened => self.leave_dock(),
            | Order::Return { message: text } => {
                place.set(Place::Dock);
                message.set(text);
                leave_dashboard(&bench);
                self.show(true);
            }
            | Order::Review { decided, reviewed } => {
                decisions.set(decided);
                draft.set(reviewed);
            }
            | Order::Seen => news.set(false),
            | Order::Send { text } => {
                if !*busy.peek() {
                    message.set(text);
                    self.send(bench);
                }
            }
            | Order::StartOver => self.start_over(),
            | Order::Stop => self.stop(),
        }
    }
    /// Do what the person did in the chat, or have ACORN's window do it when this window holds only the chat.
    pub(super) fn order(self, bench: Workbench, order: Order) {
        let Self { mut message, .. } = self;
        if self.is_window() {
            self.wake();
            if matches!(order, Order::Send { .. } | Order::StartOver) {
                message.set(String::new());
            }
            if matches!(order, Order::OpenFile { .. } | Order::OpenSettings) {
                script::focus_oakley_window();
                script::notify_dashboard("Opened in the ACORN workspace.", "info");
            }
            order.post();
        } else {
            self.obey(bench, order);
        }
    }
}
impl Order {
    /// Send this to ACORN's window.
    fn post(self) {
        script::post_to_oakley_window(&self);
    }
}
/// The dashboard shows neither the dock nor the details drawer, so go to a page that does.
fn leave_dashboard(bench: &Workbench) {
    if bench.page() == "dashboard" {
        bench.go(Route::Page { page: "portfolio".into() });
    }
}
/// The window that holds only Oakley's chat.
#[component]
pub(crate) fn OakleyWindow() -> Element {
    let oakley = use_context::<OakleyState>();
    let OakleyState { decisions, draft, .. } = oakley;
    let mut is_linked = use_signal(|| false);
    let mut is_left = use_signal(|| false);
    // The decisions and draft that both windows have.
    let mut shared = use_signal(|| None::<(Vec<(String, bool)>, Option<Draft>)>);
    use_future(move || async move {
        let mut channel = script::oakley_window_channel();
        let mut last = None::<String>;
        while let Ok(update) = channel.recv::<Update>().await {
            match update {
                | Update::Left => {
                    is_linked.set(false);
                    is_left.set(true);
                }
                | Update::Shown(mirror) => {
                    let is_new_message = last.as_ref() != Some(&mirror.message);
                    last = Some(mirror.message.clone());
                    shared.set(Some((mirror.decisions.clone(), mirror.draft.clone())));
                    mirror.show(oakley, is_new_message);
                    is_left.set(false);
                    is_linked.set(true);
                }
            }
        }
    });
    use_effect(move || {
        let current = (decisions(), draft());
        let is_changed = shared.peek().as_ref().is_some_and(|known| *known != current);
        if is_changed {
            let (decided, reviewed) = current.clone();
            shared.set(Some(current));
            Order::Review { decided, reviewed }.post();
        }
    });
    let place = popout_noun();
    rsx! {
        document::Title { "Oakley · {APP_NAME}" }
        h1 { class: "oakley-spoken", "Chat with Oakley" }
        if is_linked() {
            div { class: "oakley-window-chat",
                onfocusin: move |_| oakley.wake(),
                onkeydown: move |_| oakley.wake(),
                onpointerenter: move |_| oakley.wake(),
                ChatPanel {}
            }
        } else if is_left() {
            div { class: "oakley-window-note", role: "status",
                Icon { name: "info" }
                p { strong { "Oakley's chat is not here" } }
                p { "{WINDOW_LEFT} You can close this {place}." }
                button { r#type: "button", onclick: move |_| script::restart_oakley_window(), "Open ACORN here" }
            }
        } else {
            div { class: "oakley-window-note", role: "status", p { "Loading the chat…" } }
        }
    }
}
/// Keep the chat's window, if it is open, the same as the chat here, and do what the person does there.
///
/// This belongs to the frame that every page shares, because the chat's window stays open whatever page shows here.
pub(crate) fn use_chat_window() {
    let bench = Workbench::use_current();
    let oakley = use_context::<OakleyState>();
    let OakleyState { hidden, place, .. } = oakley;
    let workspace = bench.workspace;
    let files = use_memo(move || workspace.read().files.len());
    use_effect(move || {
        if place() == Place::Away {
            script::post_to_oakley_window(&Update::Shown(Box::new(Mirror::of(oakley, files()))));
        }
    });
    // Hiding Oakley hides its chat everywhere. The window hands back what is in its composer as it closes.
    use_effect(move || {
        if hidden() && place() == Place::Away {
            script::close_oakley_window();
        }
    });
    use_future(move || {
        let bench = bench.clone();
        async move {
            let mut channel = script::oakley_window_channel();
            while let Ok(order) = channel.recv::<Order>().await {
                oakley.obey(bench.clone(), order);
            }
        }
    });
}
