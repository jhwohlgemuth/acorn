//! Portable outbound MCP server allowlists and capability executor bindings.
//!
//! Validation here is pure: it checks names, URL shape and cross-references without starting a transport or provider.
use crate::{endpoint::Endpoint, reference::is_environment_name};
use acorn_core::{
    time::{Seconds, UnitOfTime},
    validation::ValidationError,
    Location, OneOrMany, Scheme,
};
use acorn_schema::{
    hardware::Memory,
    validation::{is_identifier, Validate, ValidationReport},
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::{fmt, str::FromStr};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::IntoEnumIterator;

/// Per-call timeout applied when an allowlisted MCP tool does not set one.
const DEFAULT_TIMEOUT_SECONDS: u64 = 30;
/// Longest accepted executor binding or capability identifier, in bytes.
const MAX_EXECUTOR_ID_BYTES: usize = 128;
/// Trusted Agent Client Protocol (ACP) agent profiles an executor may select.
#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::Display, strum::EnumIter, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum AcpProfile {
    /// Anthropic Claude agent.
    Claude,
    /// OpenAI Codex agent.
    Codex,
    /// OpenCode agent.
    #[strum(serialize = "opencode")]
    OpenCode,
}
/// How an endpoint binding may send caller data beyond the local host.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EndpointDataPolicy {
    /// Permit only a loopback endpoint.
    #[default]
    LocalOnly,
    /// Permit a configured remote endpoint when caller policy also allows it.
    AllowRemote,
}
/// A configured provider selector. Values are names and aliases, never credentials.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", tag = "type")]
pub enum ExecutorConfiguration {
    /// One tool on a named outbound MCP server's allowlist.
    Mcp {
        /// Named outbound server alias.
        server: String,
        /// Tool name on the server's allowlist.
        tool: String,
    },
    /// A trusted installed ACP agent profile.
    Acp {
        /// Trusted ACP profile name.
        profile: String,
        /// Optional model selector.
        model: Option<String>,
    },
    /// A named ACRE endpoint and explicit model.
    Endpoint {
        /// Named ACRE endpoint.
        endpoint: String,
        /// Model hosted by the endpoint.
        model: String,
        /// Caller-data transfer policy.
        #[serde(default)]
        data_policy: EndpointDataPolicy,
    },
    /// A named local sidecar profile, verified at execution time.
    Sidecar {
        /// Named installed sidecar profile.
        profile: String,
    },
}
/// External effect an allowlisted MCP tool may produce, enforced before its transport starts.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize, strum::EnumIter)]
#[serde(rename_all = "kebab-case")]
pub enum McpEffect {
    /// Access credentials.
    Credentials,
    /// Destroy or irreversibly replace data.
    Destructive,
    /// Read from the host filesystem.
    FilesystemRead,
    /// Write to the host filesystem.
    FilesystemWrite,
    /// Invoke inference services.
    Inference,
    /// Change state.
    Mutation,
    /// Read from remote network services.
    NetworkRead,
    /// Start or communicate with processes.
    Process,
}
/// Transport used to communicate with one outbound MCP server.
#[derive(Clone, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", tag = "type")]
pub enum McpTransportConfiguration {
    /// Spawn a configured executable directly and communicate over standard I/O.
    ChildProcess {
        /// Fixed arguments supplied to the executable.
        #[serde(default)]
        args: Vec<String>,
        /// Executable path or name resolved without a shell.
        command: String,
        /// Child variable names mapped to parent environment-variable names.
        #[serde(default)]
        environment: BTreeMap<String, String>,
    },
    /// Connect to an MCP Streamable HTTP endpoint.
    StreamableHttp {
        /// Optional environment variable containing a bearer token.
        #[serde(default)]
        bearer_token_env: Option<String>,
        /// HTTPS endpoint, or an HTTP loopback endpoint for local development.
        url: String,
    },
}
/// One stable binding of a capability contract to an explicit provider selector.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ExecutorBindingConfiguration {
    /// Binding ID unique across this application configuration.
    pub id: String,
    /// Namespaced capability ID implemented by this binding.
    pub capability_id: String,
    /// Provider selector; no discovery occurs while parsing this declaration.
    pub executor: ExecutorConfiguration,
}
/// Configuration for one named outbound MCP server.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McpServerConfiguration {
    /// Tools ACORN may discover and call on this server.
    pub allowed: BTreeMap<String, McpToolConfiguration>,
    /// Configured transport used to start a fresh session for each operation.
    pub transport: McpTransportConfiguration,
}
/// Policy for one allowlisted remote MCP tool.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct McpToolConfiguration {
    /// Effects enforced locally before transport startup.
    #[serde(default)]
    pub effects: Vec<McpEffect>,
    /// Maximum serialized complete MCP result size.
    #[serde(default = "default_max_output")]
    pub max_output: Memory,
    /// Per-call timeout in seconds.
    #[serde(default = "default_timeout")]
    pub timeout: Seconds,
}
impl AcpProfile {
    /// Parse a configured profile, listing the trusted names when it is not one of them.
    pub fn parse(value: &str) -> Result<Self, String> {
        Self::from_str(value).map_err(|_| {
            let names = Self::iter().map(|profile| profile.to_string()).collect::<Vec<_>>().join(", ");
            format!("ACP profile must be one of: {names}")
        })
    }
}
impl ExecutorBindingConfiguration {
    /// Check references to configured MCP allowlists and named endpoints without I/O.
    pub fn validate_references(
        &self,
        mcp: &BTreeMap<String, McpServerConfiguration>,
        endpoints: Option<&OneOrMany<Endpoint>>,
    ) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        match &self.executor {
            | ExecutorConfiguration::Mcp { server, tool } => match mcp.get(server) {
                | Some(configuration) => {
                    if !configuration.allowed.contains_key(tool) {
                        report.add(
                            "executor.tool",
                            ValidationError::new("not-allowed").with_message("MCP tool is not allowlisted"),
                        );
                    }
                }
                | None => {
                    report.add(
                        "executor.server",
                        ValidationError::new("unknown").with_message("MCP server alias is not configured"),
                    );
                }
            },
            | ExecutorConfiguration::Endpoint { endpoint, .. } => {
                let matches = endpoints.map_or(0, |configured| configured.iter().filter(|item| item.name == *endpoint).count());
                match matches {
                    | 0 => {
                        report.add(
                            "executor.endpoint",
                            ValidationError::new("unknown").with_message("Inference endpoint name is not configured"),
                        );
                    }
                    | 1 => {}
                    | _ => {
                        report.add(
                            "executor.endpoint",
                            ValidationError::new("ambiguous").with_message("Inference endpoint name must identify exactly one configured endpoint"),
                        );
                    }
                }
            }
            | _ => {}
        }
        report.finish()
    }
}
impl Validate for ExecutorBindingConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        if !is_executor_id(&self.id) {
            report.add(
                "id",
                ValidationError::new("identifier").with_message("Executor binding ID must be a valid namespaced ID of at most 128 bytes"),
            );
        }
        if !is_executor_id(&self.capability_id) {
            report.add(
                "capabilityId",
                ValidationError::new("identifier").with_message("Capability ID must be a valid namespaced ID of at most 128 bytes"),
            );
        }
        match &self.executor {
            | ExecutorConfiguration::Mcp { server, tool } => {
                if !is_identifier(server) {
                    report.add(
                        "executor.server",
                        ValidationError::new("identifier").with_message("MCP server alias must be a valid identifier"),
                    );
                }
                if tool.trim().is_empty() {
                    report.add(
                        "executor.tool",
                        ValidationError::new("required").with_message("MCP tool name is required"),
                    );
                }
            }
            | ExecutorConfiguration::Acp { profile, model } => {
                if let Err(why) = AcpProfile::parse(profile) {
                    report.add("executor.profile", ValidationError::new("trusted-profile").with_message(why));
                }
                if model.as_deref().is_some_and(|value| value.trim().is_empty()) {
                    report.add(
                        "executor.model",
                        ValidationError::new("required").with_message("ACP model cannot be empty"),
                    );
                }
            }
            | ExecutorConfiguration::Endpoint { endpoint, model, .. } => {
                if !is_identifier(endpoint) {
                    report.add(
                        "executor.endpoint",
                        ValidationError::new("identifier").with_message("Endpoint name must be a valid identifier"),
                    );
                }
                if model.trim().is_empty() {
                    report.add(
                        "executor.model",
                        ValidationError::new("required").with_message("Endpoint model is required"),
                    );
                }
            }
            | ExecutorConfiguration::Sidecar { profile } => {
                if !is_identifier(profile) {
                    report.add(
                        "executor.profile",
                        ValidationError::new("identifier").with_message("Sidecar profile must be a valid identifier"),
                    );
                }
            }
        }
        report.finish()
    }
}
impl McpServerConfiguration {
    /// Check the name an MCP server is configured under.
    pub fn validate_name(name: &str) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        if name.trim().is_empty() {
            report.add("name", ValidationError::new("required").with_message("MCP server name must not be empty"));
        }
        report.finish()
    }
}
impl Validate for McpServerConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        if self.allowed.is_empty() {
            report.add(
                "allowed",
                ValidationError::new("required").with_message("At least one MCP tool must be allowlisted"),
            );
        }
        if let Err(errors) = self.transport.validate() {
            report.append_prefixed("transport", errors);
        }
        self.allowed.iter().for_each(|(tool_name, tool)| {
            let prefix = format!("allowed.{tool_name}");
            if tool_name.trim().is_empty() {
                report.add(
                    format!("{prefix}.name"),
                    ValidationError::new("required").with_message("MCP tool name must not be empty"),
                );
            }
            if let Err(errors) = tool.validate() {
                report.append_prefixed(&prefix, errors);
            }
        });
        report.finish()
    }
}
impl Validate for McpToolConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        self.effects.iter().enumerate().fold(BTreeSet::new(), |mut unique, (index, effect)| {
            if !unique.insert(effect) {
                report.add(
                    format!("effects[{index}]"),
                    ValidationError::new("duplicate").with_message("MCP tool effects must not contain duplicates"),
                );
            }
            unique
        });
        let has_output_limit = self
            .max_output
            .checked_bytes()
            .and_then(|bytes| usize::try_from(bytes).ok())
            .is_some_and(|bytes| bytes > 0);
        if !has_output_limit {
            report.add(
                "max_output",
                ValidationError::new("range").with_message("MCP tool output limit must be greater than zero and fit this platform"),
            );
        }
        if self.timeout.is_zero() {
            report.add(
                "timeout",
                ValidationError::new("range").with_message("MCP tool timeout must be greater than zero"),
            );
        }
        report.finish()
    }
}
impl fmt::Debug for McpTransportConfiguration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::ChildProcess { args, environment, .. } => {
                let arguments = args.len();
                let variables = environment.len();
                formatter
                    .debug_struct("ChildProcess")
                    .field("argument_count", &arguments)
                    .field("environment_count", &variables)
                    .finish()
            }
            | Self::StreamableHttp { bearer_token_env, .. } => {
                let configured = bearer_token_env.is_some();
                formatter
                    .debug_struct("StreamableHttp")
                    .field("bearer_token_configured", &configured)
                    .finish()
            }
        }
    }
}
impl Validate for McpTransportConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        match self {
            | Self::ChildProcess { command, environment, .. } => {
                if command.trim().is_empty() {
                    report.add(
                        "command",
                        ValidationError::new("required").with_message("MCP child command must not be empty"),
                    );
                }
                environment.iter().for_each(|(child, parent)| {
                    if !is_environment_name(child) || !is_environment_name(parent) {
                        report.add(
                            "environment",
                            ValidationError::new("environment-variable")
                                .with_message("MCP child environment mappings must contain environment-variable names"),
                        );
                    }
                });
            }
            | Self::StreamableHttp { bearer_token_env, url } => {
                if bearer_token_env.as_deref().is_some_and(|name| !is_environment_name(name)) {
                    report.add(
                        "bearer_token_env",
                        ValidationError::new("environment-variable").with_message("MCP bearer token configuration must name an environment variable"),
                    );
                }
                if !is_secure_http_url(url) {
                    report.add(
                        "url",
                        ValidationError::new("url").with_message("MCP HTTP endpoints must use HTTPS, except for HTTP loopback endpoints"),
                    );
                }
            }
        }
        report.finish()
    }
}
fn default_max_output() -> Memory {
    Memory::mb(1)
}
fn default_timeout() -> Seconds {
    Seconds::new(DEFAULT_TIMEOUT_SECONDS)
}
fn is_executor_id(value: &str) -> bool {
    value.len() <= MAX_EXECUTOR_ID_BYTES && value.split(':').all(is_identifier)
}
/// Whether `value` is an absolute HTTPS URL, or an HTTP URL on a loopback host, with a host and no user information.
fn is_secure_http_url(value: &str) -> bool {
    let location = Location::from(value);
    let has_host = location.host().is_some_and(|host| !host.is_empty());
    let is_allowed_scheme = match location.scheme() {
        | Scheme::HTTPS => true,
        | Scheme::HTTP => !location.is_non_loopback_http_or_https(),
        | Scheme::File | Scheme::OCI | Scheme::S3 | Scheme::SSH | Scheme::Unsupported => false,
    };
    !location.has_userinfo() && has_host && is_allowed_scheme
}
