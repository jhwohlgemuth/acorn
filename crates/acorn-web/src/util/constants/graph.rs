//! Graph diagram constants: the shared canvas, seed ring and node labels.

/// Centre of the shared 800 by 800 graph canvas, where the Graph page also seeds its force layout.
pub const CANVAS_CENTER: f64 = 400.0;
/// Most characters a node label shows, counting the ellipsis that marks a cut title.
pub const LABEL_LIMIT: usize = 32;
/// Arc length each node takes on the seed ring, which sets the ring's radius before it is clamped.
pub const ROW: f64 = 84.0;
/// Largest seed ring radius, matching the Graph page's outermost entity ring.
pub const SEED_RADIUS_MAX: f64 = 345.0;
/// Smallest seed ring radius, matching the Graph page's innermost entity ring.
pub const SEED_RADIUS_MIN: f64 = 145.0;
