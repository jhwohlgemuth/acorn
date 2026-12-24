//! Limits, names and embedded assets of presentation decks.
use crate::deck::planning::Headings;

/// Plan headings read as acceptance criteria.
pub(crate) const ACCEPTANCE_HEADINGS: Headings = Headings(&["acceptance", "validation and acceptance", "portfolio acceptance"]);
/// Styles every theme shares.
pub(crate) const BASE_THEME_CSS: &str = include_str!("../../../assets/themes/base.css");
/// Plan headings read as blockers.
pub(crate) const BLOCKER_HEADINGS: Headings = Headings(&["blocker", "blocked"]);
/// Footer logos of a branded slide, hidden from screen readers because the title slide names them.
pub(crate) const BRAND: &str = "<div class=\"brand\" aria-hidden=\"true\"><span class=\"ornl\"></span><span class=\"doe\"></span></div>";
/// Footer logos of the title slide, with their names.
pub(crate) const BRAND_NAMED: &str = "<div class=\"brand\"><span class=\"ornl\" role=\"img\" aria-label=\"Oak Ridge National Laboratory\"></span>\
     <span class=\"doe\" role=\"img\" aria-label=\"U.S. Department of Energy\"></span></div>";
/// Built-in templates in picker order.
pub(crate) const BUILTIN_TEMPLATES: [&str; 6] = [
    include_str!("../../../assets/templates/project-brief.json"),
    include_str!("../../../assets/templates/research-highlight.json"),
    include_str!("../../../assets/templates/project-highlights.json"),
    include_str!("../../../assets/templates/portfolio-review.json"),
    include_str!("../../../assets/templates/plan-review.json"),
    include_str!("../../../assets/templates/epic-overview.json"),
];
/// Plan headings read as coordination.
pub(crate) const COORDINATION_HEADINGS: Headings = Headings(&[
    "coordination",
    "current coordination",
    "dependencies and coordination",
    "cross-plan decisions",
]);
/// White U.S. Department of Energy logo for the footer band.
pub(crate) const DOE_LOGO: &[u8] = include_bytes!("../../../assets/brands/doe/logo.png");
/// Root attribute that marks a file as a generated drawing and records the hash of its source.
pub const DRAWING_MARKER: &str = "data-acorn-diagram";
/// Space between items, in tenths of a line.
pub(crate) const ITEM_GAP: usize = 4;
/// Longest caption written to a project record, matching the image caption limit of the schema.
pub(crate) const MAX_CAPTION_CHARACTERS: usize = 100;
/// Largest rendered deck, in bytes (16 MiB); Desktop saves and browser downloads share it.
pub const MAX_DECK_BYTES: usize = 16 * 1024 * 1024;
/// Largest accepted drawing (4 MiB).
pub const MAX_DRAWING_BYTES: usize = 4 * 1024 * 1024;
/// Most slides in one deck; RevealJS stays responsive well past this, but a longer deck is a mistake in the selection.
pub const MAX_SLIDES: usize = 500;
/// Most sources combined into one deck.
pub const MAX_SOURCES: usize = 100;
/// Largest template file (64 KiB).
pub const MAX_TEMPLATE_BYTES: usize = 64 * 1024;
/// Most slide rules or panels in one template.
pub(crate) const MAX_TEMPLATE_RULES: usize = 50;
/// Most logbook updates shown for one project.
pub(crate) const MAX_UPDATES: usize = 6;
/// ORNL Green, the brand colour of the leaf on white slides.
pub(crate) const ORNL_GREEN: &str = "#00662C";
/// ORNL leaf, drawn in white; [`ORNL_LEAF_FILL`] is the colour to replace.
pub(crate) const ORNL_LEAF: &str = include_str!("../../../assets/brands/ornl/leaf.svg");
/// Fill of [`ORNL_LEAF`].
pub(crate) const ORNL_LEAF_FILL: &str = "#FFFFFF";
/// White two-line ORNL logo for the footer band.
pub(crate) const ORNL_LOGO: &str = include_str!("../../../assets/brands/ornl/logo.svg");
/// Plan headings read as the outcome.
pub(crate) const OUTCOME_HEADINGS: Headings = Headings(&["outcome", "goal", "purpose"]);
/// Title of a deck made from several projects.
pub(crate) const PORTFOLIO_TITLE: &str = "Research portfolio";
/// Elements that can load, embed or run something.
pub(crate) const REFUSED_ELEMENTS: [&str; 9] = ["audio", "base", "embed", "iframe", "image", "link", "object", "script", "video"];
/// Pinned RevealJS release.
pub const REVEAL_VERSION: &str = "6.0.2";
/// Plan headings read as risks.
pub(crate) const RISK_HEADINGS: Headings = Headings(&["risk"]);
/// URL schemes a slide link may use.
pub const SAFE_SCHEMES: [&str; 3] = ["http", "https", "mailto"];
/// CSP hash of the script inside the speaker window that `notes.js` 6.0.2 opens; the browser checks open that window.
pub(crate) const SPEAKER_WINDOW: &str = "sha256-GzCveToXhSIzS3M5eQeRm3McVRB7cYneYKwTkzA3wDk=";
/// Startup script without speaker notes.
pub(crate) const START_SCRIPT: &str =
    "Reveal.initialize({backgroundTransition:\"none\",center:false,hash:true,height:720,margin:0.02,pdfSeparateFragments:false,\
                     slideNumber:\"c/t\",transition:\"none\",width:1280});";
/// Startup script with speaker notes.
pub(crate) const START_SCRIPT_WITH_NOTES: &str =
    "Reveal.initialize({backgroundTransition:\"none\",center:false,hash:true,height:720,margin:0.02,pdfSeparateFragments:false,\
                           plugins:[RevealNotes],slideNumber:\"c/t\",transition:\"none\",width:1280});";
/// Template file version this release reads.
pub const TEMPLATE_VERSION: u32 = 1;
