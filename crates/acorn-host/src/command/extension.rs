//! Explicit source review and restricted Rhai evaluation through the pinned companion.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use acorn_core::util::{constants::app::MAX_EXEC_BYTES, MimeType};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{fs, path::Path};

pub mod automation;
/// Native-selected manifest effects with separate evaluation and write consent.
pub mod effects;

/// Closed script operations; automation and host capabilities are not accepted.
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ExtensionRequest {
    /// Evaluate reviewed source against a bounded text snapshot in the restricted engine.
    Check {
        /// Reviewed Rhai source.
        script: String,
        /// Selected input text.
        input: String,
        /// Explicit confirmation of this script and input snapshot.
        consent: bool,
    },
    /// Compile and inspect source without evaluation.
    CheckSafe {
        /// Selected Rhai source.
        script: String,
    },
    /// Evaluate a digest-authorized check hook with no external or mutation capabilities.
    HookCheck {
        /// Explicit confirmation of the script, manifest and input snapshot.
        consent: bool,
        /// Selected input text.
        input: String,
        /// Allowlisted input serialization.
        input_format: MimeType,
        /// JSON deployment manifest snapshot.
        manifest: String,
        /// Reviewed Rhai source.
        script: String,
    },
    /// Parse and validate a supplied deployment manifest without authorizing or evaluating scripts.
    ManifestCheck {
        /// Selected manifest snapshot.
        manifest: String,
        /// Allowlisted manifest serialization.
        format: MimeType,
    },
}
impl ExtensionRequest {
    fn source(&self) -> &str {
        match self {
            | Self::Check { script, .. } | Self::CheckSafe { script } | Self::HookCheck { script, .. } => script,
            | Self::ManifestCheck { manifest, .. } => manifest,
        }
    }
    /// Enforce source/input limits and explicit evaluation consent.
    pub fn validate(&self) -> Result<(), String> {
        if self.source().trim().is_empty() || self.source().len() > MAX_EXEC_BYTES {
            Err("Select nonempty script or manifest content of at most 512 KiB".into())
        } else {
            match self {
                | Self::Check { consent: false, .. } | Self::HookCheck { consent: false, .. } => {
                    Err("Confirm evaluation of the displayed script and selected input".into())
                }
                | Self::Check { input, .. } | Self::HookCheck { input, .. } if input.len() > 2 * 1024 * 1024 => {
                    Err("Selected input exceeds 2 MiB".into())
                }
                | Self::ManifestCheck { format, .. } if ![MimeType::Json, MimeType::Jsonc, MimeType::Yaml].contains(format) => {
                    Err("Manifest checks support JSON, JSONC or YAML".into())
                }
                | Self::HookCheck { input_format, .. } if ![MimeType::Json, MimeType::Jsonc, MimeType::Yaml, MimeType::Text].contains(input_format) => {
                    Err("Hook input supports JSON, JSONC, YAML or text".into())
                }
                | Self::HookCheck { manifest, .. } => validate_check_manifest(manifest),
                | Self::Check { .. } | Self::CheckSafe { .. } | Self::ManifestCheck { .. } => Ok(()),
            }
        }
    }
}
/// Review or evaluate supplied source privately without filesystem, network or mutation grants.
///
/// Executable identity is native-owned. No script pathname or arbitrary CLI arguments enter IPC.
pub fn run(companion: &Path, digest: &str, request: &ExtensionRequest, cancellation: CancellationToken) -> Result<Value, String> {
    request
        .validate()
        .and_then(|()| verify(companion, digest, cancellation.clone()))
        .and_then(|_| {
            TempDir::create("acorn-script-review")
                .map_err(|_| "Cannot create private script workspace".to_string())
                .and_then(|directory| {
                    let name = match request {
                        | ExtensionRequest::ManifestCheck { format, .. } => format!("manifest.{}", format.file_type()),
                        | ExtensionRequest::Check { .. } | ExtensionRequest::CheckSafe { .. } | ExtensionRequest::HookCheck { .. } => {
                            "selected.rhai".into()
                        }
                    };
                    let source = directory.path().join(name);
                    let input_name = match request {
                        | ExtensionRequest::HookCheck { input_format, .. } => format!("input.{}", input_format.file_type()),
                        | _ => "input.txt".into(),
                    };
                    let input = directory.path().join(input_name);
                    private_directory(directory.path())
                        .and_then(|()| {
                            fs::write(&source, request.source())
                                .and_then(|()| fs::write(directory.path().join(".env"), ""))
                                .and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                                .and_then(|()| {
                                    #[cfg(unix)]
                                    let result = fs::set_permissions(&source, fs::Permissions::from_mode(0o600));
                                    #[cfg(not(unix))]
                                    let result = Ok(());
                                    result
                                })
                                .map_err(|_| "Cannot stage script review".to_string())
                        })
                        .and_then(|()| {
                            let base = command(companion, None)
                                .args(["--offline", "--no-local-database", "--no-clear-cache", "--quiet", "exec"])
                                .current_dir(directory.path())
                                .env("NO_COLOR", "1");
                            match request {
                                | ExtensionRequest::HookCheck {
                                    input: content, manifest, ..
                                } => {
                                    let policy = directory.path().join("manifest.json");
                                    fs::write(&input, content)
                                        .and_then(|()| fs::write(&policy, manifest))
                                        .map(|()| {
                                            base.args(["hook", "check"])
                                                .arg(&source)
                                                .arg("--manifest")
                                                .arg(&policy)
                                                .args(["--hook", "check", "--input"])
                                                .arg(&input)
                                        })
                                        .map_err(|_| "Cannot stage hook input and manifest".to_string())
                                }
                                | ExtensionRequest::ManifestCheck { .. } => Ok(base.args(["manifest", "check"]).arg(&source)),
                                | ExtensionRequest::CheckSafe { .. } => Ok(base.arg("check-safe").arg(&source).args(["--format", "json"])),
                                | ExtensionRequest::Check { input: content, .. } => fs::write(&input, content)
                                    .map(|()| base.arg("check").arg(&source).arg(&input))
                                    .map_err(|_| "Cannot stage selected script input".to_string()),
                            }
                        })
                        .and_then(|spec| {
                            let options = ExecutionOptions::new()
                                .with_cancellation(cancellation)
                                .with_capture_limits(CaptureLimits::new(Some(256 * 1024), Some(4096)))
                                .with_timeout(Duration::from_secs(30));
                            spec.execute(&options)
                                .map_err(|_| "Cannot run the bundled script checker".to_string())
                                .and_then(|output| {
                                    let truncated_extension_output = [output.stdout(), output.stderr()]
                                        .iter()
                                        .any(|capture| capture.truncated_bytes() > 0 || capture.truncated_lines() > 0);
                                    if output.termination() != ProcessTermination::Exited {
                                        Err("Script review timed out or was cancelled".into())
                                    } else if truncated_extension_output {
                                        Err("Script report exceeds 256 KiB or 4096 lines".into())
                                    } else {
                                        let root = directory.path().to_string_lossy();
                                        let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                                        let redact = |bytes: &[u8]| {
                                            String::from_utf8_lossy(bytes)
                                                .replace(root.as_ref(), "<review>")
                                                .replace(canonical.to_string_lossy().as_ref(), "<review>")
                                        };
                                        let stdout = redact(output.stdout().bytes());
                                        let stderr = redact(output.stderr().bytes());
                                        let success = output.status().is_some_and(|status| status.success());
                                        match request {
                                            | ExtensionRequest::CheckSafe { .. } => serde_json::from_str::<Value>(&stdout)
                                                .map(|mut report| {
                                                    if let Some(object) = report.as_object_mut() {
                                                        object.remove("path");
                                                        object.remove("canonicalPath");
                                                    }
                                                    json!({"action":"check-safe","success":success,"report":report})
                                                })
                                                .map_err(|_| "Static report unavailable; the companion must include the exec feature".to_string()),
                                            | ExtensionRequest::HookCheck { .. } => {
                                                Ok(json!({"action":"hook-check","success":success,"stdout":stdout,"stderr":stderr}))
                                            }
                                            | ExtensionRequest::ManifestCheck { .. } => {
                                                Ok(json!({"action":"manifest-check","success":success,"stdout":stdout,"stderr":stderr}))
                                            }
                                            | ExtensionRequest::Check { .. } => {
                                                Ok(json!({"action":"check","success":success,"stdout":stdout,"stderr":stderr}))
                                            }
                                        }
                                    }
                                })
                        })
                })
        })
}
fn validate_check_manifest(content: &str) -> Result<(), String> {
    if content.trim().is_empty() || content.len() > MAX_EXEC_BYTES {
        Err("Select a nonempty JSON manifest of at most 512 KiB".into())
    } else {
        eserde::json::from_str::<Value>(content)
            .map_err(|_| "Hook checks require a JSON manifest".to_string())
            .and_then(|manifest| {
                let restricted = |script: &Value| {
                    script.as_object().is_some_and(|script| {
                        script.get("capabilities").is_none_or(|capabilities| {
                            capabilities.as_object().is_some_and(|capabilities| {
                                capabilities.iter().all(|(name, value)| match name.as_str() {
                                    | "mutation" => value.as_bool() == Some(false),
                                    | "network" | "read" | "write" => value.is_null(),
                                    | _ => false,
                                })
                            })
                        })
                    })
                };
                let safe = manifest.get("scripts").is_some_and(|scripts| match scripts.as_array() {
                    | Some(scripts) => !scripts.is_empty() && scripts.iter().all(restricted),
                    | None => restricted(scripts),
                });
                if safe {
                    Ok(())
                } else {
                    Err("Desktop hook checks require a manifest without filesystem, network or mutation capabilities".into())
                }
            })
    }
}

#[cfg(test)]
mod regression;
#[cfg(test)]
mod tests;
