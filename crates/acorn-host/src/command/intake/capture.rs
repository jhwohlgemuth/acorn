//! Private retained remote intake captures through the verified companion.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use alloc::collections::BTreeSet;
use core::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

/// Native source paths and private captured payload authority.
pub struct Prepared {
    config: PathBuf,
    database: PathBuf,
    directory: TempDir,
    source: Source,
    review: Value,
    captured: bool,
}
/// Credential-free identity displayed before network consent.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Exact HTTPS GitLab origin.
    pub origin: String,
    /// JSONL inbox or project notes.
    pub kind: String,
    /// GitLab note after date.
    pub after: String,
    /// GitLab note before date.
    pub before: String,
}
impl Prepared {
    /// Admit an exact retained selection; recover the private receipt journal after interruption.
    pub fn admit(self, companion: &Path, digest: &str, ids: &[String], cancellation: CancellationToken) -> Result<Value, String> {
        let records = self.review.get("records").and_then(Value::as_array);

        let invalid_capture_selection = !self.captured
            || ids.is_empty()
            || ids.len() > 500
            || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
            || !ids.iter().all(|id| {
                records.is_some_and(|records| {
                    records.iter().any(|record| {
                        record.get("id").and_then(Value::as_str) == Some(id) && record.get("disabled_reason").is_some_and(Value::is_null)
                    })
                })
            });
        if invalid_capture_selection {
            Err("Select distinct eligible items from this exact capture".into())
        } else {
            self.run(companion,digest,"admit",None,ids,cancellation).or_else(|_|read_value(&self.directory.path().join("receipts.json")).map(|mut value| {
                if let Some(fields)=value.as_object_mut() {fields.insert("interrupted".into(),json!(true)); fields.insert("message".into(),json!("Admission interrupted. Completed admissions remain queued. Uncertain items require queue inspection before retrying."));}value
            }))
        }
    }
    /// Fetch the previously inspected source into a retained private capture, without queue writes.
    pub fn capture(&mut self, companion: &Path, digest: &str, secret: &str, cancellation: CancellationToken) -> Result<Value, String> {
        if self.captured {
            Err("Select the source again before replacing a capture".into())
        } else {
            self.run(companion, digest, "capture", Some(secret), &[], cancellation).map(|review| {
                self.review = review;
                self.captured = true;
                self.view()
            })
        }
    }
    fn run(
        &self,
        companion: &Path,
        digest: &str,
        action: &str,
        secret: Option<&str>,
        ids: &[String],
        cancellation: CancellationToken,
    ) -> Result<Value, String> {
        verify(companion, digest, cancellation.clone()).and_then(|_| {
            let command = command(companion, None)
                .current_dir(self.directory.path())
                .env("ACORN_DATABASE_PATH", &self.database)
                .args(["--quiet", "--no-clear-cache"]);
            let command = if action == "capture" {
                command.env("GITLAB_TOKEN", secret.unwrap_or_default())
            } else {
                command.arg("--offline")
            };
            let command = command.args(["intake", "review", action, "--config"]).arg(&self.config);
            let command = if action == "admit" {
                ids.iter().fold(
                    command
                        .arg("--review")
                        .arg(self.directory.path().join("capture.json"))
                        .args([
                            "--sha256",
                            self.review.get("sha256").and_then(Value::as_str).unwrap_or_default(),
                            "--yes",
                            "--receipts",
                        ])
                        .arg(self.directory.path().join("receipts.json")),
                    |command, id| command.arg("--item-id").arg(id),
                )
            } else {
                let command = command.args([
                    "--origin",
                    &self.source.origin,
                    "--kind",
                    &self.source.kind,
                    "--after",
                    &self.source.after,
                    "--before",
                    &self.source.before,
                ]);
                if action == "capture" {
                    command
                        .args([
                            "--binding",
                            self.review.get("binding").and_then(Value::as_str).unwrap_or_default(),
                            "--yes",
                            "--output",
                        ])
                        .arg(self.directory.path().join("capture.json"))
                } else {
                    command
                }
            };
            command
                .checked_execute(
                    &ExecutionOptions::new()
                        .with_cancellation(cancellation)
                        .with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(1024 * 1024), Some(16384))),
                )
                .map_err(|_| "Intake operation failed, expired or was cancelled; select and inspect the source again".to_string())
                .and_then(|output| {
                    if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                        Err("Capture metadata exceeds its output limit".into())
                    } else {
                        core::str::from_utf8(output.stdout().bytes())
                            .map_err(|_| "Invalid capture response".to_string())
                            .and_then(|text| eserde::json::from_str(text).map_err(|_| "Invalid capture response".into()))
                    }
                })
        })
    }
    /// Inspect selected files and configured sources offline without queue access.
    pub fn select(
        companion: &Path,
        digest: &str,
        config: &Path,
        database: &Path,
        source: Source,
        cancellation: CancellationToken,
    ) -> Result<Self, String> {
        super::remote::capture_domain(&source.origin)
            .and_then(|_| selected(config, Some(256 * 1024)))
            .and_then(|config| selected(database, None).map(|database| (config, database)))
            .and_then(|(config, database)| {
                TempDir::create("acorn-intake-capture")
                    .map_err(|_| "Cannot isolate remote intake".to_string())
                    .map(|directory| (config, database, directory))
            })
            .and_then(|(config, database, directory)| {
                private_directory(directory.path())
                    .and_then(|()| {
                        fs::write(directory.path().join(".env"), "")
                            .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                            .map_err(|_| "Cannot isolate capture settings".to_string())
                    })
                    .map(|()| Self {
                        config,
                        database,
                        directory,
                        source,
                        review: Value::Null,
                        captured: false,
                    })
            })
            .and_then(|mut prepared| {
                prepared.run(companion, digest, "sources", None, &[], cancellation).map(|review| {
                    prepared.review = review;
                    prepared
                })
            })
    }
    /// Redacted source metadata or captured item identities; never original payloads.
    pub fn view(&self) -> Value {
        json!({"captured":self.captured,"review":self.review})
    }
}
fn read_value(path: &Path) -> Result<Value, String> {
    File::open(path)
        .map_err(|_| "No admission receipts available; inspect the queue before retrying".to_string())
        .and_then(|file| {
            let mut text = String::new();
            file.take(4 * 1024 * 1024 + 1)
                .read_to_string(&mut text)
                .map_err(|_| "Cannot read admission receipts".to_string())
                .and_then(|_| {
                    if text.len() > 4 * 1024 * 1024 {
                        Err("Receipt journal exceeds its limit".into())
                    } else {
                        eserde::json::from_str(&text).map_err(|_| "Receipt journal incomplete; inspect the queue before retrying".into())
                    }
                })
        })
}
fn selected(path: &Path, limit: Option<u64>) -> Result<PathBuf, String> {
    fs::symlink_metadata(path)
        .map_err(|_| "Selected intake file unavailable".to_string())
        .and_then(|metadata| {
            if metadata.file_type().is_file() && limit.is_none_or(|limit| metadata.len() <= limit) {
                path.canonicalize().map_err(|_| "Cannot resolve selected intake file".into())
            } else {
                Err("Choose regular existing files; configuration must be at most 256 KiB".into())
            }
        })
}

#[cfg(test)]
mod tests;
