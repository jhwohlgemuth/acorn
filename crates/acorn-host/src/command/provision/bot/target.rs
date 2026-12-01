//! Reviewed Docker-context identity and stopped-container configuration staging.
use super::{checksum, command};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub(super) name: String,
    endpoint: String,
    identity: String,
}
impl Target {
    pub(super) fn execute(&self, arguments: &[&str], token: CancellationToken) -> Result<String, String> {
        self.verify(token.clone()).and_then(|()| execute(&self.name, arguments, token))
    }
    fn from_context(name: &str, value: &Value) -> Result<Self, String> {
        let context = value
            .as_array()
            .and_then(|values| values.first())
            .ok_or_else(|| "Docker context was not found".to_string());
        context.and_then(|context| {
            let endpoint = context.pointer("/Endpoints/docker/Host").and_then(Value::as_str).unwrap_or_default();
            let tls = context
                .pointer("/TLSMaterial/docker")
                .and_then(Value::as_array)
                .is_some_and(|values| !values.is_empty())
                && context.pointer("/Endpoints/docker/SkipTLSVerify") != Some(&Value::Bool(true));
            let clean = url::Url::parse(endpoint).is_ok_and(|url| url.password().is_none() && url.query().is_none() && url.fragment().is_none());
            if clean && (endpoint.starts_with("ssh://") || endpoint.starts_with("unix://") || (endpoint.starts_with("tcp://") && tls)) {
                Ok(Self {
                    name: name.into(),
                    endpoint: endpoint.into(),
                    identity: checksum(context.to_string().as_bytes()),
                })
            } else {
                Err("Use a Unix socket, SSH Docker context or TLS-verified remote context".into())
            }
        })
    }
    pub(super) fn inspect(name: &str, token: CancellationToken) -> Result<Self, String> {
        let invalid_context_name = name.is_empty()
            || name.len() > 128
            || name.starts_with('-')
            || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte));
        if invalid_context_name {
            Err("Choose an existing Docker context with a simple name".into())
        } else {
            execute(name, &["context", "inspect", name], token)
                .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(|_| "Invalid Docker context".to_string()))
                .and_then(|value| Self::from_context(name, &value))
        }
    }
    pub(super) fn stage(&self, image: &str, source: &Path, expected: &str, token: CancellationToken) -> Result<String, String> {
        let volume = format!("acorn-config-{}", nanoid::nanoid!());
        self.execute(
            &["volume", "create", "--label", "org.acorn.role=reviewed-configuration", &volume],
            token.clone(),
        )
        .and_then(|_| {
            self.execute(
                &[
                    "create",
                    "--network",
                    "none",
                    "--label",
                    "org.acorn.role=configuration-staging",
                    "--mount",
                    &format!("type=volume,source={volume},target=/etc/acorn"),
                    image,
                    "--help",
                ],
                token.clone(),
            )
        })
        .and_then(|output| {
            let id = output.trim();
            if id.len() != 64 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                Err("Docker did not return a staging container identity; inspect the configuration volume".into())
            } else {
                let operation = self
                    .execute(&["cp", &source.to_string_lossy(), &format!("{id}:/etc/acorn/.acorn")], token.clone())
                    .and_then(|_| self.verify_configuration(id, expected, token));
                let cleanup = self.execute(&["rm", id], CancellationToken::new());
                operation
                    .and_then(|()| cleanup.map(|_| volume.clone()))
                    .map_err(|why| format!("{why}. Configuration volume {volume} may remain; inspect Docker before retrying."))
            }
        })
        .map_err(|why| format!("{why}. Configuration volume {volume} may remain."))
    }
    pub(super) fn verify(&self, token: CancellationToken) -> Result<(), String> {
        Self::inspect(&self.name, token).and_then(|current| {
            if current.identity == self.identity {
                Ok(())
            } else {
                Err("Docker context changed; review the target again".into())
            }
        })
    }
    pub(super) fn verify_configuration(&self, id: &str, expected: &str, token: CancellationToken) -> Result<(), String> {
        TempDir::create("acorn-docker-verify")
            .map_err(|_| "Cannot isolate configuration verification".to_string())
            .and_then(|directory| {
                super::private_directory(directory.path()).and_then(|()| {
                    let destination = directory.path().join("configuration.json");
                    let source = format!("{id}:/etc/acorn/.acorn");
                    self.execute(&["cp", &source, &destination.to_string_lossy()], token)
                        .and_then(|_| read_text_bounded(&destination, 256 * 1024).map_err(|_| "Cannot read staged configuration".to_string()))
                        .and_then(|content| {
                            if checksum(content.as_bytes()) == expected {
                                Ok(())
                            } else {
                                Err("Docker configuration digest differs from the reviewed bytes".into())
                            }
                        })
                })
            })
    }
}
fn execute(context: &str, arguments: &[&str], token: CancellationToken) -> Result<String, String> {
    let base = command(Path::new("docker"), None);
    let base = match std::env::var_os("SSH_AUTH_SOCK") {
        | Some(socket) => base.env("SSH_AUTH_SOCK", socket),
        | None => base,
    };
    base.env("DOCKER_CONTEXT", context)
        .args(["--context", context])
        .args(arguments)
        .checked_execute(
            &ExecutionOptions::new()
                .with_cancellation(token)
                .with_timeout(Duration::from_secs(120))
                .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048))),
        )
        .map_err(|_| "Docker context operation failed, timed out or was cancelled; completed resources may remain".to_string())
        .and_then(|output| {
            if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                Err("Docker output exceeds its limit".into())
            } else {
                String::from_utf8(output.stdout().bytes().to_vec()).map_err(|_| "Invalid Docker output encoding".into())
            }
        })
}

#[path = "target_tests.rs"]
#[cfg(test)]
mod tests;
