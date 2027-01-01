//! Find, read, validate, add, rename, download and delete loaded files.
use super::{clipped_around, clipped_json, json_size, Capability, CapabilityName, Listing, Outcome, Unsaved, Workbench};
use crate::sample;
use crate::script;
use crate::source_naming::added_folder;
use crate::ui::validate_files;
use acorn_core::util::MimeType;
use acorn_web::session::SuppliedFile;
use acorn_web::util::constants::assistant::{LIST_LIMIT, MATCH_LIMIT, MATCH_WIDTH, READ_LIMIT, READ_LINES};
use dioxus::prelude::*;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) const CAPABILITIES: &[Listing] = &[
    Listing::of::<CreateFile>(),
    Listing::of::<DeleteFile>(),
    Listing::of::<DownloadFile>(),
    Listing::of::<ListFiles>(),
    Listing::of::<LoadSample>(),
    Listing::of::<ReadFile>(),
    Listing::of::<RenameFile>(),
    Listing::of::<SearchFiles>(),
    Listing::of::<ValidateFile>(),
];
/// Add a new file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct CreateFile {
    /// All of the file's text.
    content: String,
    /// File name. For a research activity, use a project folder and `index.json`, such as `my-project/index.json`.
    name: String,
}
/// Delete a loaded file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeleteFile {
    /// Workspace path of the file.
    path: String,
}
/// Save a loaded file to the person's downloads.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DownloadFile {
    /// Workspace path of the file.
    path: String,
}
/// List loaded files.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ListFiles {
    /// List only files whose path contains this text. Leave it out to list every file.
    contains: Option<String>,
    /// Number of files to skip, for reading a long list in parts.
    #[serde(default)]
    skip: usize,
}
/// Load the sample portfolio.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct LoadSample {}
/// Read a loaded file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ReadFile {
    /// Number of the first character to read in that line, to go on inside a very long line.
    first_character: Option<usize>,
    /// Number of the first line to read. The first line of the file is 1.
    first_line: Option<usize>,
    /// Workspace path of the file.
    path: String,
}
/// Rename a loaded file.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RenameFile {
    /// New name without the folder and the extension, which do not change.
    name: String,
    /// Workspace path of the file.
    path: String,
}
/// Search the text of the loaded files.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct SearchFiles {
    /// Text to find. Letter case does not matter.
    query: String,
    /// Search only files whose path contains this text.
    path_contains: Option<String>,
}
/// Validate a research activity.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ValidateFile {
    /// Workspace path of the file.
    path: String,
}
impl Capability for CreateFile {
    const DESCRIPTION: &'static str = "Add a new file to the workspace and select it. If a loaded file already has the name, the new file gets a number and the loaded file stays. Validate a new research activity afterwards so that it appears in the portfolio.";
    const NAME: CapabilityName = CapabilityName::CreateFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let folder = added_folder().await;
        let file = SuppliedFile {
            path: self.name,
            content: self.content.into(),
        };
        let (mut session, mut workspace) = (bench.session, bench.workspace);
        let added = workspace.peek().with_local_file(file, &folder);
        added.map(|next| {
            let path = next.selected.clone().unwrap_or_default();
            session.set(next.content());
            workspace.set(next);
            Outcome::from(format!("Created {path}."))
        })
    }
    fn summary(&self) -> String {
        format!("Create {}", self.name)
    }
}
impl Capability for DeleteFile {
    const DESCRIPTION: &'static str = "Delete a loaded file from the workspace. The person is asked first because ACORN may have the only copy.";
    const NAME: CapabilityName = CapabilityName::DeleteFile;
    fn question(&self, bench: &Workbench) -> Option<String> {
        let exists = bench.file(&self.path).is_ok();
        exists.then(|| format!("Delete {}? You cannot undo this, and ACORN may have the only copy.", self.path))
    }
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).map(|file| {
            bench.delete_file(&file.path);
            Outcome::from(format!("Deleted {}.", file.path))
        })
    }
    fn summary(&self) -> String {
        format!("Delete {}", self.path)
    }
}
impl Capability for DownloadFile {
    const DESCRIPTION: &'static str = "Save a copy of a loaded file to the person's downloads. Use it only when the person asks for a download.";
    const NAME: CapabilityName = CapabilityName::DownloadFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).and_then(|file| {
            let kind = MimeType::from(file.path.as_str());
            let name = file.path.rsplit('/').next().unwrap_or(&file.path);
            if kind.is_media() {
                Err("Images and PDFs can only be downloaded from the details drawer.".into())
            } else {
                script::download_file(&file.content, name, &kind.to_string());
                Ok(Outcome::from(format!("The download of {name} has started.")))
            }
        })
    }
    fn summary(&self) -> String {
        format!("Download {}", self.path)
    }
}
impl Capability for ListFiles {
    const DESCRIPTION: &'static str =
        "List the loaded files. Each entry has the path, the size in bytes, and whether the file is validated or has unsaved changes.";
    const NAME: CapabilityName = CapabilityName::ListFiles;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let workspace = bench.workspace.peek();
        let drafts = bench.sessions.drafts();
        let wanted = self.contains.unwrap_or_default();
        let found: Vec<&SuppliedFile> = workspace.files.iter().filter(|file| file.path.contains(&wanted)).collect();
        let shown = found.iter().skip(self.skip).take(LIST_LIMIT).map(|file| {
            json!({
                "path": file.path,
                "bytes": file.content.len(),
                "validated": workspace.is_validated(&file.path),
                "unsaved": drafts.contains_key(&file.path),
            })
        });
        let files: Vec<Value> = shown.collect();
        Ok(Outcome::from(json!({"total": found.len(), "skipped": self.skip, "files": files})))
    }
    fn summary(&self) -> String {
        "List files".into()
    }
}
impl Capability for LoadSample {
    const DESCRIPTION: &'static str =
        "Add ACORN's sample portfolio and plans to the loaded files. Use it when the person has no data and wants to try something.";
    const NAME: CapabilityName = CapabilityName::LoadSample;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let (mut session, mut workspace) = (bench.session, bench.workspace);
        let results = validate_files(sample::activity_files()).await;
        let added = sample::add_to(&workspace.peek());
        added.map(|loaded| {
            let next = results
                .into_iter()
                .filter_map(|(path, result)| result.ok().map(|value| (path, value)))
                .fold(loaded, |mut filled, (path, value)| {
                    filled.validations.insert(path, value);
                    filled
                });
            session.set(next.content());
            workspace.set(next);
            Outcome::from("The sample data is loaded.")
        })
    }
    fn summary(&self) -> String {
        "Load the sample data".into()
    }
}
impl Capability for ReadFile {
    const DESCRIPTION: &'static str =
        "Read the text of a loaded file, including its unsaved changes. A long file comes in parts, and the last line of a part says how to get the next one.";
    const NAME: CapabilityName = CapabilityName::ReadFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench.file(&self.path).and_then(|file| {
            let unsaved = bench.unsaved(&file);
            let state = match unsaved {
                | Unsaved::Absent => "",
                | Unsaved::Current(_) => ", with unsaved changes",
                | Unsaved::Outdated => ", without the unsaved changes that were made from an earlier version of the file",
            };
            let text = unsaved.or(&file.content);
            let start = (self.first_line.unwrap_or(1).max(1), self.first_character.unwrap_or(1).max(1));
            if MimeType::from(file.path.as_str()).is_media() {
                Err(format!("{} is an image or a PDF, which cannot be read as text.", file.path))
            } else {
                Ok(Outcome::from(excerpt(&text, start, state)))
            }
        })
    }
    fn summary(&self) -> String {
        format!("Read {}", self.path)
    }
}
impl Capability for RenameFile {
    const DESCRIPTION: &'static str =
        "Rename a loaded file within its folder. The person is asked first. Other files that mention the old name are not updated.";
    const NAME: CapabilityName = CapabilityName::RenameFile;
    fn question(&self, bench: &Workbench) -> Option<String> {
        let exists = bench.file(&self.path).is_ok();
        exists.then(|| {
            format!(
                "Rename {} to {}? Other files that mention the old name are not updated.",
                self.path, self.name
            )
        })
    }
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        bench
            .rename_file(&self.path, &self.name)
            .map(|path| Outcome::from(format!("The file is now {path}.")))
    }
    fn summary(&self) -> String {
        format!("Rename {}", self.path)
    }
}
impl Capability for SearchFiles {
    const DESCRIPTION: &'static str = "Search the paths and the text of all loaded files, without images, PDFs and unsaved changes. A match has the path and, when the text matched, the line number and the part of the line around the first match.";
    const NAME: CapabilityName = CapabilityName::SearchFiles;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        let workspace = bench.workspace.peek();
        let query = self.query.to_lowercase();
        let scope = self.path_contains.unwrap_or_default();
        let files = workspace
            .files
            .iter()
            .filter(|file| file.path.contains(&scope) && !MimeType::from(file.path.as_str()).is_media());
        let matches: Vec<Value> = files
            .flat_map(|file| {
                let named = file.path.to_lowercase().contains(&query).then(|| json!({"path": file.path}));
                let lines = file
                    .content
                    .lines()
                    .enumerate()
                    .filter(|(_, line)| line.to_lowercase().contains(&query))
                    .map(
                        |(index, line)| json!({"path": file.path, "line": index.saturating_add(1), "text": clipped_around(line.trim(), &query, MATCH_WIDTH)}),
                    );
                named.into_iter().chain(lines).collect::<Vec<_>>()
            })
            .take(MATCH_LIMIT)
            .collect();
        match (query.trim().is_empty(), matches.len()) {
            | (true, _) => Err("The query is empty.".into()),
            | (false, count) => Ok(Outcome::from(json!({"matches": matches, "more_may_exist": count == MATCH_LIMIT}))),
        }
    }
    fn summary(&self) -> String {
        format!("Search for \"{}\"", self.query)
    }
}
impl Capability for ValidateFile {
    const DESCRIPTION: &'static str = "Validate a loaded research activity, as the person can on the Review page. The workspace shows the result, and a valid project appears in the portfolio and the graph. Unsaved changes are not checked.";
    const NAME: CapabilityName = CapabilityName::ValidateFile;
    async fn run(self, bench: Workbench) -> Result<Outcome, String> {
        match bench.file(&self.path) {
            | Ok(file) => {
                let content = file.content.clone();
                let mut workspace = bench.workspace;
                let results = validate_files(vec![file]).await;
                let result = results.into_iter().next().map(|(_, checked)| checked);
                result.unwrap_or_else(|| Err("The file could not be checked.".into())).map(|value| {
                    let next = workspace.peek().with_validation(&self.path, &content, value.clone());
                    workspace.set(next);
                    let diagnostics = value.get("diagnostics").cloned().unwrap_or_default();
                    Outcome::from(json!({"valid": value.get("valid"), "diagnostics": diagnostics}))
                })
            }
            | Err(why) => Err(why),
        }
    }
    fn summary(&self) -> String {
        format!("Validate {}", self.path)
    }
}
/// The part of `text` from a line and a character in it, both counted from 1, that fits [`READ_LIMIT`] and [`READ_LINES`].
///
/// It names the lines it holds and how to read on. A line that is too long comes in parts of its own.
pub(super) fn excerpt(text: &str, (line, character): (usize, usize), state: &str) -> String {
    let total = text.lines().count();
    let opening = text.lines().nth(line.saturating_sub(1)).unwrap_or_default();
    let skipped = character.saturating_sub(1);
    let start = opening.char_indices().nth(skipped).map_or(opening.len(), |(index, _)| index);
    let rest = opening.get(start..).unwrap_or_default();
    let lines: Vec<&str> = [rest]
        .into_iter()
        .chain(text.lines().skip(line))
        .take(READ_LINES)
        .scan(READ_LIMIT, |room, next| {
            let size: usize = next.chars().map(json_size).sum();
            let left = room.checked_sub(size.saturating_add(2));
            *room = left.unwrap_or_default();
            left.map(|_| next)
        })
        .collect();
    let last = line.saturating_add(lines.len()).saturating_sub(1);
    let from = if skipped > 0 {
        format!(" from character {character}")
    } else {
        String::new()
    };
    if line > total {
        format!("The file has {total} lines{state}, so there is no line {line}.")
    } else if lines.is_empty() {
        let kept = clipped_json(rest, READ_LIMIT);
        let next = character.saturating_add(kept.chars().count());
        let length = opening.chars().count();
        let end = next.saturating_sub(1);
        format!("Line {line} of {total}, characters {character}-{end} of {length}{state}:\n{kept}\n[For the next part, use first_line {line} and first_character {next}.]")
    } else {
        let more = if last < total {
            format!("\n[For the next part, use first_line {}.]", last.saturating_add(1))
        } else {
            String::new()
        };
        format!("Lines {line}-{last} of {total}{from}{state}:\n{}{more}", lines.join("\n"))
    }
}
