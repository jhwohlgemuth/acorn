//! Planning page: read-only `.wiki` portfolio views recomputed from the loaded workspace.
//!
//! The route is `/planning?ptab=<tab>&pplan=<plan id>&pphase=<phase id>`, written by [`PlanningQuery`], which leaves out
//! empty values. Tab names are stable URL values; an unknown or missing tab falls back to the leftmost tab,
//! [`TabType::Overview`]. Search state lives on the page, not in the URL, so
//! following a result to Overview or the Phase Tracker and back keeps the query.
use crate::page_settings::PageSection;
use crate::script;
use crate::tabs::{tab_id, TabItem, TabPanels, Tabs};
use crate::ui::{EmptyPage, Icon, Route};
use crate::view_memory;
use acorn_schema::planning::WikiKey;
use acorn_web::session::{FileSet, Planning as Projection};
use acorn_web::util::constants::planning::WIKI_COLORS;
use acorn_web::util::constants::ui::APP_NAME;
use alloc::collections::BTreeSet;
use bookmarks::Bookmarks;
use dioxus::prelude::*;
pub(crate) use network::PlanNetwork;
pub(crate) use overview::Overview;
pub(crate) use phases::Phases;
use search::Filters;
pub(crate) use search::Search;
use strum::{EnumIter, IntoEnumIterator};

pub(crate) mod bookmarks;
pub(crate) mod detail;
pub(crate) mod network;
pub(crate) mod overview;
pub(crate) mod phases;
pub(crate) mod sample;
pub(crate) mod search;

/// Every loaded wiki's projection and the wikis hidden across all Planning tabs; [`Planning`] provides it.
#[derive(Clone, Copy)]
pub(crate) struct WikiScope {
    /// Projection over every loaded wiki.
    all: Memo<Projection>,
    /// Wikis left out of every tab; empty shows them all.
    hidden: Signal<BTreeSet<WikiKey>>,
}
/// Key of the Planning page in saved tab settings.
const PAGE: &str = "planning";
/// The Planning route's query: `ptab=<tab>&pplan=<plan id>&pphase=<phase id>`, writing only the values that are set, so
/// a plain tab link reads `?ptab=overview`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct PlanningQuery {
    /// Phase identifier within [`PlanningQuery::pplan`]; empty for none.
    pub(crate) pphase: String,
    /// Plan identifier; empty for none.
    pub(crate) pplan: String,
    /// Tab name from [`TabType::name`]; empty for the last saved tab.
    pub(crate) ptab: String,
}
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
impl core::fmt::Display for PlanningQuery {
    /// Set values as `name=value` pairs joined by `&`; the router percent-encodes the result.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let pairs = [("ptab", &self.ptab), ("pplan", &self.pplan), ("pphase", &self.pphase)]
            .into_iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, value)| format!("{name}={value}"))
            .collect::<Vec<_>>();
        formatter.write_str(&pairs.join("&"))
    }
}
impl From<&str> for PlanningQuery {
    /// Read an already decoded query; unknown and repeated names keep the first known value.
    fn from(query: &str) -> Self {
        let value = |wanted: &str| {
            query
                .split('&')
                .filter_map(|pair| pair.split_once('='))
                .find(|(name, _)| *name == wanted)
                .map(|(_, value)| value.to_owned())
                .unwrap_or_default()
        };
        Self {
            pphase: value("pphase"),
            pplan: value("pplan"),
            ptab: value("ptab"),
        }
    }
}
impl From<PlanningQuery> for Route {
    fn from(query: PlanningQuery) -> Self {
        Self::Planning { query }
    }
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
impl WikiScope {
    /// Every loaded wiki in palette order, so wiki colours stay put while some are hidden.
    pub(crate) fn palette(&self) -> Vec<WikiKey> {
        self.all.read().portfolio.wikis()
    }
}
/// Shared empty state; the bundled sample loads from Home.
#[component]
fn EmptyPlanning(icon: &'static str) -> Element {
    rsx! {
        EmptyPage { icon, title: "No planning wiki loaded",
            p { "Open a project with a " code { ".wiki" } " folder from " Link { to: Route::Home {}, "Home" } ", or choose Try Sample Data there." }
        }
    }
}
/// Planning projection limited to the wikis the page shows, recomputed when the workspace or the selection changes.
pub(crate) fn use_shown_planning() -> Memo<Projection> {
    let scope = use_context::<WikiScope>();
    use_memo(move || scope.all.read().without_wikis(&scope.hidden.read()))
}
/// Lowercase file extension of `path`'s last segment, or `file` when it has none; labels and colors asset format tiles.
pub(crate) fn file_format(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or_default();
    name.rsplit_once('.')
        .map_or_else(|| "file".to_owned(), |(_, extension)| extension.to_lowercase())
}
/// `one` when `count` is one, otherwise `many`.
pub(crate) fn noun(count: usize, one: &'static str, many: &'static str) -> &'static str {
    if count == 1 {
        one
    } else {
        many
    }
}
/// Planning page; the query's `ptab` selects a tab (else the last saved tab), `pplan` a plan and `pphase` one of its phases.
#[component]
pub(crate) fn Planning(query: PlanningQuery) -> Element {
    let PlanningQuery { ptab, pplan, pphase } = query;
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
    let search_settings = PageSection::PlanningSearch.use_settings();
    let (query, options) = search_settings.use_search();
    let filters = search_settings.use_value("filters", Filters::default());
    let files = use_context::<Memo<FileSet>>();
    let all = use_memo(move || files.read().planning());
    let hidden = use_signal(BTreeSet::<WikiKey>::new);
    use_context_provider(|| WikiScope { all, hidden });
    let mut bookmarks = use_context::<Signal<Bookmarks>>();
    // Re-read on each visit so bookmarks saved in another tab appear.
    use_effect(move || bookmarks.set(Bookmarks::load()));
    rsx! {
        document::Title { "Planning · {APP_NAME}" }
        section { class: "page tool-page planning-page", "data-page": "planning",
            h1 { class: "page-title", Icon { name: "planning" } "Planning" }
            p { class: "lede", "Read-only planning portfolios from loaded .wiki folders. A plan is related to the plans it shares links with and the research it links to." }
            Tabs { label: "Planning views", prefix: "planning", class: "review-modes", items, selected, panels: TabPanels::PerTab("planning-panel".into()),
                onselect: move |name: String| { view_memory::remember(PAGE, &name); nav.replace(Route::from(PlanningQuery { ptab: name, pplan: plan.clone(), pphase: String::new() })); },
            }
            WikiFilter {}
            div { id: "planning-panel-{selected}", class: "planning-panel", role: "tabpanel", "aria-labelledby": tab_id("planning", selected),
                match tab {
                    | TabType::Network => rsx! { PlanNetwork { selected: pplan } },
                    | TabType::Overview => rsx! { Overview { selected: pplan } },
                    | TabType::Phases => rsx! { Phases { plan: pplan, phase: pphase } },
                    | TabType::Search => rsx! { Search { settings: search_settings, query, options, filters } },
                }
            }
        }
    }
}
/// Planning warnings or errors, each with its own copy button and, for more than one, a Copy all button. Each item is
/// the text shown and the text copied; the copied text carries the file path and line so it can be pasted on its own.
#[component]
pub(crate) fn Warnings(label: String, items: Vec<(String, String)>) -> Element {
    let mut copied = use_signal(|| None::<usize>);
    let total = items.len();
    let all = items.iter().map(|(_, text)| text.as_str()).collect::<Vec<_>>().join("\n");
    let (all_icon, all_state) = if copied() == Some(total) {
        ("check", "Copied")
    } else {
        ("copy", "Copy all")
    };
    rsx! {
        div { class: "planning-warnings-block",
            ul { class: "planning-warnings", "aria-label": "{label}",
                for (index, (shown, text)) in items.into_iter().enumerate() {
                    {
                        let (icon, state) = if copied() == Some(index) { ("check", "Copied") } else { ("copy", "Copy") };
                        rsx! {
                            li { key: "{index}",
                                Icon { name: "alert" }
                                span { class: "planning-warning-text", "{shown}" }
                                button { r#type: "button", class: "copy-code editor-icon-action planning-warning-copy", "data-copied": copied() == Some(index), "aria-label": "{state}: {text}", title: "{state}", onclick: move |_| { script::copy_text(&text); copied.set(Some(index)); }, Icon { name: icon } }
                            }
                        }
                    }
                }
            }
            if total > 1 {
                button { r#type: "button", class: "planning-warnings-copy-all", "data-copied": copied() == Some(total), onclick: move |_| { script::copy_text(&all); copied.set(Some(total)); }, Icon { name: all_icon } "{all_state}" }
            }
        }
    }
}
/// Wiki toggles shown above every Planning tab when more than one wiki is loaded. Each toggle hides or shows one wiki's
/// plans in all tabs and doubles as its colour key; the last shown wiki cannot be hidden.
#[component]
fn WikiFilter() -> Element {
    let scope = use_context::<WikiScope>();
    let files = use_context::<Memo<FileSet>>();
    let mut hidden = scope.hidden;
    let wikis = scope.palette();
    let counts = wikis
        .iter()
        .map(|wiki| scope.all.read().portfolio.plans.iter().filter(|plan| plan.wiki_key() == *wiki).count())
        .collect::<Vec<_>>();
    let shown = wikis.iter().filter(|wiki| !hidden.read().contains(*wiki)).count();
    let filtered = shown < wikis.len();
    rsx! {
        if wikis.len() > 1 {
            div { class: "planning-wiki-filter", role: "group", "aria-label": "Wikis shown in every Planning view",
                span { class: "planning-wiki-filter-label", "Wikis" }
                for (index, (wiki, count)) in wikis.iter().zip(counts).enumerate() {
                    {
                        let on = !hidden.read().contains(wiki);
                        let last = on && shown == 1;
                        let label = files.read().wiki_name(wiki);
                        let title = if last { format!("{label} is the only wiki shown") } else if on { format!("Hide {label}") } else { format!("Show {label}") };
                        let key = wiki.clone();
                        rsx! {
                            button { key: "{wiki.label()}", r#type: "button", class: "planning-wiki-chip", "data-wiki": "{index % WIKI_COLORS}", "aria-pressed": on, disabled: last, title,
                                onclick: move |_| hidden.with_mut(|set| { if !set.remove(&key) { set.insert(key.clone()); } }),
                                span { class: "planning-wiki-swatch", "aria-hidden": "true" }
                                span { class: "planning-wiki-chip-name", "{label}" }
                                span { class: "planning-wiki-chip-count", "aria-label": "{count} {noun(count, \"plan\", \"plans\")}", "{count}" }
                            }
                        }
                    }
                }
                if filtered { button { r#type: "button", class: "planning-wiki-all", onclick: move |_| hidden.set(BTreeSet::new()), "Show all" } }
            }
        }
    }
}
