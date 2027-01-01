//! Oakley's dock: which screen edge holds it, and the avatar state that tells the person what Oakley is doing.
use super::OakleyDock;
use crate::script;
use crate::ui::{Icon, SegmentedChoice};
use core::str::FromStr;
use dioxus::prelude::*;
use strum::{AsRefStr, EnumIter, EnumString, IntoEnumIterator};

/// The smooth and the pixel drawing named `$name`.
macro_rules! drawings {
    ($name:literal) => {
        (
            include_str!(concat!("../../design-system/oakley/svg/oakley-", $name, ".svg")),
            include_str!(concat!("../../design-system/oakley/svg/pixel/oakley-pixel-", $name, ".svg")),
        )
    };
}
/// How much Oakley notices, which depends on how long ago someone used it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Alertness {
    /// Nobody can see Oakley, or nobody did anything with it for a while.
    #[default]
    Asleep,
    /// Someone pointed at Oakley or used the chat not long ago.
    Awake,
    /// Nobody did anything with Oakley for a while, and it did not fall asleep.
    Bored,
}
/// Screen edge that holds the dock. The chat slides out from the same edge.
#[derive(AsRefStr, Clone, Copy, Debug, Default, EnumIter, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum DockEdge {
    /// The middle of the right edge.
    #[default]
    Right,
    /// The middle of the bottom edge.
    Bottom,
    /// The middle of the top edge.
    Top,
}
/// What Oakley is doing, in the order that one state takes the place of another.
#[derive(AsRefStr, Clone, Copy, Debug, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum Mood {
    /// Waiting for the person to allow or decline an action.
    Asking,
    /// The last message failed.
    Stuck,
    /// Running an action in the workspace.
    Working,
    /// Waiting for the model.
    Thinking,
    /// A reply came while the chat was closed.
    News,
    /// A reply came just now.
    Speaking,
    /// Nobody did anything with Oakley for a while, and it waits with heavy eyes.
    Bored,
    /// Nobody did anything with Oakley for a while, or nobody can see it.
    Sleeping,
    /// Ready for a message.
    Idle,
}
/// Something short that Oakley does once when something happens, before it shows its [`Mood`] again.
#[derive(AsRefStr, Clone, Copy, Debug, EnumIter, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum Reaction {
    /// Oakley is done answering.
    DoubleBlink,
    /// The chat opens.
    Hop,
    /// A message is on its way.
    Nod,
    /// Oakley wakes from its sleep.
    Stretch,
    /// Everything that the person checked is valid.
    Wiggle,
    /// The chat closes.
    Wink,
}
/// What decides Oakley's [`Mood`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct Signs {
    /// Whether Oakley is awake, asleep or bored.
    pub(crate) alertness: Alertness,
    /// An action waits for the person's answer.
    pub(crate) asking: bool,
    /// A message is on its way or being answered.
    pub(crate) busy: bool,
    /// The last message failed.
    pub(crate) failed: bool,
    /// An action is running.
    pub(crate) running: bool,
    /// A reply came just now.
    pub(crate) speaking: bool,
    /// A reply came while the chat was closed.
    pub(crate) unread: bool,
}
impl Alertness {
    /// What becomes of Oakley once it was left alone: as often bored as asleep, for a `chance` from 0 up to 1.
    pub(super) fn left_alone(chance: f64) -> Self {
        if chance < 0.5 {
            Self::Asleep
        } else {
            Self::Bored
        }
    }
}
impl DockEdge {
    /// The option for this edge: its value, label and tooltip.
    fn choice(self) -> (String, String, String) {
        let (label, title) = match self {
            | Self::Bottom => ("Bottom", "Dock Oakley at the bottom of the window"),
            | Self::Right => ("Right", "Dock Oakley on the right side of the window"),
            | Self::Top => ("Top", "Dock Oakley at the top of the window"),
        };
        (self.as_ref().to_owned(), label.to_owned(), title.to_owned())
    }
    /// The saved edge, or the right one when nothing valid was saved.
    pub(crate) fn saved(value: Option<&str>) -> Self {
        value.and_then(|value| Self::from_str(value).ok()).unwrap_or_default()
    }
}
impl From<Signs> for Mood {
    fn from(signs: Signs) -> Self {
        match signs {
            | Signs { asking: true, .. } => Self::Asking,
            | Signs { running: true, .. } => Self::Working,
            | Signs { busy: true, .. } => Self::Thinking,
            | Signs { failed: true, .. } => Self::Stuck,
            | Signs { unread: true, .. } => Self::News,
            | Signs { speaking: true, .. } => Self::Speaking,
            | Signs { alertness, .. } => match alertness {
                | Alertness::Asleep => Self::Sleeping,
                | Alertness::Awake => Self::Idle,
                | Alertness::Bored => Self::Bored,
            },
        }
    }
}
impl Mood {
    /// The smooth and the pixel drawing.
    pub(super) fn drawings(self) -> (&'static str, &'static str) {
        match self {
            | Self::Asking | Self::Stuck => drawings!("huh"),
            | Self::Bored => drawings!("bored"),
            | Self::Idle => drawings!("idle"),
            | Self::News => drawings!("news"),
            | Self::Sleeping => drawings!("sleeping"),
            | Self::Speaking => drawings!("speaking"),
            | Self::Thinking => drawings!("thinking"),
            | Self::Working => drawings!("broadcast"),
        }
    }
    /// The state in words, for the dock's tooltip and for screen readers.
    pub(super) fn label(self) -> &'static str {
        match self {
            | Self::Asking => "Needs your answer",
            | Self::Bored => "Bored",
            | Self::Idle => "Ready",
            | Self::News => "New reply",
            | Self::Sleeping => "Asleep",
            | Self::Speaking => "Answered",
            | Self::Stuck => "Something went wrong",
            | Self::Thinking => "Thinking",
            | Self::Working => "Working in the workspace",
        }
    }
}
impl Reaction {
    /// The smooth and the pixel drawing.
    pub(super) fn drawings(self) -> (&'static str, &'static str) {
        match self {
            | Self::DoubleBlink => drawings!("double-blink"),
            | Self::Hop => drawings!("hop"),
            | Self::Nod => drawings!("nod"),
            | Self::Stretch => drawings!("stretch"),
            | Self::Wiggle => drawings!("wiggle"),
            | Self::Wink => drawings!("wink"),
        }
    }
    /// How long it shows, in milliseconds: until its drawing has moved, but not for the rest that follows in the drawing.
    pub(super) fn duration(self) -> u32 {
        match self {
            | Self::DoubleBlink => 800,
            | Self::Hop => 1_100,
            | Self::Nod => 1_200,
            | Self::Stretch => 1_800,
            | Self::Wiggle => 2_000,
            | Self::Wink => 1_600,
        }
    }
    /// This reaction, unless `mood` tells the person about something that they have to see.
    pub(super) fn during(self, mood: Mood) -> Option<Self> {
        (!matches!(mood, Mood::Asking | Mood::Stuck)).then_some(self)
    }
}
/// A choice of the screen edge that holds Oakley.
#[component]
pub(crate) fn OakleyDockChoice() -> Element {
    let mut dock = use_context::<OakleyDock>().0;
    rsx! {
        div { class: "oakley-choice-field",
            span { class: "oakley-control-label", Icon { name: "panel" } "Oakley's place" }
            SegmentedChoice { label: "Oakley's place", class: "vocabulary-choices oakley-dock-choices", value: dock().as_ref().to_owned(),
                choices: DockEdge::iter().map(DockEdge::choice).collect::<Vec<_>>(),
                onchange: move |value: String| {
                    dock.set(DockEdge::saved(Some(&value)));
                    script::set_oakley_dock(&value);
                }
            }
        }
    }
}
