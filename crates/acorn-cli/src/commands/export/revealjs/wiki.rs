//! Plans and Epics loaded from a `.wiki` folder.
use acorn::io::{ApiResult, FromPath};
use acorn_core::util::MimeType;
use acorn_export::deck::{Content, Part, PlanSource, ProjectionOptions};
use acorn_host::fs::read_text_bounded;
use acorn_schema::planning::{Portfolio, WorkspaceFile};
use acorn_schema::util::constants::app::{MAX_PLANNING_DOCUMENT_BYTES, MAX_PLANNING_FILES, PLANNING_SKIP_DIRECTORIES};
use color_eyre::eyre::{eyre, Report};
use std::{
    fs::read_dir,
    path::{absolute, Path, PathBuf},
};

/// Folder name that holds plans.
const WIKI: &str = ".wiki";
/// A plan or Epic inside a `.wiki` folder.
pub(super) struct WikiPath {
    /// Folder that holds the `.wiki` folder.
    pub(super) base: PathBuf,
    /// File name for its presentation.
    pub(super) name: String,
    /// Plan path from the `.wiki` folder, with forward slashes.
    path: String,
}
impl WikiPath {
    /// Load the plan's whole wiki, so links, child plans and Epic estimates resolve, and project the plan.
    pub(super) fn content(&self) -> ApiResult<Content<Part>> {
        let root = self.base.join(WIKI);
        let selected = self.base.join(WIKI).join(&self.path);
        let size = selected.symlink_metadata().map(|found| (found.is_file(), found.len()));
        let checked = match size {
            | Ok((true, size)) if size > MAX_PLANNING_DOCUMENT_BYTES => {
                Err(eyre!("{} is over the {MAX_PLANNING_DOCUMENT_BYTES}-byte plan limit", selected.display()))
            }
            | Ok((true, _)) => Ok(()),
            | Ok((false, _)) => Err(eyre!("{} is not a regular file", selected.display())),
            | Err(why) => Err(eyre!("Read plan {} — {why}", selected.display())),
        };
        checked.and_then(|()| files(&root)).and_then(|paths| {
            let files: Vec<WorkspaceFile> = paths.iter().filter_map(|path| self.file(path)).collect();
            let portfolio = Portfolio::new(&files);
            let plan = portfolio.plans.iter().find(|plan| plan.path == self.path);
            plan.ok_or_else(|| eyre!("{} is not a plan or an Epic", selected.display()))
                .and_then(|plan| {
                    let owned = plan.assets.iter().filter(|asset| asset.kind == MimeType::Pikchr);
                    let limit = usize::try_from(MAX_PLANNING_DOCUMENT_BYTES).unwrap_or(usize::MAX);
                    let diagrams: Vec<(String, String)> = owned
                        .filter_map(|asset| {
                            read_text_bounded(root.join(&asset.path), limit)
                                .ok()
                                .map(|text| (asset.path.clone(), text))
                        })
                        .collect();
                    let source = PlanSource {
                        diagrams: &diagrams,
                        plan,
                        portfolio: &portfolio,
                    };
                    Content::planning(&source, &ProjectionOptions::default()).map_err(Report::from)
                })
        })
    }
    /// A parser input; only Markdown is read, and an oversized document keeps its size so the parser reports it.
    fn file(&self, path: &Path) -> Option<WorkspaceFile> {
        let markdown = MimeType::from_path(path).is_markdown();
        let limit = usize::try_from(MAX_PLANNING_DOCUMENT_BYTES).unwrap_or(usize::MAX);
        path.strip_prefix(&self.base).ok().map(|relative| WorkspaceFile {
            bucket: None,
            path: relative.to_string_lossy().replace('\\', "/"),
            size: path.metadata().map(|found| found.len()).unwrap_or_default(),
            text: markdown.then(|| read_text_bounded(path, limit).ok()).flatten(),
        })
    }
    /// Recognize a Markdown file, or a folder with an `index.md`, under a `.wiki` folder.
    pub(super) fn locate(path: &Path) -> Option<Self> {
        let path = absolute(path).ok().map(|path| if path.is_dir() { path.join("index.md") } else { path });
        path.filter(|path| MimeType::from_path(path).is_markdown()).and_then(|path| {
            let root = path
                .ancestors()
                .skip(1)
                .find(|folder| folder.file_name().is_some_and(|name| name == WIKI));
            root.and_then(|root| {
                let relative = path.strip_prefix(root).ok().map(|relative| relative.to_string_lossy().replace('\\', "/"));
                root.parent().zip(relative).map(|(base, relative)| {
                    let stem = relative
                        .strip_suffix("/index.md")
                        .or_else(|| relative.strip_suffix(".md"))
                        .unwrap_or(&relative);
                    Self {
                        base: base.to_path_buf(),
                        name: stem.replace('/', "-"),
                        path: relative.clone(),
                    }
                })
            })
        })
    }
}
/// Regular files under a wiki, in path order; links are not followed.
fn files(root: &Path) -> ApiResult<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    let mut result = Ok(());
    while let Some(folder) = folders.pop().filter(|_| result.is_ok()) {
        result = read_dir(&folder).map_err(Report::from).and_then(|entries| {
            entries.filter_map(Result::ok).for_each(|entry| {
                let skipped = PLANNING_SKIP_DIRECTORIES.iter().any(|name| entry.file_name() == *name);
                match entry.file_type() {
                    | Ok(kind) if kind.is_dir() && !skipped => folders.push(entry.path()),
                    | Ok(kind) if kind.is_file() => found.push(entry.path()),
                    | _ => {}
                }
            });
            match found.len() > MAX_PLANNING_FILES {
                | true => Err(eyre!("{} holds more than {MAX_PLANNING_FILES} files", root.display())),
                | false => Ok(()),
            }
        });
    }
    found.sort();
    result.map(|()| found)
}
