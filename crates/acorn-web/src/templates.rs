//! Bundled, editable RADS starter projects.
use crate::session::SuppliedFile;
use acorn_core::util::MimeType;
use rust_embed::Embed;
use serde::Deserialize;
use std::sync::LazyLock;

/// Picker group order when the search box is empty. Name sort applies inside a group.
pub const GROUP_ORDER: [&str; 5] = ["General", "Minimal", "Remote sensing and drones", "KBase", "University collaboration"];
/// Available project starters, loaded from the bundled catalog asset.
pub static TEMPLATES: LazyLock<Vec<Template>> = LazyLock::new(|| {
    let entries: Vec<CatalogEntry> = match serde_json::from_str(include_str!("../assets/templates/catalog.json")) {
        | Ok(entries) => entries,
        | Err(error) => {
            tracing::error!(%error, "Bundled template catalog is invalid");
            Vec::new()
        }
    };
    entries
        .into_iter()
        .filter_map(|entry| {
            let files = load_files(entry.files);
            let yaml_files = load_files(entry.yaml_files);
            let images = load_files(entry.images);
            if files.is_none() || yaml_files.is_none() || images.is_none() {
                tracing::error!(template = entry.id, "Bundled template file is unavailable or is not UTF-8");
            }
            files.zip(yaml_files).zip(images).map(|((files, yaml_files), images)| Template {
                id: entry.id,
                group: if entry.group.is_empty() { "General".to_string() } else { entry.group },
                recommended: entry.recommended,
                title: entry.title,
                description: entry.description,
                includes: entry.includes,
                replace: entry.replace,
                files,
                yaml_files,
                images,
            })
        })
        .collect()
});
#[derive(Deserialize)]
struct CatalogEntry {
    id: String,
    #[serde(default)]
    group: String,
    #[serde(default)]
    recommended: bool,
    title: String,
    description: String,
    includes: String,
    replace: String,
    files: Vec<CatalogFile>,
    yaml_files: Vec<CatalogFile>,
    #[serde(default)]
    images: Vec<CatalogFile>,
}
#[derive(Deserialize)]
struct CatalogFile {
    path: String,
    asset: String,
}
/// One locally bundled RADS project starter.
pub struct Template {
    /// Stable identifier used in template links.
    pub id: String,
    /// Picker group. Empty catalog values become `General`.
    pub group: String,
    /// Whether the picker pins this starter first in its group.
    pub recommended: bool,
    /// Catalog heading.
    pub title: String,
    /// Short catalog description.
    pub description: String,
    /// Fields included in the starter.
    pub includes: String,
    /// Fictional details to replace before publishing.
    pub replace: String,
    /// Relative paths and UTF-8 content, in display order.
    pub files: Vec<SuppliedFile>,
    /// YAML equivalents of the JSON starter files.
    pub yaml_files: Vec<SuppliedFile>,
    /// Shared placeholder images copied beside either format. Not research activities.
    pub images: Vec<SuppliedFile>,
}
#[derive(Embed)]
#[folder = "assets/templates/"]
struct TemplateAssets;
impl Template {
    /// Return the bundled files for the selected format.
    pub fn files_for(&self, format: &MimeType) -> &[SuppliedFile] {
        if *format == MimeType::Yaml {
            &self.yaml_files
        } else {
            &self.files
        }
    }
    /// Icon name for this starter's picker group; unknown groups use the generic file icon.
    pub fn icon(&self) -> &'static str {
        match self.group.as_str() {
            | "KBase" => "database",
            | "Minimal" => "list",
            | "Remote sensing and drones" => "globe",
            | "University collaboration" => "building",
            | _ => "file",
        }
    }
    /// Records for `format`, then the shared images. Images are not validated as activities.
    pub fn project_files(&self, format: &MimeType) -> Vec<SuppliedFile> {
        self.files_for(format).iter().chain(&self.images).cloned().collect()
    }
}
fn load_files(files: Vec<CatalogFile>) -> Option<Vec<SuppliedFile>> {
    files
        .into_iter()
        .map(|file| {
            TemplateAssets::get(&file.asset)
                .and_then(|asset| String::from_utf8(asset.data.into_owned()).ok())
                .map(|content| SuppliedFile {
                    path: file.path,
                    content: content.into(),
                })
        })
        .collect()
}
/// Find a project starter by its stable identifier.
pub fn find(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
}
