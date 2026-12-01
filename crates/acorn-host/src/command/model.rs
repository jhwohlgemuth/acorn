//! Offline configuration generation from explicitly selected local model files.
use super::{command, private_directory, verify};
use crate::fs::{read_text_bounded, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use alloc::collections::BTreeSet;
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub mod metadata;
/// Reviewed updates to native-selected existing client settings.
pub mod review;

/// Supported configuration renderers in the fixed companion.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    /// Goose local model configuration.
    Goose,
    /// llama-swap local model launch configuration.
    LlamaSwap,
    /// OpenCode local endpoint configuration.
    Opencode,
    /// VS Code custom language model configuration.
    Vscode,
}
impl Target {
    fn arguments(self) -> (&'static str, &'static str, &'static str) {
        match self {
            | Self::Goose => ("--goose", "--goose-config", "goose.yaml"),
            | Self::LlamaSwap => ("--llama-swap", "--llama-swap-config", "llama-swap.yaml"),
            | Self::Opencode => ("--opencode", "--opencode-config", "opencode.json"),
            | Self::Vscode => ("--vscode", "--vscode-config", "chatLanguageModels.json"),
        }
    }
}
/// Render a new configuration in private staging, without editing client settings or loading model weights.
///
/// `paths` must come from native selection; webview-supplied paths are not authorized.
pub fn prepare_existing(
    companion: &Path,
    digest: &str,
    target: Target,
    paths: &[PathBuf],
    existing: Option<&str>,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    selected(paths).and_then(|files| verify(companion, digest, cancellation.clone()).map(|_| files)).and_then(|files| {
        TempDir::create("acorn-model-config").map_err(|_| "Cannot create model configuration workspace".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                let configuration = json!({"models":files.iter().map(|(path, _)| path.to_string_lossy()).collect::<Vec<_>>()});
                fs::write(directory.path().join(".env"), "").and_then(|()| fs::write(directory.path().join(".acorn.json"), configuration.to_string()))
                    .map_err(|_| "Cannot isolate model configuration".to_string())
            }).and_then(|()| {
                let (flag, output_flag, filename) = target.arguments();
                let output = directory.path().join(filename);
                let options = ExecutionOptions::new().with_cancellation(cancellation)
                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                    .with_timeout(Duration::from_secs(30));
                let staged = match existing {
                    | Some(content) if content.len() <= 256 * 1024 => fs::write(&output, content).map_err(|_| "Cannot stage selected configuration".to_string()),
                    | Some(_) => Err("Selected configuration exceeds 256 KiB".into()),
                    | None => Ok(()),
                };
                staged.and_then(|()| command(companion, None).current_dir(directory.path())
                    .args(["--offline", "--quiet", "--no-local-database", "--no-clear-cache", "sync", "--config"])
                    .arg(directory.path().join(".acorn.json"))
                    .args(["--force", "--no-fallback", flag, output_flag]).arg(&output)
                    .arg("--models-dir").arg(directory.path())
                    .checked_execute(&options).map_err(|_| "Model configuration failed, timed out or was cancelled. No client settings were changed.".to_string()))
                    .and_then(|_| read_text_bounded(&output, 256 * 1024).map_err(|_| "Cannot read generated configuration (maximum 256 KiB)".to_string()))
                    .map(|content| json!({"content":content,"filename":filename,"models":files.iter().map(|(path,bytes)| json!({"path":path.to_string_lossy(),"bytes":bytes})).collect::<Vec<_>>()}))
            })
        })
    })
}
fn selected(paths: &[PathBuf]) -> Result<Vec<(PathBuf, u64)>, String> {
    if paths.is_empty() || paths.len() > 32 {
        Err("Select 1–32 existing GGUF files".into())
    } else {
        paths
            .iter()
            .map(|path| {
                fs::canonicalize(path)
                    .and_then(|path| fs::metadata(&path).map(|metadata| (path, metadata)))
                    .map_err(|_| "Cannot inspect a selected model file".to_string())
                    .and_then(|(path, metadata)| {
                        let valid = path
                            .to_str()
                            .is_some_and(|value| value.len() <= 4096 && !value.chars().any(char::is_control))
                            && path
                                .extension()
                                .and_then(|value| value.to_str())
                                .is_some_and(|value| value.eq_ignore_ascii_case("gguf"));
                        if !valid || !metadata.is_file() || metadata.len() == 0 {
                            Err("Choose nonempty regular GGUF files with UTF-8 paths".into())
                        } else {
                            Ok((path, metadata.len()))
                        }
                    })
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|files| {
                let names = files
                    .iter()
                    .filter_map(|(path, _)| path.file_stem().and_then(|value| value.to_str()))
                    .map(str::to_lowercase)
                    .collect::<BTreeSet<_>>();
                if names.len() != files.len() {
                    Err("Selected models must have distinct filenames".into())
                } else {
                    Ok(files)
                }
            })
    }
}

#[cfg(test)]
mod tests;
