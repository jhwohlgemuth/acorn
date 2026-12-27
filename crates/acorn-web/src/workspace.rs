use crate::dashboard::{ChartSegment, DashboardTile, DonutTile, GridCell, MetricTile, TileLayout, PORTFOLIO_TILES};
use crate::details::{self, Detail};
use crate::label::{Label, TagLabel};
use crate::planning::bookmarks::{ActivityBookmark, ActivityBookmarks, BookmarkToggle};
use crate::presentations::PresentationButton;
use crate::results::PidBadge;
use crate::saved_data::{SavedNote, StorageStatus};
use crate::script;
use crate::source_naming::{name_new_sources, rename_id, rename_source, SourceNaming};
use crate::ui::{execute, validate_files, ChoiceField, EmptyPage, FileInput, Icon, Route, SegmentedChoice, TemplatePicker, UrlFileInput};
use crate::view_memory;
use crate::window_sync;
use acorn_core::util::MimeType;
use acorn_schema::planning::{wiki_root, Source, SourceMode};
use acorn_schema::util::constants::app::PLANNING_ROOT;
use acorn_web::acre_buckets::ConfiguredBucket;
use acorn_web::deck::DeckSelection;
use acorn_web::search::ui::SearchField;
use acorn_web::util::constants::session::{FILE_COUNT, FILE_LIMIT, LIMITS_LABEL, TOTAL_LIMIT};
use acorn_web::util::constants::SKIPPED_FOLDER_LIMIT;
use acorn_web::{
    operations::{Request, Tool},
    presentation::{items, text},
    research_index::{CatalogSort, Project},
    search::{SearchOptions, SearchPattern},
    session::{
        self, BodyState, BucketStorage, FileSet, ManifestEntry, RefreshConflict, Resolution, Selection, SuppliedFile, Workspace, WorkspaceBucket,
    },
};
use alloc::collections::{BTreeMap, BTreeSet};
use dioxus::prelude::*;
use serde_json::{json, Value};
use strum::IntoEnumIterator;

/// Keys of a remote-loader result that describe the download rather than its [`Selection`].
const BUCKET_RESULT_KEYS: [&str; 6] = ["file", "reasons", "reference", "rejected", "source", "unavailable"];
/// Download reasons that mark a bucket result as incomplete or over a limit.
const DOWNLOAD_LIMIT_REASONS: [&str; 3] = ["fileLimit", "invalidContent", "totalLimit"];
const FILE_KIND_FILTERS: [(Option<MimeType>, &str, &str, &str); 7] = [
    (Some(MimeType::Json), "json", "JSON", "JSON files"),
    (Some(MimeType::Yaml), "yaml", "YAML", "YAML files"),
    (Some(MimeType::Toml), "toml", "TOML", "TOML files"),
    (Some(MimeType::Markdown), "markdown", "Markdown", "Markdown files"),
    (Some(MimeType::Text), "text", "Text", "Text files"),
    (None, "image", "Images", "Image files"),
    (None, "other", "Other", "Other files"),
];
const IDENTIFIER_COLOR_COUNT: usize = 8;
/// Storage mode the load dialog offers first: the default until a person chooses another, then that choice for the rest of the session.
static LOAD_STORAGE: GlobalSignal<BucketStorage> = Signal::global(BucketStorage::default);
pub(crate) const TAG_COLOR_COUNT: usize = 8;
/// Outcome shown by the home loader status banner.
#[derive(Clone, Copy, Debug, PartialEq)]
enum LoadTone {
    Error,
    Loading,
    Success,
    Warning,
}
#[derive(Clone, Default, serde::Deserialize)]
pub(crate) struct BucketHistory {
    repositories: Vec<String>,
    refs: Vec<String>,
}
/// Visible, non-color label for a planning source mode; the schema's own `Display` is its kebab-case value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ModeLabel(pub(crate) SourceMode);
/// A selection from the workspace file picker or a drop, with the single opened file that may be an ACRE configuration.
#[derive(Clone, Debug, Default, serde::Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct PickedSelection {
    /// The one top-level file opened, when its extension could be an ACRE configuration.
    #[serde(default)]
    configuration: Option<SuppliedFile>,
    /// Files the workspace accepted.
    files: Vec<SuppliedFile>,
    /// Entries skipped before content crossed the browser bridge.
    skipped: usize,
}
/// One downloaded repository bucket merged into a copy of a workspace, before JSON validation and commit.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StagedBucket {
    /// Edited files whose upstream changed or disappeared in a refresh; each keeps its local content until settled.
    pub(crate) conflicts: Vec<RefreshConflict>,
    /// Number of files the repository returned for this bucket.
    pub(crate) downloaded: usize,
    /// The base workspace with the bucket added or refreshed; the live workspace is untouched.
    pub(crate) workspace: Workspace,
}
impl LoadTone {
    fn icon(self) -> &'static str {
        match self {
            | Self::Error | Self::Warning => "alert",
            | Self::Loading => "info",
            | Self::Success => "check",
        }
    }
    fn name(self) -> &'static str {
        match self {
            | Self::Error => "error",
            | Self::Loading => "loading",
            | Self::Success => "success",
            | Self::Warning => "warning",
        }
    }
    fn title(self) -> &'static str {
        match self {
            | Self::Error => "Load failed",
            | Self::Loading => "Loading",
            | Self::Success => "Content loaded",
            | Self::Warning => "Loaded with skipped entries",
        }
    }
}
impl core::fmt::Display for ModeLabel {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let label = match self.0 {
            | SourceMode::ProjectWithWiki => "Project with planning wiki",
            | SourceMode::ProjectWithoutWiki => "Project without planning wiki",
            | SourceMode::StandaloneWiki => "Standalone planning wiki",
        };
        formatter.write_str(label)
    }
}
impl PickedSelection {
    /// Separate a recognized ACRE configuration from the files to load.
    ///
    /// The opened file is a configuration when [`ConfiguredBucket::recognize`] finds buckets in it;
    /// the result then names the file and its buckets, and the selection should not replace the workspace.
    /// Otherwise only the selection remains.
    pub(crate) fn split(self) -> (Option<(String, Vec<ConfiguredBucket>)>, Selection) {
        let recognized = self
            .configuration
            .and_then(|file| ConfiguredBucket::recognize(&file.path, &file.content).map(|buckets| (file.path, buckets)));
        let selection = Selection {
            files: self.files,
            skipped: self.skipped,
        };
        (recognized, selection)
    }
}
impl StagedBucket {
    /// Add the next bucket of a configured batch to this staged workspace.
    ///
    /// `response` is the bucket loader's reply: an object with an `error` message, an object whose `ok` result and `manifest` are merged with
    /// [`StagedBucket::stage`] in `storage` mode, or a transport failure.
    /// Any refusal names `label` and says that nothing from the batch was added, so the first failure ends the batch with the live workspace unchanged.
    pub(crate) fn fold(self, label: &str, response: Result<Value, String>, storage: BucketStorage) -> Result<Self, String> {
        let loaded =
            response
                .map_err(|_| "Could not load this repository.".to_string())
                .and_then(|value| match value.get("error").and_then(Value::as_str) {
                    | Some(error) => Err(error.to_owned()),
                    | None => Ok(value),
                });
        loaded
            .and_then(|value| {
                let ok = value.get("ok").unwrap_or(&Value::Null);
                Self::stage(&self.workspace, ok, value.get("manifest").unwrap_or(&Value::Null), storage)
            })
            .map(|next| Self {
                conflicts: Vec::new(),
                downloaded: self.downloaded.saturating_add(next.downloaded),
                workspace: next.workspace,
            })
            .map_err(|reason| format!("Loading stopped at {label}. No bucket from this configuration was added. {reason}"))
    }
    /// Give the buckets that are not in `known` the name their configuration declares, keeping the project name when it has none.
    pub(crate) fn named(self, known: &BTreeSet<String>, name: Option<&str>) -> Self {
        let mut workspace = self.workspace;
        let added = workspace
            .buckets
            .keys()
            .filter(|prefix| !known.contains(*prefix))
            .cloned()
            .collect::<Vec<_>>();
        if let Some(name) = name.filter(|name| !name.trim().is_empty()) {
            added.iter().for_each(|prefix| {
                let available = workspace.available_name(prefix, name);
                workspace.names.insert(prefix.clone(), available);
            });
        }
        Self { workspace, ..self }
    }
    /// Merge one remote-loader `ok` result onto `base` as a bucket kept in `storage` mode, described by the loader's `manifest`.
    ///
    /// An invalid or missing manifest leaves the bucket without one, and storage then describes it from its files.
    /// The result is refused when it lists no files, is not a valid [`Selection`], reports an unavailable download or a
    /// limit or content rejection, lacks repository provenance, or would push the combined workspace over its limits.
    /// Each refusal is the message the bucket loader shows, and `base` is never changed.
    pub(crate) fn stage(base: &Workspace, loaded: &Value, manifest: &Value, storage: BucketStorage) -> Result<Self, String> {
        Self::parsed(loaded, manifest, storage, false).and_then(|(selection, bucket)| {
            let downloaded = selection.files.len();
            base.with_bucket(selection, bucket).map(|workspace| Self {
                conflicts: Vec::new(),
                downloaded,
                workspace,
            })
        })
    }
    /// The selection and bucket of one remote-loader `ok` result, or the refusal [`StagedBucket::stage`] describes.
    ///
    /// `reused` accepts a result with no fetched file, as a refresh that found every blob id unchanged returns.
    fn parsed(loaded: &Value, manifest: &Value, storage: BucketStorage, reused: bool) -> Result<(Selection, WorkspaceBucket), String> {
        let entries = serde_json::from_value::<Vec<ManifestEntry>>(manifest.clone()).unwrap_or_default();
        let bucket = serde_json::from_value::<WorkspaceBucket>(
            json!({"source":loaded.get("source"),"reference":loaded.get("reference"),"file":loaded.get("file"),"storage":storage,"manifest":entries}),
        );
        let unavailable = loaded.get("unavailable").and_then(Value::as_u64).unwrap_or(0);
        let reasons = loaded.get("reasons");
        let limited = DOWNLOAD_LIMIT_REASONS
            .iter()
            .any(|key| reasons.and_then(|reasons| reasons.get(key)).and_then(Value::as_u64).unwrap_or(0) > 0);
        let incomplete = unavailable > 0 || limited;
        let rejected = rejected_summary(loaded.get("rejected"));
        let refusal = format!(
            "The download was incomplete or exceeded limits ({}). Existing buckets are unchanged; resolve these files before retrying: {rejected}",
            LIMITS_LABEL
        );
        let fields = loaded.as_object().map(|object| {
            object
                .iter()
                .filter(|(key, _)| !BUCKET_RESULT_KEYS.contains(&key.as_str()))
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect()
        });
        let selection = fields.map_or_else(|| loaded.clone(), Value::Object);
        let bucket = bucket.map_err(|_| "Repository provenance or refresh selection is missing".to_string());
        match serde_json::from_value::<Selection>(selection) {
            | Ok(selection) if selection.files.is_empty() && !reused => {
                Err("No supported files were found in this bucket. Your previous session is unchanged.".into())
            }
            | Ok(_) if incomplete => Err(refusal),
            | Ok(selection) => bucket.map(|bucket| (selection, bucket)),
            | Err(_) => Err("The repository returned an invalid file selection. Your previous session is unchanged.".into()),
        }
    }
    /// Merge a remote-loader `reply` (`ok`, `manifest` and `reused`) onto `base`, refreshing the bucket in place when it is loaded.
    ///
    /// Files the reload did not fetch keep their content, and `edited` (saved paths that differ from upstream) decides which
    /// changed files become conflicts, as [`Workspace::with_refresh`] describes. Refusals are those of [`StagedBucket::stage`].
    pub(crate) fn refresh(base: &Workspace, reply: &Value, storage: BucketStorage, edited: &BTreeSet<String>) -> Result<Self, String> {
        let reused = serde_json::from_value::<Vec<String>>(reply.get("reused").cloned().unwrap_or_default()).unwrap_or_default();
        let loaded = reply.get("ok").unwrap_or(&Value::Null);
        Self::parsed(loaded, reply.get("manifest").unwrap_or(&Value::Null), storage, !reused.is_empty()).and_then(|(selection, bucket)| {
            let downloaded = selection.files.len();
            base.with_refresh(selection, bucket, &reused, edited).map(|(workspace, conflicts)| Self {
                conflicts,
                downloaded,
                workspace,
            })
        })
    }
    /// Validate the staged JSON files that have no validation yet, and return the workspace ready to commit.
    pub(crate) async fn validated(self) -> Workspace {
        let mut next = self.workspace;
        let pending = next
            .files
            .iter()
            .filter(|file| !next.validations.contains_key(&file.path) && matches!(MimeType::from(file.path.as_str()), MimeType::Json))
            .cloned()
            .collect();
        let validations = validate_files(pending).await;
        next.validations.extend(
            validations
                .into_iter()
                .map(|(path, result)| (path, result.unwrap_or_else(|message| json!({"valid":false,"error":message})))),
        );
        next
    }
}
/// Keywords listed in an activity's own metadata.
pub(crate) fn activity_keywords(value: &Value) -> BTreeSet<&str> {
    session::many(value.pointer("/meta/keywords").unwrap_or(&Value::Null))
        .into_iter()
        .filter_map(Value::as_str)
        .collect()
}
/// Status of a research activity with its icon.
#[component]
pub(crate) fn ActivityStatus(status: String) -> Element {
    let (icon, label) = match status.as_str() {
        | "active" => ("play", "Active"),
        | "canceled" => ("x", "Canceled"),
        | "completed" => ("check", "Completed"),
        | "paused" => ("pause", "Paused"),
        | _ => ("info", status.as_str()),
    };
    rsx! { span { class: "catalog-activity-status", "data-status": status.as_str(), Icon { name: icon } "{label}" } }
}
/// JSON files, the files Portfolio batch actions read.
pub(crate) fn batch_files(files: &[SuppliedFile]) -> Vec<SuppliedFile> {
    files
        .iter()
        .filter(|file| matches!(MimeType::from(file.path.as_str()), MimeType::Json))
        .cloned()
        .collect()
}
/// Run one operation on each file in turn, using `template` for every setting except the input.
async fn batch_results(tool: Tool, template: Request, files: &[SuppliedFile]) -> Vec<(String, Result<Value, String>)> {
    let mut results = Vec::with_capacity(files.len());
    for file in files {
        let result = execute(
            tool,
            Request {
                input: file.content.to_string(),
                ..template.clone()
            },
        )
        .await;
        results.push((file.path.clone(), result));
    }
    results
}
#[component]
fn BucketSources(loading: bool, onrefresh: EventHandler<(String, String, &'static str, BucketStorage)>) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let storage_status = use_context::<Signal<StorageStatus>>();
    // Bytes each bucket keeps in browser storage, read again after every save.
    let kept = use_resource(move || async move {
        // Copied, not borrowed: a borrow held across the await below panics when a save sets the status meanwhile.
        let _saved = storage_status();
        script::stored_bucket_bytes().await.unwrap_or_default()
    });
    // Bucket whose storage mode is changing, with files fetched so far and the total to fetch.
    let mut changing = use_signal(|| None::<(String, u64, usize)>);
    let mut mode_error = use_signal(String::new);
    // A kept copy needs every body, so promotion to `Saved` fetches the missing ones first and keeps the mode unless all arrive.
    // Storage then writes or drops the bucket's bodies on the next save, in one transaction with the mode.
    let change = move |prefix: String, storage: BucketStorage| {
        spawn(async move {
            mode_error.set(String::new());
            let pending = workspace
                .peek()
                .bodies(BodyState::Pending)
                .into_iter()
                .find(|bucket| bucket.prefix == prefix && storage == BucketStorage::Saved);
            let fetched = match pending {
                | Some(pending) => {
                    let total = pending.entries.len();
                    changing.set(Some((prefix.clone(), 0, total)));
                    let shown = prefix.clone();
                    let answer = script::hydrate_bucket(&pending, false, move |progress| {
                        let completed = progress.get("completed").and_then(Value::as_u64).unwrap_or(0);
                        changing.set(Some((shown.clone(), completed, total)));
                    })
                    .await
                    .unwrap_or_default();
                    let files = serde_json::from_value::<Vec<SuppliedFile>>(answer.get("files").cloned().unwrap_or_default()).unwrap_or_default();
                    let failures = answer.get("unavailable").and_then(Value::as_array).cloned().unwrap_or_default();
                    let reason = failures
                        .first()
                        .and_then(|failure| failure.get("reason"))
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    if failures.is_empty() {
                        workspace.peek().with_bodies(&pending, files)
                    } else {
                        mode_error.set(format!(
                            "{} files could not be fetched, so {} keeps its mode. {reason}",
                            failures.len(),
                            workspace.peek().source_name(&prefix)
                        ));
                        None
                    }
                }
                | None => Some(workspace.peek().clone()),
            };
            if let Some(next) = fetched.and_then(|next| next.with_storage(&prefix, storage)) {
                let content = next.content();
                if next.selected_file().is_some() && *input.peek() != content {
                    input.set(content);
                }
                workspace.set(next);
            }
            changing.set(None);
        });
    };
    let snapshot = workspace();
    let sources = snapshot.planning_sources();
    let buckets = snapshot
        .bucket_list()
        .into_iter()
        .map(|(prefix, bucket)| {
            let wikis = sources
                .iter()
                .filter(|source| source.wiki.is_some() && source.bucket.as_ref().is_some_and(|value| value.name == prefix))
                .count();
            let (count, bytes) = snapshot
                .files
                .iter()
                .filter(|file| snapshot.source_for(&file.path).is_some_and(|(source, _)| source == &bucket.source))
                .fold((0_usize, 0_usize), |(count, bytes), file| {
                    (count.saturating_add(1), bytes.saturating_add(file.size()))
                });
            let stored = kept.read().as_ref().and_then(|kept| kept.get(&prefix).copied());
            (prefix, bucket, count, bytes, wikis, stored)
        })
        .collect::<Vec<_>>();
    let bucket_count = buckets.len();
    let bucket_label = match bucket_count {
        | 1 => "1 bucket".to_string(),
        | count => format!("{count} buckets"),
    };
    let file_count = snapshot.files.len();
    let file_limit = FILE_COUNT;
    let file_usage = format!("{file_count} / {file_limit}");
    let storage_bytes = snapshot.bytes();
    let storage_limit = TOTAL_LIMIT;
    let storage_usage = format!("{:.1} / {} MiB", storage_bytes as f64 / 1_048_576.0, storage_limit / 1_048_576);
    rsx! {
        if !buckets.is_empty() {
            details { class: "card bucket-sources", open: true, "aria-label": "Loaded repository sources",
                summary { class: "bucket-sources-summary",
                    h2 { Icon { name: "database" } "Repository sources" }
                    span { class: "bucket-sources-count", "{bucket_label}" }
                }
                div { class: "bucket-sources-body",
                    dl { class: "bucket-sources-overview", "aria-label": "Repository source capacity",
                        div { dt { "Sources" } dd { "{bucket_count}" } }
                        div { dt { span { "Files" } span { class: "bucket-capacity-value", "{file_usage}" } } dd { progress { value: "{file_count}", max: "{file_limit}", title: "{file_usage}", "aria-label": "Files: {file_usage}" } } }
                        div { dt { span { "Storage" } span { class: "bucket-capacity-value", "{storage_usage}" } } dd { progress { value: "{storage_bytes}", max: "{storage_limit}", title: "{storage_usage}", "aria-label": "Storage: {storage_usage}" } } }
                    }
                    if !mode_error().is_empty() { p { class: "error", role: "alert", "{mode_error}" } }
                    for (prefix, bucket, count, bytes, wikis, stored) in buckets {
                        div { class: "bucket-source", key: "{prefix}",
                            div { class: "bucket-source-heading",
                                div { class: "bucket-source-identity",
                                    strong { "{snapshot.source_name(&prefix)}" }
                                    p { class: "bucket-source-location", "{bucket.source.host}/{bucket.source.project}" }
                                    p { class: "bucket-source-provenance",
                                        if !bucket.source.path.is_empty() { span { "Path " code { "{bucket.source.path}" } } }
                                        span { "Revision " code { "{bucket.source.revision.chars().take(12).collect::<String>()}" } }
                                    }
                                }
                                span { class: "bucket-source-size", "{count} files · {bytes / 1024} KiB"
                                    if wikis > 0 { span { class: "bucket-source-planning", " · " Icon { name: "planning" } "{wikis} planning " if wikis == 1 { "wiki" } else { "wikis" } } }
                                    if let Some(stored) = stored { span { class: "bucket-source-kept", " · {stored / 1024} KiB kept locally" } }
                                }
                            }
                            div { class: "bucket-source-mode",
                                ChoiceField { label: "Keep", value: bucket.storage.name().to_owned(), disabled: loading || changing().is_some(), choices: BucketStorage::ALL.iter().map(|mode| (mode.name().to_owned(), mode.label().to_owned(), mode.description())).collect(), width: 140, widths: Vec::new(), onchange: {
                                    let prefix = prefix.clone();
                                    move |value: String| change(prefix.clone(), BucketStorage::named(&value))
                                } }
                                if let Some((busy, completed, total)) = changing() { if busy == prefix {
                                    div { class: "bucket-source-progress", role: "status",
                                        span { class: "bucket-source-progress-label", Icon { name: "download" } strong { "Fetching files" } span { "{completed} of {total} from the pinned commit" } }
                                        progress { value: "{completed}", max: "{total}", "aria-label": "Files fetched: {completed} of {total}" }
                                    }
                                } }
                            }
                            crate::snapshot::SnapshotSave { source: Some(bucket.source.clone()), disabled: loading }
                            div { class: "actions bucket-source-actions",
                                button { id: rename_id(&prefix), r#type: "button", disabled: loading, title: "Change the name shown on Home and in Planning", onclick: {
                                    let prefix = prefix.clone();
                                    move |_| rename_source(&prefix)
                                }, "Rename…" }
                                button { disabled: loading || bucket.load_url().is_none(), title: if bucket.load_url().is_none() { "Reload the original URL to restore this older bucket's branch selection" } else { "Review and refresh this source" }, onclick: move |_| {
                                    if let Some(url) = bucket.load_url() { onrefresh.call((url, bucket.reference.clone(), bucket.load_scope(), bucket.storage)); }
                                }, "Refresh…" }
                                button { class: "danger", disabled: loading, onclick: move |_| {
                                    let next = workspace().without_bucket(&prefix); input.set(next.content()); workspace.set(next);
                                }, "Remove bucket" }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn file_kind(file: &SuppliedFile) -> &'static str {
    let mime = MimeType::from(file.path.as_str());
    FILE_KIND_FILTERS
        .iter()
        .find(|(filter, _, _, _)| filter.as_ref() == Some(&mime))
        .map(|(_, value, _, _)| *value)
        .unwrap_or(if mime.is_image() { "image" } else { "other" })
}
pub(crate) fn file_loadable(file: &SuppliedFile, tool: Tool) -> bool {
    let mime = MimeType::from(file.path.as_str());
    !MimeType::from(file.path.as_str()).is_media()
        && file.content.len() <= tool.limit()
        && match tool {
            | Tool::Activity | Tool::Fair => matches!(mime, MimeType::Json),
            | Tool::Format => matches!(
                mime,
                MimeType::Cff
                    | MimeType::Json
                    | MimeType::Jsonc
                    | MimeType::LdJson
                    | MimeType::Markdown
                    | MimeType::RdfXml
                    | MimeType::Toml
                    | MimeType::Turtle
                    | MimeType::Yaml
                    | MimeType::Zon
            ),
            | Tool::Standard | Tool::Crosswalk => MimeType::from(file.path.as_str()).format_name().is_some(),
            | _ => true,
        }
}
#[component]
fn FileTree(
    paths: Vec<String>,
    prefix: String,
    descending: bool,
    tool: Option<Tool>,
    onselect: Option<EventHandler<SuppliedFile>>,
    #[props(default)] modes: BTreeMap<String, SourceMode>,
    #[props(default)] edited: BTreeSet<String>,
) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let children = tree_children(&paths, &prefix, descending);
    rsx! { ul { class: "file-tree", for (is_file, name) in children {
        {let path = format!("{prefix}{name}");
        let thumbnail = workspace.read().image_src(&path);
        let viewable = !MimeType::from(path.as_str()).is_pdf();
        let loadable = viewable && workspace.read().files.iter().find(|file| file.path == path).is_some_and(|file| tool.is_none_or(|tool| file_loadable(file, tool)));
        let wiki = planning_folder(&name);
        let mode = modes.get(&path).copied();
        // A top-level folder shows its source's name; its tooltip keeps the folder that paths and links use.
        let label = if prefix.is_empty() && !is_file { workspace.read().source_name(&name) } else { name.clone() };
        let folder = if label == name { String::new() } else { format!("Workspace folder {name}") };
        let folder_title = [folder, folder_title(wiki, mode)].into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" · ");
        rsx! { li {
            if is_file { button { class: "file-leaf", disabled: !loadable, title: if loadable { "" } else if viewable { "This file cannot be loaded into this page" } else { "PDF planning assets open from plan details" }, "aria-pressed": workspace.read().selected.as_deref() == Some(path.as_str()), onclick: move |_| {
                if loadable {
                    let snapshot = workspace();
                    if let Some(file) = snapshot.files.iter().find(|file| file.path == path) {
                        if tool.is_some() {
                            if let Some(onselect) = onselect { onselect.call(file.clone()); } else { input.set(file.content.to_string()); }
                        } else { details::open(drawer, Detail::file(file, &snapshot)); }
                        if !MimeType::from(file.path.as_str()).is_media() { workspace.write().selected = Some(path.clone()); }
                    }
                }
            }, if let Some(thumbnail) = thumbnail { img { class: "file-thumb", src: thumbnail, alt: "" } } else { Icon { name: "file" } } "{name}"
                if edited.contains(&path) { span { class: "file-changed", title: "Edited here; differs from the repository", "changed locally" } }
            } }
            else { details { class: if wiki { "tree-folder wiki-folder" } else { "tree-folder" }, "data-source-mode": mode.map(|mode| mode.to_string()).unwrap_or_default(),
                summary { title: "{folder_title}",
                    if wiki { Icon { name: "planning" } } else { Icon { name: "folder-open" } }
                    span { class: "tree-folder-name", "{label}" }
                    if wiki { span { class: "wiki-badge", "Planning wiki" } }
                    if let Some(mode) = mode { span { class: "source-mode-badge", "{ModeLabel(mode)}" } }
                }
                FileTree { paths: paths.clone(), prefix: format!("{path}/"), descending, tool, onselect, modes: modes.clone(), edited: edited.clone() }
            } }
        }}}
    } } }
}
/// Workspace folders labeled with their planning source mode, only when a planning wiki is loaded.
pub(crate) fn folder_modes(workspace: &Workspace, sources: &[Source]) -> BTreeMap<String, SourceMode> {
    let planning = sources.iter().any(|source| source.wiki.is_some());
    sources
        .iter()
        .filter(|_| planning)
        .filter_map(|source| workspace.planning_folder(source).map(|folder| (folder, source.mode)))
        .collect()
}
/// Tooltip for a tree folder: its planning role, then its source mode.
fn folder_title(wiki: bool, mode: Option<SourceMode>) -> String {
    let role = wiki.then_some("Planning wiki: plans relate to the research they link to");
    let mode = mode.map(|mode| ModeLabel(mode).to_string());
    [role.map(String::from), mode].into_iter().flatten().collect::<Vec<_>>().join(" · ")
}
#[component]
fn IdentifierDonut(counts: BTreeMap<String, usize>) -> Element {
    let segments = counts
        .into_iter()
        .enumerate()
        .map(|(index, (label, count))| ChartSegment {
            color: format!("var(--identifier-{})", index % IDENTIFIER_COLOR_COUNT),
            label,
            count,
        })
        .collect();
    rsx! { DonutTile { tile_id: "identifiers", class: "identifier-donut", title: "Identifiers", center_label: "unique IDs", empty_message: "No identifiers in matching activities", description: Some("Unique values across matching activities."), segments } }
}
/// Tags to list in the Portfolio tag filter, narrowed by selection state and an optional pattern, then sorted.
///
/// `show` is `"selected"`, `"unselected"`, or anything else for all tags. `sort` is `"count"` or anything else
/// for name order; ties in count order fall back to name order. `descending` reverses the chosen order.
pub(crate) fn listed_tags(
    counts: &BTreeMap<String, usize>,
    selected: &BTreeSet<String>,
    show: &str,
    sort: &str,
    descending: bool,
    pattern: Option<&SearchPattern>,
) -> Vec<(String, usize)> {
    let mut listed = counts
        .iter()
        .filter(|(tag, _)| match show {
            | "selected" => selected.contains(*tag),
            | "unselected" => !selected.contains(*tag),
            | _ => true,
        })
        .filter(|(tag, _)| pattern.is_none_or(|pattern| pattern.matches(tag)))
        .map(|(tag, count)| (tag.clone(), *count))
        .collect::<Vec<_>>();
    if sort == "count" {
        listed.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| right.0.cmp(&left.0)));
    }
    if descending {
        listed.reverse();
    }
    listed
}
#[component]
pub(crate) fn LoadedFiles(
    summary: String,
    #[props(default)] initial_url: String,
    #[props(default)] onload: Option<EventHandler<SuppliedFile>>,
    #[props(default)] onselect: Option<EventHandler<SuppliedFile>>,
    #[props(default)] ontemplate: Option<EventHandler<(String, MimeType)>>,
    #[props(default)] selected_tool: Option<Tool>,
) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let route = use_route::<Route>();
    let tool = selected_tool.or_else(|| route_tool(&route));
    let query = use_signal(String::new);
    let search_options = use_signal(SearchOptions::default);
    let mut available_only = use_signal(|| false);
    let mut selected_kinds = use_signal(|| {
        FILE_KIND_FILTERS
            .iter()
            .map(|(_, value, _, _)| (*value).to_owned())
            .collect::<BTreeSet<_>>()
    });
    let mut descending = use_signal(|| false);
    let files = use_context::<Memo<FileSet>>();
    let sources = use_memo(move || files.read().planning_sources());
    let storage_status = use_context::<Signal<StorageStatus>>();
    // Repository files saved with content other than their upstream body, read again after every save.
    let edited = use_resource(move || async move {
        // Copied, not borrowed: a borrow held across the await below panics when a save sets the status meanwhile.
        let _saved = storage_status();
        script::edited_workspace_paths().await.unwrap_or_default()
    });
    let snapshot = workspace();
    let modes = folder_modes(&snapshot, &sources());
    let planning = planning_summary(&sources());
    let pattern = SearchPattern::with_options(&query(), search_options());
    let selected = selected_kinds();
    let counts = FILE_KIND_FILTERS
        .iter()
        .map(|(_, value, label, title)| {
            (
                *value,
                *label,
                *title,
                snapshot.files.iter().filter(|file| file_kind(file) == *value).count(),
            )
        })
        .filter(|(_, _, _, count)| *count > 0)
        .collect::<Vec<_>>();
    let present = counts.iter().map(|(value, _, _, _)| (*value).to_owned()).collect::<BTreeSet<_>>();
    let all_selected = present.is_subset(&selected);
    let loadable = tool.filter(|_| available_only());
    let paths = pattern
        .as_ref()
        .map(|pattern| visible_file_paths(&snapshot.files, pattern, &selected, loadable))
        .unwrap_or_default();
    rsx! { details { class: "loaded-tree", open: !initial_url.is_empty(), summary {
        span { class: "loaded-tree-icon", Icon { name: "folder-open" } }
        span { class: "loaded-tree-label", "{summary}" }
    }
        if let (Some(tool), Some(onload), Some(ontemplate)) = (tool, onload, ontemplate) { FileInput { onload, limit: tool.limit(), tool, ontemplate, initial_url: initial_url.clone() } }
        if !snapshot.files.is_empty() {
            div { class: "loaded-files-controls result-controls",
                SearchField { label: "Find a file", placeholder: "Search paths…", query, options: search_options, error: pattern.as_ref().err().cloned() }
                div { class: "result-filters", role: "group", "aria-label": "Show files",
                    span { class: "muted", "Show" }
                    button { r#type: "button", "aria-pressed": all_selected,
                        title: if all_selected { "Hide all file types" } else { "Show all file types" },
                        onclick: move |_| selected_kinds.set(if all_selected { BTreeSet::new() } else { FILE_KIND_FILTERS.iter().map(|(_, value, _, _)| (*value).to_owned()).collect() }),
                        "All" span { class: "filter-count", "{snapshot.files.len()}" }
                    }
                    for (value, label, title, count) in counts {
                        button { r#type: "button", title, "aria-pressed": selected.contains(value),
                            onclick: move |_| {
                                let next = selected_kinds().symmetric_difference(&BTreeSet::from([value.to_owned()])).cloned().collect();
                                selected_kinds.set(next);
                            },
                            "{label}" span { class: "filter-count", "{count}" }
                        }
                    }
                    if tool.is_some() {
                        button { r#type: "button", title: "Only files this tool can load", "aria-pressed": available_only(), onclick: move |_| available_only.toggle(), "Available here" }
                    }
                }
                div { class: "loaded-files-sort",
                    ChoiceField { label: "Sort", value: if descending() { "desc" } else { "asc" }, choices: vec![("asc".into(), "A–Z".into(), "Name A–Z"), ("desc".into(), "Z–A".into(), "Name Z–A")], width: 44, widths: Vec::new(), onchange: move |value: String| descending.set(value == "desc") }
                }
            }
            p { class: "loaded-files-count small muted", role: "status", "{paths.len()} of {snapshot.files.len()} files shown" }
            if let Some(planning) = planning { p { class: "planning-sources small", Icon { name: "planning" } "{planning}" } }
            if paths.is_empty() { p { class: "loaded-files-empty small muted", "No matching files." } }
            else { FileTree { paths, prefix: String::new(), descending: descending(), tool, onselect, modes, edited: edited.read().clone().unwrap_or_default() } }
        }
    } }
}
#[component]
pub(crate) fn Loader(ontemplate: EventHandler<(String, MimeType)>) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let mut message = use_signal(String::new);
    let mut message_tone = use_signal(|| LoadTone::Loading);
    let mut choose = use_signal(|| false);
    let mut templates_open = use_signal(|| false);
    let mut url_open = use_signal(|| false);
    let mut close_url = move || {
        url_open.set(false);
        script::focus_home_source_trigger();
    };
    let mut remote_open = use_signal(|| false);
    let mut remote_url = use_signal(String::new);
    let mut remote_ref = use_signal(String::new);
    let mut remote_scope = use_signal(|| "bucket");
    let mut remote_storage = use_signal(|| *LOAD_STORAGE.peek());
    let mut remote_diagnostic = use_signal(|| Value::Null);
    let mut remote_error = use_signal(String::new);
    let mut conflicts = use_signal(Vec::<RefreshConflict>::new);
    let mut remote_loading = use_signal(|| false);
    let mut remote_progress = use_signal(|| json!({"stage":"Connecting to repository…"}));
    let mut credential_host = use_signal(String::new);
    let mut credential_status = use_signal(String::new);
    let mut credential_message = use_signal(String::new);
    let mut credential_error = use_signal(String::new);
    let mut history = use_signal(BucketHistory::default);
    let mut acre_file = use_signal(String::new);
    let mut acre_preview = use_signal(|| None::<Result<Vec<ConfiguredBucket>, Vec<String>>>);
    let acre_entries = acre_preview().and_then(Result::ok).unwrap_or_default();
    let acre_requests = acre_entries.iter().filter_map(ConfiguredBucket::request).cloned().collect::<Vec<_>>();
    let acre_loadable = acre_requests.len();
    let acre_unsupported = acre_entries.len().saturating_sub(acre_loadable);
    use_future(move || async move {
        if let Ok(saved) = script::read_remote_history().await {
            history.set(saved);
        }
    });
    use_effect(move || {
        let url = remote_url();
        spawn(async move {
            let context = script::repository_credential_context(&url).await;
            if remote_url.peek().as_str() == url {
                match context {
                    | Ok(context) => {
                        let host = context.get("host").and_then(Value::as_str).unwrap_or_default().to_owned();
                        let saved = context.get("saved").and_then(Value::as_bool).unwrap_or(false);
                        credential_host.set(host.clone());
                        credential_status.set(if saved { host } else { String::new() });
                    }
                    | Err(_) => {
                        credential_host.set(String::new());
                        credential_status.set(String::new());
                    }
                }
                credential_error.set(String::new());
                credential_message.set(String::new());
            }
        });
    });
    use_future(move || async move {
        let mut channel = script::workspace_picker_channel();
        while let Ok(picked) = channel.recv::<PickedSelection>().await {
            let (recognized, batch) = picked.split();
            if let Some((name, buckets)) = recognized {
                let text = format!(
                    "{name} is an ACRE configuration, so it was not loaded as a file. Review its buckets under Open a GitHub or GitLab bucket."
                );
                acre_file.set(name);
                acre_preview.set(Some(Ok(buckets)));
                remote_scope.set("acre");
                remote_error.set(String::new());
                remote_open.set(true);
                report_load(message, message_tone, text, LoadTone::Success);
            } else if batch.files.is_empty() {
                let text = format!(
                    "No files loaded; {} entries skipped or unreadable. Your previous session is unchanged.",
                    batch.skipped
                );
                report_load(message, message_tone, text, LoadTone::Error);
            } else {
                message_tone.set(LoadTone::Loading);
                message.set("Loading and validating research activities…".into());
                let next = name_new_sources(workspace().replace(batch));
                let files = next.files.clone();
                input.set(next.content());
                workspace.set(next);
                let validations = validate_files(
                    files
                        .iter()
                        .filter(|file| matches!(MimeType::from(file.path.as_str()), MimeType::Json))
                        .cloned()
                        .collect(),
                )
                .await
                .into_iter()
                .map(|(path, result)| (path, result.unwrap_or_else(|message| json!({"valid":false,"error":message}))))
                .collect();
                if workspace.peek().files == files {
                    workspace.write().validations = validations;
                    let skipped = workspace.peek().skipped;
                    let tone = if skipped > 0 { LoadTone::Warning } else { LoadTone::Success };
                    let text = format!(
                        "{} files loaded; {skipped} entries skipped. Explore activities in Portfolio.",
                        files.len()
                    );
                    report_load(message, message_tone, text, tone);
                }
            }
        }
    });
    use_drop(move || {
        script::disconnect_workspace_picker();
    });
    let diagnostic = remote_diagnostic();
    let diagnostic_classification = diagnostic.get("classification").and_then(Value::as_str).unwrap_or_default().to_owned();
    let diagnostic_host = diagnostic.get("host").and_then(Value::as_str).unwrap_or_default().to_owned();
    let diagnostic_origin = diagnostic.get("origin").and_then(Value::as_str).unwrap_or("unknown").to_owned();
    let diagnostic_provider = diagnostic.get("provider").and_then(Value::as_str).unwrap_or("Repository").to_owned();
    let diagnostic_stage = diagnostic.get("stage").and_then(Value::as_str).unwrap_or("Repository request").to_owned();
    let diagnostic_token = diagnostic.get("tokenConfigured").and_then(Value::as_bool).unwrap_or(false);
    let diagnostic_title = if diagnostic_classification == "authenticated-request-blocked" {
        format!("{diagnostic_provider} is reachable, but authenticated browser access was blocked")
    } else {
        format!("{diagnostic_provider} could not be reached from this browser")
    };
    let diagnostic_description = if diagnostic_classification == "authenticated-request-blocked" {
        "The host returned a response without a token, but the browser blocked the authenticated request. The server's CORS or gateway policy may not allow authorization headers from this app."
    } else {
        "The request was blocked before the repository host returned a response. A VPN requirement, network security gateway, or CORS policy may be responsible."
    };
    let diagnostic_text = format!(
        "ACORN repository load diagnostics\nProvider: {diagnostic_provider}\nTarget: {diagnostic_host}\nStage: {diagnostic_stage}\nToken configured: {}\nBrowser origin: {diagnostic_origin}\nClassification: {diagnostic_classification}",
        if diagnostic_token { "Yes" } else { "No" }
    );
    rsx! {
        p { class: "load-caption muted", "Open research activity data" }
        div { id: "local-entry", class: "load-tiles",
            div { class: "load-tile",
                button { id: "home-source-trigger", class: "tile-action", "aria-expanded": choose(), "aria-controls": "loader-choices", onclick: move |_| { url_open.set(false); templates_open.set(false); choose.toggle(); }, span { class: "tile-icon folder-icon", "aria-hidden": "true", Icon { name: "folder-open" } } strong { "Open file or folder" } small { "Files, folders or URL" } }
                if choose() { div { id: "loader-choices", class: "actions", "aria-label": "Choose content source",
                    div { class: "load-pick", role: "group", "aria-label": "Open from this device",
                        button { onclick: move |_| { choose.set(false); script::pick_workspace_file(); }, Icon { name: "file" } "Files" }
                        button { onclick: move |_| { choose.set(false); script::pick_workspace_folder(); }, Icon { name: "folder-open" } "Folder" }
                    }
                    button { title: "Load only the planning wiki from a folder", onclick: move |_| { choose.set(false); script::pick_workspace_wiki(); }, Icon { name: "planning" } "Wiki" }
                    button { onclick: move |_| { choose.set(false); url_open.set(true); script::focus_url_loader(); }, Icon { name: "link" } "URL" }
                } }
            }
            div { class: "load-tile", button { r#type: "button", class: "tile-action", "data-template-trigger": "true", "aria-expanded": templates_open(), onclick: move |_| { choose.set(false); url_open.set(false); templates_open.toggle(); }, span { class: "tile-icon template-tile-icon", "aria-hidden": "true", Icon { name: "filecheck" } } strong { "Start from template" } small { "JSON or YAML" } } }
            div { class: "load-tile", "data-workspace-drop": "true", button { class: "tile-action", onclick: move |_| { templates_open.set(false); script::pick_workspace_file(); }, span { class: "tile-icon upload-icon", "aria-hidden": "true", Icon { name: "download" } } strong { "Drop content" } small { "Drop files or folders" } } }
            if templates_open() { div { class: "home-template-picker", TemplatePicker { onselect: move |template| { templates_open.set(false); ontemplate.call(template); } } } }
        }
        if url_open() { div { class: "source-tray home-source-tray", role: "region", "aria-label": "Load content options",
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close_url(); } },
            div { class: "source-tray-heading", span { Icon { name: "link" } "Bring a link" }
                button { r#type: "button", class: "source-close", "aria-label": "Close content loader", onclick: move |_| close_url(), "×" }
            }
            UrlFileInput { limit: FILE_LIMIT, workspace_file: true, onload: move |file: SuppliedFile| {
                let next = name_new_sources(workspace().replace(Selection { files: vec![file], skipped: 0 }));
                input.set(next.content()); workspace.set(next); report_load(message, message_tone, "File loaded. Choose Portfolio to validate and explore activities.".into(), LoadTone::Success); close_url();
            } }
        } }
        p { class: "load-limits small muted", "CFF, JSON, JSON-LD, RDF/XML, Turtle, YAML, Markdown, text, SVG, PNG, JPEG or WebP" br {} "{LIMITS_LABEL}" }
        SavedNote {}
        details { class: "remote-entry", open: remote_open(), summary {
            "Open a " span { class: "repository-name repository-github", img { src: asset!("/assets/generated/github.svg"), alt: "", width: "16", height: "16" } "GitHub" }
            " or " span { class: "repository-name", img { src: asset!("/assets/generated/gitlab.svg"), alt: "", width: "16", height: "16" } "GitLab" } " bucket"
        }
        form { class: "remote-loader", onsubmit: move |event| async move {
            event.prevent_default();
            if !remote_loading() {
            remote_loading.set(true); remote_diagnostic.set(Value::Null); remote_error.set(String::new()); message.set(String::new());
            remote_progress.set(json!({"stage":"Connecting to repository…"}));
            let edited = script::edited_workspace_paths().await.unwrap_or_default();
            let before = workspace();
            let requested_ref = remote_ref();
            let held = Value::Array(before.bodies(BodyState::Held).into_iter().map(|bucket| json!({"source": bucket.source, "entries": bucket.entries})).collect());
            let result = script::load_remote_bucket(&remote_url(), &requested_ref, remote_scope(), &held, move |value| remote_progress.set(value)).await;
            match result {
                Ok(value) => {
                    if let Ok(saved) = serde_json::from_value::<BucketHistory>(value.get("history").cloned().unwrap_or(Value::Null)) { history.set(saved); }
                    if let Some(error) = value.get("error").and_then(Value::as_str) {
                        remote_diagnostic.set(value.get("diagnostic").cloned().unwrap_or(Value::Null));
                        remote_error.set(error.to_owned());
                    }
                    else if remote_scope() == "acre" {
                        let configuration = value.pointer("/ok/files/0");
                        let path = configuration.and_then(|file| file.get("path")).and_then(Value::as_str).unwrap_or_default();
                        let content = configuration.and_then(|file| file.get("content")).and_then(Value::as_str).unwrap_or_default();
                        let name = path.rsplit('/').next().unwrap_or_default().to_owned();
                        let read = ConfiguredBucket::read(&name, content);
                        acre_file.set(name); acre_preview.set(Some(read));
                    }
                    else {
                        match StagedBucket::refresh(&before, &value, remote_storage(), &edited) {
                            Ok(staged) => {
                                remote_progress.set(json!({"stage":format!("Validating {} downloaded files…", staged.downloaded)}));
                                let found = staged.conflicts.clone();
                                let mut next = staged.validated().await;
                                if workspace.read().files != before.files || workspace.read().buckets != before.buckets || workspace.read().source != before.source {
                                    remote_error.set("Workspace changed while loading. Existing data was preserved; try again.".into());
                                } else {
                                    // A source renamed while this load ran keeps its new name.
                                    next.names.extend(workspace.read().names.clone());
                                    next.selected = workspace.read().selected.clone().filter(|path| next.files.iter().any(|file| &file.path == path)).or(next.selected);
                                    let loaded = format!("{} buckets · {} files · {} entries skipped · 0 downloads unavailable.", next.buckets.len(), next.files.len(), next.skipped);
                                    let kind = if next.skipped == 0 { "success" } else { "warning" };
                                    script::notify_dashboard(&loaded, kind);
                                    input.set(next.content()); workspace.set(next); conflicts.set(found);
                                }
                            },
                            Err(message) => remote_error.set(message),
                        }
                    }
                },
                Err(_) => remote_error.set("Could not load this repository. Your previous session is unchanged.".into()),
            }
            remote_loading.set(false);
            }
        },
            div { class: "remote-scope",
                ChoiceField { label: "Load", value: remote_scope().to_owned(), disabled: remote_loading(), choices: vec![("bucket".to_owned(), "Bucket".to_owned(), "Projects and any planning wiki"), ("wiki".to_owned(), "Wiki only".to_owned(), "Only the .wiki folder at the target"), ("acre".to_owned(), "ACRE".to_owned(), "The buckets an ACRE configuration file lists")], width: 96, widths: Vec::new(), onchange: move |value: String| remote_scope.set(match value.as_str() { "wiki" => "wiki", "acre" => "acre", _ => "bucket" }) }
                p { class: "small muted", if remote_scope() == "wiki" { "Loads only the .wiki folder at the repository or folder URL; projects stay out." } else if remote_scope() == "acre" { "Lists the buckets an ACRE configuration file declares, then loads its GitHub and GitLab buckets together once you confirm." } else { "Loads research projects and any .wiki planning folders at the target." } }
            }
            div { class: "remote-storage",
                ChoiceField { label: "Keep", value: remote_storage().name().to_owned(), disabled: remote_loading(), choices: BucketStorage::ALL.iter().map(|mode| (mode.name().to_owned(), mode.label().to_owned(), mode.description())).collect(), width: 140, widths: Vec::new(), onchange: move |value: String| {
                    let storage = BucketStorage::named(&value);
                    remote_storage.set(storage);
                    *LOAD_STORAGE.write() = storage;
                } }
                p { class: "small muted", "{remote_storage().description()}" }
            }
            label { class: "field", "Repository or URL" input { r#type: "text", required: true, disabled: remote_loading(), value: remote_url(), oninput: move |event| remote_url.set(event.value()), list: "bucket-repositories", autocomplete: "off", placeholder: if remote_scope() == "acre" { "https://github.com/owner/repo/blob/main/.acorn.yaml" } else { "owner/repo or https://gitlab.example.org/group/project" }, spellcheck: "false" } }
            datalist { id: "bucket-repositories", for repository in &history.read().repositories { option { value: repository.clone() } } }
            datalist { id: "bucket-refs", for reference in &history.read().refs { option { value: reference.clone() } } }
            details { class: "repository-options", summary { Icon { name: "shuffle" } "Branch / tag / commit" }
                label { class: "field", "Reference (optional)" input { disabled: remote_loading(), value: remote_ref(), oninput: move |event| remote_ref.set(event.value()), list: "bucket-refs", autocomplete: "off", placeholder: "Repository default", spellcheck: "false" } }
            }
            details { class: "repository-credential", summary { Icon { name: "shield" } "Private repository access" }
                p { class: "small muted", "Tokens are stored separately for each provider and HTTPS host. Redirects to another host are rejected. GitLab needs read_api; GitHub needs Contents read." }
                p { class: "small",
                    if credential_host().is_empty() { "Enter a valid repository URL before saving a token." }
                    else if credential_status().is_empty() { "No token stored for {credential_host}." }
                    else { "Token •••••••• stored for {credential_status}." }
                }
                label { class: "field", "Access token" input { id: "repository-token", r#type: "password", disabled: credential_host().is_empty(), autocomplete: "off", spellcheck: "false" } }
                p { class: "small muted", "The token survives reloads, stays separate from workspace data, and is cleared when the tab session ends." }
                div { class: "actions credential-actions", button { r#type: "button", disabled: credential_host().is_empty(), onclick: move |_| async move {
                    let url = remote_url();
                    let result = script::set_workspace_credential(&url).await;
                    match result {
                        Ok(value) => if let Some(status) = value.get("status").and_then(Value::as_str) { credential_host.set(status.to_owned()); credential_status.set(status.to_owned()); credential_message.set("Token stored for this tab. It will be verified when you load a repository.".into()); credential_error.set(String::new()); } else { credential_error.set(value.get("error").and_then(Value::as_str).unwrap_or("Enter a valid access token.").to_owned()); credential_message.set(String::new()); },
                        Err(_) => { credential_error.set("Could not store the repository token. Try again.".into()); credential_message.set(String::new()); },
                    }
                }, if credential_host().is_empty() { "Save token" } else { "Save token for {credential_host}" } }
                button { r#type: "button", class: "danger", disabled: credential_status().is_empty(), onclick: move |_| async move {
                    let url = remote_url();
                    if matches!(script::clear_workspace_credential(&url).await, Ok(true)) {
                        credential_status.set(String::new()); credential_message.set(format!("Token removed for {}.", credential_host())); credential_error.set(String::new());
                    } else {
                        credential_error.set("Could not remove the repository token from this tab.".into()); credential_message.set(String::new());
                    }
                }, "Remove token" } }
                if !credential_message().is_empty() { p { role: "status", class: "status", "{credential_message}" } }
                if !credential_error().is_empty() { p { role: "alert", class: "error", "{credential_error}" } }
            }
            div { class: "remote-submit-actions",
                button { r#type: "submit", class: "primary remote-submit", disabled: remote_loading() || remote_url().trim().is_empty(), "aria-busy": remote_loading(), Icon { name: "download" } if remote_loading() { "Loading…" } else if remote_scope() == "acre" { "Preview ACRE buckets" } else { "Add / refresh bucket" } }
                if remote_loading() { button { r#type: "button", onclick: move |_| { script::cancel_remote_load(); }, "Cancel" } }
            }
            if remote_scope() == "acre" {
                p { class: "small muted", "Enter the file URL of an ACRE configuration (.acorn.json, .jsonc, .yaml, .yml, .toml or .ron). To use a file on this device, open it with Open file or folder. Nothing else is fetched until you confirm, and the file itself is not added to the workspace. Only this loader reads RON; Review and Format do not." }
            } else {
                p { class: "small muted", "Public repositories, folder or file URLs. For branches containing /, enter the full branch above. Adding retains other sources. Loading the same repository folder refreshes that bucket. Local file and folder loads replace the workspace; template projects and sample data are added beside them." }
            }
            div { class: "acre-loader",
                if let Some(Err(diagnostics)) = acre_preview() {
                    div { class: "acre-preview", role: "alert",
                        p { class: "error", "{acre_file} is not a valid ACRE configuration. Nothing was loaded." }
                        ul { class: "acre-diagnostics", for diagnostic in diagnostics { li { "{diagnostic}" } } }
                        button { r#type: "button", class: "small", onclick: move |_| acre_preview.set(None), "Clear" }
                    }
                } else if acre_preview().is_some() {
                    div { class: "acre-preview", role: "region", "aria-label": "Configured buckets",
                        p { strong { "{acre_file}" } " · {acre_loadable} loadable · {acre_unsupported} unsupported" }
                        if acre_entries.is_empty() { p { class: "small muted", "This configuration declares no buckets." } }
                        ul { class: "acre-buckets",
                            for entry in acre_entries.clone() {
                                match entry {
                                    ConfiguredBucket::Loadable(request) => { let title = request.name.clone().unwrap_or_else(|| format!("Bucket {}", request.index.saturating_add(1))); rsx! { li { "data-loadable": "true",
                                        strong { "{title}" }
                                        span { class: "acre-provider", "{request.provider}" }
                                        code { "{request.url}" }
                                        if !request.reference.is_empty() { small { "Reference {request.reference}" } }
                                        if let Some(id) = request.project_id { small { "Project ID {id} (not used; the URL is loaded)" } }
                                    } } },
                                    ConfiguredBucket::Unsupported(entry) => { let title = entry.name.clone().unwrap_or_else(|| format!("Bucket {}", entry.index.saturating_add(1))); rsx! { li { "data-loadable": "false",
                                        strong { "{title}" }
                                        span { class: "acre-provider", "Not loaded" }
                                        code { "{entry.location}" }
                                        small { "{entry.reason}" }
                                    } } },
                                }
                            }
                        }
                        div { class: "actions",
                            button { r#type: "button", class: "primary", disabled: remote_loading() || acre_loadable == 0, onclick: move |_| {
                                let requests = acre_requests.clone();
                                async move {
                                    if !remote_loading() && !requests.is_empty() {
                                        remote_loading.set(true); remote_diagnostic.set(Value::Null); remote_error.set(String::new()); message.set(String::new());
                                        let before = workspace();
                                        let total = requests.len();
                                        let mut staged = Ok(StagedBucket { conflicts: Vec::new(), downloaded: 0, workspace: before.clone() });
                                        for (index, request) in requests.iter().enumerate() {
                                            staged = match staged {
                                                Ok(current) => {
                                                    let shown = request.name.clone().unwrap_or_else(|| request.url.clone());
                                                    let label = format!("Bucket {} of {total}: {shown}", index.saturating_add(1));
                                                    remote_progress.set(json!({"stage": format!("{label}…")}));
                                                    let prefix = label.clone();
                                                    let known = current.workspace.buckets.keys().cloned().collect::<BTreeSet<_>>();
                                                    let response = script::load_remote_bucket(&request.url, &request.reference, "bucket", &Value::Null, move |mut value: Value| {
                                                        let stage = value.get("stage").and_then(Value::as_str).unwrap_or("Loading repository…").to_owned();
                                                        if let Some(object) = value.as_object_mut() { object.insert("stage".into(), json!(format!("{prefix} · {stage}"))); }
                                                        remote_progress.set(value);
                                                    }).await;
                                                    if let Some(saved) = response.as_ref().ok().and_then(|value| serde_json::from_value::<BucketHistory>(value.get("history").cloned().unwrap_or(Value::Null)).ok()) { history.set(saved); }
                                                    current.fold(&label, response, remote_storage()).map(|next| next.named(&known, request.name.as_deref()))
                                                },
                                                Err(reason) => Err(reason),
                                            };
                                        }
                                        match staged {
                                            Ok(staged) => {
                                                remote_progress.set(json!({"stage":format!("Validating {} downloaded files…", staged.downloaded)}));
                                                let mut next = staged.validated().await;
                                                if workspace.read().files != before.files || workspace.read().buckets != before.buckets || workspace.read().source != before.source {
                                                    remote_error.set("Workspace changed while loading. Existing data was preserved; try again.".into());
                                                } else {
                                                    // A source renamed while this load ran keeps its new name.
                                                    next.names.extend(workspace.read().names.clone());
                                                    next.selected = workspace.read().selected.clone().filter(|path| next.files.iter().any(|file| &file.path == path)).or(next.selected);
                                                    let unsupported = acre_unsupported;
                                                    let loaded = format!("Loaded {total} configured entries · {} buckets · {} files · {} entries skipped · {unsupported} unsupported entries not loaded.", next.buckets.len(), next.files.len(), next.skipped);
                                                    let kind = if next.skipped == 0 && unsupported == 0 { "success" } else { "warning" };
                                                    script::notify_dashboard(&loaded, kind);
                                                    input.set(next.content()); workspace.set(next); acre_preview.set(None);
                                                }
                                            },
                                            Err(reason) => remote_error.set(reason),
                                        }
                                        remote_loading.set(false);
                                    }
                                }
                            }, Icon { name: "download" } if acre_loadable == 1 { "Load 1 bucket" } else { "Load {acre_loadable} buckets" } }
                            button { r#type: "button", disabled: remote_loading(), onclick: move |_| acre_preview.set(None), "Clear" }
                        }
                    }
                }
            }
            div { class: "actions small muted remote-history", span { "Recent inputs are remembered in this browser." }
                button { r#type: "button", class: "small danger", disabled: remote_loading() || (history.read().repositories.is_empty() && history.read().refs.is_empty()), onclick: move |_| {
                    script::clear_remote_history(); history.set(BucketHistory::default());
                }, "Clear suggestions" }
            }
            if remote_loading() { div { class: "bucket-progress",
                p { role: "status", "{remote_progress()[\"stage\"].as_str().unwrap_or(\"Loading repository…\")}"
                    if let (Some(completed), Some(total)) = (remote_progress().get("completed").and_then(Value::as_u64), remote_progress().get("total").and_then(Value::as_u64)) {
                        " · {completed} of {total} files"
                    }
                }
                if let (Some(completed), Some(total)) = (remote_progress().get("completed").and_then(Value::as_u64), remote_progress().get("total").and_then(Value::as_u64).filter(|total| *total > 0)) {
                    progress { value: "{completed}", max: "{total}", "aria-label": "Repository files downloaded" }
                } else { progress { "aria-label": "Repository loading" } }
            } }
            if !remote_error().is_empty() && !diagnostic_host.is_empty() {
                section { class: "repository-error", role: "alert", h3 { "{diagnostic_title}" } p { "{diagnostic_description}" }
                    dl { class: "repository-error-details",
                        div { dt { "Target" } dd { code { "{diagnostic_host}" } } }
                        div { dt { "Stage" } dd { "{diagnostic_stage}" } }
                        div { dt { "Token configured" } dd { if diagnostic_token { "Yes" } else { "No" } } }
                    }
                    div { class: "actions repository-error-actions",
                        button { r#type: "submit", class: "primary", disabled: remote_loading(), "Try again" }
                        button { r#type: "button", onclick: move |_| script::pick_workspace_file(), "Load local files instead" }
                        button { r#type: "button", onclick: move |_| script::copy_text(&diagnostic_text), "Copy diagnostics" }
                    }
                }
            } else if !remote_error().is_empty() { p { class: "error", role: "alert", "{remote_error}" } }
        }
        }
        if !conflicts().is_empty() { RefreshConflicts { conflicts } }
        if !message().is_empty() { LoadStatus { text: message(), tone: message_tone(), ondismiss: move |_| message.set(String::new()) } }
        SourceNaming {}
        crate::local_source::LocalSources {}
        BucketSources { loading: remote_loading(), onrefresh: move |(url, reference, scope, storage): (String, String, &'static str, BucketStorage)| {
            remote_url.set(url); remote_ref.set(reference); remote_scope.set(scope); remote_storage.set(storage); remote_open.set(true);
            script::notify_dashboard("Review the source and ref below, then choose Add / refresh bucket.", "info");
        } }
        if !workspace().files.is_empty() { LoadedFiles { summary: format!("{} loaded files", workspace().files.len()) } Link { to: Route::Page { page: "portfolio".into() }, "Explore Portfolio →" } }
    }
}
#[component]
fn LoadStatus(text: String, tone: LoadTone, ondismiss: EventHandler<()>) -> Element {
    let role = if tone == LoadTone::Error { "alert" } else { "status" };
    rsx! {
        div { class: "load-status", "data-tone": tone.name(), role, "aria-live": "polite",
            if tone == LoadTone::Loading { span { class: "load-status-icon source-spinner", "aria-hidden": "true" } }
            else { span { class: "load-status-icon", "aria-hidden": "true", Icon { name: tone.icon() } } }
            div { class: "load-status-body", strong { "{tone.title()}" } span { "{text}" } }
            if tone != LoadTone::Loading { button { r#type: "button", class: "load-status-close", "aria-label": "Dismiss load message", title: "Dismiss", onclick: move |_| ondismiss.call(()), Icon { name: "x" } } }
        }
    }
}
/// Whether an activity's keywords satisfy the Portfolio tag selection.
///
/// No selection matches every activity. With `match_all` an activity needs every selected tag (AND);
/// otherwise any one selected tag is enough (OR).
pub(crate) fn matches_tags(keywords: &BTreeSet<&str>, selected: &BTreeSet<String>, match_all: bool) -> bool {
    let has = |tag: &String| keywords.contains(tag.as_str());
    let matched = if match_all { selected.iter().all(has) } else { selected.iter().any(has) };
    selected.is_empty() || matched
}
fn notify_dashboard_kind(message: &str, kind: &'static str) {
    script::notify_dashboard(message, kind);
}
/// Whether a tree folder name is a planning wiki root: exactly `.wiki`, never a lookalike such as `.wiki-backup`.
pub(crate) fn planning_folder(name: &str) -> bool {
    name == PLANNING_ROOT
}
/// Loaded planning wikis and source modes, or `None` when no `.wiki` folder is loaded.
pub(crate) fn planning_summary(sources: &[Source]) -> Option<String> {
    let wikis = sources.iter().filter(|source| source.wiki.is_some()).count();
    let noun = if wikis == 1 { "planning wiki" } else { "planning wikis" };
    let modes = SourceMode::iter().filter_map(|mode| {
        let count = sources.iter().filter(|source| source.mode == mode).count();
        (count > 0).then(|| format!("{count} {}", ModeLabel(mode).to_string().to_lowercase()))
    });
    let parts = core::iter::once(format!("{wikis} {noun}")).chain(modes).collect::<Vec<_>>();
    (wikis > 0).then(|| parts.join(" · "))
}
#[component]
pub(crate) fn Portfolio(dashboard_only: bool) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    // Read instead of the workspace while rendering, so picking an activity does not rerun this page.
    let content = use_context::<crate::WorkspaceContent>().0;
    let research = use_context::<crate::SharedResearchIndex>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let mut search = use_signal(String::new);
    let search_options = use_signal(SearchOptions::default);
    let mut status = use_signal(String::new);
    let mut tags = use_signal(BTreeSet::<String>::new);
    let tag_sort = use_signal(|| view_memory::remembered_portfolio("tagSort", &["name", "count"], "name"));
    let tag_descending = use_signal(|| view_memory::remembered_portfolio("tagDescending", &["false", "true"], "false") == "true");
    let tag_match_all = use_signal(|| view_memory::remembered_portfolio("tagMatchAll", &["false", "true"], "false") == "true");
    let mut sort = use_signal(|| view_memory::remembered_portfolio("sort", &["relevance", "status", "title", "type"], "title"));
    let mut descending = use_signal(|| view_memory::remembered_portfolio("descending", &["false", "true"], "false") == "true");
    let mut layout = use_signal(|| view_memory::remembered_portfolio("layout", &["cards", "list"], "list"));
    let mut batch = use_signal(|| None::<&'static str>);
    let mut batch_message = use_signal(String::new);
    let mut discovered = use_signal(Vec::<(String, Value)>::new);
    let mut tile_layout = use_signal(TileLayout::default);
    let mut tile_ready = use_signal(|| false);
    let mut arrange_tiles = use_signal(|| false);
    let mut dragged_tile = use_signal(|| None::<String>);
    let mut drop_tile = use_signal(|| None::<String>);
    let mut drop_cell = use_signal(|| None::<GridCell>);
    use_effect(move || {
        let settings = [
            ("descending", if descending() { "true" } else { "false" }),
            ("layout", layout()),
            ("sort", sort()),
            ("tagDescending", if tag_descending() { "true" } else { "false" }),
            ("tagMatchAll", if tag_match_all() { "true" } else { "false" }),
            ("tagSort", tag_sort()),
        ];
        settings
            .into_iter()
            .for_each(|(setting, value)| view_memory::remember_portfolio(setting, value));
    });
    use_future(move || async move {
        let restored = script::load_dashboard_layout().await;
        if let Ok(Some(saved)) = restored {
            tile_layout.set(saved.normalized());
        }
        tile_ready.set(true);
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage("acorn.dashboard.layout.v1");
        // The storage event carries the new value; the layout is read back from storage instead.
        while changes.recv::<serde_json::Value>().await.is_ok() {
            let layout = script::reload_dashboard_layout().await;
            match layout {
                | Ok(Some(saved)) => tile_layout.set(saved.normalized()),
                | Ok(None) => tile_layout.set(TileLayout::default()),
                | Err(_) => break,
            }
        }
    });
    let mut activity_bookmarks = use_context::<Signal<ActivityBookmarks>>();
    // Re-read on each visit so bookmarks saved in another tab appear.
    use_effect(move || activity_bookmarks.set(ActivityBookmarks::load()));
    let saved_bookmarks = activity_bookmarks.read().clone();
    let snapshot = content();
    let activities = snapshot.activities();
    let unvalidated = snapshot.unvalidated_activities();
    let listed = activities
        .iter()
        .map(|(file, value)| (*file, *value, false))
        .chain(unvalidated.iter().map(|(file, value)| (*file, value, true)))
        .collect::<Vec<_>>();
    // A bookmark whose activity is not loaded stays saved, and is listed again once its source is back.
    let bookmarked = saved_bookmarks
        .iter()
        .filter_map(|bookmark| listed.iter().find(|(file, _, _)| file.path == bookmark.activity).copied())
        .collect::<Vec<_>>();
    let index = research.of(&snapshot);
    let tag_colors = tag_colors(&index.projects);
    let statuses = session::distribution(listed.iter().map(|(_, value, _)| session::activity_status(value)));
    let status_choices = core::iter::once(String::new()).chain(statuses.keys().cloned()).collect::<Vec<_>>();
    let tag_counts = session::distribution(listed.iter().flat_map(|(_, value, _)| activity_keywords(value)));
    let pattern = SearchPattern::with_options(&search(), search_options());
    let matches = pattern
        .as_ref()
        .map(|pattern| {
            index.search_with(
                pattern,
                if sort() == "relevance" {
                    CatalogSort::Relevance
                } else {
                    CatalogSort::Alphabetical
                },
            )
        })
        .unwrap_or_default();
    let ranks = matches
        .iter()
        .enumerate()
        .map(|(rank, activity)| (activity.path.as_str(), rank))
        .collect::<alloc::collections::BTreeMap<_, _>>();
    let searched = |file: &SuppliedFile, value: &Value, dirty: bool| match dirty {
        | true => pattern
            .as_ref()
            .is_ok_and(|pattern| pattern.matches_terms(&format!("{} {}", text(value, "title"), file.path))),
        | false => ranks.contains_key(file.path.as_str()),
    };
    let mut filtered = listed
        .iter()
        .copied()
        .filter(|(file, value, dirty)| {
            searched(file, value, *dirty)
                && (status().is_empty() || session::activity_status(value) == status())
                && matches_tags(&activity_keywords(value), &tags.read(), tag_match_all())
        })
        .collect::<Vec<_>>();
    filtered.sort_by(|(left_file, left, _), (right_file, right, _)| {
        let key = |value: &Value| match sort() {
            | "type" => session::activity_type(value).to_owned(),
            | "status" => session::activity_status(value).to_owned(),
            | _ => text(value, "title").to_lowercase(),
        };
        let order = if sort() == "relevance" {
            let rank = |path: &str| ranks.get(path).copied().unwrap_or(usize::MAX);
            rank(&left_file.path).cmp(&rank(&right_file.path))
        } else {
            key(left).cmp(&key(right)).then(left_file.path.cmp(&right_file.path))
        };
        if descending() {
            order.reverse()
        } else {
            order
        }
    });
    let project_count = index
        .projects
        .iter()
        .filter(|project| project.paths.iter().any(|path| filtered.iter().any(|(file, _, _)| &file.path == path)))
        .count();
    let validated = filtered
        .iter()
        .filter(|(_, _, dirty)| !dirty)
        .map(|(file, value, _)| (*file, *value))
        .collect::<Vec<_>>();
    let dirty_count = unvalidated.len();
    let dirty_noun = if dirty_count == 1 { "activity" } else { "activities" };
    let activity_noun = if filtered.len() == 1 { "activity" } else { "activities" };
    let bookmark_noun = if bookmarked.len() == 1 { "bookmark" } else { "bookmarks" };
    let project_noun = if project_count == 1 { "project" } else { "projects" };
    let record_noun = if activities.len() == 1 { "record" } else { "records" };
    let invalid = snapshot.validations.values().filter(|value| value["valid"] != true).count();
    // Files in a planning wiki are not research activities, so a wiki alone leaves the portfolio empty even when it holds JSON.
    let outside_wiki = |file: &SuppliedFile| wiki_root(&file.path).is_none();
    let empty_portfolio = listed.is_empty() || !snapshot.files.iter().any(outside_wiki);
    // Each batch action needs files of its own: Validate also reads known YAML activities, the others only JSON.
    let nothing_to_read = !batch_files(&snapshot.files).iter().any(outside_wiki);
    let nothing_to_validate = !snapshot.activity_files().iter().any(outside_wiki);
    let current_tile_layout = tile_layout();
    // Sort option the tile order matches; empty for a custom or freely placed layout, so no option is highlighted.
    let dashboard_sort = if !current_tile_layout.positions.is_empty() {
        ""
    } else if current_tile_layout.order == TileLayout::default().order {
        "original"
    } else if current_tile_layout.order == current_tile_layout.sort_by_label(false).order {
        "az"
    } else if current_tile_layout.order == current_tile_layout.sort_by_label(true).order {
        "za"
    } else {
        ""
    };
    let visible_tile_count = current_tile_layout.order.iter().filter(|id| current_tile_layout.visible(id)).count();
    let visible_metrics = current_tile_layout
        .order
        .iter()
        .filter(|id| current_tile_layout.visible(id) && matches!(id.as_str(), "activities" | "organizations" | "contributors"))
        .cloned()
        .collect::<Vec<_>>();
    let visible_metric_count = visible_metrics.len();
    let first_metric = visible_metrics.first().cloned();
    // One activity as a list row or card, with its bookmark button beside the button that opens it.
    let activity_item = |file: &SuppliedFile, value: &Value, dirty: bool| {
        let path = file.path.clone();
        let detail = Detail::file(file, &snapshot);
        let slide = snapshot.slides(&file.path, value).into_iter().next();
        let project = index.projects.iter().find(|project| project.paths.contains(&file.path));
        let title = text(value, "title").to_owned();
        let bookmark = ActivityBookmark::new(&file.path);
        let keywords = project.map(|project| project.keywords.clone()).unwrap_or_default();
        let keyword_colors = keywords
            .iter()
            .map(|keyword| tag_colors.get(keyword.as_str()).copied().unwrap_or_default().to_string())
            .collect::<Vec<_>>();
        let summary = project.map(|project| project.summary.clone()).unwrap_or_default();
        let source = snapshot
            .source_for(&file.path)
            .map(|(source, relative)| format!("{}/{} · {relative}", source.host, source.project));
        let activity_status = session::activity_status(value).to_owned();
        let list = layout() == "list";
        let cover = slide.is_some();
        let drone = !snapshot.drone_models(&file.path).is_empty();
        rsx! {
            div { key: "{file.path}", class: "catalog-activity-item", "data-layout": layout(), "data-cover": cover,
                if list {
                    button { r#type: "button", class: "card catalog-activity-row", "data-dirty": dirty, "data-path": "{file.path}", onclick: move |_| { workspace.write().selected = Some(path.clone()); details::open(drawer, detail.clone()); },
                        if dirty { span { class: "activity-dirty-marker", role: "img", "aria-label": "Not validated", title: "Not validated. Edited since validation; validate in Review or Portfolio to refresh it.", Icon { name: "alert" } } }
                        if let Some(slide) = slide { img { class: "catalog-activity-thumb", src: slide.src().to_owned(), alt: "" } }
                        span { class: "catalog-activity-body",
                            strong { class: "catalog-activity-title", "{title}" }
                            span { class: "small muted", if let Some(source) = &source { "{source}" } else { "{file.path}" } }
                        }
                        if !keywords.is_empty() { span { class: "catalog-keywords", "aria-label": "Keywords",
                            for (keyword, color) in keywords.iter().zip(&keyword_colors) { span { class: "catalog-keyword", "data-tag-color": "{color}", "{keyword}" } }
                        } }
                        span { class: "catalog-activity-meta", ActivityStatus { status: activity_status } }
                    }
                } else {
                    button { r#type: "button", class: "card catalog-activity-card", "data-dirty": dirty, "data-path": "{file.path}", onclick: move |_| { workspace.write().selected = Some(path.clone()); details::open(drawer, detail.clone()); },
                        if dirty { span { class: "activity-dirty-marker", role: "img", "aria-label": "Not validated", title: "Not validated. Edited since validation; validate in Review or Portfolio to refresh it.", Icon { name: "alert" } } }
                        if let Some(slide) = slide { img { class: "catalog-activity-cover", src: slide.src().to_owned(), alt: "" } }
                        span { class: "catalog-activity-card-body",
                            strong { class: "catalog-activity-card-title", title: "{title}", "{title}" }
                            if let Some(source) = &source { span { class: "small muted", "{source}" } }
                            ActivityStatus { status: activity_status }
                            if !summary.is_empty() { span { class: "catalog-project-summary", "{summary}" } }
                            if !keywords.is_empty() { span { class: "catalog-keywords", "aria-label": "Keywords",
                                for (keyword, color) in keywords.iter().zip(&keyword_colors) { span { class: "catalog-keyword", "data-tag-color": "{color}", "{keyword}" } }
                            } }
                        }
                    }
                }
                span { class: "catalog-activity-bookmark", BookmarkToggle { bookmark, label: title.clone() }
                    if drone { details::DroneImagePicker { record: file.path.clone(), label: title.clone() } }
                }
            }
        }
    };
    rsx! {
        p { class: "lede", if dashboard_only { "Dashboard for {activities.len()} validated {record_noun} in this session" } else { "Research activities in this session · {activities.len()} validated {record_noun}" } }
        if snapshot.files.is_empty() && !dashboard_only {
            EmptyPage { icon: "portfolio", title: "No research activities loaded",
                p { "Open local content or try the bundled sample from Home." }
                Link { to: Route::Home {}, "Open Home →" }
            }
        } else {
            if !dashboard_only {
            LoadedFiles { summary: format!("{} loaded files · {} stored bytes", snapshot.files.len(), snapshot.bytes()) }
            section { class: "card batch-actions", "aria-labelledby": "batch-actions-heading",
                h2 { id: "batch-actions-heading", "Batch Actions" }
                div { class: "actions",
                    button { r#type: "button", class: "primary", disabled: batch().is_some() || nothing_to_validate, "aria-busy": batch() == Some("validate"), onclick: move |_| async move {
                        batch.set(Some("validate")); batch_message.set(String::new()); discovered.set(Vec::new());
                        let files = workspace.peek().files.clone();
                        let checked = workspace.peek().activity_files();
                        let validations = validate_files(checked).await;
                        batch.set(None);
                        // A newer selection replaces the session while validation runs; its files are not these results' source.
                        if workspace.peek().files == files {
                            workspace.write().validations = validations.into_iter().map(|(path, result)| (path, result.unwrap_or_else(|message| json!({"valid":false,"error":message})))).collect();
                        }
                    }, Icon { name: "check" } if batch() == Some("validate") { "Validating…" } else { "Validate" } }
                    button { r#type: "button", disabled: batch().is_some() || nothing_to_read, "aria-busy": batch() == Some("format"), onclick: move |_| async move {
                        batch.set(Some("format")); batch_message.set(String::new()); discovered.set(Vec::new());
                        let files = workspace.peek().files.clone();
                        let sources = batch_files(&files);
                        let outcomes = batch_results(Tool::Format, Request { fuzzy: "strict".into(), ..Request::default() }, &sources).await;
                        let failed = outcomes.iter().filter(|(_, outcome)| outcome.is_err()).count();
                        let formatted = sources
                            .iter()
                            .zip(&outcomes)
                            .filter_map(|(file, (_, outcome))| {
                                outcome
                                    .as_ref()
                                    .ok()
                                    .and_then(|value| value.get("content"))
                                    .and_then(Value::as_str)
                                    .filter(|content| !content.trim().is_empty() && *content != &*file.content)
                                    .map(|content| SuppliedFile { path: file.path.clone(), content: content.into() })
                            })
                            .collect::<Vec<_>>();
                        let validations = validate_files(formatted.clone()).await;
                        batch.set(None);
                        let unchanged = workspace.peek().files == files;
                        if unchanged {
                            let next = formatted.iter().fold(workspace.peek().clone(), |next, file| next.with_file(file.clone()).unwrap_or(next));
                            let saved = formatted.iter().filter(|file| next.files.contains(file)).map(|file| file.path.clone()).collect::<BTreeSet<_>>();
                            let skipped = formatted.len().saturating_sub(saved.len());
                            let validations = validations.into_iter().filter(|(path, _)| saved.contains(path)).map(|(path, result)| (path, result.unwrap_or_else(|message| json!({"valid":false,"error":message}))));
                            workspace.set(Workspace { validations: next.validations.clone().into_iter().chain(validations).collect(), ..next });
                            batch_message.set(format!("Formatted {} of {} JSON files · {} already formatted · {failed} could not be formatted · {skipped} exceeded workspace limits", saved.len(), sources.len(), sources.len().saturating_sub(formatted.len()).saturating_sub(failed)));
                        } else {
                            batch_message.set("Loaded content changed while formatting, so no files were updated.".into());
                        }
                    }, Icon { name: "code" } if batch() == Some("format") { "Formatting…" } else { "Format" } }
                    button { r#type: "button", disabled: batch().is_some() || nothing_to_read, "aria-busy": batch() == Some("discover"), onclick: move |_| async move {
                        batch.set(Some("discover")); batch_message.set(String::new()); discovered.set(Vec::new());
                        let sources = batch_files(&workspace.peek().files);
                        let outcomes = batch_results(Tool::Discover, Request::default(), &sources).await;
                        let failed = outcomes.iter().filter(|(_, outcome)| outcome.is_err()).count();
                        let found = outcomes.into_iter().filter_map(|(path, outcome)| outcome.ok().filter(|value| !items(value, "identifiers").is_empty()).map(|value| (path, value))).collect::<Vec<_>>();
                        let count = found.iter().map(|(_, value)| items(value, "identifiers").len()).sum::<usize>();
                        batch.set(None);
                        batch_message.set(format!("Found {count} persistent identifiers in {} of {} JSON files · {failed} could not be read", found.len(), sources.len()));
                        discovered.set(found);
                    }, Icon { name: "search" } if batch() == Some("discover") { "Discovering…" } else { "Discover" } }
                    PresentationButton { id: "create-portfolio-presentation", label: "this portfolio", disabled: batch().is_some() || activities.is_empty() || empty_portfolio, selection: DeckSelection::Projects(activities.iter().map(|(file, _)| file.path.clone()).collect()) }
                }
                p { class: "small muted", "Batch actions read every loaded JSON file and run when requested. Format saves changes to the workspace and validates the formatted files. Other files remain available in the loaded tree. {invalid} invalid or unreadable activities." }
                if !batch_message().is_empty() { p { class: "status", role: "status", "{batch_message}" } }
                if !discovered().is_empty() {
                    details { class: "batch-discovered",
                        summary { "Discovered identifiers" }
                        ul { for (path, value) in discovered() {
                            li { key: "{path}", strong { "{path}" }
                                ul { class: "batch-identifiers", for identifier in items(&value, "identifiers") {
                                    li { PidBadge { kind: text(identifier, "kind").to_owned() } code { "{text(identifier, \"normalized\")}" } }
                                } }
                            }
                        } }
                    }
                }
            }
            if dirty_count > 0 { p { class: "status activity-dirty-status", role: "status", "{dirty_count} edited {dirty_noun} not validated. Validate in Review or here to refresh Portfolio results." } }
            if listed.is_empty() && nothing_to_validate {
                p { class: "status", "The loaded files have no research activities. Open a project or start one from a template on Home." }
            } else if listed.is_empty() {
                p { class: "status invalid", "No validated activities yet. Validate the loaded JSON files, or inspect a file in Review." }
            }
            SearchField { label: "Search activities", placeholder: "Search titles, people, organizations, identifiers or files…", query: search, options: search_options, error: pattern.as_ref().err().cloned() }
            div { class: "options status-filter",
                ChoiceField { label: "Status", value: status(), choices: status_choices.iter().map(|choice| (choice.clone(), if choice.is_empty() { "All".to_owned() } else { choice.clone() }, "")).collect(), width: 96, widths: Vec::new(), onchange: move |value: String| status.set(value) }
            }
            TagFilter { counts: tag_counts.clone(), colors: tag_colors.iter().map(|(tag, color)| ((*tag).to_owned(), *color)).collect::<BTreeMap<_, _>>(), tags, match_all: tag_match_all, sort: tag_sort, descending: tag_descending, noun: "activities", unit: "keywords", placeholder: "Filter keywords", empty: "No keywords in loaded activities" }
            if !bookmarked.is_empty() { details { class: "card section-card portfolio-section catalog-bookmark-section", "aria-label": "Bookmarks", open: true,
                summary { class: "section-card-summary", title: "Show or hide bookmarks",
                    span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "bookmark" } }
                    h2 { class: "section-card-title", "Bookmarks" }
                    span { class: "section-card-meta", role: "status", "{bookmarked.len()} {bookmark_noun}" }
                }
                ol { class: "catalog-activity-grid catalog-bookmarks", "data-layout": layout(), "aria-label": "Bookmarked activities",
                    for (file, value, dirty) in bookmarked.iter() { li { key: "{file.path}", class: "catalog-activity-bookmark-entry", {activity_item(file, value, *dirty)} } }
                }
            } }
            if !filtered.is_empty() { details { class: "card section-card portfolio-section catalog-activity-section", "aria-label": "Activities", open: true,
                summary { class: "section-card-summary", title: "Show or hide activities",
                    span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "file" } }
                    h2 { class: "section-card-title", "Activities" }
                    span { class: "section-card-meta", role: "status", "{filtered.len()} {activity_noun} in {project_count} {project_noun}" }
                }
                div { class: "catalog-toolbar",
                    div { class: "actions catalog-view-controls",
                        div { class: "catalog-layout", role: "group", "aria-label": "Portfolio layout",
                            button { "aria-label": "List", title: "List view", "aria-pressed": layout() == "list", onclick: move |_| layout.set("list"), Icon { name: "list" } }
                            button { "aria-label": "Cards", title: "Cards view", "aria-pressed": layout() == "cards", onclick: move |_| layout.set("cards"), Icon { name: "portfolio" } }
                        }
                        div { class: "catalog-sort", role: "group", "aria-label": "Sort activities",
                            button { r#type: "button", "aria-label": "Sort by title", title: "Sort by title", "aria-pressed": sort() == "title", onclick: move |_| { sort.set("title"); descending.set(false); }, Icon { name: "sort-title" } }
                            button { r#type: "button", "aria-label": "Sort by relevance", title: "Sort by relevance", "aria-pressed": sort() == "relevance", onclick: move |_| { sort.set("relevance"); descending.set(false); }, Icon { name: "search" } }
                            button { r#type: "button", "aria-label": "Sort by type", title: "Sort by type", "aria-pressed": sort() == "type", onclick: move |_| { sort.set("type"); descending.set(false); }, Icon { name: "file" } }
                            button { r#type: "button", "aria-label": "Sort by status", title: "Sort by status", "aria-pressed": sort() == "status", onclick: move |_| { sort.set("status"); descending.set(false); }, Icon { name: "check" } }
                            button { r#type: "button", "aria-label": "Descending order", title: "Descending order", "aria-pressed": descending(), onclick: move |_| descending.toggle(),
                                if descending() { Icon { name: "sort-desc" } } else { Icon { name: "sort-asc" } }
                            }
                        }
                    }
                }
                div { class: "catalog-activity-grid", "data-layout": layout(),
                    for (file, value, dirty) in &filtered { {activity_item(file, value, *dirty)} }
                } }
            }
            }
            details { class: "card section-card portfolio-section portfolio-dashboard-section", "aria-label": "Dashboard", open: dashboard_only || !empty_portfolio,
            summary { class: "section-card-summary", title: "Show or hide the dashboard",
                span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "chart" } }
                h2 { class: "section-card-title", "Dashboard" }
                span { class: "section-card-meta", if visible_tile_count == PORTFOLIO_TILES.len() { "{visible_tile_count} tiles" } else { "{visible_tile_count} of {PORTFOLIO_TILES.len()} tiles" } }
            }
            div { class: "dashboard-actions",
                details { class: "dashboard-settings",
                    summary { Icon { name: "settings" } "Settings" }
                    div { class: "dashboard-settings-content",
                    div { class: "dashboard-sort",
                    span { class: "small muted", "Sort" }
                    SegmentedChoice { label: "Sort dashboard tiles", class: "vocabulary-choices dashboard-sort-choices", value: dashboard_sort.to_owned(), disabled: !tile_ready(),
                        choices: vec![("original".into(), "Original".into(), "Original tile order".into()), ("az".into(), "A–Z".into(), "Sort tiles A–Z".into()), ("za".into(), "Z–A".into(), "Sort tiles Z–A".into())],
                        onchange: move |value: String| {
                            let current = tile_layout();
                            let (next, message) = match value.as_str() {
                                | "az" => (current.sort_by_label(false), "Dashboard sorted A–Z."),
                                | "za" => (current.sort_by_label(true), "Dashboard sorted Z–A."),
                                | _ => (current.restore_order(), "Original tile order restored."),
                            };
                            tile_layout.set(next.clone());
                            notify_dashboard_kind(message, "success");
                            spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile order changed, but could not be saved on this device.", "warning"); } });
                        }
                    }
                    }
                    div { class: "dashboard-other-controls",
                        button { class: "dashboard-arrange", r#type: "button", disabled: !tile_ready(), "aria-pressed": arrange_tiles(), title: "Show empty grid cells for placing tiles", onclick: move |_| { arrange_tiles.toggle(); dragged_tile.set(None); drop_tile.set(None); drop_cell.set(None); }, "Place freely" }
                        button { class: "dashboard-restore", r#type: "button", disabled: !tile_ready() || tile_layout().hidden.is_empty(), onclick: move |_| { let next = tile_layout().restore_hidden(); tile_layout.set(next.clone()); notify_dashboard_kind("Hidden dashboard tiles restored.", "success"); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile visibility changed, but could not be saved on this device.", "warning"); } }); }, "Restore hidden tiles" }
                        button { class: "dashboard-reset", r#type: "button", disabled: !tile_ready() || tile_layout() == TileLayout::default(), onclick: move |_| { tile_layout.set(TileLayout::default()); arrange_tiles.set(false); notify_dashboard_kind("Dashboard layout reset.", "success"); spawn(async move { if !reset_tile_layout().await { notify_dashboard_kind("Dashboard layout reset for this session, but saved settings could not be cleared.", "warning"); } }); }, "Reset dashboard" }
                        if !dashboard_only { a { class: "dashboard-open", href: "dashboard", target: "_blank", rel: "noopener noreferrer", "Open dashboard in new tab ↗" } }
                    }
                    }
                }
            }
            div { class: "portfolio-dashboard", "data-dashboard-page": "portfolio", "data-layout": if tile_layout() == TileLayout::default() && !arrange_tiles() { "default" } else { "custom" }, "data-positioned": arrange_tiles() || !tile_layout().positions.is_empty(), "data-arranging": arrange_tiles(), "data-metric-count": "{visible_metric_count}",
                for (position, tile_id) in tile_layout().order.iter().filter(|id| tile_layout().visible(id)).enumerate() {
                    { let tile_id = tile_id.clone(); let up_id = tile_id.clone(); let down_id = tile_id.clone(); let hide_id = tile_id.clone(); let drag_id = tile_id.clone(); let over_id = tile_id.clone(); let drop_id = tile_id.clone(); let label = tile_label(&tile_id); let cell = tile_layout().placement(&tile_id).unwrap_or(GridCell { row: 1, column: 1 }); let span = if matches!(tile_id.as_str(), "activities" | "organizations" | "contributors") { 1 } else { 2 }; let first_metric_tile = first_metric.as_deref() == Some(tile_id.as_str()); rsx! { div { key: "{tile_id}", class: if dragged_tile().as_deref() == Some(tile_id.as_str()) { "dashboard-slot is-dragging" } else if drop_tile().as_deref() == Some(tile_id.as_str()) { "dashboard-slot is-drop-target" } else { "dashboard-slot" }, "data-first-metric": if first_metric_tile { "true" } else { "false" }, style: "--tile-row:{cell.row};--tile-column:{cell.column};--tile-span:{span}",
                        ondragover: move |event| { if !arrange_tiles() && dragged_tile().as_deref().is_some_and(|source| source != over_id.as_str()) { event.prevent_default(); event.data_transfer().set_drop_effect("move"); if drop_tile().as_deref() != Some(over_id.as_str()) { drop_tile.set(Some(over_id.clone())); } } },
                        ondrop: move |event| { if !arrange_tiles() { event.prevent_default(); let source = dragged_tile(); dragged_tile.set(None); drop_tile.set(None); if let Some(source) = source { let next = tile_layout().move_to(&source, &drop_id); if next != tile_layout() { tile_layout.set(next.clone()); notify_dashboard_kind("Dashboard tiles reordered.", "success"); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile order changed, but could not be saved on this device.", "warning"); } }); } } } },
                        div { class: "dashboard-tile-controls", role: "group", "aria-label": "{label} tile controls",
                            button { class: "dashboard-drag-handle", r#type: "button", disabled: !tile_ready(), draggable: "true", "aria-label": if arrange_tiles() { "Drag {label} to place" } else { "Drag {label} to reorder" }, title: if arrange_tiles() { "Drag {label} to an empty grid cell" } else { "Drag {label} to reorder" }, ondragstart: move |event| { let transfer = event.data_transfer(); let _ = transfer.set_data("text/plain", &drag_id); transfer.set_effect_allowed("move"); dragged_tile.set(Some(drag_id.clone())); drop_tile.set(None); drop_cell.set(None); }, ondragend: move |_| { dragged_tile.set(None); drop_tile.set(None); drop_cell.set(None); }, "⋮⋮" }
                            button { r#type: "button", disabled: !tile_ready() || position == 0, "aria-label": "Move {label} up", title: "Move {label} up", onclick: move |_| { let next = tile_layout().move_by(&up_id, -1); tile_layout.set(next.clone()); notify_dashboard_kind(&format!("Moved {label} up."), "success"); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile order changed, but could not be saved on this device.", "warning"); } }); }, "↑" }
                            button { r#type: "button", disabled: !tile_ready() || position + 1 == visible_tile_count, "aria-label": "Move {label} down", title: "Move {label} down", onclick: move |_| { let next = tile_layout().move_by(&down_id, 1); tile_layout.set(next.clone()); notify_dashboard_kind(&format!("Moved {label} down."), "success"); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile order changed, but could not be saved on this device.", "warning"); } }); }, "↓" }
                            button { r#type: "button", disabled: !tile_ready(), "aria-label": "Hide {label}", title: "Hide {label}", onclick: move |_| { let next = tile_layout().set_visible(&hide_id, false); tile_layout.set(next.clone()); notify_dashboard_kind(&format!("{label} hidden."), "success"); script::focus_dashboard_settings(); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile visibility changed, but could not be saved on this device.", "warning"); } }); }, "×" }
                        }
                        match tile_id.as_str() {
                            "activities" => rsx! { MetricTile { tile_id: "activities", label: "Activities", count: validated.len() } },
                            "organizations" => rsx! { MetricTile { tile_id: "organizations", label: "Organizations", count: session::entities(&validated, "organizations").len() } },
                            "contributors" => rsx! { MetricTile { tile_id: "contributors", label: "Contributors", count: session::entities(&validated, "contributors").len() } },
                            "top-topics" => rsx! { TopicBars { counts: top_topics(&validated), total: validated.len() } },
                            "statuses" => rsx! { StatusDonut { counts: session::distribution(validated.iter().map(|(_, value)| session::activity_status(value))) } },
                            "identifiers" => rsx! { IdentifierDonut { counts: session::distribution(session::identifier_labels(&validated)) } },
                            _ => rsx! {},
                        }
                    } } }
                }
                if arrange_tiles() && visible_tile_count > 0 {
                    for cell in tile_layout().empty_cells() {
                        { let row = cell.row; let column = cell.column; rsx! { div { key: "empty-{row}-{column}", class: if drop_cell() == Some(cell) { "dashboard-empty-cell is-drop-target" } else { "dashboard-empty-cell" }, "data-grid-cell": "{row}-{column}", style: "--tile-row:{row};--tile-column:{column}", "aria-label": "Empty dashboard position, row {row}, column {column}",
                            ondragover: move |event| { if let Some(source) = dragged_tile() { if tile_layout().can_place(&source, cell) { event.prevent_default(); event.data_transfer().set_drop_effect("move"); drop_cell.set(Some(cell)); } } },
                            ondragleave: move |_| { if drop_cell() == Some(cell) { drop_cell.set(None); } },
                            ondrop: move |event| { event.prevent_default(); let source = dragged_tile(); dragged_tile.set(None); drop_cell.set(None); if let Some(source) = source { let next = tile_layout().place_at(&source, cell); if next != tile_layout() { tile_layout.set(next.clone()); notify_dashboard_kind(&format!("Tile placed at row {row}, column {column}."), "success"); spawn(async move { if !save_tile_layout(&next).await { notify_dashboard_kind("Tile placement changed, but could not be saved on this device.", "warning"); } }); } } },
                        } } }
                    }
                }
                if tile_layout().hidden.len() == PORTFOLIO_TILES.len() { div { class: "card empty", p { "No dashboard tiles shown. Open the dashboard's Settings to restore hidden tiles or reset the layout." } } }
            }
            if filtered.is_empty() && !listed.is_empty() { div { class: "card empty", h2 { "No matching activities" } p { "Try another search or reset the filters." } button { onclick: move |_| { search.set(String::new()); status.set(String::new()); tags.set(BTreeSet::new()); }, "Reset filters" } } }
            }

        }
    }
}
/// Edited files a bucket refresh found changed or removed upstream, each with its choices; the local file stays until one is made.
#[component]
fn RefreshConflicts(conflicts: Signal<Vec<RefreshConflict>>) -> Element {
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut input = use_context::<Signal<String>>();
    let mut failure = use_signal(String::new);
    // "Download both" saves the local and upstream text beside each other for comparison and keeps the local file.
    let mut settle = move |conflict: RefreshConflict, resolution: Resolution| {
        let snapshot = workspace.peek().clone();
        let local = snapshot
            .files
            .iter()
            .find(|file| file.path == conflict.path)
            .map(|file| file.content.clone());
        let name = conflict.path.rsplit('/').next().unwrap_or_default().to_owned();
        let (stem, extension) = name.rsplit_once('.').unwrap_or((name.as_str(), "txt"));
        if let (Resolution::Both, Some(local), Some(upstream)) = (resolution, local, conflict.upstream.as_deref()) {
            script::download_result(&local, &format!("{stem}.local.{extension}"), "text/plain");
            script::download_result(upstream, &format!("{stem}.upstream.{extension}"), "text/plain");
        }
        match snapshot.with_resolution(&conflict, resolution) {
            | Ok(next) => {
                let content = next.content();
                if next.selected_file().is_some() && *input.peek() != content {
                    input.set(content);
                }
                workspace.set(next);
                conflicts.write().retain(|held| held.path != conflict.path);
                failure.set(String::new());
            }
            | Err(message) => failure.set(message),
        }
    };
    // Styled as a warning load message; dismissing it keeps every local version.
    rsx! { div { class: "load-status refresh-conflicts", "data-tone": LoadTone::Warning.name(), role: "region", "aria-label": "Refresh conflicts",
        span { class: "load-status-icon", "aria-hidden": "true", Icon { name: LoadTone::Warning.icon() } }
        div { class: "load-status-body",
        strong { "Changed here and upstream" }
        span { "These files were edited here and changed in the repository. Your version stays until you choose." }
        if !failure().is_empty() { p { class: "error", role: "alert", "{failure}" } }
        ul { class: "refresh-conflict-list", for conflict in conflicts() {
            {let removed = conflict.upstream.is_none();
            let media = MimeType::from(conflict.path.as_str()).is_media();
            let (keep, take, both) = (conflict.clone(), conflict.clone(), conflict.clone());
            rsx! { li { key: "{conflict.path}", class: "refresh-conflict",
                div { code { "{conflict.path}" } span { class: "refresh-conflict-change", if removed { " · removed upstream" } else { " · changed upstream" } } }
                div { class: "actions refresh-conflict-actions",
                    button { r#type: "button", onclick: move |_| settle(keep.clone(), Resolution::Local), "Keep local" }
                    button { r#type: "button", onclick: move |_| settle(take.clone(), Resolution::Upstream), if removed { "Remove file" } else { "Take upstream" } }
                    if !removed && !media { button { r#type: "button", onclick: move |_| settle(both.clone(), Resolution::Both), "Download both" } }
                }
            } }}
        } }
        }
        button { r#type: "button", class: "load-status-close", "aria-label": "Dismiss refresh conflicts and keep local versions", title: "Keep all local versions", onclick: move |_| conflicts.write().clear(), Icon { name: "x" } }
    } }
}
/// Readable list of repository files the remote loader rejected, capped for display.
fn rejected_summary(rejected: Option<&Value>) -> String {
    let entries = rejected.and_then(Value::as_array).cloned().unwrap_or_default();
    let shown = entries
        .iter()
        .take(8)
        .map(|entry| {
            let path = entry.get("path").and_then(Value::as_str).unwrap_or("unknown file");
            let reason = entry.get("reason").and_then(Value::as_str).unwrap_or("rejected");
            format!("{path} ({reason})")
        })
        .collect::<Vec<_>>()
        .join("; ");
    let hidden = entries.len().saturating_sub(8);
    match (entries.is_empty(), hidden) {
        | (true, _) => "no file details were reported.".into(),
        | (false, 0) => format!("{shown}."),
        | (false, count) => format!("{shown}; and {count} more."),
    }
}
fn report_load(mut message: Signal<String>, mut tone: Signal<LoadTone>, text: String, outcome: LoadTone) {
    script::notify_dashboard(&text, outcome.name());
    tone.set(outcome);
    message.set(text);
}
async fn reset_tile_layout() -> bool {
    script::reset_dashboard_layout().await.unwrap_or(false)
}
fn route_tool(route: &Route) -> Option<Tool> {
    match route {
        | Route::Page { page } => Tool::iter().find(|tool| tool.slug() == page),
        | Route::Home {} | Route::Graph { .. } | Route::NotFound { .. } | Route::Planning { .. } => None,
    }
}
async fn save_tile_layout(layout: &TileLayout) -> bool {
    script::save_dashboard_layout(layout).await.unwrap_or(false)
}
/// Comma- or newline-separated folder names, trimmed, deduplicated in order and limited to plain names.
pub(crate) fn skipped_folder_names(input: &str) -> Vec<String> {
    input
        .split([',', '\n'])
        .map(str::trim)
        .filter(|name| !name.is_empty() && name.len() <= 128 && *name != "." && *name != ".." && !name.contains(['/', '\\']))
        .fold(Vec::<String>::new(), |mut names, name| {
            if !names.iter().any(|known| known == name) {
                names.push(name.to_owned());
            }
            names
        })
        .into_iter()
        .take(SKIPPED_FOLDER_LIMIT)
        .collect()
}
fn status_color(status: &str) -> &'static str {
    match status {
        | "active" => "var(--status-active)",
        | "canceled" => "var(--status-canceled)",
        | "completed" => "var(--status-completed)",
        | "paused" => "var(--status-paused)",
        | _ => "var(--muted)",
    }
}
#[component]
fn StatusDonut(counts: BTreeMap<String, usize>) -> Element {
    let segments = counts
        .into_iter()
        .map(|(label, count)| ChartSegment {
            color: status_color(&label).into(),
            label,
            count,
        })
        .collect();
    rsx! { DonutTile { tile_id: "statuses", class: "status-donut", title: "Statuses", center_label: "activities", empty_message: "No matching activities", segments } }
}
pub(crate) fn tag_colors(projects: &[Project]) -> BTreeMap<&str, usize> {
    projects
        .iter()
        .flat_map(|project| project.keywords.iter().map(String::as_str))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(index, tag)| (tag, index % TAG_COLOR_COUNT))
        .collect()
}
/// Stable tag colour slots: tags in name order cycle through the shared tag palette.
pub(crate) fn tag_palette<'a>(tags: impl IntoIterator<Item = &'a str>) -> BTreeMap<String, usize> {
    tags.into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .enumerate()
        .map(|(index, tag)| (tag.to_owned(), index % TAG_COLOR_COUNT))
        .collect()
}
/// Collapsible tag picker shared by Portfolio and Planning; selection, match mode and sort belong to the caller, and the tag list's own filter and show mode stay local.
#[component]
pub(crate) fn TagFilter(
    counts: BTreeMap<String, usize>,
    colors: BTreeMap<String, usize>,
    tags: Signal<BTreeSet<String>>,
    match_all: Signal<bool>,
    sort: Signal<&'static str>,
    descending: Signal<bool>,
    noun: &'static str,
    unit: &'static str,
    placeholder: &'static str,
    empty: &'static str,
) -> Element {
    let mut tags = tags;
    let mut match_all = match_all;
    let mut sort = sort;
    let mut descending = descending;
    let tag_query = use_signal(String::new);
    let tag_search_options = use_signal(SearchOptions::default);
    let mut show = use_signal(|| "all");
    let pattern = SearchPattern::with_options(&tag_query(), tag_search_options());
    let selected = counts.keys().filter(|tag| tags.read().contains(*tag)).count();
    let show_counts = [
        ("all", "All", counts.len()),
        ("selected", "Selected", selected),
        ("unselected", "Unselected", counts.len().saturating_sub(selected)),
    ];
    let shown = listed_tags(&counts, &tags.read(), show(), sort(), descending(), pattern.as_ref().ok());
    rsx! {
        details { class: "card tag-filter", "data-active": !tags.read().is_empty(),
            summary { class: "tag-filter-summary",
                span { class: "tag-filter-mark", "aria-hidden": "true", "#" }
                span { class: "tag-filter-title", "Tags" }
                span { class: "tag-filter-meta", if tags.read().is_empty() { "{counts.len()} {unit}" } else { "{tags.read().len()} of {counts.len()} selected" } }
            }
            if counts.is_empty() { p { class: "small muted", "{empty}" } }
            else {
                details { class: "result-settings tag-filter-settings",
                    summary { Icon { name: "settings" } "Settings" }
                    div { class: "result-controls",
                        SearchField { label: "Filter tags", visible_label: Some("Filter"), placeholder, query: tag_query, options: tag_search_options, error: pattern.as_ref().err().cloned(), compact: true }
                        div { class: "tag-filter-settings-row",
                            div { class: "result-filters", role: "group", "aria-label": "Show tags",
                                span { class: "muted", "Show" }
                                for (value, label, count) in show_counts {
                                    button { r#type: "button", "aria-pressed": show() == value, onclick: move |_| show.set(value), "{label}" span { class: "filter-count", "{count}" } }
                                }
                            }
                            div { class: "result-sort", role: "group", "aria-label": "Sort tags",
                                span { class: "muted", "Sort" }
                                SegmentedChoice { label: "Sort by", class: "vocabulary-choices tag-sort-key", value: sort().to_owned(), choices: vec![("name".into(), "Name".into(), "Sort by name".into()), ("count".into(), "Count".into(), "Sort by count".into())], onchange: move |value: String| sort.set(if value == "count" { "count" } else { "name" }) }
                                SegmentedChoice { label: "Sort direction", class: "vocabulary-choices tag-sort-direction", value: String::from(if descending() { "descending" } else { "ascending" }), choices: vec![("ascending".into(), "A–Z".into(), "Ascending".into()), ("descending".into(), "Z–A".into(), "Descending".into())], onchange: move |value: String| descending.set(value == "descending") }
                                SegmentedChoice { label: "Match selected tags", class: "vocabulary-choices tag-match-mode", value: String::from(if match_all() { "all" } else { "any" }), choices: vec![("any".into(), "OR".into(), format!("Show {noun} with any selected tag")), ("all".into(), "AND".into(), format!("Show {noun} with every selected tag"))], onchange: move |value: String| match_all.set(value == "all") }
                            }
                        }
                    }
                }
                div { class: "tag-filter-toolbar",
                    p { class: "small muted", if match_all() { "Show {noun} with every selected tag." } else { "Show {noun} with any selected tag." } }
                    button { r#type: "button", class: "tag-filter-clear", disabled: tags.read().is_empty(), onclick: move |_| tags.set(BTreeSet::new()), Icon { name: "x" } "Clear" }
                }
                if shown.is_empty() { p { class: "small muted tag-filter-empty", "No tags match these settings." } }
                div { class: "tag-filter-list", role: "group", "aria-label": "Filter {noun} by tag",
                    for (tag, count) in shown {
                        button { r#type: "button", key: "{tag}", class: "catalog-keyword tag-toggle", "data-os": Label::key(&tag), "data-tag-color": colors.get(tag.as_str()).copied().unwrap_or_default().to_string(), "aria-pressed": tags.read().contains(&tag), onclick: { let tag = tag.clone(); move |_| tags.set(tags().symmetric_difference(&BTreeSet::from([tag.clone()])).cloned().collect()) },
                            span { class: "tag-toggle-check", "aria-hidden": "true", "✓" } TagLabel { tag: tag.clone() } span { class: "tag-toggle-count", "{count}" }
                        }
                    }
                }
            }
        }
    }
}
fn tile_label(id: &str) -> &'static str {
    PORTFOLIO_TILES.iter().find(|(tile, _)| *tile == id).map_or("Tile", |(_, label)| *label)
}
pub(crate) fn top_topics(records: &[(&SuppliedFile, &Value)]) -> Vec<(String, usize)> {
    let counts = records.iter().fold(BTreeMap::new(), |mut counts, (_, value)| {
        session::many(value.pointer("/meta/keywords").unwrap_or(&Value::Null))
            .into_iter()
            .filter_map(Value::as_str)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .for_each(|keyword| {
                counts
                    .entry(keyword.to_owned())
                    .and_modify(|count: &mut usize| *count = count.saturating_add(1))
                    .or_insert(1);
            });
        counts
    });
    let mut topics = counts.into_iter().collect::<Vec<_>>();
    topics.sort_by(|(left, left_count), (right, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left.to_lowercase().cmp(&right.to_lowercase()))
            .then_with(|| left.cmp(right))
    });
    topics.truncate(6);
    topics
}
#[component]
fn TopicBars(counts: Vec<(String, usize)>, total: usize) -> Element {
    rsx! { DashboardTile { tile_id: "top-topics", class: "topic-bars", h2 { "Top topics" }
        if counts.is_empty() { p { class: "muted", "No keywords in matching activities" } }
        else {
            p { class: "small muted", "Activities can appear under more than one topic." }
            for (label, count) in counts { div { class: "proportion", p { span { "{label}" } span { "{count}" } } progress { value: "{count}", max: "{total}", "aria-label": "{label}: {count} of {total} matching activities" } } }
        }
    } }
}
pub(crate) fn tree_children(paths: &[String], prefix: &str, descending: bool) -> Vec<(bool, String)> {
    let mut children = paths
        .iter()
        .filter_map(|path| path.strip_prefix(prefix))
        .filter_map(|relative| relative.split('/').next())
        .map(|name| (paths.contains(&format!("{prefix}{name}")), name.to_owned()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if descending {
        children.sort_by(|(left_file, left), (right_file, right)| left_file.cmp(right_file).then_with(|| right.cmp(left)));
    }
    children
}
pub(crate) fn visible_file_paths(
    files: &[SuppliedFile],
    pattern: &SearchPattern,
    selected_kinds: &BTreeSet<String>,
    loadable: Option<Tool>,
) -> Vec<String> {
    files
        .iter()
        .filter(|file| pattern.matches(&file.path))
        .filter(|file| selected_kinds.contains(file_kind(file)))
        .filter(|file| loadable.is_none_or(|tool| file_loadable(file, tool)))
        .map(|file| file.path.clone())
        .collect()
}
