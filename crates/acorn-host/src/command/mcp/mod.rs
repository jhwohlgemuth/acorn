//! Named outbound MCP operations from a native-selected, bounded configuration.
use super::{agent, command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::{fmt, time::Duration};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{fs, path::Path};
use url::Url;

/// Closed read-only operations; mutation approval is deliberately absent.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Operation {
    /// Discover the configured server's authorized live tools.
    List {
        /// Selected server alias.
        server: String,
    },
    /// Invoke one explicitly selected allowlisted tool.
    Call {
        /// Selected server alias.
        server: String,
        /// Selected tool name.
        tool: String,
        /// Bounded JSON-object arguments.
        arguments: Value,
    },
}

/// Native-owned selected configuration; its launch details never cross IPC.
#[derive(Clone)]
pub struct Configuration {
    servers: Map<String, Value>,
}
/// Non-secret server choices shown after native file selection.
#[derive(Debug, Serialize)]
pub struct Server {
    /// Configured server alias.
    pub name: String,
    /// Allowlisted tool names; the live catalog may expose fewer tools.
    pub tools: Vec<String>,
    /// Transport kind, so process launch and HTTP connections are explicit.
    pub transport: String,
    /// HTTP origin used for exact credential scope, when applicable.
    pub origin: Option<String>,
}
impl Configuration {
    /// Return bounded aliases and tool names without process arguments or environment mappings.
    pub fn describe(&self) -> Result<Vec<Server>, String> {
        self.servers
            .iter()
            .map(|(name, value)| {
                let tools = value
                    .get("allowed")
                    .and_then(Value::as_object)
                    .filter(|tools| !tools.is_empty() && tools.len() <= 128)
                    .ok_or_else(|| "Each MCP server requires 1–128 allowed tools".to_string());
                tools.and_then(|tools| {
                    if !identifier(name) || tools.keys().any(|tool| !identifier(tool)) {
                        Err("MCP server and tool names must be 1–128 characters and cannot begin with a hyphen or contain control characters".into())
                    } else {
                        let transport = value.pointer("/transport/type").and_then(Value::as_str).unwrap_or("");
                        match transport {
                            | "child-process" => value
                                .pointer("/transport/command")
                                .and_then(Value::as_str)
                                .filter(|command| !command.is_empty() && (!command.contains(['/', '\\']) || Path::new(command).is_absolute()))
                                .map(|_| Server {
                                    name: name.clone(),
                                    tools: tools
                                        .iter()
                                        .filter(|(_, policy)| !mutating(policy))
                                        .map(|(name, _)| name.clone())
                                        .collect(),
                                    transport: transport.into(),
                                    origin: None,
                                })
                                .ok_or_else(|| {
                                    "MCP processes require an absolute executable path or a PATH command; use absolute paths in configured arguments"
                                        .into()
                                }),
                            | "streamable-http" => self.origin(name).map(|origin| Server {
                                name: name.clone(),
                                tools: tools
                                    .iter()
                                    .filter(|(_, policy)| !mutating(policy))
                                    .map(|(name, _)| name.clone())
                                    .collect(),
                                transport: transport.into(),
                                origin,
                            }),
                            | _ => Err("Unsupported MCP transport".into()),
                        }
                    }
                })
            })
            .collect()
    }
    /// Exact HTTP origin of a named server, or no origin for a local process.
    pub fn origin(&self, server: &str) -> Result<Option<String>, String> {
        self.server(server).and_then(|value| {
            if value.pointer("/transport/type").and_then(Value::as_str) == Some("streamable-http") {
                value
                    .pointer("/transport/url")
                    .and_then(Value::as_str)
                    .and_then(|value| Url::parse(value).ok())
                    .filter(|url| url.username().is_empty() && url.password().is_none() && url.query().is_none() && url.fragment().is_none())
                    .ok_or_else(|| "Use an MCP HTTP URL without embedded credentials, query or fragment".to_string())
                    .and_then(|url| {
                        let endpoint = agent::Endpoint {
                            origin: url.origin().ascii_serialization(),
                            model: "mcp".into(),
                            mode: agent::EndpointMode::ChatCompletions,
                            offline: false,
                        };
                        endpoint.validate().map(|()| Some(endpoint.origin))
                    })
            } else {
                Ok(None)
            }
        })
    }
    /// Read only the MCP section of a selected JSON ACRE configuration.
    /// Other configuration sections cannot alter this operation's behavior.
    pub fn parse(content: &str) -> Result<Self, String> {
        if content.len() > 256 * 1024 {
            Err("MCP configuration exceeds 256 KiB".into())
        } else {
            serde_json::from_str::<Value>(content)
                .ok()
                .and_then(|value| value.get("mcp").and_then(Value::as_object).cloned())
                .filter(|servers| !servers.is_empty() && servers.len() <= 16)
                .ok_or_else(|| "Choose a JSON ACRE configuration with 1–16 named MCP servers".to_string())
                .and_then(|servers| {
                    let configuration = Self { servers };
                    configuration.describe().map(|_| configuration)
                })
        }
    }
    fn prepared(&self, operation: &Operation, offline: bool, credential: Option<&str>) -> Result<Value, String> {
        self.server(operation.server()).and_then(|server| {
            let http = server.pointer("/transport/type").and_then(Value::as_str) == Some("streamable-http");
            if offline && http {
                Err("MCP HTTP servers are unavailable while offline".into())
            } else {
                operation.validate(server).and_then(|()| {
                    let mut selected = server.clone();
                    if http {
                        if let Some(transport) = selected.get_mut("transport").and_then(Value::as_object_mut) {
                            transport.remove("bearer_token_env");
                            if credential.is_some() {
                                transport.insert("bearer_token_env".into(), json!("ACORN_DESKTOP_MCP_TOKEN"));
                            }
                        }
                    }
                    if http && credential.is_none() && server.pointer("/transport/bearer_token_env").is_some_and(|value| !value.is_null()) {
                        Err("Select a saved Endpoint credential profile for this MCP origin".into())
                    } else {
                        Ok(json!({"mcp":{operation.server(): selected}}))
                    }
                })
            }
        })
    }
    fn server(&self, name: &str) -> Result<&Value, String> {
        self.servers
            .get(name)
            .ok_or_else(|| "MCP server is not present in the selected configuration".into())
    }
}
impl fmt::Debug for Configuration {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Configuration")
            .field("servers", &self.servers.keys().collect::<Vec<_>>())
            .finish()
    }
}
impl Operation {
    /// Server alias carried by either operation.
    pub fn server(&self) -> &str {
        match self {
            | Self::List { server } | Self::Call { server, .. } => server,
        }
    }
    fn validate(&self, server: &Value) -> Result<(), String> {
        match self {
            | Self::List { .. } => Ok(()),
            | Self::Call { tool, arguments, .. } => {
                let policy = server.get("allowed").and_then(|allowed| allowed.get(tool));
                if !arguments.is_object() || arguments.to_string().len() > 64 * 1024 {
                    Err("MCP arguments must be a JSON object of at most 64 KiB".into())
                } else if policy.is_none() {
                    Err("MCP tool is not allowlisted by the selected configuration".into())
                } else if policy.is_some_and(mutating) {
                    Err("Mutating MCP tools are not permitted by the desktop".into())
                } else {
                    Ok(())
                }
            }
        }
    }
}
fn identifier(value: &str) -> bool {
    !value.is_empty() && value.len() <= 128 && !value.starts_with('-') && !value.chars().any(char::is_control)
}
fn mutating(policy: &Value) -> bool {
    policy.get("effects").and_then(Value::as_array).is_some_and(|effects| {
        effects
            .iter()
            .any(|effect| matches!(effect.as_str(), Some("mutation" | "destructive" | "filesystem-write")))
    })
}
/// Run a fixed MCP list/call operation with native-owned configuration and optional scoped credential.
pub fn run(
    companion: &Path,
    digest: &str,
    configuration: &Configuration,
    operation: &Operation,
    offline: bool,
    credential: Option<&str>,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    configuration
        .prepared(operation, offline, credential)
        .and_then(|configuration| verify(companion, digest, cancellation.clone()).map(|_| configuration))
        .and_then(|configuration| {
            TempDir::create("acorn-mcp")
                .map_err(|_| "Cannot create private MCP workspace".to_string())
                .and_then(|directory| {
                    private_directory(directory.path())
                        .and_then(|()| {
                            fs::write(directory.path().join(".env"), b"")
                                .and_then(|()| fs::write(directory.path().join(".acorn.json"), configuration.to_string()))
                                .map_err(|_| "Cannot stage MCP configuration".to_string())
                        })
                        .and_then(|()| {
                            let base = command(companion, None)
                                .args(["--no-local-database", "--no-clear-cache", "--quiet"])
                                .current_dir(directory.path());
                            let base = if offline { base.arg("--offline") } else { base };
                            let base = base.args(["mcp", "--config"]).arg(directory.path().join(".acorn.json"));
                            let base = match operation {
                                | Operation::List { server } => base.args(["list", server]),
                                | Operation::Call { server, tool, arguments } => {
                                    base.args(["call", server, tool, "--arguments"]).arg(arguments.to_string())
                                }
                            };
                            let base = if let Some(secret) = credential {
                                base.env("ACORN_DESKTOP_MCP_TOKEN", secret)
                            } else {
                                base
                            };
                            base.checked_execute(
                                &ExecutionOptions::new()
                                    .with_cancellation(cancellation)
                                    .with_timeout(Duration::from_secs(40))
                                    .with_capture_limits(CaptureLimits::new(Some(1024 * 1024), Some(16384))),
                            )
                            .map_err(|_| {
                                "MCP operation failed, timed out or was cancelled. Check the configured server, tool policy and credential profile."
                                    .to_string()
                            })
                            .and_then(|output| {
                                if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                                    Err("MCP result exceeds the output limit".into())
                                } else {
                                    serde_json::from_slice(output.stdout().bytes())
                                        .map_err(|_| "MCP returned invalid JSON".to_string())
                                        .map(|mut value| {
                                            if let Some(secret) = credential.filter(|secret| !secret.is_empty()) {
                                                agent::redact(&mut value, secret);
                                            }
                                            value
                                        })
                                }
                            })
                        })
                })
        })
}

#[cfg(test)]
mod tests;
