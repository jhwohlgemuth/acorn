//! Reviewed GitLab project-runner provisioning using the existing Docker CLI workflow.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{fs, path::Path};
use url::{Host, Url};

/// Closed project-runner settings; runtime, host paths and executables are fixed natively.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Explicit authorization for the displayed GitLab and Docker changes.
    pub consent: bool,
    /// Runner description used by the CLI's existing duplicate detection.
    pub description: String,
    /// Local container prefix; the created runner identifier is appended by the CLI.
    pub name: String,
    /// Exact HTTPS origin for both the API and its saved credential.
    pub origin: String,
    /// Protected GitLab credential profile.
    pub profile: String,
    /// Numeric GitLab project identifier.
    pub project: u64,
    /// Required tags; untagged jobs are disabled.
    pub tags: Vec<String>,
}
impl Request {
    /// Describe the exact fixed workflow without credentials, network or Docker operations.
    pub fn preview(&self) -> Result<Value, String> {
        self.validate().map(|_| json!({
            "target": {"origin":self.origin,"project":self.project,"profile":self.profile},
            "runner": {"description":self.description,"container_prefix":self.name,"tags":self.tags,"untagged_jobs":false},
            "runtime":"Docker on this computer",
            "configuration_directory":if cfg!(target_os="macos") {"/Users/Shared/gitlab-runner/config"} else {"/srv/gitlab-runner/config"},
            "effects":["Create a GitLab project runner", "Pull the existing CLI's GitLab Runner image if missing", "Start a persistent runner container with Docker socket access", "Register the runner and retain its configuration locally"],
            "rollback":"Failures or cancellation can leave a GitLab runner or container. Inspect both before retrying; no automatic rollback is performed."
        }))
    }
    /// Validate the complete target and return the GitLab authority for the fixed CLI argument.
    pub fn validate(&self) -> Result<String, String> {
        let identifier = |value: &str, maximum: usize| {
            !value.is_empty()
                && value.len() <= maximum
                && value.starts_with(|character: char| character.is_ascii_alphanumeric())
                && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        };

        let invalid_runner_settings = self.project == 0
            || !identifier(&self.name, 40)
            || !identifier(&self.profile, 64)
            || self.description.trim().is_empty()
            || self.description.len() > 128
            || self.description.chars().any(char::is_control)
            || self.tags.is_empty()
            || self.tags.len() > 8
            || self.tags.iter().any(|tag| !identifier(tag, 64));
        if !cfg!(any(target_os = "linux", target_os = "macos")) {
            Err("Desktop runner setup currently supports macOS and Linux".into())
        } else if invalid_runner_settings {
            Err("Provide a project ID, a name and profile using letters/digits/hyphens/underscores, a description (1–128 characters), and 1–8 simple tags".into())
        } else {
            Url::parse(&self.origin)
                .map_err(|_| "Enter an HTTPS GitLab origin".to_string())
                .and_then(|url| {
                    let invalid_runner_origin = url.scheme() != "https"
                        || !matches!(url.host(), Some(Host::Domain(_)))
                        || !url.username().is_empty()
                        || url.password().is_some()
                        || url.path() != "/"
                        || url.query().is_some()
                        || url.fragment().is_some()
                        || self.origin.len() > 512
                        || self.origin.trim_end_matches('/') != url.origin().ascii_serialization();
                    if invalid_runner_origin {
                        Err("Use a canonical HTTPS GitLab origin without credentials, paths, query or fragment".into())
                    } else {
                        Ok(url.origin().ascii_serialization().trim_start_matches("https://").to_string())
                    }
                })
        }
    }
}
/// Provision only the reviewed project runner, using a native-loaded origin-matched GitLab token.
///
/// This starts persistent infrastructure. It must be called only after explicit user consent.
pub fn run(companion: &Path, digest: &str, request: &Request, token: &str, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|domain| {
        if !request.consent { Err("Review and authorize the GitLab and Docker changes".into()) }
        else if token.is_empty() || token.len() > 8192 || token.chars().any(char::is_control) { Err("The scoped GitLab credential is invalid".into()) }
        else { verify(companion, digest, cancellation.clone()).map(|_| domain) }
    }).and_then(|domain| {
        TempDir::create("acorn-runner-setup").map_err(|_| "Cannot isolate runner setup".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| fs::write(directory.path().join(".env"), "")
                .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                .map_err(|_| "Cannot isolate runner configuration".to_string())).and_then(|()| {
                command(companion, None).current_dir(directory.path()).env("GITLAB_TOKEN", token)
                    .args(["--quiet", "--no-local-database", "--no-clear-cache", "create", "runner", "--no-config", "--runtime", "docker", "--repo"])
                    .arg(domain).arg("--project").arg(request.project.to_string()).arg("--description").arg(&request.description)
                    .arg("--name").arg(&request.name).arg("--tags").arg(request.tags.join(","))
                    .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(300))
                        .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048))))
                    .map_err(|_| "Runner setup failed, timed out or was cancelled. Verify Docker readiness, GitLab permissions and target uniqueness. A GitLab runner or container may remain; inspect both before retrying. Diagnostic output is withheld to protect credentials.".to_string())
                    .map(|_| json!({"origin":request.origin,"project":request.project,"message":"The companion confirmed runner creation and registration. Check GitLab and Docker for ongoing health; the runner persists after ACORN closes."}))
            })
        })
    })
}

#[cfg(test)]
mod tests;
