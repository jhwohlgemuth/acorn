//! Portable ACRE document.
//!
//! This is the data root. It has no comment tree, filesystem path, or host runtime type. The host document wrapper holds one of
//! these plus the optional JSONC syntax tree.
use crate::AcreSchemaVersion;
use crate::{ApplicationOptions, Entry, McpServerConfiguration};
use crate::{
    AssistantConfiguration, AuthConfiguration, Bucket, DaemonConfiguration, DeploymentConfig, Endpoint, ExecutorBindingConfiguration, Folder,
    ModelEntry, RegistryProfile, RunnerDetails, ScriptManifestSource, SyncConfiguration, VariableReferences, WhitelistLookup, Wiki,
};
use acorn_core::OneOrMany;
use acorn_schema::validation::{is_identifier, Validate, ValidationReport};
use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use core::iter::once;
use schemars::JsonSchema;
use serde::Serialize;

/// Application Configuration for Research Enablement.
///
/// ### Example `.acorn.json` configuration file
///
/// ```json
/// {
///     "schemaVersion": "2.0.0",
///     "buckets": [
///         {
///             "name": "big-science",
///             "source": {
///                 "provider": "github",
///                 "uri": "https://github.com/username/example"
///             }
///         }
///     ]
/// }
/// ```
#[derive(Clone, Debug, Default, JsonSchema, Serialize, eserde::Deserialize)]
#[schemars(title = "Application Configuration for Research Enablement")]
#[serde(deny_unknown_fields)]
pub struct AcreConfiguration {
    /// ACRE schema version. Omitted files resolve to 2.0.0.
    #[serde(default, rename = "schemaVersion")]
    pub schema_version: AcreSchemaVersion,
    /// Oakley assistant service started by `acorn serve assistant` or acornd.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assistant: Option<AssistantConfiguration>,
    /// Named non-secret authorization profiles and SharePoint source mappings.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<AuthConfiguration>,
    /// List of buckets
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buckets: Option<OneOrMany<Bucket>>,
    /// Synchronization targets for llama-swap, OpenCode, VS Code, and Goose
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config: Option<SyncConfiguration>,
    /// Persistent daemon listeners, jobs, and TLS paths.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daemon: Option<DaemonConfiguration>,
    /// Shared destination registry for intake and reporting routing
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folders: Option<OneOrMany<Folder>>,
    /// Global intake member allowlist applying to every configured folder
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<OneOrMany<String>>,
    /// Environment-variable references shared across the document
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variables: Option<VariableReferences>,
    /// List of endpoints
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoints: Option<OneOrMany<Endpoint>>,
    /// Named outbound MCP servers and their explicit tool allowlists.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub mcp: BTreeMap<String, McpServerConfiguration>,
    /// Explicit capability-to-executor declarations; these never start providers during parsing.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub executors: Vec<ExecutorBindingConfiguration>,
    /// List of models to download — bare IDs/paths or detailed download entries
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<OneOrMany<ModelEntry>>,
    /// Command defaults that may be overridden explicitly on the command line.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<ApplicationOptions>,
    /// Named OCI registry profiles referenced by model entries.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registries: Option<BTreeMap<String, RegistryProfile>>,
    /// List of runners
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runners: Option<OneOrMany<RunnerDetails>>,
    /// Lookup object for whitelisted downloadable items
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub whitelist: Option<WhitelistLookup>,
    /// Planning wikis designated by this document
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wikis: Option<OneOrMany<Wiki>>,
    /// Deployment-owned repository workflow policy.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workflow: Option<DeploymentConfig>,
    /// Deployment manifest name or an inline executable-hook manifest.
    #[eserde(compat)]
    #[serde(default, rename = "scriptManifest", skip_serializing_if = "Option::is_none")]
    pub script_manifest: Option<ScriptManifestSource>,
    /// Optional ordered list of constrained executable script hooks.
    #[eserde(compat)]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scripts: Option<OneOrMany<Entry>>,
}
impl AcreConfiguration {
    /// Borrow the configured buckets.
    pub fn buckets(&self) -> impl Iterator<Item = &Bucket> {
        self.buckets.iter().flat_map(OneOrMany::iter)
    }
    /// Borrow the designated planning wikis.
    pub fn wikis(&self) -> impl Iterator<Item = &Wiki> {
        self.wikis.iter().flat_map(OneOrMany::iter)
    }
}
impl Validate for AcreConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let assistant = self.assistant.as_ref().map_or(Ok(()), Validate::validate);
        let mut report = ValidationReport::new().merge("assistant", assistant.err().unwrap_or_default());
        if let Some(auth) = &self.auth {
            if let Err(errors) = auth.validate() {
                report.append_prefixed("auth", errors);
            }
        }
        let buckets = self.buckets().cloned().collect::<Vec<_>>();
        self.folders.iter().flat_map(OneOrMany::iter).enumerate().for_each(|(index, folder)| {
            if !is_identifier(&folder.id) {
                report.add(
                    format!("folders[{index}].id"),
                    acorn_core::validation::ValidationError::new("identifier").with_message("Folder identifier must be a safe stable identifier"),
                );
            }
            if let Some(bucket) = folder.bucket.as_ref() {
                let resolved = bucket.resolve(&buckets, |bucket| bucket.name.as_deref());
                if resolved.is_err() {
                    report.add(
                        format!("folders[{index}].bucket"),
                        acorn_core::validation::ValidationError::new("bucket").with_message("Folder bucket does not match a configured bucket"),
                    );
                }
            }
        });
        let folders = self.folders.iter().flat_map(OneOrMany::iter).collect::<Vec<_>>();
        folders.iter().enumerate().fold(BTreeMap::new(), |mut identifiers, (index, folder)| {
            if identifiers.insert(folder.id.as_str(), index).is_some() {
                report.add(
                    format!("folders[{index}].id"),
                    acorn_core::validation::ValidationError::new("duplicate").with_message(format!("Duplicate folder identifier '{}'", folder.id)),
                );
            }
            identifiers
        });
        folders
            .iter()
            .flat_map(|folder| once(&folder.id).chain(folder.aliases.as_ref().into_iter().flat_map(OneOrMany::iter)))
            .fold(BTreeMap::new(), |mut selectors, selector| {
                if selectors.insert(selector.as_str(), ()).is_some() {
                    report.add(
                        "folders",
                        acorn_core::validation::ValidationError::new("duplicate")
                            .with_message(format!("Folder selector '{selector}' resolves to more than one folder")),
                    );
                }
                selectors
            });
        self.mcp.iter().for_each(|(name, server)| {
            if let Err(errors) = McpServerConfiguration::validate_name(name) {
                report.append_prefixed(&format!("mcp.{name}"), errors);
            }
            if let Err(errors) = server.validate() {
                report.append_prefixed(&format!("mcp.{name}"), errors);
            }
        });
        self.executors.iter().enumerate().for_each(|(index, binding)| {
            if let Err(errors) = binding.validate() {
                report.append_prefixed(&format!("executors[{index}]"), errors);
            }
            if let Err(errors) = binding.validate_references(&self.mcp, self.endpoints.as_ref()) {
                report.append_prefixed(&format!("executors[{index}]"), errors);
            }
        });
        self.executors.iter().enumerate().fold(BTreeMap::new(), |mut ids, (index, binding)| {
            if ids.insert(binding.id.as_str(), index).is_some() {
                report.add(
                    format!("executors[{index}].id"),
                    acorn_core::validation::ValidationError::new("duplicate").with_message(format!("Duplicate executor binding ID '{}'", binding.id)),
                );
            }
            ids
        });
        if let Some(options) = &self.options {
            if let Some(power_automate) = &options.power_automate {
                if let Err(errors) = power_automate.validate() {
                    report.append_prefixed("options.powerAutomate", errors);
                }
            }
            let invalid_identifier = options
                .crosswalk
                .as_ref()
                .is_some_and(|crosswalk| crosswalk.local_identifier.as_deref().is_some_and(|identifier| !is_identifier(identifier)));
            if invalid_identifier {
                report.add(
                    "options.crosswalk.localIdentifier",
                    acorn_core::validation::ValidationError::new("format").with_message("Crosswalk local identifier must be a valid identifier"),
                );
            }
        }
        self.registries
            .iter()
            .flat_map(|registries| registries.iter())
            .for_each(|(name, profile)| {
                if let Err(errors) = profile.validate() {
                    report.append_prefixed(&format!("registries.{name}"), errors);
                }
            });
        report.finish()
    }
}
