//! Map limits.

/// Maximum organizations sent to the map and displayed in its equivalent table.
pub const MARKER_LIMIT: usize = 1000;
/// Longest place text sent to the map, in characters; the map accepts up to 1,000 UTF-16 units and refuses its whole state beyond that.
pub const PLACE_LIMIT: usize = 500;
/// Organization table rows added per frame after a page change, so no single task styles and lays out a whole 1,000-row page.
pub const ROW_CHUNK: usize = 100;
/// Maximum campaign sites sent to the map; further sites are reported as skipped.
pub const SITE_LIMIT: usize = 1000;
