//! Closed service-manager requests through the pinned, paired daemon executable.
use super::super::{command, private_directory};
use crate::fs::{file_checksum, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

/// Service-manager actions supported by the packaged daemon.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Describe native platform support without inspecting or contacting a service.
    Capabilities,
    /// Register and start the service with a native-selected configuration.
    Install,
    /// Restart the registered service.
    Restart,
    /// Start the registered service.
    Start,
    /// Inspect the service manager without exposing its logs or environment.
    Status,
    /// Stop the registered service.
    Stop,
    /// Stop and remove the managed service registration.
    Uninstall,
}
/// A closed action and its explicit authorization; paths never arrive through IPC.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Requested service-manager action.
    pub action: Action,
    /// Confirmation of this specific mutation and its effects.
    pub consent: bool,
}
impl Action {
    fn name(self) -> &'static str {
        match self {
            | Self::Capabilities => "capabilities",
            | Self::Install => "install",
            | Self::Restart => "restart",
            | Self::Start => "start",
            | Self::Status => "status",
            | Self::Stop => "stop",
            | Self::Uninstall => "uninstall",
        }
    }
}
impl Request {
    /// Reject unsupported service actions and unconfirmed changes before any process starts.
    pub fn validate(&self) -> Result<(), String> {
        if self.action == Action::Capabilities {
            Ok(())
        } else if !cfg!(any(target_os = "linux", target_os = "macos")) {
            Err("Daemon service controls support macOS and Linux".into())
        } else if self.action != Action::Status && !self.consent {
            Err("Review and authorize the selected service action".into())
        } else {
            Ok(())
        }
    }
}
/// Execute a bounded lifecycle request with no renderer-provided path or command arguments.
///
/// `daemon` and `digest` must come from the native bundle, and `config` from the native picker.
/// Raw manager output is withheld because it can contain job data and environment variables.
pub fn run(daemon: &Path, digest: &str, request: &Request, config: Option<&Path>, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|()| {
        if request.action == Action::Capabilities {
            Ok(json!({"platform":std::env::consts::OS,"mutations":cfg!(any(target_os = "linux", target_os = "macos")),"status":cfg!(any(target_os = "linux", target_os = "macos"))}))
        } else if (request.action == Action::Install) != config.is_some() {
            Err("Installation requires a native-selected ACRE configuration".into())
        } else {
            verify(daemon, digest, cancellation.clone()).and_then(|()| {
                TempDir::create("acorn-service-control").map_err(|_| "Cannot create service-control workspace".to_string()).and_then(|directory| {
                    private_directory(directory.path()).and_then(|()| {
                        let command = command(daemon, None).arg(request.action.name()).current_dir(directory.path());
                        let command = if cfg!(target_os = "macos") && request.action != Action::Status { command.arg("--native-authorization") } else { command };
                        let command = match config {
                            | Some(path) => command.arg("--config").arg(path),
                            | None => command,
                        };
                        command.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation)
                            .with_timeout(Duration::from_secs(120)).with_capture_limits(CaptureLimits::new(Some(16 * 1024), Some(128))))
                            .map_err(|_| "Service manager did not confirm this action, or the request timed out or was cancelled. The service may be absent or stopped. Check service status before retrying; accepted actions are not undone by cancellation.".to_string())
                            .map(|_| json!({"action":request.action.name(),"manager_confirmed":true,"message":"Service manager command succeeded. Use job status to check daemon health; manager logs are withheld."}))
                    })
                })
            })
        }
    })
}
fn verify(daemon: &Path, digest: &str, cancellation: CancellationToken) -> Result<(), String> {
    file_checksum(daemon, None)
        .map_err(|_| "The bundled daemon is unavailable".to_string())
        .and_then(|checksum| {
            if checksum.checksum_value != digest {
                Err("The bundled daemon failed integrity verification".into())
            } else {
                command(daemon, None)
                    .arg("--version")
                    .checked_execute(
                        &ExecutionOptions::new()
                            .with_cancellation(cancellation)
                            .with_timeout(Duration::from_secs(5))
                            .with_capture_limits(CaptureLimits::new(Some(4096), Some(16))),
                    )
                    .map_err(|_| "The bundled daemon version check failed or was cancelled".to_string())
                    .and_then(|output| {
                        let valid_daemon_version = output.stdout().bytes() == concat!("acorn-daemon ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
                            && output.stdout().truncated_bytes() == 0
                            && output.stdout().truncated_lines() == 0;
                        if valid_daemon_version {
                            Ok(())
                        } else {
                            Err("The bundled daemon version does not match this application".into())
                        }
                    })
            }
        })
}

#[cfg(test)]
mod tests;
