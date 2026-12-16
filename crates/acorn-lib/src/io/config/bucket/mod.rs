//! Bucket transfer and local copy logic
use self::source::{ArchiveBucketSource, BucketSourceAdapter, RepositoryBucketSource};
#[cfg(feature = "netrc")]
use crate::io::http::{download_with_progress_netrc, NetrcDownloadOptions};
use crate::io::{
    bagit::Bag,
    config::transfer::{transfer_bucket_files, TransferManifest, TransferPolicy},
    http::download_with_progress,
    ApiResult, ArchiveCandidate,
};
use crate::util::constants::app::APPLICATION;
use acorn_core::{options::RuntimeOptions, util::MimeType};
use acorn_host::fs::{file_uri_to_path, TemporaryDirectory};
#[cfg(feature = "netrc")]
use acorn_host::{http::HttpPolicy, netrc::Netrc};
use bon::Builder;
use color_eyre::eyre::eyre;
use futures::{future, stream, StreamExt, TryStreamExt};
use serde::{Deserialize, Serialize};
pub use source::{BagArchive, BucketSource, BucketSourceIdentity, BucketSourceKind};
use std::path::{Path, PathBuf};

pub mod source;
/// Options for bucket transfers
pub type BucketOptions = RuntimeOptions<BucketExtension, PathBuf>;
/// One import or download source taken from a configuration entry or command-line URI.
#[derive(Clone, Debug)]
pub enum SourceInput {
    /// Bucket already described by a configuration entry.
    Bucket(Bucket),
    /// URI or local path that must be classified before it can be transferred.
    Uri(String),
}
/// Collection of research activity files being transferred.
///
/// Configured buckets are [`acorn_acre::Bucket`] values and convert into this runtime type, which can also hold a verified BagIt archive payload.
#[derive(Builder, Clone, Debug)]
#[builder(start_fn = init)]
pub struct Bucket {
    /// Bucket name
    ///
    /// See <https://schema.org/name>
    pub name: Option<String>,
    /// Bucket description
    ///
    /// See <https://schema.org/description>
    pub description: Option<String>,
    /// Provider used to enumerate and retrieve bucket items
    ///
    /// See <https://schema.org/codeRepository>
    pub source: BucketSource,
}
/// Bucket-specific transfer options
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BucketExtension {
    /// Rewrite deprecated research activity fields before ingestion
    pub canonicalize: bool,
    /// Replace existing files or directories at selected output paths
    pub clobber: bool,
    /// Optional path to the activity database
    pub database_path: Option<PathBuf>,
    /// Save transferred files directly beneath the output directory
    pub flatten: bool,
    /// Disable ingestion into the local activity database
    pub no_local_database: bool,
    /// Reject deprecated research activity fields during ingestion
    pub strict: bool,
}
/// A collection of buckets that can be transferred together
#[derive(Clone, Debug, Default)]
pub struct Buckets(pub Vec<Bucket>);
/// A bucket resolved for transfer, together with the temporary storage that must outlive it.
#[derive(Debug)]
pub struct ResolvedBucket {
    bucket: Bucket,
    /// Location this bucket was resolved from, reported as transfer provenance.
    provenance: Option<String>,
    /// Downloaded archive and extraction staging for archive-backed payloads.
    ///
    /// Dropping this directory before the transfer would delete the payload, so callers transfer through this type rather than extracting the bare bucket.
    _temporary: Option<TemporaryDirectory>,
}
/// Explicit bucket sources resolved and downloaded as one transfer batch.
#[derive(Clone, Debug, Default)]
pub struct Sources(Vec<SourceInput>);
/// Credentials and transport trust selected for one remote archive operation.
#[cfg(feature = "netrc")]
pub struct NetrcArchiveContext<'a> {
    credentials: &'a Netrc,
    http_policy: Option<HttpPolicy>,
}
#[cfg(feature = "netrc")]
impl<'a> NetrcArchiveContext<'a> {
    /// Use these credentials with the standard HTTPS transport policy.
    pub fn new(credentials: &'a Netrc) -> Self {
        Self {
            credentials,
            http_policy: None,
        }
    }
    /// Trust additional roots or apply a narrower transport policy for this operation.
    pub fn with_http_policy(mut self, policy: HttpPolicy) -> Self {
        self.http_policy = Some(policy);
        self
    }
}
impl Bucket {
    /// Resolves and verifies a local or remote BagIt archive as a payload bucket.
    ///
    /// The bag is resolved at the archive root or beneath one enclosing directory, verified in full before any payload is published, and reduced to its `data/` directory so BagIt tag files never reach the output.
    /// The returned location is the original archive URI, which callers pass along as transfer provenance.
    ///
    /// The `temporary` directory owns the downloaded archive and extraction staging, so it must outlive the transfer that consumes the returned bucket.
    pub async fn archive(source: &str, format: Option<MimeType>, temporary: &TemporaryDirectory, offline: bool) -> ApiResult<(Self, String)> {
        let local = file_uri_to_path(source).unwrap_or_else(|_| PathBuf::from(source));
        let archive_path = match local.is_file() {
            | true => Ok(local),
            | false if offline => Err(eyre!("Offline mode cannot transfer remote archive: {source}")),
            | false => {
                let path = temporary.path().join("archive");
                download_with_progress(source, &path, |_, _| {}, None, None, None, None)
                    .await
                    .map(|_| path)
            }
        };
        archive_path.and_then(|path| Self::verified_archive(source, path, format, temporary))
    }
    /// Download, verify, and stage an eligible HTTPS BagIt archive with explicit netrc credentials.
    #[cfg(feature = "netrc")]
    pub async fn archive_with_netrc(
        source: &str,
        format: Option<MimeType>,
        temporary: &TemporaryDirectory,
        offline: bool,
        context: &NetrcArchiveContext<'_>,
    ) -> ApiResult<(Self, String)> {
        match (offline, netrc_archive_eligible(source, format.as_ref())) {
            | (true, _) => Err(eyre!("Offline mode cannot transfer authenticated remote archives")),
            | (_, false) => Err(eyre!("Netrc authentication requires an HTTPS archive source")),
            | (false, true) => {
                let path = temporary.path().join("archive");
                let transfer = NetrcDownloadOptions {
                    http_policy: context.http_policy.clone(),
                    ..NetrcDownloadOptions::new(context.credentials)
                };
                download_with_progress_netrc(source, &path, |_, _| {}, transfer)
                    .await
                    .and_then(|()| Self::verified_archive(&acorn_host::http::redact_url(source), path, format, temporary))
            }
        }
    }
    fn verified_archive(source: &str, path: PathBuf, format: Option<MimeType>, temporary: &TemporaryDirectory) -> ApiResult<(Self, String)> {
        ArchiveCandidate::from(path)
            .extract(Some(temporary.path().join("extracted")), format)
            .and_then(|root| bag_root(&root))
            .and_then(Bag::verify_payload)
            .map(|payload| (Self::from_payload(source, payload), source.to_string()))
    }
    /// Copy files from a local bucket to a local directory
    pub async fn copy_files(self, options: &BucketOptions) -> ApiResult<TransferManifest> {
        let Self { name, source, .. } = self;
        match source.is_local() {
            | true => source.transfer_files(name, options).await,
            | false => Ok(TransferManifest::empty(name, source.identity())),
        }
    }
    /// Get the hosting domain for a repository-backed bucket
    #[cfg(test)]
    pub(crate) fn domain(&self) -> ApiResult<String> {
        match &self.source {
            | BucketSource::Repository(repository) => RepositoryBucketSource::new(repository).domain(),
            | BucketSource::Archive(_) => Err(eyre!("Archive payloads have no repository domain")),
        }
    }
    /// Downloads this bucket to a local output directory and ingests supported research activity data.
    pub async fn download(self, options: &BucketOptions, provenance: Option<&str>) -> ApiResult<usize> {
        self.transfer(options, TransferPolicy::Download, provenance).await
    }
    /// Download files from a remote bucket to a local directory
    pub async fn download_files(self, options: &BucketOptions) -> ApiResult<TransferManifest> {
        self.transfer_files(options).await
    }
    /// Imports this bucket and ingests supported research activity data.
    pub async fn import(self, options: &BucketOptions, provenance: Option<&str>) -> ApiResult<usize> {
        self.transfer(options, TransferPolicy::Import, provenance).await
    }
    /// Transfers this bucket and ingests supported research activity data.
    pub async fn transfer(self, options: &BucketOptions, policy: TransferPolicy, provenance: Option<&str>) -> ApiResult<usize> {
        match (policy, &self.source, options.common.offline) {
            | (TransferPolicy::Download, source, _) if source.is_download_restricted() => {
                Err(eyre!("Bucket download requires a remote bucket source"))
            }
            | (_, source, true) if !source.is_local() => Err(eyre!("Offline mode cannot transfer remote bucket sources")),
            | _ => self.transfer_files(options).await.and_then(|manifest| {
                let manifest = match provenance {
                    | Some(source) => manifest.with_source_locator(source),
                    | None => manifest,
                };
                let count = manifest.count();
                manifest
                    .canonicalize(options)
                    .and_then(|manifest| manifest.ingest(options))
                    .map(|()| count)
            }),
        }
    }
    async fn transfer_files(self, options: &BucketOptions) -> ApiResult<TransferManifest> {
        let Self { name, source, .. } = self;
        source.transfer_files(name, options).await
    }
}
impl Buckets {
    /// Transfers all buckets and returns the total number of processed items.
    pub async fn transfer(self, options: &BucketOptions, policy: TransferPolicy) -> ApiResult<usize> {
        match options.output {
            | Some(_) => {
                stream::iter(self.0)
                    .then(|bucket| bucket.transfer(options, policy, None))
                    .try_fold(0_usize, |total, count| future::ready(Ok(total.saturating_add(count))))
                    .await
            }
            | None => Ok(0),
        }
    }
}
impl From<Vec<Bucket>> for Buckets {
    fn from(value: Vec<Bucket>) -> Self {
        Self(value)
    }
}
impl BucketSource {
    pub(crate) fn identity(&self) -> BucketSourceIdentity {
        match self {
            | Self::Archive(archive) => ArchiveBucketSource::new(archive).source_identity(),
            | Self::Repository(repository) => RepositoryBucketSource::new(repository).source_identity(),
        }
    }
    async fn transfer_files(&self, name: Option<String>, options: &BucketOptions) -> ApiResult<TransferManifest> {
        match self {
            | Self::Archive(archive) => transfer_bucket_files(name, &ArchiveBucketSource::new(archive), options).await,
            | Self::Repository(repository) => transfer_bucket_files(name, &RepositoryBucketSource::new(repository), options).await,
        }
    }
}
impl ResolvedBucket {
    /// Transfers this bucket and ingests supported research activity data.
    ///
    /// This consumes the resolved source so the temporary directory that owns an archive payload cannot be dropped while its files are being read.
    pub async fn transfer(self, options: &BucketOptions, policy: TransferPolicy) -> ApiResult<usize> {
        self.bucket.transfer(options, policy, self.provenance.as_deref()).await
    }
}
impl From<Bucket> for SourceInput {
    fn from(value: Bucket) -> Self {
        Self::Bucket(value)
    }
}
impl TryFrom<acorn_acre::Bucket> for SourceInput {
    type Error = color_eyre::eyre::Report;
    fn try_from(value: acorn_acre::Bucket) -> Result<Self, Self::Error> {
        Bucket::try_from(value).map(Self::Bucket)
    }
}
impl From<String> for SourceInput {
    fn from(value: String) -> Self {
        Self::Uri(value)
    }
}
impl SourceInput {
    /// Resolves this source to a bucket under the caller's transfer policy.
    ///
    /// Local directories, local archive files, `file:` URIs, and URIs that name a supported archive resolve to a local directory bucket or to a verified BagIt archive payload.
    /// Any other URI resolves to a remote repository bucket.
    ///
    /// `format` forces archive handling instead of inferring it from the source.
    pub async fn resolve(self, format: Option<MimeType>, offline: bool) -> ApiResult<ResolvedBucket> {
        match self {
            | Self::Bucket(bucket) => Ok(ResolvedBucket {
                bucket,
                provenance: None,
                _temporary: None,
            }),
            | Self::Uri(source) => {
                let path = file_uri_to_path(&source).unwrap_or_else(|_| PathBuf::from(&source));
                let inferred = MimeType::from(source.as_str());
                let forced = format.is_some();
                match (path.is_dir(), path.is_file(), forced, inferred) {
                    | (true, _, false, _) => match path.canonicalize() {
                        | Ok(path) => Ok(ResolvedBucket {
                            bucket: Bucket::from(path.as_path()),
                            provenance: Some(source),
                            _temporary: None,
                        }),
                        | Err(why) => Err(why.into()),
                    },
                    | (_, true, _, _) | (_, _, true, _) | (_, _, _, MimeType::Gzip | MimeType::SevenZip | MimeType::Tar | MimeType::Zip) => {
                        match TemporaryDirectory::create(&format!("{APPLICATION}-bagit")) {
                            | Ok(temporary) => match Bucket::archive(&source, format, &temporary, offline).await {
                                | Ok((bucket, provenance)) => Ok(ResolvedBucket {
                                    bucket,
                                    provenance: Some(provenance),
                                    _temporary: Some(temporary),
                                }),
                                | Err(why) => Err(why),
                            },
                            | Err(why) => Err(why.into()),
                        }
                    }
                    | (_, _, _, _) if source.contains("://") => match Bucket::try_from(source.as_str()) {
                        | Ok(bucket) => Ok(ResolvedBucket {
                            bucket,
                            provenance: Some(source),
                            _temporary: None,
                        }),
                        | Err(why) => Err(why),
                    },
                    | _ => Err(eyre!("Source does not exist or has an unsupported format: {source}")),
                }
            }
        }
    }
    /// Resolve only an HTTPS BagIt archive using one explicit credential context.
    #[cfg(feature = "netrc")]
    pub async fn resolve_with_netrc(self, format: Option<MimeType>, offline: bool, context: &NetrcArchiveContext<'_>) -> ApiResult<ResolvedBucket> {
        match (offline, self) {
            | (true, _) => Err(eyre!("Offline mode cannot transfer authenticated remote archives")),
            | (false, Self::Uri(source)) if netrc_archive_eligible(&source, format.as_ref()) => {
                match TemporaryDirectory::create(&format!("{APPLICATION}-bagit")) {
                    | Ok(temporary) => match Bucket::archive_with_netrc(&source, format, &temporary, false, context).await {
                        | Ok((bucket, provenance)) => Ok(ResolvedBucket {
                            bucket,
                            provenance: Some(provenance),
                            _temporary: Some(temporary),
                        }),
                        | Err(why) => Err(why),
                    },
                    | Err(why) => Err(why.into()),
                }
            }
            | (false, _) => Err(eyre!("Netrc authentication requires HTTPS archive sources only")),
        }
    }
}
impl From<Vec<SourceInput>> for Sources {
    fn from(value: Vec<SourceInput>) -> Self {
        Self(value)
    }
}
impl Sources {
    /// Resolve and download these sources through the direct command's transfer policy.
    pub async fn download(self, options: &BucketOptions, format: Option<MimeType>) -> ApiResult<usize> {
        match self.0.is_empty() {
            | true => Err(eyre!("No download URL or configuration file found")),
            | false => {
                stream::iter(self.0)
                    .then(|source| {
                        let format = format.clone();
                        async move {
                            match source.resolve(format, options.common.offline).await {
                                | Ok(bucket) => bucket.transfer(options, TransferPolicy::Download).await,
                                | Err(why) => Err(why),
                            }
                        }
                    })
                    .try_fold(0_usize, |total, count| future::ready(Ok(total.saturating_add(count))))
                    .await
            }
        }
    }
    /// Check an opt-in netrc batch before loading credentials or creating transfer output.
    #[cfg(feature = "netrc")]
    pub fn validate_netrc_sources(&self, offline: bool, format: Option<&MimeType>) -> ApiResult<()> {
        match (
            self.0.is_empty(),
            offline,
            self.0.iter().all(|source| match source {
                | SourceInput::Uri(uri) => netrc_archive_eligible(uri, format),
                | SourceInput::Bucket(_) => false,
            }),
        ) {
            | (true, _, _) => Err(eyre!("No download URL or configuration file found")),
            | (_, true, _) => Err(eyre!("Offline mode cannot transfer authenticated remote archives")),
            | (_, _, false) => Err(eyre!("Netrc authentication requires HTTPS archive sources only")),
            | (false, false, true) => Ok(()),
        }
    }
    /// Download a batch of HTTPS BagIt archives with one explicit credential context.
    ///
    /// Every source is checked before a temporary directory, network request, or output write.
    #[cfg(feature = "netrc")]
    pub async fn download_with_netrc(self, options: &BucketOptions, format: Option<MimeType>, context: &NetrcArchiveContext<'_>) -> ApiResult<usize> {
        match self.validate_netrc_sources(options.common.offline, format.as_ref()) {
            | Err(why) => Err(why),
            | Ok(()) => {
                stream::iter(self.0)
                    .then(|source| {
                        let format = format.clone();
                        async move {
                            match source.resolve_with_netrc(format, false, context).await {
                                | Ok(bucket) => bucket.transfer(options, TransferPolicy::Download).await,
                                | Err(why) => Err(why),
                            }
                        }
                    })
                    .try_fold(0_usize, |total, count| future::ready(Ok(total.saturating_add(count))))
                    .await
            }
        }
    }
}
#[cfg(feature = "netrc")]
fn netrc_archive_eligible(source: &str, format: Option<&MimeType>) -> bool {
    reqwest::Url::parse(source).ok().is_some_and(|url| {
        url.scheme() == "https"
            && url.host_str().is_some()
            && matches!(
                format.cloned().unwrap_or_else(|| MimeType::from(url.path())),
                MimeType::Gzip | MimeType::SevenZip | MimeType::Tar | MimeType::Zip
            )
    })
}
fn bag_root(root: &Path) -> ApiResult<PathBuf> {
    match root.join("bagit.txt").is_file() {
        | true => Ok(root.to_path_buf()),
        | false => root
            .read_dir()
            .map_err(Into::into)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .filter_map(|entry| entry.file_type().ok().filter(|kind| kind.is_dir()).map(|_| entry.path()))
                    .collect::<Vec<_>>()
            })
            .and_then(|directories| match directories.as_slice() {
                | [directory] if directory.join("bagit.txt").is_file() => Ok(directory.clone()),
                | _ => Err(eyre!("BagIt metadata must be at the archive root or beneath one enclosing directory")),
            }),
    }
}

#[cfg(all(test, feature = "netrc"))]
mod tests;
