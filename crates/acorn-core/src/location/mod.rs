//! Portable location and repository values.
use crate::{
    prelude::alloc::{format, Box, String, ToString, Vec},
    validation::digest,
};
use bon::bon;
use core::{convert::Infallible, str::FromStr};
use derive_more::Display;
use fluent_uri::{Uri, UriRef};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::EnumIs;
use urlencoding::encode;

/// Host prefixes [`Location::has_public_host`] refuses as loopback, private or link-local.
const PRIVATE_HOST_PREFIXES: [&str; 5] = ["10.", "127.", "169.254.", "192.168.", "localhost"];
type LocationInput = SimpleOrDetailed<String, LocationDetails>;
/// Descriptive location reference for configuration and serialization.
#[derive(Clone, Debug, Deserialize, Display, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(from = "LocationInput", untagged)]
#[schemars(!from)]
pub enum Location {
    /// Raw URI or path string.
    Simple(String),
    /// Structured location.
    #[display("{uri}")]
    Detailed {
        /// URI scheme.
        scheme: Scheme,
        /// Full URI value.
        uri: String,
        /// Optional branch, tag, or revision.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        revision: Option<String>,
    },
}
/// Git hosting repository data.
#[derive(Clone, Debug, Deserialize, Display, EnumIs, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(tag = "provider", rename_all = "lowercase")]
pub enum Repository {
    /// Generic Git repository.
    #[display("git")]
    Git {
        /// Repository location.
        #[serde(alias = "uri")]
        location: Box<Location>,
    },
    /// GitHub repository.
    #[display("github")]
    GitHub {
        /// Repository location.
        #[serde(alias = "uri")]
        location: Box<Location>,
    },
    /// GitLab repository.
    #[display("gitlab")]
    GitLab {
        /// Numeric GitLab project ID.
        id: Option<u64>,
        /// Repository location.
        #[serde(alias = "uri")]
        location: Box<Location>,
    },
    /// Hugging Face repository.
    #[display("huggingface")]
    HuggingFace {
        /// Repository location.
        #[serde(alias = "uri")]
        location: Box<Location>,
    },
    /// OCI artifact registry.
    #[display("oci")]
    OCI {
        /// OCI artifact location.
        #[serde(alias = "uri")]
        location: Box<Location>,
        /// Optional named registry profile.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        registry: Option<String>,
    },
}
/// URI scheme.
#[derive(Clone, Debug, Default, Deserialize, Display, EnumIs, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Scheme {
    /// Secure HTTP.
    #[default]
    #[display("https")]
    HTTPS,
    /// Insecure HTTP.
    #[display("http")]
    HTTP,
    /// Local file or folder.
    #[display("file")]
    File,
    /// Open Container Initiative artifact.
    #[display("oci")]
    OCI,
    /// Amazon S3 compatible object storage.
    #[display("s3")]
    S3,
    /// Secure Shell endpoint.
    #[display("ssh")]
    SSH,
    /// Unsupported scheme.
    Unsupported,
}
/// Value represented by either a concise or expanded form.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SimpleOrDetailed<S, D> {
    /// Concise representation.
    Simple(S),
    /// Expanded representation.
    Detailed(D),
}
#[derive(Deserialize, JsonSchema)]
struct LocationDetails {
    scheme: Scheme,
    uri: String,
    #[serde(default)]
    revision: Option<String>,
}
/// Release data returned by repository providers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Release {
    /// Release name.
    pub name: String,
    /// Release tag.
    pub tag_name: String,
    /// Release description.
    #[serde(alias = "body")]
    pub description: String,
    /// Creation date.
    pub created_at: String,
    /// Publication date.
    #[serde(alias = "published_at")]
    pub released_at: String,
    /// Provider response message.
    pub message: Option<String>,
}
impl From<&str> for Location {
    /// Parse a raw URI or path string, reading a Windows drive path such as `C:/data` as a path instead of a URI with scheme `C`.
    fn from(value: &str) -> Self {
        let path = Self::Simple(value.to_string());
        let scheme = UriRef::parse(value).ok().and_then(|uri| uri.scheme()).filter(|_| !path.is_absolute());
        let (uri, revision) = (value.to_string(), None);
        match scheme.map(|scheme| Scheme::from(scheme.as_str())) {
            | Some(scheme) => Self::Detailed { scheme, uri, revision },
            | None => path,
        }
    }
}
impl From<&String> for Location {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}
impl From<LocationInput> for Location {
    fn from(value: LocationInput) -> Self {
        match value {
            | SimpleOrDetailed::Simple(value) => Self::Simple(value),
            | SimpleOrDetailed::Detailed(LocationDetails { scheme, uri, revision }) => Self::Detailed { scheme, uri, revision },
        }
    }
}
impl FromStr for Location {
    type Err = Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}
impl Location {
    /// Return whether the URI host is public: a domain name or dotted-decimal IPv4 address that is not loopback, private or link-local.
    ///
    /// This is the rule the browser workspace loader applies to repository URLs.
    /// A host without a dot, an IPv6 literal, a host starting with `localhost`, and IPv4 addresses in `10.0.0.0/8`, `127.0.0.0/8`, `169.254.0.0/16`, `172.16.0.0/12` and `192.168.0.0/16` are refused.
    /// A host the browser reads as IPv4 (its last label is numeric) must also be written as plain dotted decimal, because the browser normalizes hexadecimal, octal and shortened forms such as `0x7f.0.0.1` to `127.0.0.1` before checking.
    pub fn has_public_host(&self) -> bool {
        let host = self.host().unwrap_or_default().to_ascii_lowercase();
        let labels = host.trim_end_matches('.').split('.').collect::<Vec<_>>();
        let last = labels.last().copied().unwrap_or_default();
        let hexadecimal = last.starts_with("0x");
        let numeric = hexadecimal || (!last.is_empty() && last.bytes().all(|byte| byte.is_ascii_digit()));
        let octet = |label: &&str| label.parse::<u8>().is_ok() && (*label == "0" || !label.starts_with('0'));
        let canonical = !numeric || (labels.len() == 4 && labels.iter().all(octet));
        let private_range = host
            .strip_prefix("172.")
            .and_then(|rest| rest.split('.').next())
            .and_then(|octet| octet.parse::<u8>().ok())
            .is_some_and(|octet| (16..=31).contains(&octet));
        let private = PRIVATE_HOST_PREFIXES.iter().any(|prefix| host.starts_with(prefix)) || private_range;
        host.contains('.') && !host.starts_with('[') && !private && canonical
    }
    /// Return whether the URI carries user information, such as `user:password@`, before its host.
    pub fn has_userinfo(&self) -> bool {
        self.uri()
            .is_some_and(|value| Uri::parse(value.as_str()).is_ok_and(|uri| uri.authority().is_some_and(|authority| authority.userinfo().is_some())))
    }
    /// Get a stable location hash suitable for path components.
    pub fn hash(&self) -> String {
        let host = self.host().unwrap_or_default().replace('.', "_");
        let segments = self
            .path()
            .map(|path| {
                path.split('/')
                    .filter(|segment| !(segment.is_empty() || *segment == "."))
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        [host, segments.join("_").to_lowercase()]
            .into_iter()
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
            .join("_")
    }
    /// Get the URI host.
    pub fn host(&self) -> Option<String> {
        self.uri().and_then(|value| {
            Uri::parse(value.as_str())
                .ok()
                .and_then(|uri| uri.authority().map(|auth| auth.host().to_string()))
        })
    }
    /// Return whether this location is an absolute POSIX or Windows path.
    pub fn is_absolute(&self) -> bool {
        let value = <&str>::from(self);
        let bytes = value.as_bytes();
        let windows_absolute = value.starts_with('\\')
            || matches!(
                (bytes.first(), bytes.get(1), bytes.get(2)),
                (Some(first), Some(b':'), Some(b'\\' | b'/')) if first.is_ascii_alphabetic()
            );
        value.starts_with('/') || windows_absolute
    }
    /// Return whether this location is a canonical repository-relative path.
    pub fn is_canonical_repository_path(&self) -> bool {
        let value: &str = self.into();
        let bytes = value.as_bytes();
        let platform_prefix = bytes.get(1) == Some(&b':');
        let invalid_segment = value.split('/').any(|segment| segment.is_empty() || matches!(segment, "." | ".."));
        !value.is_empty()
            && !value.starts_with('/')
            && !value.starts_with("//")
            && !value.ends_with('/')
            && !value.contains('\\')
            && !value.chars().any(char::is_control)
            && !platform_prefix
            && !invalid_segment
    }
    /// Return whether this location uses HTTP or HTTPS.
    pub fn is_http_or_https(&self) -> bool {
        matches!(self.scheme(), Scheme::HTTP | Scheme::HTTPS)
    }
    /// Return whether this location represents a local path.
    pub fn is_local(&self) -> bool {
        let value = <&str>::from(self).trim();
        let lexical = value.starts_with("file:") || value.starts_with("./") || value.starts_with("../");
        matches!(self, Self::Detailed { scheme: Scheme::File, .. }) || lexical || self.is_absolute()
    }
    /// Return whether this is an HTTP(S) location with a non-loopback host.
    pub fn is_non_loopback_http_or_https(&self) -> bool {
        self.is_http_or_https()
            && self.host().is_some_and(|host| {
                let host = host.trim_matches(['[', ']']);
                !host.eq_ignore_ascii_case("localhost") && !host.parse::<core::net::IpAddr>().is_ok_and(|address| address.is_loopback())
            })
    }
    /// Return whether this location is a syntactically valid OCI artifact reference.
    pub fn is_oci_reference(&self) -> bool {
        let value: &str = self.into();
        let has_reference_marker = value.contains(':') || value.contains('@');
        let selected = value.split(',').next().unwrap_or_default();
        let (repository, reference, digest_reference) = match selected.rsplit_once('@') {
            | Some((repository, reference)) => {
                let slash = repository.rfind('/').and_then(|index| index.checked_add(1)).unwrap_or(0);
                let repository = repository
                    .get(slash..)
                    .and_then(|suffix| suffix.rfind(':'))
                    .and_then(|index| slash.checked_add(index))
                    .and_then(|boundary| repository.get(..boundary))
                    .unwrap_or(repository);
                (repository, reference, true)
            }
            | None => {
                let slash = selected.rfind('/').and_then(|index| index.checked_add(1)).unwrap_or(0);
                selected
                    .get(slash..)
                    .and_then(|suffix| suffix.rfind(':'))
                    .and_then(|index| slash.checked_add(index))
                    .and_then(|boundary| boundary.checked_add(1).map(|start| (boundary, start)))
                    .and_then(|(boundary, start)| selected.get(..boundary).zip(selected.get(start..)))
                    .map_or((selected, "", false), |(repository, reference)| (repository, reference, false))
            }
        };
        let repository = repository.split_once('/').map_or(repository, |(first, rest)| {
            match first.contains('.') || first.contains(':') || first == "localhost" {
                | true => rest,
                | false => repository,
            }
        });
        let lowercase = repository == repository.to_ascii_lowercase();
        let valid_parts = repository.split('/').all(|part| {
            let valid_bytes = part
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-'));
            let valid_start = part.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric);
            let valid_end = part.as_bytes().last().is_some_and(u8::is_ascii_alphanumeric);
            !part.is_empty() && valid_bytes && valid_start && valid_end
        });
        let valid_repository = !repository.is_empty() && lowercase && valid_parts;
        let valid_reference = match (reference.is_empty(), digest_reference) {
            | (true, false) => {
                let registry_and_repository = selected.split_once('/');
                registry_and_repository.is_some_and(|(registry, repository)| registry.contains(':') && !repository.is_empty())
            }
            | (false, true) => digest(reference).is_ok(),
            | (false, false) => {
                !reference.is_empty()
                    && reference.len() <= 128
                    && reference
                        .bytes()
                        .enumerate()
                        .all(|(index, byte)| byte.is_ascii_alphanumeric() || byte == b'_' || (index > 0 && matches!(byte, b'.' | b'-')))
            }
            | (true, true) => false,
        };
        has_reference_marker && (digest(value).is_ok() || (valid_repository && valid_reference))
    }
    /// Return whether this location is a local path, including an unprefixed relative path.
    pub fn is_path(&self) -> bool {
        let value: &str = self.into();
        let has_uri_scheme = UriRef::parse(value).ok().and_then(|uri| uri.scheme()).is_some();
        self.is_local() || !(has_uri_scheme || self.is_oci_reference())
    }
    /// Return whether this location uses the S3 URI scheme.
    pub fn is_s3(&self) -> bool {
        self.scheme().is_s_3()
    }
    /// Normalize path separators and lexical `.` and `..` components.
    pub fn normalize(&self) -> String {
        let value: &str = self.into();
        let replaced = value.replace('\\', "/");
        let segments = replaced.split('/').fold(Vec::new(), |mut values: Vec<&str>, segment| {
            match segment {
                | "" | "." => (),
                | ".." if values.last().is_some_and(|value| *value != "..") => {
                    values.pop();
                }
                | _ => values.push(segment),
            }
            values
        });
        match segments.is_empty() {
            | true => ".".to_string(),
            | false => segments.join("/"),
        }
    }
    /// Canonical HTTP service origin, excluding credentials, paths, and default ports.
    pub fn origin(&self) -> Option<String> {
        self.uri().and_then(|value| {
            Uri::parse(value.as_str()).ok().and_then(|uri| {
                let scheme = Scheme::from(uri.scheme().as_str());
                let default_port = match scheme {
                    | Scheme::HTTP => Some(80),
                    | Scheme::HTTPS => Some(443),
                    | _ => None,
                };
                default_port.and_then(|default_port| {
                    uri.authority().filter(|authority| !authority.host().is_empty()).and_then(|authority| {
                        authority.port_to_u16().ok().map(|port| {
                            let host = authority.host().to_ascii_lowercase();
                            let port = port
                                .filter(|port| *port != default_port)
                                .map(|port| format!(":{port}"))
                                .unwrap_or_default();
                            format!("{scheme}://{host}{port}")
                        })
                    })
                })
            })
        })
    }
    /// Get the URI path.
    pub fn path(&self) -> Option<String> {
        self.uri()
            .and_then(|value| Uri::parse(value.as_str()).ok().map(|uri| uri.path().to_string()))
    }
    /// Get the URI port.
    pub fn port(&self) -> Option<u16> {
        self.uri().and_then(|value| {
            Uri::parse(value.as_str())
                .ok()
                .and_then(|uri| uri.authority().and_then(|auth| auth.port_to_u16().ok()).flatten())
        })
    }
    /// Get registry authority, preserving ports and IPv6 brackets.
    pub fn registry(&self) -> Option<String> {
        self.host()
            .map(|host| match self.port() {
                | Some(port) if host.starts_with('[') => format!("{host}:{port}"),
                | Some(port) if host.contains(':') => format!("[{host}]:{port}"),
                | Some(port) => format!("{host}:{port}"),
                | None if host.starts_with('[') => host,
                | None if host.contains(':') => format!("[{host}]"),
                | None => host,
            })
            .or_else(|| {
                let value: &str = self.into();
                value
                    .split_once('/')
                    .filter(|(candidate, repository)| {
                        let is_registry_candidate = !(repository.is_empty() || value.contains("://") || self.is_local());
                        let looks_like_registry_host = *candidate == "localhost" || candidate.contains(['.', ':']);
                        is_registry_candidate && looks_like_registry_host && self.is_oci_reference()
                    })
                    .and_then(|(candidate, _)| {
                        let candidate_uri = format!("https://{candidate}/");
                        Uri::parse(candidate_uri.as_str()).ok().and_then(|uri| {
                            uri.authority()
                                .filter(|authority| {
                                    authority.as_str() == candidate && !authority.host().is_empty() && authority.port_to_u16().is_ok()
                                })
                                .map(|_| candidate.to_string())
                        })
                    })
            })
    }
    /// Get the optional revision selected by a structured location.
    pub fn revision(&self) -> Option<&str> {
        match self {
            | Self::Detailed { revision, .. } => revision.as_deref(),
            | Self::Simple(_) => None,
        }
    }
    /// Get the location scheme.
    pub fn scheme(&self) -> Scheme {
        match self {
            | Self::Simple(value) => {
                let parsed = Uri::parse(value.as_str());
                parsed.map(|uri| Scheme::from(uri.scheme().as_str())).unwrap_or(Scheme::Unsupported)
            }
            | Self::Detailed { scheme, .. } => scheme.clone(),
        }
    }
    /// Return the normalized URI string.
    pub fn uri(&self) -> Option<String> {
        match self {
            | Self::Simple(value) => Some(value.clone()),
            | Self::Detailed { scheme, uri, .. } => {
                let parsed = Uri::parse(uri.as_str()).ok();
                parsed.map_or_else(
                    || Some(format!("{scheme}://{uri}")),
                    |parsed| {
                        let authority = parsed.authority().map(|value| value.as_str().to_string());
                        let path = parsed.path();
                        let query = parsed.query().map(|value| format!("?{value}")).unwrap_or_default();
                        let fragment = parsed.fragment().map(|value| format!("#{value}")).unwrap_or_default();
                        Some(match authority {
                            | Some(authority) if !authority.is_empty() => format!("{scheme}://{authority}{path}{query}{fragment}"),
                            | _ => format!("{scheme}:{path}{query}{fragment}"),
                        })
                    },
                )
            }
        }
    }
}
impl Default for Repository {
    fn default() -> Self {
        Self::Git {
            location: Box::new(Location::Simple("file:///".to_string())),
        }
    }
}
#[bon]
impl Repository {
    /// Get repository domain.
    pub fn domain(&self) -> Option<String> {
        self.location().host()
    }
    /// Classify a repository URL by provider domain.
    pub fn from_remote(value: &str, domain: &str) -> Option<Self> {
        let location = Location::from(value);
        let host = location.host().map(|host| host.trim_start_matches("www.").to_ascii_lowercase());
        let configured = Location::from(
            if domain.contains("://") {
                domain.to_string()
            } else {
                format!("https://{domain}")
            }
            .as_str(),
        );
        let is_gitlab = configured.host() == location.host() && configured.port() == location.port();
        match (location.scheme(), host.as_deref()) {
            | (Scheme::HTTP | Scheme::HTTPS, Some("github.com")) => {
                let location = Box::new(location);
                Some(Self::GitHub { location })
            }
            | (Scheme::HTTP | Scheme::HTTPS, Some("huggingface.co")) => {
                let location = Box::new(location);
                Some(Self::HuggingFace { location })
            }
            | (Scheme::HTTP | Scheme::HTTPS, Some(_)) if is_gitlab => {
                let location = Box::new(location);
                Some(Self::GitLab { id: None, location })
            }
            | _ => None,
        }
    }
    /// Build a GitLab repository reference.
    #[builder]
    pub fn gitlab(id: Option<u64>, location: Location) -> Self {
        Self::GitLab {
            id,
            location: Box::new(location),
        }
    }
    /// Get provider-native repository ID.
    pub fn id(&self) -> Option<String> {
        match self {
            | Self::Git { .. } | Self::GitHub { .. } | Self::OCI { .. } => None,
            | Self::HuggingFace { location } => location.path().map(|path| path.trim_start_matches('/').to_string()),
            | Self::GitLab { id: Some(id), .. } => Some(id.to_string()),
            | Self::GitLab { id: None, location } => {
                let path = location.path();
                path.and_then(|path| {
                    path.strip_prefix('/')
                        .filter(|path| !path.is_empty())
                        .map(|path| encode(path).to_string())
                })
            }
        }
    }
    /// Return whether this is a GitLab repository.
    ///
    /// This acronym-preserving alias is provided because `EnumIs` derives `is_git_lab` from the `GitLab` variant name.
    pub const fn is_gitlab(&self) -> bool {
        self.is_git_lab()
    }
    /// Return whether the repository is local.
    pub fn is_local(&self) -> bool {
        self.location().is_local()
    }
    /// Get repository location.
    pub fn location(&self) -> Location {
        match self.clone() {
            | Self::Git { location }
            | Self::GitHub { location }
            | Self::GitLab { location, .. }
            | Self::HuggingFace { location }
            | Self::OCI { location, .. } => *location,
        }
    }
    /// Return the provider-native project path.
    pub fn project_path(&self) -> Option<String> {
        match self {
            | Self::GitHub { location } | Self::HuggingFace { location } => {
                let path = location.path();
                path.and_then(|path| {
                    let mut segments = path.trim_matches('/').split('/');
                    segments
                        .next()
                        .zip(segments.next())
                        .map(|(owner, repository)| format!("{owner}/{}", repository.trim_end_matches(".git")))
                })
            }
            | Self::GitLab { id: Some(id), .. } => Some(id.to_string()),
            | Self::GitLab { id: None, location } => {
                let path = location.path();
                path.and_then(|path| {
                    let project = path.trim_matches('/').split("/-/").next().unwrap_or_default().trim_end_matches(".git");
                    (project.split('/').count() >= 2).then(|| project.to_string())
                })
            }
            | Self::Git { .. } | Self::OCI { .. } => None,
        }
    }
    /// Get a raw GitHub file URL.
    pub fn raw_url(&self, path: String, version: Option<&str>) -> Option<String> {
        match self {
            | Self::GitHub { location } => {
                let repository_path = location.path();
                repository_path.map(|value| format!("https://raw.githubusercontent.com{value}/{}/{path}", version.unwrap_or("main")))
            }
            | _ => None,
        }
    }
}
impl From<&str> for Scheme {
    fn from(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            | "https" => Self::HTTPS,
            | "http" => Self::HTTP,
            | "file" => Self::File,
            | "oci" => Self::OCI,
            | "s3" => Self::S3,
            | "ssh" => Self::SSH,
            | _ => Self::Unsupported,
        }
    }
}
impl<'a> From<&'a Location> for &'a str {
    fn from(value: &'a Location) -> Self {
        match value {
            | Location::Simple(value) | Location::Detailed { uri: value, .. } => value,
        }
    }
}

#[cfg(test)]
mod tests;
