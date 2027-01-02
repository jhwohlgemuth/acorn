//! Oakley in the workspace: the dock, the chat, its connection settings and the exchange with a model.
//! What Oakley can do in the workspace is in [`crate::assistant`].
use crate::{
    assistant::context::{unvalidated_selection, validate_activity},
    assistant::review::Draft,
    assistant::{Consent, Service, SharedSource},
    script,
    ui::{off_on_choices, Icon, SegmentedChoice},
};
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::oakley::{CONNECTIONS, LOCAL_SERVICE};
use core::future::Future;
use core::str::FromStr;
use dioxus::core::Runtime;
use dioxus::prelude::*;
use exchange::{Entry, Evidence, Question};
use serde_json::{json, Value};
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};

mod connection;
mod dock;
mod exchange;
mod fixes;
pub(crate) mod notice;
mod panel;
mod reply;
mod settings;
mod setup;
mod window;
use dock::{Alertness, Reaction};
pub(crate) use dock::{DockEdge, OakleyDockChoice};
use fixes::AcceptedFix;
pub(crate) use fixes::{use_fixes, use_opener_fixes};
pub(crate) use notice::{OakleyNoticeChoice, OakleyNotices};
pub(crate) use panel::OakleyChat;
pub(crate) use settings::OakleySettings;
use window::Place;
pub(crate) use window::{use_chat_window, OakleyWindow};

/// Which drawing of Oakley shows in the dock.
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
/// The screen edge that the user chose for the dock.
#[derive(Clone, Copy)]
pub(crate) struct OakleyDock(pub(crate) Signal<DockEdge>);
/// Whether the user chose to hide the Oakley dock and chat.
#[derive(Clone, Copy)]
pub(crate) struct OakleyHidden(pub(crate) Signal<bool>);
/// Oakley's connection, sharing and permission choices and its conversation, shared by the chat panel and Settings.
#[derive(Clone, Copy)]
pub(crate) struct OakleyState {
    /// Fixes that became unsaved changes, in order, with the texts that tell whether they were undone.
    accepted: Signal<Vec<AcceptedFix>>,
    access: Signal<String>,
    agent: Signal<String>,
    /// Whether someone used Oakley not long ago; it sleeps or is bored otherwise.
    alertness: Signal<Alertness>,
    /// Whether a request is under way. A cancelled one still is until it has ended.
    asking: Signal<bool>,
    avatar: Signal<AvatarStyle>,
    browser_consent: Signal<Option<Consent>>,
    busy: Signal<bool>,
    /// The selected file and its validation, when the workspace holds no current one.
    checked: Memo<Option<(SuppliedFile, Value)>>,
    consent: Signal<String>,
    /// Changes when a new conversation starts, so an action that ends late is not shown in it.
    conversation: Signal<u64>,
    decisions: Signal<Vec<(String, bool)>>,
    draft: Signal<Option<Draft>>,
    endpoint_mode: Signal<String>,
    endpoint_model: Signal<String>,
    endpoint_origin: Signal<String>,
    endpoint_profile: Signal<String>,
    error: Signal<String>,
    /// What Oakley read for its last answer, while it can check the answer.
    evidence: Signal<Option<Evidence>>,
    /// How many files ACORN's window has loaded, when this one holds only the chat.
    files: Signal<usize>,
    /// Whether the dock and chat are hidden.
    hidden: Signal<bool>,
    /// Text in the composer.
    message: Signal<String>,
    /// Whether something came while the chat was closed.
    news: Signal<bool>,
    /// Whether the person wants system notifications.
    notices: Signal<bool>,
    offline: Signal<bool>,
    /// Whether the chat is open.
    open: Signal<bool>,
    /// An action that waits for the person.
    pending: Signal<Option<Question>>,
    /// Where the chat is.
    place: Signal<Place>,
    /// Counts the reactions, so the end of one does not end the next.
    reacted: Signal<u64>,
    /// What Oakley does just now because something happened.
    reaction: Signal<Option<Reaction>>,
    /// Changes with every message and when one is cancelled, so work for an earlier one stops.
    run: Signal<u64>,
    /// The action that is running.
    running: Signal<Option<String>>,
    saved_credential: Signal<bool>,
    service: Signal<Option<Service>>,
    service_input: Signal<String>,
    /// Whether the loaded content goes along with the messages.
    share: Signal<bool>,
    /// Whether an answer came just now.
    speaking: Signal<bool>,
    /// Counts what the person does with Oakley, so it can tell when that stops.
    stirred: Signal<u64>,
    transport: Signal<String>,
    turns: Signal<Vec<Entry>>,
}
/// Values both the chat panel and Settings derive from [`OakleyState`] and the workspace.
struct OakleyView {
    confirmed: bool,
    connection_count: usize,
    connection_index: usize,
    consent_key: String,
    current_consent: Option<Consent>,
    endpoint: Option<Value>,
    is_service: bool,
    /// Whether the loaded content goes along with the messages.
    shares: bool,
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
        let share = use_signal(|| true);
        let transport = use_signal(|| if native { "acp" } else { "browser" }.to_string());
        let is_window = is_chat_window();
        let unchecked = use_memo(move || {
            // ACORN's window sends the messages, so the chat's own window has nothing to check.
            let shares = !is_window && share() && uses_service(native, &transport());
            shares.then(|| unvalidated_selection(&workspace.read())).flatten()
        });
        let checked = use_memo(move || unchecked().and_then(|file| validate_activity(&file.content).map(|result| (file, result))));
        let state = Self {
            accepted: use_signal(Vec::new),
            access: use_signal(String::new),
            agent: use_signal(|| "opencode".to_string()),
            alertness: use_signal(Alertness::default),
            asking: use_signal(|| false),
            avatar: use_context::<OakleyAvatar>().0,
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
            evidence: use_signal(|| None),
            files: use_signal(|| 0),
            hidden: use_context::<OakleyHidden>().0,
            message: use_signal(String::new),
            news: use_signal(|| false),
            notices: use_context::<OakleyNotices>().0,
            offline: use_signal(|| false),
            open: use_signal(|| is_window),
            pending: use_signal(|| None),
            place: use_signal(|| if is_window { Place::Window } else { Place::Dock }),
            reacted: use_signal(|| 0),
            reaction: use_signal(|| None),
            run: use_signal(|| 0),
            running: use_signal(|| None),
            saved_credential: use_signal(|| false),
            service: use_signal(|| None::<Service>),
            service_input: use_signal(|| LOCAL_SERVICE.to_owned()),
            share,
            speaking: use_signal(|| false),
            stirred: use_signal(|| 0),
            transport,
            turns: use_signal(Vec::new),
        };
        let Self {
            mut accepted,
            mut decisions,
            mut draft,
            mut evidence,
            turns,
            ..
        } = state;
        use_effect(move || {
            let allowed = state.view(native).asked();
            let is_stale = evidence
                .read()
                .as_ref()
                .is_some_and(|kept| !kept.is_current(&allowed, &workspace.read().files));
            // The chat's own window gets no results, only whether ACORN's window has them.
            if is_stale && !is_window {
                evidence.set(None);
            }
        });
        use_effect(move || {
            // Decisions name a proposal by its message number, and a new conversation counts from one again.
            if turns.read().is_empty() {
                accepted.set(Vec::new());
                decisions.set(Vec::new());
                evidence.set(None);
                let kept = draft.peek().clone().map(Draft::detached);
                draft.set(kept);
            }
        });
        use_future(move || async move {
            let mut hidden = script::page_hidden_channel();
            while hidden.recv::<Value>().await.is_ok() {
                state.sleep();
            }
        });
        use_context_provider(|| state)
    }
    /// `file` as the request carries it, with its validation: Oakley's own when the workspace holds no current one.
    fn project(&self, file: &SuppliedFile, snapshot: &Workspace) -> Result<SharedSource, String> {
        let checked = self.checked.read();
        let own = checked.as_ref().filter(|(source, _)| source == file).map(|(_, result)| result);
        SharedSource::project(file, own.or_else(|| snapshot.validations.get(&file.path)))
    }
    /// What the current choices share and whether the user has allowed sending it.
    fn view(&self, native: bool) -> OakleyView {
        let transport = (self.transport)();
        let is_service = uses_service(native, &transport);
        let shares = (self.share)() && transport != "needle";
        let endpoint = (transport == "endpoint").then(|| json!({"origin":(self.endpoint_origin)(),"model":(self.endpoint_model)(),"mode":(self.endpoint_mode)(),"profile":(self.endpoint_profile)(),"use_saved_credential":(self.saved_credential)()}));
        let consent_key =
            json!({"agent":(self.agent)(),"endpoint":endpoint,"offline":(self.offline)(),"shares":shares,"needle":transport == "needle"}).to_string();
        let current_consent = (self.service)().map(|service| Consent {
            origin: service.origin,
            model: service.model,
            provider: service.provider,
            shares,
        });
        let confirmed = if is_service {
            current_consent.is_some() && (self.browser_consent)() == current_consent
        } else {
            (self.consent)() == consent_key
        };
        let connections = connections(native);
        let connection_index = connections.iter().position(|(value, _, _)| *value == transport).unwrap_or_default();
        OakleyView {
            confirmed,
            connection_count: connections.len(),
            connection_index,
            consent_key,
            current_consent,
            endpoint,
            is_service,
            shares,
        }
    }
}
impl OakleyView {
    /// What the person is asked to allow, so that an OK given for it does not count for anything else.
    fn asked(&self) -> String {
        if self.is_service {
            json!(self.current_consent).to_string()
        } else {
            self.consent_key.clone()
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
/// Whether this is ACORN Desktop, or the chat's own window that it opened.
pub(crate) fn available() -> bool {
    let has_native = |window: &wasm_bindgen::JsValue| js_sys::Reflect::has(window, &"__TAURI_INTERNALS__".into()).unwrap_or(false);
    let window = js_sys::global();
    let is_opened_by_native = || js_sys::Reflect::get(&window, &"opener".into()).is_ok_and(|opener| has_native(&opener));
    has_native(&window) || (is_chat_window() && is_opened_by_native())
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
/// Whether this tab or window holds only Oakley's chat.
pub(crate) fn is_chat_window() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyWindow".into()).is_ok_and(|value| value.is_truthy())
}
/// Run `task` for as long as the app runs, whatever becomes of the component that starts it.
///
/// `spawn_forever` would run it above the app, whose state it may not use there.
pub(crate) fn keep_running(task: impl Future<Output = ()> + 'static) {
    Runtime::current().in_scope(ScopeId::APP, || spawn(task));
}
/// A choice between the theme's drawing of Oakley and one that stays the same in every theme.
#[component]
pub(crate) fn OakleyAvatarChoice() -> Element {
    let mut avatar = use_context::<OakleyAvatar>().0;
    rsx! {
        div { class: "oakley-choice-field",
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
/// A slide control as wide as its options, followed by an icon and a label; `onchange` receives the new value.
#[component]
fn OakleyChoiceRow(
    icon: &'static str,
    label: &'static str,
    value: String,
    choices: Vec<(String, String, String)>,
    disabled: bool,
    onchange: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "oakley-toggle-row",
            span { class: "oakley-control-label", Icon { name: icon } "{label}" }
            SegmentedChoice { label, class: "vocabulary-choices oakley-toggle", value, choices, disabled, onchange }
        }
    }
}
/// An OFF/ON slide control with an icon and label; `onchange` receives the new state.
#[component]
pub(crate) fn OakleyToggle(icon: &'static str, label: &'static str, checked: bool, disabled: bool, onchange: EventHandler<bool>) -> Element {
    rsx! {
        OakleyChoiceRow { icon, label, value: String::from(if checked { "on" } else { "off" }), choices: off_on_choices(), disabled, onchange: move |value: String| { let next = value == "on"; if next != checked { onchange.call(next); } } }
    }
}
/// Whether messages go to the assistant service: always in a browser, and by choice in ACORN Desktop.
fn uses_service(native: bool, transport: &str) -> bool {
    !native || transport == "service"
}

#[cfg(test)]
mod tests;
