//! Declarative allowlist and transport configuration for outbound MCP servers.
//!
//! The ACRE shapes in [`acorn_acre`] own parsing rules and validation; these runtime types add the operation effects the service enforces.
use crate::io::api::operation::{OperationEffect, OperationEffects};
use acorn_acre::McpEffect;
use acorn_core::time::{Seconds, UnitOfTime};
use acorn_schema::hardware::Memory;
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::collections::BTreeMap;
use core::fmt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const DEFAULT_TIMEOUT_SECONDS: u64 = 30;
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
    pub effects: Vec<OperationEffect>,
    /// Maximum serialized complete MCP result size.
    #[serde(default = "default_max_output")]
    pub max_output: Memory,
    /// Per-call timeout in seconds.
    #[serde(default = "default_timeout")]
    pub timeout: Seconds,
}
impl From<acorn_acre::McpServerConfiguration> for McpServerConfiguration {
    fn from(value: acorn_acre::McpServerConfiguration) -> Self {
        Self {
            allowed: value.allowed.into_iter().map(|(name, tool)| (name, tool.into())).collect(),
            transport: value.transport.into(),
        }
    }
}
impl From<McpServerConfiguration> for acorn_acre::McpServerConfiguration {
    fn from(value: McpServerConfiguration) -> Self {
        Self {
            allowed: value.allowed.into_iter().map(|(name, tool)| (name, tool.into())).collect(),
            transport: value.transport.into(),
        }
    }
}
impl Validate for McpServerConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        acorn_acre::McpServerConfiguration::from(self.clone()).validate()
    }
}
impl McpToolConfiguration {
    /// Return the normalized effects enforced for this tool.
    pub fn operation_effects(&self) -> OperationEffects {
        self.effects.iter().copied().collect()
    }
}
impl From<acorn_acre::McpToolConfiguration> for McpToolConfiguration {
    fn from(value: acorn_acre::McpToolConfiguration) -> Self {
        Self {
            effects: value.effects.into_iter().map(OperationEffect::from).collect(),
            max_output: value.max_output,
            timeout: value.timeout,
        }
    }
}
impl From<McpToolConfiguration> for acorn_acre::McpToolConfiguration {
    fn from(value: McpToolConfiguration) -> Self {
        Self {
            effects: value.effects.into_iter().map(McpEffect::from).collect(),
            max_output: value.max_output,
            timeout: value.timeout,
        }
    }
}
impl Validate for McpToolConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        acorn_acre::McpToolConfiguration::from(self.clone()).validate()
    }
}
impl fmt::Debug for McpTransportConfiguration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            | Self::ChildProcess { args, environment, .. } => formatter
                .debug_struct("ChildProcess")
                .field("argument_count", &args.len())
                .field("environment_count", &environment.len())
                .finish(),
            | Self::StreamableHttp { bearer_token_env, .. } => formatter
                .debug_struct("StreamableHttp")
                .field("bearer_token_configured", &bearer_token_env.is_some())
                .finish(),
        }
    }
}
impl From<acorn_acre::McpTransportConfiguration> for McpTransportConfiguration {
    fn from(value: acorn_acre::McpTransportConfiguration) -> Self {
        match value {
            | acorn_acre::McpTransportConfiguration::ChildProcess { args, command, environment } => Self::ChildProcess { args, command, environment },
            | acorn_acre::McpTransportConfiguration::StreamableHttp { bearer_token_env, url } => Self::StreamableHttp { bearer_token_env, url },
        }
    }
}
impl From<McpTransportConfiguration> for acorn_acre::McpTransportConfiguration {
    fn from(value: McpTransportConfiguration) -> Self {
        match value {
            | McpTransportConfiguration::ChildProcess { args, command, environment } => Self::ChildProcess { args, command, environment },
            | McpTransportConfiguration::StreamableHttp { bearer_token_env, url } => Self::StreamableHttp { bearer_token_env, url },
        }
    }
}
impl Validate for McpTransportConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        acorn_acre::McpTransportConfiguration::from(self.clone()).validate()
    }
}
fn default_max_output() -> Memory {
    Memory::mb(1)
}
fn default_timeout() -> Seconds {
    Seconds::new(DEFAULT_TIMEOUT_SECONDS)
}
