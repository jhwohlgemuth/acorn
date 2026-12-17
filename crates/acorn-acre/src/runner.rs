//! Portable CI/CD runner configuration.
use acorn_core::{OneOrMany, Repository};
use alloc::string::String;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Runner status reported by a CI/CD provider.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunnerStatus {
    /// Online and available to run jobs.
    #[default]
    Online,
    /// Offline or unavailable to run jobs.
    Offline,
    /// Runner has not contacted the server for a while.
    Stale,
    /// Runner has never contacted the server.
    NeverContacted,
    /// Deprecated active state.
    Active,
    /// Deprecated paused state.
    Paused,
}
/// Runner scope for CI/CD pipelines.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, Serialize)]
pub enum RunnerType {
    /// Group runner.
    #[default]
    #[serde(rename = "group_type", alias = "group")]
    Group,
    /// Instance runner.
    #[serde(rename = "instance_type", alias = "instance")]
    Instance,
    /// Project runner.
    #[serde(rename = "project_type", alias = "project")]
    Project,
}
/// Portable CI/CD runner configuration.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunnerDetails {
    /// Repository project or group where the runner is used.
    #[serde(alias = "repository")]
    pub code_repository: Repository,
    /// Runner name.
    pub name: Option<String>,
    /// Runner scope.
    #[serde(rename = "type")]
    pub runner_type: RunnerType,
    /// Runner description.
    pub description: Option<String>,
    /// Executor type. Omitted entries use Docker.
    #[serde(default = "default_executor")]
    pub executor: String,
    /// Whether the runner needs GPU capabilities.
    #[serde(default, alias = "gpu")]
    pub gpu_enabled: bool,
    /// Runner tags.
    #[serde(default, alias = "tag_list")]
    pub tags: Option<OneOrMany<String>>,
    /// Whether the runner runs untagged jobs.
    #[serde(default, alias = "run_untagged")]
    pub run_untagged: bool,
    /// Optional GitLab host/domain override.
    pub host: Option<String>,
    /// Optional container host target.
    pub target: Option<RunnerTarget>,
    /// Default Docker image. Omitted entries use the GitLab runner image.
    #[serde(default = "default_docker_image")]
    pub docker_image: String,
    /// Runner identifier assigned by the provider.
    #[serde(default)]
    pub identifier: Option<u64>,
}
/// Portable container execution target.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum RunnerTarget {
    /// SSH URI or alias.
    Host(String),
    /// Explicit host object.
    Details {
        /// SSH URI or alias.
        host: String,
    },
}
fn default_docker_image() -> String {
    String::from("gitlab/gitlab-runner:latest")
}
fn default_executor() -> String {
    String::from("docker")
}
