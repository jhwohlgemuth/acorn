//! Native-selected immutable script snapshots for explicitly trusted host automation.
use super::super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use acorn_core::util::constants::app::MAX_EXEC_BYTES;
use core::time::Duration;
use data_encoding::HEXLOWER;
use ring::digest::{digest, SHA256};
use serde_json::{json, Value};
use std::{fs, path::Path};

/// Native-owned source snapshot. This type cannot be deserialized from renderer input.
pub struct Selection {
    content: String,
    digest: String,
    name: String,
}
impl Selection {
    /// Show the exact retained source, its digest and full automation authority.
    pub fn preview(&self) -> Value {
        json!({"name":self.name,"content":self.content,"sha256":self.digest,
            "effects":["Read or write files accessible to your account", "Run native programs, including programs that use the network", "Read the limited process environment"],
            "working_directory":"Private temporary workspace; relative files there are removed after execution",
            "limits":"Two-minute outer deadline and bounded withheld logs. Trusted automation is not a sandbox. Cancellation cannot undo completed effects."})
    }
    /// Capture one explicitly native-selected UTF-8 Rhai file, without executing it.
    pub fn read(path: &Path) -> Result<Self, String> {
        if !path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("rhai")) {
            Err("Select a local .rhai automation script".into())
        } else {
            read_text_bounded(path, MAX_EXEC_BYTES)
                .map_err(|_| "Cannot read selected UTF-8 script (512 KiB maximum)".to_string())
                .and_then(|content| {
                    if content.trim().is_empty() {
                        Err("Selected script is empty".into())
                    } else {
                        Ok(Self {
                            digest: HEXLOWER.encode(digest(&SHA256, content.as_bytes()).as_ref()),
                            content,
                            name: path
                                .file_name()
                                .map(|value| value.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "selected.rhai".into()),
                        })
                    }
                })
        }
    }
    /// Bind execution to the retained source and bounded literal argument list.
    pub fn validate(&self, approved_digest: &str, arguments: &[String], consent: bool) -> Result<(), String> {
        let invalid_automation_arguments = arguments.len() > 16
            || arguments.iter().map(String::len).sum::<usize>() > 16 * 1024
            || arguments.iter().any(|value| value.chars().any(char::is_control));
        if !consent || approved_digest != self.digest {
            Err("Trust and confirm the exact selected script snapshot before running it".into())
        } else if invalid_automation_arguments {
            Err("Use at most 16 literal arguments, totaling at most 16 KiB, without control characters".into())
        } else {
            Ok(())
        }
    }
}
/// Run only the retained native-selected script after a separate native trust confirmation.
///
/// This is intentionally full trusted automation. No renderer-supplied script or executable is accepted.
pub fn run(
    companion: &Path,
    companion_digest: &str,
    selected: &Selection,
    arguments: &[String],
    cancellation: CancellationToken,
) -> Result<Value, String> {
    selected.validate(&selected.digest, arguments, true).and_then(|()| verify(companion, companion_digest, cancellation.clone())).and_then(|_| {
        TempDir::create("acorn-trusted-automation").map_err(|_| "Cannot create automation workspace".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join("selected.rhai"), &selected.content)
                    .and_then(|()| fs::write(directory.path().join(".env"), ""))
                    .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                    .map_err(|_| "Cannot stage selected automation".to_string())
            }).and_then(|()| {
                command(companion, None).current_dir(directory.path())
                    .args(["--offline", "--quiet", "--no-local-database", "--no-clear-cache", "exec", "automation"])
                    .arg(directory.path().join("selected.rhai")).arg("--").args(arguments)
                    .checked_execute(&ExecutionOptions::new().with_cancellation(cancellation).with_timeout(Duration::from_secs(120))
                        .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048))))
                    .map_err(|_| "Trusted automation failed, timed out or was cancelled. Completed file, process or network effects are not undone. Output is withheld because scripts can print private data.".to_string())
                    .map(|_| json!({"sha256":selected.digest,"name":selected.name,"message":"The selected script completed. Its host effects persist; private staging and captured output were discarded."}))
            })
        })
    })
}

#[cfg(test)]
mod tests;
