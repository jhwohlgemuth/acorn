#![doc = include_str!("../README.md")]
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#[cfg(any(feature = "alloc", test))]
extern crate alloc;
#[cfg(feature = "alloc")]
mod assistant;
#[cfg(feature = "alloc")]
mod auth;
#[cfg(feature = "alloc")]
mod bucket;
#[cfg(feature = "alloc")]
mod configuration;
#[cfg(feature = "alloc")]
mod daemon;
#[cfg(feature = "alloc")]
mod endpoint;
#[cfg(feature = "alloc")]
mod error;
#[cfg(feature = "alloc")]
mod folder;
#[cfg(feature = "alloc")]
mod job;
#[cfg(feature = "alloc")]
mod mcp;
#[cfg(feature = "alloc")]
mod model;
#[cfg(feature = "alloc")]
mod options;
#[cfg(feature = "alloc")]
mod parse;
#[cfg(feature = "alloc")]
mod reference;
#[cfg(feature = "alloc")]
mod registry;
#[cfg(feature = "ron")]
pub mod ron;
#[cfg(feature = "alloc")]
mod runner;
#[cfg(feature = "alloc")]
mod scripts;
#[cfg(feature = "alloc")]
mod sync;
#[cfg(feature = "alloc")]
pub mod util;
#[cfg(feature = "alloc")]
mod wiki;
#[cfg(feature = "alloc")]
mod workflow;

#[cfg(feature = "alloc")]
use acorn_core::OneOrMany;
#[cfg(feature = "alloc")]
use alloc::string::String;
#[cfg(feature = "alloc")]
pub use assistant::{
    AssistantAgent, AssistantConfiguration, AssistantInstructions, AssistantLimits, AssistantProfile, AssistantProfileKind, AssistantProvider,
    SecretSource,
};
#[cfg(feature = "alloc")]
pub use auth::{AuthCache, AuthCloud, AuthConfiguration, AuthFlow, AuthProfile, AuthProvider, AuthResource, SharePointSource, SourceProvider};
#[cfg(feature = "alloc")]
use bon::Builder;
#[cfg(feature = "alloc")]
pub use bucket::{Bucket, BucketSource};
#[cfg(feature = "alloc")]
pub use configuration::AcreConfiguration;
#[cfg(feature = "alloc")]
pub use daemon::{
    DaemonAssistantConfiguration, DaemonBindConfiguration, DaemonConfiguration, DaemonJobConfiguration, DaemonRestartPolicy, DaemonTlsConfiguration,
};
#[cfg(feature = "alloc")]
pub use endpoint::{Authentication, Endpoint, HttpMethod, Resource};
#[cfg(feature = "alloc")]
pub use error::AcreError;
#[cfg(feature = "alloc")]
pub use folder::{BucketReference, Folder, FolderOptions, VariableReferences};
#[cfg(feature = "alloc")]
pub use job::{JobId, JobSchedule};
#[cfg(feature = "alloc")]
pub use mcp::{
    AcpProfile, EndpointDataPolicy, ExecutorBindingConfiguration, ExecutorConfiguration, McpEffect, McpServerConfiguration, McpToolConfiguration,
    McpTransportConfiguration,
};
#[cfg(feature = "alloc")]
pub use model::{AuthenticationRequirement, ModelEntry, ModelEntryOptions};
#[cfg(feature = "alloc")]
pub use options::{
    ApplicationOptions, CrosswalkOptions, Entry, GeneralLogbookConfig, PowerAutomateConfig, PowerAutomateIntake, ScriptEntry, ScriptOptions,
};
#[cfg(feature = "alloc")]
pub use parse::ParseFailure;
#[cfg(feature = "alloc")]
pub use reference::EnvironmentReference;
#[cfg(feature = "alloc")]
pub use registry::{RegistryKind, RegistryProfile};
#[cfg(feature = "alloc")]
pub use runner::{RunnerDetails, RunnerStatus, RunnerTarget, RunnerType};
use schemars::JsonSchema;
#[cfg(feature = "alloc")]
pub use scripts::{
    FilesystemCapability, Hook, NetworkCapability, ResourceLimits, ScriptAuthorization, ScriptCapabilities, ScriptManifest, ScriptManifestSource,
};
use serde::{Deserialize, Serialize};
#[cfg(feature = "alloc")]
pub use sync::{
    EnvironmentEntry, GooseTarget, LlamaSwapModel, LlamaSwapTarget, ModelAlias, OpenCodeTarget, ServerArgument, SyncConfiguration, VsCodeTarget,
};
#[cfg(feature = "alloc")]
pub use wiki::Wiki;
#[cfg(feature = "alloc")]
pub use workflow::{DeploymentConfig, WorkflowAction, WorkflowEffect, WorkflowOutputMode, WorkflowOutputs, WorkflowPolicy};

/// Supported Application Configuration for Research Enablement schema versions.
///
/// Version 1 documents are not supported. Migrate them to 2.0.0 before use.
#[derive(Clone, Copy, Debug, Default, Eq, eserde::Deserialize, JsonSchema, PartialEq, Serialize)]
pub enum AcreSchemaVersion {
    /// ACRE schema version 2.0.0.
    #[default]
    #[serde(rename = "2.0.0")]
    V2_0_0,
}
/// Whitelist entry for downloadable items
/// ### Note
/// An empty whitelist is interpreted to mean there are no restrictions and any item will be allowed
#[cfg(feature = "alloc")]
#[derive(Builder, Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[builder(start_fn = init)]
pub struct WhitelistLookup {
    /// Whitelisted buckets
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buckets: Option<OneOrMany<String>>,
    /// Whitelisted model IDs/URLs, or one URL to a JSON whitelist document
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models: Option<OneOrMany<String>>,
}
#[cfg(test)]
mod tests;
