//! Portable deployment workflow policy.
use acorn_core::{util::MimeType, OneOrMany};
use alloc::{collections::BTreeMap, string::String};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Registered repository processing action.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, strum::Display, strum::EnumIs)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum WorkflowAction {
    /// Check quality without changing content.
    Check,
    /// Invoke configured enrichment capabilities.
    Enrich,
    /// Normalize and deterministically serialize content.
    Format,
    /// Gather research activity into a report from a configured source.
    Gather,
    /// Create a linked-data companion artifact.
    Link,
    /// Parse and validate content.
    Validate,
}
/// Allowed external effect produced by a repository workflow.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkflowEffect {
    /// Create or reuse a bot branch.
    Branch,
    /// Create a commit on a bot branch.
    Commit,
    /// Publish or reconcile an external commit status.
    CommitStatus,
    /// Post a completion comment.
    CompletionComment,
    /// Create or reuse a draft merge request.
    DraftMergeRequest,
    /// Apply a work-item label.
    Label,
    /// Create or update a bot-authored note.
    Note,
}
/// Output behavior for a deployment workflow.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkflowOutputMode {
    /// Update source files and create configured artifacts.
    SourceAndArtifacts,
}
/// Output configuration for a deployment workflow.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct WorkflowOutputs {
    /// Output behavior.
    pub mode: WorkflowOutputMode,
}
/// Deployment-owned policy for one registered workflow.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct WorkflowPolicy {
    /// Processing actions allowed for this workflow.
    pub actions: OneOrMany<WorkflowAction>,
    /// External effects allowed for this workflow.
    pub effects: OneOrMany<WorkflowEffect>,
    /// Input formats allowed for this workflow.
    pub formats: OneOrMany<MimeType>,
    /// Output behavior.
    pub outputs: WorkflowOutputs,
    /// Repository-relative input path patterns.
    pub paths: OneOrMany<String>,
}
/// Deployment configuration for repository automation.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct DeploymentConfig {
    /// Whether fork merge requests may publish into the destination.
    #[serde(default)]
    pub allow_forks: bool,
    /// Explicit publication destination.
    pub destination: Option<String>,
    /// Deployment-approved workflows.
    pub workflows: BTreeMap<String, WorkflowPolicy>,
}
