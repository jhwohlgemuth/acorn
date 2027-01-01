//! Workspace interface constants: titles, banner artwork, choice lists, checks and sizes.
use crate::operations::Tool;
use acorn_core::util::MimeType;
use acorn_schema::standard::Standard;
use dioxus::prelude::*;

/// Research activity checks as value, name, icon and short label.
pub const ACTIVITY_CHECKS: [(&str, &str, &str, &str); 4] = [
    ("schema", "Schema", "filecheck", "Schema"),
    ("prose", "Prose / vocabulary", "book", "Prose"),
    ("fair", "FAIR", "shield", "FAIR"),
    ("readability", "Readability", "chart", "Readability"),
];
/// App name shown in page and window titles.
pub const APP_NAME: &str = "ACORN Research Intelligence";
/// Acorn artwork the shared banner composes.
#[used]
pub static BANNER_ACORN: Asset = asset!("/assets/generated/acorn.svg", AssetOptions::builder().with_hash_suffix(false));
/// Pixel acorn artwork the Grid banner composes.
#[used]
pub static BANNER_ACORN_PIXEL: Asset = asset!("/assets/generated/acorn-pixel.svg", AssetOptions::builder().with_hash_suffix(false));
/// Grid banner artwork, inlined so it can load its composed pixel acorn and leaf; its own styles stop the scan sweep under reduced motion.
pub const BANNER_GRID: &str = include_str!("../../../assets/generated/themes/grid/banner.svg");
/// Leaf artwork both banners compose.
#[used]
pub static BANNER_LEAF: Asset = asset!("/assets/generated/leaf.svg", AssetOptions::builder().with_hash_suffix(false));
/// Shared banner artwork, inlined so each theme can recolor its letters.
pub const BANNER_MARK: &str = include_str!("../../../assets/generated/banner.svg");
/// Formatting tags that CiteAs puts in citations.
pub const CITATION_TAGS: [&str; 6] = ["b", "em", "i", "strong", "sub", "sup"];
/// Key of the Code page in saved tab settings.
pub const CODE_PAGE: &str = "code";
/// Largest file the Desktop shell fetches from a URL; matches `LIMIT` in `acorn_host::command::local::remote`.
pub const DESKTOP_URL_LIMIT: usize = 2 * 1024 * 1024;
/// Published documentation; a workspace served without the book has no copy of its own.
pub const DOCUMENTATION_URL: &str = "https://www.jasonwohlgemuth.com/acorn/docs/";
/// Folder with the code editor and syntax highlighting scripts.
pub const EDITOR_ASSETS: Asset = asset!("/assets/generated/editor");
/// FAIR principles as value, name, icon and short label.
pub const FAIR_CHECKS: [(&str, &str, &str, &str); 4] = [
    ("findable", "Findable", "search", "F"),
    ("accessible", "Accessible", "link", "A"),
    ("interoperable", "Interoperable", "code", "I"),
    ("reusable", "Reusable", "shuffle", "R"),
];
/// File kind filters as type, value, label and title.
pub const FILE_KIND_FILTERS: [(Option<MimeType>, &str, &str, &str); 7] = [
    (Some(MimeType::Json), "json", "JSON", "JSON files"),
    (Some(MimeType::Yaml), "yaml", "YAML", "YAML files"),
    (Some(MimeType::Toml), "toml", "TOML", "TOML files"),
    (Some(MimeType::Markdown), "markdown", "Markdown", "Markdown files"),
    (Some(MimeType::Text), "text", "Text", "Text files"),
    (None, "image", "Images", "Image files"),
    (None, "other", "Other", "Other files"),
];
/// Formats the Format tool offers, with short label and full name.
pub const FORMAT_CHOICES: [(MimeType, &str, &str); 11] = [
    (MimeType::Json, "JSON", "JavaScript Object Notation"),
    (MimeType::Jsonc, "JSONC", "JavaScript Object Notation with Comments"),
    (MimeType::LdJson, "JSON-LD", "JavaScript Object Notation for Linked Data"),
    (MimeType::Yaml, "YAML", "YAML Ain't Markup Language"),
    (MimeType::Toml, "TOML", "Tom's Obvious Minimal Language"),
    (MimeType::Zon, "ZON", "Zig Object Notation"),
    (MimeType::Cff, "CFF", "Citation File Format"),
    (MimeType::Markdown, "MD", "Markdown"),
    (MimeType::RdfXml, "RDF", "Resource Description Framework XML"),
    (MimeType::Turtle, "TTL", "Turtle"),
    (MimeType::Text, "TXT", "Plain text"),
];
/// Button widths for [`FORMAT_CHOICES`], in the same order.
pub const FORMAT_WIDTHS: [usize; 11] = [42, 46, 60, 44, 44, 37, 35, 32, 37, 34, 35];
/// Bytes in a gibibyte.
pub const GIB: u64 = MIB * KIB;
/// Longest text, in UTF-16 units, that `highlightCode` in `assets/syntax.js` highlights in any language. Longer text would
/// come back unchanged, so it is never sent.
pub const HIGHLIGHT_LIMIT: usize = 131_072;
/// Bytes in a kibibyte.
pub const KIB: u64 = 1024;
/// Longest page address that is read for something to open, in bytes.
pub const LINK_LIMIT: usize = 8 * 1024;
/// Bytes in a mebibyte.
pub const MIB: u64 = KIB * KIB;
/// Heading tooltip naming the workspace's data.
pub const RAD_TITLE: &str = "Research Activity Data";
/// Key of the Review page in saved tab settings.
pub const REVIEW_PAGE: &str = "review";
/// Tools shown as Review page tabs, in order.
pub const REVIEW_TOOLS: [Tool; 3] = [Tool::Standard, Tool::Fair, Tool::Readability];
/// Toggles inside every search input, in the code editor's Find order: name, glyph, title and option key.
pub const SEARCH_OPTIONS: [(&str, &str, &str, &str); 3] = [
    ("Match case", "Aa", "Match uppercase and lowercase exactly", "case"),
    ("Regular expression", ".*", "Use a regular expression", "re"),
    ("Whole word", "ab", "Match whole words only", "word"),
];
/// Name of the exported settings file.
pub const SETTINGS_FILE_NAME: &str = "acorn-settings.json";
/// Metadata standards offered for review, with short label and full name.
pub const STANDARD_CHOICES: [(Standard, &str, &str); 12] = [
    (Standard::CitationFileFormat, "CFF", "Citation File Format"),
    (Standard::Ckan, "CKAN", "Comprehensive Knowledge Archive Network"),
    (Standard::Czml, "CZML", "Cesium Language"),
    (Standard::Datacite, "DCITE", "DataCite Metadata Schema"),
    (Standard::Document, "DOC", "Document"),
    (Standard::DublinCore, "DC", "Dublin Core"),
    (Standard::Invenio, "INV", "Invenio"),
    (Standard::Kitfile, "KIT", "Kitfile"),
    (Standard::ModelKit, "MK", "ModelKit"),
    (Standard::Raid, "RAiD", "Research Activity Identifier"),
    (Standard::ResearchActivityData, "RADS", "Research Activity Data"),
    (Standard::Text, "TXT", "Plain text"),
];
/// Size of the tag color palette in `app.css`.
pub const TAG_COLOR_COUNT: usize = 8;
/// Picker group order when the search box is empty. Name sort applies inside a group.
pub const TEMPLATE_GROUP_ORDER: [&str; 5] = ["General", "Minimal", "Remote sensing and drones", "KBase", "University collaboration"];
/// Flag shown in the USWDS theme.
#[used]
pub static USWDS_FLAG: Asset = asset!("/assets/generated/themes/uswds/flag.svg", AssetOptions::builder().with_hash_suffix(false));
/// App version.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Explains WebMCP to people who have not met it.
pub const WEBMCP_GUIDE_URL: &str = "https://mcpservers.org/learn/what-is-webmcp";
