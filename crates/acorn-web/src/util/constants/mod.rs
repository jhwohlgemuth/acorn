//! Constants shared across the browser workspace.
/// What the abbreviations in the workspace stand for.
pub mod abbreviation;
/// ACRE bucket configuration limits and remote-loader results.
pub mod acre_buckets;
/// Limits and texts of requests to Oakley, its actions and its replies.
pub mod assistant;
/// Dashboard grid, charts and messages.
pub mod dashboard;
/// Tabs and check choices of ACORN Desktop.
pub mod desktop;
/// Map limits.
pub mod geospatial;
/// Graph diagram constants.
pub mod graph;
/// License names, statements and SPDX identifiers.
pub mod license;
/// Image captions, drone renders and the full-screen slideshow.
pub mod media;
/// Oakley chat constants.
pub mod oakley;
/// Operating system spellings and logos.
pub mod operating_system;
/// Tool input and result limits.
pub mod operations;
/// Planning workspace constants.
pub mod planning;
/// Slide preview and presentation file names.
pub mod presentation;
/// Bundled sample research bucket and planning wiki.
pub mod sample;
/// Workspace session limits and asset references.
pub mod session;
/// Bundled agent skill constants.
pub mod skills;
/// Names of loaded sources.
pub mod source_name;
/// Workspace interface constants.
pub mod ui;

/// Folder names skipped when loading folders unless Settings changes them: version control, dependencies and build output.
pub const DEFAULT_SKIPPED_FOLDERS: &str = ".git, node_modules, target";
/// URL schemes that may open outside the app.
pub const SAFE_SCHEMES: [&str; 3] = ["http", "https", "mailto"];
/// Most folder names kept in the skip list.
pub const SKIPPED_FOLDER_LIMIT: usize = 32;
