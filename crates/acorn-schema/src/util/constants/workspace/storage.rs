//! Limits, ranges and choices that [`crate::browser_storage`] and the browser workspace apply to stored values, and the format of the
//! settings file.
use core::ops::RangeInclusive;

/// Largest bookmarks of one kind that the workspace reads, in bytes.
pub const BOOKMARKS_LIMIT: usize = 65_536;
/// Largest dashboard layout that `dashboard-layout.js` reads, in characters.
pub const DASHBOARD_LIMIT: usize = 4_096;
/// Farthest that a graph or one of its nodes can be from the origin.
pub const GRAPH_EXTENT: RangeInclusive<f64> = -100_000.0..=100_000.0;
/// Largest graph view that `graph.js` reads, in characters.
pub const GRAPH_LIMIT: usize = 500_000;
/// Width and height of the part of a graph in view.
pub const GRAPH_SIZE: RangeInclusive<f64> = 160.0..=100_000.0;
/// Largest folder loader settings that the workspace reads, in bytes; `effects.js` has the same limit.
pub const LOADER_LIMIT: usize = 16_384;
/// Most notes that Oakley keeps.
pub const NOTE_COUNT: usize = 50;
/// Longest note, in characters.
pub const NOTE_LIMIT: usize = 2_000;
/// Largest list of notes that the workspace reads, in bytes; every note at its own limit fits, also when each character takes four bytes.
pub const NOTES_LIMIT: usize = 524_288;
/// Choices of a setting that is on or off, as text.
pub const ON_OFF: &[&str] = &["false", "true"];
/// Portfolio view settings with the values that the workspace reads back.
pub const PORTFOLIO_CHOICES: &[(&str, &[&str])] = &[
    ("dashboardSource", &["bookmarks", "portfolio"]),
    ("descending", ON_OFF),
    ("layout", &["cards", "list"]),
    ("sort", &["relevance", "status", "title", "type"]),
    ("tagDescending", ON_OFF),
    ("tagMatchAll", ON_OFF),
    ("tagSort", &["count", "name"]),
];
/// Names of page settings that hold what people searched for, which can come from their files.
pub const SEARCH_VALUES: [&str; 2] = ["filters", "query"];
/// Largest page settings that the workspace reads, in bytes.
pub const SECTIONS_LIMIT: usize = 65_536;
/// Marks a JSON file as a settings file.
pub const SETTINGS_FILE_FORMAT: &str = "acorn.settings";
/// Largest settings file accepted, in bytes; every value at its own limit fits.
pub const SETTINGS_FILE_LIMIT: usize = 262_144;
/// Version of the settings file format.
pub const SETTINGS_FILE_VERSION: u64 = 1;
/// Largest saved object of short texts or flags that the workspace reads.
pub const TEXT_LIMIT: usize = 2_048;
/// Largest single page setting, in bytes, so one long value cannot keep other choices from being saved.
pub const VALUE_LIMIT: usize = 4_096;
