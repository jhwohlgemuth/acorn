//! Portable, credential-free bucket identity shared by host configuration and workspace projections.
use acorn_core::prelude::alloc::{format, String, ToString};
use acorn_core::{Location, Repository, Scheme};
use bon::Builder;
use fluent_uri::Uri;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

/// Stable class of bucket source used in manifests and provenance.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[non_exhaustive]
#[serde(rename_all = "lowercase")]
pub enum BucketSourceKind {
    /// Verified BagIt archive payload.
    Archive,
    /// Generic Git repository.
    Git,
    /// GitHub repository.
    GitHub,
    /// GitLab repository.
    GitLab,
    /// Hugging Face repository.
    HuggingFace,
    /// OCI artifact repository.
    OCI,
}
/// Named workspace bucket, optionally with the credential-free identity of its source.
/// ### Example
/// ```rust
/// use acorn_schema::bucket::{Bucket, BucketSourceIdentity, BucketSourceKind};
///
/// let source = BucketSourceIdentity::new(BucketSourceKind::Git, "https://user:token@example.com/repo.git?x=1");
/// let bucket = Bucket::init().name("research").source(source).build();
/// assert_eq!(bucket.name, "research");
/// assert_eq!(bucket.source.map(|source| source.locator().to_string()), Some("https://example.com/repo.git".to_string()));
/// ```
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields)]
pub struct Bucket {
    /// Configured bucket name; plan identifiers use it as their namespace.
    pub name: String,
    /// Credential-free source identity, when the bucket came from configuration.
    pub source: Option<BucketSourceIdentity>,
}
/// Credential-free identity of a configured bucket source.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BucketSourceIdentity {
    kind: BucketSourceKind,
    locator: String,
}
impl From<&str> for Bucket {
    fn from(name: &str) -> Self {
        Self::init().name(name).build()
    }
}
impl BucketSourceIdentity {
    /// Return the stable source class.
    pub const fn kind(&self) -> BucketSourceKind {
        self.kind
    }
    /// Return the credential-free source locator.
    pub fn locator(&self) -> &str {
        &self.locator
    }
    /// Create an identity, removing user information, query, and fragment from HTTP(S) locators.
    pub fn new(kind: BucketSourceKind, locator: impl Into<String>) -> Self {
        let locator = locator.into();
        let scheme = Uri::parse(locator.as_str()).ok().map(|uri| Scheme::from(uri.scheme().as_str()));
        let locator = match scheme {
            | Some(Scheme::HTTP | Scheme::HTTPS) => redact_locator(&locator),
            | _ => locator,
        };
        Self { kind, locator }
    }
    /// Return a copy with a different locator, redacted like [`BucketSourceIdentity::new`].
    pub fn with_locator(&self, locator: &str) -> Self {
        Self::new(self.kind, locator)
    }
}
impl From<Repository> for BucketSourceKind {
    fn from(value: Repository) -> Self {
        match value {
            | Repository::Git { .. } => Self::Git,
            | Repository::GitHub { .. } => Self::GitHub,
            | Repository::GitLab { .. } => Self::GitLab,
            | Repository::HuggingFace { .. } => Self::HuggingFace,
            | Repository::OCI { .. } => Self::OCI,
        }
    }
}
impl From<&BucketSourceIdentity> for Location {
    fn from(identity: &BucketSourceIdentity) -> Self {
        Self::from(identity.locator())
    }
}
impl From<BucketSourceIdentity> for Location {
    fn from(identity: BucketSourceIdentity) -> Self {
        Self::from(&identity)
    }
}
/// Remove user information, query, and fragment from a locator so credentials never reach manifests, logs, or errors.
/// ### Example
/// ```rust
/// use acorn_schema::bucket::redact_locator;
///
/// assert_eq!(redact_locator("https://user:token@example.com/repo.git?token=x#top"), "https://example.com/repo.git");
/// assert_eq!(redact_locator("user@host:repo"), "host:repo");
/// ```
pub fn redact_locator(value: &str) -> String {
    Uri::parse(value).map_or_else(
        |_| {
            let bounded = value.split(['?', '#']).next().unwrap_or_default();
            match bounded.split_once("://") {
                | Some((scheme, rest)) => format!("{scheme}://{}", rest.rsplit_once('@').map_or(rest, |(_, safe)| safe)),
                | None => bounded.rsplit_once('@').map_or(bounded, |(_, safe)| safe).to_string(),
            }
        },
        |uri| {
            let path = uri.path();
            match uri.authority() {
                | Some(authority) => {
                    let authority = authority.as_str();
                    let authority = authority.rsplit_once('@').map_or(authority, |(_, safe)| safe);
                    format!("{}://{authority}{path}", uri.scheme())
                }
                | None => format!("{}:{path}", uri.scheme()),
            }
        },
    )
}
