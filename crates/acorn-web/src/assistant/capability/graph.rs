//! The graph of entities that the loaded research activities name.
use super::{Capability, CapabilityName, Listing, Outcome, Workbench};
use crate::research_graph::{self, project};
use crate::ui::Route;
use acorn_schema::standard::rads::graph::{GraphEdge, GraphNode, ResearchGraph};
use acorn_web::util::constants::assistant::NEIGHBOR_LIMIT;
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) const CAPABILITIES: &[Listing] = &[Listing::of::<FindRelated>(), Listing::of::<ShowInGraph>()];
/// Find what is connected to an entity.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FindRelated {
    /// Name of a person, organization, project, activity or identifier, or the workspace path of an activity.
    entity: String,
}
/// Show an entity in the graph.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ShowInGraph {
    /// Name of a person, organization, project, activity or identifier, or the workspace path of an activity.
    entity: String,
}
impl Capability for FindRelated {
    const DESCRIPTION: &'static str = "Follow the connections of an entity in the research graph: which activities, people, organizations and identifiers it is connected to, and how. The result counts all connections, also by kind, and lists the first 120.";
    const NAME: CapabilityName = CapabilityName::FindRelated;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let graph = project(&bench.workspace.peek());
        graph.and_then(|graph| entity(&graph, &self.entity).map(|node| Outcome::from(connections(&graph, node))))
    }
    fn summary(&self) -> String {
        format!("Follow the connections of {}", self.entity)
    }
}
impl Capability for ShowInGraph {
    const DESCRIPTION: &'static str = "Open the Graph page with an entity selected.";
    const NAME: CapabilityName = CapabilityName::ShowInGraph;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let graph = project(&bench.workspace.peek());
        graph.and_then(|graph| {
            entity(&graph, &self.entity).map(|node| {
                research_graph::show(&node.id);
                bench.go(Route::Graph {
                    gkind: String::new(),
                    gedge: String::new(),
                    gsel: String::new(),
                    gsig: String::new(),
                });
                Outcome::from(format!("The Graph page shows {}.", node.label))
            })
        })
    }
    fn summary(&self) -> String {
        format!("Show {} in the graph", self.entity)
    }
}
/// What `node` is connected to, by direction and kind.
pub(super) fn connections(graph: &ResearchGraph, node: &GraphNode) -> Value {
    let label = |id: &str| graph.nodes.iter().find(|other| other.id == id);
    let edges = || graph.edges.iter().filter(|edge| edge.source == node.id || edge.target == node.id);
    let other_end = |edge: &GraphEdge| label(if edge.source == node.id { &edge.target } else { &edge.source });
    let counts = edges()
        .filter_map(other_end)
        .fold(BTreeMap::new(), |mut kinds: BTreeMap<&str, usize>, other| {
            let count = kinds.entry(other.kind.as_ref()).or_default();
            *count = count.saturating_add(1);
            kinds
        });
    let total = edges().count();
    let related: Vec<Value> = edges()
        .take(NEIGHBOR_LIMIT)
        .filter_map(|edge| {
            let is_source = edge.source == node.id;
            other_end(edge).map(|other| {
                json!({
                    "relation": edge.kind.as_ref(),
                    "direction": if is_source { "from this entity" } else { "to this entity" },
                    "kind": other.kind.as_ref(),
                    "name": other.label,
                    "path": other.path,
                })
            })
        })
        .collect();
    json!({
        "entity": node.label,
        "kind": node.kind.as_ref(),
        "path": node.path,
        "connection_count": total,
        "count_by_kind": counts,
        "more_exist": total > NEIGHBOR_LIMIT,
        "connections": related,
    })
}
/// The node that `name` means: its path or label exactly, or else the first label that contains it.
fn entity<'a>(graph: &'a ResearchGraph, name: &str) -> Result<&'a GraphNode, String> {
    let wanted = name.trim().to_lowercase();
    let exact = graph
        .nodes
        .iter()
        .find(|node| node.id == name || node.label.to_lowercase() == wanted)
        .or_else(|| graph.nodes.iter().find(|node| node.path == name));
    exact
        .or_else(|| {
            graph
                .nodes
                .iter()
                .find(|node| !wanted.is_empty() && node.label.to_lowercase().contains(&wanted))
        })
        .ok_or_else(|| format!("The graph of the validated activities has no entity named {name}."))
}
