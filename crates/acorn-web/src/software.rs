//! Software page: overview, quality and Big-O comparison tabs.
use crate::script;
use crate::tabs::{TabItem, TabPanels, Tabs};
use crate::ui::{editor_popout, Icon, ToolWorkspace};
use crate::view_memory;
use acorn_web::operations::Tool;
use dioxus::prelude::*;
use strum::{EnumIter, IntoEnumIterator};

/// Key of the Code page in saved tab settings.
const PAGE: &str = "code";
/// One tab of the Code page.
#[derive(Clone, Copy, Debug, Default, EnumIter, PartialEq)]
pub(crate) enum SoftwareTab {
    /// Big-O comparison tool.
    BigO,
    /// Software overview (default).
    #[default]
    Overview,
    /// Software quality.
    Quality,
}
impl From<&str> for SoftwareTab {
    /// Parse a tab name or fragment, falling back to the default tab.
    fn from(value: &str) -> Self {
        let value = value.trim_start_matches('#');
        Self::iter().find(|tab| tab.name() == value).unwrap_or_default()
    }
}
impl SoftwareTab {
    /// Tabs in display order.
    const ORDER: [Self; 3] = [Self::Overview, Self::Quality, Self::BigO];
    /// URL fragment; empty for the default tab.
    pub(crate) fn fragment(self) -> &'static str {
        match self {
            | Self::BigO => "big-o",
            | Self::Overview => "",
            | Self::Quality => "quality",
        }
    }
    /// Decorative icon.
    fn icon(self) -> &'static str {
        match self {
            | Self::BigO => "chart",
            | Self::Overview => "info",
            | Self::Quality => "shield",
        }
    }
    /// Visible tab label.
    fn label(self) -> &'static str {
        match self {
            | Self::BigO => "Big-O",
            | Self::Overview => "Overview",
            | Self::Quality => "Quality",
        }
    }
    /// Stable tab name used in element IDs.
    pub(crate) fn name(self) -> &'static str {
        match self {
            | Self::BigO => "big-o",
            | Self::Overview => "overview",
            | Self::Quality => "quality",
        }
    }
}
/// Software page with a tab list; Overview is selected unless the URL names another tab.
#[component]
pub(crate) fn Software(page: String) -> Element {
    let mut selected = use_signal(move || if page == Tool::BigO.slug() { SoftwareTab::BigO } else { initial_tab() });
    use_hook(move || script::show_software_url(selected.peek().fragment()));
    let tab = selected();
    let items = SoftwareTab::ORDER
        .iter()
        .map(|tab| TabItem::new(tab.name(), tab.label(), Some(tab.icon())))
        .collect::<Vec<_>>();
    let panel = match tab {
        | SoftwareTab::BigO => rsx! { ToolWorkspace { initial_tool: Tool::BigO, review: false, embedded: true } },
        | SoftwareTab::Overview => {
            rsx! { div { class: "card", h2 { "Under construction" } p { "This tab will summarize software research activity." } } }
        }
        | SoftwareTab::Quality => rsx! { div { class: "card", h2 { "Under construction" } p { "This tab will assess software quality." } } },
    };
    if editor_popout() && tab == SoftwareTab::BigO {
        rsx! { ToolWorkspace { initial_tool: Tool::BigO, review: false } }
    } else {
        rsx! {
            document::Title { "Code · ACORN Research Intelligence" }
            section { class: "page tool-page software-page", "data-page": "software",
                h1 { class: "page-title", Icon { name: "code" } "Code" }
                p { class: "lede", "Summarize software, review its quality, or compare algorithmic complexity." }
                Tabs { label: "Code view", prefix: "software", class: "review-modes software-modes", panels: TabPanels::Shared("software-panel".into()), selected: tab.name(),
                    items,
                    onselect: move |name: String| {
                        let next = SoftwareTab::from(name.as_str());
                        selected.set(next);
                        view_memory::remember(PAGE, next.name());
                        script::show_software_url(next.fragment());
                    } }
                div { id: "software-panel", role: "tabpanel", "aria-labelledby": crate::tabs::tab_id("software", tab.name()), {panel} }
            }
        }
    }
}
/// Tab named by the URL fragment captured before routing or the current fragment, else the last saved tab.
fn initial_tab() -> SoftwareTab {
    let global = js_sys::global();
    let read = |target: &wasm_bindgen::JsValue, key: &str| js_sys::Reflect::get(target, &key.into()).ok().and_then(|value| value.as_string());
    let captured = read(&global, "acornInitialSoftwareFragment").filter(|fragment| !fragment.is_empty());
    let current = js_sys::Reflect::get(&global, &"location".into())
        .ok()
        .and_then(|location| read(&location, "hash"));
    let fragment = captured
        .or(current)
        .filter(|fragment| !fragment.trim_start_matches('#').is_empty())
        .or_else(|| view_memory::remembered(PAGE))
        .unwrap_or_default();
    SoftwareTab::from(fragment.as_str())
}
