//! Portable persistent daemon configuration.
use crate::{JobId, JobSchedule, WorkflowAction};
use acorn_core::Location;
use alloc::{string::String, vec::Vec};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Listener addresses for the persistent daemon.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DaemonBindConfiguration {
    /// Optional typed gRPC listener address.
    #[serde(default = "default_daemon_grpc_bind")]
    pub grpc: Option<String>,
    /// Optional JSON-RPC listener address.
    #[serde(default = "default_daemon_rpc_bind")]
    pub rpc: Option<String>,
}
/// Persistent daemon configuration.
#[derive(Clone, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DaemonConfiguration {
    /// Protocol listener addresses.
    #[serde(default)]
    pub bind: DaemonBindConfiguration,
    /// Fixed ACORN jobs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jobs: Vec<DaemonJobConfiguration>,
    /// Optional paired TLS paths.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tls: Option<DaemonTlsConfiguration>,
}
/// Configuration for one fixed persistent daemon job.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DaemonJobConfiguration {
    /// Stable job identifier.
    pub id: JobId,
    /// Portable project-relative input location.
    pub input: Location,
    /// Registered workflow action.
    pub kind: WorkflowAction,
    /// Absolute project root.
    pub root: String,
    /// File-change and/or fixed-interval schedule.
    pub triggers: JobSchedule,
}
/// Paired certificate-chain and private-key paths.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct DaemonTlsConfiguration {
    /// PEM certificate-chain path.
    pub cert: String,
    /// PEM private-key path.
    pub key: String,
}
impl Default for DaemonBindConfiguration {
    fn default() -> Self {
        Self {
            grpc: default_daemon_grpc_bind(),
            rpc: default_daemon_rpc_bind(),
        }
    }
}
fn default_daemon_grpc_bind() -> Option<String> {
    Some(String::from("127.0.0.1:50051"))
}
fn default_daemon_rpc_bind() -> Option<String> {
    Some(String::from("127.0.0.1:8001"))
}
