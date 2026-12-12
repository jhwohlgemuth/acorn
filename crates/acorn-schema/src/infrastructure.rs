//! Portable descriptions of compute platforms, facilities, and environments.
//!
//! These values describe an observed configuration. They are distinct from
//! [`ResearchActivityMetadata::resources`](crate::standard::rads::ResearchActivityMetadata::resources),
//! which records minimum compute requirements. This module composes hardware
//! resources with standards and OCP authority records without exposing
//! management endpoints, credentials, hostnames, serial numbers, or control
//! operations.
use crate::hardware::Resource;
use crate::standard::ocp::{ManagementProfileClaim, Recognition, RecognitionProgram};
use crate::standard::StandardsClaim;
use crate::types::{deserialize_optional_one_or_many, deserialize_optional_one_or_many_strings};
use crate::validation::{Validate, ValidationReport};
use crate::OneOrMany;
use acorn_core::prelude::alloc::{format, String};
use acorn_core::validation::ValidationError;
use alloc::collections::BTreeSet;
use bon::Builder;
use derive_more::Display;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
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
