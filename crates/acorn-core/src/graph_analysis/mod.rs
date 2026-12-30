//! Portable whole-graph analysis for research graph projections.
//!
//! One breadth-first search per source entity measures betweenness (Brandes), closeness, and path
//! parameters together. Graphs whose exact work fits [`EXACT_WORK_LIMIT`] use every entity as a source.
//! Larger connected components use a deterministic, evenly weighted sample of sources instead
//! (Brandes–Pich pivots for betweenness, Eppstein–Wang for closeness), so the work stays bounded
//! however many entities are loaded. Degree, clustering, density and components are always exact.
//! Scores use undirected connections; repeated links count once and self-links are ignored.
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Most entities plus relationships [`GraphAnalysisRequest::analyze`] accepts, bounding memory rather than time.
pub const ANALYSIS_ELEMENT_LIMIT: usize = 4_000_000;
/// Breadth-first work, summed over components as entities × (entities + relationships), measured exactly.
///
/// Above it, large components sample their sources so the total work stays near this limit.
pub const EXACT_WORK_LIMIT: u64 = 50_000_000;
/// Fewest sources a sampled component uses.
const MINIMUM_SOURCES: usize = 32;
/// Components this small always use every entity as a source.
const SMALL_COMPONENT: usize = 64;
const UNVISITED: usize = usize::MAX;
/// Whole-graph parameters and per-entity scores in request order.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphAnalysis {
    /// Scores for each entity, indexed like the request's entities.
    pub metrics: Vec<GraphMetrics>,
    /// Measures of the whole graph.
    pub parameters: GraphParameters,
}
/// Undirected entity count and relationship endpoints, given as indices into the entity list.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphAnalysisRequest {
    /// Relationship endpoints as entity indices; direction, repeats and self-links are ignored.
    pub edges: Vec<(usize, usize)>,
    /// Number of entities.
    pub nodes: usize,
}
/// Normalized centrality and clustering scores for one entity.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphMetrics {
    /// Share of shortest paths between other entity pairs that pass through this entity.
    pub betweenness: f64,
    /// Wasserman–Faust closeness: inverse mean distance, scaled by the share of entities reached.
    pub closeness: f64,
    /// Share of neighbor pairs that are themselves connected.
    pub clustering: f64,
    /// Share of other entities directly connected.
    pub degree: f64,
}
/// Measures of the whole graph.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphParameters {
    /// Mean local clustering over all entities.
    pub average_clustering: f64,
    /// Mean shortest-path length over connected entity pairs.
    pub average_shortest_path: f64,
    /// Number of connected components.
    pub components: usize,
    /// Share of possible entity pairs that are connected.
    pub density: f64,
    /// Longest shortest path, in hops; a lower bound when sources were sampled.
    pub diameter: usize,
    /// Entities used as breadth-first sources.
    ///
    /// Fewer than the entity count means betweenness, closeness, average path and diameter are estimates.
    pub sources: usize,
}
/// Compressed undirected adjacency without repeated links or self-links.
struct Network {
    offsets: Vec<usize>,
    targets: Vec<usize>,
}
/// Distances reached by one breadth-first search.
#[derive(Clone, Copy, Default)]
struct Reach {
    distance_sum: u64,
    eccentricity: usize,
}
/// Breadth-first state for one source, kept in separate arrays so each pass reads only what it needs.
struct Search {
    dependency: Vec<f64>,
    distance: Vec<usize>,
    order: Vec<usize>,
    paths: Vec<f64>,
}
impl GraphAnalysisRequest {
    /// Whether [`Self::analyze`] accepts this request within [`ANALYSIS_ELEMENT_LIMIT`].
    pub fn within_budget(&self) -> bool {
        self.nodes.saturating_add(self.edges.len()) <= ANALYSIS_ELEMENT_LIMIT
    }
}
impl Network {
    /// Connected components as member lists, each in ascending entity order.
    fn components(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.len()];
        let mut components = Vec::new();
        for start in 0..self.len() {
            if seen.get(start) == Some(&false) {
                let mut members = vec![start];
                if let Some(flag) = seen.get_mut(start) {
                    *flag = true;
                }
                let mut head = 0_usize;
                while let Some(&node) = members.get(head) {
                    head = head.saturating_add(1);
                    for &neighbor in self.neighbors(node) {
                        if let Some(flag) = seen.get_mut(neighbor).filter(|flag| !**flag) {
                            *flag = true;
                            members.push(neighbor);
                        }
                    }
                }
                members.sort_unstable();
                components.push(members);
            }
        }
        components
    }
    fn edge_count(&self) -> usize {
        self.targets.len() / 2
    }
    fn len(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    fn neighbors(&self, node: usize) -> &[usize] {
        let start = self.offsets.get(node).copied().unwrap_or(0);
        let end = self.offsets.get(node.saturating_add(1)).copied().unwrap_or(start);
        self.targets.get(start..end).unwrap_or(&[])
    }
    fn new(nodes: usize, edges: &[(usize, usize)]) -> Self {
        let mut pairs: Vec<_> = edges
            .iter()
            .filter(|(source, target)| source != target && *source < nodes && *target < nodes)
            .map(|&(source, target)| (source.min(target), source.max(target)))
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        let mut degrees = vec![0_usize; nodes];
        for end in pairs.iter().flat_map(|&(source, target)| [source, target]) {
            if let Some(degree) = degrees.get_mut(end) {
                *degree = degree.saturating_add(1);
            }
        }
        let offsets: Vec<usize> = core::iter::once(0)
            .chain(degrees.iter().scan(0_usize, |total, degree| {
                *total = total.saturating_add(*degree);
                Some(*total)
            }))
            .collect();
        let mut cursor = offsets.clone();
        let mut targets = vec![0_usize; offsets.last().copied().unwrap_or(0)];
        for (from, to) in pairs.iter().flat_map(|&(source, target)| [(source, target), (target, source)]) {
            if let Some(slot) = cursor.get_mut(from) {
                if let Some(target) = targets.get_mut(*slot) {
                    *target = to;
                }
                *slot = slot.saturating_add(1);
            }
        }
        Self { offsets, targets }
    }
    /// Each entity's neighbors ranked above it by (degree, index), so a triangle is found once from its lowest-ranked corner.
    fn oriented(&self) -> Self {
        let mut offsets = Vec::with_capacity(self.offsets.len());
        let mut targets = Vec::with_capacity(self.edge_count());
        offsets.push(0);
        for node in 0..self.len() {
            let rank = (self.neighbors(node).len(), node);
            targets.extend(
                self.neighbors(node)
                    .iter()
                    .copied()
                    .filter(|neighbor| (self.neighbors(*neighbor).len(), *neighbor) > rank),
            );
            offsets.push(targets.len());
        }
        Self { offsets, targets }
    }
    /// Triangles through each entity, by degree-ordered counting in O(relationships^1.5) time.
    fn triangles(&self) -> Vec<usize> {
        let ahead = self.oriented();
        let mut counts = vec![0_usize; self.len()];
        let mut stamps = vec![0_usize; self.len()];
        for node in 0..self.len() {
            let stamp = node.saturating_add(1);
            for &neighbor in ahead.neighbors(node) {
                if let Some(mark) = stamps.get_mut(neighbor) {
                    *mark = stamp;
                }
            }
            for &middle in ahead.neighbors(node) {
                for &corner in ahead.neighbors(middle).iter().filter(|corner| stamps.get(**corner) == Some(&stamp)) {
                    for member in [node, middle, corner] {
                        if let Some(count) = counts.get_mut(member) {
                            *count = count.saturating_add(1);
                        }
                    }
                }
            }
        }
        counts
    }
    /// Exact breadth-first work for one component: entities × (entities + relationships).
    fn work(&self, members: &[usize]) -> u64 {
        let degrees = members
            .iter()
            .map(|node| self.neighbors(*node).len())
            .fold(0_usize, usize::saturating_add);
        let size = wide(members.len());
        size.saturating_mul(size.saturating_add(wide(degrees / 2)))
    }
}
impl Search {
    /// Back-propagate pair dependencies from the farthest entities toward `source` (Brandes), scaled by `weight`.
    fn accumulate(&mut self, network: &Network, source: usize, weight: f64, betweenness: &mut [f64]) {
        for &node in self.order.iter().rev() {
            let next = self.distance.get(node).copied().unwrap_or(UNVISITED).saturating_add(1);
            let paths = self.paths.get(node).copied().unwrap_or_default();
            let dependency: f64 = network
                .neighbors(node)
                .iter()
                .filter(|neighbor| self.distance.get(**neighbor) == Some(&next))
                .map(|neighbor| {
                    let successor_paths = self.paths.get(*neighbor).copied().unwrap_or(1.0);
                    paths / successor_paths * (1.0 + self.dependency.get(*neighbor).copied().unwrap_or_default())
                })
                .sum();
            if let Some(value) = self.dependency.get_mut(node) {
                *value = dependency;
            }
            if node != source {
                if let Some(score) = betweenness.get_mut(node) {
                    *score += weight * dependency;
                }
            }
        }
    }
    fn new(count: usize) -> Self {
        Self {
            dependency: vec![0.0; count],
            distance: vec![UNVISITED; count],
            order: Vec::with_capacity(count),
            paths: vec![0.0; count],
        }
    }
    /// Return the entities the last search reached to their unvisited state.
    fn reset(&mut self) {
        for &node in &self.order {
            if let Some(distance) = self.distance.get_mut(node) {
                *distance = UNVISITED;
            }
            if let Some(paths) = self.paths.get_mut(node) {
                *paths = 0.0;
            }
            if let Some(dependency) = self.dependency.get_mut(node) {
                *dependency = 0.0;
            }
        }
        self.order.clear();
    }
    /// Breadth-first search from `source`, counting shortest paths and recording visit order.
    fn run(&mut self, network: &Network, source: usize) -> Reach {
        self.reset();
        if let (Some(distance), Some(paths)) = (self.distance.get_mut(source), self.paths.get_mut(source)) {
            *distance = 0;
            *paths = 1.0;
            self.order.push(source);
        }
        let mut head = 0_usize;
        let mut reach = Reach::default();
        while let Some(&node) = self.order.get(head) {
            head = head.saturating_add(1);
            let next = self.distance.get(node).copied().unwrap_or(UNVISITED).saturating_add(1);
            let paths = self.paths.get(node).copied().unwrap_or_default();
            for &neighbor in network.neighbors(node) {
                if let Some(distance) = self.distance.get_mut(neighbor) {
                    if *distance == UNVISITED {
                        *distance = next;
                        self.order.push(neighbor);
                        reach.distance_sum = reach.distance_sum.saturating_add(wide(next));
                        reach.eccentricity = next;
                    }
                    if *distance == next {
                        if let Some(count) = self.paths.get_mut(neighbor) {
                            *count += paths;
                        }
                    }
                }
            }
        }
        reach
    }
}
impl GraphAnalysisRequest {
    /// Measure every entity and the whole graph, or explain why the request cannot be analyzed.
    pub fn analyze(&self) -> Result<GraphAnalysis, String> {
        self.analyze_within(EXACT_WORK_LIMIT)
    }
    fn analyze_within(&self, exact_work_limit: u64) -> Result<GraphAnalysis, String> {
        let in_range = self.edges.iter().all(|&(source, target)| source < self.nodes && target < self.nodes);
        let within_budget = self.within_budget();
        if in_range && within_budget {
            Ok(Network::new(self.nodes, &self.edges).measure(exact_work_limit))
        } else if in_range {
            Err(format!(
            "Graph analysis is unavailable because {} entities and {} relationships exceed the analysis limit of {ANALYSIS_ELEMENT_LIMIT} entities and relationships combined.",
            self.nodes,
            self.edges.len()
        ))
        } else {
            Err("The graph analysis request names an entity that does not exist.".into())
        }
    }
}
impl Network {
    fn measure(&self, exact_work_limit: u64) -> GraphAnalysis {
        let count = self.len();
        let components = self.components();
        let work = components.iter().map(|members| self.work(members)).fold(0_u64, u64::saturating_add);
        let mut betweenness = vec![0.0_f64; count];
        let mut distance_totals = vec![0.0_f64; count];
        let mut component_sizes = vec![0_usize; count];
        let mut component_weights = vec![1.0_f64; count];
        let mut search = Search::new(count);
        let mut diameter = 0_usize;
        let mut ordered_pairs = 0.0_f64;
        let mut path_total = 0.0_f64;
        let mut sources = 0_usize;
        for (index, members) in components.iter().enumerate() {
            let chosen = sources_for(members, exact_work_limit, work, index);
            let weight = members.len() as f64 / chosen.len().max(1) as f64;
            for &source in &chosen {
                let reach = search.run(self, source);
                search.accumulate(self, source, weight, &mut betweenness);
                for &node in &search.order {
                    if let (Some(total), Some(distance)) = (distance_totals.get_mut(node), search.distance.get(node)) {
                        *total += *distance as f64;
                    }
                }
                path_total += weight * reach.distance_sum as f64;
                diameter = diameter.max(reach.eccentricity);
            }
            if chosen.len() < members.len() {
                // Double sweep: a search from the farthest entity found tightens the sampled lower bound.
                let farthest = search.order.last().copied();
                if let Some(farthest) = farthest {
                    diameter = diameter.max(search.run(self, farthest).eccentricity);
                }
            }
            for &node in members {
                if let (Some(size), Some(scale)) = (component_sizes.get_mut(node), component_weights.get_mut(node)) {
                    *size = members.len();
                    *scale = weight;
                }
            }
            let size = members.len() as f64;
            ordered_pairs += size * (size - 1.0);
            sources = sources.saturating_add(chosen.len());
        }
        let total = count as f64;
        let betweenness_scale = if count > 2 { 1.0 / ((total - 1.0) * (total - 2.0)) } else { 1.0 };
        let triangle_counts = self.triangles();
        let metrics: Vec<_> = (0..count)
            .map(|node| {
                let degree = self.neighbors(node).len() as f64;
                let triangles = triangle_counts.get(node).copied().unwrap_or_default() as f64;
                let reached = component_sizes.get(node).copied().unwrap_or(1).saturating_sub(1) as f64;
                let distances = component_weights.get(node).copied().unwrap_or(1.0) * distance_totals.get(node).copied().unwrap_or_default();
                let scaled_betweenness = betweenness.get(node).copied().unwrap_or_default() * betweenness_scale;
                let closeness = if reached > 0.0 && distances > 0.0 {
                    (reached / distances) * (reached / (total - 1.0))
                } else {
                    0.0
                };
                let clustering = if degree > 1.0 {
                    2.0 * triangles / (degree * (degree - 1.0))
                } else {
                    0.0
                };
                let degree = if count > 1 { degree / (total - 1.0) } else { 0.0 };
                GraphMetrics {
                    betweenness: scaled_betweenness,
                    closeness,
                    clustering,
                    degree,
                }
            })
            .collect();
        let average_clustering = if count > 0 {
            metrics.iter().map(|metrics| metrics.clustering).sum::<f64>() / total
        } else {
            0.0
        };
        let density = if count > 1 {
            2.0 * self.edge_count() as f64 / (total * (total - 1.0))
        } else {
            0.0
        };
        let parameters = GraphParameters {
            average_clustering,
            average_shortest_path: if ordered_pairs > 0.0 { path_total / ordered_pairs } else { 0.0 },
            components: components.len(),
            density,
            diameter,
            sources,
        };
        GraphAnalysis { metrics, parameters }
    }
}
/// Every member when the graph fits `limit`; otherwise a deterministic sample sized to this component's share.
fn sources_for(members: &[usize], limit: u64, work: u64, seed: usize) -> Vec<usize> {
    let size = members.len();
    let share = wide(size).saturating_mul(limit).div_ceil(work.max(1));
    let wanted = usize::try_from(share).unwrap_or(size).clamp(MINIMUM_SOURCES.min(size), size);
    let mut chosen = members.to_vec();
    if work > limit && size > SMALL_COMPONENT && wanted < size {
        // Partial Fisher–Yates shuffle driven by SplitMix64, so the same graph always samples the same sources.
        let mut state = wide(seed) ^ 0x9e37_79b9_7f4a_7c15;
        for position in 0..wanted {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let premixed = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            let mixed = (premixed ^ (premixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            let span = wide(size.saturating_sub(position)).max(1);
            let offset = usize::try_from((mixed ^ (mixed >> 31)).checked_rem(span).unwrap_or(0)).unwrap_or(0);
            chosen.swap(position, position.saturating_add(offset).min(size.saturating_sub(1)));
        }
        chosen.truncate(wanted);
    }
    chosen
}
fn wide(value: usize) -> u64 {
    u64::try_from(value).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests;
