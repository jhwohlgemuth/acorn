//! Names under which the browser workspace keeps values, `acorn.v1.<namespace>.<name>`, called after the namespace and name.
//!
//! `crates/acorn-web/STORAGE.md` describes every value, and [`crate::browser_storage`] has the rules for those in local storage.

/// Accent color of the Grid theme.
pub const APPEARANCE_GRID_ACCENT: &str = "acorn.v1.appearance.grid-accent";
/// How Oakley is drawn.
pub const APPEARANCE_OAKLEY: &str = "acorn.v1.appearance.oakley";
/// Screen edge that holds Oakley's dock.
pub const APPEARANCE_OAKLEY_DOCK: &str = "acorn.v1.appearance.oakley-dock";
/// Code color theme.
pub const APPEARANCE_SYNTAX_THEME: &str = "acorn.v1.appearance.syntax-theme";
/// Theme of the workspace.
pub const APPEARANCE_THEME: &str = "acorn.v1.appearance.theme";
/// Bookmarked plans and phases.
pub const BOOKMARKS_PLANNING: &str = "acorn.v1.bookmarks.planning";
/// Bookmarked research activities.
pub const BOOKMARKS_PORTFOLIO: &str = "acorn.v1.bookmarks.portfolio";
/// Keys from older versions that the workspace itself still moves or removes.
pub const EARLIER: [&str; 2] = ["acorn.workspace-consent.v1", "acorn.workspace.v1"];
/// Recent bucket inputs.
pub const HISTORY_BUCKET: &str = "acorn.v1.history.bucket";
/// Tiles of the Portfolio dashboard.
pub const LAYOUT_DASHBOARD: &str = "acorn.v1.layout.dashboard";
/// Last selected tab of each tabbed page.
pub const LAYOUT_TABS: &str = "acorn.v1.layout.tabs";
/// Name of the message that unsaved Review text changed. Nothing is stored under it.
pub const MESSAGE_DRAFTS: &str = "acorn.v1.message.drafts";
/// Start of the name of the message that a tool changed; a dot and the tool's slug follow. Nothing is stored under it.
pub const MESSAGE_TOOL: &str = "acorn.v1.message.tool";
/// Name of the message that the loaded files changed. Nothing is stored under it.
pub const MESSAGE_WORKSPACE: &str = "acorn.v1.message.workspace";
/// What Oakley noted for later chats.
pub const NOTES_OAKLEY: &str = "acorn.v1.notes.oakley";
/// Start of every key that this version writes.
pub const PREFIX: &str = "acorn.v1.";
/// Folder loader settings, which `effects.js` reads whenever a folder loads.
pub const SETTINGS_LOADER: &str = "acorn.v1.settings.loader";
/// Settings sections of every page.
pub const SETTINGS_PAGES: &str = "acorn.v1.settings.pages";
/// Portfolio view settings.
pub const SETTINGS_PORTFOLIO: &str = "acorn.v1.settings.portfolio";
/// Whether the debug log shows.
pub const STATE_DEBUG_LOG_OPEN: &str = "acorn.v1.state.debug-log.open";
/// Whether Oakley is hidden.
pub const STATE_OAKLEY_HIDDEN: &str = "acorn.v1.state.oakley.hidden";
/// Whether Oakley sends system notifications.
pub const STATE_OAKLEY_NOTICES: &str = "acorn.v1.state.oakley.notices";
/// Whether the reader closed Home's note on saved data.
pub const STATE_SAVED_NOTE_HIDDEN: &str = "acorn.v1.state.saved-note.hidden";
/// Which sections of the Settings page are open.
pub const STATE_SETTINGS_SECTIONS_OPEN: &str = "acorn.v1.state.settings-sections.open";
/// Whether the sidebar is closed.
pub const STATE_SIDEBAR_CLOSED: &str = "acorn.v1.state.sidebar.closed";
/// Whether the reader finished the tour.
pub const STATE_TOUR_COMPLETED: &str = "acorn.v1.state.tour.completed";
/// Basemap and view of the globe.
pub const VIEW_GLOBE: &str = "acorn.v1.view.globe";
/// View of the research graph.
pub const VIEW_GRAPH: &str = "acorn.v1.view.graph";
/// View of the planning graph.
pub const VIEW_PLANNING_GRAPH: &str = "acorn.v1.view.planning-graph";
/// Notice of the latest workspace save.
pub const WORKSPACE_CHANGED: &str = "acorn.v1.workspace.changed";
/// The whole workspace, where IndexedDB is unavailable.
pub const WORKSPACE_FALLBACK: &str = "acorn.v1.workspace.fallback";
