//! Bundled, editable RADS starter projects.
use crate::session::{SuppliedFile, Workspace};
use crate::util::constants::session::FILE_COUNT;
use acorn_core::util::MimeType;
use alloc::collections::BTreeMap;
use core::iter::once;
use rust_embed::Embed;
use serde::Deserialize;
use serde_json::Value;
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
    /// Add this project to `workspace` in `folder`, as a local source named after the template, beside the loaded sources, and select its first record.
    ///
    /// `folder` comes from [`Self::free_folder`] and `validations` holds results for [`Self::records`] in it, both under workspace paths.
    /// Loaded files, buckets, names and validation results are unchanged; a folder that was taken since is refused.
    pub fn add_to(&self, workspace: &Workspace, format: &MimeType, folder: &str, validations: BTreeMap<String, Value>) -> Result<Workspace, String> {
        let records = self.records(format, folder);
        let selected = records.first().map(|file| file.path.clone());
        let images = self.images.iter().map(|file| SuppliedFile {
            path: self.path_in(folder, &file.path),
            content: file.content.clone(),
        });
        let scope = format!("{folder}/");
        let inside = |file: SuppliedFile| SuppliedFile {
            path: file.path.strip_prefix(&scope).unwrap_or(&file.path).to_owned(),
            content: file.content,
        };
        let files = records.into_iter().chain(images).map(inside).collect();
        workspace.with_folder(folder, files).map(|added| {
            let mut named = added.with_default_name(folder, &self.title);
            named.validations.extend(validations);
            named.selected = selected;
            named
        })
    }
    /// Return the bundled files for the selected format.
    pub fn files_for(&self, format: &MimeType) -> &[SuppliedFile] {
        if *format == MimeType::Yaml {
            &self.yaml_files
        } else {
            &self.files
        }
    }
    /// The template's folder, or the first free `-2`, `-3`, … copy of it when `workspace` already uses that folder.
    pub fn free_folder(&self, workspace: &Workspace) -> String {
        let taken = |folder: &String| {
            let scope = format!("{folder}/");
            workspace.buckets.contains_key(folder) || workspace.files.iter().any(|file| file.path.starts_with(&scope))
        };
        once(self.id.clone())
            .chain((2..=FILE_COUNT.saturating_add(2)).map(|number| format!("{}-{number}", self.id)))
            .find(|folder| !taken(folder))
            .unwrap_or_else(|| self.id.clone())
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
    /// Metadata identifiers of the template's records.
    fn identifiers(&self) -> Vec<String> {
        let records = self.files.iter().filter_map(|file| serde_json::from_str::<Value>(&file.content).ok());
        records
            .filter_map(|record| record.pointer("/meta/identifier").and_then(Value::as_str).map(str::to_owned))
            .collect()
    }
    /// Workspace path of the template's file `path` once the project is held in `folder`.
    fn path_in(&self, folder: &str, path: &str) -> String {
        format!("{folder}/{}", self.relative(path))
    }
    /// Records for `format`, then the shared images. Images are not validated as activities.
    pub fn project_files(&self, format: &MimeType) -> Vec<SuppliedFile> {
        self.files_for(format).iter().chain(&self.images).cloned().collect()
    }
    /// Records for `format` as they are held in `folder`, under workspace paths.
    ///
    /// In a numbered folder their identifiers get the same number, because records that share an identifier are one project.
    pub fn records(&self, format: &MimeType, folder: &str) -> Vec<SuppliedFile> {
        let number = folder.strip_prefix(&self.id).unwrap_or_default();
        let names = self.identifiers();
        let records = self.files_for(format).iter().map(|file| SuppliedFile {
            path: self.path_in(folder, &file.path),
            content: match number {
                | "" => file.content.clone(),
                | _ => numbered(&file.content, &names, number).into(),
            },
        });
        records.collect()
    }
    /// A template path without the template's own folder.
    fn relative<'path>(&self, path: &'path str) -> &'path str {
        path.strip_prefix(&self.id).and_then(|rest| rest.strip_prefix('/')).unwrap_or(path)
    }
}
/// Find a project starter by its stable identifier.
pub fn find(id: &str) -> Option<&'static Template> {
    TEMPLATES.iter().find(|template| template.id == id)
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
/// Record text with `number` after every value that is one of the identifiers `names`, so records of a copy still refer to each other.
///
/// Bundled records hold one value to a line, in JSON or YAML.
fn numbered(content: &str, names: &[String], number: &str) -> String {
    let lines = content.split_inclusive('\n').map(|line| {
        let (field, value) = line.split_at(line.rfind(": ").map_or(0, |index| index.saturating_add(2)));
        let name = value.trim_end().trim_end_matches(',').trim_matches('"');
        match names.iter().any(|known| known == name) {
            | true => format!("{field}{}", value.replacen(name, &format!("{name}{number}"), 1)),
            | false => line.to_owned(),
        }
    });
    lines.collect()
}
