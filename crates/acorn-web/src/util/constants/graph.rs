//! Graph diagram constants: the shared canvas, seed ring and node labels.

/// How long the graph stays unchanged before it is analyzed, in milliseconds.
pub const ANALYSIS_SETTLE_MS: u32 = 250;
/// Centre of the shared 800 by 800 graph canvas, where the Graph page also seeds its force layout.
pub const CANVAS_CENTER: f64 = 400.0;
/// Most edges drawn in a diagram.
pub const DIAGRAM_EDGE_LIMIT: usize = 3_000;
/// Most nodes drawn in a diagram.
pub const DIAGRAM_NODE_LIMIT: usize = 1_500;
/// Kinds of edges in the research graph as value and label.
pub const EDGE_KINDS: [(&str, &str); 6] = [
    ("", "All relationships"),
    ("contains", "Contains"),
    ("credits", "Credits"),
    ("hasIdentifier", "Has identifier"),
    ("involves", "Involves"),
    ("relatesTo", "Explicitly relates to"),
];
/// Most characters a node label shows, counting the ellipsis that marks a cut title.
pub const LABEL_LIMIT: usize = 32;
/// Kinds of nodes in the research graph as value and label.
pub const NODE_KINDS: [(&str, &str); 7] = [
    ("", "All entities"),
    ("activity", "Activities"),
    ("contributor", "Contributors"),
    ("identifier", "Identifiers"),
    ("organization", "Organizations"),
    ("project", "Projects"),
    ("reference", "Unresolved references"),
];
/// Arc length each node takes on the seed ring, which sets the ring's radius before it is clamped.
pub const ROW: f64 = 84.0;
/// Largest seed ring radius, matching the Graph page's outermost entity ring.
pub const SEED_RADIUS_MAX: f64 = 345.0;
/// Smallest seed ring radius, matching the Graph page's innermost entity ring.
pub const SEED_RADIUS_MIN: f64 = 145.0;
