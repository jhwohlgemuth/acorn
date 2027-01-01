//! Daemon job identifiers and trigger schedules declared in ACRE.
use crate::{util::constants::MAX_JOB_ID_BYTES, AcreError};
use acorn_core::time::{Seconds, UnitOfTime};
use alloc::{format, string::String};
use core::fmt;
use core::str::FromStr;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

/// Validated stable identifier for one configured daemon job.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[must_use]
#[repr(transparent)]
#[serde(try_from = "String", into = "String")]
pub struct JobId(String);
/// Validated portable trigger schedule for one daemon job.
#[derive(Clone, Copy, Debug, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct JobSchedule {
    #[serde(default)]
    on_change: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    every_seconds: Option<Seconds>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct JobScheduleWire {
    #[serde(default)]
    on_change: bool,
    #[serde(default)]
    every_seconds: Option<Seconds>,
}
impl AsRef<str> for JobId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
impl fmt::Display for JobId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_ref())
    }
}
impl FromStr for JobId {
    type Err = AcreError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}
impl JobId {
    /// Construct a stable lowercase identifier suitable for configuration and APIs.
    /// ### Note
    /// Value must
    /// - contain 1_64 ASCII bytes
    /// - use only lowercase letters, digits, or interior hyphens
    /// - start and end with an ASCII lowercase letter or digit
    pub fn new(value: impl Into<String>) -> Result<Self, AcreError> {
        let identifier = value.into();
        let bytes = identifier.as_bytes();
        let valid_edge = |byte: &u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        let valid = (1..=MAX_JOB_ID_BYTES).contains(&bytes.len())
            && bytes.first().is_some_and(valid_edge)
            && bytes.last().is_some_and(valid_edge)
            && bytes
                .iter()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-');
        match valid {
            | true => Ok(Self(identifier)),
            | false => Err(AcreError::new(format!("Invalid daemon job identifier '{identifier}'"))),
        }
    }
}
impl TryFrom<&str> for JobId {
    type Error = AcreError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl TryFrom<String> for JobId {
    type Error = AcreError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}
impl JobSchedule {
    /// Construct a schedule triggered by file changes and a fixed interval.
    /// ### Note
    /// Returns an error when `every_seconds` is zero.
    pub fn for_change_and_interval(every_seconds: Seconds) -> Result<Self, AcreError> {
        Self::try_from_parts(true, Some(every_seconds))
    }
    /// Construct a schedule triggered only by file changes.
    #[must_use]
    pub const fn for_changes() -> Self {
        Self {
            every_seconds: None,
            on_change: true,
        }
    }
    /// Construct a schedule triggered only by a fixed interval.
    /// ### Note
    /// Returns an error when `every_seconds` is zero.
    pub fn for_interval(every_seconds: Seconds) -> Result<Self, AcreError> {
        Self::try_from_parts(false, Some(every_seconds))
    }
    /// Return the configured fixed interval in whole seconds.
    #[must_use]
    pub const fn every_seconds(self) -> Option<Seconds> {
        self.every_seconds
    }
    /// Return whether file changes trigger runs.
    #[must_use]
    pub const fn on_change(self) -> bool {
        self.on_change
    }
    fn try_from_parts(on_change: bool, every_seconds: Option<Seconds>) -> Result<Self, AcreError> {
        match on_change || every_seconds.is_some_and(|seconds| seconds.get() > 0) {
            | true => Ok(Self { every_seconds, on_change }),
            | false => Err(AcreError::new("Daemon job schedule requires at least one trigger")),
        }
    }
}
impl TryFrom<JobScheduleWire> for JobSchedule {
    type Error = AcreError;

    fn try_from(value: JobScheduleWire) -> Result<Self, Self::Error> {
        Self::try_from_parts(value.on_change, value.every_seconds)
    }
}
impl<'de> Deserialize<'de> for JobSchedule {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        JobScheduleWire::deserialize(deserializer).and_then(|wire| Self::try_from(wire).map_err(serde::de::Error::custom))
    }
}
impl From<JobId> for String {
    fn from(value: JobId) -> Self {
        value.0
    }
}

#[cfg(test)]
mod tests;
