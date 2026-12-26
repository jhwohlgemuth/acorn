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
/// Common terms with their meanings, as a JSON object.
pub(crate) const BUILTIN_TERMS: &str = include_str!("../../../assets/glossary.json");
/// Room a chart keeps when it shares its column, in tenths of a line.
pub(crate) const CHART_ROOM: usize = 63;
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
/// RevealJS settings that fix how slides are laid out, so plugin files cannot change them.
pub(crate) const FIXED_SETTINGS: [&str; 7] = ["center", "dependencies", "display", "embedded", "height", "margin", "width"];
/// Room a formula on lines of its own takes beyond its text, in tenths of a line.
pub(crate) const FORMULA_ROOM: usize = 30;
/// Colours of source code.
pub(crate) const HIGHLIGHT_CSS: &str = include_str!("../../../assets/themes/highlight.css");
/// Space between items, in tenths of a line.
pub(crate) const ITEM_GAP: usize = 3;
/// Words that JavaScript reserves, so nothing on a page can have them as its name.
pub(crate) const JAVASCRIPT_WORDS: [&str; 48] = [
    "arguments",
    "await",
    "break",
    "case",
    "catch",
    "class",
    "const",
    "continue",
    "debugger",
    "default",
    "delete",
    "do",
    "else",
    "enum",
    "eval",
    "export",
    "extends",
    "false",
    "finally",
    "for",
    "function",
    "if",
    "implements",
    "import",
    "in",
    "instanceof",
    "interface",
    "let",
    "new",
    "null",
    "package",
    "private",
    "protected",
    "public",
    "return",
    "static",
    "super",
    "switch",
    "this",
    "throw",
    "true",
    "try",
    "typeof",
    "var",
    "void",
    "while",
    "with",
    "yield",
];
/// Script that notes the global names a page has before added plugins define theirs.
pub(crate) const KNOWN_GLOBALS_SCRIPT: &str = "window.deckGlobals = new Set(Object.getOwnPropertyNames(window));";
/// Plugin that typesets formulas with the KaTeX in the deck.
pub(crate) const MATH_SCRIPT: &str = include_str!("../../../assets/scripts/math.js");
/// Longest abbreviation that is looked up, in letters.
pub(crate) const MAX_ABBREVIATION: usize = 10;
/// Longest caption written to a project record, matching the image caption limit of the schema.
pub(crate) const MAX_CAPTION_CHARACTERS: usize = 100;
/// Most categories in one chart.
pub(crate) const MAX_CHART_ROWS: usize = 6;
/// Largest rendered deck, in bytes (16 MiB); Desktop saves and browser downloads share it.
pub const MAX_DECK_BYTES: usize = 16 * 1024 * 1024;
/// Largest accepted drawing (4 MiB).
pub const MAX_DRAWING_BYTES: usize = 4 * 1024 * 1024;
/// Largest set of added plugin files (4 MiB).
pub const MAX_PLUGIN_BYTES: usize = 4 * 1024 * 1024;
/// Most slides in one deck; RevealJS stays responsive well past this, but a longer deck is a mistake in the selection.
pub const MAX_SLIDES: usize = 500;
/// Most sources combined into one deck.
pub const MAX_SOURCES: usize = 100;
/// Largest template file (64 KiB).
pub const MAX_TEMPLATE_BYTES: usize = 64 * 1024;
/// Most slide rules or panels in one template.
pub(crate) const MAX_TEMPLATE_RULES: usize = 50;
/// Most terms in the glossary of one template.
pub(crate) const MAX_TERMS: usize = 200;
/// Most logbook updates shown for one project.
pub(crate) const MAX_UPDATES: usize = 6;
/// Least room an image keeps when it shares its column, in tenths of a line.
pub(crate) const MEDIA_ROOM: usize = 97;
/// Fewest projects whose numbers are worth a chart.
pub(crate) const MIN_CHARTED_PROJECTS: usize = 3;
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
/// Space between stacked regions of a slide, in tenths of a line.
pub(crate) const PANEL_GAP: usize = 7;
/// Room a region's heading takes, in tenths of a line.
pub(crate) const PANEL_HEADING: usize = 13;
/// RevealJS and plugin settings a settings file may change.
pub(crate) const PLUGIN_SETTINGS: &str = include_str!("../../../assets/scripts/settings.json");
/// Looks of the built-in plugins in the colours of the deck.
pub(crate) const PLUGINS_CSS: &str = include_str!("../../../assets/themes/plugins.css");
/// Title of a deck made from several projects.
pub(crate) const PORTFOLIO_TITLE: &str = "Research portfolio";
/// Slide size and resets of a still preview, which has no RevealJS.
pub(crate) const PREVIEW_CSS: &str = include_str!("../../../assets/themes/preview.css");
/// Content security policy of a still preview.
pub(crate) const PREVIEW_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; img-src data:";
/// Least height of a row that starts with a rose, in tenths of a line.
pub(crate) const PROFILE_ROOM: usize = 18;
/// Width of the column of roses in a table, in letters of the table's own type, which is four fifths of the usual size.
pub(crate) const PROFILE_WIDTH: usize = 12;
/// Plugin that shows a reference where a slide names it.
pub(crate) const REFERENCES_SCRIPT: &str = include_str!("../../../assets/scripts/references.js");
/// Elements that can load, embed or run something.
pub(crate) const REFUSED_ELEMENTS: [&str; 8] = ["audio", "base", "embed", "iframe", "link", "object", "script", "video"];
/// Pinned RevealJS release.
pub const REVEAL_VERSION: &str = "6.0.2";
/// Plan headings read as risks.
pub(crate) const RISK_HEADINGS: Headings = Headings(&["risk"]);
/// URL schemes a slide link may use.
pub const SAFE_SCHEMES: [&str; 3] = ["http", "https", "mailto"];
/// CSP hash of the script inside the speaker window that `notes.js` 6.0.2 opens; the browser checks open that window.
pub(crate) const SPEAKER_WINDOW: &str = "sha256-GzCveToXhSIzS3M5eQeRm3McVRB7cYneYKwTkzA3wDk=";
/// Script that starts the presentation; it is called with the settings, built-in plugins and named plugins.
pub(crate) const START_SCRIPT: &str = include_str!("../../../assets/scripts/start.js");
/// Room a table's header row takes, in tenths of a line.
pub(crate) const TABLE_HEADER: usize = 14;
/// Template file version this release reads.
pub const TEMPLATE_VERSION: u32 = 1;
/// Longest number a continued title ends with, so its size is chosen before the slides are counted.
pub(crate) const TITLE_SUFFIX: &str = " (100 of 100)";
