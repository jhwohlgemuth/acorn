//! Portable settings for the ACRE `config` attribute, which names the tool configurations `acorn sync` keeps up to date.
//!
//! Each target is a data shape only. Rendering, file discovery and merging with command-line overrides belong to the host.
use crate::reference::EnvironmentReference;
use acorn_core::{
    options::{SyncConfig, SyncInner},
    validation::ValidationError,
    OneOrMany,
};
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{
    collections::BTreeMap,
    string::{String, ToString},
};
use core::fmt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Synchronization targets for Goose, llama-swap, OpenCode and VS Code.
pub type SyncConfiguration = SyncConfig<GooseTarget, LlamaSwapTarget, OpenCodeTarget, VsCodeTarget>;
/// Additional `llama-server` command-line argument.
///
/// Arguments that ACORN's llama-swap integration sets itself are kept as [`ServerArgument::Reserved`] and fail validation.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(from = "String", into = "String")]
pub enum ServerArgument {
    /// Argument reserved for ACORN's llama-swap integration
    Reserved(String),
    /// User-provided llama-server argument
    Value(String),
}
/// Environment entry serialized as `KEY=VALUE`.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, Validate)]
#[serde(transparent)]
pub struct EnvironmentEntry {
    #[validate(custom(function = "is_keyvalue_string"))]
    value: String,
}
/// Goose CLI settings for a local OpenAI-compatible model.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct GooseTarget {
    /// OpenAI-compatible endpoint origin.
    #[serde(default = "default_goose_host")]
    #[validate(url)]
    pub host: String,
    /// Chat completions path appended to the endpoint origin.
    #[serde(default = "default_goose_base_path")]
    #[validate(length(min = 1))]
    pub base_path: String,
    /// Model to activate; defaults to the first synchronized model.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1))]
    pub default_model: Option<String>,
}
/// Per-model llama-swap override keyed by ACORN model name.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, Serialize, Validate)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LlamaSwapModel {
    /// Model-specific context window size (overrides the global default)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(range(min = 1))]
    pub context_size: Option<u64>,
    /// Time-to-live in seconds; 0 means no expiry
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(range(min = 0))]
    pub ttl: Option<i64>,
    /// Human-readable aliases for selecting this model
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub aliases: Option<OneOrMany<ModelAlias>>,
    /// Additional command-line arguments for `llama-server`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub extra_args: Option<OneOrMany<ServerArgument>>,
    /// Extra environment variables as `KEY=VALUE` entries
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub environment: Option<OneOrMany<EnvironmentEntry>>,
    /// Executable name or path for this model (overrides global)
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1))]
    pub executable: Option<String>,
}
/// llama-swap settings applied to every synchronized model.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct LlamaSwapTarget {
    /// Default directory where downloaded model weights live
    #[serde(skip_serializing_if = "Option::is_none")]
    pub models_directory: Option<String>,
    /// Executable name or path for `llama-server`
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1))]
    pub executable: Option<String>,
    /// Default context window size for all models
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(range(min = 1))]
    pub context_size: Option<u64>,
    /// Default time-to-live in seconds; 0 means no expiry
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(range(min = 0))]
    pub ttl: Option<i64>,
    /// Extra command-line arguments applied to every model command
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub extra_args: Option<OneOrMany<ServerArgument>>,
    /// Extra environment variables as `KEY=VALUE` entries applied to every model
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub environment: Option<OneOrMany<EnvironmentEntry>>,
    /// Per-model overrides keyed by ACORN model name
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(nested)]
    pub models: Option<BTreeMap<String, LlamaSwapModel>>,
}
/// Human-readable alias for a synchronized model.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, Validate)]
#[serde(transparent)]
pub struct ModelAlias {
    #[validate(length(min = 1))]
    value: String,
}
/// OpenCode provider settings for the local OpenAI-compatible endpoint.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct OpenCodeTarget {
    /// Base URL for the OpenAI-compatible endpoint (e.g., `http://localhost:8080/v1`)
    #[serde(default = "default_opencode_base_url")]
    #[validate(length(min = 1))]
    pub base_url: String,
    /// Provider identifier in the OpenCode configuration
    #[serde(default = "default_opencode_provider_id")]
    #[validate(length(min = 1))]
    pub provider_id: String,
    /// Human-readable provider display name
    #[serde(default = "default_provider_name")]
    #[validate(length(min = 1))]
    pub provider_name: String,
    /// Default model to use when none is specified
    #[serde(skip_serializing_if = "Option::is_none")]
    #[validate(length(min = 1))]
    pub default_model: Option<String>,
}
/// VS Code language-model and MCP settings.
///
/// `apiKey` names the environment variable that holds the key, written `${NAME}`; a literal key is rejected when parsed.
/// The host reads the variable, after loading any `.env` file, when it writes the VS Code configuration.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct VsCodeTarget {
    /// Path to workspace `mcp.json` on disk.
    #[serde(skip_serializing)]
    #[validate(length(min = 1))]
    pub mcp_path: Option<String>,
    /// Full OpenAI-compatible chat completions endpoint URL.
    #[serde(default = "default_vscode_url")]
    #[validate(url)]
    pub url: String,
    /// Human-readable provider group name.
    #[serde(default = "default_provider_name")]
    #[validate(length(min = 1))]
    pub provider_name: String,
    /// Environment variable holding the API key the endpoint expects, written `${NAME}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_key: Option<EnvironmentReference>,
    /// Default maximum input tokens advertised for each model.
    #[serde(default = "default_max_input_tokens")]
    #[validate(range(min = 1))]
    pub max_input_tokens: u64,
    /// Default maximum output tokens advertised for each model.
    #[serde(default = "default_max_output_tokens")]
    #[validate(range(min = 1))]
    pub max_output_tokens: u64,
}
impl EnvironmentEntry {
    /// Return the `KEY=VALUE` text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }
}
impl From<&str> for EnvironmentEntry {
    fn from(value: &str) -> Self {
        Self { value: value.to_string() }
    }
}
impl Default for GooseTarget {
    fn default() -> Self {
        Self {
            host: default_goose_host(),
            base_path: default_goose_base_path(),
            default_model: None,
        }
    }
}
impl SyncInner for GooseTarget {}
impl SyncInner for LlamaSwapTarget {}
impl ModelAlias {
    /// Return the alias text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }
}
impl From<&str> for ModelAlias {
    fn from(value: &str) -> Self {
        Self { value: value.to_string() }
    }
}
impl Default for OpenCodeTarget {
    fn default() -> Self {
        Self {
            base_url: default_opencode_base_url(),
            provider_id: default_opencode_provider_id(),
            provider_name: default_provider_name(),
            default_model: None,
        }
    }
}
impl SyncInner for OpenCodeTarget {}
impl ServerArgument {
    /// Return the argument text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            | Self::Reserved(value) | Self::Value(value) => value,
        }
    }
}
impl fmt::Display for ServerArgument {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
impl From<&str> for ServerArgument {
    fn from(value: &str) -> Self {
        Self::from(value.to_string())
    }
}
impl From<String> for ServerArgument {
    fn from(value: String) -> Self {
        match value.split_once('=').map_or(value.as_str(), |(option, _)| option) {
            | "--port" | "--model" | "-m" => Self::Reserved(value),
            | _ => Self::Value(value),
        }
    }
}
impl Validate for ServerArgument {
    fn validate(&self) -> Result<(), ValidationReport> {
        match self {
            | Self::Reserved(_) => {
                let error = ValidationError::new("reserved").with_message("Cannot contain --port, --model, or -m");
                Err(ValidationReport::from_error("argument", error))
            }
            | Self::Value(_) => Ok(()),
        }
    }
}
impl From<ServerArgument> for String {
    fn from(value: ServerArgument) -> Self {
        match value {
            | ServerArgument::Reserved(value) | ServerArgument::Value(value) => value,
        }
    }
}
impl Default for VsCodeTarget {
    fn default() -> Self {
        Self {
            mcp_path: None,
            url: default_vscode_url(),
            provider_name: default_provider_name(),
            api_key: None,
            max_input_tokens: default_max_input_tokens(),
            max_output_tokens: default_max_output_tokens(),
        }
    }
}
impl SyncInner for VsCodeTarget {}
fn default_goose_base_path() -> String {
    "v1/chat/completions".to_string()
}
fn default_goose_host() -> String {
    "http://localhost:8080".to_string()
}
const fn default_max_input_tokens() -> u64 {
    28_672
}
const fn default_max_output_tokens() -> u64 {
    4_096
}
fn default_opencode_base_url() -> String {
    "http://localhost:8080/v1".to_string()
}
fn default_opencode_provider_id() -> String {
    "llama-swap".to_string()
}
fn default_provider_name() -> String {
    "Local (llama-swap)".to_string()
}
fn default_vscode_url() -> String {
    "http://localhost:8080/v1/chat/completions".to_string()
}
fn is_keyvalue_string(value: &str) -> Result<(), ValidationError> {
    let is_valid = value
        .split_once('=')
        .is_some_and(|(key, _)| !key.trim().is_empty() && !key.chars().any(char::is_whitespace));
    match is_valid {
        | true => Ok(()),
        | false => Err(ValidationError::new("keyvalue").with_message("Provide a valid KEY=VALUE entry")),
    }
}
