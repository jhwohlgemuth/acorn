//! Shared SVG diagram chrome driven by `assets/graph.js`: view controls, minimap and geometry helpers.
//!
//! A diagram opts in with an `svg.graph-svg` inside `.graph-visual` inside `.graph-layout`, which also holds a
//! `.graph-side-panel`. Nodes are `g.graph-node[data-node-id]` with a `circle` or a
//! square `rect`, edges are `line.graph-edge` with `data-source`/`data-target`. `data-graph-storage` names the saved-view key and `data-graph-layout="fixed"`
//! keeps the server-rendered positions instead of running the force layout.
use crate::ui::Icon;
use alloc::collections::{BTreeMap, BTreeSet};
use dioxus::prelude::*;

/// Saved-view key of the Planning Graph diagram; the research Graph uses the script's default key.
pub(crate) const PLANNING_VIEW_STORAGE: &str = "acorn.planning.network.view.v1";

/// Line ends trimmed so arrows stop at node shapes.
pub(crate) fn edge_ends((x1, y1): (f64, f64), (x2, y2): (f64, f64)) -> (f64, f64, f64, f64) {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let length = (dx * dx + dy * dy).sqrt().max(1.0);
    (
        x1 + dx * 16.0 / length,
        y1 + dy * 16.0 / length,
        x2 - dx * 19.0 / length,
        y2 - dy * 19.0 / length,
    )
}
/// Identifiers within `radius` undirected hops of `focus` over `links`, `focus` included.
pub(crate) fn neighborhood<'a>(links: &[(&'a str, &'a str)], focus: &'a str, radius: usize) -> BTreeSet<&'a str> {
    let adjacent = links.iter().fold(BTreeMap::<&str, BTreeSet<&str>>::new(), |mut map, (source, target)| {
        map.entry(source).or_default().insert(target);
        map.entry(target).or_default().insert(source);
        map
    });
    (0..radius).fold(BTreeSet::from([focus]), |found, _| {
        found
            .iter()
            .flat_map(|id| adjacent.get(id).into_iter().flatten().copied())
            .chain(found.iter().copied())
            .collect()
    })
}
/// Stable FNV-1a signature of identifiers, used to restore a saved view only for the same diagram.
pub(crate) fn signature<'a>(parts: impl IntoIterator<Item = &'a str>) -> String {
    let value = parts
        .into_iter()
        .flat_map(|part| part.bytes().chain([0]))
        .fold(0xcbf29ce484222325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3));
    format!("{value:016x}")
}
/// Zoom, fit, reset and fullscreen buttons handled by `graph.js`.
#[component]
pub(crate) fn GraphControls(#[props(default = "Reset graph layout and view")] reset_label: &'static str) -> Element {
    rsx! {
        div { class: "graph-view-controls skip-check-choices", role: "group", "aria-label": "Graph view controls",
            button { "aria-label": "Zoom in", title: "Zoom in", "data-graph-action": "zoom-in", Icon { name: "zoom-in" } }
            button { "aria-label": "Zoom out", title: "Zoom out", "data-graph-action": "zoom-out", Icon { name: "zoom-out" } }
            button { "aria-label": "Fit graph", title: "Fit graph", "data-graph-action": "fit", Icon { name: "fit" } }
            button { "aria-label": reset_label, title: reset_label, "data-graph-action": "reset", Icon { name: "reset" } }
            button { "aria-label": "Fullscreen graph", title: "Fullscreen graph", "data-graph-action": "fullscreen",
                span { class: "graph-fullscreen-enter", Icon { name: "maximize" } }
                span { class: "graph-fullscreen-exit", Icon { name: "minimize" } }
            }
        }
    }
}
/// Overview map filled by `graph.js`; selecting it fits the diagram.
#[component]
pub(crate) fn GraphMinimap() -> Element {
    rsx! {
        button { class: "graph-minimap", "aria-label": "Fit graph from minimap", "data-graph-action": "fit", title: "Graph overview. Select to fit the graph.",
            svg { class: "graph-minimap-svg", view_box: "0 0 144 96", "aria-hidden": "true" }
        }
    }
}
