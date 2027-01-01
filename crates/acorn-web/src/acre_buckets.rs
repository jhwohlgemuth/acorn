//! Classify the buckets and planning wikis an ACRE configuration declares for the workspace repository loader.
//!
//! The configuration is parsed and validated by [`acorn_acre`], the same code the CLI uses, so a file is valid in the browser exactly when it is valid for `acorn download`.
//! Every configured bucket or wiki is then either a loadable GitHub or GitLab request or an unsupported entry with a reason. Nothing here touches the network.
use crate::util::constants::acre_buckets::{CONFIGURATION_LIMIT, DIAGNOSTIC_LIMIT, GITHUB_HOSTS, REPOSITORY_ROUTES, SUPPORTED_FORMATS};
use acorn_acre::{AcreConfiguration, BucketSource};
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

/// One configured bucket or wiki, in configuration order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfiguredBucket {
    /// A GitHub or GitLab entry the workspace loader can request.
    Loadable(BucketRequest),
    /// An entry the workspace does not load, with the reason.
    Unsupported(UnsupportedBucket),
}
/// Configuration list an entry comes from, which decides how much of its repository loads.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    /// An entry of `buckets`: projects and any planning wikis at the target.
    Bucket,
    /// An entry of `wikis`: only the `.wiki` folder at the target.
    Wiki,
}
/// Hosted repository provider the workspace loader supports.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Provider {
    /// A repository on `github.com`.
    GitHub,
    /// A project on any other public HTTPS host.
    GitLab,
}
/// A configured bucket or wiki the workspace loader can request.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BucketRequest {
    /// Position of the entry in its configuration list.
    pub index: usize,
    /// List the entry comes from.
    pub kind: EntryKind,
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
/// A configured bucket or wiki the workspace does not load.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnsupportedBucket {
    /// Position of the entry in its configuration list.
    pub index: usize,
    /// List the entry comes from.
    pub kind: EntryKind,
    /// Configured location, shown so the user can recognize the entry.
    pub location: String,
    /// Configured bucket name.
    pub name: Option<String>,
    /// Why the workspace does not load it.
    pub reason: String,
}
impl BucketRequest {
    /// Count the requested buckets and wikis in words, such as `2 buckets and 1 wiki`.
    #[must_use]
    pub fn summary(requests: &[Self]) -> String {
        let count = |kind: EntryKind| requests.iter().filter(|request| request.kind == kind).count();
        let phrase = |count: usize, noun: &str| format!("{count} {noun}{}", if count == 1 { "" } else { "s" });
        let (buckets, wikis) = (count(EntryKind::Bucket), count(EntryKind::Wiki));
        match (buckets, wikis) {
            | (_, 0) => phrase(buckets, "bucket"),
            | (0, _) => phrase(wikis, "wiki"),
            | _ => format!("{} and {}", phrase(buckets, "bucket"), phrase(wikis, "wiki")),
        }
    }
    /// Return the configured name, or the entry's kind and one-based position.
    #[must_use]
    pub fn title(&self) -> String {
        self.kind.title(self.name.as_deref(), self.index)
    }
    fn included_in(self, bucket: &str) -> UnsupportedBucket {
        UnsupportedBucket {
            index: self.index,
            kind: self.kind,
            location: self.url,
            name: self.name,
            reason: format!("Already included in {bucket}."),
        }
    }
    /// Return whether loading this bucket also loads the folder `wiki` names.
    ///
    /// Only entries that ask for the same revision the same way are compared; nothing is fetched to resolve a default branch.
    fn includes(&self, wiki: &Self) -> bool {
        let folder = format!("{}/", self.url);
        let nested = self.url.contains("/tree/") && wiki.url.starts_with(&folder);
        self.reference == wiki.reference && (self.url == wiki.url || nested)
    }
}
impl ConfiguredBucket {
    /// Read the ACRE configuration `content` from a file called `file_name` and classify its buckets and wikis.
    ///
    /// The format is [`MimeType::from`] the file name, which must be one of [`SUPPORTED_FORMATS`].
    /// Content over [`CONFIGURATION_LIMIT`] bytes, content that does not parse, and a configuration that does not validate are refused
    /// with at most [`DIAGNOSTIC_LIMIT`] diagnostics. Otherwise every configured bucket is returned in order, followed by every wiki.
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
    /// Recognize a file the user opened as an ACRE configuration whose buckets and wikis the workspace can offer.
    ///
    /// Returns the classified entries only when [`ConfiguredBucket::read`] accepts the file and it declares at least one
    /// bucket or wiki; any other file, including a research activity or an empty configuration, returns `None` and loads as usual.
    #[must_use]
    pub fn recognize(file_name: &str, content: &str) -> Option<Vec<Self>> {
        Self::read(file_name, content).ok().filter(|buckets| !buckets.is_empty())
    }
    /// Return the loadable request, if this entry has one.
    #[must_use]
    pub const fn request(&self) -> Option<&BucketRequest> {
        match self {
            | Self::Loadable(request) => Some(request),
            | Self::Unsupported(_) => None,
        }
    }
    fn classify(kind: EntryKind, index: usize, name: Option<String>, source: &BucketSource) -> Self {
        let repository = source.repository();
        let noun = kind.scope();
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
            | Repository::HuggingFace { .. } => Err(format!("Hugging Face {noun}s are not supported in the workspace.")),
            | Repository::OCI { .. } => Err(format!("OCI {noun}s are not supported in the workspace.")),
        };
        let request = hosted.and_then(|(provider, project_id)| {
            provider.request_url(kind, &location).map(|url| BucketRequest {
                index,
                kind,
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
                kind,
                location,
                name,
                reason,
            })
        };
        request.map_or_else(unsupported, Self::Loadable)
    }
    /// Refuse a wiki that one of the loadable `buckets` already includes, so its plans are not listed twice.
    fn outside(self, buckets: &[Self]) -> Self {
        let including = self
            .request()
            .and_then(|wiki| buckets.iter().filter_map(Self::request).find(|bucket| bucket.includes(wiki)))
            .map(BucketRequest::title);
        match (self, including) {
            | (Self::Loadable(wiki), Some(bucket)) => Self::Unsupported(wiki.included_in(&bucket)),
            | (entry, _) => entry,
        }
    }
    fn parse(format: MimeType, content: &str) -> Result<Vec<Self>, Vec<String>> {
        AcreConfiguration::parse(content, format)
            .map_err(|failure| failure.message().lines().map(ToString::to_string).collect())
            .and_then(|configuration| {
                let classified = || {
                    let buckets = configuration
                        .buckets()
                        .enumerate()
                        .map(|(index, bucket)| Self::classify(EntryKind::Bucket, index, bucket.name.clone(), &bucket.source))
                        .collect::<Vec<_>>();
                    let wikis = configuration
                        .wikis()
                        .enumerate()
                        .map(|(index, wiki)| Self::classify(EntryKind::Wiki, index, wiki.name.clone(), &wiki.source).outside(&buckets))
                        .collect::<Vec<_>>();
                    buckets.into_iter().chain(wikis).collect()
                };
                configuration
                    .validate()
                    .map(|()| classified())
                    .map_err(|report| report.iter().map(ToString::to_string).collect())
            })
    }
}
impl EntryKind {
    /// Return the repository loader scope that reads this kind of entry.
    #[must_use]
    pub const fn scope(self) -> &'static str {
        match self {
            | Self::Bucket => "bucket",
            | Self::Wiki => "wiki",
        }
    }
    fn title(self, name: Option<&str>, index: usize) -> String {
        name.map_or_else(|| format!("{self} {}", index.saturating_add(1)), ToString::to_string)
    }
}
impl fmt::Display for EntryKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            | Self::Bucket => "Bucket",
            | Self::Wiki => "Wiki",
        };
        formatter.write_str(label)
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
    /// segment encoded again, so the preview shows exactly the URL that loads. A wiki must name a repository or folder.
    fn request_url(self, kind: EntryKind, location: &str) -> Result<String, String> {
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
                    | (true, false, true, true, true) => self.check_route(kind, &segments).map(|()| url).or_else(unsupported),
                }
            }
            | Err(_) => unsupported("is not an HTTPS URL."),
        }
    }
    fn check_route(self, kind: EntryKind, segments: &[String]) -> Result<(), &'static str> {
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
        let file = route.first().is_some_and(|first| first != "tree");
        match (project.len() >= 2, named, route.len() != 1, kind) {
            | (false, _, _, _) => Err("does not name an owner or group and a project."),
            | (_, false, _, _) => Err("is not a repository, folder (tree) or file (blob) URL."),
            | (_, _, false, _) => Err("is missing its branch or revision."),
            | (_, _, _, EntryKind::Wiki) if file => Err("is a file URL; a wiki needs a repository or folder URL."),
            | (true, true, true, _) => Ok(()),
        }
    }
}
impl UnsupportedBucket {
    /// Return the configured name, or the entry's kind and one-based position.
    #[must_use]
    pub fn title(&self) -> String {
        self.kind.title(self.name.as_deref(), self.index)
    }
}
