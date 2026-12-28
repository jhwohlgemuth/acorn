//! Shared tab list: one visual design and WAI-ARIA tab semantics for every tabbed view.
use crate::abbreviation::Abbreviated;
use crate::script;
use crate::ui::Icon;
use dioxus::prelude::*;

/// Where the panels controlled by a [`Tabs`] list live.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TabPanels {
    /// One panel per tab, identified as `{prefix}-{name}`.
    PerTab(String),
    /// One panel whose content follows the selected tab.
    Shared(String),
}
/// One tab in a [`Tabs`] list.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TabItem {
    /// Optional decorative icon shown before the label.
    pub(crate) icon: Option<&'static str>,
    /// Visible tab name.
    pub(crate) label: String,
    /// Stable value reported to `onselect` and used in element IDs.
    pub(crate) name: String,
}
impl TabItem {
    /// Create a tab with a stable name, visible label and optional icon.
    pub(crate) fn new(name: impl Into<String>, label: impl Into<String>, icon: Option<&'static str>) -> Self {
        Self {
            icon,
            label: label.into(),
            name: name.into(),
        }
    }
}
impl TabPanels {
    /// Element ID of the panel controlled by the named tab.
    fn id(&self, name: &str) -> String {
        match self {
            | Self::PerTab(prefix) => format!("{prefix}-{name}"),
            | Self::Shared(id) => id.clone(),
        }
    }
}
/// Name of the selected tab, or of the first tab when `selected` names none.
pub(crate) fn active_name(items: &[TabItem], selected: &str) -> String {
    let known = items.iter().any(|item| item.name == selected);
    let fallback = items.first().map(|item| item.name.clone()).unwrap_or_default();
    if known {
        selected.to_owned()
    } else {
        fallback
    }
}
/// Name of the tab a navigation key moves to, if the key navigates.
pub(crate) fn neighbor(items: &[TabItem], selected: &str, key: &Key) -> Option<String> {
    let last = items.len().saturating_sub(1);
    let current = items.iter().position(|item| item.name == selected).unwrap_or(0);
    let target = match key {
        | Key::ArrowRight => Some(if current < last { current.saturating_add(1) } else { 0 }),
        | Key::ArrowLeft => Some(if current > 0 { current.saturating_sub(1) } else { last }),
        | Key::Home => Some(0),
        | Key::End => Some(last),
        | _ => None,
    };
    target.and_then(|index| items.get(index)).map(|item| item.name.clone())
}
/// Stable element ID of a tab.
pub(crate) fn tab_id(prefix: &str, name: &str) -> String {
    format!("{prefix}-tab-{name}")
}
/// Tab list with roving focus: arrow keys, Home and End move focus and select the tab.
///
/// When `selected` names no tab, the first tab is shown as selected.
#[component]
pub(crate) fn Tabs(
    label: String,
    prefix: String,
    items: Vec<TabItem>,
    selected: String,
    panels: TabPanels,
    onselect: EventHandler<String>,
    #[props(default)] class: String,
) -> Element {
    let selected = active_name(&items, &selected);
    let keys = items.clone();
    let current = selected.clone();
    let focus_prefix = prefix.clone();
    rsx! {
        div { class: "tabs {class}", role: "tablist", "aria-label": label,
            onkeydown: move |event| {
                let next = neighbor(&keys, &current, &event.key());
                if let Some(name) = next {
                    event.prevent_default();
                    script::focus_element(&tab_id(&focus_prefix, &name));
                    onselect.call(name);
                }
            },
            for item in items {
                {
                    let active = item.name == selected;
                    let name = item.name.clone();
                    rsx! {
                        button { key: "{item.name}", id: tab_id(&prefix, &item.name), r#type: "button", role: "tab", "aria-selected": active, "aria-controls": panels.id(&item.name), tabindex: if active { "0" } else { "-1" },
                            onclick: move |_| onselect.call(name.clone()),
                            if let Some(icon) = item.icon { Icon { name: icon } }
                            Abbreviated { text: item.label.clone() }
                        }
                    }
                }
            }
        }
    }
}
