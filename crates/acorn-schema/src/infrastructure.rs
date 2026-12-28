//! Portable descriptions of compute platforms, facilities, and environments.
//!
//! These values describe an observed configuration. They are distinct from
//! [`Infrastructure::requires`], which records what an activity needs. This module composes hardware
//! resources with standards and OCP authority records without exposing
//! management endpoints, credentials, hostnames, serial numbers, or control
//! operations.
use crate::hardware::{Resource, UnknownHardware};
use crate::standard::ocp::{ManagementProfileClaim, Recognition, RecognitionProgram};
use crate::standard::rads::entry::{deserialize_entries, read_object};
use crate::standard::StandardsClaim;
use crate::types::{deserialize_optional_one_or_many, deserialize_optional_one_or_many_strings};
use crate::validation::{Validate, ValidationReport};
use crate::OneOrMany;
use acorn_core::prelude::alloc::{format, Box, String, Vec};
use acorn_core::validation::ValidationError;
use alloc::collections::BTreeSet;
use bon::Builder;
use derive_more::Display;
use schemars::JsonSchema;
use serde::de::Error;
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};
use serde_trim::{option_string_trim, string_trim};
use serde_with::skip_serializing_none;
use strum::EnumIter;

/// Operating-system platform shared by portable artifacts (MCP Bundle manifests) and plan `os:` tags.
///
/// Serialized names follow Node.js `process.platform` (`darwin`, `win32`) so MCP Bundle manifests stay unchanged;
/// distribution and tablet variants extend the set for plan labels. [`Display`](core::fmt::Display) renders the human name.
/// ### Example
/// ```rust
/// use acorn_schema::infrastructure::Platform;
///
/// assert_eq!(Platform::try_from("os:macos"), Ok(Platform::Darwin));
/// assert_eq!(Platform::try_from("RHEL"), Ok(Platform::RedHat));
/// assert_eq!(Platform::Darwin.tag(), "os:darwin");
/// assert_eq!(Platform::Darwin.to_string(), "macOS");
/// assert!(Platform::try_from("priority:high").is_err());
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    /// IBM AIX.
    #[display("AIX")]
    Aix,
    /// Android.
    #[display("Android")]
    Android,
    /// Apple macOS.
    #[display("macOS")]
    Darwin,
    /// Debian.
    #[display("Debian")]
    Debian,
    /// DragonFly BSD.
    #[display("DragonFly BSD")]
    DragonFly,
    /// Fedora.
    #[display("Fedora")]
    Fedora,
    /// FreeBSD.
    #[display("FreeBSD")]
    FreeBsd,
    /// Haiku.
    #[display("Haiku")]
    Haiku,
    /// illumos.
    #[display("illumos")]
    Illumos,
    /// Apple iOS.
    #[display("iOS")]
    Ios,
    /// Apple iPadOS.
    #[display("iPadOS")]
    Ipados,
    /// Linux.
    #[display("Linux")]
    Linux,
    /// NetBSD.
    #[display("NetBSD")]
    NetBsd,
    /// OpenBSD.
    #[display("OpenBSD")]
    OpenBsd,
    /// Red Hat Enterprise Linux.
    #[display("Red Hat")]
    RedHat,
    /// Redox.
    #[display("Redox")]
    Redox,
    /// Oracle Solaris.
    #[display("Solaris")]
    Solaris,
    /// Ubuntu.
    #[display("Ubuntu")]
    Ubuntu,
    /// Windows; also the generic Windows target in MCP Bundle manifests.
    #[display("Windows")]
    Win32,
    /// 64-bit Windows.
    #[display("Windows (64-bit)")]
    Win64,
}
/// Platforms and optional facility observed as one compute environment.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "ComputeEnvironment::is_valid", skip_on_field_errors = false))]
pub struct ComputeEnvironment {
    /// Stable ACORN-local environment identifier.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub identifier: String,
    /// Human-readable environment name.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub name: String,
    /// Installed compute platforms.
    #[builder(into)]
    #[validate(nested)]
    pub platforms: OneOrMany<ComputePlatform>,
    /// Facility containing the platforms, when relevant.
    #[validate(nested)]
    pub facility: Option<ComputeFacility>,
    /// OCP Integrated Solution or future environment-scoped recognition.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub recognitions: Option<OneOrMany<Recognition>>,
    /// RFC 3339 instant at which this configuration was observed.
    #[validate(timestamp)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub observed_at: Option<String>,
}
/// Facility associated with a compute environment.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "ComputeFacility::is_valid", skip_on_field_errors = false))]
pub struct ComputeFacility {
    /// Stable ACORN-local facility identifier.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub identifier: String,
    /// Human-readable facility name.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub name: String,
    /// Facility operator.
    #[validate(nonempty)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub operator: Option<String>,
    /// Appropriately coarse facility location.
    #[validate(nonempty)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub location: Option<String>,
    /// Research Organization Registry identifier(s) for the facility operator.
    #[builder(into)]
    #[validate(each(ror))]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many_strings")]
    pub ror: Option<OneOrMany<String>>,
    /// Standards claims authored for the facility.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub standards_claims: Option<OneOrMany<StandardsClaim>>,
    /// OCP Ready or future facility-scoped recognition.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub recognitions: Option<OneOrMany<Recognition>>,
}
/// Configured compute platform and its installed hardware resources.
#[skip_serializing_none]
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[builder(start_fn = init, on(String, into))]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[validate(schema(function = "ComputePlatform::is_valid", skip_on_field_errors = false))]
pub struct ComputePlatform {
    /// Stable ACORN-local platform identifier.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub identifier: String,
    /// Human-readable platform name.
    #[validate(nonempty)]
    #[serde(deserialize_with = "string_trim")]
    pub name: String,
    /// Platform manufacturer.
    #[validate(nonempty)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub manufacturer: Option<String>,
    /// Manufacturer model name.
    #[validate(nonempty)]
    #[serde(default, deserialize_with = "option_string_trim")]
    pub model: Option<String>,
    /// Installed hardware resources.
    #[builder(into)]
    #[validate(nested)]
    pub resources: OneOrMany<Resource>,
    /// Standards claims authored for the platform.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub standards_claims: Option<OneOrMany<StandardsClaim>>,
    /// OCP product or device recognitions.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub recognitions: Option<OneOrMany<Recognition>>,
    /// Evidence-backed hardware-management profile results.
    #[builder(into)]
    #[validate(nested)]
    #[serde(default, deserialize_with = "deserialize_optional_one_or_many")]
    pub management_profile_claims: Option<OneOrMany<ManagementProfileClaim>>,
}
/// What a research activity needs to run and where it ran.
///
/// A plain list holds one of the two. Text and objects keyed by a hardware name are requirements, and objects with an
/// `identifier` are environments. An object with `requires` and `environments` holds both.
#[derive(Builder, Clone, Debug, Default, JsonSchema, Validate)]
#[builder(start_fn = init)]
#[schemars(with = "InfrastructureSchema")]
pub struct Infrastructure {
    /// Minimum hardware required to perform the research activity.
    #[builder(default, into)]
    #[validate(nested)]
    pub requires: Vec<Resource>,
    /// Configured compute environments used by the research activity.
    #[builder(default, into)]
    #[validate(nested)]
    pub environments: Vec<ComputeEnvironment>,
}
#[derive(JsonSchema)]
#[schemars(untagged)]
#[allow(dead_code)]
enum InfrastructureSchema {
    Environments(OneOrMany<ComputeEnvironment>),
    Parts {
        requires: Option<OneOrMany<HardwareSchema>>,
        environments: Option<OneOrMany<ComputeEnvironment>>,
    },
    Requires(OneOrMany<HardwareSchema>),
}
#[derive(JsonSchema)]
#[schemars(untagged)]
#[allow(dead_code)]
enum HardwareSchema {
    Name(String),
    Resource(Resource),
}
enum Entry {
    Environment(Box<ComputeEnvironment>),
    Hardware(Resource),
    Parts(Infrastructure),
}
impl ComputeEnvironment {
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        ValidationReport::empty("platforms", self.platforms.is_empty())
            .unique_identifiers("platforms", self.platforms.iter().map(|platform| platform.identifier.as_str()))
            .invalid_recognition_scopes(&self.recognitions, RecognitionProgram::is_environment_recognition)
            .finish()
    }
}
impl ComputeFacility {
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        ValidationReport::new()
            .duplicate_claims(&self.standards_claims)
            .invalid_recognition_scopes(&self.recognitions, RecognitionProgram::is_facility_recognition)
            .finish()
    }
}
impl ComputePlatform {
    fn is_valid(&self, _context: &()) -> Result<(), ValidationReport> {
        ValidationReport::empty("resources", self.resources.is_empty())
            .duplicate_claims(&self.standards_claims)
            .invalid_recognition_scopes(&self.recognitions, RecognitionProgram::is_platform_recognition)
            .finish()
    }
}
impl<'de> Deserialize<'de> for Entry {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Value::deserialize(deserializer).and_then(|value| match value {
            | Value::Object(fields) => {
                let is_parts = ["requires", "environments"].iter().any(|key| fields.contains_key(*key));
                let is_hardware = Infrastructure::is_hardware(&fields);
                let entry = match (is_parts, is_hardware) {
                    | (true, _) => Infrastructure::from_parts(fields).map(Self::Parts),
                    | (false, true) => read_object(fields).map(Self::Hardware),
                    | (false, false) => read_object(fields).map(Box::new).map(Self::Environment),
                };
                entry.map_err(D::Error::custom)
            }
            | value => Resource::deserialize(value).map(Self::Hardware).map_err(D::Error::custom),
        })
    }
}
impl From<String> for Entry {
    fn from(value: String) -> Self {
        Self::Hardware(Resource::from(value))
    }
}
impl Infrastructure {
    fn from_parts(mut fields: Map<String, Value>) -> Result<Self, serde_json::Error> {
        const ENVIRONMENTS: &str = "environments: list environments here and put hardware in `requires`";
        const REQUIRES: &str = "requires: list hardware here and put environments in `environments`";
        let requires = Self::part("requires", fields.remove("requires").unwrap_or_default());
        let environments = Self::part("environments", fields.remove("environments").unwrap_or_default());
        let unknown = fields
            .keys()
            .next()
            .map(|field| format!("unknown field `{field}`, expected `requires` or `environments`"));
        match (unknown, requires, environments) {
            | (None, Ok(requires), Ok(_)) if !requires.environments.is_empty() => Err(serde_json::Error::custom(REQUIRES)),
            | (None, Ok(_), Ok(environments)) if !environments.requires.is_empty() => Err(serde_json::Error::custom(ENVIRONMENTS)),
            | (None, Ok(Self { requires, .. }), Ok(Self { environments, .. })) => Ok(Self { environments, requires }),
            | (Some(message), _, _) => Err(serde_json::Error::custom(message)),
            | (None, Err(why), _) | (None, _, Err(why)) => Err(why),
        }
    }
    fn is_hardware(fields: &Map<String, Value>) -> bool {
        fields.len() == 1 && ["identifier", "name", "platforms"].iter().all(|key| !fields.contains_key(*key))
    }
    fn part(name: &str, value: Value) -> Result<Self, serde_json::Error> {
        let values = match value {
            | Value::Array(values) => values,
            | Value::Null => Vec::new(),
            | value => Vec::from([value]),
        };
        let entries = values.into_iter().enumerate().map(|(index, value)| {
            let entry = Entry::deserialize(value);
            entry.map_err(|why| serde_json::Error::custom(format!("{name}[{index}]: {why}")))
        });
        entries.collect::<Result<Vec<_>, _>>().and_then(Self::try_from)
    }
    /// Unknown hardware names and properties in the `infrastructure` of a source record.
    ///
    /// This reads the source because an unknown property no longer exists in the value read from it.
    pub fn unknown_hardware(source: &Value) -> Vec<UnknownHardware> {
        let is_requirement = |entry: &&Value| entry.as_object().is_none_or(Self::is_hardware);
        let has_parts = ["requires", "environments"].iter().any(|part| source.get(part).is_some());
        let (requires, environments) = match has_parts {
            | true => (listed(source.get("requires")), listed(source.get("environments"))),
            | false => listed(Some(source)).into_iter().partition(is_requirement),
        };
        let requires = requires.into_iter().enumerate();
        let requires = requires.flat_map(|(index, entry)| Resource::unknown_parts(entry, &format!("meta.infrastructure.requires[{index}]")));
        let platforms = environments.into_iter().enumerate().flat_map(|(index, environment)| {
            let platforms = listed(environment.get("platforms")).into_iter().enumerate();
            platforms.map(move |(platform, value)| (format!("meta.infrastructure.environments[{index}].platforms[{platform}]"), value))
        });
        let installed = platforms.flat_map(|(path, platform)| {
            let resources = listed(platform.get("resources")).into_iter().enumerate();
            resources.flat_map(move |(index, entry)| Resource::unknown_parts(entry, &format!("{path}.resources[{index}]")))
        });
        requires.chain(installed).collect()
    }
}
impl<'de> Deserialize<'de> for Infrastructure {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_entries::<D, Entry>(deserializer).and_then(|entries| Self::try_from(entries).map_err(D::Error::custom))
    }
}
impl From<Vec<ComputeEnvironment>> for Infrastructure {
    fn from(environments: Vec<ComputeEnvironment>) -> Self {
        Self {
            environments,
            requires: Vec::new(),
        }
    }
}
impl From<Vec<Resource>> for Infrastructure {
    fn from(requires: Vec<Resource>) -> Self {
        Self {
            environments: Vec::new(),
            requires,
        }
    }
}
impl Serialize for Infrastructure {
    /// Write a plain list when only one part has entries, and hardware as text when its name says everything.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let requires = self.requires.iter().map(Resource::to_entry).collect::<Result<Vec<_>, _>>();
        match (requires, self.environments.is_empty()) {
            | (Ok(requires), true) => serializer.collect_seq(requires),
            | (Ok(requires), false) if requires.is_empty() => serializer.collect_seq(&self.environments),
            | (Ok(requires), false) => {
                let map = serializer.serialize_map(Some(2));
                let map = map.and_then(|mut map| map.serialize_entry("requires", &requires).map(|()| map));
                let map = map.and_then(|mut map| map.serialize_entry("environments", &self.environments).map(|()| map));
                map.and_then(SerializeMap::end)
            }
            | (Err(why), _) => Err(serde::ser::Error::custom(why)),
        }
    }
}
impl TryFrom<Vec<Entry>> for Infrastructure {
    type Error = serde_json::Error;
    fn try_from(entries: Vec<Entry>) -> Result<Self, Self::Error> {
        const MIXED: &str = "a list holds hardware or environments; use `requires` and `environments` for both";
        let is_single = entries.len() == 1;
        let parts = entries.into_iter().try_fold(Self::default(), |mut parts, entry| match entry {
            | Entry::Environment(environment) => {
                parts.environments.push(*environment);
                Ok(parts)
            }
            | Entry::Hardware(resource) => {
                parts.requires.push(resource);
                Ok(parts)
            }
            | Entry::Parts(whole) if is_single => Ok(whole),
            | Entry::Parts(_) => Err(MIXED),
        });
        match parts {
            | Ok(parts) if is_single || parts.requires.is_empty() || parts.environments.is_empty() => Ok(parts),
            | Ok(_) => Err(serde_json::Error::custom(MIXED)),
            | Err(why) => Err(serde_json::Error::custom(why)),
        }
    }
}
impl Platform {
    /// Canonical `os:<name>` tag using the serialized name.
    pub fn tag(self) -> String {
        let name = serde_json::to_value(self)
            .ok()
            .and_then(|value| value.as_str().map(String::from))
            .unwrap_or_default();
        format!("os:{name}")
    }
}
impl TryFrom<&str> for Platform {
    type Error = String;
    /// Resolve a serialized name, an `os:` or `platform:` tag, or a common alias such as `macos`, `windows`, or `rhel`.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let lowered = value.trim().to_ascii_lowercase().replace([' ', '_'], "-");
        let key = lowered
            .strip_prefix("os:")
            .or_else(|| lowered.strip_prefix("platform:"))
            .unwrap_or(&lowered);
        match key {
            | "aix" => Ok(Self::Aix),
            | "android" => Ok(Self::Android),
            | "darwin" | "mac-os" | "macos" | "osx" => Ok(Self::Darwin),
            | "debian" => Ok(Self::Debian),
            | "dragonfly" | "dragonfly-bsd" => Ok(Self::DragonFly),
            | "fedora" => Ok(Self::Fedora),
            | "free-bsd" | "freebsd" => Ok(Self::FreeBsd),
            | "haiku" => Ok(Self::Haiku),
            | "illumos" => Ok(Self::Illumos),
            | "ios" => Ok(Self::Ios),
            | "ipados" => Ok(Self::Ipados),
            | "linux" => Ok(Self::Linux),
            | "netbsd" => Ok(Self::NetBsd),
            | "openbsd" => Ok(Self::OpenBsd),
            | "red-hat" | "redhat" | "rhel" => Ok(Self::RedHat),
            | "redox" => Ok(Self::Redox),
            | "solaris" => Ok(Self::Solaris),
            | "ubuntu" => Ok(Self::Ubuntu),
            | "win32" | "windows" => Ok(Self::Win32),
            | "win64" => Ok(Self::Win64),
            | _ => Err(format!("Unknown platform '{value}'")),
        }
    }
}
impl ValidationReport {
    fn duplicate_claims(self, claims: &Option<OneOrMany<StandardsClaim>>) -> Self {
        self.merge(
            "",
            claims.as_ref().map_or_else(ValidationReport::new, |claims| {
                claims
                    .iter()
                    .enumerate()
                    .fold(
                        (BTreeSet::new(), ValidationReport::new()),
                        |(mut identities, mut report), (index, claim)| {
                            let identity = (
                                claim.standard.authority.clone(),
                                claim.standard.identifier.clone(),
                                claim.standard.version.clone(),
                                claim.relationship.clone(),
                            );
                            if !identities.insert(identity) {
                                report.add(
                                    format!("standardsClaims[{index}]"),
                                    ValidationError::new("duplicate_standard_claim").with_message("Duplicate standards claim"),
                                );
                            }
                            (identities, report)
                        },
                    )
                    .1
            }),
        )
    }
    fn invalid_recognition_scopes(self, recognitions: &Option<OneOrMany<Recognition>>, accepts: fn(&RecognitionProgram) -> bool) -> Self {
        self.merge(
            "",
            recognitions.as_ref().map_or_else(ValidationReport::new, |recognitions| {
                recognitions
                    .iter()
                    .enumerate()
                    .filter(|(_, recognition)| !accepts(&recognition.program))
                    .fold(ValidationReport::new(), |mut report, (index, _)| {
                        report.add(
                            format!("recognitions[{index}].program"),
                            ValidationError::new("recognition_scope").with_message("Recognition program is not valid for this infrastructure type"),
                        );
                        report
                    })
            }),
        )
    }
}
/// Entries of a source value that holds one entry or a list of them.
fn listed(value: Option<&Value>) -> Vec<&Value> {
    match value {
        | Some(Value::Array(values)) => values.iter().collect(),
        | Some(Value::Null) | None => Vec::new(),
        | Some(value) => Vec::from([value]),
    }
}
