use super::{analyze, analyze_within, GraphAnalysisRequest, ANALYSIS_ELEMENT_LIMIT};
#[cfg(not(target_arch = "wasm32"))]
use rustworkx_core::{
    centrality::{betweenness_centrality, closeness_centrality, degree_centrality},
    petgraph::graph::UnGraph,
};

fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}
/// Deterministic sparse graphs with hubs, chains, isolated entities, repeats and self-links.
fn sample(seed: u64, nodes: usize, edges: usize) -> GraphAnalysisRequest {
    let mut state = seed;
    let mut next = move |limit: usize| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap().checked_rem(limit).unwrap()
    };
    let edges = (0..edges)
        .map(|index| {
            let source = if index % 3 == 0 { next(nodes.min(4)) } else { next(nodes) };
            (source, next(nodes))
        })
        .collect();
    GraphAnalysisRequest { edges, nodes }
}
#[test]
fn test_analysis_deduplicates_links_and_measures_bridge_nodes() {
    let request = GraphAnalysisRequest {
        edges: vec![(0, 1), (1, 2), (2, 0), (2, 3), (1, 0), (0, 0)],
        nodes: 4,
    };
    let analysis = analyze(&request).unwrap();
    let metric = |index: usize| analysis.metrics.get(index).copied().unwrap();
    let (a, c, d) = (metric(0), metric(2), metric(3));
    assert!(close(a.clustering, 1.0));
    assert!(close(c.clustering, 1.0 / 3.0));
    assert_eq!(d.clustering, 0.0);
    assert!(close(a.degree, 2.0 / 3.0));
    assert!(close(c.degree, 1.0));
    assert!(close(a.closeness, 0.75));
    assert!(close(c.closeness, 1.0));
    assert_eq!(a.betweenness, 0.0);
    assert!(close(c.betweenness, 2.0 / 3.0));
}
#[cfg(not(target_arch = "wasm32"))]
#[test]
fn test_analysis_matches_rustworkx_scores() {
    for (seed, nodes, edges) in [(1, 2, 1), (2, 12, 10), (3, 40, 55), (4, 90, 70), (5, 150, 400)] {
        let request = sample(seed, nodes, edges);
        let analysis = analyze(&request).unwrap();
        let mut network = UnGraph::<(), ()>::new_undirected();
        let indices: Vec<_> = (0..nodes).map(|_| network.add_node(())).collect();
        let mut pairs: Vec<_> = request
            .edges
            .iter()
            .filter(|(source, target)| source != target)
            .map(|&(source, target)| (source.min(target), source.max(target)))
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        for (source, target) in pairs {
            network.add_edge(*indices.get(source).unwrap(), *indices.get(target).unwrap(), ());
        }
        let degree = degree_centrality(&network, None);
        let closeness = closeness_centrality(&network, true, usize::MAX);
        let betweenness = betweenness_centrality(&network, false, true, usize::MAX);
        for (index, (metrics, ((degree, closeness), betweenness))) in
            analysis.metrics.iter().zip(degree.iter().zip(&closeness).zip(&betweenness)).enumerate()
        {
            assert!(close(metrics.degree, *degree), "degree {seed}/{index}");
            assert!(close(metrics.closeness, closeness.unwrap_or_default()), "closeness {seed}/{index}");
            assert!(close(metrics.betweenness, betweenness.unwrap_or_default()), "betweenness {seed}/{index}");
        }
    }
}
#[test]
fn test_analysis_measures_reachable_paths() {
    let request = GraphAnalysisRequest {
        edges: vec![(0, 1), (1, 2), (2, 3)],
        nodes: 5,
    };
    let parameters = analyze(&request).unwrap().parameters;
    assert_eq!(parameters.diameter, 3);
    assert_eq!(parameters.components, 2);
    assert!(close(parameters.average_shortest_path, 5.0 / 3.0));
    assert_eq!(parameters.average_clustering, 0.0);
    assert!(close(parameters.density, 0.3));
}
#[test]
fn test_analysis_rejects_unknown_entities_and_excess_size() {
    let unknown = GraphAnalysisRequest {
        edges: vec![(0, 2)],
        nodes: 2,
    };
    assert!(analyze(&unknown).is_err());
    let empty = analyze(&GraphAnalysisRequest::default()).unwrap();
    assert!(empty.metrics.is_empty());
    assert_eq!(empty.parameters.components, 0);
    let large = GraphAnalysisRequest {
        edges: Vec::new(),
        nodes: ANALYSIS_ELEMENT_LIMIT + 1,
    };
    assert!(!large.within_budget());
    assert!(analyze(&large).unwrap_err().contains("4000001 entities"));
}
#[test]
fn test_analysis_samples_large_components_and_stays_exact_for_small_ones() {
    // A 400-entity chain plus a separate triangle: the chain exceeds a tiny work limit, the triangle does not.
    let mut edges: Vec<_> = (0..399).map(|index| (index, index + 1)).collect();
    edges.extend([(400, 401), (401, 402), (402, 400)]);
    let request = GraphAnalysisRequest { edges, nodes: 403 };
    let exact = analyze(&request).unwrap();
    let sampled = analyze_within(&request, 10_000).unwrap();
    assert_eq!(exact.parameters.sources, 403);
    assert!(sampled.parameters.sources < 100);
    assert_eq!(sampled.parameters.components, exact.parameters.components);
    assert!(close(sampled.parameters.density, exact.parameters.density));
    assert!(close(sampled.parameters.average_clustering, exact.parameters.average_clustering));
    assert!(sampled.parameters.diameter <= exact.parameters.diameter);
    assert!(sampled.parameters.diameter >= exact.parameters.diameter * 9 / 10);
    let relative = (sampled.parameters.average_shortest_path - exact.parameters.average_shortest_path).abs() / exact.parameters.average_shortest_path;
    assert!(relative < 0.15, "average path error {relative}");
    for (estimate, measured) in sampled.metrics.iter().zip(&exact.metrics) {
        assert!(close(estimate.degree, measured.degree));
        assert!(close(estimate.clustering, measured.clustering));
    }
    for (estimate, measured) in sampled.metrics.iter().zip(&exact.metrics).skip(400) {
        assert!(close(estimate.closeness, measured.closeness));
    }
    let peak = sampled
        .metrics
        .iter()
        .enumerate()
        .max_by(|left, right| left.1.betweenness.total_cmp(&right.1.betweenness))
        .map(|(index, _)| index)
        .unwrap();
    assert!((120..280).contains(&peak), "betweenness peak at {peak}");
    let middle = sampled.metrics.get(200).unwrap().closeness;
    let measured = exact.metrics.get(200).unwrap().closeness;
    let relative = (middle - measured).abs() / measured;
    assert!(relative < 0.15, "closeness error {relative}");
    assert_eq!(sampled, analyze_within(&request, 10_000).unwrap());
}
#[test]
fn test_analysis_scales_far_beyond_the_diagram() {
    let request = sample(7, 1_500, 2_500);
    assert!(request.within_budget());
    let analysis = analyze(&request).unwrap();
    assert_eq!(analysis.metrics.len(), 1_500);
    assert!(analysis.parameters.diameter > 0);
}
