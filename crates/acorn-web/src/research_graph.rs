//! Accessible browser view over the portable RAD graph projection.
use crate::graph_view::{self, edge_ends, GraphControls, GraphMinimap};
use crate::page_settings::{PageSection, SettingsSection};
use crate::script;
use crate::tabs::{TabItem, TabPanels, Tabs};
use crate::ui::{self, Icon, NumberStepper, Route, SegmentedChoice};
use acorn_core::graph_analysis::{GraphAnalysis, GraphAnalysisRequest, GraphMetrics, GraphParameters};
use acorn_schema::{
    pid::{Arxiv, Handle, Identifier, PersistentIdentifier, PersistentIdentifierParse, DOI, ISNI, PID, RRID, SWHID},
    standard::rads::{
        graph::{GraphEdge, GraphEdgeKind, GraphNode, GraphNodeKind, GraphRecord, ResearchGraph},
        ResearchActivity,
    },
};
use acorn_web::search::ui::SearchField;
use acorn_web::util::constants::graph::{ANALYSIS_SETTLE_MS, DIAGRAM_EDGE_LIMIT, DIAGRAM_NODE_LIMIT, EDGE_KINDS, NODE_KINDS};
use acorn_web::{
    search::SearchPattern,
    session::{self, FileSet, Workspace},
};
use alloc::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    rc::Rc,
};
use dioxus::prelude::*;

/// Entity that Oakley asked the Graph page to select.
static REQUESTED: GlobalSignal<Option<String>> = Signal::global(|| None);
/// Entity that the Graph page shows as selected.
static SELECTED: GlobalSignal<Option<String>> = Signal::global(|| None);
/// Per-entity scores keyed by node id, with the whole-graph parameters they came from.
#[derive(Clone, Default, PartialEq)]
pub(crate) struct AnalysisView {
    pub(crate) metrics: BTreeMap<String, GraphMetrics>,
    pub(crate) parameters: GraphParameters,
}
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct MetricSpectrum {
    pub(crate) min: f64,
    pub(crate) max: f64,
    pub(crate) position: f64,
}
impl MetricSpectrum {
    /// Which end of the track the score sits at: `min`, `max`, or `inside` between them, including when every score is equal.
    pub(crate) fn edge(&self) -> &'static str {
        let spread = self.max > self.min;
        match (spread, self.position) {
            | (true, position) if position <= 0.0 => "min",
            | (true, position) if position >= 100.0 => "max",
            | _ => "inside",
        }
    }
}
/// Undirected analysis input: relationship endpoints as indices into the graph's node order.
pub(crate) fn analysis_request(graph: &ResearchGraph) -> GraphAnalysisRequest {
    let indices: BTreeMap<&str, usize> = graph.nodes.iter().enumerate().map(|(index, node)| (node.id.as_str(), index)).collect();
    let edges = graph
        .edges
        .iter()
        .filter_map(|edge| indices.get(edge.source.as_str()).copied().zip(indices.get(edge.target.as_str()).copied()))
        .collect();
    GraphAnalysisRequest {
        edges,
        nodes: graph.nodes.len(),
    }
}
/// Key analysis scores by node id, provided they were measured for this graph's node order.
pub(crate) fn analysis_view(graph: &ResearchGraph, analysis: GraphAnalysis) -> Result<AnalysisView, String> {
    if analysis.metrics.len() == graph.nodes.len() {
        Ok(AnalysisView {
            metrics: graph.nodes.iter().map(|node| node.id.clone()).zip(analysis.metrics).collect(),
            parameters: analysis.parameters,
        })
    } else {
        Err("The graph analysis does not match the loaded graph.".into())
    }
}
/// Measure the graph on the operation worker, falling back to this thread when no worker is available.
pub(crate) async fn analyze_off_thread(request: GraphAnalysisRequest) -> Result<GraphAnalysis, String> {
    let message = serde_json::to_string(&request).unwrap_or_default();
    let reply = if request.within_budget() { ui::dispatch(message).await } else { None };
    match reply {
        | Some(result) => {
            result.and_then(|value| serde_json::from_value(value).map_err(|_| "The graph analysis returned an unreadable result.".to_owned()))
        }
        | None => {
            // Let the pending state paint before a synchronous analysis holds the main thread.
            let _ = script::yield_main_thread().await;
            request.analyze()
        }
    }
}
/// Select a bounded connected overview while keeping the full filtered lists intact.
pub(crate) fn diagram<'a>(nodes: &[&'a GraphNode], edges: &[&'a GraphEdge], selected: Option<&str>) -> (Vec<&'a GraphNode>, Vec<&'a GraphEdge>) {
    if nodes.len() <= DIAGRAM_NODE_LIMIT && edges.len() <= DIAGRAM_EDGE_LIMIT {
        (nodes.to_vec(), edges.to_vec())
    } else {
        let available: BTreeMap<_, _> = nodes.iter().map(|node| (node.id.as_str(), *node)).collect();
        let mut neighbors: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for edge in edges {
            if available.contains_key(edge.source.as_str()) && available.contains_key(edge.target.as_str()) {
                neighbors.entry(&edge.source).or_default().push(&edge.target);
                neighbors.entry(&edge.target).or_default().push(&edge.source);
            }
        }
        let seeds = selected
            .and_then(|id| available.get(id).copied())
            .into_iter()
            .chain(nodes.iter().copied().filter(|node| node.kind == GraphNodeKind::Activity))
            .chain(nodes.iter().copied());
        let mut included = BTreeSet::new();
        for seed in seeds {
            if included.len() < DIAGRAM_NODE_LIMIT && included.insert(seed.id.as_str()) {
                let mut pending = VecDeque::from([seed.id.as_str()]);
                while let Some(id) = pending.pop_front() {
                    for neighbor in neighbors.get(id).into_iter().flatten() {
                        if included.len() < DIAGRAM_NODE_LIMIT && included.insert(*neighbor) {
                            pending.push_back(neighbor);
                        }
                    }
                }
            }
        }
        let shown_nodes = nodes.iter().copied().filter(|node| included.contains(node.id.as_str())).collect();
        let shown_edges = edges
            .iter()
            .copied()
            .filter(|edge| included.contains(edge.source.as_str()) && included.contains(edge.target.as_str()))
            .take(DIAGRAM_EDGE_LIMIT)
            .collect();
        (shown_nodes, shown_edges)
    }
}
pub(crate) fn entity_href(node: &GraphNode, graph: &ResearchGraph) -> Option<String> {
    if matches!(node.kind, GraphNodeKind::Identifier | GraphNodeKind::Reference) {
        pid_href(&node.label)
    } else {
        graph
            .edges
            .iter()
            .filter(|edge| edge.kind == GraphEdgeKind::HasIdentifier && edge.source == node.id)
            .filter_map(|edge| {
                graph
                    .nodes
                    .iter()
                    .find(|target| target.id == edge.target)
                    .and_then(|target| pid_href(&target.label))
            })
            .next()
    }
}
fn entity_title(graph: Option<&ResearchGraph>, id: &str) -> Element {
    let node = graph.and_then(|graph| graph.nodes.iter().find(|node| node.id == id));
    let label = node.map_or(id, |node| node.label.as_str());
    let href = graph.zip(node).and_then(|(graph, node)| entity_href(node, graph));
    if let Some(href) = href {
        rsx! { a { class: "graph-entity-link", href, target: "_blank", rel: "noopener noreferrer", title: "Open PID website for {label}", onclick: move |event| event.stop_propagation(), "{label}" Icon { name: "external" } } }
    } else {
        rsx! { "{label}" }
    }
}
fn focus_radius_limit(graph: Option<&ResearchGraph>, parameters: Option<GraphParameters>) -> usize {
    parameters.map_or_else(
        || graph.map_or(1, |graph| graph.nodes.len().saturating_sub(1).max(1)),
        |parameters| parameters.diameter.max(1),
    )
}
/// One score with a bar placing it between the smallest and largest score of its kind, labeled at each end by value only.
#[component]
pub(crate) fn GraphMetricCard(label: &'static str, metric: &'static str, score: f64, spectrum: MetricSpectrum) -> Element {
    let value = format!("{score:.2}");
    let minimum = format!("{:.2}", spectrum.min);
    let maximum = format!("{:.2}", spectrum.max);
    let position = format!("--graph-spectrum-position: {:.2}%;", spectrum.position);
    let description = format!("{label}: {value}. Smallest {minimum}; largest {maximum}.");
    rsx! {
        div { "data-metric": metric,
            dt { "{label}" }
            dd {
                span { class: "graph-score", "{value}" }
                div { class: "graph-spectrum-track", role: "img", "aria-label": "{description}", style: "{position}",
                    span { class: "graph-spectrum-marker", "data-edge": spectrum.edge(), "aria-hidden": "true" }
                }
                div { class: "graph-spectrum-scale", "aria-hidden": "true",
                    span { "{minimum}" }
                    span { "{maximum}" }
                }
            }
        }
    }
}
/// Whole-graph measures overlaid on a diagram canvas, or `note` while they are unavailable.
#[component]
pub(crate) fn GraphParametersPanel(parameters: Option<GraphParameters>, sampled: bool, note: String) -> Element {
    rsx! {
        if let Some(parameters) = parameters {
            div { class: "graph-parameters", "aria-label": "Graph parameters",
                strong { "Graph parameters" }
                dl {
                    div { dt { "Longest path" } dd { if sampled { "at least {parameters.diameter} hops" } else { "{parameters.diameter} hops" } } }
                    div { dt { "Average shortest path" } dd { "{parameters.average_shortest_path:.2}" } }
                    div { dt { "Graph clustering" } dd { "{parameters.average_clustering:.2}" } }
                    div { dt { "Components" } dd { "{parameters.components}" } }
                    div { dt { "Density" } dd { "{parameters.density:.2}" } }
                }
                if sampled { p { class: "graph-analysis-note", "Sampled estimates" } }
            }
        } else {
            p { class: "graph-parameters graph-analysis-note", role: "status", "{note}" }
        }
    }
}
pub(crate) fn keywords(workspace: &Workspace) -> BTreeMap<String, Vec<String>> {
    workspace
        .activities()
        .into_iter()
        .map(|(file, value)| {
            let values = value.pointer("/meta/keywords").map(session::many).unwrap_or_default();
            let topics = values.into_iter().filter_map(session::topic).map(ToString::to_string).collect();
            (file.path.clone(), topics)
        })
        .collect()
}
pub(crate) fn metric_spectrum(analyses: &BTreeMap<String, GraphMetrics>, score: f64, metric: fn(&GraphMetrics) -> f64) -> MetricSpectrum {
    let (min, max) = analyses
        .values()
        .map(metric)
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(min, max), value| (min.min(value), max.max(value)));
    let (min, max) = if min.is_finite() && max.is_finite() { (min, max) } else { (0.0, 0.0) };
    let position = if max > min {
        ((score - min) / (max - min) * 100.0).clamp(0.0, 100.0)
    } else {
        50.0
    };
    MetricSpectrum { min, max, position }
}
fn node_icon_name(kind: GraphNodeKind) -> &'static str {
    match kind {
        | GraphNodeKind::Activity => "file",
        | GraphNodeKind::Contributor => "graph-contributor",
        | GraphNodeKind::Identifier => "",
        | GraphNodeKind::Organization => "graph-organization",
        | GraphNodeKind::Project => "folder-open",
        | GraphNodeKind::Reference => "link",
    }
}
pub(crate) fn pid_href(value: &str) -> Option<String> {
    let identifier = Identifier::new(value).normalized();
    identifier.and_then(|identifier| {
        let href = match identifier.kind {
            | PID::Arxiv => Arxiv::from_string(&identifier.value).url(),
            | PID::DOI | PID::RAID => DOI::from_string(&identifier.value).url(),
            | PID::Handle => Handle::from_string(&identifier.value).url(),
            | PID::ISNI => ISNI::from_string(&identifier.value).url(),
            | PID::ORCID | PID::ROR | PID::URL => identifier.value,
            | PID::RRID => RRID::from_string(&identifier.value).url(),
            | PID::SWHID => SWHID::from_string(&identifier.value).url(),
            | _ => String::new(),
        };
        (href.starts_with("https://") || href.starts_with("http://")).then_some(href)
    })
}
/// Seed positions on concentric rings by entity kind, widened as the diagram grows so seeds start apart.
pub(crate) fn points<'a>(nodes: &[&'a GraphNode]) -> BTreeMap<&'a str, (f64, f64)> {
    let mut totals: BTreeMap<GraphNodeKind, usize> = BTreeMap::new();
    for node in nodes {
        let total = totals.entry(node.kind).or_default();
        *total = total.saturating_add(1);
    }
    let spread = (nodes.len() as f64 / 80.0).sqrt().max(1.0);
    let mut placed: BTreeMap<GraphNodeKind, usize> = BTreeMap::new();
    nodes
        .iter()
        .map(|node| {
            let peers = totals.get(&node.kind).copied().unwrap_or(1);
            let counter = placed.entry(node.kind).or_default();
            let index = *counter;
            *counter = counter.saturating_add(1);
            let angle = (index as f64 / peers.max(1) as f64) * core::f64::consts::TAU;
            let radius = match node.kind {
                | GraphNodeKind::Activity => 145.0,
                | GraphNodeKind::Contributor if peers == 1 => 0.0,
                | GraphNodeKind::Contributor => 210.0,
                | GraphNodeKind::Identifier => 345.0,
                | GraphNodeKind::Organization => 285.0,
                | GraphNodeKind::Project => 225.0,
                | GraphNodeKind::Reference => 310.0,
            } * spread;
            (node.id.as_str(), (400.0 + radius * angle.cos(), 400.0 + radius * angle.sin()))
        })
        .collect()
}
pub(crate) fn project(workspace: &Workspace) -> Result<ResearchGraph, String> {
    let activities: Result<Vec<_>, _> = workspace
        .activities()
        .into_iter()
        .map(|(file, value)| {
            let source = workspace.source_for(&file.path).map_or_else(
                || "local".to_string(),
                |(origin, _)| format!("{}:{}:{}:{}:{}", origin.kind, origin.host, origin.project, origin.path, origin.revision),
            );
            serde_json::from_value::<ResearchActivity>(value.clone())
                .map(|activity| (source, file.path.as_str(), activity))
                .map_err(|error| format!("{}: {error}", file.path))
        })
        .collect();
    activities.and_then(|activities| {
        let records: Vec<_> = activities
            .iter()
            .map(|(source, path, activity)| GraphRecord { source, path, activity })
            .collect();
        ResearchGraph::from_records(&records)
    })
}
/// Interactive visual and semantic view of the loaded validated RAD connections.
#[component]
pub(crate) fn ResearchGraphPage() -> Element {
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let settings = PageSection::Graph.use_settings();
    let (query, search_options) = settings.use_search();
    // A graph link shows its own filters, so these two are saved only when people choose them.
    let node_choice = settings.use_linked("entity");
    let edge_choice = settings.use_linked("relationship");
    let (mut node_kind, mut edge_kind) = (node_choice.value, edge_choice.value);
    let mut sort = settings.use_value("sort", "label".to_owned());
    let entity_settings = PageSection::GraphEntities.use_settings();
    // The Entities tab shows this sort too, so its Reset button also covers it.
    entity_settings.use_tracked("sort", sort, "label".to_owned());
    let (entity_query, entity_search_options) = entity_settings.use_search();
    let mut entity_filter = entity_settings.use_value("entity", String::new());
    let mut entity_descending = entity_settings.use_value("descending", false);
    let relationship_settings = PageSection::GraphRelationships.use_settings();
    let (relationship_query, relationship_search_options) = relationship_settings.use_search();
    let mut relationship_filter = relationship_settings.use_value("relationship", String::new());
    let mut relationship_sort = relationship_settings.use_value("sort", "original".to_owned());
    let mut relationship_descending = relationship_settings.use_value("descending", false);
    let mut tab = use_signal(|| "selected".to_owned());
    let mut panel_expanded = use_signal(|| true);
    let mut selected = use_signal(String::new);
    let mut focused = settings.use_value("neighborhood", false);
    let mut focus_radius = settings.use_value("focusRadius", 1_usize);
    let mut restored_url = use_signal(|| None::<[String; 4]>);
    let mut applied_url = use_signal(|| false);
    let mut active_signature = use_signal(String::new);
    use_effect(move || {
        let is_restored = applied_url();
        let requested = REQUESTED.read().clone().filter(|_| is_restored);
        if let Some(id) = requested {
            selected.set(id);
            tab.set("selected".to_owned());
            *REQUESTED.write() = None;
        }
    });
    use_effect(move || {
        let id = selected();
        *SELECTED.write() = Some(id).filter(|id| !id.is_empty());
    });
    use_drop(|| *SELECTED.write() = None);
    use_future(move || async move {
        restored_url.set(script::graph_url_state().await.ok());
    });
    let files = use_context::<Memo<FileSet>>();
    // Files and validation results only, so a selection change does not rebuild the graph or its keywords.
    let activity_inputs = use_memo(move || Workspace {
        validations: workspace.read().validations.clone(),
        ..Workspace::clone(&files.read())
    });
    let graph_memo = use_memo(move || project(&activity_inputs.read()));
    let analysis_resource = use_resource(move || async move {
        let prepared = graph_memo.read().as_ref().ok().map(|graph| (signature(graph), analysis_request(graph)));
        match prepared {
            | Some((key, request)) => {
                // A graph that keeps changing (for example while files validate) restarts this resource
                // during the pause, so only its settled version reaches the worker queue.
                let _ = script::wait(ANALYSIS_SETTLE_MS).await;
                Some((key, analyze_off_thread(request).await))
            }
            | None => None,
        }
    });
    // `None` while the current graph is still being measured.
    let analysis_memo = use_memo(move || {
        let current = graph_memo.read();
        let graph = current.as_ref().ok();
        let key = graph.map(signature);
        let finished = analysis_resource.read();
        let measured = finished
            .as_ref()
            .and_then(Option::as_ref)
            .filter(|(measured_key, _)| Some(measured_key) == key.as_ref());
        measured
            .zip(graph)
            .map(|((_, result), graph)| result.clone().and_then(|analysis| analysis_view(graph, analysis)).map(Rc::new))
    });
    let keyword_memo = use_memo(move || keywords(&activity_inputs.read()));
    let graph_result = graph_memo();
    let graph = graph_result.as_ref().ok();
    let analysis = analysis_memo();
    let measured = analysis.as_ref().and_then(|result| result.as_ref().ok());
    let unmeasured = BTreeMap::new();
    let analyses = measured.map_or(&unmeasured, |view| &view.metrics);
    let parameters = measured.map(|view| view.parameters);
    let sampled = measured.filter(|view| view.parameters.sources < view.metrics.len());
    let analysis_note = match &analysis {
        | Some(Ok(_)) => sampled.map_or_else(String::new, |view| {
            format!(
                "Closeness, betweenness, average path and longest path are estimated from {} of {} entities sampled as search sources; the other scores are exact.",
                view.parameters.sources,
                view.metrics.len()
            )
        }),
        | None => format!(
            "Analyzing {} entities and {} relationships in the background…",
            graph.map_or(0, |graph| graph.nodes.len()),
            graph.map_or(0, |graph| graph.edges.len())
        ),
        | Some(Err(message)) => message.clone(),
    };
    let radius_limit = focus_radius_limit(graph, parameters);
    let keyword_map = keyword_memo();
    let export_graph = graph.cloned();
    let selected_node = graph.and_then(|graph| graph.nodes.iter().find(|node| node.id == selected()));
    let selected_id = selected_node.map(|node| node.id.as_str());
    let selected_metrics = selected_id.and_then(|id| analyses.get(id)).copied().unwrap_or_default();
    let clustering_spectrum = metric_spectrum(analyses, selected_metrics.clustering, |metrics| metrics.clustering);
    let degree_spectrum = metric_spectrum(analyses, selected_metrics.degree, |metrics| metrics.degree);
    let closeness_spectrum = metric_spectrum(analyses, selected_metrics.closeness, |metrics| metrics.closeness);
    let betweenness_spectrum = metric_spectrum(analyses, selected_metrics.betweenness, |metrics| metrics.betweenness);
    let graph_signature = graph.map(signature).unwrap_or_default();
    use_effect(move || {
        let current = graph_memo();
        let apply_signature = current.as_ref().ok().map(signature).unwrap_or_default();
        let graph_ids: Vec<String> = current
            .as_ref()
            .ok()
            .map_or_else(Vec::new, |graph| graph.nodes.iter().map(|node| node.id.clone()).collect());
        if !applied_url() && !graph_ids.is_empty() {
            if let Some([kind, edge, ordinal, saved_signature]) = restored_url() {
                if saved_signature == apply_signature {
                    let kind = if NODE_KINDS.iter().any(|(value, _)| *value == kind) {
                        kind
                    } else {
                        String::new()
                    };
                    let edge = if EDGE_KINDS.iter().any(|(value, _)| *value == edge) {
                        edge
                    } else {
                        String::new()
                    };
                    let ordinal = if let Some(id) = ordinal.parse::<usize>().ok().and_then(|index| graph_ids.get(index)) {
                        selected.set(id.clone());
                        ordinal
                    } else {
                        String::new()
                    };
                    node_kind.set(kind.clone());
                    edge_kind.set(edge.clone());
                    script::set_graph_url(&kind, &edge, &ordinal, &apply_signature);
                } else if !saved_signature.is_empty() {
                    script::set_graph_url("", "", "", "");
                }
                active_signature.set(apply_signature.clone());
                applied_url.set(true);
            }
        } else if applied_url() && active_signature() != apply_signature {
            // Settings are kept for the next graph; only the selection belongs to the one that changed.
            selected.set(String::new());
            script::set_graph_url(&node_kind.peek(), &edge_kind.peek(), "", &apply_signature);
            active_signature.set(apply_signature.clone());
        }
    });
    let selected_ordinal = graph
        .and_then(|graph| graph.nodes.iter().position(|node| Some(node.id.as_str()) == selected_id))
        .map(|index| index.to_string())
        .unwrap_or_default();
    let pattern = SearchPattern::with_options(&query(), search_options());
    let (nodes, edges) = graph.map_or_else(
        || (Vec::new(), Vec::new()),
        |graph| {
            visible(
                graph,
                &keyword_map,
                &pattern,
                &node_kind(),
                &edge_kind(),
                focused().then_some(selected_id).flatten(),
                focus_radius().min(radius_limit),
            )
        },
    );
    let sort_by_kind = sort() == "kind";
    let entity_pattern = SearchPattern::with_options(&entity_query(), entity_search_options());
    let mut listed_nodes: Vec<_> = nodes
        .iter()
        .copied()
        .filter(|node| entity_filter().is_empty() || node.kind.as_ref() == entity_filter())
        .filter(|node| {
            entity_pattern.as_ref().is_ok_and(|pattern| {
                pattern.matches(&node.label)
                    || pattern.matches(&node.id)
                    || pattern.matches(&node.path)
                    || pattern.matches(&node.source)
                    || (node.kind == GraphNodeKind::Activity
                        && keyword_map
                            .get(&node.path)
                            .is_some_and(|values| values.iter().any(|value| pattern.matches(value))))
            })
        })
        .collect();
    listed_nodes.sort_by(|left, right| {
        let left_label = left.label.to_lowercase();
        let right_label = right.label.to_lowercase();
        if sort_by_kind {
            (left.kind.as_ref(), &left_label, &left.id).cmp(&(right.kind.as_ref(), &right_label, &right.id))
        } else {
            (&left_label, left.kind.as_ref(), &left.id).cmp(&(&right_label, right.kind.as_ref(), &right.id))
        }
    });
    if entity_descending() {
        listed_nodes.reverse();
    }
    let relationship_pattern = SearchPattern::with_options(&relationship_query(), relationship_search_options());
    let labels: BTreeMap<&str, &str> = graph.map_or_else(BTreeMap::new, |graph| {
        graph.nodes.iter().map(|node| (node.id.as_str(), node.label.as_str())).collect()
    });
    let mut listed_edges: Vec<_> = edges
        .iter()
        .copied()
        .filter(|edge| relationship_filter().is_empty() || edge.kind.as_ref() == relationship_filter())
        .filter(|edge| {
            relationship_pattern.as_ref().is_ok_and(|pattern| {
                pattern.matches(edge.kind.as_ref())
                    || edge.relation_type.as_ref().is_some_and(|value| pattern.matches(value))
                    || pattern.matches(&edge.field)
                    || pattern.matches(&edge.path)
                    || pattern.matches(labels.get(edge.source.as_str()).copied().unwrap_or(&edge.source))
                    || pattern.matches(labels.get(edge.target.as_str()).copied().unwrap_or(&edge.target))
            })
        })
        .collect();
    match relationship_sort().as_str() {
        | "kind" => listed_edges.sort_by_key(|edge| (edge.kind.as_ref(), edge.id.as_str())),
        | "source" => listed_edges.sort_by_key(|edge| (labels.get(edge.source.as_str()).copied().unwrap_or("").to_lowercase(), edge.id.as_str())),
        | "target" => listed_edges.sort_by_key(|edge| (labels.get(edge.target.as_str()).copied().unwrap_or("").to_lowercase(), edge.id.as_str())),
        | _ => {}
    }
    if relationship_descending() {
        listed_edges.reverse();
    }
    let over_budget = nodes.len() > DIAGRAM_NODE_LIMIT || edges.len() > DIAGRAM_EDGE_LIMIT;
    let (diagram_nodes, diagram_edges) = diagram(&nodes, &edges, selected_id);
    let diagram_points = points(&diagram_nodes);
    let ordinals: BTreeMap<&str, usize> = graph.map_or_else(BTreeMap::new, |graph| {
        graph.nodes.iter().enumerate().map(|(index, node)| (node.id.as_str(), index)).collect()
    });
    let show_diagram_labels = diagram_nodes.len() <= 16;
    let selected_edges: Vec<_> = graph.map_or_else(Vec::new, |graph| {
        graph
            .edges
            .iter()
            .filter(|edge| selected_id.is_some_and(|id| edge.source == id || edge.target == id))
            .collect()
    });
    rsx! {
    div { class: "research-graph",
        p { class: "lede", "Explore connections authored in the validated research activities in this workspace." }
        if let Err(error) = &graph_result {
            p { class: "graph-message error", role: "alert", "The graph could not be built: {error}" }
        } else if graph.is_some_and(|graph| graph.nodes.is_empty()) {
            ui::EmptyPage { icon: "graph", title: "No validated research activities loaded",
                p { "Add RAD files from Portfolio to explore their connections." }
                Link { to: Route::Page { page: "portfolio".into() }, "Open Portfolio →" }
            }
        } else {
            div { class: if panel_expanded() { "graph-layout" } else { "graph-layout panel-collapsed" },
            div { class: "graph-canvas-column",
            SettingsSection { settings, class: "tool-settings graph-settings",
                onreset: { let (selected_ordinal, graph_signature) = (selected_ordinal.clone(), graph_signature.clone()); move |()| { settings.reset(); script::set_graph_url("", "", &selected_ordinal, &graph_signature); } },
                div { class: "options",
                    SearchField { label: "Search entities", visible_label: Some("Search"), placeholder: "Search names, identifiers, and keywords", query, options: search_options, error: pattern.as_ref().err().cloned(), compact: true }
                    label { class: "field", span { "Entity type" } select { "aria-label": "Entity type", value: "{node_kind}", onchange: {
                        let graph_signature = graph_signature.clone();
                        let selected_ordinal = selected_ordinal.clone();
                        move |event| { let kind = event.value(); node_choice.choose(kind.clone()); script::set_graph_url(&kind, &edge_kind(), &selected_ordinal, &graph_signature); }
                    },
                        for (value, label) in NODE_KINDS { option { value, selected: node_kind() == value, "{label}" } }
                    } }
                    label { class: "field", span { "Relationship type" } select { "aria-label": "Relationship type", value: "{edge_kind}", onchange: {
                        let graph_signature = graph_signature.clone();
                        let selected_ordinal = selected_ordinal.clone();
                        move |event| { let edge = event.value(); edge_choice.choose(edge.clone()); script::set_graph_url(&node_kind(), &edge, &selected_ordinal, &graph_signature); }
                    },
                        for (value, label) in EDGE_KINDS { option { value, selected: edge_kind() == value, "{label}" } }
                    } }
                    div { class: "graph-display-controls",
                        div { class: "field graph-sort-control", span { "Sort entities" }
                            SegmentedChoice { label: "Sort entities", class: "skip-check-choices graph-sort-choices", value: sort(), choices: vec![("label".into(), "Sort by name".into(), "Name A–Z".into()), ("kind".into(), "Sort by entity type".into(), "Entity type".into())], icons: vec!["sort-title", "portfolio"], onchange: move |value: String| sort.set(value) }
                        }
                        div { class: "field graph-focus-control", span { "Neighborhood" }
                            SegmentedChoice { label: "Neighborhood", class: "vocabulary-choices graph-neighborhood-choices", value: String::from(if focused() { "on" } else { "off" }), choices: ui::off_on_choices(), onchange: move |value: String| focused.set(value == "on") }
                        }
                        label { class: "field graph-radius-control", span { "Focus radius" } NumberStepper { label: "Focus radius", value: focus_radius().min(radius_limit).to_string(), fallback: 1.0, min: Some(1.0), max: Some(radius_limit as f64), onchange: move |value: String| focus_radius.set(value.parse::<usize>().unwrap_or(1).clamp(1, radius_limit)) } }
                    }
                }
            }
            p { class: "graph-count", "Showing {nodes.len()} entities and {edges.len()} relationships from {graph.map_or(0, |graph| graph.nodes.len())} entities and {graph.map_or(0, |graph| graph.edges.len())} relationships." }
                if nodes.is_empty() { p { class: "graph-message card", "No entities match these filters. Clear the search or change an entity type." } }
                if over_budget {
                    div { class: "graph-over-budget card",
                        p { class: "graph-message", role: "status", "Overview: {diagram_nodes.len()} of {nodes.len()} matching entities and {diagram_edges.len()} of {edges.len()} relationships. Select an entity or narrow the filters to explore another part of the graph. The lists retain all matching results." }
                    }
                }
                if !diagram_nodes.is_empty() {
                div { class: "graph-visual card",
                    svg { class: "graph-svg", view_box: "0 0 800 800", role: "img", "data-focused": focused(), "data-focus-radius": "{focus_radius().min(radius_limit)}", "data-graph-signature": "{graph_signature}", "aria-label": "Research activity connection diagram. Drag entities to move them, drag empty space with one finger to pan, or use two fingers to pan and pinch to zoom. Tap an entity to select it, or empty space to clear the selection. Scroll to zoom with a mouse. Use the entity list for keyboard navigation.", onclick: {
                        let graph_signature = graph_signature.clone();
                        move |_| { selected.set(String::new()); script::set_graph_url(&node_kind(), &edge_kind(), "", &graph_signature); }
                    },
                        defs {
                            marker { id: "graph-arrow", view_box: "0 0 10 10", ref_x: "9", ref_y: "5", marker_width: "5", marker_height: "5", orient: "auto", path { d: "M 0 0 L 10 5 L 0 10 z" } }
                            marker { id: "graph-arrow-hover", view_box: "0 0 10 10", ref_x: "9", ref_y: "5", marker_width: "5", marker_height: "5", orient: "auto", path { d: "M 0 0 L 10 5 L 0 10 z" } }
                        }
                        for edge in diagram_edges {
                            if let (Some(source), Some(target)) = (diagram_points.get(edge.source.as_str()), diagram_points.get(edge.target.as_str())) {
                                {
                                    let (x1, y1, x2, y2) = edge_ends(*source, *target);
                                    rsx! { line { class: "graph-edge", "data-edge-id": edge.id.as_str(), "data-kind": edge.kind.as_ref(), "data-source": edge.source.as_str(), "data-target": edge.target.as_str(), x1: "{x1}", y1: "{y1}", x2: "{x2}", y2: "{y2}", title { "{edge.kind.as_ref()}" } } }
                                }
                            }
                        }
                        for node in &diagram_nodes {
                            {
                                let (x, y) = diagram_points.get(node.id.as_str()).copied().unwrap_or((400.0, 400.0));
                                let id = node.id.clone();
                                let ordinal = ordinals.get(id.as_str()).map(|index| index.to_string()).unwrap_or_default();
                                let graph_signature = graph_signature.clone();
                                rsx! { g { class: if selected_id == Some(node.id.as_str()) { "graph-node selected" } else { "graph-node" }, "data-kind": node.kind.as_ref(), "data-node-id": node.id.as_str(), "data-origin-x": "{x}", "data-origin-y": "{y}", onclick: move |event| { event.stop_propagation(); selected.set(id.clone()); tab.set("selected".to_owned()); panel_expanded.set(true); script::set_graph_url(&node_kind(), &edge_kind(), &ordinal, &graph_signature); },
                                    title { "{node.kind.as_ref()}: {node.label}" }
                                    circle { cx: "{x}", cy: "{y}", r: "14" }
                                    if show_diagram_labels || selected_id == Some(node.id.as_str()) { text { class: "graph-node-label", x: "{x}", y: "{y + 30.0}", "{node.label}" } }
                                } }
                            }
                        }
                    }
                    GraphControls {}
                    button { class: "graph-export-control", "aria-label": "Download Turtle", title: "Download Turtle", disabled: export_graph.is_none(), onclick: move |_| {
                        if let Some(graph) = &export_graph { script::download_result(&graph.to_turtle(), "acorn-research-graph.ttl", "text/turtle;charset=utf-8"); }
                    }, Icon { name: "download" } }
                    GraphParametersPanel { parameters, sampled: sampled.is_some(), note: analysis_note.clone() }
                    ResearchLegend { class: "graph-fullscreen-legend" }
                    GraphMinimap {}
                }
            }
            }
            ResearchLegend { class: "graph-legend" }
            section { class: "card graph-side-panel", "aria-label": "Graph details",
                div { class: "graph-panel-header",
                    Tabs { label: "Graph details", prefix: "graph", class: "graph-tabs", panels: TabPanels::Shared("graph-tab-panel".into()), selected: tab(),
                        items: [("selected", "Selected"), ("entities", "Entities"), ("relationships", "Relationships")].into_iter().map(|(name, label)| TabItem::new(name, label, None)).collect::<Vec<_>>(),
                        onselect: move |name: String| tab.set(name) }
                    button { class: "collapse graph-panel-toggle", r#type: "button", "aria-label": "Toggle graph details", "aria-controls": "graph-tab-panel", "aria-expanded": panel_expanded(), onclick: move |_| panel_expanded.toggle(), Icon { name: match panel_expanded() { true => "panel-open", false => "panel" } } }
                }
                div { id: "graph-tab-panel", class: "graph-panel-body", role: "tabpanel", "aria-labelledby": match tab().as_str() { "entities" => "graph-tab-entities", "relationships" => "graph-tab-relationships", _ => "graph-tab-selected" },
                if tab() == "selected" {
                section { key: "{selected_id.unwrap_or_default()}", class: "graph-inspector", "aria-label": "Selected entity",
                    div { class: "graph-panel-intro", p { class: "graph-eyebrow", "INSPECT" } h2 { "Selected entity" } p { "Source details and direct connections" } }
                    if let Some(node) = selected_node {
                        div { class: "graph-selected-card",
                            span { class: "graph-type-icon", "data-kind": node.kind.as_ref(), "aria-hidden": "true",
                                if node.kind == GraphNodeKind::Identifier { "ID" } else { Icon { name: node_icon_name(node.kind) } }
                            }
                            div { span { class: "graph-kind", "{node.kind.as_ref()}" } h3 { {entity_title(graph, &node.id)} } }
                        }
                        dl { class: "graph-provenance",
                            div { dt { "Source" } dd { "{node.source}" } }
                            div { dt { "RAD file" } dd { "{node.path}" } }
                        }
                        if node.kind == GraphNodeKind::Activity {
                            if let Some(values) = keyword_map.get(&node.path).filter(|values| !values.is_empty()) {
                                div { class: "graph-detail-section", h4 { "Keywords" }
                                    ul { class: "graph-keywords", for keyword in values { li { "{keyword}" } } }
                                }
                            }
                        }
                        if node.kind == GraphNodeKind::Reference { p { class: "graph-note", "This authored reference has no unambiguous loaded activity target." } }
                        Link { class: "graph-source-link", to: Route::Page { page: "review".into() }, onclick: {
                            let path = node.path.clone();
                            move |_| {
                                let content = workspace.peek().files.iter().find(|file| file.path == path).map(|file| file.content.clone());
                                if let Some(content) = content { workspace.write().selected = Some(path.clone()); session.set(content.to_string()); }
                            }
                        }, "Open source file in Review" }
                        details { class: "graph-detail-section graph-algorithms", "aria-label": "Graph algorithm results", open: true,
                            summary { "Graph analysis" }
                            if parameters.is_some() {
                                p { class: "graph-analysis-note", "Each bar places this entity between the smallest and largest score across all loaded entities. Scores use undirected connections; repeated links count once and self-links are ignored." }
                                if sampled.is_some() { p { class: "graph-analysis-note", "{analysis_note}" } }
                                dl { class: "graph-algorithm-grid",
                                    GraphMetricCard { label: "Local clustering", metric: "clustering", score: selected_metrics.clustering, spectrum: clustering_spectrum }
                                    GraphMetricCard { label: "Degree centrality", metric: "degree", score: selected_metrics.degree, spectrum: degree_spectrum }
                                    GraphMetricCard { label: "Closeness centrality", metric: "closeness", score: selected_metrics.closeness, spectrum: closeness_spectrum }
                                    GraphMetricCard { label: "Betweenness centrality", metric: "betweenness", score: selected_metrics.betweenness, spectrum: betweenness_spectrum }
                                }
                            } else {
                                p { class: "graph-analysis-note", role: "status", "{analysis_note}" }
                            }
                        }
                        details { class: "graph-detail-section graph-direct-relationships",
                            summary { "Direct relationships" span { class: "graph-count-badge", "{selected_edges.len()}" } }
                            if selected_edges.is_empty() { p { class: "graph-empty", "No direct relationships." } }
                            ul { class: "graph-edge-list", for edge in selected_edges {
                                li {
                                    div { class: "graph-edge-topline", span { class: "graph-kind", "{edge.kind.as_ref()}" }
                                        if let Some(relation_type) = &edge.relation_type { span { class: "graph-relation-type", "relation type: {relation_type}" } }
                                    }
                                    p { class: "graph-edge-entities",
                                        {entity_title(graph, &edge.source)}
                                        span { class: "graph-edge-arrow", "aria-hidden": "true", "→" }
                                        {entity_title(graph, &edge.target)}
                                    }
                                    p { class: "graph-edge-source", "{edge.field} · {edge.path}" }
                                }
                            } }
                        }
                    } else { p { class: "graph-empty", "Select an entity in the diagram or list to inspect its source and direct relationships." } }
                }
                } else if tab() == "entities" {
                section { class: "graph-list", "aria-label": "Graph entities",
                    div { class: "graph-panel-intro", p { class: "graph-eyebrow", "BROWSE" } h2 { "Entities" span { class: "graph-count-badge", "{listed_nodes.len()}" } } p { "Select an entity to inspect its connections" } }
                    SettingsSection { settings: entity_settings, class: "result-settings graph-tab-settings",
                        div { class: "result-controls",
                            SearchField { label: "Search listed entities", visible_label: Some("Search"), placeholder: "Search entities and keywords", query: entity_query, options: entity_search_options, error: entity_pattern.as_ref().err().cloned(), compact: true }
                            div { class: "result-filters", role: "group", "aria-label": "Filter listed entities",
                                for (value, label) in NODE_KINDS {
                                    button { r#type: "button", "aria-pressed": entity_filter() == value,
                                        onclick: move |_| entity_filter.set(value.to_owned()), "{label}"
                                        span { class: "filter-count", "{nodes.iter().filter(|node| value.is_empty() || node.kind.as_ref() == value).count()}" }
                                    }
                                }
                            }
                            div { class: "result-sort", role: "group", "aria-label": "Sort listed entities",
                                span { class: "muted", "Sort" }
                                for (value, label) in [("label", "Name"), ("kind", "Type")] {
                                    button { r#type: "button", "aria-pressed": sort() == value, onclick: move |_| sort.set(value.to_owned()), "{label}" }
                                }
                                button { r#type: "button", class: "sort-direction", "aria-label": if entity_descending() { "Sort entities ascending" } else { "Sort entities descending" },
                                    title: "Reverse sort direction", onclick: move |_| entity_descending.toggle(), span { "aria-hidden": "true", if entity_descending() { "↓" } else { "↑" } }
                                }
                            }
                        }
                    }
                    p { class: "small muted result-summary", role: "status", "Showing {listed_nodes.len()} of {nodes.len()} entities" }
                    if listed_nodes.is_empty() { p { class: "graph-empty", "No entities match these settings." } }
                    ul { for node in &listed_nodes { li { class: if selected_id == Some(node.id.as_str()) { "graph-item selected" } else { "graph-item" }, "data-graph-node-id": node.id.as_str(), onclick: {
                        let id = node.id.clone();
                        let ordinal = ordinals.get(id.as_str()).map(|index| index.to_string()).unwrap_or_default();
                        let graph_signature = graph_signature.clone();
                        move |_| { selected.set(id.clone()); tab.set("selected".to_owned()); panel_expanded.set(true); script::set_graph_url(&node_kind(), &edge_kind(), &ordinal, &graph_signature); }
                    }, span { class: "graph-type-icon", "data-kind": node.kind.as_ref(), "aria-hidden": "true",
                        if node.kind == GraphNodeKind::Identifier { "ID" } else { Icon { name: node_icon_name(node.kind) } }
                    }
                        span { class: "graph-item-copy", span { class: "graph-kind", "{node.kind.as_ref()}" } strong { {entity_title(graph, &node.id)} } small { "{node.path}" } }
                        button { class: "graph-item-select", r#type: "button", "aria-label": "Select {node.label}", title: "Select entity", "aria-pressed": selected_id == Some(node.id.as_str()), Icon { name: "eye" } }
                    } } }
                }
                } else {
                section { class: "graph-relationships", "aria-label": "Graph relationships",
                div { class: "graph-panel-intro", p { class: "graph-eyebrow", "TRACE" } h2 { "Relationships" span { class: "graph-count-badge", "{listed_edges.len()}" } } p { "Directed links authored in the RAD files" } }
                SettingsSection { settings: relationship_settings, class: "result-settings graph-tab-settings",
                    div { class: "result-controls",
                        SearchField { label: "Search listed relationships", visible_label: Some("Search"), placeholder: "Search links, entities, and sources", query: relationship_query, options: relationship_search_options, error: relationship_pattern.as_ref().err().cloned(), compact: true }
                        div { class: "result-filters", role: "group", "aria-label": "Filter listed relationships",
                            for (value, label) in EDGE_KINDS {
                                button { r#type: "button", "aria-pressed": relationship_filter() == value,
                                    onclick: move |_| relationship_filter.set(value.to_owned()), "{label}"
                                    span { class: "filter-count", "{edges.iter().filter(|edge| value.is_empty() || edge.kind.as_ref() == value).count()}" }
                                }
                            }
                        }
                        div { class: "result-sort", role: "group", "aria-label": "Sort listed relationships",
                            span { class: "muted", "Sort" }
                            for (value, label) in [("original", "Original"), ("kind", "Type"), ("source", "Source"), ("target", "Target")] {
                                button { r#type: "button", "aria-pressed": relationship_sort() == value,
                                    onclick: move |_| { relationship_sort.set(value.to_owned()); relationship_descending.set(false); }, "{label}" }
                            }
                            button { r#type: "button", class: "sort-direction", "aria-label": if relationship_descending() { "Sort relationships ascending" } else { "Sort relationships descending" },
                                title: "Reverse sort direction", onclick: move |_| relationship_descending.toggle(), span { "aria-hidden": "true", if relationship_descending() { "↓" } else { "↑" } }
                            }
                        }
                    }
                }
                p { class: "small muted result-summary", role: "status", "Showing {listed_edges.len()} of {edges.len()} relationships" }
                if listed_edges.is_empty() { p { class: "graph-empty", "No relationships match these settings." } }
                ul { class: "graph-edge-list", for edge in listed_edges { li { "data-graph-edge-id": edge.id.as_str(), tabindex: "0",
                    div { class: "graph-edge-topline", span { class: "graph-kind", "{edge.kind.as_ref()}" }
                        if let Some(relation_type) = &edge.relation_type { span { class: "graph-relation-type", "relation type: {relation_type}" } }
                    }
                    p { class: "graph-edge-entities",
                        {entity_title(graph, &edge.source)}
                        span { class: "graph-edge-arrow", "aria-hidden": "true", "→" }
                        {entity_title(graph, &edge.target)}
                    }
                    p { class: "graph-edge-source", "{edge.field} · {edge.path}" }
                } } }
                }
                }
                    ui::ScrollTopButton {}
                }
                }
            }
            }
        }
    }
}
/// Key to the entity and relation marks: below the diagram, and over it in fullscreen.
#[component]
fn ResearchLegend(class: &'static str) -> Element {
    rsx! {
        div { class, role: "group", "aria-label": "Graph legend",
            strong { "Legend" }
            for (kind, label) in [(GraphNodeKind::Activity, "Activity"), (GraphNodeKind::Contributor, "Contributor"), (GraphNodeKind::Identifier, "Identifier"), (GraphNodeKind::Organization, "Organization"), (GraphNodeKind::Project, "Project"), (GraphNodeKind::Reference, "Unresolved reference")] {
                span { class: "graph-legend-item", "data-kind": kind.as_ref(), span { class: "graph-legend-dot", "aria-hidden": "true",
                    if kind == GraphNodeKind::Identifier { "ID" } else { Icon { name: node_icon_name(kind) } }
                } "{label}" }
            }
            span { class: "graph-legend-item", span { class: "graph-legend-relation", "aria-hidden": "true" } "Explicit relation" }
        }
    }
}
/// Identifier of the entity that is selected on the Graph page while it is open.
pub(crate) fn selected() -> Option<String> {
    SELECTED.peek().clone()
}
/// Select the entity `id` on the Graph page, now or when the page opens.
pub(crate) fn show(id: &str) {
    *REQUESTED.write() = Some(id.to_owned());
}
fn signature(graph: &ResearchGraph) -> String {
    graph_view::signature(graph.nodes.iter().map(|node| node.id.as_str()))
}
pub(crate) fn visible<'a>(
    graph: &'a ResearchGraph,
    keywords: &BTreeMap<String, Vec<String>>,
    pattern: &Result<SearchPattern, String>,
    node_kind: &str,
    edge_kind: &str,
    focus: Option<&str>,
    radius: usize,
) -> (Vec<&'a GraphNode>, Vec<&'a GraphEdge>) {
    let matches_edge = |edge: &GraphEdge| edge_kind.is_empty() || edge.kind.as_ref() == edge_kind;
    let neighbors: BTreeSet<&str> = focus.map_or_else(BTreeSet::new, |id| {
        let links: Vec<(&str, &str)> = graph
            .edges
            .iter()
            .filter(|edge| matches_edge(edge))
            .map(|edge| (edge.source.as_str(), edge.target.as_str()))
            .collect();
        graph_view::neighborhood(&links, id, radius)
    });
    let nodes: Vec<_> = graph
        .nodes
        .iter()
        .filter(|node| node_kind.is_empty() || node.kind.as_ref() == node_kind)
        .filter(|node| {
            pattern.as_ref().is_ok_and(|pattern| {
                pattern.matches(&node.label)
                    || (node.kind == GraphNodeKind::Activity
                        && keywords
                            .get(&node.path)
                            .is_some_and(|values| values.iter().any(|value| pattern.matches(value))))
            })
        })
        .filter(|node| focus.is_none() || neighbors.contains(node.id.as_str()) || focus == Some(node.id.as_str()))
        .collect();
    let ids: BTreeSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
    let edges = graph
        .edges
        .iter()
        .filter(|edge| matches_edge(edge))
        .filter(|edge| ids.contains(edge.source.as_str()) && ids.contains(edge.target.as_str()))
        .collect();
    (nodes, edges)
}

#[cfg(test)]
#[path = "tests/research_graph.rs"]
mod tests;
