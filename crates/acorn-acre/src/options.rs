//! Portable application defaults and Power Automate intake settings.
use crate::{scripts::Hook, FolderOptions};
use acorn_core::{
    time::{Seconds, UnitOfTime},
    validation::ValidationError,
    Location, OneOrMany,
};
use acorn_schema::hardware::memory::Memory;
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{string::String, vec::Vec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Portable application command defaults.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationOptions {
    /// Defaults used when importing metadata through a crosswalk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crosswalk: Option<CrosswalkOptions>,
    /// Shared destination resolution for folder paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folders: Option<FolderOptions>,
    /// Standalone local logbook for report-wide intake.
    #[serde(default, rename = "generalLogbook", skip_serializing_if = "Option::is_none")]
    pub general_logbook: Option<GeneralLogbookConfig>,
    /// Deployment-owned Power Automate form intake and callback configuration.
    #[serde(default, rename = "powerAutomate", skip_serializing_if = "Option::is_none")]
    pub power_automate: Option<PowerAutomateConfig>,
    /// Options governing root scripts and script manifests.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scripts: Option<ScriptOptions>,
}
/// Local identity defaults required by metadata imports.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct CrosswalkOptions {
    /// JSON or YAML contact file, resolved relative to the configuration file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<String>,
    /// Local RAD identifier assigned to imported metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_identifier: Option<String>,
}
/// Local storage and explicit contributor access for report-wide submissions.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GeneralLogbookConfig {
    /// Local JSON path, relative to the ACRE configuration file.
    pub path: String,
    /// Email addresses allowed to submit report-wide updates.
    pub members: Vec<String>,
}
/// Deployment-owned Power Automate configuration.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PowerAutomateConfig {
    /// Named callback destination.
    pub callback_destination: String,
    /// GitLab generic-package name.
    pub package: String,
    /// GitLab project identifier.
    pub gitlab_project: String,
    /// Optional reporting timezone.
    #[serde(default)]
    pub timezone: Option<String>,
    /// Optional GitLab JSONL inbox source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intake: Option<PowerAutomateIntake>,
}
/// GitLab JSONL inbox source.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PowerAutomateIntake {
    /// Intake branch.
    #[serde(default = "default_intake_branch")]
    pub branch: String,
    /// Repository-relative inbox path.
    #[serde(default = "default_intake_path")]
    pub path: String,
    /// Seconds between inbox polls.
    #[serde(default = "default_intake_poll_interval")]
    pub poll_interval: Seconds,
    /// Maximum inbox file size.
    #[serde(default = "default_intake_max_file")]
    pub max_file: Memory,
    /// Maximum single-record size.
    #[serde(default = "default_intake_max_record")]
    pub max_record: Memory,
}
impl Validate for PowerAutomateConfig {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        [
            ("callback_destination", self.callback_destination.as_str()),
            ("gitlab_project", self.gitlab_project.as_str()),
            ("package", self.package.as_str()),
        ]
        .into_iter()
        .filter(|(_, value)| value.trim().is_empty())
        .for_each(|(field, _)| report.add(field, ValidationError::new("required")));
        if let Some(intake) = &self.intake {
            if let Err(errors) = intake.validate() {
                report.append_prefixed("intake", errors);
            }
        }
        report.finish()
    }
}
impl Validate for PowerAutomateIntake {
    fn validate(&self) -> Result<(), ValidationReport> {
        let path = Location::from(self.path.as_str());
        let valid_path = path.is_canonical_repository_path() && self.path.ends_with(".jsonl");
        let seconds = self.poll_interval.get();
        let valid_limits = (1..=86_400).contains(&seconds)
            && self.max_file.checked_bytes().is_some_and(|bytes| bytes > 0)
            && self.max_record.checked_bytes().is_some_and(|bytes| bytes > 0)
            && self
                .max_record
                .checked_bytes()
                .is_some_and(|record| self.max_file.checked_bytes().is_some_and(|file| record <= file));
        let mut report = ValidationReport::new();
        if self.branch.trim().is_empty() {
            report.add("branch", ValidationError::new("required"));
        }
        if !valid_path {
            report.add("path", ValidationError::new("path"));
        }
        if !valid_limits {
            report.add("limits", ValidationError::new("range"));
        }
        report.finish()
    }
}
/// Options governing executable hook use.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptOptions {
    /// Whether script hooks may run.
    #[serde(default = "scripts_enabled_by_default")]
    pub enabled: bool,
}
/// One configured executable script entry.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Entry {
    /// Stable script identifier.
    pub id: Option<String>,
    /// Script path.
    pub path: String,
    /// Hooks handled by the script.
    pub hooks: OneOrMany<Hook>,
    /// Whether the path is platform-native absolute.
    #[serde(default)]
    pub absolute: bool,
}
/// Alias retained for callers that describe the top-level entry as a script entry.
pub type ScriptEntry = Entry;
fn scripts_enabled_by_default() -> bool {
    true
}
fn default_intake_branch() -> String {
    "main".into()
}
fn default_intake_path() -> String {
    ".acorn/intake/logbook.jsonl".into()
}
fn default_intake_poll_interval() -> Seconds {
    Seconds::new(30)
}
fn default_intake_max_file() -> Memory {
    Memory::mb(10)
}
fn default_intake_max_record() -> Memory {
    Memory::kb(64)
}
