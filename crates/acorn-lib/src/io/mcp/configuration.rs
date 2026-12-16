//! Non-secret declarations for explicitly configured capability executors.
//!
//! [`acorn_acre`] owns the trusted ACP profile names and every validation rule; these runtime types are what routing consumes.
use crate::io::{api::Endpoint, mcp::config::McpServerConfiguration};
use acorn_core::OneOrMany;
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{collections::BTreeMap, string::String};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Trusted ACP profiles used for routed registration, parsed from the [`acorn_acre::AcpProfile`] names.
#[cfg(feature = "acp")]
#[derive(Clone, Copy, Debug, Eq, PartialEq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub(super) enum AcpProfile {
    Claude,
    Codex,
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
#[cfg(feature = "acp")]
impl AcpProfile {
    /// Parse a configured profile and retain the list of trusted names on failure.
    pub(super) fn parse(value: &str) -> Result<Self, color_eyre::Report> {
        acorn_acre::AcpProfile::parse(value)
            .map(Self::from)
            .map_err(|why| color_eyre::eyre::eyre!(why))
    }
}
#[cfg(feature = "acp")]
impl From<acorn_acre::AcpProfile> for AcpProfile {
    fn from(value: acorn_acre::AcpProfile) -> Self {
        match value {
            | acorn_acre::AcpProfile::Claude => Self::Claude,
            | acorn_acre::AcpProfile::Codex => Self::Codex,
            | acorn_acre::AcpProfile::OpenCode => Self::OpenCode,
        }
    }
}
impl From<acorn_acre::EndpointDataPolicy> for EndpointDataPolicy {
    fn from(value: acorn_acre::EndpointDataPolicy) -> Self {
        match value {
            | acorn_acre::EndpointDataPolicy::LocalOnly => Self::LocalOnly,
            | acorn_acre::EndpointDataPolicy::AllowRemote => Self::AllowRemote,
        }
    }
}
impl From<EndpointDataPolicy> for acorn_acre::EndpointDataPolicy {
    fn from(value: EndpointDataPolicy) -> Self {
        match value {
            | EndpointDataPolicy::LocalOnly => Self::LocalOnly,
            | EndpointDataPolicy::AllowRemote => Self::AllowRemote,
        }
    }
}
impl ExecutorBindingConfiguration {
    /// Check references to configured MCP allowlists and named endpoints without I/O.
    pub fn validate_references(
        &self,
        mcp: &BTreeMap<String, McpServerConfiguration>,
        endpoints: Option<&OneOrMany<Endpoint>>,
    ) -> Result<(), ValidationReport> {
        let mcp = mcp.iter().map(|(name, server)| (name.clone(), server.clone().into())).collect();
        let endpoints = endpoints.map(|configured| configured.clone().map(acorn_acre::Endpoint::from));
        acorn_acre::ExecutorBindingConfiguration::from(self.clone()).validate_references(&mcp, endpoints.as_ref())
    }
}
impl From<acorn_acre::ExecutorBindingConfiguration> for ExecutorBindingConfiguration {
    fn from(value: acorn_acre::ExecutorBindingConfiguration) -> Self {
        Self {
            id: value.id,
            capability_id: value.capability_id,
            executor: value.executor.into(),
        }
    }
}
impl From<ExecutorBindingConfiguration> for acorn_acre::ExecutorBindingConfiguration {
    fn from(value: ExecutorBindingConfiguration) -> Self {
        Self {
            id: value.id,
            capability_id: value.capability_id,
            executor: value.executor.into(),
        }
    }
}
impl Validate for ExecutorBindingConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        acorn_acre::ExecutorBindingConfiguration::from(self.clone()).validate()
    }
}
impl From<acorn_acre::ExecutorConfiguration> for ExecutorConfiguration {
    fn from(value: acorn_acre::ExecutorConfiguration) -> Self {
        match value {
            | acorn_acre::ExecutorConfiguration::Mcp { server, tool } => Self::Mcp { server, tool },
            | acorn_acre::ExecutorConfiguration::Acp { profile, model } => Self::Acp { profile, model },
            // ast-grep-ignore: one-line-conditions — rustfmt wraps this three-field pattern, which exceeds its struct width limit.
            | acorn_acre::ExecutorConfiguration::Endpoint {
                endpoint,
                model,
                data_policy,
            } => {
                let data_policy = data_policy.into();
                Self::Endpoint {
                    endpoint,
                    model,
                    data_policy,
                }
            }
            | acorn_acre::ExecutorConfiguration::Sidecar { profile } => Self::Sidecar { profile },
        }
    }
}
impl From<ExecutorConfiguration> for acorn_acre::ExecutorConfiguration {
    fn from(value: ExecutorConfiguration) -> Self {
        match value {
            | ExecutorConfiguration::Mcp { server, tool } => Self::Mcp { server, tool },
            | ExecutorConfiguration::Acp { profile, model } => Self::Acp { profile, model },
            // ast-grep-ignore: one-line-conditions — rustfmt wraps this three-field pattern, which exceeds its struct width limit.
            | ExecutorConfiguration::Endpoint {
                endpoint,
                model,
                data_policy,
            } => {
                let data_policy = data_policy.into();
                Self::Endpoint {
                    endpoint,
                    model,
                    data_policy,
                }
            }
            | ExecutorConfiguration::Sidecar { profile } => Self::Sidecar { profile },
        }
    }
}
