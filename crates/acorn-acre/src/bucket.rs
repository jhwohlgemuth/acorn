//! Configured buckets of research activity files and their source classification.
use crate::AcreError;
use acorn_core::{Location, Repository, Scheme, SimpleOrDetailed};
use acorn_schema::bucket::{redact_locator, BucketSourceIdentity, BucketSourceKind};
use alloc::{
    boxed::Box,
    format,
    string::{String, ToString},
};
use bon::Builder;
use fluent_uri::Uri;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

type BucketInput = SimpleOrDetailed<String, BucketDetailsInput>;
pub(crate) type BucketSourceInput = SimpleOrDetailed<String, BucketSource>;

/// Configured collection of research activity files
#[derive(Builder, Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", try_from = "BucketInput")]
#[schemars(!try_from)]
#[builder(start_fn = init)]
pub struct Bucket {
    /// Bucket name
    ///
    /// See <https://schema.org/name>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Bucket description
    ///
    /// See <https://schema.org/description>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Provider used to enumerate and retrieve bucket items
    ///
    /// See <https://schema.org/codeRepository>
    pub source: BucketSource,
}
/// Configured origin of one bucket.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[non_exhaustive]
#[serde(untagged)]
pub enum BucketSource {
    /// Existing local or remote repository source.
    Repository(Repository),
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BucketDetailsInput {
    name: Option<String>,
    description: Option<String>,
    #[serde(alias = "codeRepository", alias = "repository")]
    source: BucketSourceInput,
}
impl TryFrom<&str> for Bucket {
    type Error = AcreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        BucketSource::try_from(value).map(|source| Self {
            name: None,
            description: None,
            source,
        })
    }
}
impl TryFrom<BucketInput> for Bucket {
    type Error = AcreError;

    fn try_from(value: BucketInput) -> Result<Self, Self::Error> {
        match value {
            | SimpleOrDetailed::Simple(source) => Self::try_from(source.as_str()),
            | SimpleOrDetailed::Detailed(BucketDetailsInput { name, description, source }) => {
                BucketSource::try_from(source).map(|source| Self { name, description, source })
            }
        }
    }
}
impl TryFrom<String> for Bucket {
    type Error = AcreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}
impl BucketSource {
    /// Classify one source string, naming the kind of entry that `owner` declares in any rejection.
    pub(crate) fn classify(value: &str, owner: &str) -> Result<Self, AcreError> {
        let diagnostic = match value.contains("://") {
            | true => redact_locator(value),
            | false => value.to_string(),
        };
        let invalid = |reason: &str| AcreError::new(format!("Invalid {owner} source '{diagnostic}' — {reason}"));
        let scheme = value.split_once(':').and_then(|(prefix, _)| {
            let valid = prefix.as_bytes().split_first().is_some_and(|(first, remaining)| {
                first.is_ascii_alphabetic()
                    && remaining
                        .iter()
                        .all(|character| character.is_ascii_alphanumeric() || matches!(*character, b'+' | b'-' | b'.'))
            });
            valid.then_some(prefix)
        });
        let windows_drive = matches!(value.as_bytes(), [drive, b':', ..] if drive.is_ascii_alphabetic());
        let github = || Repository::GitHub {
            location: Box::new(Location::Simple(value.to_string())),
        };
        let gitlab = || Repository::GitLab {
            id: None,
            location: Box::new(Location::Simple(value.to_string())),
        };
        let local = || Repository::Git {
            location: Box::new(Location::Simple(value.to_string())),
        };
        let repository = match (value.is_empty(), value.trim() == value, scheme, windows_drive) {
            | (true, _, _, _) => Err(invalid("source cannot be empty")),
            | (_, false, _, _) => Err(invalid("remove surrounding whitespace")),
            | (_, true, None, _) | (_, true, _, true) => Ok(local()),
            | (_, true, Some(_), false) => match Uri::parse(value) {
                | Ok(uri) => {
                    let authority = uri.authority();
                    let has_userinfo = authority.is_some_and(|value| value.userinfo().is_some());
                    let host = authority.map(|value| value.host().to_ascii_lowercase());
                    match (Scheme::from(uri.scheme().as_str()), has_userinfo, host) {
                        | (_, true, _) => Err(invalid("embedded URL credentials are unsupported")),
                        | (Scheme::File, false, _) => Ok(local()),
                        | (Scheme::HTTPS, false, Some(host)) if matches!(host.as_str(), "github.com" | "www.github.com") => Ok(github()),
                        | (Scheme::HTTPS, false, Some(host)) if !host.is_empty() => Ok(gitlab()),
                        | (scheme, false, _) => Err(invalid(&format!("unsupported or hostless URI scheme '{scheme}'"))),
                    }
                }
                | Err(_) => Err(invalid("malformed URI")),
            },
        };
        repository.map(Self::Repository)
    }
    /// Return the credential-free identity that names this source in reports and routing.
    #[must_use]
    pub fn identity(&self) -> BucketSourceIdentity {
        match self {
            | Self::Repository(repository) => {
                BucketSourceIdentity::new(BucketSourceKind::from(repository.clone()), repository.location().to_string())
            }
        }
    }
    /// Return whether this source names a local path or `file:` location.
    #[must_use]
    pub fn is_local(&self) -> bool {
        match self {
            | Self::Repository(repository) => repository.is_local(),
        }
    }
    /// Return the provider-native project path, when the repository names one.
    #[must_use]
    pub fn project(&self) -> Option<String> {
        match self {
            | Self::Repository(repository) => repository.project_path(),
        }
    }
    /// Return the repository this source reads from.
    #[must_use]
    pub const fn repository(&self) -> &Repository {
        match self {
            | Self::Repository(repository) => repository,
        }
    }
}
impl From<Repository> for BucketSource {
    fn from(value: Repository) -> Self {
        Self::Repository(value)
    }
}
/// Classify one bucket source string as a repository.
///
/// A scheme-less value or a Windows drive path names a local Git checkout.
/// A `file:` URI is a local Git checkout, an HTTPS GitHub URI is a GitHub repository, and any other hosted HTTPS URI is a GitLab project.
/// Empty values, surrounding whitespace, embedded URL credentials, malformed URIs and other schemes are rejected.
impl TryFrom<&str> for BucketSource {
    type Error = AcreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::classify(value, "bucket")
    }
}
impl TryFrom<BucketSourceInput> for BucketSource {
    type Error = AcreError;

    fn try_from(value: BucketSourceInput) -> Result<Self, Self::Error> {
        match value {
            | SimpleOrDetailed::Simple(source) => Self::try_from(source.as_str()),
            | SimpleOrDetailed::Detailed(source) => Ok(source),
        }
    }
}
impl TryFrom<String> for BucketSource {
    type Error = AcreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}
