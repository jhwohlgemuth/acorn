//! Bucket source configuration and repository adapters.
use super::Bucket;
use crate::{
    io::{
        api::{github, gitlab, Authenticator, Configuration, Credential, Endpoint, Params},
        download::{DownloadItem, DownloadTask},
        files_all, http, write_file_bytes, ApiResult,
    },
    util::{constants::app::GITLAB_CREDENTIAL_VARIABLE_PAIRS, StringConversion},
    LocationExt,
};
use acorn_core::{prelude::HashSet, Location, Repository, Scheme};
use acorn_host::fs::SafePath;
pub use acorn_schema::bucket::{BucketSourceIdentity, BucketSourceKind};
use color_eyre::eyre::{eyre, Report};
use schemars::JsonSchema;
use secrecy::ExposeSecret;
use serde::{Deserialize, Serialize};
use std::{
    fs::read,
    path::{Path, PathBuf},
};

#[allow(async_fn_in_trait)]
pub(crate) trait BucketSourceAdapter {
    fn is_local(&self) -> bool;
    async fn items(&self) -> ApiResult<Vec<BucketSourceItem>>;
    async fn retrieve(&self, item: &BucketSourceItem, destination: &Path) -> ApiResult<()>;
    fn source_identity(&self) -> BucketSourceIdentity;
}
/// Runtime origin of one bucket being transferred.
///
/// Configuration supplies only repository sources, as [`acorn_acre::BucketSource`].
/// ACORN adds the archive variant itself while resolving a local or remote BagIt archive, which keeps the top-level download archive exception limited to archives ACORN verified.
#[derive(Clone, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BucketSource {
    /// Existing local or remote repository source.
    Repository(Repository),
    /// Verified BagIt payload resolved from an archive source.
    Archive(BagArchive),
}

/// Adapter over the verified `data/` payload of a BagIt archive.
#[derive(Clone, Copy)]
pub(crate) struct ArchiveBucketSource<'a> {
    archive: &'a BagArchive,
}
/// A BagIt archive payload that has already passed BagIt verification.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BagArchive {
    /// Original archive URI or path, retained as transfer provenance.
    pub location: String,
    /// Verified payload directory holding the contents of the bag's `data/` directory.
    pub payload: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BucketSourceItem {
    key: String,
    path: SafePath,
    version: Option<String>,
    size: Option<u64>,
}
pub(crate) struct DownloadOptions<'a> {
    pub(crate) repository: &'a Repository,
    pub(crate) output: &'a Path,
    pub(crate) source: &'a Path,
    pub(crate) destination: &'a Path,
    pub(crate) version: Option<&'a str>,
    pub(crate) size: Option<u64>,
}
#[derive(Clone, Copy)]
pub(crate) struct RepositoryBucketSource<'a> {
    repository: &'a Repository,
}
impl<'a> ArchiveBucketSource<'a> {
    pub(crate) const fn new(archive: &'a BagArchive) -> Self {
        Self { archive }
    }
}
impl BucketSourceAdapter for ArchiveBucketSource<'_> {
    fn is_local(&self) -> bool {
        true
    }
    async fn items(&self) -> ApiResult<Vec<BucketSourceItem>> {
        local_bucket_items(self.archive.payload.as_path())
    }
    async fn retrieve(&self, item: &BucketSourceItem, destination: &Path) -> ApiResult<()> {
        let source = self.archive.payload.join(item.path());
        write_file_bytes(destination.to_path_buf(), || async { read(source).map_err(Report::from) }).await
    }
    fn source_identity(&self) -> BucketSourceIdentity {
        BucketSourceIdentity::new(BucketSourceKind::Archive, self.archive.location.clone())
    }
}
impl Bucket {
    fn from_parts(name: Option<String>, description: Option<String>, source: BucketSource) -> Self {
        Self { name, description, source }
    }
    pub(crate) fn from_payload(location: &str, payload: PathBuf) -> Self {
        Self::from_parts(
            None,
            None,
            BucketSource::Archive(BagArchive {
                location: location.to_string(),
                payload,
            }),
        )
    }
}
impl From<&Path> for Bucket {
    fn from(value: &Path) -> Self {
        let location = Location::Simple(format!("file:{}/", value.display()));
        Self::from_parts(
            None,
            None,
            Repository::Git {
                location: Box::new(location),
            }
            .into(),
        )
    }
}
impl From<PathBuf> for Bucket {
    fn from(value: PathBuf) -> Self {
        Self::from(value.as_path())
    }
}
impl TryFrom<acorn_acre::Bucket> for Bucket {
    type Error = Report;
    fn try_from(value: acorn_acre::Bucket) -> Result<Self, Self::Error> {
        let acorn_acre::Bucket { name, description, source } = value;
        BucketSource::try_from(source).map(|source| Self::from_parts(name, description, source))
    }
}
impl TryFrom<&str> for Bucket {
    type Error = Report;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let bucket = acorn_acre::Bucket::try_from(value).map_err(Report::from);
        bucket.and_then(Self::try_from)
    }
}
impl TryFrom<String> for Bucket {
    type Error = Report;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}
impl BucketSource {
    /// Whether this source is local and top-level download must reject it.
    ///
    /// A verified archive payload is deliberately excluded: it is the one local source that top-level download accepts, because ACORN resolved and verified it itself.
    pub(crate) fn is_download_restricted(&self) -> bool {
        match self {
            | Self::Archive(_) => false,
            | Self::Repository(repository) => repository.is_local(),
        }
    }
    pub(crate) fn is_local(&self) -> bool {
        match self {
            | Self::Archive(_) => true,
            | Self::Repository(repository) => repository.is_local(),
        }
    }
}
impl From<Repository> for BucketSource {
    fn from(value: Repository) -> Self {
        Self::Repository(value)
    }
}
/// Convert a configured source into a transferable one.
///
/// [`acorn_acre::BucketSource`] is non-exhaustive, so a provider this build cannot transfer is an error rather than a silent fallback.
impl TryFrom<acorn_acre::BucketSource> for BucketSource {
    type Error = Report;
    fn try_from(value: acorn_acre::BucketSource) -> Result<Self, Self::Error> {
        match value {
            | acorn_acre::BucketSource::Repository(repository) => Ok(Self::Repository(repository)),
            | other => Err(eyre!("Bucket source is not supported for transfer — {:?}", other.identity())),
        }
    }
}
impl TryFrom<&str> for BucketSource {
    type Error = Report;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let source = acorn_acre::BucketSource::try_from(value).map_err(Report::from);
        source.and_then(Self::try_from)
    }
}
impl TryFrom<String> for BucketSource {
    type Error = Report;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

impl BucketSourceItem {
    pub(crate) fn key(&self) -> &str {
        &self.key
    }
    pub(crate) fn new(key: String, path: impl AsRef<Path>, version: Option<String>, size: Option<u64>) -> ApiResult<Self> {
        match key.trim().is_empty() {
            | true => Err(eyre!("Bucket source item key cannot be empty")),
            | false => SafePath::new(path).map_err(Report::from).map(|path| Self { key, path, version, size }),
        }
    }
    pub(crate) fn path(&self) -> &SafePath {
        &self.path
    }
    pub(crate) const fn size(&self) -> Option<u64> {
        self.size
    }
    pub(crate) fn validate(items: Vec<Self>) -> ApiResult<Vec<Self>> {
        items
            .iter()
            .try_fold(HashSet::new(), |mut paths, item| match paths.insert(item.path.clone()) {
                | true => Ok(paths),
                | false => Err(eyre!("Bucket source contains duplicate path — '{}'", item.path.as_path().display())),
            })
            .map(|_| items)
    }
    pub(crate) fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }
}

impl<'a> RepositoryBucketSource<'a> {
    pub(crate) fn domain(&self) -> ApiResult<String> {
        let location = match self.repository {
            | Repository::GitHub { location } | Repository::GitLab { location, .. } => Ok(location),
            | Repository::Git { .. } => Err(eyre!("Domain is unsupported for generic Git repositories")),
            | Repository::HuggingFace { .. } => Err(eyre!("Domain is unsupported for Hugging Face repositories")),
            | Repository::OCI { .. } => Err(eyre!("Domain is unsupported for OCI artifacts used as buckets")),
        };
        location.and_then(|location| match location.scheme() {
            | Scheme::HTTPS => location.host().ok_or_else(|| eyre!("Failed to parse repository host from URI")),
            | _ => Err(eyre!("Unsupported repository URI scheme")),
        })
    }
    pub(crate) async fn download_file(options: &DownloadOptions<'_>) -> ApiResult<()> {
        match Self::download_item(options) {
            | Ok(item) => match item.target(options.output) {
                | Ok(target) if item.is_complete_at(&target) => Ok(()),
                | Ok(_) => match DownloadTask::new(item, options.output, true, true) {
                    | Ok(task) => task.download().await,
                    | Err(why) => Err(why),
                },
                | Err(why) => Err(why),
            },
            | Err(why) => Err(why),
        }
    }
    async fn download_gitlab_via_api(options: &DownloadOptions<'_>) -> ApiResult<()> {
        match (options.repository.domain(), options.repository.id()) {
            | (Some(domain), Some(identifier)) => {
                let request = gitlab::Options::from_env()
                    .with_domain(domain)
                    .with_identifier(identifier)
                    .with_path(options.source.display().to_string())
                    .with_sha(options.version.filter(|value| !value.is_empty()).unwrap_or("HEAD"));
                match gitlab::repository_file(&request).await.and_then(|file| file.decoded_content()) {
                    | Ok(bytes) => write_file_bytes(options.output.join(options.destination), || async { Ok::<_, Report>(bytes) }).await,
                    | Err(why) => Err(why),
                }
            }
            | _ => Err(eyre!("Failed to build GitLab API request for repository path")),
        }
    }
    pub(crate) fn download_item(options: &DownloadOptions<'_>) -> ApiResult<DownloadItem> {
        let path = options.source.display().to_string();
        let request = match options.repository {
            | Repository::GitLab { .. } => {
                let branch = options.version.filter(|value| !value.is_empty()).unwrap_or("HEAD");
                let encoded_path = path.percent_encode();
                let headers = Credential::from_env(&GITLAB_CREDENTIAL_VARIABLE_PAIRS)
                    .map(Credential::into_header_pair)
                    .map(|(header, token)| http::headers([(header, ExposeSecret::expose_secret(&token))]));
                match (options.repository.domain(), options.repository.id()) {
                    | (Some(domain), Some(identifier)) => {
                        let params = Params::new()
                            .with_template("identifier", Some(identifier.as_str()))
                            .with_template("file_path", Some(encoded_path.as_str()))
                            .with_keyvalue("ref", Some(branch))
                            .build();
                        Endpoint::from_template("gitlab::api")
                            .map(|endpoint| endpoint.with_domain(domain))
                            .and_then(|endpoint| endpoint.resource_url("repository-file-raw", Some(params)))
                            .map(|url| (url, headers))
                    }
                    | _ => Err(eyre!("Failed to build GitLab API request for repository path")),
                }
            }
            | _ => options
                .repository
                .raw_url(path, options.version)
                .map(|url| (url, None))
                .ok_or_else(|| eyre!("Failed to build raw URL for repository path")),
        };
        request.map(|(url, headers)| DownloadItem {
            url,
            path: options.destination.display().to_string(),
            size: options.size,
            sha: None,
            headers,
        })
    }
    async fn file_paths(&self, directory: &str, version: Option<&str>) -> ApiResult<Vec<String>> {
        match self.repository {
            | Repository::Git { .. } => self.local_root().and_then(|root| {
                local_bucket_items(&root).map(|items| items.iter().map(|item| item.path().as_path().display().to_string()).collect())
            }),
            | Repository::GitHub { location } => match (location.path(), self.domain(), version) {
                | (Some(path), Ok(host), Some(version)) => {
                    github::tree_paths(format!("api.{host}"), path.trim_start_matches('/').to_string(), version).await
                }
                | (None, Ok(_), _) => Err(eyre!("Failed to parse GitHub repository URI")),
                | (_, Ok(_), None) => Err(eyre!("GitHub bucket source has no resolved version")),
                | (_, Err(why), _) => Err(why),
            },
            | Repository::GitLab { .. } => match self.repository.id() {
                | Some(identifier) => match self.domain() {
                    | Ok(domain) => {
                        let options = gitlab::Options::from_env()
                            .with_domain(domain)
                            .with_identifier(identifier)
                            .with_path(directory)
                            .with_sha(version.unwrap_or("HEAD"));
                        let mut page = 1_u32;
                        let mut paths = Vec::new();
                        loop {
                            match gitlab::repository_tree(&options.clone().with_page(page)).await {
                                | Ok(response) if response.entry_count == 0 => break Ok(paths),
                                | Ok(response) => {
                                    paths.extend(response.paths);
                                    page = page.saturating_add(1);
                                }
                                | Err(why) => break Err(why),
                            }
                        }
                    }
                    | Err(why) => Err(why),
                },
                | None => Err(eyre!("Missing GitLab project id")),
            },
            | Repository::HuggingFace { .. } => Err(eyre!("Hugging Face repositories are unsupported for bucket downloads")),
            | Repository::OCI { .. } => Err(eyre!("OCI artifacts are unsupported for bucket downloads")),
        }
    }
    fn local_root(&self) -> ApiResult<PathBuf> {
        self.repository
            .location()
            .local_path()
            .map(|path| PathBuf::from(path.to_absolute_path()))
            .ok_or_else(|| eyre!("Git repository has no local path — cannot list files"))
    }
    pub(crate) const fn new(repository: &'a Repository) -> Self {
        Self { repository }
    }
    async fn resolve_version(&self) -> ApiResult<Option<String>> {
        match self.repository {
            | Repository::GitHub { location } => match (self.repository.project_path(), self.domain()) {
                | (Some(path), Ok(host)) => {
                    let revision = location.revision().unwrap_or("main");
                    github::commit_sha(format!("api.{host}"), path, revision).await.map(Some)
                }
                | (None, Ok(_)) => Err(eyre!("Failed to parse GitHub repository path")),
                | (_, Err(why)) => Err(why),
            },
            | Repository::GitLab { location, .. } => match (self.repository.domain(), self.repository.id()) {
                | (Some(domain), Some(identifier)) => {
                    let options = gitlab::Options::from_env().with_domain(domain).with_identifier(identifier);
                    let revision = match location.revision() {
                        | Some(revision) if !revision.is_empty() => Ok(revision.to_string()),
                        | _ => gitlab::project_details(&options).await.and_then(|details| {
                            details
                                .default_branch
                                .filter(|value| !value.is_empty())
                                .ok_or_else(|| eyre!("GitLab bucket source has no configured or default branch"))
                        }),
                    };
                    match revision {
                        | Ok(revision) => gitlab::commit_sha(&options, &revision).await.map(Some),
                        | Err(why) => Err(why),
                    }
                }
                | _ => Err(eyre!("GitLab bucket source has no project identity")),
            },
            | _ => Ok(None),
        }
    }
}
impl BucketSourceAdapter for RepositoryBucketSource<'_> {
    fn is_local(&self) -> bool {
        self.repository.is_local()
    }
    async fn items(&self) -> ApiResult<Vec<BucketSourceItem>> {
        match self.resolve_version().await {
            | Ok(version) => match self.file_paths("", version.as_deref()).await {
                | Ok(paths) => paths
                    .into_iter()
                    .map(|path| BucketSourceItem::new(path.clone(), path, version.clone(), None))
                    .collect::<ApiResult<Vec<_>>>()
                    .and_then(BucketSourceItem::validate),
                | Err(why) => Err(why),
            },
            | Err(why) => Err(why),
        }
    }
    async fn retrieve(&self, item: &BucketSourceItem, destination: &Path) -> ApiResult<()> {
        match self.repository {
            | Repository::Git { .. } => match self.local_root() {
                | Ok(root) => {
                    let source = root.join(item.key());
                    write_file_bytes(destination.to_path_buf(), || async { read(source) }).await
                }
                | Err(why) => Err(why),
            },
            | Repository::GitHub { .. } | Repository::GitLab { .. } => {
                let output = destination.parent().unwrap_or_else(|| Path::new(""));
                let destination = destination.file_name().map(PathBuf::from);
                match destination {
                    | None => Err(eyre!("Bucket output path has no filename")),
                    | Some(destination) => {
                        let source = PathBuf::from(item.key());
                        let options = DownloadOptions {
                            repository: self.repository,
                            output,
                            source: &source,
                            destination: &destination,
                            version: item.version(),
                            size: item.size(),
                        };
                        match Self::download_file(&options).await {
                            | Ok(()) => Ok(()),
                            | Err(stream_error) => match self.repository {
                                | Repository::GitLab { .. } => match Self::download_gitlab_via_api(&options).await {
                                    | Ok(()) => Ok(()),
                                    | Err(fallback_error) => Err(eyre!(
                                        "{stream_error}; and the buffered GitLab API fallback also failed — {fallback_error}"
                                    )),
                                },
                                | _ => Err(stream_error),
                            },
                        }
                    }
                }
            }
            | Repository::HuggingFace { .. } => Err(eyre!("Hugging Face repositories are unsupported for bucket downloads")),
            | Repository::OCI { .. } => Err(eyre!("OCI artifacts are unsupported for bucket downloads")),
        }
    }
    fn source_identity(&self) -> BucketSourceIdentity {
        BucketSourceIdentity::new(BucketSourceKind::from(self.repository.clone()), self.repository.location().to_string())
    }
}
/// Enumerate a local directory as validated bucket source items.
///
/// The root is normalized to `to_absolute_path` spelling first, because `files_all` reports canonical absolute paths and relative paths are recovered by stripping that same root.
fn local_bucket_items(root: &Path) -> ApiResult<Vec<BucketSourceItem>> {
    let root = PathBuf::from(root.to_path_buf().to_absolute_path());
    files_all(root.clone(), None::<Vec<String>>)
        .into_iter()
        .filter(|path| path.is_file())
        .filter_map(|path| path.strip_prefix(&root).ok().map(Path::to_path_buf))
        .map(|relative| BucketSourceItem::new(relative.display().to_string(), relative, None, None))
        .collect::<ApiResult<Vec<_>>>()
        .and_then(BucketSourceItem::validate)
}
