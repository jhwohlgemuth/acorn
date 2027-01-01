//! Non-secret authorization profiles and SharePoint source policy.
//!
//! These are the portable `Cloud`, `GrantFlow` and `Persistence` values an ACRE document declares.
//! The host translates them into its own auth requests; this module never depends on that host.
use acorn_core::validation::ValidationError;
use acorn_schema::validation::{is_identifier, report_of, rules, Validate, ValidationReport};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;
use fluent_uri::Uri;
use indexmap::IndexMap;
use schemars::JsonSchema;
use serde::{
    de::{MapAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use urlencoding::decode;

/// Credential persistence preference.
///
/// This is the portable counterpart of the host persistence policy. ACRE records the preference only.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthCache {
    /// Use protected persistence when available.
    #[default]
    Preferred,
    /// Require protected persistence.
    Required,
    /// Remain memory-only.
    Disabled,
}
/// Supported Entra cloud.
///
/// This is the portable counterpart of the host cloud selector. It fixes Graph audience checks and nothing else.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthCloud {
    /// Worldwide Entra endpoints.
    Public,
    /// US Government Community Cloud High endpoints.
    GccHigh,
    /// US Department of Defense endpoints.
    Dod,
}
/// Interactive grant preference.
///
/// This is the portable counterpart of the host grant flow. ACRE does not start a grant.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthFlow {
    /// System-browser authorization code flow.
    #[default]
    Browser,
    /// Explicit device authorization.
    Device,
}
/// Supported identity provider.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AuthProvider {
    /// Microsoft Entra identity.
    Entra,
}
/// Supported source provider.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceProvider {
    /// SharePoint document source.
    Sharepoint,
}
/// Named authorization policy and SharePoint source mappings.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthConfiguration {
    /// Profiles retain declaration order so the first entry is the CLI default.
    #[schemars(with = "BTreeMap<String, AuthProfile>")]
    #[serde(deserialize_with = "deserialize_profiles")]
    pub profiles: IndexMap<String, AuthProfile>,
    /// Configured SharePoint document sources.
    #[serde(default)]
    pub sources: Vec<SharePointSource>,
}
/// An approved Entra public-client profile.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AuthProfile {
    /// Public application identifier.
    pub client_id: String,
    /// Identity cloud, which fixes the provider endpoints.
    pub cloud: AuthCloud,
    /// Credential persistence policy.
    #[serde(default)]
    pub cache: AuthCache,
    /// Resource selected by login when no source is present.
    pub default_resource: String,
    /// Preferred interactive grant.
    #[serde(default)]
    pub flow: AuthFlow,
    /// Provider discriminator.
    pub provider: AuthProvider,
    /// Named permitted API audiences and scopes.
    #[serde(deserialize_with = "deserialize_resources")]
    pub resources: BTreeMap<String, AuthResource>,
    /// Directory tenant identifier.
    pub tenant_id: String,
}
/// One permitted API audience and delegated scope set.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AuthResource {
    /// HTTPS origin to receive the access token.
    pub audience: String,
    /// Permitted delegated scopes.
    pub scopes: Vec<String>,
}
/// One explicitly authorized SharePoint document source.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SharePointSource {
    /// Optional pinned drive identifier.
    pub drive_id: Option<String>,
    /// Canonical HTTPS SharePoint host name.
    pub host: String,
    /// Stable source identifier.
    pub id: String,
    /// Optional pinned item identifier.
    pub item_id: Option<String>,
    /// Document path relative to the library.
    pub item_path: String,
    /// Library path within the site.
    pub library_path: String,
    /// Named profile.
    pub profile: String,
    /// Source provider discriminator.
    pub provider: SourceProvider,
    /// Named resource in the profile.
    pub resource: String,
    /// Optional narrower scope set.
    pub scopes: Option<Vec<String>>,
    /// Optional pinned site identifier.
    pub site_id: Option<String>,
    /// Site path beneath the host.
    pub site_path: String,
}
impl AuthCloud {
    fn graph_audience(self) -> &'static str {
        match self {
            | Self::Public => "https://graph.microsoft.com",
            | Self::GccHigh => "https://graph.microsoft.us",
            | Self::Dod => "https://dod-graph.microsoft.us",
        }
    }
}
impl AuthConfiguration {
    /// Select a named profile, or the first declared profile when omitted.
    pub fn profile(&self, name: Option<&str>) -> Option<(&str, &AuthProfile)> {
        match name {
            | Some(name) => self.profiles.get_key_value(name).map(|(key, value)| (key.as_str(), value)),
            | None => self.profiles.first().map(|(key, value)| (key.as_str(), value)),
        }
    }
    /// Match exactly one configured document URL before credential access.
    pub fn source(&self, document_url: &str) -> Result<&SharePointSource, String> {
        document_url
            .split_once("://")
            .and_then(|(_, authority_and_path)| authority_and_path.find('/').map(|index| &authority_and_path[index..]))
            .ok_or_else(|| "SharePoint URL must contain a document path".to_string())
            .and_then(|raw| canonical_segments(raw, true).ok_or_else(|| "SharePoint URL contains an unsafe path".to_string()))
            .and_then(|selected| {
                Uri::parse(document_url)
                    .map(|uri| (selected, uri))
                    .map_err(|_| "Invalid SharePoint URL".to_string())
            })
            .and_then(|(selected, uri)| {
                uri.authority()
                    .ok_or_else(|| "SharePoint URL has no host".to_string())
                    .and_then(|authority| {
                        let plain_authority = authority.userinfo().is_none() && authority.port().is_none();
                        let no_suffix = uri.query().is_none() && uri.fragment().is_none();
                        let plain_https = uri.scheme().as_str() == "https" && plain_authority && no_suffix;
                        plain_https
                            .then_some(())
                            .ok_or_else(|| "SharePoint URL must be a plain HTTPS document URL".to_string())
                            .and_then(|()| {
                                let matches = self
                                    .sources
                                    .iter()
                                    .filter(|source| source.matches_document(authority.host(), &selected))
                                    .collect::<Vec<_>>();
                                match matches.as_slice() {
                                    | [source] => Ok(*source),
                                    | [] => Err("No SharePoint source matches this document".to_string()),
                                    | _ => Err("More than one SharePoint source matches this document".to_string()),
                                }
                            })
                    })
            })
    }
    fn source_reference(&self, source: &SharePointSource, path: &str) -> ValidationReport {
        let selected = self.profiles.get(&source.profile);
        let resource = selected.and_then(|profile| profile.resources.get(&source.resource));
        let audience_mismatch = selected
            .zip(resource)
            .is_some_and(|(profile, resource)| resource.audience.trim_end_matches('/') != profile.cloud.graph_audience());
        let widened = resource.is_some_and(|resource| source.scopes_widen(resource));
        let profile_path = format!("{path}.profile");
        let resource_path = format!("{path}.resource");
        let scopes_path = format!("{path}.scopes");
        match (selected, resource, audience_mismatch) {
            | (None, _, _) => violation(profile_path, true, "reference", "Source profile does not exist"),
            | (_, None, _) => violation(resource_path, true, "reference", "Source resource does not exist in its profile"),
            | (_, Some(_), true) => graph_audience_mismatch(resource_path),
            | (_, Some(_), false) => violation(scopes_path, widened, "scope", "Source scopes must be a subset of the selected resource"),
        }
    }
}
impl Validate for AuthConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let required = violation("profiles", self.profiles.is_empty(), "required", "At least one auth profile is required");
        let with_profiles = self.profiles.iter().fold(required, |report, (name, profile)| {
            let path = format!("profiles.{name}");
            let identifier = violation(&path, !is_identifier(name), "identifier", "Profile name must be a safe identifier");
            report.merge("", identifier).merge(&path, report_of(profile.validate()))
        });
        let with_sources = self.sources.iter().enumerate().fold(with_profiles, |report, (index, source)| {
            let path = format!("sources[{index}]");
            report
                .merge(&path, report_of(source.validate()))
                .merge("", self.source_reference(source, &path))
        });
        let with_duplicates = self.sources.iter().enumerate().fold(with_sources, |report, (index, source)| {
            let duplicate = self.sources.iter().take(index).any(|earlier| earlier.id == source.id);
            report.merge("", violation("sources", duplicate, "duplicate", "Duplicate source identifier"))
        });
        let with_ambiguities = self.sources.iter().enumerate().fold(with_duplicates, |report, (index, source)| {
            let ambiguous = self.sources.iter().take(index).any(|earlier| earlier.same_document(source));
            report.merge("", violation("sources", ambiguous, "ambiguous", "Two sources select the same document"))
        });
        with_ambiguities.finish()
    }
}
impl AuthProfile {
    fn resource_report(&self, name: &str, resource: &AuthResource) -> ValidationReport {
        let path = format!("resources.{name}");
        let audience_path = format!("{path}.audience");
        let graph_mismatch = name == "graph" && resource.audience.trim_end_matches('/') != self.cloud.graph_audience();
        violation(&path, !is_identifier(name), "identifier", "Resource name must be a safe identifier")
            .merge(&path, report_of(resource.validate()))
            .merge(
                "",
                violation(audience_path, graph_mismatch, "audience", "Graph audience must match the selected cloud"),
            )
    }
}
impl Validate for AuthProfile {
    fn validate(&self) -> Result<(), ValidationReport> {
        let identifiers =
            [("tenantId", &self.tenant_id), ("clientId", &self.client_id)]
                .into_iter()
                .fold(ValidationReport::new(), |report, (field, value)| {
                    let parsed = rules::uuid(value).map_err(|error| ValidationReport::from_error(field, error));
                    report.merge("", report_of(parsed))
                });
        let missing_default = !self.resources.contains_key(&self.default_resource);
        let with_default = identifiers.merge(
            "",
            violation(
                "defaultResource",
                missing_default,
                "reference",
                "Default resource must name a configured resource",
            ),
        );
        let with_resources = self.resources.iter().fold(with_default, |report, (name, resource)| {
            report.merge("", self.resource_report(name, resource))
        });
        with_resources.finish()
    }
}
impl AuthResource {
    fn duplicate_scopes(&self) -> bool {
        self.scopes.iter().collect::<BTreeSet<_>>().len() != self.scopes.len()
    }
    fn invalid_scopes(&self) -> bool {
        self.scopes.is_empty() || self.scopes.iter().any(|scope| scope.is_empty() || scope.chars().any(char::is_whitespace))
    }
}
impl Validate for AuthResource {
    fn validate(&self) -> Result<(), ValidationReport> {
        let parsed = Uri::parse(self.audience.as_str());
        let valid_audience = parsed.as_ref().is_ok_and(|uri| {
            let https = uri.scheme().as_str() == "https";
            let origin = uri.authority().is_some_and(|authority| {
                let host = !authority.host().is_empty();
                host && authority.userinfo().is_none() && authority.port().is_none()
            });
            let bare = uri.query().is_none() && uri.fragment().is_none() && matches!(uri.path().as_str(), "" | "/");
            https && origin && bare
        });
        violation("audience", !valid_audience, "url", "Audience must be an HTTPS origin")
            .merge(
                "",
                violation(
                    "scopes",
                    self.invalid_scopes(),
                    "scope",
                    "Scopes must be nonempty and contain no whitespace",
                ),
            )
            .merge("", violation("scopes", self.duplicate_scopes(), "duplicate", "Duplicate scope"))
            .finish()
    }
}
impl SharePointSource {
    fn duplicate_scopes(&self) -> bool {
        self.scopes
            .as_deref()
            .is_some_and(|scopes| scopes.iter().collect::<BTreeSet<_>>().len() != scopes.len())
    }
    fn incomplete_pins(&self) -> bool {
        let pins = [&self.site_id, &self.drive_id, &self.item_id];
        pins.iter().any(|pin| pin.is_some()) && pins.iter().any(|pin| pin.as_deref().is_none_or(str::is_empty))
    }
    fn invalid_scopes(&self) -> bool {
        self.scopes
            .as_deref()
            .is_some_and(|scopes| scopes.is_empty() || scopes.iter().any(String::is_empty))
    }
    fn matches_document(&self, host: &str, selected: &[String]) -> bool {
        let configured = format!("{}{}/{}", self.site_path, self.library_path, self.item_path);
        host == self.host && canonical_segments(&configured, true).as_deref() == Some(selected)
    }
    fn same_document(&self, other: &Self) -> bool {
        self.host == other.host && self.site_path == other.site_path && self.library_path == other.library_path && self.item_path == other.item_path
    }
    fn scopes_widen(&self, resource: &AuthResource) -> bool {
        self.scopes
            .as_ref()
            .is_some_and(|scopes| scopes.iter().any(|scope| !resource.scopes.contains(scope)))
    }
    fn unsafe_path(&self, path: &str, absolute: bool) -> bool {
        canonical_segments(path, absolute).is_none()
    }
}
impl Validate for SharePointSource {
    fn validate(&self) -> Result<(), ValidationReport> {
        let identity = violation("id", !is_identifier(&self.id), "identifier", "Source id must be a safe identifier").merge(
            "",
            violation("host", !valid_host(&self.host), "host", "Source host must be a canonical HTTPS hostname"),
        );
        let with_paths = [
            ("sitePath", &self.site_path, true),
            ("libraryPath", &self.library_path, true),
            ("itemPath", &self.item_path, false),
        ]
        .into_iter()
        .fold(identity, |report, (field, path, absolute)| {
            report.merge(
                "",
                violation(
                    field,
                    self.unsafe_path(path, absolute),
                    "path",
                    "Source path contains an unsafe or noncanonical segment",
                ),
            )
        });
        let with_pins = with_paths.merge(
            "",
            violation(
                "siteId",
                self.incomplete_pins(),
                "identity",
                "Pinned site, drive and item IDs must be supplied together",
            ),
        );
        with_pins
            .merge("", violation("scopes", self.invalid_scopes(), "scope", "Source scopes must be nonempty"))
            .merge(
                "",
                violation(
                    "scopes",
                    self.duplicate_scopes(),
                    "duplicate",
                    "Source scopes must not contain duplicates",
                ),
            )
            .finish()
    }
}
fn canonical_segments(path: &str, absolute: bool) -> Option<Vec<String>> {
    let value = if absolute { path.strip_prefix('/') } else { Some(path) };
    value.filter(|value| !value.is_empty()).and_then(|value| {
        value
            .split('/')
            .map(|segment| {
                let percent_valid = segment
                    .split('%')
                    .skip(1)
                    .all(|suffix| suffix.as_bytes().get(..2).is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit)));
                let safe = !segment.is_empty() && percent_valid && !segment.contains(['?', '#', '\\']) && !segment.chars().any(char::is_control);
                safe.then(|| decode(segment).ok())
                    .flatten()
                    .filter(|decoded| {
                        decoded != "." && decoded != ".." && !decoded.contains(['/', '\\', '%']) && !decoded.chars().any(char::is_control)
                    })
                    .map(|decoded| decoded.into_owned())
            })
            .collect::<Option<Vec<_>>>()
    })
}
fn deserialize_profiles<'de, D>(deserializer: D) -> Result<IndexMap<String, AuthProfile>, D::Error>
where
    D: Deserializer<'de>,
{
    struct ProfilesVisitor;
    impl<'de> Visitor<'de> for ProfilesVisitor {
        type Value = IndexMap<String, AuthProfile>;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("an ordered map of unique auth profiles")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut profiles = IndexMap::new();
            loop {
                match map.next_entry() {
                    | Ok(Some((name, profile))) => match profiles.insert(name, profile) {
                        | Some(_) => break Err(serde::de::Error::custom("duplicate auth profile name")),
                        | None => {}
                    },
                    | Ok(None) => break Ok(profiles),
                    | Err(error) => break Err(error),
                }
            }
        }
    }
    deserializer.deserialize_map(ProfilesVisitor)
}
fn deserialize_resources<'de, D>(deserializer: D) -> Result<BTreeMap<String, AuthResource>, D::Error>
where
    D: Deserializer<'de>,
{
    struct ResourcesVisitor;
    impl<'de> Visitor<'de> for ResourcesVisitor {
        type Value = BTreeMap<String, AuthResource>;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a map of unique auth resources")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut resources = BTreeMap::new();
            loop {
                match map.next_entry() {
                    | Ok(Some((name, resource))) => match resources.insert(name, resource) {
                        | Some(_) => break Err(serde::de::Error::custom("duplicate auth resource name")),
                        | None => {}
                    },
                    | Ok(None) => break Ok(resources),
                    | Err(error) => break Err(error),
                }
            }
        }
    }
    deserializer.deserialize_map(ResourcesVisitor)
}
fn graph_audience_mismatch(path: String) -> ValidationReport {
    violation(path, true, "audience", "SharePoint source must select the Graph audience for its cloud")
}
fn valid_host(host: &str) -> bool {
    let candidate = format!("https://{host}/");
    Uri::parse(candidate.as_str()).is_ok_and(|uri| {
        let letters = host
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'-'));
        let plain_authority = uri
            .authority()
            .is_some_and(|authority| authority.host() == host && authority.port().is_none() && authority.userinfo().is_none());
        !host.is_empty() && letters && plain_authority && uri.path().as_str() == "/" && uri.query().is_none() && uri.fragment().is_none()
    })
}
fn violation(path: impl Into<String>, invalid: bool, code: &'static str, message: &'static str) -> ValidationReport {
    match invalid {
        | true => ValidationReport::from_error(path, ValidationError::new(code).with_message(message)),
        | false => ValidationReport::new(),
    }
}
