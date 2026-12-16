//! Portable executable-hook policy.
use acorn_core::OneOrMany;
use alloc::{boxed::Box, collections::BTreeMap, string::String};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Supported hook for constrained executable extensions.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Hook {
    /// Check quality gate.
    Check,
    /// Format workflow.
    Format,
    /// Link workflow.
    Link,
    /// Enrich workflow.
    Enrich,
    /// Validate workflow.
    Validate,
}
/// Application-configuration source for executable-hook policy.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ScriptManifestSource {
    /// Inline executable-hook manifest.
    Inline(Box<ScriptManifest>),
    /// Safe relative deployment manifest name.
    Path(String),
}
/// Filesystem access granted beneath named roots.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FilesystemCapability {
    /// Maximum aggregate bytes transferred per invocation.
    #[serde(default)]
    pub max_bytes: usize,
    /// Maximum files inspected or proposed per invocation.
    #[serde(default)]
    pub max_files: usize,
    /// Named directory roots.
    pub roots: BTreeMap<String, String>,
}
/// Network access granted to exact HTTPS authorities.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct NetworkCapability {
    /// Exact host names, optionally followed by a port.
    pub hosts: OneOrMany<String>,
    /// Maximum requests per invocation.
    #[serde(default)]
    pub max_requests: usize,
    /// Maximum response bytes per request.
    #[serde(default)]
    pub max_response_bytes: usize,
    /// Per-request timeout in milliseconds.
    #[serde(default)]
    pub timeout: u64,
}
/// Per-script evaluation ceilings.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ResourceLimits {
    /// Maximum registered host capability calls.
    pub max_calls: usize,
    /// Maximum Rhai operations.
    pub max_operations: u64,
    /// Maximum wall-clock runtime in milliseconds.
    pub max_runtime: u64,
}
/// Capabilities granted to one script.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct ScriptCapabilities {
    /// Named filesystem read roots.
    pub read: Option<FilesystemCapability>,
    /// Named filesystem write roots.
    pub write: Option<FilesystemCapability>,
    /// Permission to replace the proposed workflow document.
    pub mutation: bool,
    /// Restricted outbound HTTPS access.
    pub network: Option<NetworkCapability>,
}
/// One digest-pinned script authorization.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScriptAuthorization {
    /// Rhai executable-extension ABI version.
    pub version: String,
    /// Capabilities granted to this script.
    #[serde(default)]
    pub capabilities: ScriptCapabilities,
    /// Expected SHA-256 source identity.
    pub digest: String,
    /// Required script function name.
    #[serde(default)]
    pub entry: String,
    /// Workflow hooks this script may handle.
    pub hooks: OneOrMany<Hook>,
    /// Stable script identifier.
    pub id: String,
    /// Evaluation ceilings.
    #[serde(default)]
    pub limits: ResourceLimits,
}
/// Versioned deployment manifest for executable hooks.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ScriptManifest {
    /// Manifest schema version.
    pub version: String,
    /// Authorized scripts.
    pub scripts: OneOrMany<ScriptAuthorization>,
}
