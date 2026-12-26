//! Constants shared across the browser workspace.
/// Graph diagram constants.
pub mod graph;
/// Oakley chat constants.
pub mod oakley;
/// Planning workspace constants.
pub mod planning;
/// Workspace session limits and asset references.
pub mod session;
/// Bundled agent skill constants.
pub mod skills;
/// Workspace interface constants.
pub mod ui;

/// Folder names skipped when loading folders unless Settings changes them: version control, dependencies and build output.
pub const DEFAULT_SKIPPED_FOLDERS: &str = ".git, node_modules, target";
/// URL schemes that may open outside the app.
pub const SAFE_SCHEMES: [&str; 3] = ["http", "https", "mailto"];
/// Most folder names kept in the skip list.
pub const SKIPPED_FOLDER_LIMIT: usize = 32;
