//! Planning page: read-only `.wiki` portfolio views recomputed from the loaded workspace.
//!
//! The route is `/planning?ptab=<tab>&pplan=<plan id>&pphase=<phase id>`. Tab names are stable URL values; an unknown or
//! missing tab falls back to the leftmost tab, [`TabType::Overview`]. Search state lives on the page, not in the URL, so
//! following a result to Overview or the Phase Tracker and back keeps the query.
use crate::tabs::{tab_id, TabItem, TabPanels, Tabs};
use crate::ui::{EmptyPage, Icon, Route, APP_NAME};
use crate::view_memory;
use acorn_web::search::SearchOptions;
use dioxus::prelude::*;
pub(crate) use network::PlanNetwork;
pub(crate) use overview::Overview;
pub(crate) use phases::Phases;
use search::Filters;
pub(crate) use search::Search;
use strum::{EnumIter, IntoEnumIterator};

pub(crate) mod network;
pub(crate) mod overview;
pub(crate) mod phases;
pub(crate) mod sample;
pub(crate) mod search;

/// Key of the Planning page in saved tab settings.
const PAGE: &str = "planning";
/// One Planning tab; [`TabType::name`] is the stable `ptab` URL value.
#[derive(Clone, Copy, Debug, Default, EnumIter, Eq, PartialEq)]
pub(crate) enum TabType {
    /// Dashboard totals and the authoritative plan queue; the leftmost and default tab.
    #[default]
    Overview,
    /// Plan relationship diagram, labeled Graph.
    Network,
    /// Phase Tracker cards and columns.
    Phases,
    /// Full-text and regular expression search.
    Search,
}
impl From<&str> for TabType {
    /// Parse a `ptab` URL value, falling back to [`TabType::Overview`].
    fn from(value: &str) -> Self {
        Self::iter().find(|tab| tab.name() == value).unwrap_or_default()
    }
}
impl TabType {
    /// Tabs in display order.
    pub(crate) const ORDER: [Self; 4] = [Self::Overview, Self::Phases, Self::Network, Self::Search];
    /// Decorative icon.
    fn icon(self) -> &'static str {
        match self {
            | Self::Network => "graph",
            | Self::Overview => "portfolio",
            | Self::Phases => "list",
            | Self::Search => "search",
        }
    }
    /// Visible tab label.
    fn label(self) -> &'static str {
        match self {
            | Self::Network => "Graph",
            | Self::Overview => "Overview",
            | Self::Phases => "Phase Tracker",
            | Self::Search => "Search",
        }
    }
    /// Stable `ptab` URL value and element ID suffix.
    pub(crate) fn name(self) -> &'static str {
        match self {
            | Self::Network => "network",
            | Self::Overview => "overview",
            | Self::Phases => "phases",
            | Self::Search => "search",
        }
    }
    /// Planning tabs in display order.
    pub(crate) fn tabs() -> Vec<TabItem> {
        Self::ORDER
            .iter()
            .map(|tab| TabItem::new(tab.name(), tab.label(), Some(tab.icon())))
            .collect()
    }
}
/// `one` when `count` is one, otherwise `many`.
pub(crate) fn noun(count: usize, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 {
        one
    } else {
        many
    }
}
/// Shared empty state. Overview supplies the sample controls, and the other tabs link to them.
#[component]
fn EmptyPlanning(icon: &'static str, children: Option<Element>) -> Element {
    rsx! {
        EmptyPage { icon, title: "No planning wiki loaded",
            p { "Open a project with a " code { ".wiki" } " folder from " Link { to: Route::Home {}, "Home" } " or try the bundled sample." }
            if let Some(actions) = children {
                {actions}
            } else {
                Link { to: Route::Planning { ptab: TabType::Overview.name().into(), pplan: String::new(), pphase: String::new() }, "Find sample data in Overview →" }
            }
        }
    }
}
/// Planning page; `ptab` selects a tab (else the last saved tab), `pplan` a plan and `pphase` one of its phases, all from the URL.
#[component]
pub(crate) fn Planning(ptab: String, pplan: String, pphase: String) -> Element {
    let nav = use_navigator();
    let items = TabType::tabs();
    let requested = if ptab.is_empty() {
        view_memory::remembered(PAGE).unwrap_or_default()
    } else {
        ptab
    };
    let tab = TabType::from(requested.as_str());
    let selected = tab.name();
    let plan = pplan.clone();
    let query = use_signal(String::new);
    let options = use_signal(SearchOptions::default);
    let filters = use_signal(Filters::default);
    rsx! {
        document::Title { "Planning · {APP_NAME}" }
        section { class: "page tool-page planning-page", "data-page": "planning",
            h1 { class: "page-title", Icon { name: "planning" } "Planning" }
            p { class: "lede", "Read-only planning portfolios from loaded .wiki folders. Plans relate only to research in their own project." }
            Tabs { label: "Planning views", prefix: "planning", class: "review-modes", items, selected, panels: TabPanels::PerTab("planning-panel".into()),
                onselect: move |name: String| { view_memory::remember(PAGE, &name); nav.replace(Route::Planning { ptab: name, pplan: plan.clone(), pphase: String::new() }); },
            }
            div { id: "planning-panel-{selected}", class: "planning-panel", role: "tabpanel", "aria-labelledby": tab_id("planning", selected),
                match tab {
                    | TabType::Network => rsx! { PlanNetwork { selected: pplan } },
                    | TabType::Overview => rsx! { Overview { selected: pplan } },
                    | TabType::Phases => rsx! { Phases { plan: pplan, phase: pphase } },
                    | TabType::Search => rsx! { Search { query, options, filters } },
                }
            }
        }
    }
}
