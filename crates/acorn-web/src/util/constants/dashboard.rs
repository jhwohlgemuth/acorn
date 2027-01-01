//! Dashboard grid, charts and messages.

/// Shown when a new chart form could not be saved.
pub const FORM_NOT_SAVED: &str = "Chart form changed, but could not be saved on this device.";
/// Columns of the dashboard grid.
pub const GRID_COLUMNS: u8 = 12;
/// Rows that free positions can use, enough for every tile at its largest size.
pub const GRID_ROWS: u8 = 136;
/// Version of the saved layout the app writes.
pub const LAYOUT_SCHEMA: u64 = 2;
/// Short month names, in order.
pub const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
/// Longest span drawn by month, in months, before a trend is drawn by quarter.
pub const MOST_MONTHS: u32 = 36;
/// Longest span drawn by quarter, in months, before a trend is drawn by year.
pub const MOST_QUARTER_MONTHS: u32 = 120;
/// Slices before the rest are added up.
pub const MOST_SLICES: usize = 5;
/// Shown when a new tile order could not be saved.
pub const ORDER_NOT_SAVED: &str = "Tile order changed, but could not be saved on this device.";
/// Label of the categories a chart adds up because it has no room for them.
pub const OTHER_CATEGORIES: &str = "Other";
/// Shown when a new tile position could not be saved.
pub const PLACEMENT_NOT_SAVED: &str = "Tile placement changed, but could not be saved on this device.";
/// Radius of the middle of the ring, in a square of 100 units.
pub const RING_RADIUS: f64 = 40.0;
/// Shown when a new tile size could not be saved.
pub const SIZE_NOT_SAVED: &str = "Tile size changed, but could not be saved on this device.";
/// Space between slices, in percent of the ring.
pub const SLICE_GAP: f64 = 0.6;
/// Portfolio setting that remembers the last source chosen.
pub const SOURCE_SETTING: &str = "dashboardSource";
/// Empty rows offered below the last tile while arranging.
pub const SPARE_ROWS: u8 = 2;
/// Shown when hiding or showing a tile could not be saved.
pub const VISIBILITY_NOT_SAVED: &str = "Tile visibility changed, but could not be saved on this device.";
