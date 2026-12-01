//! Explicit pinned-revision public GGUF metadata preview and catalog import.
use super::super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// A single public Hugging Face repository at an immutable source revision.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Public namespace/repository identifier; direct URLs and fallback discovery are excluded.
    pub repository: String,
    /// Exact 40-character lowercase Git commit SHA.
    pub revision: String,
}
impl Request {
    /// Validate the closed source before contacting the registry or writing catalog metadata.
    pub fn validate(&self) -> Result<(), String> {
        let parts = self.repository.split('/').collect::<Vec<_>>();

        let invalid_model_repository = parts.len() != 2
            || parts.iter().any(|part| {
                part.is_empty()
                    || part.len() > 96
                    || !part.starts_with(|value: char| value.is_ascii_alphanumeric())
                    || !part
                        .bytes()
                        .all(|value| value.is_ascii_alphanumeric() || matches!(value, b'-' | b'_' | b'.'))
                    || part.contains("..")
            });
        let invalid_model_revision = self.revision.len() != 40
            || !self
                .revision
                .bytes()
                .all(|value| value.is_ascii_digit() || (b'a'..=b'f').contains(&value));
        if invalid_model_repository {
            Err("Use an exact public Hugging Face namespace/repository identifier".into())
        } else if self.repository.to_ascii_lowercase().contains("needle") {
            Err("Needle-related model operations are deferred".into())
        } else if invalid_model_revision {
            Err("Provide the exact 40-character lowercase source commit SHA".into())
        } else {
            Ok(())
        }
    }
}
fn catalog() -> Result<PathBuf, String> {
    ProjectDirs::from("org", "ornl", "acorn")
        .map(|directories| directories.cache_dir().join("database/acorn.db"))
        .ok_or_else(|| "Cannot determine the native ACORN catalog location".into())
}
/// Resolve metadata or explicitly import it into the fixed local catalog; no model weights are fetched.
///
/// The native boundary must retain a successful preview and require separate confirmation before `import`.
pub fn run(companion: &Path, digest: &str, request: &Request, import: bool, consent: bool, cancellation: CancellationToken) -> Result<Value, String> {
    request.validate().and_then(|()| {
        if consent { verify(companion, digest, cancellation.clone()).map(|_| ()) }
        else { Err("Authorize registry metadata access and, for import, the reviewed catalog change".into()) }
    }).and_then(|()| catalog()).and_then(|catalog| {
        TempDir::create("acorn-model-metadata").map_err(|_| "Cannot create metadata workspace".to_string()).and_then(|directory| {
            let config = directory.path().join(".acorn.json");
            let content = json!({"models":[{"name":request.repository,"source":{"provider":"huggingface","location":format!("https://huggingface.co/{}",request.repository)},"revision":request.revision}]});
            private_directory(directory.path()).and_then(|()| fs::write(&config,content.to_string())
                .and_then(|()|fs::write(directory.path().join(".env"),""))
                .map_err(|_|"Cannot isolate metadata settings".to_string())).and_then(|()| {
                let base = command(companion,None).current_dir(directory.path()).args(["--quiet","--no-clear-cache"]);
                let operation = if import {
                    base.args(["--database-backend","sqlite","--database-path"]).arg(&catalog).args(["import","model"])
                } else { base.args(["--no-local-database","download","model","--dry-run","--raw","--format","json"]) };
                operation.arg("--config").arg(&config).arg("--no-fallback")
                    .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(512*1024),Some(8192))))
                    .map_err(|_| "Model metadata request failed, timed out or was cancelled. Verify the public GGUF repository and exact commit. Imports may have written catalog entries before cancellation; no weights or client settings were requested.".to_string())
                    .and_then(|output| {
                        if import { Ok(json!({"source":request,"catalog":catalog,"message":"Model metadata imported into the ACORN catalog. No weights were downloaded and no inference was started."})) }
                        else if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                            Err("Model metadata preview exceeds 512 KiB or 8192 lines".into())
                        } else {
                            serde_json::from_slice::<Vec<Value>>(output.stdout().bytes()).map_err(|_| "The companion returned an invalid metadata preview".to_string())
                                .and_then(|models| if models.is_empty(){Err("The repository produced no model metadata".into())}else{
                                    Ok(json!({"source":request,"catalog":catalog,"models":models,"effects":"Import creates or updates GGUF metadata in this catalog. It does not download weights, start inference or synchronize clients."}))
                                })
                        }
                    })
            })
        })
    })
}
