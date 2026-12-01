//! Scoped remote intake review export through the existing admitted-submission contract.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use core::time::Duration;
use data_encoding::HEXLOWER;
use ring::digest::{digest as sha256, SHA256};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};
use url::{Host, Url};

/// User-selected remote review identity; paths and credentials stay native.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Canonical HTTPS GitLab origin containing the admitted project.
    pub origin: String,
    /// Protected GitLab credential profile for this origin.
    pub profile: String,
    /// Exact submission UUID recorded in the selected operation database.
    pub submission_id: String,
}
/// Immutable GitLab JSONL source selected for local review staging.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StageRequest {
    /// Repository-relative JSONL file path.
    pub file: String,
    /// Canonical HTTPS GitLab origin.
    pub origin: String,
    /// Scoped GitLab credential profile.
    pub profile: String,
    /// Exact namespace/project path.
    pub project: String,
    /// Immutable 40- or 64-character hexadecimal commit.
    pub revision: String,
}
impl Request {
    /// Validate the target before opening files or requesting credentials.
    pub fn validate(&self) -> Result<String, String> {
        let uuid = self.submission_id.as_bytes();
        let valid_uuid = uuid.len() == 36
            && uuid.iter().enumerate().all(|(i, byte)| {
                if matches!(i, 8 | 13 | 18 | 23) {
                    *byte == b'-'
                } else {
                    byte.is_ascii_hexdigit()
                }
            });
        if !valid_uuid {
            Err("Enter a submission UUID".into())
        } else {
            scope(&self.origin, &self.profile)
        }
    }
}
impl StageRequest {
    /// Validate the closed source and return its exact GitLab origin and file URL.
    pub fn validate(&self) -> Result<(String, String), String> {
        let path = |text: &str| {
            !text.is_empty()
                && text.len() <= 1024
                && text.split('/').all(|part| {
                    !part.is_empty()
                        && !matches!(part, "." | ".." | "-")
                        && part
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
                })
        };
        scope(&self.origin, &self.profile).and_then(|domain| {
            let invalid_remote_source = !path(&self.project)
                || !self.project.contains('/')
                || !path(&self.file)
                || !matches!(self.revision.len(), 40 | 64)
                || !self.revision.bytes().all(|byte| byte.is_ascii_hexdigit());
            if invalid_remote_source {
                Err("Use namespace/project, a relative JSONL path and a full immutable commit SHA".into())
            } else {
                Ok((domain, format!("{}/{}/-/raw/{}/{}", self.origin, self.project, self.revision, self.file)))
            }
        })
    }
}
fn bounded_text(path: &Path, limit: usize) -> Result<String, String> {
    selected_file(path, Some(limit as u64))
        .and_then(|path| File::open(path).map_err(|_| "Cannot read exported review".to_string()))
        .and_then(|file| {
            let mut text = String::new();
            file.take((limit as u64).saturating_add(1))
                .read_to_string(&mut text)
                .map_err(|_| "Review output is not UTF-8".to_string())
                .and_then(|_| {
                    if text.len() <= limit {
                        Ok(text)
                    } else {
                        Err("Review output exceeds its limit".into())
                    }
                })
        })
}
/// Validate a reviewed capture's exact HTTPS origin and return its GitLab domain.
pub fn capture_domain(origin: &str) -> Result<String, String> {
    if origin.len() > 512 {
        Err("Use a simple credential profile and a canonical HTTPS GitLab origin".into())
    } else {
        Url::parse(origin).map_err(|_| "Invalid GitLab origin".to_string()).and_then(|url| {
            if url.scheme() != "https" || !matches!(url.host(), Some(Host::Domain(_))) || origin != url.origin().ascii_serialization() {
                Err("Use an HTTPS GitLab origin without a path, query, credentials or trailing slash".into())
            } else {
                Ok(url.host_str().unwrap_or_default().to_string() + &url.port().map(|port| format!(":{port}")).unwrap_or_default())
            }
        })
    }
}
/// Retrieve an admitted submission's current branch diff and matching receipt without applying or delivering.
///
/// Opening the selected durable database can initialize its queue schema; the renderer cannot select its path.
pub fn export(
    companion: &Path,
    digest: &str,
    request: &Request,
    config: &Path,
    database: &Path,
    secret: &str,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request.validate().and_then(|domain| selected_file(config, Some(256 * 1024)).and_then(|config| selected_file(database, None).map(|database| (domain, config, database))))
        .and_then(|(domain, config, database)| verify(companion, digest, cancellation.clone())
            .and_then(|_| TempDir::create("acorn-intake-review").map_err(|_| "Cannot isolate review export".to_string()))
            .and_then(|directory| {
                let output = directory.path().join("review.diff");
                private_directory(directory.path()).and_then(|()| fs::write(directory.path().join(".env"), "")
                    .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                    .map_err(|_| "Cannot isolate review settings".to_string()))
                    .and_then(|()| command(companion, None).current_dir(directory.path())
                        .env("ACORN_DATABASE_PATH", &database).env("CI_SERVER_HOST", domain).env("GITLAB_TOKEN", secret)
                        .args(["--quiet", "--no-clear-cache", "intake", "export", "--config"])
                        .arg(&config).arg("--submission-id").arg(&request.submission_id).arg("--output").arg(&output)
                        .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                            .with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(8192))))
                        .map_err(|_| "Review export failed, timed out or was cancelled. Check the original configuration/database, admitted UUID and exact GitLab credential. No apply or callback delivery was requested.".to_string()))
                    .and_then(|_| bounded_text(&output, 1024 * 1024))
                    .and_then(|diff| bounded_text(&directory.path().join("review.diff.receipt.json"), 64 * 1024)
                        .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(|_| "Invalid review receipt".to_string()))
                        .and_then(|receipt| {
                            let checksum = HEXLOWER.encode(sha256(&SHA256, diff.as_bytes()).as_ref());

let mismatched_remote_receipt = receipt.get("diffSha256").and_then(Value::as_str) != Some(checksum.as_str())
                                || !receipt.get("submissionId").and_then(Value::as_str).is_some_and(|id| id.eq_ignore_ascii_case(&request.submission_id));
if mismatched_remote_receipt {
                                Err("Review receipt does not match the exported diff or submission".into())
                            } else { Ok(json!({"source":request,"diff":diff,"receipt":receipt,"configuration":config.file_name().and_then(|s|s.to_str()),
                                "database":database.file_name().and_then(|s|s.to_str()),"effects":"Retrieved the admitted submission's current GitLab branch diff. No branch update, merge, index application or callback delivery was requested. The receipt identifies the exact base/head revisions."})) }

                        }))
            }))
}
fn scope(origin: &str, profile: &str) -> Result<String, String> {
    if profile.is_empty() || profile.len() > 64 || !profile.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')) {
        Err("Use a simple credential profile and a canonical HTTPS GitLab origin".into())
    } else {
        capture_domain(origin)
    }
}
fn selected_file(path: &Path, limit: Option<u64>) -> Result<PathBuf, String> {
    fs::symlink_metadata(path)
        .map_err(|_| "Selected intake file is unavailable".to_string())
        .and_then(|metadata| {
            if metadata.file_type().is_file() && limit.is_none_or(|limit| metadata.len() <= limit) {
                fs::canonicalize(path).map_err(|_| "Cannot resolve selected intake file".to_string())
            } else {
                Err("Select a regular operation database and an ACRE configuration of at most 256 KiB".into())
            }
        })
}
/// Capture the exact remote JSONL source durably and stage it for separate local review/application.
///
/// The native caller must obtain source/network/write consent; no remote mutation or callbacks occur.
pub fn stage(
    companion: &Path,
    digest: &str,
    request: &StageRequest,
    config: &Path,
    secret: &str,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    request.validate().and_then(|(domain, source)| selected_file(config,Some(256*1024)).map(|config|(domain,source,config)))
        .and_then(|(domain,source,config)| verify(companion,digest,cancellation.clone())
            .and_then(|_|TempDir::create("acorn-remote-intake-stage").map_err(|_|"Cannot isolate remote intake staging".to_string()))
            .and_then(|directory| {
                private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"")
                    .and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                    .map_err(|_|"Cannot isolate staging settings".to_string()))
                    .and_then(|()|command(companion,None).current_dir(directory.path()).env("NO_COLOR","1")
                        .env("CI_SERVER_HOST",domain).env("GITLAB_TOKEN",secret)
                        .args(["--no-local-database","--no-clear-cache","intake","stage","--batch","--config"]).arg(&config)
                        .arg("--source").arg(&source)
                        .execute(&ExecutionOptions::new().with_cancellation(cancellation.clone()).with_timeout(Duration::from_secs(120))
                            .with_capture_limits(CaptureLimits::new(Some(1024*1024),Some(16384))))
                        .map_err(|_|"Remote staging failed; captured sources or review records may exist beside the configuration. No indexes were applied.".to_string()))
                    .and_then(|output|{
                        if output.termination()!=ProcessTermination::Exited || output.stdout().truncated_bytes()>0 || output.stdout().truncated_lines()>0 {
                            Err("Remote staging was interrupted or exceeded its output bound. Captured sources or review records may exist; no indexes were applied.".into())
                        } else {core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Invalid staging response".to_string())
                            .and_then(|text|eserde::json::from_str::<Value>(text).map_err(|_|"No batch summary was returned; verify the origin, source commit, credentials and local configuration".to_string()))
                            .and_then(|summary|summary.get("batchId").and_then(Value::as_str).ok_or_else(||"No batch ID was returned".to_string())
                                .and_then(|batch|super::inspect(companion,digest,&config,batch,cancellation)
                                    .map_err(|why|format!("Batch {batch} was staged, but inspection failed: {why}. Keep the ID to inspect again."))
                                    .map(|mut value|{
                                        if let Some(fields)=value.as_object_mut(){
                                            fields.insert("staging".into(),summary.clone());fields.insert("source".into(),json!(request));
                                            fields.insert("effects".into(),json!("Captured the pinned GitLab JSONL source and provenance beside the configuration, staged local review records and inspected the batch. No project indexes, remote branches or callbacks were changed. Keep the captured source and configuration for later application."));
                                        }value
                                    })))
                        }
                    })
            }))
}
