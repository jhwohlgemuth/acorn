//! Offline ACRE formatting of an isolated copy through the pinned companion.
use super::super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::MimeType;
use acorn_schema::validation::Validate;
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Selected configuration bytes and their explicit representation.
#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Immutable configuration text; never an active application configuration.
    #[validate(length(min = 1, max = 262144, unit = "bytes"))]
    pub content: String,
    /// JSON, JSONC, YAML or RON source syntax.
    pub format: MimeType,
}
impl Request {
    /// Check the existing snapshot bound and closed syntax choices before staging.
    pub fn validate(&self) -> Result<(), String> {
        if Validate::validate(self).is_err() || self.content.len() > 256 * 1024 {
            Err("Choose configuration text of 1 byte to 256 KiB".into())
        } else if !matches!(self.format, MimeType::Json | MimeType::Jsonc | MimeType::Yaml | MimeType::Ron) {
            Err("ACRE formatting supports JSON, JSONC, YAML and RON".into())
        } else {
            Ok(())
        }
    }
}
/// Return a formatted copy without activating configuration, resolving providers or writing an original.
pub fn run(companion: &Path, digest: &str, request: &Request, cancellation: CancellationToken) -> Result<Value, String> {
    request
        .validate()
        .and_then(|()| verify(companion, digest, cancellation.clone()))
        .and_then(|_| TempDir::create("acorn-configuration").map_err(|_| "Cannot isolate configuration preview".to_string()))
        .and_then(|directory| {
            let source = directory.path().join(format!("input.{}", request.format.file_type()));
            private_directory(directory.path())
                .and_then(|()| {
                    fs::write(directory.path().join(".env"), "")
                        .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                        .and_then(|()| fs::write(&source, &request.content))
                        .map_err(|_| "Cannot stage configuration preview".to_string())
                })
                .and_then(|()| {
                    command(companion, None)
                        .args(["--quiet", "--offline", "--no-local-database", "--no-clear-cache", "format"])
                        .arg(&source)
                        .args(["--standard", "acre", "--no-color"])
                        .current_dir(directory.path())
                        .env("NO_COLOR", "1")
                        .checked_execute(
                            &ExecutionOptions::new()
                                .with_cancellation(cancellation)
                                .with_timeout(Duration::from_secs(120))
                                .with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(4096))),
                        )
                        .map_err(|_| {
                            "Configuration formatting failed, timed out or was cancelled. Check the ACRE syntax and required fields.".to_string()
                        })
                })
                .and_then(|_| {
                    read_text_bounded(&source, 256 * 1024)
                        .map_err(|_| "Formatted configuration is unavailable or exceeds 256 KiB".to_string())
                        .map(|content| json!({"changed": content != request.content, "content": content, "format": request.format.file_type()}))
                })
        })
}

#[cfg(test)]
mod tests;
