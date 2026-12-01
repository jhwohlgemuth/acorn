//! Native-path callback review through a pinned companion, without callback URL exposure.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use alloc::collections::BTreeSet;
use core::time::Duration;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};
use url::Url;

/// Native-retained source paths and redacted callback review.
pub struct Prepared {
    config: PathBuf,
    database: PathBuf,
    review: Value,
}
impl AsRef<Value> for Prepared {
    /// Redacted review metadata safe for the desktop page.
    fn as_ref(&self) -> &Value {
        &self.review
    }
}
impl Prepared {
    /// Inspect an existing configuration/database without polling, claiming or sending callbacks.
    pub fn preview(
        companion: &Path,
        digest: &str,
        config: &Path,
        database: &Path,
        url: &str,
        cancellation: CancellationToken,
    ) -> Result<Self, String> {
        selected(config, Some(256 * 1024))
            .and_then(|config| selected(database, None).map(|database| (config, database)))
            .and_then(|(config, database)| {
                run(companion, digest, (&config, &database), url, None, false, cancellation).map(|review| Self { config, database, review })
            })
    }
    /// Deliver only distinct IDs present in this retained review; stop after the first failure.
    pub fn send(&self, companion: &Path, digest: &str, url: &str, ids: &[String], cancellation: CancellationToken) -> Result<Value, String> {
        let records = self.review.pointer("/plan/records").and_then(Value::as_array);

        let invalid_delivery_selection = ids.is_empty()
            || ids.len() > 64
            || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
            || !ids.iter().all(|id| {
                records.is_some_and(|rows| {
                    rows.iter()
                        .any(|row| row.pointer("/snapshot/key").and_then(Value::as_str) == Some(id.as_str()))
                })
            });
        if invalid_delivery_selection {
            Err("Select distinct callbacks from this exact review".into())
        } else {
            run(
                companion,
                digest,
                (&self.config, &self.database),
                url,
                Some((&self.review, ids)),
                false,
                cancellation,
            )
            .or_else(|failure| {
                run(
                    companion,
                    digest,
                    (&self.config, &self.database),
                    url,
                    Some((&self.review, ids)),
                    true,
                    CancellationToken::new(),
                )
                .map(|mut outcomes| {
                    if let Some(fields) = outcomes.as_object_mut() {
                        fields.insert("interrupted".into(), Value::Bool(true));
                        fields.insert("message".into(), Value::String(failure.clone()));
                    }
                    outcomes
                })
                .map_err(|_| failure)
            })
        }
    }
}
fn run(
    companion: &Path,
    digest: &str,
    paths: (&Path, &Path),
    url: &str,
    review: Option<(&Value, &[String])>,
    receipts_only: bool,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    verify(companion,digest,cancellation.clone()).and_then(|_|TempDir::create("acorn-callback-review").map_err(|_|"Cannot isolate callback review".to_string()))
        .and_then(|directory| {
            private_directory(directory.path()).and_then(|()|fs::write(directory.path().join(".env"),"")
                .and_then(|()|fs::write(directory.path().join(".acorn.json"),"{}"))
                .map_err(|_|"Cannot isolate callback settings".to_string()))
                .and_then(|()| {
                    let base=command(companion,None).current_dir(directory.path()).env("NO_COLOR","1")
                        .env("ACORN_DATABASE_PATH",paths.1).env("ACORN_REVIEW_CALLBACK_URL",url)
                        .args(["--quiet","--no-clear-cache"]);
                    let base=if receipts_only {base.arg("--offline")}else{base};
                    match review {
                        | None=>Ok(base.args(["--offline","intake","deliver","--config"]).arg(paths.0).arg("--preview")),
                        | Some((review,ids))=> {
                            let sha256=review.get("sha256").and_then(Value::as_str).ok_or_else(||"Callback preview has no digest".to_string());
                            sha256.and_then(|sha256|serde_json::to_vec(review).map_err(|_|"Cannot encode retained callback review".to_string()).map(|bytes|(sha256,bytes)))
                                .and_then(|(sha256,bytes)| {
                                    let path=directory.path().join("review.json");
                                    fs::write(&path,bytes).map_err(|_|"Cannot stage retained callback review".to_string())
                                        .map(|()|ids.iter().fold(base.args(["intake","deliver","--config"]).arg(paths.0).arg("--review").arg(path).args(["--sha256",sha256,if receipts_only {"--receipts"} else {"--yes"}]),|command,id|command.arg("--callback-id").arg(id)))
                                })
                        }
                    }
                }).and_then(|command|command.checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(if receipts_only {15}else{120}))
                    .with_capture_limits(CaptureLimits::new(Some(1024*1024),Some(16384))))
                    .map_err(|_|"Callback operation failed, expired or was cancelled. Completed POSTs cannot be undone; inspect the durable queue before retrying.".to_string()))
                .and_then(|output| {
                    if output.stdout().truncated_bytes()>0 || output.stdout().truncated_lines()>0 {Err("Callback review exceeds its output limit".into())}
                    else{core::str::from_utf8(output.stdout().bytes()).map_err(|_|"Invalid callback response".to_string())
                        .and_then(|text|eserde::json::from_str::<Value>(text).map_err(|_|"Invalid callback review response".to_string()))}
                })
        })
}
fn selected(path: &Path, limit: Option<u64>) -> Result<PathBuf, String> {
    fs::symlink_metadata(path)
        .map_err(|_| "Selected callback file is unavailable".to_string())
        .and_then(|metadata| {
            if metadata.file_type().is_file() && limit.is_none_or(|limit| metadata.len() <= limit) {
                path.canonicalize().map_err(|_| "Cannot resolve selected callback file".to_string())
            } else {
                Err("Choose regular existing files; configuration must be at most 256 KiB".into())
            }
        })
}
/// Validate a protected callback URL against its exact credential origin before starting a process.
pub fn validate_url(url: &str, origin: &str) -> Result<(), String> {
    Url::parse(url)
        .map_err(|_| "Protected callback URL is invalid".to_string())
        .and_then(|url| {
            let valid_callback_origin = url.scheme() == "https"
                && url.origin().ascii_serialization() == origin
                && url.username().is_empty()
                && url.password().is_none()
                && url.fragment().is_none();
            if valid_callback_origin {
                Ok(())
            } else {
                Err("Protected callback URL must match the displayed HTTPS origin without userinfo or a fragment".into())
            }
        })
}

#[cfg(test)]
mod tests;
