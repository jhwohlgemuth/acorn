//! Bounded supplied files and projections of explicitly validated activities.
use acorn_core::util::{MimeType, StringConversion};
use acorn_schema::bucket::{Bucket, BucketSourceIdentity, BucketSourceKind};
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::planning::projection::is_related;
use acorn_schema::planning::{wiki_root, Plan, Portfolio, PortfolioSummary, Source, WikiKey, WorkspaceFile};
use acorn_schema::util::constants::app::MAX_PLANNING_DOCUMENT_BYTES;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use data_encoding::BASE64;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum::IntoEnumIterator;

/// Maximum accepted files in a session.
pub const FILE_COUNT: usize = 10_000;
/// Largest accepted individual file, in source bytes.
pub const FILE_LIMIT: usize = 16 * 1024 * 1024;
/// Text-like extensions accepted as planning assets inside a `.wiki` directory; their content is only ever shown as text.
/// Human-readable workspace limits shared by loaders and error messages.
pub const LIMITS_LABEL: &str = "16 MiB per file · 10,000 files · 256 MiB stored total";
/// Total encoded content bytes accepted per session.
pub const TOTAL_LIMIT: usize = 256 * 1024 * 1024;
/// How much of each workspace file a planning projection reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileMode {
    /// Paths and sizes only; no file text is copied.
    Metadata,
    /// Paths, sizes, and the text of bounded `.wiki` Markdown documents.
    Read,
}
/// Planning portfolio derived from immutable workspace files; never stored or edited separately.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Planning {
    /// Plans, edges, ranking, source modes, and diagnostics.
    pub portfolio: Portfolio,
    /// Dashboard totals for [`Planning::portfolio`].
    pub summary: PortfolioSummary,
}
/// Result of a user-mediated browser selection.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    /// Candidate supplied files.
    pub files: Vec<SuppliedFile>,
    /// Rejections reported before content crossed the browser bridge.
    pub skipped: usize,
}
/// A selected file, with no absolute path or reusable directory authority.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedFile {
    /// Normalized relative path.
    pub path: String,
    /// UTF-8 source text, or a canonical data URL for a supported raster image.
    ///
    /// Shared so that cloning a workspace (as signal reads do) does not copy file bytes.
    pub content: Arc<str>,
}
/// One immutable loaded session; replacement clears stale validation and selection.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Workspace {
    /// Bounded files in path order.
    pub files: Vec<SuppliedFile>,
    /// Portable validation results keyed by file path.
    pub validations: BTreeMap<String, Value>,
    /// Active source file, if any.
    pub selected: Option<String>,
    /// Repository origin for a remote snapshot, if present.
    #[serde(default)]
    pub source: Option<WorkspaceSource>,
    /// Repository snapshots keyed by their workspace path namespace.
    #[serde(default)]
    pub buckets: BTreeMap<String, WorkspaceBucket>,
    /// Skipped or rejected files from the last selection.
    pub skipped: usize,
}
/// One repository bucket and the requested ref used when refreshing it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceBucket {
    /// Credential-free source provenance pinned to the downloaded revision.
    pub source: WorkspaceSource,
    /// Branch, tag or commit originally requested; empty means the default branch.
    pub reference: String,
    /// Whether the original URL selected a file instead of a directory.
    #[serde(default)]
    pub file: bool,
}
/// A workspace path split into the parts its acceptance rules inspect.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkspacePath<'a> {
    /// Media type inferred from the extension.
    pub mime: MimeType,
    /// `/`-separated segments.
    pub parts: Vec<&'a str>,
    /// Original path text.
    pub path: &'a str,
}
/// Provenance of a repository snapshot without credentials or absolute file authority.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceSource {
    /// Provider identifier.
    pub kind: String,
    /// API host used for the load.
    pub host: String,
    /// Provider project path.
    pub project: String,
    /// Requested path within the repository.
    pub path: String,
    /// Immutable revision used to read files.
    pub revision: String,
}
impl From<&WorkspaceSource> for BucketSourceIdentity {
    fn from(source: &WorkspaceSource) -> Self {
        Self::new(source.into(), source.locator())
    }
}
impl From<&WorkspaceSource> for BucketSourceKind {
    fn from(source: &WorkspaceSource) -> Self {
        match source.kind.as_str() {
            | "github" => Self::GitHub,
            | "gitlab" => Self::GitLab,
            | _ => Self::Git,
        }
    }
}
impl Planning {
    /// This projection without the `hidden` wikis, with dashboard totals recomputed for the wikis that remain.
    pub fn without_wikis(&self, hidden: &BTreeSet<WikiKey>) -> Self {
        let portfolio = self.portfolio.without_wikis(hidden);
        let summary = PortfolioSummary::new(&portfolio);
        Self { portfolio, summary }
    }
}
impl SuppliedFile {
    /// Stored bytes for a data URL whose decoded bytes carry one declared kind's signature within [`FILE_LIMIT`].
    fn data_url_size(&self, kinds: &[MimeType]) -> Option<usize> {
        kinds
            .iter()
            .find_map(|kind| self.content.strip_prefix(&format!("data:{kind};base64,")).map(|payload| (kind, payload)))
            .and_then(|(kind, payload)| {
                BASE64
                    .decode(payload.as_bytes())
                    .ok()
                    .filter(|decoded| kind.signature(decoded) && decoded.len() <= FILE_LIMIT && BASE64.encode(decoded) == payload)
            })
            .map(|_| self.content.len())
    }
    /// Stored bytes when the file fits [`FILE_LIMIT`]; raster images and PDFs must be verified base64 data URLs.
    ///
    /// A raster data URL declares the sniffed format, which may differ from a mislabeled extension.
    pub fn stored_size(&self) -> Option<usize> {
        let mime = MimeType::from(self.path.as_str());
        match mime {
            | MimeType::Pdf => self.data_url_size(&[MimeType::Pdf]),
            | _ if mime.is_raster_image() => self.data_url_size(&[MimeType::Jpeg, MimeType::Png, MimeType::Webp]),
            | _ => (self.content.len() <= FILE_LIMIT).then_some(self.content.len()),
        }
    }
}
impl Workspace {
    /// Validated records only; invalid or unvalidated files never enter the portfolio.
    pub fn activities(&self) -> Vec<(&SuppliedFile, &Value)> {
        self.files
            .iter()
            .filter_map(|file| {
                self.validations
                    .get(&file.path)
                    .filter(|result| result["valid"] == true && result["stale"] != true)
                    .and_then(|result| result.get("value").filter(|value| value.is_object()))
                    .map(|value| (file, value))
            })
            .collect()
    }
    /// Repository list including an older single-bucket workspace.
    pub fn bucket_list(&self) -> BTreeMap<String, WorkspaceBucket> {
        self.source.as_ref().map_or_else(
            || {
                self.buckets
                    .iter()
                    .map(|(prefix, bucket)| {
                        let file = bucket.file || self.files.iter().any(|file| file.path == format!("{prefix}/{}", bucket.source.path));
                        (prefix.clone(), WorkspaceBucket { file, ..bucket.clone() })
                    })
                    .collect()
            },
            |source| {
                BTreeMap::from([(
                    self.next_bucket_prefix(),
                    WorkspaceBucket {
                        source: source.clone(),
                        reference: source.revision.clone(),
                        file: self.files.iter().any(|file| file.path == source.path),
                    },
                )])
            },
        )
    }
    /// Total encoded content bytes.
    pub fn bytes(&self) -> usize {
        self.files.iter().map(|file| file.content.len()).sum()
    }
    /// Content of the selected source file.
    pub fn content(&self) -> String {
        self.files
            .iter()
            .find(|file| Some(&file.path) == self.selected.as_ref())
            .filter(|file| !MimeType::from(file.path.as_str()).is_media())
            .map(|file| file.content.to_string())
            .unwrap_or_default()
    }
    /// Shared contents keyed by path, used as the baseline for the next storage update.
    pub fn file_contents(&self) -> BTreeMap<String, Arc<str>> {
        self.files.iter().map(|file| (file.path.clone(), Arc::clone(&file.content))).collect()
    }
    fn namespaced(&self) -> Self {
        match &self.source {
            | None => self.clone(),
            | Some(source) => {
                let prefix = self.next_bucket_prefix();
                let files = self
                    .files
                    .iter()
                    .map(|file| SuppliedFile {
                        path: format!("{prefix}/{}", file.path),
                        content: file.content.clone(),
                    })
                    .collect();
                let validations = self
                    .validations
                    .iter()
                    .map(|(path, value)| (format!("{prefix}/{path}"), value.clone()))
                    .collect();
                let selected = self.selected.as_ref().map(|path| format!("{prefix}/{path}"));
                let buckets = BTreeMap::from([(
                    prefix,
                    WorkspaceBucket {
                        source: source.clone(),
                        reference: source.revision.clone(),
                        file: self.files.iter().any(|file| file.path == source.path),
                    },
                )]);
                Self {
                    files,
                    validations,
                    selected,
                    buckets,
                    source: None,
                    skipped: self.skipped,
                }
            }
        }
    }
    fn next_bucket_prefix(&self) -> String {
        (1..=FILE_COUNT + 1)
            .map(|number| format!("bucket-{number}"))
            .find(|prefix| !self.buckets.contains_key(prefix) && !self.files.iter().any(|file| file.path.starts_with(&format!("{prefix}/"))))
            .unwrap_or_else(|| "bucket-next".into())
    }
    /// Planning portfolio parsed from the current files, recomputed rather than persisted.
    ///
    /// Each repository bucket keeps its own identity, so plans never merge across buckets.
    pub fn planning(&self) -> Planning {
        let portfolio = Portfolio::new(&self.planning_input(FileMode::Read));
        let summary = PortfolioSummary::new(&portfolio);
        Planning { portfolio, summary }
    }
    /// Bucket-relative planning input; in [`FileMode::Read`] only bounded `.wiki` Markdown carries text.
    pub fn planning_input(&self, mode: FileMode) -> Vec<WorkspaceFile> {
        self.files
            .iter()
            .map(|file| {
                let (bucket, path) = self.planning_location(&file.path);
                let size = u64::try_from(file.content.len()).unwrap_or(u64::MAX);
                let markdown = MimeType::from(path.as_str()).is_markdown() && wiki_root(&path).is_some();
                let readable = mode == FileMode::Read && markdown && size <= MAX_PLANNING_DOCUMENT_BYTES;
                WorkspaceFile {
                    bucket,
                    text: readable.then(|| file.content.to_string()),
                    path,
                    size,
                }
            })
            .collect()
    }
    /// Planning bucket and bucket-relative path for a workspace path; local files have no bucket.
    pub fn planning_location(&self, path: &str) -> (Option<Bucket>, String) {
        let namespaced = self.buckets.iter().find_map(|(prefix, bucket)| {
            path.strip_prefix(&format!("{prefix}/"))
                .map(|relative| (Some(bucket.source.bucket(prefix)), relative.to_string()))
        });
        let legacy = || {
            self.source
                .as_ref()
                .map(|source| (Some(source.bucket(&self.next_bucket_prefix())), path.to_string()))
        };
        namespaced.or_else(legacy).unwrap_or_else(|| (None, path.to_string()))
    }
    /// Workspace folder that holds a planning source's project, or `None` for an unnamed local root.
    pub fn planning_folder(&self, source: &Source) -> Option<String> {
        let prefix = source
            .bucket
            .as_ref()
            .map(|bucket| bucket.name.as_str())
            .filter(|name| self.buckets.contains_key(*name));
        let folder = [prefix.unwrap_or_default(), source.project.as_str()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("/");
        (!folder.is_empty()).then_some(folder)
    }
    /// Plans whose `.wiki` parent project owns a workspace path; plans never relate across projects or buckets.
    pub fn related_plans<'a>(&self, planning: &'a Planning, path: &str) -> Vec<&'a Plan> {
        let (bucket, relative) = self.planning_location(path);
        planning
            .portfolio
            .plans
            .iter()
            .filter(|plan| is_related(plan, &planning.portfolio.sources, bucket.as_ref(), &relative))
            .collect()
    }
    /// Source modes and project boundaries without parsing any plan text.
    pub fn planning_sources(&self) -> Vec<Source> {
        Portfolio::new(&self.planning_input(FileMode::Metadata)).sources
    }
    /// Accept a selection atomically; total failure preserves the prior session.
    pub fn replace(&self, selection: Selection) -> Self {
        let mut files = selection.files;
        files.sort_by(|left, right| left.path.cmp(&right.path).then(left.content.cmp(&right.content)));
        let (accepted, _, skipped) = files
            .into_iter()
            .fold((BTreeMap::new(), 0_usize, selection.skipped), |(mut accepted, bytes, skipped), file| {
                let size = valid_path(&file.path).then(|| file.stored_size()).flatten();
                let available = accepted.len() < FILE_COUNT && !accepted.contains_key(&file.path);
                if let Some(size) = size.filter(|size| available && bytes.saturating_add(*size) <= TOTAL_LIMIT) {
                    let bytes = bytes.saturating_add(size);
                    accepted.insert(file.path.clone(), file);
                    (accepted, bytes, skipped)
                } else {
                    (accepted, bytes, skipped.saturating_add(1))
                }
            });
        if accepted.is_empty() {
            Self { skipped, ..self.clone() }
        } else {
            Self {
                selected: accepted
                    .values()
                    .find(|file| !MimeType::from(file.path.as_str()).is_image())
                    .map(|file| file.path.clone()),
                files: accepted.into_values().collect(),
                skipped,
                source: None,
                buckets: BTreeMap::new(),
                validations: BTreeMap::new(),
            }
        }
    }
    /// Recheck all persisted paths and limits before restoring browser storage.
    pub fn restored(self) -> Option<Self> {
        let selection = Selection {
            files: self.files.clone(),
            skipped: self.skipped,
        };
        let checked = Self::default().replace(selection);
        let selected_exists = self
            .selected
            .as_ref()
            .is_none_or(|path| checked.files.iter().any(|file| &file.path == path));
        let sources_valid = self.buckets.len() <= FILE_COUNT
            && (self.source.is_none() || self.buckets.is_empty())
            && self.source.as_ref().is_none_or(|source| source.link("index.json").is_some())
            && self.buckets.iter().all(|(prefix, bucket)| {
                !prefix.is_empty()
                    && prefix.len() <= 64
                    && prefix.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                    && bucket.reference.len() <= 1024
                    && !bucket.reference.chars().any(char::is_control)
                    && bucket.source.link("index.json").is_some()
                    && self.files.iter().any(|file| file.path.starts_with(&format!("{prefix}/")))
            });
        (checked.files == self.files && selected_exists && sources_valid).then_some(self)
    }
    /// The selected file, if one is selected and still loaded.
    pub fn selected_file(&self) -> Option<&SuppliedFile> {
        self.files.iter().find(|file| Some(&file.path) == self.selected.as_ref())
    }
    /// Resolve the exact repository and original path for a workspace file.
    pub fn source_for<'a>(&'a self, path: &'a str) -> Option<(&'a WorkspaceSource, &'a str)> {
        self.buckets
            .iter()
            .find_map(|(prefix, bucket)| path.strip_prefix(&format!("{prefix}/")).map(|relative| (&bucket.source, relative)))
            .or_else(|| self.source.as_ref().map(|source| (source, path)))
    }
    /// Pinned source URL for a file from any loaded bucket.
    pub fn source_link(&self, path: &str) -> Option<String> {
        self.source_for(path).and_then(|(source, relative)| source.link(relative))
    }
    /// Storage update with metadata, every path in order, and only files whose shared content differs from `saved`.
    pub fn storage_update(&self, saved: &BTreeMap<String, Arc<str>>) -> Value {
        let metadata = Self {
            files: Vec::new(),
            ..self.clone()
        };
        let paths = self.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>();
        let changed = self
            .files
            .iter()
            .filter(|file| saved.get(&file.path).is_none_or(|content| !Arc::ptr_eq(content, &file.content)))
            .collect::<Vec<_>>();
        serde_json::json!({"workspace": metadata, "paths": paths, "changed": changed})
    }
    /// Previously valid activities edited since validation, with their current content when it still parses.
    pub fn unvalidated_activities(&self) -> Vec<(&SuppliedFile, Value)> {
        self.files
            .iter()
            .filter_map(|file| {
                self.validations
                    .get(&file.path)
                    .filter(|result| result["valid"] == true && result["stale"] == true)
                    .and_then(|result| {
                        document(&file.path, &file.content)
                            .filter(Value::is_object)
                            .or_else(|| result.get("value").filter(|value| value.is_object()).cloned())
                    })
                    .map(|value| (file, value))
            })
            .collect()
    }
    /// Append or refresh a bucket atomically within the combined workspace limits.
    pub fn with_bucket(&self, selection: Selection, bucket: WorkspaceBucket) -> Result<Self, String> {
        let WorkspaceBucket { source, reference, file } = bucket;
        let base = self.namespaced();
        let existing = base
            .buckets
            .iter()
            .find(|(_, bucket)| {
                bucket.source.kind == source.kind
                    && bucket.source.host == source.host
                    && bucket.source.project == source.project
                    && bucket.source.path == source.path
            })
            .map(|(prefix, _)| prefix.clone());
        let prefix = existing.clone().unwrap_or_else(|| base.next_bucket_prefix());
        let scope = format!("{prefix}/");
        let valid = Self::default().replace(selection.clone());
        if source.link("index.json").is_none() || reference.len() > 1024 || reference.chars().any(char::is_control) {
            Err("Repository provenance or reference is invalid. Existing sources are unchanged.".into())
        } else if selection.files.is_empty() || valid.files.len() != selection.files.len() {
            Err("The bucket exceeds file limits or contains invalid/duplicate paths. Existing sources are unchanged.".into())
        } else {
            let files = base
                .files
                .iter()
                .filter(|file| !file.path.starts_with(&scope))
                .cloned()
                .chain(valid.files.into_iter().map(|file| SuppliedFile {
                    path: format!("{scope}{}", file.path),
                    content: file.content,
                }))
                .collect::<Vec<_>>();
            let checked = Self::default().replace(Selection {
                files: files.clone(),
                skipped: 0,
            });
            if checked.files.len() != files.len() {
                Err(format!(
                    "Combined workspace exceeds its path limit or {LIMITS_LABEL}. Existing sources are unchanged."
                ))
            } else {
                let selected = base
                    .selected
                    .filter(|path| checked.files.iter().any(|file| &file.path == path))
                    .or(checked.selected.clone());
                let validations = base.validations.into_iter().filter(|(path, _)| !path.starts_with(&scope)).collect();
                let mut buckets = base.buckets;
                buckets.insert(prefix, WorkspaceBucket { source, reference, file });
                Ok(Self {
                    buckets,
                    selected,
                    validations,
                    skipped: selection.skipped,
                    ..checked
                })
            }
        }
    }
    /// Add or replace one file at its path, keeping selection, sources and other validations.
    pub fn with_file(&self, file: SuppliedFile) -> Result<Self, String> {
        let files = self
            .files
            .iter()
            .filter(|existing| existing.path != file.path)
            .cloned()
            .chain(core::iter::once(file.clone()))
            .collect::<Vec<_>>();
        let checked = Self::default().replace(Selection {
            files: files.clone(),
            skipped: 0,
        });
        if checked.files.len() == files.len() {
            Ok(Self {
                files: checked.files,
                validations: self
                    .validations
                    .iter()
                    .filter(|(path, _)| **path != file.path)
                    .map(|(path, value)| (path.clone(), value.clone()))
                    .collect(),
                ..self.clone()
            })
        } else {
            Err(format!(
                "The file exceeds the workspace path limit or {LIMITS_LABEL}. Existing files are unchanged."
            ))
        }
    }
    /// Add folder-relative files beneath a new top-level folder, keeping loaded sources, selection and validation results.
    pub fn with_folder(&self, folder: &str, files: Vec<SuppliedFile>) -> Result<Self, String> {
        let base = self.namespaced();
        let scope = format!("{folder}/");
        let taken = base.buckets.contains_key(folder) || base.files.iter().any(|file| file.path.starts_with(&scope));
        let combined = base
            .files
            .iter()
            .cloned()
            .chain(files.into_iter().map(|file| SuppliedFile {
                path: format!("{scope}{}", file.path),
                content: file.content,
            }))
            .collect::<Vec<_>>();
        let checked = Self::default().replace(Selection {
            files: combined.clone(),
            skipped: 0,
        });
        let fits = checked.files.len() == combined.len();
        match (taken, fits) {
            | (false, true) => Ok(Self {
                files: checked.files,
                ..base
            }),
            | (true, _) => Err(format!("A folder named {folder} is already loaded. Existing sources are unchanged.")),
            | (false, false) => Err(format!(
                "The folder exceeds the workspace path limit or {LIMITS_LABEL}. Existing sources are unchanged."
            )),
        }
    }
    /// Add a local source under a fresh namespace without replacing loaded repository files.
    pub fn with_local_file(&self, file: SuppliedFile) -> Result<Self, String> {
        let base = self.namespaced();
        (1..=FILE_COUNT + 1)
            .map(|number| format!("local-{number}/"))
            .find(|prefix| !base.files.iter().any(|existing| existing.path.starts_with(prefix)))
            .ok_or_else(|| "No local source namespace is available".to_string())
            .and_then(|prefix| {
                let path = format!("{prefix}{}", file.path);
                let files = base
                    .files
                    .iter()
                    .cloned()
                    .chain(core::iter::once(SuppliedFile {
                        path: path.clone(),
                        content: file.content,
                    }))
                    .collect::<Vec<_>>();
                let checked = Self::default().replace(Selection {
                    files: files.clone(),
                    skipped: 0,
                });
                if checked.files.len() != files.len() {
                    Err("The local file exceeds workspace path, format or size limits. Existing sources are unchanged.".into())
                } else {
                    Ok(Self {
                        selected: Some(path),
                        validations: base.validations,
                        buckets: base.buckets,
                        skipped: base.skipped,
                        ..checked
                    })
                }
            })
    }
    /// Keep a changed file's last validation only as a stale marker, so Portfolio lists it as not validated.
    pub fn with_stale_validation(self, path: &str) -> Self {
        let validations = self
            .validations
            .into_iter()
            .map(|(key, result)| match result {
                | Value::Object(mut map) if key == path => {
                    map.insert("stale".into(), Value::Bool(true));
                    (key, Value::Object(map))
                }
                | other => (key, other),
            })
            .collect();
        Self { validations, ..self }
    }
    /// Record a validation for a file whose content still matches, adding the parsed record that Portfolio lists when a valid result has none.
    pub fn with_validation(&self, path: &str, content: &str, result: Value) -> Self {
        let current = self.files.iter().any(|file| file.path == path && &*file.content == content);
        let parsed = document(path, content).filter(Value::is_object);
        let missing_value = result.get("valid") == Some(&Value::Bool(true)) && !result.get("value").is_some_and(Value::is_object);
        let record = match (result, parsed) {
            | (Value::Object(mut map), Some(value)) if missing_value => {
                map.insert("value".into(), value);
                Value::Object(map)
            }
            | (result, _) => result,
        };
        let validations = self
            .validations
            .clone()
            .into_iter()
            .filter(|(key, _)| !current || key != path)
            .chain(current.then(|| (path.to_owned(), record)))
            .collect();
        Self { validations, ..self.clone() }
    }
    /// Remove one bucket while retaining other files, selection and validation results.
    pub fn without_bucket(&self, prefix: &str) -> Self {
        let mut next = self.namespaced();
        if next.buckets.remove(prefix).is_some() {
            let scope = format!("{prefix}/");
            next.files.retain(|file| !file.path.starts_with(&scope));
            next.validations.retain(|path, _| !path.starts_with(&scope));
            next.selected = next.selected.filter(|path| next.files.iter().any(|file| &file.path == path)).or_else(|| {
                next.files
                    .iter()
                    .find(|file| !MimeType::from(file.path.as_str()).is_image())
                    .map(|file| file.path.clone())
            });
        }
        next
    }
    /// Replace one top-level local folder with a fresh selection, keeping other folders and repository buckets.
    ///
    /// The new files may sit under a different folder name when the user chose another folder.
    /// Validation results under the old folder are dropped.
    /// Nothing changes when the selection is empty or the combined workspace would exceed its limits.
    pub fn with_refreshed_folder(&self, folder: &str, selection: Selection) -> Result<Self, String> {
        let base = self.namespaced();
        let scope = format!("{folder}/");
        let fresh = Self::default().replace(selection);
        let files = base
            .files
            .iter()
            .filter(|file| !file.path.starts_with(&scope))
            .cloned()
            .chain(fresh.files.iter().cloned())
            .collect::<Vec<_>>();
        let checked = Self::default().replace(Selection {
            files: files.clone(),
            skipped: 0,
        });
        if fresh.files.is_empty() {
            Err(format!(
                "No readable files; {} entries skipped. The loaded folder is unchanged.",
                fresh.skipped
            ))
        } else if checked.files.len() != files.len() {
            Err(format!(
                "Combined workspace exceeds its path limit or {LIMITS_LABEL}. The loaded folder is unchanged."
            ))
        } else {
            let selected = base
                .selected
                .filter(|path| checked.files.iter().any(|file| &file.path == path))
                .or(checked.selected.clone());
            let validations = base.validations.into_iter().filter(|(path, _)| !path.starts_with(&scope)).collect();
            Ok(Self {
                buckets: base.buckets,
                selected,
                skipped: fresh.skipped,
                source: None,
                validations,
                ..checked
            })
        }
    }
    /// Remove one top-level folder while retaining other files, buckets and validation results; selection moves only when it was removed.
    pub fn without_folder(&self, folder: &str) -> Self {
        let scope = format!("{folder}/");
        let files = self
            .files
            .iter()
            .filter(|file| !file.path.starts_with(&scope))
            .cloned()
            .collect::<Vec<_>>();
        let removed = self.selected.as_ref().is_some_and(|path| path.starts_with(&scope));
        let selected = if removed {
            files
                .iter()
                .find(|file| !MimeType::from(file.path.as_str()).is_image())
                .map(|file| file.path.clone())
        } else {
            self.selected.clone()
        };
        Self {
            validations: self
                .validations
                .iter()
                .filter(|(path, _)| !path.starts_with(&scope))
                .map(|(path, value)| (path.clone(), value.clone()))
                .collect(),
            files,
            selected,
            ..self.clone()
        }
    }
}
impl WorkspaceBucket {
    /// Repository loader URL retaining the branch and file or directory selection.
    pub fn load_url(&self) -> Option<String> {
        let source = &self.source;
        let path = if source.path.is_empty() {
            Some(String::new())
        } else {
            encoded_path(&source.path)
        };
        source.link("index.json").zip(path).and_then(|(_, path)| {
            let root = if source.kind == "github" { "github.com" } else { &source.host };
            let project = encoded_path(&source.project);
            project.and_then(|project| {
                if self.reference.is_empty() {
                    path.is_empty().then(|| format!("https://{root}/{project}"))
                } else if self.reference.len() > 1024 || self.reference.chars().any(char::is_control) {
                    None
                } else {
                    let separator = if source.kind == "gitlab" { "/-/" } else { "/" };
                    let route = if self.file { "blob" } else { "tree" };
                    Some(format!(
                        "https://{root}/{project}{separator}{route}/{}/{path}",
                        self.reference.percent_encode()
                    ))
                }
            })
        })
    }
}
impl WorkspacePath<'_> {
    /// Whether the final segment has an extension.
    pub fn has_extension(&self) -> bool {
        self.path.rsplit_once('.').is_some()
    }
    /// Whether the path is a PDF, Pikchr or text-like planning asset inside a `.wiki` directory.
    pub fn is_planning_asset(&self) -> bool {
        (self.mime.is_text_asset() || matches!(self.mime, MimeType::Pdf | MimeType::Pikchr)) && wiki_root(self.path).is_some()
    }
    /// Whether the path has no separators, drive markers or control characters, and at most 20 segments, none empty, `.` or `..`.
    pub fn is_safe(&self) -> bool {
        !self.path.contains(['\\', ':'])
            && !self.path.chars().any(char::is_control)
            && self.parts.len() <= 20
            && self.parts.iter().all(|part| !part.is_empty() && !matches!(*part, "." | ".."))
    }
    /// Whether the extension names a research, text or image format any workspace folder may hold.
    pub fn is_supported(&self) -> bool {
        matches!(
            self.mime,
            MimeType::Cff
                | MimeType::Json
                | MimeType::LdJson
                | MimeType::RdfXml
                | MimeType::Turtle
                | MimeType::Yaml
                | MimeType::Markdown
                | MimeType::Text
                | MimeType::Svg
                | MimeType::Png
                | MimeType::Jpeg
                | MimeType::Webp
        )
    }
    /// Whether the path is safe, has an extension, and is a supported format or a planning asset.
    pub fn is_valid(&self) -> bool {
        self.is_safe() && self.has_extension() && (self.is_supported() || self.is_planning_asset())
    }
}
impl<'a> From<&'a str> for WorkspacePath<'a> {
    fn from(path: &'a str) -> Self {
        Self {
            mime: MimeType::from(path),
            parts: path.split('/').collect(),
            path,
        }
    }
}
impl WorkspaceSource {
    /// Credential-free planning bucket named by its workspace prefix, with this repository as its source.
    pub fn bucket(&self, prefix: &str) -> Bucket {
        Bucket::init().name(prefix).source(BucketSourceIdentity::from(self)).build()
    }
    /// Repository web locator: `github.com` for GitHub, the loading host otherwise.
    pub fn locator(&self) -> String {
        match BucketSourceKind::from(self) {
            | BucketSourceKind::GitHub => format!("https://github.com/{}", self.project),
            | _ => format!("https://{}/{}", self.host, self.project),
        }
    }
    /// Construct a source file link pinned to the revision used for loading.
    pub fn link(&self, path: &str) -> Option<String> {
        let host = self.host.as_str();
        let safe_host = !host.is_empty() && host.len() <= 253 && host.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'));
        let safe_revision = matches!(self.revision.len(), 40 | 64) && self.revision.bytes().all(|byte| byte.is_ascii_hexdigit());
        let safe_path = self.path.len() <= 4096 && (self.path.is_empty() || encoded_path(&self.path).is_some());
        (safe_host && safe_revision && safe_path && self.project.len() <= 2048 && path.len() <= 4096)
            .then(|| encoded_path(&self.project).zip(encoded_path(path)))
            .flatten()
            .and_then(|(project, path)| match self.kind.as_str() {
                | "github" => Some(format!("https://github.com/{project}/blob/{}/{path}", self.revision)),
                | "gitlab" => Some(format!("https://{host}/{project}/-/blob/{}/{path}", self.revision)),
                | _ => None,
            })
    }
}
/// Current status, without inferring one from missing metadata.
pub fn activity_status(value: &Value) -> &str {
    metadata(value, "status").as_str().unwrap_or("Not provided")
}
/// Human-readable activity kind; missing optional fields remain explicit.
pub fn activity_type(value: &Value) -> &str {
    value["@type"].as_str().unwrap_or("Research activity")
}
/// Count labels for charts and their text equivalents.
pub fn distribution<T: Into<String>>(values: impl IntoIterator<Item = T>) -> BTreeMap<String, usize> {
    values.into_iter().fold(BTreeMap::new(), |mut counts, value| {
        let count = counts.entry(value.into()).or_insert(0_usize);
        *count = count.saturating_add(1);
        counts
    })
}
/// Parse a document as YAML when its path names YAML and as JSON otherwise; parse failures have no value.
pub fn document(path: &str, content: &str) -> Option<Value> {
    match MimeType::from(path) {
        | MimeType::Yaml => serde_norway::from_str::<Value>(content).ok(),
        | _ => serde_json::from_str::<Value>(content).ok(),
    }
}
fn encoded_path(path: &str) -> Option<String> {
    path.split('/')
        .map(|part| (!part.is_empty() && !matches!(part, "." | "..") && !part.chars().any(char::is_control)).then(|| part.percent_encode()))
        .collect::<Option<Vec<_>>>()
        .map(|parts| parts.join("/"))
}
/// Unique normalized organization, contributor or identifier values in validated records.
pub fn entities(records: &[(&SuppliedFile, &Value)], field: &str) -> BTreeSet<String> {
    records
        .iter()
        .flat_map(|(_, value)| many(metadata(value, field)))
        .map(|value| {
            value
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    let identifiers = many(&value["identifiers"]);
                    identifiers
                        .iter()
                        .find_map(|id| id["value"].as_str())
                        .or_else(|| value["name"].as_str())
                        .map(str::to_owned)
                        .unwrap_or_else(|| value.to_string())
                })
                .trim()
                .to_lowercase()
        })
        .filter(|value| !value.is_empty())
        .collect()
}
fn identifier_label(kind: &PID) -> String {
    match kind {
        | PID::Handle => "Handle".into(),
        | PID::RAID => "RAiD".into(),
        | _ => kind.as_ref().to_ascii_uppercase(),
    }
}
/// One scheme label for each unique explicit PID in validated records.
pub fn identifier_labels(records: &[(&SuppliedFile, &Value)]) -> impl Iterator<Item = String> {
    identifier_types(records).into_values().map(|kind| identifier_label(&kind))
}
fn identifier_types(records: &[(&SuppliedFile, &Value)]) -> BTreeMap<String, PID> {
    let direct = records.iter().flat_map(|(_, value)| {
        PID::iter().filter(PID::supports_discovery).flat_map(move |kind| {
            many(metadata(value, kind.as_ref()))
                .into_iter()
                .filter_map(Value::as_str)
                .filter_map(move |value| {
                    Identifier {
                        kind: kind.clone(),
                        value: value.into(),
                    }
                    .normalized()
                })
        })
    });
    let typed = records.iter().flat_map(|(_, value)| {
        ["organizations", "contributors"]
            .into_iter()
            .flat_map(move |field| many(metadata(value, field)))
            .flat_map(|entity| many(&entity["identifiers"]))
            .filter_map(|identifier| {
                identifier["value"].as_str().map(|value| {
                    let scheme = identifier["scheme"].as_str().or_else(|| identifier["schemeUri"].as_str());
                    Identifier {
                        kind: scheme.map(PID::infer).unwrap_or_default(),
                        value: value.into(),
                    }
                })
            })
            .filter_map(|identifier| identifier.normalized())
    });
    direct
        .chain(typed)
        .map(|identifier| (identifier.identity_key(), identifier.kind))
        .fold(BTreeMap::new(), |mut types, (key, kind)| {
            types.entry(key).or_insert(kind);
            types
        })
}
/// Unique persistent identifiers from explicit schema PID fields and typed identities.
pub fn identifiers(records: &[(&SuppliedFile, &Value)]) -> BTreeSet<String> {
    identifier_types(records).into_keys().collect()
}
/// Treat the schema's single-or-many representation consistently.
pub fn many(value: &Value) -> Vec<&Value> {
    match value {
        | Value::Array(values) => values.iter().collect(),
        | Value::Null => Vec::new(),
        | other => vec![other],
    }
}
fn metadata<'a>(value: &'a Value, field: &str) -> &'a Value {
    value.get("meta").and_then(|meta| meta.get(field)).unwrap_or(&Value::Null)
}
/// Reject traversal, absolute paths, unsupported extensions and paths deeper than 20 segments.
///
/// PDF, Pikchr and text-like planning assets ([`MimeType::is_text_asset`]) are accepted only inside a `.wiki` directory.
pub fn valid_path(path: &str) -> bool {
    WorkspacePath::from(path).is_valid()
}
