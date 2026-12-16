//! Portable model-download configuration.
use acorn_core::{OneOrMany, Repository};
use acorn_schema::{agent::Quantization, hardware::memory::Memory};
use alloc::string::String;
use bon::Builder;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Authentication requirement for a configured model download source.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthenticationRequirement {
    /// Authentication may be used when a token is configured.
    #[default]
    Optional,
    /// Authentication is not expected for this model source.
    None,
    /// Authentication is required for this model source.
    Required,
}
/// Model configuration entry, either a selector string or a detailed download entry.
#[derive(Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(untagged)]
pub enum ModelEntry {
    /// Bare model ID, path, or URL.
    Selector(String),
    /// Detailed model download entry.
    Entry(ModelEntryOptions),
}
/// Detailed model download entry.
#[derive(Builder, Clone, Debug, Deserialize, JsonSchema, Serialize)]
#[serde(rename_all = "camelCase")]
#[builder(start_fn = init)]
pub struct ModelEntryOptions {
    /// User-facing model name.
    pub name: String,
    /// Model weight source.
    pub source: Repository,
    /// Optional repository revision, branch, or tag.
    #[serde(default)]
    pub revision: Option<String>,
    /// Authentication requirement for this model source.
    #[serde(default)]
    pub auth: Option<AuthenticationRequirement>,
    /// Regex patterns used to include model files.
    #[serde(default)]
    pub filter: Option<OneOrMany<String>>,
    /// Regex patterns used to exclude model files.
    #[serde(default)]
    pub ignore: Option<OneOrMany<String>>,
    /// Ordered exact GGUF quantization allowlist.
    #[serde(default)]
    pub quantization: Option<OneOrMany<Quantization>>,
    /// Maximum GPU memory available for model weights.
    #[serde(default)]
    pub gpu_memory: Option<Memory>,
    /// Copy local model files into the model directory.
    #[serde(default)]
    pub copy: Option<bool>,
    /// Symlink local model files into the model directory.
    #[serde(default)]
    pub symlink: Option<bool>,
}
