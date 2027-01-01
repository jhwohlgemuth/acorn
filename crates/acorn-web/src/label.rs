//! Tag labels. Operating-system tags: canonical `os:<name>` labels and legacy bare OS tags, shown with the platform's logo and
//! brand colour. Names, aliases and logos follow the OKF Plan Browser so both tools label plans alike.
use acorn_web::util::constants::operating_system::{ALIASES, ANDROID, DEBIAN, FEDORA, FREEBSD, LINUX, MACOS, RED_HAT, UBUNTU, WINDOWS};
use dioxus::prelude::*;

/// Every operating system with a label, by identifier.
const LABELS: [Label; 11] = [
    Label {
        id: "android",
        logo: ANDROID,
        name: "Android",
    },
    Label {
        id: "debian",
        logo: DEBIAN,
        name: "Debian",
    },
    Label {
        id: "fedora",
        logo: FEDORA,
        name: "Fedora",
    },
    Label {
        id: "freebsd",
        logo: FREEBSD,
        name: "FreeBSD",
    },
    Label {
        id: "ios",
        logo: MACOS,
        name: "iOS",
    },
    Label {
        id: "ipados",
        logo: MACOS,
        name: "iPadOS",
    },
    Label {
        id: "linux",
        logo: LINUX,
        name: "Linux",
    },
    Label {
        id: "macos",
        logo: MACOS,
        name: "macOS",
    },
    Label {
        id: "red-hat",
        logo: RED_HAT,
        name: "Red Hat",
    },
    Label {
        id: "ubuntu",
        logo: UBUNTU,
        name: "Ubuntu",
    },
    Label {
        id: "windows",
        logo: WINDOWS,
        name: "Windows",
    },
];
/// One operating system a tag names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Label {
    /// Identifier used in `os:<id>` tags and as the colour key.
    pub(crate) id: &'static str,
    /// SVG path of the logo on a 24 unit grid.
    pub(crate) logo: &'static str,
    /// Display name.
    pub(crate) name: &'static str,
}
impl Label {
    /// The `data-os` value for a tag chip, empty when the tag names no operating system.
    pub(crate) fn key(tag: &str) -> &'static str {
        Self::parse(tag).map(|label| label.id).unwrap_or_default()
    }
    /// The operating system `tag` names, accepting canonical `os:` labels and legacy bare tags such as `linux`.
    pub(crate) fn parse(tag: &str) -> Option<Self> {
        let lowered = tag
            .trim()
            .to_lowercase()
            .split([' ', '_'])
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let key = lowered
            .strip_prefix("os:")
            .or_else(|| lowered.strip_prefix("platform:"))
            .unwrap_or(&lowered);
        ALIASES
            .iter()
            .find(|(alias, _)| *alias == key)
            .and_then(|(_, id)| LABELS.iter().find(|label| label.id == *id))
            .copied()
    }
}
/// A tag's visible content: an operating system's logo and name, or the tag text with an optional `#`.
#[component]
pub(crate) fn TagLabel(tag: String, #[props(default)] hash: bool) -> Element {
    rsx! {
        match Label::parse(&tag) {
            Some(os) => rsx! {
                svg { class: "os-logo", view_box: "0 0 24 24", "aria-hidden": "true", path { d: os.logo } }
                span { class: "os-name", title: "Operating system: os:{os.id}", "{os.name}" }
            },
            None => rsx! { if hash { "#" } "{tag}" },
        }
    }
}
