//! Values that the browser workspace keeps in local storage, what each may hold, and the settings file that carries some of them.
//!
//! The workspace falls back to a default for a value that it cannot use. [`problems`] finds those values, so damaged storage does
//! not pass unnoticed, and [`SettingsFile`] implements [`Validate`] with the same rules. Nothing here reads or writes storage itself.
//! [`LocalStorage`] gives those rules as a JSON schema. `crates/acorn-web/STORAGE.md` describes every value.
use crate::util::constants::workspace::keys;
use crate::util::constants::workspace::storage::{
    BOOKMARKS_LIMIT, DASHBOARD_LIMIT, GRAPH_EXTENT, GRAPH_LIMIT, GRAPH_SIZE, LOADER_LIMIT, NOTES_LIMIT, NOTE_COUNT, NOTE_LIMIT, PORTFOLIO_CHOICES,
    SEARCH_VALUES, SECTIONS_LIMIT, SETTINGS_FILE_FORMAT, SETTINGS_FILE_LIMIT, SETTINGS_FILE_VERSION, TEXT_LIMIT, VALUE_LIMIT,
};
use crate::validation::{IntoValidationReport, Validate, ValidationReport};
use acorn_core::validation::ValidationError;
use alloc::borrow::{Cow, ToOwned};
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use schemars::{json_schema, JsonSchema, Schema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use thiserror::Error;

/// How the globe can be drawn.
const GLOBE_MODES: [&str; 3] = ["2d", "3d", "columbus"];
/// Every local storage key, in the order of `STORAGE.md`.
pub static STORED_VALUES: [StoredValue; 26] = [
    StoredValue::new(keys::APPEARANCE_GRID_ACCENT, Shape::Choice(&["clu", "neon", "quorra", "rinzler", "tron"])),
    StoredValue::new(keys::APPEARANCE_OAKLEY, Shape::Choice(&["retro", "smooth", "theme"])),
    StoredValue::new(keys::APPEARANCE_OAKLEY_DOCK, Shape::Choice(&["bottom", "right", "top"])),
    StoredValue::new(
        keys::APPEARANCE_SYNTAX_THEME,
        Shape::Choice(&[
            "acorn-light",
            "auto",
            "dracula",
            "github",
            "gruvbox",
            "material-dark",
            "night-owl",
            "nord",
            "one-dark",
            "solarized",
            "uswds",
            "vscode",
        ]),
    ),
    StoredValue::new(
        keys::APPEARANCE_THEME,
        Shape::Choice(&["dark", "grid", "light", "retro", "system", "uswds"]),
    ),
    StoredValue::new(keys::LAYOUT_DASHBOARD, Shape::Dashboard),
    StoredValue::new(keys::LAYOUT_TABS, Shape::Texts(TEXT_LIMIT, &[])),
    StoredValue::new(keys::SETTINGS_LOADER, Shape::Texts(LOADER_LIMIT, &[])),
    StoredValue::new(keys::SETTINGS_PAGES, Shape::Sections),
    StoredValue::new(keys::SETTINGS_PORTFOLIO, Shape::Texts(TEXT_LIMIT, PORTFOLIO_CHOICES)),
    StoredValue::new(keys::STATE_DEBUG_LOG_OPEN, Shape::Flag),
    StoredValue::new(keys::STATE_OAKLEY_HIDDEN, Shape::Flag),
    StoredValue::new(keys::STATE_OAKLEY_NOTICES, Shape::Flag),
    StoredValue::new(keys::STATE_SAVED_NOTE_HIDDEN, Shape::Flag),
    StoredValue::new(keys::STATE_SETTINGS_SECTIONS_OPEN, Shape::Flags),
    StoredValue::new(keys::STATE_SIDEBAR_CLOSED, Shape::Flag),
    StoredValue::new(keys::STATE_TOUR_COMPLETED, Shape::Flag),
    StoredValue::new(keys::VIEW_GRAPH, Shape::Graph),
    StoredValue::new(keys::VIEW_PLANNING_GRAPH, Shape::Graph),
    StoredValue::new(keys::VIEW_GLOBE, Shape::Globe),
    StoredValue::new(keys::BOOKMARKS_PLANNING, Shape::PlanningBookmarks),
    StoredValue::new(keys::BOOKMARKS_PORTFOLIO, Shape::PortfolioBookmarks),
    StoredValue::new(keys::HISTORY_BUCKET, Shape::History),
    StoredValue::new(keys::NOTES_OAKLEY, Shape::Notes),
    StoredValue::new(keys::WORKSPACE_CHANGED, Shape::Unchecked),
    StoredValue::new(keys::WORKSPACE_FALLBACK, Shape::Unchecked),
];

/// Saved page settings by section identifier.
pub type SavedSections = BTreeMap<String, SavedSection>;
/// Bookmarked research activity, by its path in the workspace.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ActivityBookmark {
    activity: String,
}
/// Part of a graph in view.
#[derive(Deserialize, JsonSchema, Validate)]
struct Camera {
    #[schemars(range(min = *GRAPH_SIZE.start(), max = *GRAPH_SIZE.end()))]
    #[validate(range(within = "GRAPH_SIZE"))]
    size: f64,
    #[schemars(range(min = *GRAPH_EXTENT.start(), max = *GRAPH_EXTENT.end()))]
    #[validate(range(within = "GRAPH_EXTENT"))]
    x: f64,
    #[schemars(range(min = *GRAPH_EXTENT.start(), max = *GRAPH_EXTENT.end()))]
    #[validate(range(within = "GRAPH_EXTENT"))]
    y: f64,
}
/// Basemap and view of the globe.
#[derive(Deserialize, JsonSchema, Validate)]
struct Globe {
    layer: Option<String>,
    #[validate(nested)]
    view: Option<GlobeView>,
}
/// Where the camera of the globe is and how it is turned, in degrees and metres.
#[derive(Deserialize, JsonSchema, Validate)]
struct GlobeView {
    #[schemars(range(min = -360.0, max = 360.0))]
    #[validate(angle)]
    heading: f64,
    #[validate(range(min = 1.0, max = 1e9))]
    height: f64,
    #[schemars(range(min = -90.0, max = 90.0))]
    #[validate(latitude)]
    latitude: f64,
    #[schemars(range(min = -180.0, max = 180.0))]
    #[validate(longitude)]
    longitude: f64,
    #[schemars(extend("enum" = GLOBE_MODES))]
    #[validate(custom(function = "is_globe_mode"))]
    mode: String,
    #[schemars(range(min = -360.0, max = 360.0))]
    #[validate(angle)]
    pitch: f64,
    #[schemars(range(min = -360.0, max = 360.0))]
    #[validate(angle)]
    roll: f64,
}
/// View of a graph.
#[derive(Deserialize, JsonSchema, Validate)]
struct Graph {
    #[validate(nested)]
    camera: Camera,
    #[validate(nested)]
    nodes: Vec<GraphNode>,
    #[validate(range(min = 1, max = 3))]
    version: u8,
}
/// Where a node of a graph is.
#[derive(Deserialize, JsonSchema, Validate)]
struct GraphNode {
    id: String,
    #[schemars(range(min = *GRAPH_EXTENT.start(), max = *GRAPH_EXTENT.end()))]
    #[validate(range(within = "GRAPH_EXTENT"))]
    x: f64,
    #[schemars(range(min = *GRAPH_EXTENT.start(), max = *GRAPH_EXTENT.end()))]
    #[validate(range(within = "GRAPH_EXTENT"))]
    y: f64,
}
/// Recent bucket inputs.
#[derive(Default, Deserialize, JsonSchema)]
#[serde(default)]
struct History {
    refs: Vec<String>,
    repositories: Vec<String>,
}
/// Everything that the workspace keeps in local storage. Only its [`JsonSchema`] is of use, which follows [`STORED_VALUES`].
pub struct LocalStorage;
/// Something that Oakley noted for later chats.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Note {
    /// Number that names the note.
    pub id: u32,
    /// Local date of saving, as `YYYY-MM-DD`.
    pub saved: String,
    /// What it says, which is neither blank nor longer than a note may be.
    #[schemars(regex(pattern = r"\S"))]
    #[validate(nonempty, length(max = "NOTE_LIMIT"))]
    pub text: String,
}
/// Bookmarked plan, or one of its phases.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct PlanningBookmark {
    phase: Option<String>,
    plan: String,
}
/// What is saved for one Settings section of a page.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(default)]
pub struct SavedSection {
    /// Whether the section is open, when that differs from how it starts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    /// Values that differ from their defaults, by setting name.
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub values: Map<String, Value>,
}
/// Settings that one browser exports and another imports. [`Validate`] says whether a file can be imported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsFile {
    is_too_long: bool,
    root: Map<String, Value>,
}
/// What a stored value may be.
enum Shape {
    /// One of these texts, stored as is.
    Choice(&'static [&'static str]),
    /// Tiles of the Portfolio dashboard.
    Dashboard,
    /// `true` or `false`.
    Flag,
    /// Object of `true` and `false` values.
    Flags,
    /// Basemap and view of the globe.
    Globe,
    /// View of a graph.
    Graph,
    /// Recent bucket inputs.
    History,
    /// Notes for later chats.
    Notes,
    /// Bookmarked plans and phases.
    PlanningBookmarks,
    /// Bookmarked research activities.
    PortfolioBookmarks,
    /// Settings section of every page.
    Sections,
    /// Object of texts up to this many bytes, in which these names have one of their listed values.
    Texts(usize, &'static [(&'static str, &'static [&'static str])]),
    /// Workspace data, which the workspace checks when it reads it.
    Unchecked,
}
/// Why a stored value is not used.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum StorageProblem {
    /// The text is not JSON.
    #[error("is not JSON")]
    NotJson,
    /// The value is longer than the workspace reads.
    #[error("is longer than ACORN reads")]
    TooLong,
    /// No part of this version uses the key.
    #[error("is not a value that this version uses")]
    Unknown,
    /// The value is not one that this version reads.
    #[error("is not one that this version reads")]
    Unreadable,
}
/// Value under one local storage key.
pub struct StoredValue {
    /// Local storage key.
    pub key: &'static str,
    shape: Shape,
}
impl JsonSchema for LocalStorage {
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        let schemas = STORED_VALUES
            .iter()
            .map(|stored| (stored.key.to_owned(), stored.shape.schema(generator).to_value()));
        let properties: Map<String, Value> = schemas.collect();
        let names: Vec<&str> = STORED_VALUES.iter().map(|stored| stored.key).chain(keys::EARLIER).collect();
        json_schema!({
            "description": "What the ACORN browser workspace keeps in local storage, by key. Local storage holds text: a value that is a \
                            string here is stored as is, and any other value as JSON. Limits on the length of that text are not included.",
            "type": "object",
            "properties": properties,
            "propertyNames": { "anyOf": [{ "enum": names }, { "not": { "pattern": r"^acorn\." } }] },
        })
    }
    fn schema_name() -> Cow<'static, str> {
        "LocalStorage".into()
    }
}
impl SettingsFile {
    /// Every value in the file by namespace and name, with its storage rules when this version knows it. There are none in a
    /// file that is not a settings file of this version.
    fn entries(&self) -> impl Iterator<Item = (String, Option<&'static StoredValue>, &Value)> {
        let is_group = |name: &str| self.header().is_ok() && !matches!(name, "format" | "version");
        let groups = self.root.iter().filter(move |(name, _)| is_group(name));
        groups.flat_map(|(namespace, group)| {
            let named = group
                .as_object()
                .map(|group| group.iter().map(|(name, value)| (name.as_str(), value)).collect());
            let values: Vec<_> = named.unwrap_or_else(|| Vec::from([("", group)]));
            values.into_iter().map(move |(name, value)| {
                let known = StoredValue::choices().find(|stored| stored.path() == (namespace.as_str(), name));
                (format!("{namespace}.{name}").trim_end_matches('.').to_owned(), known, value)
            })
        })
    }
    /// Whether this is a settings file that this version reads, whatever its values are.
    fn header(&self) -> Result<(), ValidationError> {
        let is_settings = self.root.get("format").and_then(Value::as_str) == Some(SETTINGS_FILE_FORMAT);
        let version = self.root.get("version").and_then(Value::as_u64).filter(|_| is_settings);
        match version {
            | _ if self.is_too_long => Err(ValidationError::new("settings-size").with_message("This settings file is larger than 256 KiB.")),
            | Some(SETTINGS_FILE_VERSION) => Ok(()),
            | Some(version) if version > SETTINGS_FILE_VERSION => {
                Err(ValidationError::new("settings-version").with_message("This settings file comes from a newer version of ACORN."))
            }
            | _ => Err(ValidationError::new("settings-format").with_message("This is not an ACORN settings file.")),
        }
    }
    /// A file with `values`, given as local storage keeps them.
    pub fn new(values: &BTreeMap<&'static str, String>) -> Self {
        let header = [
            ("format".to_owned(), SETTINGS_FILE_FORMAT.into()),
            ("version".to_owned(), SETTINGS_FILE_VERSION.into()),
        ];
        let mut groups = BTreeMap::<&str, Map<String, Value>>::new();
        StoredValue::choices().for_each(|stored| {
            if let Some(raw) = values.get(stored.key) {
                let (namespace, name) = stored.path();
                groups.entry(namespace).or_default().insert(name.to_owned(), stored.value(raw));
            }
        });
        let objects = groups.into_iter().map(|(namespace, group)| (namespace.to_owned(), Value::Object(group)));
        Self {
            is_too_long: false,
            root: header.into_iter().chain(objects).collect(),
        }
    }
    /// The file with this text, which can be anything: [`Validate::validate`] says whether it can be imported.
    pub fn read(text: &str) -> Self {
        Self {
            is_too_long: text.len() > SETTINGS_FILE_LIMIT,
            root: serde_json::from_str(text).unwrap_or_default(),
        }
    }
    /// Text of the file, with each value under its namespace.
    pub fn to_text(&self) -> String {
        format!("{:#}\n", Value::Object(self.root.clone()))
    }
    /// Namespace and name of each value that this version does not know. Importing leaves them out.
    pub fn unknown(&self) -> Vec<String> {
        let unknown = self.entries().filter(|(_, known, _)| known.is_none());
        unknown.map(|(path, _, _)| path).collect()
    }
    /// Usable values by storage key, as local storage keeps them and without searches.
    pub fn values(&self) -> BTreeMap<&'static str, String> {
        let known = self.entries().filter_map(|(_, known, value)| known.map(|stored| (stored, value)));
        known
            .filter_map(|(stored, value)| stored.accept(value).ok().map(|raw| (stored.key, raw)))
            .collect()
    }
}
impl Validate for SettingsFile {
    /// Report every value that cannot be used, under its namespace and name. One is enough to make the file unusable. A value
    /// that this version does not know is no failure; [`SettingsFile::unknown`] lists those.
    fn validate(&self) -> Result<(), ValidationReport> {
        let header = self.header().err().map(|error| error.into_report("")).unwrap_or_default();
        let refused = self
            .entries()
            .filter_map(|(path, known, value)| known.and_then(|stored| stored.accept(value).err().map(|problem| (path, stored, problem))));
        refused
            .fold(header, |mut report, (path, stored, problem)| {
                let (namespace, name) = stored.path();
                let message = format!("ACORN cannot use the value of “{name}” under “{namespace}” in this file, because it {problem}.");
                report.add(path, ValidationError::new("settings-value").with_message(message));
                report
            })
            .finish()
    }
}
impl Shape {
    /// Whether the workspace can use `value`, whatever its length.
    fn is_readable(&self, value: &Value) -> bool {
        // A name without a list can have any text.
        let is_listed = |listed: &[(&str, &[&str])], name: &str, text: &str| {
            let mut lists = listed.iter().filter(|(listed, _)| *listed == name);
            lists.all(|(_, choices)| choices.contains(&text))
        };
        match self {
            | Self::Choice(choices) => value.as_str().is_some_and(|choice| choices.contains(&choice)),
            | Self::Dashboard => {
                let is_known = matches!(value.get("schema").and_then(Value::as_u64), Some(1 | 2));
                is_known && value.pointer("/pages/portfolio").is_some()
            }
            | Self::Flag => value.is_boolean(),
            | Self::Flags => all(value, |_, flag| flag.is_boolean()),
            | Self::Globe => parsed::<Globe>(value).is_some_and(|globe| globe.validate().is_ok()),
            | Self::Graph => parsed::<Graph>(value).is_some_and(|graph| graph.validate().is_ok()),
            | Self::History => parsed::<History>(value).is_some(),
            | Self::Notes => parsed::<Vec<Note>>(value).is_some_and(|notes| notes.len() <= NOTE_COUNT && notes.validate().is_ok()),
            | Self::PlanningBookmarks => parsed::<Vec<PlanningBookmark>>(value).is_some(),
            | Self::PortfolioBookmarks => parsed::<Vec<ActivityBookmark>>(value).is_some(),
            | Self::Sections => sections(value).is_some(),
            | Self::Texts(_, listed) => all(value, |name, text| text.as_str().is_some_and(|text| is_listed(listed, name, text))),
            | Self::Unchecked => true,
        }
    }
    /// Whether `text` is longer than the workspace reads. Scripts count characters as UTF-16 does, and Rust counts bytes.
    fn is_too_long(&self, text: &str) -> bool {
        let is_over = |limit: usize| text.encode_utf16().count() > limit;
        match self {
            | Self::Dashboard => is_over(DASHBOARD_LIMIT),
            | Self::Flags => is_over(TEXT_LIMIT),
            | Self::Graph => is_over(GRAPH_LIMIT),
            | Self::Notes => text.len() > NOTES_LIMIT,
            | Self::PlanningBookmarks | Self::PortfolioBookmarks => text.len() > BOOKMARKS_LIMIT,
            | Self::Sections => text.len() > SECTIONS_LIMIT,
            | Self::Texts(limit, _) => text.len() > *limit,
            | Self::Choice(_) | Self::Flag | Self::Globe | Self::History | Self::Unchecked => false,
        }
    }
    /// Schema of the values that [`Self::is_readable`] accepts.
    fn schema(&self, generator: &mut SchemaGenerator) -> Schema {
        match self {
            | Self::Choice(choices) => json_schema!({ "type": "string", "enum": choices }),
            | Self::Dashboard => {
                let pages = json!({ "type": "object", "required": ["portfolio"] });
                let version = json!({ "type": "integer", "enum": [1, 2] });
                json_schema!({
                    "description": "Tiles of the Portfolio dashboard.",
                    "type": "object",
                    "properties": { "pages": pages, "schema": version },
                    "required": ["pages", "schema"],
                })
            }
            | Self::Flag => json_schema!({ "type": "boolean" }),
            | Self::Flags => json_schema!({ "type": "object", "additionalProperties": { "type": "boolean" } }),
            | Self::Globe => generator.subschema_for::<Globe>(),
            | Self::Graph => generator.subschema_for::<Graph>(),
            | Self::History => generator.subschema_for::<History>(),
            | Self::Notes => json_schema!({ "type": "array", "items": generator.subschema_for::<Note>(), "maxItems": NOTE_COUNT }),
            | Self::PlanningBookmarks => generator.subschema_for::<Vec<PlanningBookmark>>(),
            | Self::PortfolioBookmarks => generator.subschema_for::<Vec<ActivityBookmark>>(),
            | Self::Sections => generator.subschema_for::<SavedSections>(),
            | Self::Texts(_, listed) => {
                let named = listed.iter().map(|(name, choices)| ((*name).to_owned(), json!({ "enum": choices })));
                let properties: Map<String, Value> = named.collect();
                json_schema!({ "type": "object", "properties": properties, "additionalProperties": { "type": "string" } })
            }
            | Self::Unchecked => json_schema!({ "description": "Workspace data, which the workspace checks when it reads it." }),
        }
    }
}
impl StoredValue {
    /// Text to store for `value`. Searches are left out of page settings.
    pub fn accept(&self, value: &Value) -> Result<String, StorageProblem> {
        let text = match (&self.shape, value) {
            | (Shape::Sections, _) => sections(value).and_then(|sections| serde_json::to_string(&sections).ok()),
            | (_, Value::String(text)) => self.shape.is_readable(value).then(|| text.clone()),
            | _ => self.shape.is_readable(value).then(|| value.to_string()),
        };
        match text {
            | Some(text) if self.shape.is_too_long(&text) => Err(StorageProblem::TooLong),
            | Some(text) => Ok(text),
            | None => Err(StorageProblem::Unreadable),
        }
    }
    /// Whether the workspace can use `raw`, the text stored under this key.
    pub fn check(&self, raw: &str) -> Result<(), StorageProblem> {
        let value = match self.shape {
            | Shape::Choice(_) | Shape::Unchecked => Some(raw.into()),
            | _ => serde_json::from_str::<Value>(raw).ok(),
        };
        match value {
            | _ if self.shape.is_too_long(raw) => Err(StorageProblem::TooLong),
            | Some(value) if self.shape.is_readable(&value) => Ok(()),
            | Some(_) => Err(StorageProblem::Unreadable),
            | None => Err(StorageProblem::NotJson),
        }
    }
    /// Values that a settings file holds: what people chose, and nothing that comes from their files.
    pub fn choices() -> impl Iterator<Item = &'static Self> {
        STORED_VALUES.iter().filter(|stored| {
            let (namespace, _) = stored.path();
            matches!(namespace, "appearance" | "layout" | "settings" | "state") && stored.key != keys::STATE_DEBUG_LOG_OPEN
        })
    }
    const fn new(key: &'static str, shape: Shape) -> Self {
        Self { key, shape }
    }
    /// Namespace and name in the key.
    pub fn path(&self) -> (&'static str, &'static str) {
        self.key.trim_start_matches(keys::PREFIX).split_once('.').unwrap_or_default()
    }
    /// The stored text `raw` as a JSON value.
    pub fn value(&self, raw: &str) -> Value {
        match self.shape {
            | Shape::Choice(_) => raw.into(),
            | _ => serde_json::from_str(raw).unwrap_or_default(),
        }
    }
}
/// Whether `value` is an object whose names and values all pass `test`.
fn all(value: &Value, test: impl Fn(&str, &Value) -> bool) -> bool {
    value
        .as_object()
        .is_some_and(|values| values.iter().all(|(name, value)| test(name, value)))
}
fn is_globe_mode(value: &str) -> Result<(), ValidationError> {
    GLOBE_MODES
        .contains(&value)
        .then_some(())
        .ok_or_else(|| ValidationError::new("mode").with_message("Provide 2d, 3d or columbus"))
}
fn parsed<T: DeserializeOwned>(value: &Value) -> Option<T> {
    serde_json::from_value(value.clone()).ok()
}
/// The keys among `keys` whose value ACORN cannot use, with the reason. `read` gives the text stored under a key.
///
/// What a value holds is never part of the result, because it can be private.
pub fn problems(keys: impl Iterator<Item = String>, read: impl Fn(&str) -> Option<String>) -> Vec<(String, StorageProblem)> {
    let ours = keys.filter(|key| key.starts_with("acorn.") && !keys::EARLIER.contains(&key.as_str()));
    let checked = ours.filter_map(|key| {
        let problem = match STORED_VALUES.iter().find(|stored| stored.key == key) {
            // Workspace data can be megabytes long, so it is not read for nothing.
            | Some(StoredValue { shape: Shape::Unchecked, .. }) => None,
            | Some(stored) => read(&key).and_then(|raw| stored.check(&raw).err()),
            | None => Some(StorageProblem::Unknown),
        };
        problem.map(|problem| (key, problem))
    });
    checked.collect()
}
/// Page settings in `value` without searches, or `None` when they have another form or one of them is too long.
fn sections(value: &Value) -> Option<SavedSections> {
    parsed::<SavedSections>(value).map(without_searches).filter(|sections| {
        let mut values = sections.values().flat_map(|saved| saved.values.values());
        values.all(|value| value.to_string().len() <= VALUE_LIMIT)
    })
}
/// `sections` without what people searched for, and without a section that then has nothing left to save.
pub fn without_searches(sections: SavedSections) -> SavedSections {
    let kept = sections.into_iter().map(|(id, mut saved)| {
        saved.values.retain(|name, _| !SEARCH_VALUES.contains(&name.as_str()));
        (id, saved)
    });
    kept.filter(|(_, saved)| *saved != SavedSection::default()).collect()
}
#[cfg(test)]
mod tests;
