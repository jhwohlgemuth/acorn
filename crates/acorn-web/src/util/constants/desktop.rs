//! Tabs and check choices of ACORN Desktop.

/// Tabs of the Bots page as value, label and icon.
pub const BOT_TABS: [(&str, &str, &str); 3] = [
    ("status", "Status", "bot"),
    ("setup", "Setup", "settings"),
    ("services", "Services", "database"),
];
/// Checks that Desktop can run as value, label and icon.
pub const CHECK_CATEGORIES: [(&str, &str, &str); 8] = [
    ("schema", "Schema", "filecheck"),
    ("link", "Links", "link"),
    ("prose", "Prose", "book"),
    ("quality", "Quality", "check"),
    ("compute", "Compute", "code"),
    ("fair", "FAIR", "shield"),
    ("readability", "Readability", "chart"),
    ("crosswalk", "Crosswalk", "shuffle"),
];
/// Tabs of the Desktop page as value, label and icon.
pub const DESKTOP_TABS: [(&str, &str, &str); 4] = [
    ("files", "Files", "folder-open"),
    ("models", "Models", "download"),
    ("integrations", "Integrations", "link"),
    ("automation", "Automation", "code"),
];
/// Checks that Desktop can propose fixes for as value, label and icon.
pub const FIX_CATEGORIES: [(&str, &str, &str); 7] = [
    ("schema", "Schema", "shield"),
    ("link", "Links", "link"),
    ("prose", "Prose", "book"),
    ("quality", "Quality", "check"),
    ("compute", "Compute", "code"),
    ("fair", "FAIR", "shield"),
    ("readability", "Readability", "chart"),
];
