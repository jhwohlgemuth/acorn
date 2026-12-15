//! Planning workspace constants: phase fields and the wiki palette.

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
/// Size of the wiki colour palette in `app.css`; further wikis reuse colours in order.
pub const WIKI_COLORS: usize = 8;
