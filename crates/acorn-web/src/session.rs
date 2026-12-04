//! Bounded supplied files and projections of explicitly validated activities.
use acorn_core::util::{MimeType, StringConversion};
use acorn_schema::pid::{Identifier, PID};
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
/// Total encoded content bytes accepted per session.
pub const TOTAL_LIMIT: usize = 256 * 1024 * 1024;
/// Human-readable workspace limits shared by loaders and error messages.
pub const LIMITS_LABEL: &str = "16 MiB per file · 10,000 files · 256 MiB stored total";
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
            .filter(|file| !MimeType::from(file.path.as_str()).is_image())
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
    /// Accept a selection atomically; total failure preserves the prior session.
    pub fn replace(&self, selection: Selection) -> Self {
        let mut files = selection.files;
        files.sort_by(|left, right| left.path.cmp(&right.path).then(left.content.cmp(&right.content)));
        let (accepted, _, skipped) = files
            .into_iter()
            .fold((BTreeMap::new(), 0_usize, selection.skipped), |(mut accepted, bytes, skipped), file| {
                let size = valid_path(&file.path).then(|| stored_size(&file)).flatten();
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
impl WorkspaceSource {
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
fn stored_size(file: &SuppliedFile) -> Option<usize> {
    let mime = MimeType::from(file.path.as_str());
    if mime.is_raster_image() {
        // The data URL declares the sniffed format, which may differ from a mislabeled extension.
        [MimeType::Jpeg, MimeType::Png, MimeType::Webp]
            .into_iter()
            .find_map(|kind| {
                let prefix = format!("data:{kind};base64,");
                file.content.strip_prefix(&prefix).map(|payload| (kind, payload))
            })
            .and_then(|(kind, payload)| BASE64.decode(payload.as_bytes()).ok().map(|decoded| (kind, payload, decoded)))
            .and_then(|(kind, payload, decoded)| {
                (kind.signature(&decoded) && decoded.len() <= FILE_LIMIT && BASE64.encode(&decoded) == payload).then_some(file.content.len())
            })
    } else {
        (file.content.len() <= FILE_LIMIT).then_some(file.content.len())
    }
}
/// Reject traversal, absolute paths, unsupported extensions and paths deeper than 20 segments.
pub fn valid_path(path: &str) -> bool {
    let parts = path.split('/').collect::<Vec<_>>();
    !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && parts.len() <= 20
        && parts.iter().all(|part| !part.is_empty() && !matches!(*part, "." | ".."))
        && path.rsplit_once('.').is_some()
        && matches!(
            MimeType::from(path),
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
