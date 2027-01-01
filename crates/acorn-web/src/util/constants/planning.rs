//! Planning workspace constants: phase fields and the wiki palette.

/// Opacity, in percent, that the least recently updated plan or its phases lose while older items fade.
pub const AGE_FADE: i64 = 50;
/// Most bookmarks kept; saving more drops the oldest.
pub const BOOKMARK_LIMIT: usize = 200;
/// Highlighted priorities per wiki root: medal colour and impact emphasis.
pub const HIGHLIGHTED_PLANS: usize = 3;
/// Characters of context drawn on each side of a highlighted match.
pub const MATCH_CONTEXT: usize = 48;
/// Matches collected before the search stops and reports that more exist.
pub const MATCH_LIMIT: usize = 5_000;
/// Longest highlighted match drawn, in characters.
pub const MATCH_WIDTH: usize = 120;
/// Phase field keys shown as facts, so their lines are left out of the phase prose.
pub const PHASE_FIELDS: [&str; 15] = [
    "budget",
    "depends on",
    "estimate",
    "exact write set",
    "focused validation",
    "handoff",
    "integration lock",
    "lock",
    "prerequisite",
    "prerequisites",
    "primary integration lock",
    "remaining",
    "status",
    "validation",
    "write set",
];
/// Key of the Planning page in saved tab settings.
pub const PLANNING_PAGE: &str = "planning";
/// Longest accepted query, in characters.
pub const QUERY_LIMIT: usize = 256;
/// Results drawn at once; the count still reports every collected match.
pub const RESULT_LIMIT: usize = 200;
/// Characters of a text asset shown inline before the rest is clipped.
pub const SOURCE_PREVIEW_LIMIT: usize = 20_000;
/// Ranked priorities per wiki root that show their priority number.
pub const TOP_PLANS: usize = 10;
/// Size of the wiki colour palette in `app.css`; further wikis reuse colours in order.
pub const WIKI_COLORS: usize = 8;
