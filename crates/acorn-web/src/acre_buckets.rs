//! Classify the buckets an ACRE configuration declares for the workspace repository loader.
//!
//! The configuration is parsed and validated by [`acorn_acre`], the same code the CLI uses, so a file is valid in the browser exactly when it is valid for `acorn download`.
//! Every configured bucket is then either a loadable GitHub or GitLab request or an unsupported entry with a reason. Nothing here touches the network.
use acorn_acre::{AcreConfiguration, Bucket};
use acorn_core::util::{MimeType, StringConversion};
use acorn_core::{Location, Repository, Scheme};
use acorn_schema::validation::Validate;
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;
use fluent_uri::Uri;

/// Largest ACRE configuration the workspace reads, in bytes.
pub const CONFIGURATION_LIMIT: usize = 1024 * 1024;
/// Most diagnostics reported for one invalid configuration, matching the Review page.
pub const DIAGNOSTIC_LIMIT: usize = 100;
/// Host names the browser loader treats as GitHub.
const GITHUB_HOSTS: [&str; 2] = ["github.com", "www.github.com"];
/// Repository routes the browser loader accepts after the project path.
const REPOSITORY_ROUTES: [&str; 3] = ["blob", "raw", "tree"];
/// File formats the workspace reads as ACRE configuration, chosen by [`MimeType::from`] on the file name.
pub const SUPPORTED_FORMATS: [MimeType; 5] = [MimeType::Json, MimeType::Jsonc, MimeType::Ron, MimeType::Toml, MimeType::Yaml];
/// One configured bucket, in configuration order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfiguredBucket {
    /// A GitHub or GitLab bucket the workspace loader can request.
    Loadable(BucketRequest),
    /// A bucket the workspace cannot load, with the reason.
    Unsupported(UnsupportedBucket),
}
/// Hosted repository provider the workspace loader supports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provider {
    /// A repository on `github.com`.
    GitHub,
    /// A project on any other public HTTPS host.
    GitLab,
}
/// A configured bucket the workspace loader can request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BucketRequest {
    /// Position of the bucket in the configuration's `buckets` list.
    pub index: usize,
    /// Configured bucket name.
    pub name: Option<String>,
    /// GitLab project ID from the configuration; shown, but the loader works from `url`.
    pub project_id: Option<u64>,
    /// Hosted provider.
    pub provider: Provider,
    /// Requested branch, tag or commit; empty means the repository default.
    pub reference: String,
    /// HTTPS repository, folder or file URL passed to the loader.
    pub url: String,
}
/// A configured bucket the workspace cannot load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnsupportedBucket {
    /// Position of the bucket in the configuration's `buckets` list.
    pub index: usize,
    /// Configured location, shown so the user can recognize the entry.
    pub location: String,
    /// Configured bucket name.
    pub name: Option<String>,
    /// Why the workspace cannot load it.
    pub reason: String,
}
impl ConfiguredBucket {
    /// Read the ACRE configuration `content` from a file called `file_name` and classify its buckets.
    ///
    /// The format is [`MimeType::from`] the file name, which must be one of [`SUPPORTED_FORMATS`].
    /// Content over [`CONFIGURATION_LIMIT`] bytes, content that does not parse, and a configuration that does not validate are refused
    /// with at most [`DIAGNOSTIC_LIMIT`] diagnostics. Otherwise every configured bucket is returned in order.
    pub fn read(file_name: &str, content: &str) -> Result<Vec<Self>, Vec<String>> {
        let format = MimeType::from(file_name);
        let supported = SUPPORTED_FORMATS.contains(&format);
        let size = content.len();
        let names = SUPPORTED_FORMATS
            .iter()
            .map(|format| format!(".{}", format.file_type()))
            .collect::<Vec<_>>()
            .join(", ");
        let unsupported = format!("{file_name} is not a supported ACRE configuration file. Choose a {names} file.");
        let oversized = format!("{file_name} is {size} bytes; ACRE configuration files are limited to {CONFIGURATION_LIMIT} bytes.");
        let read = match (supported, size > CONFIGURATION_LIMIT) {
            | (false, _) => Err(Vec::from([unsupported])),
            | (true, true) => Err(Vec::from([oversized])),
            | (true, false) => Self::parse(format, content),
        };
        read.map_err(|diagnostics: Vec<String>| diagnostics.into_iter().take(DIAGNOSTIC_LIMIT).collect())
    }
    /// Recognize a file the user opened as an ACRE configuration whose buckets the workspace can offer.
    ///
    /// Returns the classified buckets only when [`ConfiguredBucket::read`] accepts the file and it declares at least one
    /// bucket; any other file, including a research activity or an empty configuration, returns `None` and loads as usual.
    #[must_use]
    pub fn recognize(file_name: &str, content: &str) -> Option<Vec<Self>> {
        Self::read(file_name, content).ok().filter(|buckets| !buckets.is_empty())
    }
    /// Return the loadable request, if this bucket has one.
    #[must_use]
    pub const fn request(&self) -> Option<&BucketRequest> {
        match self {
            | Self::Loadable(request) => Some(request),
            | Self::Unsupported(_) => None,
        }
    }
    fn classify(index: usize, bucket: &Bucket) -> Self {
        let repository = bucket.source.repository();
        let name = bucket.name.clone();
        let (location, reference, declared_https) = match repository.location() {
            | Location::Simple(value) => (value.clone(), String::new(), true),
            | Location::Detailed { scheme, uri, revision } => (uri.clone(), revision.clone().unwrap_or_default(), matches!(scheme, Scheme::HTTPS)),
        };
        let local = repository.is_local() || !location.contains("://");
        let hosted = match repository {
            | Repository::GitHub { .. } | Repository::GitLab { .. } if !declared_https => {
                Err(format!("Location '{location}' declares a scheme other than https."))
            }
            | Repository::GitHub { .. } => Ok((Provider::GitHub, None)),
            | Repository::GitLab { id, .. } => Ok((Provider::GitLab, *id)),
            | Repository::Git { .. } if local => Err("Local paths and file: sources cannot be loaded in the browser.".to_string()),
            | Repository::Git { .. } => Err("Generic Git repositories are not supported; use a GitHub or GitLab repository.".to_string()),
            | Repository::HuggingFace { .. } => Err("Hugging Face buckets are not supported in the workspace.".to_string()),
            | Repository::OCI { .. } => Err("OCI buckets are not supported in the workspace.".to_string()),
        };
        let request = hosted.and_then(|(provider, project_id)| {
            provider.request_url(&location).map(|url| BucketRequest {
                index,
                name: name.clone(),
                project_id,
                provider,
                reference,
                url,
            })
        });
        let unsupported = |reason| {
            Self::Unsupported(UnsupportedBucket {
                index,
                location,
                name,
                reason,
            })
        };
        request.map_or_else(unsupported, Self::Loadable)
    }
    fn parse(format: MimeType, content: &str) -> Result<Vec<Self>, Vec<String>> {
        AcreConfiguration::parse(content, format)
            .map_err(|failure| failure.message().lines().map(ToString::to_string).collect())
            .and_then(|configuration| {
                let classified = || {
                    configuration
                        .buckets()
                        .enumerate()
                        .map(|(index, bucket)| Self::classify(index, bucket))
                        .collect()
                };
                configuration
                    .validate()
                    .map(|()| classified())
                    .map_err(|report| report.iter().map(ToString::to_string).collect())
            })
    }
}
impl fmt::Display for Provider {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            | Self::GitHub => "GitHub",
            | Self::GitLab => "GitLab",
        };
        formatter.write_str(label)
    }
}
impl Provider {
    /// Format a configured location as the URL the browser loader requests for this provider.
    ///
    /// The location must be a public HTTPS URL with no credentials, query, fragment or port other than 443, a host on
    /// the provider's side of the GitHub split, a path naming an owner (or GitLab group) and project, and at most a
    /// `tree`, `blob` or `raw` route with a revision after it. Its path is formatted rather than refused: segments are
    /// percent-decoded, control characters removed, `\`, `.` and `..` resolved by [`Location::normalize`], and each
    /// segment encoded again, so the preview shows exactly the URL that loads.
    fn request_url(self, location: &str) -> Result<String, String> {
        let unsupported = |reason: &str| Err(format!("{self} location '{location}' {reason}"));
        match Uri::parse(location.trim()) {
            | Ok(uri) => {
                let authority = uri.authority();
                let host = authority.map(|value| value.host().to_ascii_lowercase()).unwrap_or_default();
                let port = authority.and_then(|value| value.port()).map(|port| port.as_str()).unwrap_or_default();
                let credentials = authority
                    .and_then(|value| value.userinfo())
                    .is_some_and(|userinfo| !userinfo.as_str().is_empty());
                let https = uri.scheme().as_str().eq_ignore_ascii_case("https");
                let query = uri.query().is_some_and(|query| !query.as_str().is_empty());
                let fragment = uri.fragment().is_some_and(|fragment| !fragment.as_str().is_empty());
                let extra = credentials || query || fragment || !(port.is_empty() || port == "443");
                let github = GITHUB_HOSTS.contains(&host.as_str());
                let decoded = uri
                    .path()
                    .segments_if_absolute()
                    .map(|split| {
                        split
                            .map(|segment| segment.decode().to_string().ok().map(|value| value.into_owned()))
                            .collect::<Option<Vec<_>>>()
                    })
                    .unwrap_or_else(|| Some(Vec::new()));
                let text = decoded.is_some();
                let path = decoded
                    .unwrap_or_default()
                    .join("/")
                    .chars()
                    .filter(|character| !character.is_control())
                    .collect::<String>();
                let normalized = Location::Simple(path).normalize();
                let segments = normalized
                    .split('/')
                    .filter(|segment| !segment.is_empty() && *segment != "..")
                    .map(ToString::to_string)
                    .collect::<Vec<_>>();
                let encoded = segments
                    .iter()
                    .map(|segment| segment.as_str().percent_encode())
                    .collect::<Vec<_>>()
                    .join("/");
                let url = format!("https://{host}/{encoded}");
                let public = Location::from(location.trim()).has_public_host();
                let provider_host = github == matches!(self, Self::GitHub);
                match (https, extra, public, provider_host, text) {
                    | (false, _, _, _, _) => unsupported("is not an HTTPS URL."),
                    | (_, true, _, _, _) => unsupported("has credentials, a query, a fragment or a port."),
                    | (_, _, false, _, _) => unsupported("is not on a public host."),
                    | (_, _, _, false, _) => unsupported("is on the wrong host for this provider."),
                    | (_, _, _, _, false) => unsupported("has a path that is not UTF-8 text."),
                    | (true, false, true, true, true) => self.check_route(&segments).map(|()| url).or_else(unsupported),
                }
            }
            | Err(_) => unsupported("is not an HTTPS URL."),
        }
    }
    fn check_route(self, segments: &[String]) -> Result<(), &'static str> {
        let marker = match self {
            | Self::GitHub => Some(2.min(segments.len())),
            | Self::GitLab => segments.iter().position(|segment| segment == "-"),
        };
        let (project, route) = segments.split_at(marker.unwrap_or(segments.len()));
        let route = match (self, route.split_first()) {
            | (Self::GitLab, Some((first, remaining))) if first == "-" => remaining,
            | _ => route,
        };
        let named = route.first().is_none_or(|first| REPOSITORY_ROUTES.contains(&first.as_str()));
        match (project.len() >= 2, named, route.len() != 1) {
            | (false, _, _) => Err("does not name an owner or group and a project."),
            | (_, false, _) => Err("is not a repository, folder (tree) or file (blob) URL."),
            | (_, _, false) => Err("is missing its branch or revision."),
            | (true, true, true) => Ok(()),
        }
    }
}
