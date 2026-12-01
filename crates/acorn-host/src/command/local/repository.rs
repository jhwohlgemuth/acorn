//! Read committed blobs without checking out files, fetching objects or running hooks.
use super::{run_with_source, LocalRequest};
use crate::fs::{BinaryFolder, SafePath, TempDir};
use acorn_cmd::{runtime::CommandSpec, CancellationToken, CaptureLimits, ExecutionOptions, ProcessTermination};
use alloc::collections::BTreeSet;
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::Path, time::Instant};

/// Revisions supplied by the page; the repository path comes only from a native picker.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Selection {
    /// Commit or local revision to inspect; resolved once before reading blobs.
    pub revision: String,
    /// Optional lower revision; only changed files still present at the upper revision are checked.
    pub base: String,
}
impl Selection {
    /// Reject option, path and revision-expression injection before opening a dialog.
    pub fn validate(&self) -> Result<(), String> {
        let valid = |value: &str| {
            !value.is_empty()
                && value.len() <= 256
                && !value.starts_with('-')
                && !value.contains("..")
                && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"/_-.~^".contains(&byte))
        };
        if valid(&self.revision) && (self.base.is_empty() || valid(&self.base)) {
            Ok(())
        } else {
            Err("Enter a local branch, tag or commit (for example HEAD or HEAD~1); ranges and remote lookups are not accepted".into())
        }
    }
}
fn git(root: &Path, arguments: &[&str], limit: usize, cancellation: &CancellationToken, started: Instant) -> Result<Vec<u8>, String> {
    if cancellation.is_cancelled() || started.elapsed() >= Duration::from_secs(120) {
        Err("Repository snapshot cancelled or exceeded two minutes".into())
    } else {
        CommandSpec::new("git")
            .env_clear()
            .env("PATH", "/usr/bin:/bin:/usr/local/bin:/opt/homebrew/bin")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_NO_LAZY_FETCH", "1")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_OPTIONAL_LOCKS", "0")
            .args([
                "--no-pager",
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "protocol.allow=never",
                "-c",
                "core.fsmonitor=false",
            ])
            .current_dir(root)
            .args(arguments.iter().copied())
            .checked_execute(
                &ExecutionOptions::new()
                    .with_cancellation(cancellation.clone())
                    .with_timeout(Duration::from_secs(120).saturating_sub(started.elapsed()))
                    .with_capture_limits(CaptureLimits::new(Some(limit), Some(32768))),
            )
            .map_err(|_| "Cannot read this local Git revision; choose an available repository and installed Git".to_string())
            .and_then(|output| {
                let incomplete_git_output = output.termination() != ProcessTermination::Exited
                    || output.stdout().truncated_bytes() > 0
                    || output.stdout().truncated_lines() > 0;
                if incomplete_git_output {
                    Err("Repository output was cancelled, timed out or exceeded its bound".into())
                } else {
                    Ok(output.stdout().bytes().to_vec())
                }
            })
    }
}
fn names(bytes: &[u8]) -> Result<BTreeSet<String>, String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|value| !value.is_empty())
        .map(|value| {
            core::str::from_utf8(value)
                .map(str::to_string)
                .map_err(|_| "Repository paths must be UTF-8".to_string())
        })
        .collect()
}
fn resolve(root: &Path, revision: &str, cancellation: &CancellationToken, started: Instant) -> Result<String, String> {
    git(
        root,
        &["rev-parse", "--verify", "--end-of-options", &format!("{revision}^{{commit}}")],
        128,
        cancellation,
        started,
    )
    .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "Invalid Git revision encoding".to_string()))
    .map(|value| value.trim().to_string())
    .and_then(|value| {
        if matches!(value.len(), 40 | 64) && value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            Ok(value)
        } else {
            Err("Git did not return a complete commit identity".into())
        }
    })
}
/// Diagnose a bounded committed snapshot from a native-selected repository, offline.
pub fn run(
    companion: &Path,
    digest: &str,
    request: &LocalRequest,
    vale: Option<&Path>,
    root: &Path,
    selection: &Selection,
    cancellation: CancellationToken,
) -> Result<Value, String> {
    let unsupported_history_check = !matches!(
        request,
        LocalRequest::Check {
            offline: true,
            websites: false,
            ..
        }
    );
    if unsupported_history_check {
        Err("Repository history requires offline checks with website checks disabled".into())
    } else {
        request.validate().and_then(|()| snapshot(root, selection, &cancellation)).and_then(|(folder, identity)| {
            if folder.files.is_empty() {
                Ok(json!({"scope":"repository-revision","identity":identity,"snapshot_files":[],"report":null,"message":"No surviving files to check in this selection"}))
            } else {
                TempDir::create("acorn-repository-check").map_err(|_| "Cannot create private repository snapshot".to_string()).and_then(|directory| {
                    super::private_directory(directory.path())
                        .and_then(|()| folder.stage_complete(directory.path()).map_err(|_| "Cannot stage the complete repository snapshot".to_string()))
                        .and_then(|()| run_with_source(companion, digest, request, vale, Some(directory.path()), cancellation))
                        .map(|mut report| {
                            let canonical = directory.path().canonicalize().unwrap_or_else(|_| directory.path().to_path_buf());
                            super::redact_snapshot_paths(&mut report, &directory.path().to_string_lossy(), &canonical.to_string_lossy());
                            json!({"scope":"repository-revision","identity":identity,"snapshot_files":folder.files.iter().map(|(name,bytes)|json!({"name":name,"bytes":bytes.len()})).collect::<Vec<_>>(),"report":report})
                        })
                })
            }
        })
    }
}
fn snapshot(root: &Path, selection: &Selection, cancellation: &CancellationToken) -> Result<(BinaryFolder, Value), String> {
    let started = Instant::now();
    selection
        .validate()
        .and_then(|()| git(root, &["rev-parse", "--show-toplevel"], 8192, cancellation, started))
        .and_then(|bytes| String::from_utf8(bytes).map_err(|_| "Repository root must be UTF-8".to_string()))
        .and_then(|reported| {
            root.canonicalize()
                .map_err(|_| "Selected repository is unavailable".to_string())
                .and_then(|selected| {
                    Path::new(reported.trim())
                        .canonicalize()
                        .map_err(|_| "Git repository root is unavailable".to_string())
                        .and_then(|actual| {
                            if selected == actual {
                                Ok(())
                            } else {
                                Err("Select the repository root rather than a subfolder".into())
                            }
                        })
                })
        })
        .and_then(|()| resolve(root, &selection.revision, cancellation, started))
        .and_then(|revision| {
            let base = if selection.base.is_empty() {
                Ok(None)
            } else {
                resolve(root, &selection.base, cancellation, started).map(Some)
            };
            base.and_then(|base| {
                let changed = base
                    .as_ref()
                    .map(|base| {
                        git(
                            root,
                            &[
                                "diff-tree",
                                "--no-commit-id",
                                "--no-ext-diff",
                                "--no-textconv",
                                "--no-renames",
                                "-r",
                                "--name-only",
                                "-z",
                                base,
                                &revision,
                                "--",
                            ],
                            256 * 1024,
                            cancellation,
                            started,
                        )
                        .and_then(|bytes| names(&bytes))
                    })
                    .transpose();
                changed.and_then(|changed| {
                    git(root, &["ls-tree", "-rz", "--full-tree", &revision], 256 * 1024, cancellation, started).and_then(|tree| {
                        tree.split(|byte| *byte == 0)
                            .filter(|value| !value.is_empty())
                            .try_fold(BinaryFolder::default(), |mut folder, entry| {
                                core::str::from_utf8(entry)
                                    .map_err(|_| "Repository paths must be UTF-8".to_string())
                                    .and_then(|entry| {
                                        entry
                                            .split_once('\t')
                                            .ok_or_else(|| "Invalid Git tree entry".to_string())
                                            .and_then(|(metadata, name)| {
                                                if changed.as_ref().is_some_and(|paths| !paths.contains(name)) {
                                                    Ok(folder)
                                                } else {
                                                    let fields = metadata.split_whitespace().collect::<Vec<_>>();

                                                    let invalid_repository_path = folder.files.len() >= 500
                                                        || name.split('/').count() > 20
                                                        || name.chars().any(char::is_control);
                                                    if !matches!(fields.as_slice(), ["100644" | "100755", "blob", _]) {
                                                        Err("Selected revision includes a symbolic link or submodule; no partial check was run"
                                                            .into())
                                                    } else if invalid_repository_path {
                                                        Err("Repository snapshot exceeds 500 files or safe path limits".into())
                                                    } else {
                                                        SafePath::new(name)
                                                            .map_err(|_| "Repository contains an unsafe path".to_string())
                                                            .and_then(|_| {
                                                                fields.get(2).ok_or_else(|| "Missing Git blob identity".to_string()).and_then(
                                                                    |object| {
                                                                        git(
                                                                            root,
                                                                            &["cat-file", "blob", object],
                                                                            2 * 1024 * 1024,
                                                                            cancellation,
                                                                            started,
                                                                        )
                                                                    },
                                                                )
                                                            })
                                                            .and_then(|bytes| {
                                                                let oversized_repository_snapshot = folder
                                                                    .files
                                                                    .iter()
                                                                    .fold(bytes.len(), |total, (_, data)| total.saturating_add(data.len()))
                                                                    > 32 * 1024 * 1024;
                                                                if oversized_repository_snapshot {
                                                                    Err("Repository snapshot exceeds 32 MiB".into())
                                                                } else {
                                                                    folder.files.push((name.to_string(), bytes));
                                                                    Ok(folder)
                                                                }
                                                            })
                                                    }
                                                }
                                            })
                                    })
                            })
                            .map(|folder| {
                                let present = folder.files.iter().map(|(name, _)| name.clone()).collect::<BTreeSet<_>>();
                                let deleted = changed.unwrap_or_default().difference(&present).cloned().collect::<Vec<_>>();
                                (
                                    folder,
                                    json!({"base":base,"revision":revision,"deleted_files":deleted,"working_tree_included":false}),
                                )
                            })
                    })
                })
            })
        })
}

#[cfg(test)]
mod tests;
