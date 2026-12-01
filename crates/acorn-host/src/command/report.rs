//! Frozen PDF reports with exact-target review before explicit GitLab publication.
use super::{
    command,
    export::{Artifact, ExportRequest, ExportSource, ExportTarget, MAX_ARTIFACT_BYTES},
    private_directory, verify,
};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::standard::rads::{ReportingWindow, ResearchActivity};
use core::time::Duration;
use serde::Serialize;
use serde_json::Value;
use std::{fs, path::Path};
use url::{Host, Url};

/// Native-owned prepared bytes retained across Save or publication attempts.
pub struct Prepared {
    directory: TempDir,
    request: Request,
    review: Value,
}
/// Selected source and publication identity; native paths and credentials are never accepted.
#[derive(Clone, Debug, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Exact user-supplied source commit recorded in the ledger.
    pub commit: String,
    /// Selected JSON activity snapshot.
    pub content: String,
    /// Inclusive RFC3339 lower bound, or full history.
    pub from: Option<String>,
    /// GitLab job identifier supplied by the user.
    pub job_id: u64,
    /// Canonical HTTPS GitLab origin.
    pub origin: String,
    /// Immutable generic-package name.
    pub package: String,
    /// GitLab pipeline identifier supplied by the user.
    pub pipeline_id: u64,
    /// Protected credential profile.
    pub profile: String,
    /// Numeric destination GitLab project.
    pub project: u64,
    /// Stable reporting project identifier.
    pub project_id: String,
    /// Exclusive RFC3339 upper bound.
    pub through: String,
}
impl AsRef<Value> for Prepared {
    /// Immutable review metadata; PDF bytes stay native until Save.
    fn as_ref(&self) -> &Value {
        &self.review
    }
}
impl Prepared {
    /// Copy the frozen PDF for a native user-selected destination.
    pub fn pdf(&self) -> Result<Vec<u8>, String> {
        fs::read(self.directory.path().join("report.pdf"))
            .map_err(|_| "No PDF is retained for this preparation (no-change reports have a manifest only)".to_string())
            .and_then(|bytes| {
                if bytes.len() <= MAX_ARTIFACT_BYTES {
                    Ok(bytes)
                } else {
                    Err("Prepared PDF exceeds 16 MiB".into())
                }
            })
    }
    /// Build and retain one offline PDF and its source-bound publication review.
    pub fn prepare(
        companion: &Path,
        digest: &str,
        renderer: Option<&Path>,
        request: Request,
        cancellation: CancellationToken,
    ) -> Result<Self, String> {
        request
            .validate()
            .and_then(|_| request.updates())
            .and_then(|updates| {
                if updates.entries.is_empty() {
                    Ok(None)
                } else {
                    let export = ExportRequest {
                        schema: None,
                        content: String::new(),
                        folder: false,
                        image: None,
                        format: MimeType::Pdf,
                        source_format: MimeType::Json,
                        target: ExportTarget::Updates,
                        since: request.from.clone(),
                        through: Some(request.through.clone()),
                        full_timestamp: true,
                        show_aspect_labels: false,
                        show_aspect_scores: false,
                        sources: vec![ExportSource {
                            content: request.content.clone(),
                            image: None,
                        }],
                    };
                    Artifact::prepare(companion, digest, renderer, None, &export, cancellation.clone()).map(Some)
                }
            })
            .and_then(|artifact| {
                if artifact.as_ref().is_none_or(|artifact| artifact.bytes.len() <= 8 * 1024 * 1024) {
                    Ok(artifact)
                } else {
                    Err("Prepared report exceeds the 8 MiB publication limit".into())
                }
            })
            .and_then(|artifact| {
                TempDir::create("acorn-reviewed-report")
                    .map_err(|_| "Cannot retain report workspace".to_string())
                    .and_then(|directory| {
                        private_directory(directory.path())
                            .and_then(|()| serde_json::to_vec(&request).map_err(|_| "Cannot encode report identity".to_string()))
                            .and_then(|bytes| {
                                fs::write(directory.path().join("request.json"), bytes)
                                    .and_then(|()| match artifact {
                                        | Some(artifact) => fs::write(directory.path().join("report.pdf"), artifact.bytes),
                                        | None => Ok(()),
                                    })
                                    .and_then(|()| fs::write(directory.path().join(".env"), ""))
                                    .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                                    .map_err(|_| "Cannot retain report bytes".to_string())
                            })
                            .and_then(|()| execute(companion, digest, directory.path(), None, None, cancellation))
                            .map(|review| Self { directory, request, review })
                    })
            })
    }
    /// Publish the retained bytes only after an exact review digest and explicit consent.
    pub fn publish(
        &self,
        companion: &Path,
        digest: &str,
        reviewed: &str,
        secret: &str,
        consent: bool,
        cancellation: CancellationToken,
    ) -> Result<Value, String> {
        if !consent || self.review.get("sha256").and_then(Value::as_str) != Some(reviewed) {
            Err("Review and authorize this exact prepared report before publishing".into())
        } else {
            execute(companion, digest, self.directory.path(), Some(reviewed), Some(secret), cancellation)
        }
    }
    /// Source-bound credential scope retained natively during preparation.
    pub fn request(&self) -> &Request {
        &self.request
    }
}
impl Request {
    /// Resolve the selected activity's exact reporting window without host I/O.
    pub fn updates(&self) -> Result<acorn_schema::standard::rads::LogbookUpdates, String> {
        ReportingWindow::new(self.from.as_deref(), &self.through)
            .map_err(|_| "Use a valid increasing RFC3339 reporting window".to_string())
            .and_then(|window| {
                eserde::json::from_str::<ResearchActivity>(&self.content)
                    .map_err(|_| "Select a valid JSON research activity".to_string())
                    .and_then(|activity| activity.updates_within(&window).map_err(|_| "Cannot select report entries".to_string()))
            })
    }
    /// Validate bounded content, exact target and reporting window without effects.
    pub fn validate(&self) -> Result<String, String> {
        let name = |value: &str| {
            !value.is_empty()
                && value.len() <= 64
                && value.starts_with(|c: char| c.is_ascii_alphanumeric())
                && value.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
        };

        let invalid_report_request = self.origin.len() > 512
            || self.content.is_empty()
            || self.content.len() > 256 * 1024
            || self.commit.len() != 40
            || !self.commit.bytes().all(|c| c.is_ascii_hexdigit())
            || self.job_id == 0
            || self.pipeline_id == 0
            || self.project == 0
            || !name(&self.package)
            || !name(&self.profile)
            || !name(&self.project_id)
            || self.through.len() > 64
            || self.from.as_ref().is_some_and(|value| value.len() > 64);
        if invalid_report_request {
            Err("Use bounded JSON content, a full source commit, positive project/pipeline/job IDs and simple package/project/profile names".into())
        } else {
            Url::parse(&self.origin)
                .map_err(|_| "Enter a canonical HTTPS GitLab origin".to_string())
                .and_then(|url| {
                    if url.scheme() != "https" || !matches!(url.host(), Some(Host::Domain(_))) || self.origin != url.origin().ascii_serialization() {
                        Err("Use a canonical HTTPS GitLab origin without a path, trailing slash, credentials or query".into())
                    } else {
                        Ok(url.host_str().unwrap_or_default().to_string() + &url.port().map(|port| format!(":{port}")).unwrap_or_default())
                    }
                })
                .and_then(|domain| self.updates().map(|_| domain))
        }
    }
}
fn execute(
    companion: &Path,
    digest: &str,
    directory: &Path,
    reviewed: Option<&str>,
    secret: Option<&str>,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    verify(companion,digest,cancellation.clone()).and_then(|_| {
        let base=command(companion,None).current_dir(directory).args(["--quiet","--no-local-database","--no-clear-cache"]);
        let base=if reviewed.is_none(){base.arg("--offline")}else{base};
        let base=base.args(["report","--prepared"]).arg(directory);
        let invocation=match (reviewed,secret){
            (Some(sha),Some(token))=>base.arg("--reviewed-digest").arg(sha).env("GITLAB_TOKEN",token),
            _=>base.arg("--dry-run"),
        };
        invocation.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
            .with_capture_limits(CaptureLimits::new(Some(256*1024),Some(8192))))
            .map_err(|_|"Report operation failed, timed out or was cancelled. A publication may be partial; retain this preview and inspect the package before retrying.".to_string())
            .and_then(|output|if output.stdout().truncated_bytes()>0 || output.stdout().truncated_lines()>0 {Err("Report review exceeds its output limit".into())}
                else {serde_json::from_slice(output.stdout().bytes()).map_err(|_|"Companion returned an invalid report receipt".into())})
    })
}
