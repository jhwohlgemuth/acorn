//! Bounded metadata chat with explicitly selected OpenAI-compatible endpoints.
use super::{ask_with, command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, path::Path};
use url::{Host, Url};

pub mod fixes;

/// OpenAI-compatible wire protocol selected by the user.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EndpointMode {
    /// Chat completions, including Ollama's compatible endpoint.
    ChatCompletions,
    /// The Responses protocol.
    Responses,
}
/// Explicit endpoint settings; credentials never belong to this serializable value.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Endpoint {
    /// Exact origin, with HTTPS required outside loopback.
    pub origin: String,
    /// Bounded model selector passed as one argument value.
    pub model: String,
    /// Endpoint request and response shape.
    pub mode: EndpointMode,
    /// Permit only loopback endpoints when offline.
    pub offline: bool,
}
impl Endpoint {
    fn url(&self) -> Result<Url, String> {
        Url::parse(&self.origin)
            .map_err(|_| "Enter a valid endpoint origin".to_string())
            .and_then(|url| {
                if self.origin.len() > 512
                    || url.host_str().is_none()
                    || !(url.scheme() == "https" || url.scheme() == "http" && loopback(&url))
                    || !url.username().is_empty()
                    || url.password().is_some()
                    || url.path() != "/"
                    || url.query().is_some()
                    || url.fragment().is_some()
                {
                    Err("Use an HTTPS origin without a path, credentials, query or fragment; loopback HTTP is also allowed".into())
                } else {
                    Ok(url)
                }
            })
    }
    /// Reject insecure origins, ambiguous URLs and invalid model selectors.
    pub fn validate(&self) -> Result<(), String> {
        self.url().and_then(|url| {
            if self.model.trim().is_empty() || self.model.len() > 256 || self.model.chars().any(char::is_control) {
                Err("Choose a model of 1–256 bytes without control characters".into())
            } else if self.offline && !loopback(&url) {
                Err("Offline mode permits only a local loopback endpoint".into())
            } else {
                Ok(())
            }
        })
    }
}
/// Run metadata chat using a native-resolved credential scoped to this endpoint.
///
/// The companion path, digest and credential are native authority, never caller IPC.
/// Ambient provider credentials are excluded. Offline mode permits loopback only.
pub fn ask_endpoint(
    companion: &Path,
    digest: &str,
    endpoint: &Endpoint,
    credential: Option<&str>,
    context: &Value,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    endpoint.validate().and_then(|()| endpoint.url()).and_then(|url| {
        if !loopback(&url) && credential.is_none_or(str::is_empty) {
            Err("A remote endpoint requires a saved credential for its exact origin and profile".into())
        } else {
            ask_with(companion, digest, None, context, cancellation, endpoint.offline, |command| {
                let mode = match endpoint.mode {
                    | EndpointMode::ChatCompletions => "chat-completions",
                    | EndpointMode::Responses => "responses",
                };
                command
                    .args([
                        "--backend",
                        "openai",
                        "--base-url",
                        url.origin().ascii_serialization().as_str(),
                        "--endpoint-mode",
                        mode,
                    ])
                    .arg(format!("--model={}", endpoint.model))
                    .env("OPENAI_API_KEY", credential.unwrap_or(""))
            })
            .map(|mut value| {
                if let Some(secret) = credential.filter(|secret| !secret.is_empty()) {
                    redact(&mut value, secret);
                }
                value
            })
        }
    })
}
fn loopback(url: &Url) -> bool {
    match url.host() {
        | Some(Host::Ipv4(address)) => address.is_loopback(),
        | Some(Host::Ipv6(address)) => address.is_loopback(),
        | Some(Host::Domain(name)) => name == "localhost",
        | None => false,
    }
}
/// Preview one offline Needle route using a native-selected existing model.
///
/// The executable, digest and model directory are native-owned authority. The
/// prompt is inert text; no handler, mutation grant or remote binding is enabled.
pub fn preview_route(companion: &Path, digest: &str, model: &Path, prompt: &str, cancellation: CancellationToken) -> Result<Value, String> {
    if prompt.trim().is_empty() || prompt.len() > 8192 || prompt.contains('\0') {
        Err("Enter a route prompt of 1–8192 bytes without NUL characters".into())
    } else if !model.is_dir() {
        Err("Select an existing local Needle model directory".into())
    } else {
        verify(companion, digest, cancellation.clone()).and_then(|_| {
            TempDir::create("acorn-route").map_err(|_| "Cannot create private route workspace".to_string()).and_then(|directory| {
                private_directory(directory.path()).and_then(|()| {
                    fs::write(directory.path().join(".env"), "")
                        .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                        .map_err(|_| "Cannot isolate route configuration".to_string())
                }).and_then(|()| {
                    let options = ExecutionOptions::new().with_cancellation(cancellation)
                        .with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(8192)))
                        .with_timeout(Duration::from_secs(75));
                    command(companion, None)
                        .args(["--offline", "--no-local-database", "--no-clear-cache", "--quiet", "infer", "--route", "--route-preview", "--custom-location"])
                        .arg(model).arg("--").arg(prompt).current_dir(directory.path())
                        .checked_execute(&options)
                        .map_err(|_| "Route preview failed, timed out or was cancelled. Check the selected local Needle model and its installed runtime.".to_string())
                        .and_then(|output| {
                            if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                                Err("Route preview exceeds the output limit".into())
                            } else {
                                serde_json::from_slice::<Value>(output.stdout().bytes())
                                    .map_err(|_| "Needle returned an invalid route report".to_string())
                                    .and_then(|route| serde_json::to_string_pretty(&route).map_err(|_| "Cannot display route report".to_string()))
                                    .map(|text| json!({"text":text,"provenance":{"backend":"needle","preview":true,"offline":true},"finish_reason":"preview"}))
                            }
                        })
                })
            })
        })
    }
}
pub(super) fn redact(value: &mut Value, secret: &str) {
    match value {
        | Value::String(text) => *text = text.replace(secret, "[REDACTED]"),
        | Value::Array(items) => items.iter_mut().for_each(|item| redact(item, secret)),
        | Value::Object(fields) => {
            *fields = core::mem::take(fields)
                .into_iter()
                .map(|(key, mut item)| {
                    redact(&mut item, secret);
                    (key.replace(secret, "[REDACTED]"), item)
                })
                .collect()
        }
        | Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

#[cfg(test)]
mod regression;
#[cfg(test)]
mod tests;
