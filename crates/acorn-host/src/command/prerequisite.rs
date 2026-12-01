//! Named prerequisite inspection and explicitly consented acquisition.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use directories::{BaseDirs, ProjectDirs};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Closed prerequisite actions.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Resolve an installed prerequisite with network disabled.
    Inspect,
    /// Acquire the CLI-pinned prerequisite under its existing host policy.
    Install,
}
/// Prerequisites supported by the fixed companion downloader.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Prerequisite {
    /// Pinned Chromium used by document export.
    Chromium,
    /// Vale and its managed prose configuration.
    Vale,
}
/// Typed prerequisite request with no caller-controlled path or URL.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrerequisiteRequest {
    /// Inspect locally or install through the CLI downloader.
    pub action: Action,
    /// Explicit permission to acquire the displayed prerequisite.
    pub consent: bool,
    /// Fixed prerequisite selector.
    pub tool: Prerequisite,
}
impl Prerequisite {
    fn destination(self) -> Option<PathBuf> {
        match self {
            | Self::Chromium => BaseDirs::new().map(|dirs| dirs.cache_dir().join("acorn").join("chromiumoxide")),
            | Self::Vale => ProjectDirs::from("org", "ornl", "acorn").map(|dirs| dirs.cache_dir().join("vale")),
        }
    }
    fn name(self) -> &'static str {
        match self {
            | Self::Chromium => "chromium",
            | Self::Vale => "vale",
        }
    }
}
impl PrerequisiteRequest {
    /// Require explicit consent before any acquisition.
    pub fn validate(&self) -> Result<(), String> {
        if self.action == Action::Install && !self.consent {
            Err("Confirm the prerequisite download and cache destination before installing".into())
        } else {
            Ok(())
        }
    }
}
/// Resolve only the CLI-pinned cached Chromium executable without downloading it.
pub fn renderer_path(companion: &Path, digest: &str, cancellation: CancellationToken) -> Option<PathBuf> {
    let request = PrerequisiteRequest {
        action: Action::Inspect,
        consent: false,
        tool: Prerequisite::Chromium,
    };
    resolve(companion, digest, &request, cancellation)
        .ok()
        .map(PathBuf::from)
        .filter(|path| path.is_absolute() && path.is_file() && Prerequisite::Chromium.destination().is_some_and(|root| path.starts_with(root)))
}
fn resolve(companion: &Path, digest: &str, request: &PrerequisiteRequest, cancellation: CancellationToken) -> Result<String, String> {
    request.validate().and_then(|()| verify(companion, digest, cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-prerequisite").map_err(|_| "Cannot create prerequisite workspace".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join(".env"), "").and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                    .map_err(|_| "Cannot isolate prerequisite configuration".to_string())
            }).and_then(|()| {
                let base = command(companion, None).args(["--no-local-database", "--no-clear-cache", "--quiet"]).current_dir(directory.path());
                let base = if request.action == Action::Inspect { base.arg("--offline") } else { base };
                let options = ExecutionOptions::new().with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                    .with_timeout(Duration::from_secs(if request.action == Action::Inspect { 20 } else { 600 }));
                base.arg("download").arg(request.tool.name()).checked_execute(&options)
                    .map_err(|_| "Prerequisite operation failed, timed out or was cancelled. Inspect again before retrying; partial files may remain in the CLI-managed cache.".to_string())
                    .and_then(|output| {
                        if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                            Err("Prerequisite response exceeds its limit".into())
                        } else {
                            core::str::from_utf8(output.stdout().bytes()).map(|text| text.trim().to_string()).map_err(|_| "Invalid prerequisite response".into())
                        }
                    })
            })
        })
    })
}
/// Inspect or acquire a named prerequisite, returning display metadata without path authority.
pub fn run(companion: &Path, digest: &str, request: &PrerequisiteRequest, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|()| {
        request.tool.destination().ok_or_else(|| "Cannot resolve prerequisite cache destination".to_string()).and_then(|destination| {
            let result = resolve(companion, digest, request, cancellation);
            match (request.action, result) {
                | (_, Ok(_)) => Ok(json!({"tool":request.tool.name(),"available":true,"destination":destination.display().to_string(),"message":"The companion resolved this prerequisite."})),
                | (Action::Inspect, Err(message)) => Ok(json!({"tool":request.tool.name(),"available":false,"destination":destination.display().to_string(),"message":message})),
                | (Action::Install, Err(message)) => Err(message),
            }
        })
    })
}
