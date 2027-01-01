//! Planning Graph: a deterministic, read-only diagram of plan relationships inside each `.wiki` root.
//!
//! Edges come only from the parsed portfolio, which never links plans across wiki roots or to research files.
//! The diagram reuses the research graph's view script, controls and minimap through [`crate::graph_view`].
use super::detail::OpenPlanDetail;
use super::overview::{provenance, queue, status, status_label};
use super::phases::Details;
use super::{noun, use_shown_planning, TabType};
use crate::graph_view::{self, edge_ends, GraphControls, GraphMinimap};
use crate::page_settings::{PageSection, SettingsSection};
use crate::research_graph::{metric_spectrum, AnalysisView, GraphMetricCard, GraphParametersPanel};
use crate::script;
use crate::tabs::{tab_id, TabItem, TabPanels, Tabs};
use crate::ui::{off_on_choices, Icon, NumberStepper, Route, ScrollTopButton, SegmentedChoice};
use acorn_core::graph_analysis::GraphMetrics;
use acorn_schema::planning::{Edge, Kind, LinkKind, LinkTarget, PhaseIdentifier, Plan, Portfolio, Status};
use acorn_schema::util::constants::workspace::keys::VIEW_PLANNING_GRAPH;
use acorn_web::session::FileSet;
use acorn_web::util::constants::graph::{CANVAS_CENTER, DIAGRAM_EDGE_LIMIT, DIAGRAM_NODE_LIMIT, LABEL_LIMIT, ROW, SEED_RADIUS_MAX, SEED_RADIUS_MIN};
use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use core::iter::once;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

/// Something that waits or is waited on: a plan and one of its phases, or an empty phase for a plan without phases.
type Step<'a> = (&'a str, &'a str);
/// Which part of the portfolio is drawn.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Filters {
    /// Undirected hops around the selected plan; `None` draws every plan.
    pub(crate) hops: Option<usize>,
    /// Relationship kinds drawn and followed for neighborhoods.
    pub(crate) kinds: BTreeSet<LinkKind>,
    /// Keep only plans with this effective status.
    pub(crate) status: Option<Status>,
}
/// One drawn relationship; parallel edges of different kinds share a line.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Line {
    /// Whether this is a dependency on a plan that is blocked or itself waits on one.
    pub(crate) blocked: bool,
    /// Relationship kinds, in [`LinkKind`] order.
    pub(crate) kinds: Vec<LinkKind>,
    /// Index into [`Network::nodes`].
    pub(crate) source: usize,
    /// Index into [`Network::nodes`].
    pub(crate) target: usize,
}
/// The drawn projection of a portfolio.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Network<'a> {
    /// Relationships matching the filters but beyond [`DIAGRAM_EDGE_LIMIT`].
    pub(crate) hidden_edges: usize,
    /// Plans matching the filters but beyond [`DIAGRAM_NODE_LIMIT`].
    pub(crate) hidden_nodes: usize,
    /// Drawn relationships.
    pub(crate) lines: Vec<Line>,
    /// Drawn plans in queue order.
    pub(crate) nodes: Vec<Node<'a>>,
}
/// One drawn plan.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Node<'a> {
    /// Whether the plan is blocked or depends, directly or transitively, on a blocked plan.
    pub(crate) blocked: bool,
    /// Whether the plan holds a [`Step`] on a dependency cycle.
    pub(crate) cycle: bool,
    /// The plan.
    pub(crate) plan: &'a Plan,
    /// Horizontal seed position.
    pub(crate) x: f64,
    /// Vertical seed position.
    pub(crate) y: f64,
}
impl Default for Filters {
    fn default() -> Self {
        Self {
            hops: None,
            kinds: LinkKind::iter().collect(),
            status: None,
        }
    }
}
fn adjacency<T: Copy + Ord>(pairs: &[(T, T)]) -> BTreeMap<T, Vec<T>> {
    pairs.iter().fold(BTreeMap::new(), |mut map, (source, target)| {
        map.entry(*source).or_insert_with(Vec::new).push(*target);
        map
    })
}
/// Centrality and clustering for every loaded plan over all relationships, independent of the diagram's filters.
pub(crate) fn analysis(portfolio: &Portfolio) -> Result<AnalysisView, String> {
    portfolio.analysis().map(|measured| AnalysisView {
        metrics: portfolio.plans.iter().map(|plan| plan.id.to_string()).zip(measured.metrics).collect(),
        parameters: measured.parameters,
    })
}
/// Plans that are blocked, plus every plan whose dependencies reach one.
pub(crate) fn blocked(portfolio: &Portfolio) -> BTreeSet<&str> {
    let stopped: BTreeSet<&str> = portfolio
        .plans
        .iter()
        .filter(|plan| status(plan) == Some(Status::Blocked))
        .map(|plan| plan.id.as_str())
        .collect();
    let dependents = dependencies(portfolio).into_iter().fold(BTreeMap::new(), |mut map, (source, target)| {
        map.entry(target).or_insert_with(Vec::new).push(source);
        map
    });
    let waiting = reach(&dependents, stopped.iter().copied());
    stopped.into_iter().chain(waiting).collect()
}
fn components<T: Copy + Ord>(graph: &BTreeMap<T, Vec<T>>) -> BTreeMap<T, usize> {
    let mut order = BTreeMap::<T, usize>::new();
    let mut low = BTreeMap::<T, usize>::new();
    let mut open = BTreeSet::<T>::new();
    let mut stack = Vec::<T>::new();
    let mut component = BTreeMap::<T, usize>::new();
    let mut found = 0_usize;
    for root in graph.keys().copied() {
        let mut work: Vec<(T, usize)> = if order.contains_key(&root) { Vec::new() } else { vec![(root, 0)] };
        while let Some((node, child)) = work.pop() {
            if child == 0 {
                order.insert(node, order.len());
                low.insert(node, order.len().saturating_sub(1));
                stack.push(node);
                open.insert(node);
            }
            let next = graph.get(&node).and_then(|targets| targets.get(child)).copied();
            match next {
                | Some(target) => {
                    work.push((node, child.saturating_add(1)));
                    let seen = order.get(&target).copied();
                    match seen {
                        | None => work.push((target, 0)),
                        | Some(index) if open.contains(&target) => {
                            let lowest = low.get(&node).copied().unwrap_or(index).min(index);
                            low.insert(node, lowest);
                        }
                        | Some(_) => {}
                    }
                }
                | None => {
                    let own = low.get(&node).copied().unwrap_or(0);
                    if order.get(&node) == Some(&own) {
                        let index = found;
                        found = found.saturating_add(1);
                        let mut popped = stack.pop();
                        while let Some(member) = popped {
                            open.remove(&member);
                            component.insert(member, index);
                            popped = if member == node { None } else { stack.pop() };
                        }
                    }
                    if let Some((parent, _)) = work.last().copied() {
                        let lowest = low.get(&parent).copied().unwrap_or(own).min(own);
                        low.insert(parent, lowest);
                    }
                }
            }
        }
    }
    component
}
/// Plans holding a phase that waits, directly or transitively, on itself, so work can never reach it.
///
/// Two plans may wait on different phases of each other without a cycle. Only plans without phases are compared whole.
pub(crate) fn cycles(portfolio: &Portfolio) -> BTreeSet<&str> {
    let component = components(&adjacency(&waits(portfolio)));
    let sizes = component.values().fold(BTreeMap::<usize, usize>::new(), |mut sizes, index| {
        let size = sizes.entry(*index).or_default();
        *size = size.saturating_add(1);
        sizes
    });
    component
        .iter()
        .filter(|(_, index)| sizes.get(index).is_some_and(|size| *size > 1))
        .map(|((plan, _), _)| *plan)
        .collect()
}
fn dependencies(portfolio: &Portfolio) -> Vec<(&str, &str)> {
    portfolio
        .edges
        .iter()
        .filter(|edge| edge.kind == LinkKind::Dependency)
        .map(|edge| (edge.source.as_str(), edge.target.as_str()))
        .collect()
}
/// Accessible description of a drawn plan and its drawn relationships.
pub(crate) fn describe(network: &Network<'_>, index: usize) -> String {
    let outgoing = network.lines.iter().filter(|line| line.source == index).count();
    let incoming = network.lines.iter().filter(|line| line.target == index).count();
    network.nodes.get(index).map_or_else(String::new, |node| {
        let state = status(node.plan).map_or("No status", status_label);
        let kind = if node.plan.kind == Kind::Epic { "Epic" } else { "Plan" };
        let flags = [(node.blocked, ", on a blocked path"), (node.cycle, ", in a dependency cycle")]
            .into_iter()
            .filter_map(|(on, text)| on.then_some(text))
            .collect::<String>();
        format!("{kind} {}, {state}{flags}; {outgoing} outgoing, {incoming} incoming", node.plan.title())
    })
}
/// Visible relationship name, read from source to target.
pub(crate) fn kind_label(kind: LinkKind) -> &'static str {
    match kind {
        | LinkKind::Dependency => "Depends on",
        | LinkKind::EpicChild => "Coordinates",
        | LinkKind::PhaseReference => "References a phase of",
        | LinkKind::Reference => "References",
    }
}
/// Build the drawn network for the filters and selection; deterministic for the same portfolio.
pub(crate) fn network<'a>(portfolio: &'a Portfolio, filters: &Filters, selected: &str) -> Network<'a> {
    let edges: Vec<&Edge> = portfolio.edges.iter().filter(|edge| filters.kinds.contains(&edge.kind)).collect();
    let links: Vec<(&str, &str)> = edges.iter().map(|edge| (edge.source.as_str(), edge.target.as_str())).collect();
    let focus = portfolio
        .plans
        .iter()
        .find(|plan| plan.id.as_str() == selected)
        .map(|plan| plan.id.as_str());
    let near = filters.hops.zip(focus).map(|(hops, id)| graph_view::neighborhood(&links, id, hops));
    let matching: Vec<&Plan> = queue(portfolio)
        .iter()
        .map(|row| row.plan)
        .filter(|plan| filters.status.is_none_or(|wanted| status(plan) == Some(wanted)))
        .filter(|plan| near.as_ref().is_none_or(|near| near.contains(plan.id.as_str())))
        .collect();
    let drawn: Vec<&Plan> = matching.iter().take(DIAGRAM_NODE_LIMIT).copied().collect();
    let index: BTreeMap<&str, usize> = drawn.iter().enumerate().map(|(position, plan)| (plan.id.as_str(), position)).collect();
    let stopped = blocked(portfolio);
    let cyclic = cycles(portfolio);
    let pairs = edges.iter().fold(BTreeMap::<(usize, usize), Vec<LinkKind>>::new(), |mut pairs, edge| {
        let ends = index.get(edge.source.as_str()).zip(index.get(edge.target.as_str()));
        if let Some((source, target)) = ends {
            pairs.entry((*source, *target)).or_default().push(edge.kind);
        }
        pairs
    });
    let matching_edges = pairs.len();
    let lines = pairs
        .into_iter()
        .take(DIAGRAM_EDGE_LIMIT)
        .map(|((source, target), kinds)| Line {
            blocked: kinds.contains(&LinkKind::Dependency) && drawn.get(target).is_some_and(|plan| stopped.contains(plan.id.as_str())),
            kinds,
            source,
            target,
        })
        .collect();
    let positions = place(drawn.len());
    let nodes = drawn
        .iter()
        .zip(positions)
        .map(|(plan, (x, y))| Node {
            blocked: stopped.contains(plan.id.as_str()),
            cycle: cyclic.contains(plan.id.as_str()),
            plan,
            x,
            y,
        })
        .collect();
    Network {
        hidden_edges: matching_edges.saturating_sub(DIAGRAM_EDGE_LIMIT),
        hidden_nodes: matching.len().saturating_sub(DIAGRAM_NODE_LIMIT),
        lines,
        nodes,
    }
}
/// Seed positions on a ring at the canvas centre in queue order, as the Graph page seeds its force layout.
fn place(count: usize) -> Vec<(f64, f64)> {
    let total = count.max(1) as f64;
    let radius = (total * ROW / core::f64::consts::TAU).clamp(SEED_RADIUS_MIN, SEED_RADIUS_MAX);
    (0..count)
        .map(|position| {
            let angle = core::f64::consts::TAU * position as f64 / total;
            (CANVAS_CENTER + radius * angle.cos(), CANVAS_CENTER + radius * angle.sin())
        })
        .collect()
}
fn plan_icon(kind: Kind) -> &'static str {
    match kind {
        | Kind::Epic => "portfolio",
        | Kind::Plan => "planning",
    }
}
/// Graph analysis for one plan: each score placed between the smallest and largest across every loaded plan.
#[component]
fn PlanAnalysis(analysis: Result<AnalysisView, String>, plan: String) -> Element {
    let view = analysis.as_ref().ok();
    let scores = view.and_then(|view| view.metrics.get(&plan).copied());
    let spectrum = |metric: fn(&GraphMetrics) -> f64| {
        view.zip(scores)
            .map(|(view, scores)| metric_spectrum(&view.metrics, metric(&scores), metric))
    };
    let cards = scores
        .zip(spectrum(|metrics| metrics.clustering))
        .zip(spectrum(|metrics| metrics.degree))
        .zip(spectrum(|metrics| metrics.closeness))
        .zip(spectrum(|metrics| metrics.betweenness));
    let failure = analysis
        .as_ref()
        .err()
        .cloned()
        .unwrap_or_else(|| "This plan is not in the measured portfolio.".to_owned());
    rsx! {
        details { class: "graph-detail-section graph-algorithms", "aria-label": "Graph algorithm results", open: true,
            summary { "Graph analysis" }
            if let Some(((((scores, clustering), degree), closeness), betweenness)) = cards {
                p { class: "graph-analysis-note", "Each bar places this plan between the smallest and largest score across all loaded plans. Scores use every relationship kind as an undirected connection, whatever the diagram filters show." }
                dl { class: "graph-algorithm-grid",
                    GraphMetricCard { label: "Local clustering", metric: "clustering", score: scores.clustering, spectrum: clustering }
                    GraphMetricCard { label: "Degree centrality", metric: "degree", score: scores.degree, spectrum: degree }
                    GraphMetricCard { label: "Closeness centrality", metric: "closeness", score: scores.closeness, spectrum: closeness }
                    GraphMetricCard { label: "Betweenness centrality", metric: "betweenness", score: scores.betweenness, spectrum: betweenness }
                }
            } else {
                p { class: "graph-analysis-note", role: "status", "{failure}" }
            }
        }
    }
}
/// Planning Graph tab; `selected` is the deep-linked plan identifier.
#[component]
pub(crate) fn PlanNetwork(selected: String) -> Element {
    let files = use_context::<Memo<FileSet>>();
    let nav = use_navigator();
    let planning = use_shown_planning();
    let measured = use_memo(move || analysis(&planning().portfolio));
    let settings = PageSection::PlanningGraph.use_settings();
    let mut kind_filter = settings.use_value("relationship", None::<LinkKind>);
    let mut focused = settings.use_value("neighborhood", false);
    let mut focus_radius = settings.use_value("focusRadius", 1_usize);
    let mut status_filter = settings.use_value("status", None::<Status>);
    let mut tab = use_signal(|| "selected".to_owned());
    let mut panel_expanded = use_signal(|| true);
    let projection = planning();
    let portfolio = &projection.portfolio;
    let edge_total = portfolio.edges.iter().count();
    let radius_limit = portfolio.plans.len().max(1);
    let radius = focus_radius().min(radius_limit);
    let filters = Filters {
        hops: focused().then_some(radius),
        kinds: kind_filter().map_or_else(|| Filters::default().kinds, |kind| BTreeSet::from([kind])),
        status: status_filter(),
    };
    let drawn = network(portfolio, &filters, &selected);
    let chosen = portfolio.plans.iter().find(|plan| plan.id.as_str() == selected);
    let selected_index = drawn.nodes.iter().position(|node| node.plan.id.as_str() == selected);
    let ids: Vec<String> = drawn.nodes.iter().map(|node| node.plan.id.to_string()).collect();
    let signature = graph_view::signature(once("force").chain(ids.iter().map(String::as_str)));
    let relationships: Vec<(bool, LinkKind, String, String)> = chosen.map_or_else(Vec::new, |plan| {
        portfolio
            .edges
            .iter()
            .filter(|edge| filters.kinds.contains(&edge.kind) && (edge.source == plan.id || edge.target == plan.id))
            .filter_map(|edge| {
                let outgoing = edge.source == plan.id;
                let other = if outgoing { &edge.target } else { &edge.source };
                portfolio
                    .plans
                    .iter()
                    .find(|candidate| &candidate.id == other)
                    .map(|other| (outgoing, edge.kind, other.id.to_string(), other.title().to_string()))
            })
            .collect()
    });
    let traced: Vec<(String, String, String, bool)> = drawn
        .lines
        .iter()
        .filter_map(|line| {
            drawn.nodes.get(line.source).zip(drawn.nodes.get(line.target)).map(|(from, to)| {
                let words = line.kinds.iter().map(|kind| kind_label(*kind)).collect::<Vec<_>>().join(", ");
                (words, from.plan.title().to_string(), to.plan.title().to_string(), line.blocked)
            })
        })
        .collect();
    let unresolved = chosen.map_or(0, |plan| {
        plan.links
            .iter()
            .filter(|link| matches!(link.target, LinkTarget::Unresolved | LinkTarget::Unsafe))
            .count()
    });
    let external = chosen.map_or(0, |plan| {
        plan.links
            .iter()
            .filter(|link| matches!(link.target, LinkTarget::External { .. }))
            .count()
    });
    let mut select = move |id: String| {
        tab.set("selected".to_owned());
        panel_expanded.set(true);
        nav.push(Route::from(super::PlanningQuery {
            ptab: TabType::Network.name().into(),
            pplan: id,
            pphase: String::new(),
        }));
    };
    let list_ids = ids.clone();
    let on_list_key = move |event: KeyboardEvent| {
        let current = selected_index;
        let last = list_ids.len().saturating_sub(1);
        let target = match event.key() {
            | Key::ArrowDown => Some(current.map_or(0, |index| index.saturating_add(1).min(last))),
            | Key::ArrowUp => Some(current.map_or(0, |index| index.saturating_sub(1))),
            | Key::Home => Some(0),
            | Key::End => Some(last),
            | _ => None,
        };
        let chosen = target.and_then(|index| list_ids.get(index).map(|id| (index, id.clone())));
        if let Some((index, id)) = chosen {
            event.prevent_default();
            script::focus_element(&format!("planning-network-item-{index}"));
            nav.replace(Route::from(super::PlanningQuery {
                ptab: TabType::Network.name().into(),
                pplan: id,
                pphase: String::new(),
            }));
        }
    };
    rsx! {
        if portfolio.plans.is_empty() {
            super::EmptyPlanning { icon: "graph" }
        } else {
            div { class: if panel_expanded() { "graph-layout planning-network" } else { "graph-layout planning-network panel-collapsed" },
                div { class: "graph-canvas-column",
                    SettingsSection { settings, class: "tool-settings graph-settings planning-network-settings",
                        div { class: "options",
                            label { class: "field", span { "Status" }
                                select { "aria-label": "Status", value: status_filter().map(|value| value.to_string()).unwrap_or_default(), onchange: move |event| status_filter.set(Status::iter().find(|value| value.to_string() == event.value())),
                                    option { value: "", "All statuses" }
                                    for value in Status::iter() { option { value: "{value}", selected: status_filter() == Some(value), "{status_label(value)}" } }
                                }
                            }
                            label { class: "field", span { "Relationship type" }
                                select { "aria-label": "Relationship type", value: kind_filter().map(|kind| kind.to_string()).unwrap_or_default(), onchange: move |event| kind_filter.set(LinkKind::iter().find(|kind| kind.to_string() == event.value())),
                                    option { value: "", "All relationships" }
                                    for kind in LinkKind::iter() { option { value: "{kind}", selected: kind_filter() == Some(kind), "{kind_label(kind)}" } }
                                }
                            }
                            div { class: "graph-display-controls",
                                div { class: "field graph-focus-control", span { "Neighborhood" }
                                    SegmentedChoice { label: "Neighborhood", class: "vocabulary-choices graph-neighborhood-choices", value: String::from(if focused() { "on" } else { "off" }), choices: off_on_choices(), onchange: move |value: String| focused.set(value == "on") }
                                }
                                label { class: "field graph-radius-control", span { "Focus radius" } NumberStepper { label: "Focus radius", value: radius.to_string(), fallback: 1.0, min: Some(1.0), max: Some(radius_limit as f64), onchange: move |value: String| focus_radius.set(value.parse::<usize>().unwrap_or(1).clamp(1, radius_limit)) } }
                            }
                        }
                    }
                    p { class: "graph-count", role: "status",
                        "Showing {drawn.nodes.len()} {noun(drawn.nodes.len(), \"plan\", \"plans\")} and {drawn.lines.len()} {noun(drawn.lines.len(), \"relationship\", \"relationships\")} from {portfolio.plans.len()} {noun(portfolio.plans.len(), \"plan\", \"plans\")} and {edge_total} {noun(edge_total, \"relationship\", \"relationships\")}."
                        if drawn.hidden_nodes > 0 || drawn.hidden_edges > 0 { " {drawn.hidden_nodes} plans and {drawn.hidden_edges} relationships exceed the diagram limit; narrow the filters to see them." }
                        if chosen.is_none() && focused() { " Select a plan to limit the neighborhood." }
                        if !selected.is_empty() && chosen.is_none() { " The linked plan is not in the loaded workspace." }
                    }
                    if drawn.nodes.is_empty() { p { class: "graph-message card", "No plans match these settings." } }
                    else {
                        div { class: "graph-visual card",
                            svg { class: "graph-svg planning-network-svg", view_box: "0 0 800 800", role: "img",
                                "data-graph-storage": VIEW_PLANNING_GRAPH,
                                "data-graph-layout": "force",
                                "data-graph-spread": "1.2",
                                "data-graph-signature": "{signature}",
                                "data-focused": focused() && chosen.is_some(),
                                "data-focus-radius": "{radius}",
                                "aria-label": "Planning graph diagram. Drag plans or empty space to rearrange and pan, and scroll or use the view controls to zoom. Use the plan list for keyboard navigation.",
                                onclick: move |_| { nav.replace(Route::from(super::PlanningQuery { ptab: TabType::Network.name().into(), pplan: String::new(), pphase: String::new() })); },
                                defs {
                                    marker { id: "graph-arrow", view_box: "0 0 10 10", ref_x: "9", ref_y: "5", marker_width: "5", marker_height: "5", orient: "auto", path { d: "M 0 0 L 10 5 L 0 10 z" } }
                                    marker { id: "graph-arrow-hover", view_box: "0 0 10 10", ref_x: "9", ref_y: "5", marker_width: "5", marker_height: "5", orient: "auto", path { d: "M 0 0 L 10 5 L 0 10 z" } }
                                }
                                for line in drawn.lines.iter() {
                                    if let (Some(from), Some(to)) = (drawn.nodes.get(line.source), drawn.nodes.get(line.target)) {
                                        {
                                            let (x1, y1, x2, y2) = edge_ends((from.x, from.y), (to.x, to.y));
                                            let primary = line.kinds.first().copied().unwrap_or(LinkKind::Reference);
                                            let names = line.kinds.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ");
                                            let words = line.kinds.iter().map(|kind| kind_label(*kind)).collect::<Vec<_>>().join(", ");
                                            let source = from.plan.id.to_string();
                                            let target = to.plan.id.to_string();
                                            let edge = format!("{source}>{target}");
                                            let description = format!("{} — {words} — {}", from.plan.title(), to.plan.title());
                                            rsx! { line { key: "{edge}", class: "graph-edge planning-edge", "data-edge-id": "{edge}", "data-kind": "{primary}", "data-kinds": "{names}", "data-blocked": line.blocked, "data-source": "{source}", "data-target": "{target}", x1: "{x1}", y1: "{y1}", x2: "{x2}", y2: "{y2}",
                                                title { "{description}" }
                                            } }
                                        }
                                    }
                                }
                                for (position, node) in drawn.nodes.iter().enumerate() {
                                    {
                                        let id = node.plan.id.to_string();
                                        let state = status(node.plan).map(|value| value.to_string()).unwrap_or_default();
                                        let label = short_label(node.plan.title());
                                        let code = node.plan.code();
                                        let description = describe(&drawn, position);
                                        rsx! {
                                            g { key: "{id}", class: if Some(position) == selected_index { "graph-node planning-node selected" } else { "graph-node planning-node" },
                                                "data-node-id": "{id}", "data-kind": "{node.plan.kind}", "data-status": "{state}", "data-blocked": node.blocked, "data-cycle": node.cycle,
                                                "data-origin-x": "{node.x}", "data-origin-y": "{node.y}",
                                                onclick: move |event| { event.stop_propagation(); select(id.clone()); },
                                                title { "{description}" }
                                                if node.plan.kind == Kind::Epic { rect { x: "{node.x - 14.0}", y: "{node.y - 14.0}", width: "28", height: "28", rx: "4" } }
                                                else { circle { cx: "{node.x}", cy: "{node.y}", r: "14" } }
                                                if let Some(code) = code.as_ref().filter(|code| code.chars().count() > 3) { text { class: "graph-node-code", x: "{node.x}", y: "{node.y}", "aria-hidden": "true", text_length: "24", length_adjust: "spacingAndGlyphs", "{code}" } }
                                                else if let Some(code) = code { text { class: "graph-node-code", x: "{node.x}", y: "{node.y}", "aria-hidden": "true", "{code}" } }
                                                text { class: "graph-node-label", x: "{node.x}", y: "{node.y + 30.0}", "{label}" }
                                            }
                                        }
                                    }
                                }
                            }
                            GraphControls { reset_label: "Reset plan layout and view" }
                            {
                                let view = measured();
                                let parameters = view.as_ref().ok().map(|view| view.parameters);
                                let sampled = view.as_ref().is_ok_and(|view| view.parameters.sources < view.metrics.len());
                                let note = view.err().unwrap_or_default();
                                rsx! { GraphParametersPanel { parameters, sampled, note } }
                            }
                            PlanningLegend { class: "graph-fullscreen-legend" }
                            GraphMinimap {}
                        }
                    }
                }
                PlanningLegend { class: "graph-legend" }
                section { class: "card graph-side-panel planning-network-side", "aria-label": "Planning graph details",
                    div { class: "graph-panel-header",
                        Tabs { label: "Planning graph details", prefix: "planning-network", class: "graph-tabs", panels: TabPanels::Shared("planning-network-tab-panel".into()), selected: tab(),
                            items: [("selected", "Selected"), ("plans", "Plans"), ("relationships", "Relationships")].into_iter().map(|(name, label)| TabItem::new(name, label, None)).collect::<Vec<_>>(),
                            onselect: move |name: String| tab.set(name) }
                        button { class: "collapse graph-panel-toggle", r#type: "button", "aria-label": "Toggle planning graph details", "aria-controls": "planning-network-tab-panel", "aria-expanded": panel_expanded(), onclick: move |_| panel_expanded.toggle(), Icon { name: match panel_expanded() { true => "panel-open", false => "panel" } } }
                    }
                    div { id: "planning-network-tab-panel", class: "graph-panel-body", role: "tabpanel", "aria-labelledby": tab_id("planning-network", &tab()),
                        if tab() == "plans" {
                            section { class: "graph-list planning-network-list", "aria-label": "Plans in the network",
                                div { class: "graph-panel-intro", p { class: "graph-eyebrow", "BROWSE" } h2 { "Plans" span { class: "graph-count-badge", "{drawn.nodes.len()}" } } p { "Select a plan to inspect its relationships" } }
                                ul { "aria-label": "Plans; arrow keys, Home and End move the selection", onkeydown: on_list_key,
                                    for (position, node) in drawn.nodes.iter().enumerate() {
                                        {
                                            let id = node.plan.id.to_string();
                                            let active = Some(position) == selected_index;
                                            let focusable = active || (selected_index.is_none() && position == 0);
                                            let title = node.plan.title().to_string();
                                            let kind = node.plan.kind.to_string();
                                            let description = describe(&drawn, position);
                                            rsx! {
                                                li { key: "{id}", class: if active { "graph-item selected" } else { "graph-item" }, "data-graph-node-id": "{id}",
                                                    span { class: "graph-type-icon", "data-kind": "{node.plan.kind}", "aria-hidden": "true", Icon { name: plan_icon(node.plan.kind) } }
                                                    span { class: "graph-item-copy",
                                                        span { class: "graph-kind", "{kind}" }
                                                        strong { "{title}" }
                                                        small { "{description}" }
                                                    }
                                                    button { id: "planning-network-item-{position}", class: "graph-item-select", r#type: "button", "aria-label": "Select {title}", title: "Select plan", "aria-pressed": active, tabindex: if focusable { "0" } else { "-1" },
                                                        onclick: move |_| select(id.clone()), Icon { name: "eye" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else if tab() == "relationships" {
                            section { class: "graph-relationships", "aria-label": "Plan relationships",
                                div { class: "graph-panel-intro", p { class: "graph-eyebrow", "TRACE" } h2 { "Relationships" span { class: "graph-count-badge", "{traced.len()}" } } p { "Directed links between the drawn plans" } }
                                if traced.is_empty() { p { class: "graph-empty", "No relationships match these settings." } }
                                ul { class: "graph-edge-list",
                                    for (position, (words, from, to, blocked)) in traced.into_iter().enumerate() {
                                        li { key: "{position}", tabindex: "0", "data-blocked": blocked,
                                            div { class: "graph-edge-topline", span { class: "graph-kind", "{words}" } if blocked { span { class: "graph-relation-type", "blocked path" } } }
                                            p { class: "graph-edge-entities", "{from}" span { class: "graph-edge-arrow", "aria-hidden": "true", "→" } "{to}" }
                                        }
                                    }
                                }
                            }
                        } else {
                            section { key: "{selected}", class: "graph-inspector planning-network-selected", "aria-label": "Selected plan",
                                div { class: "graph-panel-intro", p { class: "graph-eyebrow", "INSPECT" } h2 { "Selected plan" } p { "Source details, graph analysis and direct relationships" } }
                                if let Some(plan) = chosen {
                                    div { class: "graph-selected-card",
                                        span { class: "graph-type-icon", "data-kind": "{plan.kind}", "aria-hidden": "true", Icon { name: plan_icon(plan.kind) } }
                                        div { span { class: "graph-kind", "{plan.kind}" } h3 { {plan.title()} } }
                                    }
                                    dl { class: "graph-provenance",
                                        div { dt { "Status" } dd { {status(plan).map_or("No status", status_label)} } }
                                        div { dt { "Source" } dd { "{provenance(&files.read(), plan)}" } }
                                        div { dt { "Plan file" } dd { "{plan.root}/{plan.path}" } }
                                    }
                                    if unresolved > 0 { p { class: "planning-plan-warnings", Icon { name: "alert" } "{unresolved} {noun(unresolved, \"link has\", \"links have\")} no loaded target" } }
                                    if external > 0 { p { class: "graph-note", "{external} external {noun(external, \"link is\", \"links are\")} not part of the network." } }
                                    OpenPlanDetail { id: plan.id.to_string(), class: "graph-source-link", title: "Open plan details", "Open plan details" }
                                    PlanAnalysis { analysis: measured(), plan: plan.id.to_string() }
                                    details { class: "graph-detail-section graph-direct-relationships", open: true,
                                        summary { "Direct relationships" span { class: "graph-count-badge", "{relationships.len()}" } }
                                        if relationships.is_empty() { p { class: "graph-empty", "No relationships of the selected kinds." } }
                                        ul { class: "graph-edge-list",
                                            for (outgoing, kind, other, title) in relationships {
                                                li { key: "{outgoing}-{kind}-{other}",
                                                    button { r#type: "button", class: "graph-edge-select", title: "Select {title}", "aria-label": if outgoing { "Select {title} ({kind_label(kind)})" } else { "Select {title} ({kind_label(kind)}, incoming)" }, onclick: move |_| select(other.clone()),
                                                        span { class: "graph-edge-topline", span { class: "graph-kind", if outgoing { "{kind_label(kind)}" } else { "{kind_label(kind)} (incoming)" } } }
                                                        span { class: "graph-edge-entities",
                                                            if outgoing { {plan.title()} } else { "{title}" }
                                                            span { class: "graph-edge-arrow", "aria-hidden": "true", "→" }
                                                            if outgoing { "{title}" } else { {plan.title()} }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else { p { class: "graph-empty", "Select a plan in the diagram or the Plans list to inspect its source and direct relationships." } }
                            }
                        }
                        ScrollTopButton {}
                    }
                }
            }
        }
    }
}
/// Key to the plan, relationship and warning marks: below the diagram, and over it in fullscreen.
#[component]
fn PlanningLegend(class: &'static str) -> Element {
    rsx! {
        div { class: "{class} planning-network-legend", role: "group", "aria-label": "Planning graph legend",
            strong { "Legend" }
            for state in Status::iter() { span { key: "{state}", class: "graph-legend-item", span { class: "planning-node-swatch", "data-status": "{state}", "aria-hidden": "true" } "{status_label(state)}" } }
            for kind in LinkKind::iter() { span { key: "{kind}", class: "graph-legend-item", "data-kind": "{kind}", span { class: "planning-edge-swatch", "aria-hidden": "true" } "{kind_label(kind)}" } }
            span { class: "graph-legend-item", "data-blocked": "true", span { class: "planning-edge-swatch", "aria-hidden": "true" } "Blocked path" }
            span { class: "graph-legend-item", span { class: "planning-node-swatch", "data-kind": "epic", "aria-hidden": "true" } "Epic" }
            span { class: "graph-legend-item", span { class: "planning-node-swatch", "data-cycle": "true", "aria-hidden": "true" } "Dependency cycle" }
        }
    }
}
fn reach<'a>(graph: &BTreeMap<&'a str, Vec<&'a str>>, starts: impl IntoIterator<Item = &'a str>) -> BTreeSet<&'a str> {
    let mut seen = BTreeSet::new();
    let mut pending: VecDeque<&str> = starts
        .into_iter()
        .flat_map(|start| graph.get(start).into_iter().flatten().copied())
        .collect();
    while let Some(next) = pending.pop_front() {
        if seen.insert(next) {
            pending.extend(graph.get(next).into_iter().flatten().copied());
        }
    }
    seen
}
/// Fit a title within [`LABEL_LIMIT`] characters, ending a cut title with an ellipsis.
pub(crate) fn short_label(title: &str) -> String {
    let long = title.chars().count() > LABEL_LIMIT;
    if long {
        title.chars().take(LABEL_LIMIT - 1).chain(once('…')).collect()
    } else {
        title.to_string()
    }
}
/// Each step paired with one it waits on: phases named under a phase's prerequisites, and dependency links between plans without
/// phases. As in the wiki validator, a phase naming itself does not count; an identifier with several owners is ambiguous and left out.
fn waits(portfolio: &Portfolio) -> Vec<(Step<'_>, Step<'_>)> {
    let owners = portfolio.plans.iter().fold(BTreeMap::new(), |owners, plan| {
        plan.phases.iter().fold(owners, |mut owners, phase| {
            let owned = (plan.bucket.as_ref(), plan.root.as_str(), phase.id.as_str());
            let step: Step<'_> = (plan.id.as_str(), phase.id.as_str());
            owners.entry(owned).or_insert_with(BTreeSet::new).insert(step);
            owners
        })
    });
    let bare: BTreeSet<&str> = portfolio
        .plans
        .iter()
        .filter(|plan| plan.phases.is_empty())
        .map(|plan| plan.id.as_str())
        .collect();
    let linked = dependencies(portfolio)
        .into_iter()
        .filter(|(source, target)| bare.contains(source) && bare.contains(target))
        .map(|(source, target)| ((source, ""), (target, "")));
    let steps = portfolio.plans.iter().flat_map(|plan| plan.phases.iter().map(move |phase| (plan, phase)));
    let required = steps.filter(|(_, phase)| !phase.refs.is_empty()).flat_map(|(plan, phase)| {
        let source: Step<'_> = (plan.id.as_str(), phase.id.as_str());
        PhaseIdentifier::scan(&Details::new(&phase.body).prerequisites.unwrap_or_default())
            .iter()
            .filter_map(|id| owners.get(&(plan.bucket.as_ref(), plan.root.as_str(), id.as_str())))
            .filter(|steps| steps.len() == 1)
            .flatten()
            .filter(|target| **target != source)
            .map(|target| (source, *target))
            .collect::<Vec<_>>()
    });
    linked.chain(required).collect()
}
