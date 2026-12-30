//! Bounded supplied files and projections of explicitly validated activities.
use crate::date_folder::dated_path;
use crate::source_name::{source_key, valid_name};
use crate::util::constants::session::{ASSET_PREFIX, FILE_COUNT, FILE_LIMIT, LIMITS_LABEL, TOTAL_LIMIT};
use acorn_core::util::{MimeType, ParseOptionsExt, StringConversion};
use acorn_schema::bucket::{Bucket, BucketSourceIdentity, BucketSourceKind};
use acorn_schema::namespaces::DEFAULT_ROR_SCHEMA_URI;
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::planning::{wiki_root, LinkTarget, Plan, Portfolio, PortfolioSummary, Source, WikiKey, WorkspaceFile};
use acorn_schema::standard::rads::{ActivityRaid, TypedIdentifier};
use acorn_schema::util::constants::app::MAX_PLANNING_DOCUMENT_BYTES;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use data_encoding::BASE64;
use jsonc_parser::{parse_to_serde_value, ParseOptions};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Which manifest entries [`Workspace::bodies`] lists: the bodies the workspace holds or the bodies it still needs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BodyState {
    /// Bodies the workspace holds, which a refresh need not fetch while their blob id is unchanged.
    Held,
    /// Bodies the workspace does not hold, as after restoring a `remote` bucket.
    Pending,
}
/// Where a repository bucket keeps its file bodies between visits.
///
/// Edited files are kept locally in every mode; the mode decides only what happens to bodies unchanged since loading.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BucketStorage {
    /// Bodies already fetched are kept, so they work offline; the rest are fetched from the pinned commit.
    Cached,
    /// Only the manifest is kept; bodies are fetched from the pinned commit on every visit and never written locally.
    Remote,
    /// Every body is kept, so the bucket works fully offline.
    #[default]
    Saved,
}
/// How much of each workspace file a planning projection reads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FileMode {
    /// Paths and sizes only; no file text is copied.
    Metadata,
    /// Paths, sizes, and the text of bounded `.wiki` Markdown documents.
    Read,
}
/// How a person settles a [`RefreshConflict`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resolution {
    /// Keep the local file in the workspace; the person also downloads both versions to compare them.
    Both,
    /// Keep the local file, as a refresh does until the person chooses.
    Local,
    /// Replace the local file with the upstream version, or remove it when upstream removed it.
    Upstream,
}
/// Manifest entries of one bucket, with paths relative to the bucket:
/// the bodies a restore still needs, or the bodies the workspace holds, which a refresh need not fetch again (see [`Workspace::bodies`]).
#[derive(Clone, Debug, PartialEq)]
pub struct BucketEntries {
    /// Bucket namespace.
    pub prefix: String,
    /// Pinned repository the bodies come from.
    pub source: WorkspaceSource,
    /// Entries with paths relative to the bucket, as the repository names them.
    pub entries: Vec<ManifestEntry>,
}
/// The files, repository sources and buckets of a [`Workspace`], without its selection, validations or skip count.
///
/// Equality compares paths and shared content pointers, so views derived from files alone are not rebuilt when only the selection or validation results change, and an unchanged file set compares in time linear in its file count.
#[derive(Clone, Debug, Default)]
pub struct FileSet(Arc<Workspace>);
/// One upstream file of a repository bucket as the loader verified it at the pinned commit.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestEntry {
    /// Workspace path inside the bucket's namespace (relative to the bucket while loading).
    pub path: String,
    /// Body size in bytes.
    pub size: usize,
    /// Git blob id: 40 (SHA-1) or 64 (SHA-256) lowercase hexadecimal digits.
    pub blob: String,
    /// Media type of the stored body.
    pub mime: String,
}
/// Planning portfolio derived from immutable workspace files; never stored or edited separately.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Planning {
    /// Plans, edges, ranking, source modes, and diagnostics.
    pub portfolio: Portfolio,
    /// Dashboard totals for [`Planning::portfolio`].
    pub summary: PortfolioSummary,
}
/// A file edited locally whose upstream body changed or disappeared in a bucket refresh.
///
/// The workspace keeps the local file until the person settles it with [`Workspace::with_resolution`].
#[derive(Clone, Debug, PartialEq)]
pub struct RefreshConflict {
    /// Workspace path of the edited file.
    pub path: String,
    /// The new upstream body, or `None` when upstream removed the file.
    pub upstream: Option<Arc<str>>,
}
/// A loaded file outside the planning wikis that a plan links to.
#[derive(Clone, Debug, PartialEq)]
pub struct RelatedFile<'a> {
    /// The file.
    pub file: &'a SuppliedFile,
    /// Status of the research activity in the file; absent for any other file.
    pub status: Option<String>,
    /// Title of the research activity, or else the text of the link.
    pub title: String,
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
/// What browser storage last persisted for this window, so the next [`Workspace::storage_update`] carries only differences.
///
/// `None` parts are unknown, as after a failed or incomplete save, and are sent in full.
#[derive(Clone, Debug, Default)]
pub struct StorageBaseline {
    /// Shared contents keyed by path, compared by pointer.
    files: Option<BTreeMap<String, Arc<str>>>,
    /// Everything except files; its `files` list is always empty.
    metadata: Option<Workspace>,
}
/// Borrowed bucket metadata as browser storage keeps it; the manifest is stored on its own, only when it changes.
#[derive(Serialize)]
struct StoredBucket<'a> {
    file: bool,
    reference: &'a str,
    source: &'a WorkspaceSource,
    #[serde(skip_serializing_if = "BucketStorage::is_saved")]
    storage: BucketStorage,
}
/// Another window's save as read back from browser storage: metadata and only the records it wrote or removed.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StoredChanges {
    /// Files written by the save, with their stored content.
    pub changed: Vec<SuppliedFile>,
    /// Paths the save removed.
    pub removed: Vec<String>,
    /// Saved metadata with an empty file list.
    pub workspace: Workspace,
}
/// Borrowed workspace metadata as browser storage keeps it, beside the files stored one record each.
#[derive(Serialize)]
struct StoredMetadata<'a> {
    buckets: BTreeMap<&'a str, StoredBucket<'a>>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    names: &'a BTreeMap<String, String>,
    selected: &'a Option<String>,
    skipped: usize,
    source: &'a Option<WorkspaceSource>,
    /// Omitted when storage already holds these results: they outweigh the rest of the record many times over, and storage keeps its copy when an update leaves them out.
    #[serde(skip_serializing_if = "Option::is_none")]
    validations: Option<&'a BTreeMap<String, Value>>,
}
/// A selected file, with no absolute path or reusable directory authority.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SuppliedFile {
    /// Normalized relative path.
    pub path: String,
    /// UTF-8 source text; for a raster image or PDF, an asset reference ([`ASSET_PREFIX`]) or a canonical data URL.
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
    /// Display names of loaded sources keyed by top-level folder, with an empty key for loose files; see [`crate::source_name`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, String>,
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
    /// Where the bucket keeps its file bodies between visits.
    #[serde(default, skip_serializing_if = "BucketStorage::is_saved")]
    pub storage: BucketStorage,
    /// Upstream files at the pinned commit, with workspace paths; empty for a bucket saved before manifests existed.
    ///
    /// Shared so that cloning a workspace does not copy it, and stored apart from the other metadata.
    #[serde(default, skip_serializing_if = "<[ManifestEntry]>::is_empty")]
    pub manifest: Arc<[ManifestEntry]>,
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
impl BucketStorage {
    /// Every mode in the order the interface offers them, the default first.
    pub const ALL: [Self; 3] = [Self::Saved, Self::Cached, Self::Remote];
    /// What the mode keeps between visits, for the interface.
    pub fn description(&self) -> &'static str {
        match self {
            | Self::Cached => "Files fetched so far stay on this device; the rest are fetched when the bucket loads.",
            | Self::Remote => "Only the file list and your edits stay on this device; files are fetched from the pinned commit on every visit.",
            | Self::Saved => "Every file stays on this device, so the bucket works offline.",
        }
    }
    /// Whether this is the default mode, which storage metadata omits.
    fn is_saved(&self) -> bool {
        matches!(self, Self::Saved)
    }
    /// Interface name of the mode.
    pub fn label(&self) -> &'static str {
        match self {
            | Self::Cached => "Keep fetched files",
            | Self::Remote => "Fetch each visit",
            | Self::Saved => "Keep a local copy",
        }
    }
    /// Storage name of the mode, as saved metadata and the interface's choice values spell it.
    pub fn name(&self) -> &'static str {
        match self {
            | Self::Cached => "cached",
            | Self::Remote => "remote",
            | Self::Saved => "saved",
        }
    }
    /// The mode a storage name spells, or the default for any other text.
    pub fn named(name: &str) -> Self {
        Self::ALL.into_iter().find(|mode| mode.name() == name).unwrap_or_default()
    }
}
impl core::ops::Deref for FileSet {
    type Target = Workspace;
    fn deref(&self) -> &Workspace {
        &self.0
    }
}
impl From<&Workspace> for FileSet {
    fn from(workspace: &Workspace) -> Self {
        Self(Arc::new(Workspace {
            files: workspace.files.clone(),
            source: workspace.source.clone(),
            buckets: workspace.buckets.clone(),
            names: workspace.names.clone(),
            ..Workspace::default()
        }))
    }
}
impl PartialEq for FileSet {
    fn eq(&self, other: &Self) -> bool {
        let files = self.files.len() == other.files.len()
            && self
                .files
                .iter()
                .zip(&other.files)
                .all(|(left, right)| left.path == right.path && Arc::ptr_eq(&left.content, &right.content));
        files && self.source == other.source && self.buckets == other.buckets && self.names == other.names
    }
}
impl ManifestEntry {
    /// Whether the entry names a valid workspace path, a git blob id and a body within [`FILE_LIMIT`].
    fn is_valid(&self) -> bool {
        let blob = matches!(self.blob.len(), 40 | 64) && self.blob.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        blob && self.size <= FILE_LIMIT && self.mime.len() <= 255 && valid_path(&self.path)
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
impl From<&Workspace> for StorageBaseline {
    fn from(workspace: &Workspace) -> Self {
        Self {
            files: Some(workspace.file_contents()),
            metadata: Some(workspace.metadata()),
        }
    }
}
impl StorageBaseline {
    /// This baseline with `files` recorded as stored, as when storage adopts bodies fetched for a `remote` bucket.
    ///
    /// An unknown file baseline stays unknown, so the next update still sends every file.
    pub fn with_files<'a>(&self, files: impl IntoIterator<Item = &'a SuppliedFile>) -> Self {
        let files = self.files.clone().map(|mut stored| {
            stored.extend(files.into_iter().map(|file| (file.path.clone(), Arc::clone(&file.content))));
            stored
        });
        Self {
            files,
            metadata: self.metadata.clone(),
        }
    }
    /// The stored workspace, or `None` while part of it is unknown.
    pub fn workspace(&self) -> Option<Workspace> {
        self.files.as_ref().zip(self.metadata.as_ref()).map(|(files, metadata)| Workspace {
            files: supplied_files(files),
            ..metadata.clone()
        })
    }
}
impl<'a> From<&'a Workspace> for StoredMetadata<'a> {
    fn from(workspace: &'a Workspace) -> Self {
        let buckets = workspace
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let stored = StoredBucket {
                    file: bucket.file,
                    reference: &bucket.reference,
                    source: &bucket.source,
                    storage: bucket.storage,
                };
                (prefix.as_str(), stored)
            })
            .collect();
        Self {
            buckets,
            names: &workspace.names,
            selected: &workspace.selected,
            skipped: workspace.skipped,
            source: &workspace.source,
            validations: Some(&workspace.validations),
        }
    }
}
impl SuppliedFile {
    /// Declared type and byte size of an asset reference, `workspace-asset:<mime>;<size>;<32 lowercase hex digits>`.
    pub fn asset(&self) -> Option<(&str, usize)> {
        let parts = self
            .content
            .strip_prefix(ASSET_PREFIX)
            .map(|reference| reference.split(';').collect::<Vec<_>>())
            .unwrap_or_default();
        match parts.as_slice() {
            | [mime, size, id] => {
                let identity = id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
                size.parse::<usize>().ok().filter(|_| identity).map(|size| (*mime, size))
            }
            | _ => None,
        }
    }
    /// Content as the JSON that Research Activity validation reads:
    /// JSONC and YAML converted, anything else as stored, and nothing for JSONC or YAML that does not parse.
    pub fn activity_json(&self) -> Option<Arc<str>> {
        match MimeType::from(self.path.as_str()) {
            | MimeType::Jsonc | MimeType::Yaml => document(&self.path, &self.content).map(|value| value.to_string().into()),
            | _ => Some(Arc::clone(&self.content)),
        }
    }
    /// Path for a changed copy of this file called `name`: a project folder when this is an index file, so that Portfolio can list the copy too.
    pub fn copy_path(&self, name: &str) -> String {
        let extension = MimeType::from(self.path.as_str()).file_type();
        if self.is_index() {
            format!("{name}/index.{extension}")
        } else {
            format!("{name}.{extension}")
        }
    }
    /// Whether loading this file validates it as a research activity: every JSON file, and a project's `index.jsonc`.
    pub fn is_checked_on_load(&self) -> bool {
        match MimeType::from(self.path.as_str()) {
            | MimeType::Json => true,
            | MimeType::Jsonc => self.is_project(),
            | _ => false,
        }
    }
    /// Whether this is a project's index file, such as `index.json` or `index.yaml`.
    pub fn is_index(&self) -> bool {
        let name = self.path.rsplit('/').next().unwrap_or_default();
        name.rsplit_once('.').is_some_and(|(stem, _)| stem == "index")
    }
    /// Whether Portfolio may list this file: a project's index file that is not part of a planning wiki.
    pub fn is_project(&self) -> bool {
        self.is_index() && wiki_root(&self.path).is_none()
    }
    /// Byte size of an asset reference declaring one of `kinds` within [`FILE_LIMIT`].
    fn asset_size(&self, kinds: &[MimeType]) -> Option<usize> {
        self.asset()
            .filter(|(mime, size)| *size <= FILE_LIMIT && kinds.iter().any(|kind| kind.to_string() == *mime))
            .map(|(_, size)| size)
    }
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
    /// Content bytes, or the bytes a raster image's or PDF's asset reference stands for.
    ///
    /// Text that happens to look like a reference counts as text, so it cannot declare its own size.
    pub fn size(&self) -> usize {
        let mime = MimeType::from(self.path.as_str());
        let binary = matches!(mime, MimeType::Pdf) || mime.is_raster_image();
        self.asset().filter(|_| binary).map_or(self.content.len(), |(_, size)| size)
    }
    /// Stored bytes when the file fits [`FILE_LIMIT`]; raster images and PDFs must be asset references or verified base64 data URLs.
    ///
    /// The browser registers an asset only after checking its byte signature, so a reference declares the sniffed format, which may differ from a mislabeled extension, as a raster data URL does.
    pub fn stored_size(&self) -> Option<usize> {
        let mime = MimeType::from(self.path.as_str());
        let rasters = [MimeType::Jpeg, MimeType::Png, MimeType::Webp];
        match mime {
            | MimeType::Pdf => self.asset_size(&[MimeType::Pdf]).or_else(|| self.data_url_size(&[MimeType::Pdf])),
            | _ if mime.is_raster_image() => self.asset_size(&rasters).or_else(|| self.data_url_size(&rasters)),
            | _ => (self.content.len() <= FILE_LIMIT).then_some(self.content.len()),
        }
    }
}
impl Workspace {
    /// Validated records only; [`Workspace::portfolio`] narrows them to the projects that Portfolio lists.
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
    /// Files that validating the workspace checks: those checked when they load, and each JSONC or YAML file already known as an activity record.
    pub fn activity_files(&self) -> Vec<SuppliedFile> {
        self.files
            .iter()
            .filter(|file| match MimeType::from(file.path.as_str()) {
                | MimeType::Jsonc | MimeType::Yaml => file.is_checked_on_load() || self.validations.contains_key(&file.path),
                | MimeType::Json => true,
                | _ => false,
            })
            .cloned()
            .collect()
    }
    /// The drafts, as original and changed text by path, whose files are loaded and still have the original text.
    pub fn current_drafts(&self, drafts: &BTreeMap<String, (String, String)>) -> BTreeMap<String, (String, String)> {
        let current = |path: &str, original: &str| self.files.iter().any(|file| file.path == path && *file.content == *original);
        let kept = drafts.iter().filter(|(path, (original, _))| current(path, original));
        kept.map(|(path, draft)| (path.clone(), draft.clone())).collect()
    }
    /// Manifest entries of each bucket listed in its manifest, either those whose bodies this workspace `held` or the rest.
    /// Manifest entries per bucket whose bodies this workspace holds or still needs, as `state` selects.
    ///
    /// Entry paths are relative to the bucket, as the repository names them.
    pub fn bodies(&self, state: BodyState) -> Vec<BucketEntries> {
        let held = state == BodyState::Held;
        let present = self.files.iter().map(|file| file.path.as_str()).collect::<BTreeSet<_>>();
        self.buckets
            .iter()
            .filter_map(|(prefix, bucket)| {
                let scope = format!("{prefix}/");
                let entries = bucket
                    .manifest
                    .iter()
                    .filter(|entry| present.contains(entry.path.as_str()) == held)
                    .filter_map(|entry| {
                        entry.path.strip_prefix(&scope).map(|relative| ManifestEntry {
                            path: relative.to_owned(),
                            ..entry.clone()
                        })
                    })
                    .collect::<Vec<_>>();
                let pending = BucketEntries {
                    prefix: prefix.clone(),
                    source: bucket.source.clone(),
                    entries,
                };
                (!pending.entries.is_empty()).then_some(pending)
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
                        storage: BucketStorage::Saved,
                        manifest: Arc::default(),
                    },
                )])
            },
        )
    }
    /// Total stored content bytes, counting each asset reference as the bytes it stands for.
    pub fn bytes(&self) -> usize {
        self.files.iter().map(SuppliedFile::size).fold(0, usize::saturating_add)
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
    /// Whether the current content of the file at `path` has been validated, whether or not it was found valid.
    pub fn is_validated(&self, path: &str) -> bool {
        self.validations.get(path).is_some_and(|result| result["stale"] != true)
    }
    /// Everything except files, compared and kept as the storage baseline without copying file contents.
    fn metadata(&self) -> Self {
        Self {
            files: Vec::new(),
            validations: self.validations.clone(),
            selected: self.selected.clone(),
            source: self.source.clone(),
            buckets: self.buckets.clone(),
            names: self.names.clone(),
            skipped: self.skipped,
        }
    }
    /// Whether the selection names a loaded file, or one a bucket manifest lists while its body is fetched, and every repository source and
    /// bucket is well formed.
    fn metadata_valid(&self) -> bool {
        let listed = |path: &String| {
            self.buckets
                .values()
                .any(|bucket| bucket.manifest.iter().any(|entry| &entry.path == path))
        };
        let selected_exists = self
            .selected
            .as_ref()
            .is_none_or(|path| self.files.iter().any(|file| &file.path == path) || listed(path));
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
                    && bucket.manifest_valid(prefix)
                    && (self.files.iter().any(|file| file.path.starts_with(&format!("{prefix}/"))) || !bucket.manifest.is_empty())
            });
        let names_valid = self.names.len() <= FILE_COUNT && self.names.values().all(|name| valid_name(name));
        selected_exists && sources_valid && names_valid
    }
    /// This workspace with an older single-repository snapshot moved into a bucket of its own.
    pub fn namespaced(&self) -> Self {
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
                        storage: BucketStorage::Saved,
                        manifest: Arc::default(),
                    },
                )]);
                Self {
                    files,
                    validations,
                    selected,
                    buckets,
                    names: self.names.clone(),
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
                let size = u64::try_from(file.size()).unwrap_or(u64::MAX);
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
    /// Loaded files outside the planning wikis that a plan links to, in the order of its links and once each.
    /// A link to a folder stands for the research activities in it. Links resolve inside the plan's own bucket.
    pub fn related_files(&self, plan: &Plan) -> Vec<RelatedFile<'_>> {
        let unvalidated = self.unvalidated_activities();
        let values = self
            .activities()
            .into_iter()
            .chain(unvalidated.iter().map(|(file, value)| (*file, value)));
        let activities: BTreeMap<&str, &Value> = values.map(|(file, value)| (file.path.as_str(), value)).collect();
        let located: Vec<(String, &SuppliedFile)> = self
            .files
            .iter()
            .map(|file| (self.planning_location(&file.path), file))
            .filter(|((bucket, path), _)| *bucket == plan.bucket && wiki_root(path).is_none())
            .map(|((_, path), file)| (path, file))
            .collect();
        let linked = plan.links.iter().filter_map(|link| match &link.target {
            | LinkTarget::Project { path } if !path.is_empty() => Some((path.as_str(), link.text.trim())),
            | _ => None,
        });
        let found = linked.flat_map(|(target, text)| {
            let named = |path: &str, file: &SuppliedFile| {
                let folder = path.rsplit_once('/').map(|(folder, _)| folder);
                path == target || (folder == Some(target) && activities.contains_key(file.path.as_str()))
            };
            let files: Vec<&SuppliedFile> = located.iter().filter(|(path, file)| named(path, file)).map(|(_, file)| *file).collect();
            files.into_iter().map(move |file| (file, text))
        });
        found.fold(Vec::new(), |mut related: Vec<RelatedFile<'_>>, (file, text)| {
            if !related.iter().any(|known| known.file.path == file.path) {
                let value = activities.get(file.path.as_str());
                let named = value.and_then(|value| value["title"].as_str()).unwrap_or(text);
                related.push(RelatedFile {
                    file,
                    status: value.map(|value| activity_status(value).to_owned()),
                    title: Some(named).filter(|title| !title.is_empty()).unwrap_or(&file.path).to_owned(),
                });
            }
            related
        })
    }
    /// Source modes and project boundaries without parsing any plan text.
    pub fn planning_sources(&self) -> Vec<Source> {
        Portfolio::new(&self.planning_input(FileMode::Metadata)).sources
    }
    /// This window's changes since `base` put on top of `stored`, which another window saved meanwhile.
    ///
    /// Each file, validation result, bucket, source name and the selection keeps this window's state where it changed since `base`, and otherwise comes from `stored`, sharing its contents. A validation result stays only with the content it was computed for. What `stored` holds for a bucket whose prefix this window gave to another repository is left out. This workspace is returned as it is when the combination breaks a size, count or source rule.
    pub fn rebased(&self, base: &StorageBaseline, stored: &Self) -> Self {
        let unknown = (BTreeMap::new(), Self::default());
        let base_files = base.files.as_ref().unwrap_or(&unknown.0);
        let base = base.metadata.as_ref().unwrap_or(&unknown.1);
        let own_files = self.file_contents();
        let buckets = rebased_entries(&base.buckets, &self.buckets, &stored.buckets);
        let replaced = stored
            .buckets
            .iter()
            .filter(|(prefix, bucket)| buckets.get(*prefix).is_some_and(|kept| !kept.source.same_place(&bucket.source)))
            .map(|(prefix, _)| prefix.as_str())
            .collect::<BTreeSet<_>>();
        let kept = |path: &str| !replaced.contains(path.split_once('/').map_or(path, |(folder, _)| folder));
        let stored_files = stored.file_contents().into_iter().filter(|(path, _)| kept(path)).collect();
        let stored_names = stored.names.clone().into_iter().filter(|(folder, _)| kept(folder)).collect();
        let files = rebased_entries(base_files, &own_files, &stored_files);
        let validations = self
            .validations
            .keys()
            .chain(stored.validations.keys())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|path| {
                let held = files.get(path) == own_files.get(path);
                let changed = base_files.get(path) != own_files.get(path) || base.validations.get(path) != self.validations.get(path);
                let result = if held && changed {
                    self.validations.get(path)
                } else {
                    stored.validations.get(path).filter(|_| kept(path))
                };
                result.map(|result| (path.clone(), result.clone()))
            })
            .collect();
        let listed = |path: &&String| {
            let named = |bucket: &WorkspaceBucket| bucket.manifest.iter().any(|entry| entry.path == **path);
            files.contains_key(*path) || buckets.values().any(named)
        };
        let selected = if self.selected == base.selected {
            &stored.selected
        } else {
            &self.selected
        };
        let selected = selected
            .as_ref()
            .and_then(|path| [Some(path), self.selected.as_ref()].into_iter().flatten().find(listed))
            .cloned();
        let source = if self.source == base.source { &stored.source } else { &self.source };
        let next = Self {
            files: supplied_files(&files),
            names: rebased_entries(&base.names, &self.names, &stored_names),
            selected,
            skipped: if self.skipped == base.skipped { stored.skipped } else { self.skipped },
            source: source.clone(),
            validations,
            buckets,
        };
        next.restored().unwrap_or_else(|| self.clone())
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
                names: BTreeMap::new(),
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
        (checked.files == self.files && self.metadata_valid()).then_some(self)
    }
    /// Whether everything except files equals `other`.
    fn same_metadata(&self, other: &Self) -> bool {
        self.skipped == other.skipped
            && self.selected == other.selected
            && self.source == other.source
            && self.buckets == other.buckets
            && self.names == other.names
            && self.validations == other.validations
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
    /// Storage update against `saved`, or `None` when storage already holds this workspace.
    ///
    /// The update always lists files whose shared content differs from `saved` under `changed`;
    /// it adds the metadata under `workspace` only when the metadata differs, every path in order under `paths` only when the file set differs,
    /// and each bucket manifest that differs from the stored one under `manifests`, keyed by bucket.
    /// Nothing is cloned: the update borrows this workspace while it is serialized.
    pub fn storage_update(&self, saved: &StorageBaseline) -> Option<Value> {
        let stored = saved.files.as_ref();
        let metadata_changed = saved.metadata.as_ref().is_none_or(|metadata| !self.same_metadata(metadata));
        let paths_changed =
            stored.is_none_or(|files| files.len() != self.files.len() || !files.keys().zip(&self.files).all(|(path, file)| *path == file.path));
        let changed = self
            .files
            .iter()
            .filter(|file| {
                stored
                    .and_then(|files| files.get(&file.path))
                    .is_none_or(|content| !Arc::ptr_eq(content, &file.content))
            })
            .collect::<Vec<_>>();
        // Manifests are large and rarely change, so each is sent only when it differs from the stored one.
        let manifests = self
            .buckets
            .iter()
            .filter(|(prefix, bucket)| {
                let stored = saved.metadata.as_ref().and_then(|metadata| metadata.buckets.get(*prefix));
                !bucket.manifest.is_empty() && stored.is_none_or(|stored| stored.manifest != bucket.manifest)
            })
            .map(|(prefix, bucket)| (prefix.as_str(), &bucket.manifest))
            .collect::<BTreeMap<_, _>>();
        let validations_changed = saved.metadata.as_ref().is_none_or(|metadata| metadata.validations != self.validations);
        let persisted = metadata_changed || paths_changed || !changed.is_empty() || !manifests.is_empty();
        persisted.then(|| {
            let entries = [
                Some(("changed", serde_json::json!(changed))),
                (!manifests.is_empty()).then(|| ("manifests", serde_json::json!(manifests))),
                metadata_changed.then(|| {
                    let stored = StoredMetadata {
                        validations: validations_changed.then_some(&self.validations),
                        ..StoredMetadata::from(self)
                    };
                    ("workspace", serde_json::json!(stored))
                }),
                paths_changed.then(|| {
                    (
                        "paths",
                        serde_json::json!(self.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>()),
                    )
                }),
            ];
            Value::Object(entries.into_iter().flatten().map(|(key, value)| (key.to_owned(), value)).collect())
        })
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
    /// Add bodies fetched for `pending`, with paths relative to its bucket, keeping every file already held.
    ///
    /// Only paths the bucket's manifest lists and the workspace still lacks are added, so an edit made while the fetch ran is never replaced.
    /// `None` when the bucket was removed or moved to another commit meanwhile, or when a body is invalid or would exceed the workspace limits.
    pub fn with_bodies(&self, pending: &BucketEntries, files: Vec<SuppliedFile>) -> Option<Self> {
        let scope = format!("{}/", pending.prefix);
        let bucket = self.buckets.get(&pending.prefix).filter(|bucket| bucket.source == pending.source);
        let listed = bucket
            .map(|bucket| bucket.manifest.iter().map(|entry| entry.path.as_str()).collect::<BTreeSet<_>>())
            .unwrap_or_default();
        let present = self.files.iter().map(|file| file.path.as_str()).collect::<BTreeSet<_>>();
        let added = files
            .into_iter()
            .map(|file| SuppliedFile {
                path: format!("{scope}{}", file.path),
                content: file.content,
            })
            .filter(|file| listed.contains(file.path.as_str()) && !present.contains(file.path.as_str()))
            .collect::<Vec<_>>();
        let combined = self.files.iter().cloned().chain(added).collect::<Vec<_>>();
        let checked = Self::default().replace(Selection {
            files: combined.clone(),
            skipped: 0,
        });
        (bucket.is_some() && checked.files.len() == combined.len()).then(|| Self {
            files: checked.files,
            ..self.clone()
        })
    }
    /// Append or refresh a bucket atomically within the combined workspace limits.
    pub fn with_bucket(&self, selection: Selection, bucket: WorkspaceBucket) -> Result<Self, String> {
        let WorkspaceBucket {
            source,
            reference,
            file,
            storage,
            manifest,
        } = bucket;
        let base = self.namespaced();
        let existing = base
            .buckets
            .iter()
            .find(|(_, bucket)| bucket.source.same_place(&source))
            .map(|(prefix, _)| prefix.clone());
        let prefix = existing.clone().unwrap_or_else(|| base.next_bucket_prefix());
        let scope = format!("{prefix}/");
        let valid = Self::default().replace(selection.clone());
        // Entries describe accepted files only, and move into the bucket's namespace with them.
        let accepted = valid.files.iter().map(|file| file.path.as_str()).collect::<BTreeSet<_>>();
        let manifest = manifest
            .iter()
            .filter(|entry| accepted.contains(entry.path.as_str()))
            .map(|entry| (entry.path.as_str(), entry))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .map(|entry| ManifestEntry {
                path: format!("{scope}{}", entry.path),
                ..entry.clone()
            })
            .filter(ManifestEntry::is_valid)
            .collect::<Arc<[_]>>();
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
                let project = source.project_name().to_owned();
                let mut buckets = base.buckets;
                buckets.insert(
                    prefix.clone(),
                    WorkspaceBucket {
                        source,
                        reference,
                        file,
                        storage,
                        manifest,
                    },
                );
                Ok(Self {
                    buckets,
                    names: base.names,
                    selected,
                    validations,
                    skipped: selection.skipped,
                    ..checked
                }
                .with_default_name(&prefix, &project))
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
    /// Add and select a new file in the folder for `date`, numbering its name when that path is taken, without replacing loaded files.
    ///
    /// An index file keeps its name, since that makes it a project, and has its project folder numbered instead.
    pub fn with_local_file(&self, file: SuppliedFile, date: &str) -> Result<Self, String> {
        let base = self.namespaced();
        let plain = dated_path(&file.path, date);
        let (directory, name) = plain.rsplit_once('/').unwrap_or((date, plain.as_str()));
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name, ""));
        let project = if directory == date {
            format!("{date}/project")
        } else {
            directory.to_owned()
        };
        let numbered = (2..=FILE_COUNT.saturating_add(2)).map(|number| match extension {
            | _ if file.is_index() => format!("{project}-{number}/{name}"),
            | "" => format!("{directory}/{stem}-{number}"),
            | extension => format!("{directory}/{stem}-{number}.{extension}"),
        });
        core::iter::once(plain.clone())
            .chain(numbered)
            .find(|path| !base.files.iter().any(|existing| existing.path == *path))
            .ok_or_else(|| "No free name is available for this file".to_string())
            .and_then(|path| {
                let added = base.with_file(SuppliedFile {
                    path: path.clone(),
                    content: file.content,
                });
                added.map(|next| Self {
                    selected: Some(path),
                    ..next
                })
            })
    }
    /// Validated records that describe a project in its index file, which is what Portfolio lists.
    ///
    /// Other records, such as snapshots kept among a plan's assets, are not projects of their own.
    pub fn portfolio(&self) -> Vec<(&SuppliedFile, &Value)> {
        self.activities().into_iter().filter(|(file, _)| file.is_project()).collect()
    }
    /// Refresh a loaded bucket from `selection`, the files a reload fetched because they are new or their blob id changed.
    ///
    /// `reused` names bucket-relative files the reload did not fetch because their blob id is unchanged;
    /// they keep their current content, edited or not.
    /// `edited` holds workspace paths whose content differs from their upstream body or that have none.
    /// An edited file whose upstream changed keeps its local content and is returned as a [`RefreshConflict`], as is an edited file removed upstream;
    /// an unedited file removed upstream is dropped, and files added locally stay.
    /// Validation results of files whose content did not change are kept.
    /// A bucket not loaded yet, or saved before manifests existed, is replaced through [`Workspace::with_bucket`] with no conflicts.
    pub fn with_refresh(
        &self,
        selection: Selection,
        bucket: WorkspaceBucket,
        reused: &[String],
        edited: &BTreeSet<String>,
    ) -> Result<(Self, Vec<RefreshConflict>), String> {
        let base = self.namespaced();
        let held = base
            .buckets
            .iter()
            .find(|(_, held)| held.source.same_place(&bucket.source) && !held.manifest.is_empty())
            .map(|(prefix, held)| (format!("{prefix}/"), held.manifest.clone()));
        match held {
            | Some((scope, manifest)) => {
                let current = base
                    .files
                    .iter()
                    .filter_map(|file| file.path.strip_prefix(&scope).map(|path| (path, file)))
                    .collect::<BTreeMap<_, _>>();
                let upstream = manifest
                    .iter()
                    .filter_map(|entry| entry.path.strip_prefix(&scope))
                    .collect::<BTreeSet<_>>();
                let changed = |path: &str| edited.contains(&format!("{scope}{path}"));
                let listed = selection
                    .files
                    .iter()
                    .map(|file| file.path.as_str())
                    .chain(reused.iter().map(String::as_str))
                    .collect::<BTreeSet<_>>();
                let missing = reused.iter().any(|path| !current.contains_key(path.as_str()));
                let held_file = |path: &str, file: &SuppliedFile| SuppliedFile {
                    path: path.to_owned(),
                    content: file.content.clone(),
                };
                // A fetched file takes its upstream body unless it was edited locally into something else.
                let (mut conflicts, fetched) = selection.files.iter().fold((Vec::new(), Vec::new()), |(mut conflicts, mut files), file| {
                    let local = current
                        .get(file.path.as_str())
                        .filter(|local| changed(&file.path) && local.content != file.content);
                    match local {
                        | Some(local) => {
                            conflicts.push(RefreshConflict {
                                path: local.path.clone(),
                                upstream: Some(file.content.clone()),
                            });
                            files.push(held_file(&file.path, local));
                        }
                        | None => files.push(file.clone()),
                    }
                    (conflicts, files)
                });
                // Files the reload no longer lists: edited files and local additions stay, unedited upstream files go.
                let remaining = current
                    .iter()
                    .filter(|(path, _)| !listed.contains(*path) && (changed(path) || !upstream.contains(*path)))
                    .collect::<Vec<_>>();
                conflicts.extend(
                    remaining
                        .iter()
                        .filter(|(path, _)| upstream.contains(*path))
                        .map(|(_, file)| RefreshConflict {
                            path: file.path.clone(),
                            upstream: None,
                        }),
                );
                let files = fetched
                    .into_iter()
                    .chain(
                        reused
                            .iter()
                            .filter_map(|path| current.get(path.as_str()).map(|file| held_file(path, file))),
                    )
                    .chain(remaining.iter().map(|(path, file)| held_file(path, file)))
                    .collect::<Vec<_>>();
                let before = base.file_contents();
                let refreshed = Selection {
                    files,
                    skipped: selection.skipped,
                };
                if missing {
                    Err("The workspace changed while the bucket refreshed. Existing sources are unchanged; refresh again.".into())
                } else {
                    base.with_bucket(refreshed, bucket).map(|mut next| {
                        let unchanged = next
                            .files
                            .iter()
                            .filter(|file| {
                                file.path.starts_with(&scope) && before.get(&file.path).is_some_and(|content| Arc::ptr_eq(content, &file.content))
                            })
                            .filter_map(|file| base.validations.get(&file.path).map(|result| (file.path.clone(), result.clone())))
                            .collect::<Vec<_>>();
                        next.validations.extend(unchanged);
                        (next, conflicts)
                    })
                }
            }
            | None => base.with_bucket(selection, bucket).map(|next| (next, Vec::new())),
        }
    }
    /// Settle one refresh `conflict`: keep the local file, or take the upstream body, removing the file when upstream removed it.
    ///
    /// Selection and other files are kept. Fails only when the upstream body would break the workspace limits.
    pub fn with_resolution(&self, conflict: &RefreshConflict, resolution: Resolution) -> Result<Self, String> {
        match (resolution, conflict.upstream.clone()) {
            | (Resolution::Upstream, Some(content)) => {
                let file = SuppliedFile {
                    path: conflict.path.clone(),
                    content,
                };
                self.with_file(file)
            }
            | (Resolution::Upstream, None) => {
                let mut next = self.clone();
                next.files.retain(|file| file.path != conflict.path);
                next.validations.remove(&conflict.path);
                next.selected = next
                    .selected
                    .filter(|path| *path != conflict.path)
                    .or_else(|| next.files.first().map(|file| file.path.clone()));
                Ok(next)
            }
            | (Resolution::Both | Resolution::Local, _) => Ok(self.clone()),
        }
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
    /// This workspace with bucket `prefix` kept in `storage` mode; storage writes or drops its bodies on the next save.
    ///
    /// `None` when no bucket is loaded under `prefix`.
    pub fn with_storage(&self, prefix: &str, storage: BucketStorage) -> Option<Self> {
        self.buckets.get(prefix).map(|bucket| {
            let mut buckets = self.buckets.clone();
            buckets.insert(prefix.to_owned(), WorkspaceBucket { storage, ..bucket.clone() });
            Self { buckets, ..self.clone() }
        })
    }
    /// This workspace with another window's save applied: its metadata, then only the files it wrote or removed.
    ///
    /// Unchanged files keep their shared content. `None` when a written file or the result breaks a path, size, count or source rule, so the caller restores from storage in full instead.
    pub fn with_stored_changes(&self, changes: StoredChanges) -> Option<Self> {
        let StoredChanges { changed, removed, workspace } = changes;
        let changed_valid = workspace.files.is_empty() && changed.iter().all(|file| valid_path(&file.path) && file.stored_size().is_some());
        let removed = removed.iter().map(String::as_str).collect::<BTreeSet<_>>();
        let files = self
            .files
            .iter()
            .filter(|file| !removed.contains(file.path.as_str()))
            .cloned()
            .chain(changed)
            .map(|file| (file.path.clone(), file))
            .collect::<BTreeMap<_, _>>()
            .into_values()
            .collect();
        // Storage sends a manifest only when it changed, so a bucket with the same pinned source keeps the one already held.
        let buckets = workspace
            .buckets
            .into_iter()
            .map(|(prefix, bucket)| {
                let kept = self
                    .buckets
                    .get(&prefix)
                    .filter(|own| bucket.manifest.is_empty() && own.source == bucket.source)
                    .map(|own| Arc::clone(&own.manifest));
                let manifest = kept.unwrap_or(bucket.manifest);
                (prefix, WorkspaceBucket { manifest, ..bucket })
            })
            .collect();
        let next = Self { files, buckets, ..workspace };
        let within = next.files.len() <= FILE_COUNT && next.bytes() <= TOTAL_LIMIT;
        (changed_valid && within && next.metadata_valid()).then_some(next)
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
            next.names.remove(prefix);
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
    /// Nothing changes when the selection is empty, when the other folder's name already belongs to a loaded source, or when the
    /// combined workspace would exceed its limits.
    pub fn with_refreshed_folder(&self, folder: &str, selection: Selection) -> Result<Self, String> {
        let base = self.namespaced();
        let scope = format!("{folder}/");
        let fresh = Self::default().replace(selection);
        // Files already under the other folder's name would be deleted by its next refresh.
        let occupied = fresh
            .files
            .iter()
            .map(|file| source_key(&file.path))
            .find(|key| *key != folder && base.has_source(key));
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
        } else if let Some(name) = occupied {
            Err(format!(
                "A source with the folder name {name} is already loaded. Remove it first, or choose another folder. The loaded folder is unchanged."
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
            // A chosen name follows the source when the user picked another folder for it.
            let mut names = base.names;
            let renamed = names
                .remove(folder)
                .zip(fresh.files.first().map(|file| source_key(&file.path).to_owned()));
            names.extend(renamed.map(|(name, key)| (key, name)));
            Ok(Self {
                buckets: base.buckets,
                names,
                selected,
                skipped: fresh.skipped,
                source: None,
                validations,
                ..checked
            })
        }
    }
    /// Remove one top-level folder, or every loose file when `folder` is empty, while retaining other files, buckets and validation results; selection moves only when it was removed.
    pub fn without_folder(&self, folder: &str) -> Self {
        let files = self
            .files
            .iter()
            .filter(|file| source_key(&file.path) != folder)
            .cloned()
            .collect::<Vec<_>>();
        let removed = self.selected.as_ref().is_some_and(|path| source_key(path) == folder);
        let selected = if removed {
            files
                .iter()
                .find(|file| !MimeType::from(file.path.as_str()).is_image())
                .map(|file| file.path.clone())
        } else {
            self.selected.clone()
        };
        let mut names = self.names.clone();
        names.remove(folder);
        Self {
            names,
            validations: self
                .validations
                .iter()
                .filter(|(path, _)| source_key(path) != folder)
                .map(|(path, value)| (path.clone(), value.clone()))
                .collect(),
            files,
            selected,
            ..self.clone()
        }
    }
}
impl WorkspaceBucket {
    /// Loader scope that reproduces this bucket from [`Self::load_url`]: `wiki` for a `.wiki` folder loaded from a repository URL
    /// on its default branch, whose URL cannot name the folder without a branch; `bucket` otherwise.
    pub fn load_scope(&self) -> &'static str {
        let root_wiki = self.reference.is_empty() && self.source.path == ".wiki";
        if root_wiki {
            "wiki"
        } else {
            "bucket"
        }
    }
    /// Repository loader URL retaining the branch and file or directory selection; load it with [`Self::load_scope`].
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
                    (path.is_empty() || self.load_scope() == "wiki").then(|| format!("https://{root}/{project}"))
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
    /// Whether every manifest entry is valid and inside the `prefix` namespace, within the file count.
    fn manifest_valid(&self, prefix: &str) -> bool {
        let scope = format!("{prefix}/");
        self.manifest.len() <= FILE_COUNT && self.manifest.iter().all(|entry| entry.is_valid() && entry.path.starts_with(&scope))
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
                | MimeType::Jsonc
                | MimeType::LdJson
                | MimeType::RdfXml
                | MimeType::Toml
                | MimeType::Turtle
                | MimeType::Yaml
                | MimeType::Zon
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
    /// Last segment of the project path, as the provider shows the project's own name.
    pub fn project_name(&self) -> &str {
        self.project.rsplit('/').find(|part| !part.is_empty()).unwrap_or(&self.project)
    }
    /// Whether `other` names the same repository location at any revision, so loading it refreshes this bucket.
    pub fn same_place(&self, other: &Self) -> bool {
        self.kind == other.kind && self.host == other.host && self.project == other.project && self.path == other.path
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
/// Parse a document as JSONC or YAML when its path names one of them and as JSON otherwise; parse failures have no value.
pub fn document(path: &str, content: &str) -> Option<Value> {
    match MimeType::from(path) {
        | MimeType::Jsonc => parse_to_serde_value::<Value>(content, &ParseOptions::strict_jsonc()).ok(),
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
/// One scheme label for each unique explicit PID in validated records.
pub fn identifier_labels(records: &[(&SuppliedFile, &Value)]) -> impl Iterator<Item = String> {
    identifier_types(records).into_values().map(|kind| kind.label().to_owned())
}
fn identifier_types(records: &[(&SuppliedFile, &Value)]) -> BTreeMap<String, PID> {
    let direct = records.iter().flat_map(|(_, value)| own_identifiers(value));
    let direct = direct
        .filter_map(|(_, identifier)| identifier)
        .filter(|identifier| identifier.kind.supports_discovery());
    let typed = records.iter().flat_map(|(_, value)| {
        ["organizations", "contributors"]
            .into_iter()
            .flat_map(move |field| many(metadata(value, field)))
            .flat_map(entity_identifiers)
            .filter_map(|(scheme, value)| {
                let kind = scheme.map(PID::infer).unwrap_or_default();
                let value = value.to_owned();
                Identifier { kind, value }.normalized()
            })
    });
    direct
        .chain(typed)
        .map(|identifier| (identifier.identity_key(), identifier.kind))
        .fold(BTreeMap::new(), |mut types, (key, kind)| {
            types.entry(key).or_insert(kind);
            types
        })
}
/// Identifiers of an organization or person with the scheme of each one, or the ROR of an organization written as only that.
pub fn entity_identifiers(entity: &Value) -> Vec<(Option<&str>, &str)> {
    let ror = entity.as_str().filter(|text| text.trim().starts_with(DEFAULT_ROR_SCHEMA_URI));
    let listed = entity.get("identifiers").map(many).unwrap_or_default().into_iter();
    let listed = listed.filter_map(|identifier| {
        let scheme = ["scheme", "schemeUri"]
            .iter()
            .find_map(|key| identifier.get(*key).and_then(Value::as_str));
        identifier.get("value").and_then(Value::as_str).map(|value| (scheme, value))
    });
    ror.map(|text| (Some("ROR"), text)).into_iter().chain(listed).collect()
}
/// Text of an identifier that is written as text, as an object with a `value`, or as a RAiD object with an `id`.
pub fn identifier_text(value: &Value) -> Option<&str> {
    let fields = value.get("id").or_else(|| value.get("value"));
    fields.unwrap_or(value).as_str()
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
/// Text of each identifier in `pid` and `raid`, with the identifier when it is well formed.
pub fn own_identifiers(activity: &Value) -> Vec<(&str, Option<Identifier>)> {
    let raid = identifier_text(metadata(activity, "raid"));
    let project = raid.map(|text| ActivityRaid::from(text.to_owned()));
    let own = many(metadata(activity, "pid")).into_iter().filter_map(|entry| {
        let field = |name: &str| entry.get(name).and_then(Value::as_str).map(str::to_owned);
        identifier_text(entry).map(|text| {
            let typed = TypedIdentifier::init()
                .value(text)
                .maybe_scheme(field("scheme"))
                .maybe_scheme_uri(field("schemeUri"))
                .build();
            (text, typed.recognize(project.as_ref()))
        })
    });
    let raid = raid.map(|text| (text, TypedIdentifier::init().value(text).scheme("RAiD").build().recognize(None)));
    own.chain(raid).filter(|(text, _)| !text.trim().is_empty()).collect()
}
/// Text of one keyword that names a topic, whether it is written as text or as an object.
///
/// Models from the ACORN catalog, such as an aircraft, are not topics.
pub fn topic(keyword: &Value) -> Option<&str> {
    let text = match keyword.get("subjectScheme").and_then(Value::as_str) {
        | Some("ACORN model") => None,
        | _ => keyword.get("subject").unwrap_or(keyword).as_str(),
    };
    text.map(str::trim).filter(|text| !text.is_empty())
}
fn metadata<'a>(value: &'a Value, field: &str) -> &'a Value {
    value.get("meta").and_then(|meta| meta.get(field)).unwrap_or(&Value::Null)
}
/// `stored` with the entries that `own` added, changed or removed since `base`.
fn rebased_entries<T: Clone + PartialEq>(base: &BTreeMap<String, T>, own: &BTreeMap<String, T>, stored: &BTreeMap<String, T>) -> BTreeMap<String, T> {
    own.keys()
        .chain(stored.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|key| {
            let (held, saved) = (own.get(key), stored.get(key));
            let kept = if held == base.get(key) || held == saved { saved } else { held };
            kept.map(|entry| (key.clone(), entry.clone()))
        })
        .collect()
}
fn supplied_files(contents: &BTreeMap<String, Arc<str>>) -> Vec<SuppliedFile> {
    let file = |(path, content): (&String, &Arc<str>)| SuppliedFile {
        path: path.clone(),
        content: Arc::clone(content),
    };
    contents.iter().map(file).collect()
}
/// Reject traversal, absolute paths, unsupported extensions and paths deeper than 20 segments.
///
/// PDF, Pikchr and text-like planning assets ([`MimeType::is_text_asset`]) are accepted only inside a `.wiki` directory.
pub fn valid_path(path: &str) -> bool {
    WorkspacePath::from(path).is_valid()
}
