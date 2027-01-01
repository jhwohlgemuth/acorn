//! System notifications from Oakley, for when nobody can see it.
use super::{available, keep_running, OakleyState, OakleyToggle};
use crate::abbreviation::Abbreviated;
use crate::script;
use dioxus::prelude::*;
use serde::Deserialize;
use strum::EnumIter;

/// Why Oakley sends a system notification.
#[derive(Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
pub(super) enum Occasion {
    /// The answer came.
    Answer,
    /// Oakley could not finish.
    Problem,
    /// An action waits for the person.
    Question,
    /// The person turned the notifications on, so this one shows what they look like.
    Welcome,
}
/// What became of a system notification.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Outcome {
    /// The person has not allowed notifications.
    Blocked,
    /// The person clicked it.
    Opened,
    Shown,
    /// The browser or the system shows none.
    Unsupported,
}
/// Whether the person wants system notifications from Oakley. Without a saved choice only the native desktop shell has them, because a browser asks first.
#[derive(Clone, Copy)]
pub(crate) struct OakleyNotices(pub(crate) Signal<bool>);
impl OakleyState {
    /// Wait for a click on `notice`, which brings Oakley back with its chat open. A hidden Oakley stays hidden at the next start.
    async fn follow(self, mut notice: document::Eval) {
        let Self { mut hidden, .. } = self;
        if matches!(notice.recv::<Outcome>().await, Ok(Outcome::Opened)) {
            hidden.set(false);
            self.show(true);
        }
    }
    /// Send a system notification when ACORN is in the background or Oakley is hidden.
    pub(super) fn notify(self, occasion: Occasion) {
        let is_unseen = *self.hidden.peek() || !(script::is_page_in_front() || script::is_oakley_window_in_front());
        if is_unseen && *self.notices.peek() {
            keep_running(async move {
                let mut notice = self.notice(occasion);
                match notice.recv::<Outcome>().await {
                    | Ok(Outcome::Shown) => self.follow(notice).await,
                    | outcome => tracing::warn!(?outcome, "Oakley's system notification did not show"),
                }
            });
        }
    }
    fn notice(self, occasion: Occasion) -> document::Eval {
        let pictures = [
            asset!("/assets/oakley/notification.png").to_string(),
            asset!("/assets/oakley/notification-pixel.png").to_string(),
        ];
        script::oakley_notice(
            occasion.text(),
            &pictures,
            self.avatar.peek().as_ref(),
            available(),
            occasion == Occasion::Welcome,
        )
    }
}
impl Occasion {
    /// What the notification says. It quotes nothing from the chat, because others may see the screen.
    pub(super) fn text(self) -> &'static str {
        match self {
            | Self::Answer => "Your answer is ready.",
            | Self::Problem => "I could not finish. Open the chat to see why.",
            | Self::Question => "I need your OK before I go on.",
            | Self::Welcome => "I will let you know here when you cannot see me.",
        }
    }
}
impl Outcome {
    /// Why the notifications stay off, if they do.
    pub(super) fn refusal(self) -> Option<&'static str> {
        match self {
            | Self::Blocked => Some("Your browser does not allow notifications from this site. Allow them in the browser's settings for this site, then turn this on again."),
            | Self::Unsupported => Some("Notifications are not available here."),
            | Self::Opened | Self::Shown => None,
        }
    }
}
/// The switch for Oakley's system notifications. Turning it on asks the browser for permission and shows a first one.
#[component]
pub(crate) fn OakleyNoticeChoice() -> Element {
    let state = use_context::<OakleyState>();
    let mut notices = state.notices;
    let mut asking = use_signal(|| false);
    let mut refusal = use_signal(|| None::<&'static str>);
    rsx! {
        OakleyToggle { icon: "info", label: "System notifications", checked: notices(), disabled: asking(), onchange: move |is_on: bool| {
            refusal.set(None);
            if is_on {
                asking.set(true);
                let mut notice = state.notice(Occasion::Welcome);
                keep_running(async move {
                    let why = notice.recv::<Outcome>().await.unwrap_or(Outcome::Unsupported).refusal();
                    let _ = refusal.try_write().map(|mut shown| *shown = why);
                    let _ = asking.try_write().map(|mut shown| *shown = false);
                    if why.is_none() {
                        notices.set(true);
                        script::set_oakley_notices(true);
                        state.follow(notice).await;
                    }
                });
            } else {
                notices.set(false);
                script::set_oakley_notices(false);
            }
        } }
        p { class: "small muted", Abbreviated { text: "Oakley sends one when an answer is ready, when it needs your OK or when it could not finish, but only while ACORN is in the background or Oakley is hidden. It never quotes your chat." } }
        if let Some(why) = refusal() { p { class: "small", role: "alert", "{why}" } }
    }
}
