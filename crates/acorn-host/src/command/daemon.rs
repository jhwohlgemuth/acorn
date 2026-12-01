//! Explicit local daemon job control through the pinned CLI and its owner-verified transport.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

pub mod service;

/// Closed local daemon operations; service installation and process lifecycle are excluded.
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase", deny_unknown_fields)]
pub enum DaemonOperation {
    /// Read recent executions for one job.
    History {
        /// Configured job identifier.
        job: String,
        /// Maximum executions to return, from 1 through 100.
        limit: u8,
    },
    /// Read configured jobs.
    List,
    /// Pause one configured job.
    Pause {
        /// Explicit confirmation for this job and action.
        consent: bool,
        /// Configured job identifier.
        job: String,
    },
    /// Reload the running daemon's existing configuration.
    Reload {
        /// Explicit confirmation to reload configured jobs.
        consent: bool,
    },
    /// Resume one configured job.
    Resume {
        /// Explicit confirmation for this job and action.
        consent: bool,
        /// Configured job identifier.
        job: String,
    },
    /// Queue one configured job immediately.
    Run {
        /// Explicit confirmation for this job and action.
        consent: bool,
        /// Configured job identifier.
        job: String,
    },
    /// Read current state and the latest execution of one job.
    Status {
        /// Configured job identifier.
        job: String,
    },
}
/// Native-owned loopback transport selection and a closed job operation.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DaemonRequest {
    /// Requested action with its reviewed target.
    pub operation: DaemonOperation,
    /// Configured local RPC port, used to locate the protected Unix socket.
    pub port: u16,
}
impl DaemonOperation {
    fn job(&self) -> Option<&str> {
        match self {
            | Self::History { job, .. } | Self::Pause { job, .. } | Self::Resume { job, .. } | Self::Run { job, .. } | Self::Status { job } => {
                Some(job)
            }
            | Self::List | Self::Reload { .. } => None,
        }
    }
    fn name(&self) -> &'static str {
        match self {
            | Self::History { .. } => "history",
            | Self::List => "list",
            | Self::Pause { .. } => "pause",
            | Self::Reload { .. } => "reload",
            | Self::Resume { .. } => "resume",
            | Self::Run { .. } => "run",
            | Self::Status { .. } => "status",
        }
    }
}
impl DaemonRequest {
    /// Enforce platform, local target, history bounds and action-specific confirmation.
    pub fn validate(&self) -> Result<(), String> {
        let invalid_job_identifier = self.operation.job().is_some_and(|job| {
            job.is_empty()
                || job.len() > 128
                || !job.starts_with(|character: char| character.is_ascii_alphanumeric())
                || !job
                    .chars()
                    .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | '.'))
        });
        if !cfg!(any(target_os = "linux", target_os = "macos")) {
            Err("Local daemon controls currently support macOS and Linux".into())
        } else if self.port == 0 {
            Err("Enter the configured local RPC port (1–65535)".into())
        } else if invalid_job_identifier {
            Err("Use a job identifier of 1–128 letters, digits, dots, underscores or hyphens, starting with a letter or digit".into())
        } else {
            match self.operation {
                | DaemonOperation::History { limit, .. } if limit == 0 || limit > 100 => Err("History is limited to 1–100 runs".into()),
                | DaemonOperation::Pause { consent: false, .. }
                | DaemonOperation::Reload { consent: false }
                | DaemonOperation::Resume { consent: false, .. }
                | DaemonOperation::Run { consent: false, .. } => Err("Confirm this daemon action and target before continuing".into()),
                | _ => Ok(()),
            }
        }
    }
}
/// Invoke only the local CLI control client; credentials and socket paths remain native.
pub fn run(companion: &Path, digest: &str, request: &DaemonRequest, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|()| verify(companion, digest, cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-daemon-control").map_err(|_| "Cannot create private daemon request".to_string()).and_then(|directory| {
            let config = directory.path().join("control.json");
            let content = json!({"daemon":{"bind":{"grpc":null,"rpc":format!("127.0.0.1:{}", request.port)}}}).to_string();
            private_directory(directory.path()).and_then(|()| fs::write(&config, content)
                .and_then(|()| fs::write(directory.path().join(".env"), ""))
                .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                .map_err(|_| "Cannot stage daemon connection settings".to_string()))
                .and_then(|()| {
                    let spec = command(companion, None).args(["--offline", "--no-local-database", "--no-clear-cache", "daemon", request.operation.name()])
                        .current_dir(directory.path()).env("NO_COLOR", "1");
                    let spec = match request.operation.job() { Some(job) => spec.arg(job), None => spec };
                    let spec = match request.operation { DaemonOperation::History { limit, .. } => spec.args(["--limit", &limit.to_string()]), DaemonOperation::List | DaemonOperation::Pause { .. } | DaemonOperation::Reload { .. } | DaemonOperation::Resume { .. } | DaemonOperation::Run { .. } | DaemonOperation::Status { .. } => spec };
                    spec.arg("--config").arg(&config).checked_execute(&ExecutionOptions::new().with_cancellation(cancellation)
                        .with_timeout(Duration::from_secs(15)).with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(4096))))
                        .map_err(|_| "Local daemon request failed, timed out or was cancelled. Check that the daemon is running under this account on the configured port and inspect job status before retrying a control action.".to_string())
                        .and_then(|result| {
                            if [result.stdout(), result.stderr()].iter().any(|capture| capture.truncated_bytes() > 0 || capture.truncated_lines() > 0) {
                                Err("Daemon response exceeded 256 KiB or 4096 lines; request fewer history entries".into())
                            } else {
                                let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                                let output = format!("{}\n{}", String::from_utf8_lossy(result.stdout().bytes()), String::from_utf8_lossy(result.stderr().bytes()))
                                    .replace(canonical.to_string_lossy().as_ref(), "<control>")
                                    .replace(directory.path().to_string_lossy().as_ref(), "<control>");
                                Ok(json!({"action":request.operation.name(),"port":request.port,"job":request.operation.job(),"output":output.trim()}))
                            }
                        })
                })
        })
    })
}

#[cfg(test)]
mod tests;
