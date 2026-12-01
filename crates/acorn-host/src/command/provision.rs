//! Explicit offline MCP bundle creation through the pinned companion.
use super::{command, private_directory, verify};
use crate::fs::{file_checksum, SafePath, TempDir};
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

const LIMIT: u64 = 512 * 1024 * 1024;
/// Reviewed persistent bot setup.
pub mod bot;
pub mod runner;
fn save(source: &Path, destination: &Path, limit: u64, cancellation: &CancellationToken) -> Result<u64, String> {
    File::open(source)
        .and_then(|source| {
            let mut source = source.take(limit.saturating_add(1));
            tempfile::NamedTempFile::new_in(SafePath::parent_or_current(destination)).and_then(|mut target| {
                io::copy(&mut source, &mut target).and_then(|bytes| {
                    if bytes == 0 || bytes > limit || cancellation.is_cancelled() {
                        Err(io::Error::other("Bundle exceeds its limit or saving was cancelled"))
                    } else {
                        target
                            .as_file()
                            .sync_all()
                            .and_then(|()| target.persist(destination).map(|_| bytes).map_err(|why| why.error))
                    }
                })
            })
        })
        .map_err(|_| "Cannot save the MCP bundle. Existing destination contents were preserved.".into())
}
/// Create and atomically save a platform-specific MCP archive to a native-selected destination.
///
/// No caller-supplied executable, Kitfile, installation path or process arguments are accepted.
pub fn save_mcp_bundle(companion: &Path, digest: &str, destination: &Path, cancellation: CancellationToken) -> Result<Value, String> {
    fs::metadata(companion).map_err(|_| "Bundled companion unavailable".to_string()).and_then(|metadata| {
        if metadata.len() > LIMIT { Err("Bundled companion exceeds the 512 MiB packaging limit".into()) }
        else { verify(companion, digest, cancellation.clone()).map(|_| ()) }
    }).and_then(|()| {
        TempDir::create("acorn-mcp-bundle").map_err(|_| "Cannot create bundle workspace".to_string()).and_then(|directory| {
            private_directory(directory.path()).and_then(|()| {
                fs::write(directory.path().join(".env"), "").and_then(|()| fs::write(directory.path().join(".acorn.json"), "{}"))
                    .map_err(|_| "Cannot isolate bundle configuration".to_string())
            }).and_then(|()| {
                let output = directory.path().join("acorn.mcpb");
                let options = ExecutionOptions::new().with_cancellation(cancellation.clone())
                    .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048)))
                    .with_timeout(Duration::from_secs(120));
                command(companion, None).current_dir(directory.path())
                    .args(["--offline", "--quiet", "--no-local-database", "--no-clear-cache", "create", "mcp", "--output"]).arg(&output)
                    .checked_execute(&options).map_err(|_| "MCP bundle creation failed, timed out or was cancelled".to_string())
                    .and_then(|_| fs::symlink_metadata(&output).map_err(|_| "Bundle output unavailable".to_string()))
                    .and_then(|metadata| if metadata.is_file() && !metadata.file_type().is_symlink() && metadata.len() <= LIMIT { Ok(()) } else { Err("Bundle output is invalid or exceeds 512 MiB".into()) })
                    .and_then(|()| file_checksum(&output, None).map_err(|_| "Cannot hash MCP bundle".to_string()))
                    .and_then(|checksum| save(&output, destination, LIMIT, &cancellation).map(|bytes| json!({"bytes":bytes,"sha256":checksum.checksum_value,"filename":destination.file_name().map(|name| name.to_string_lossy()),"message":"MCP bundle saved. Installation into a compatible client is a separate action."})))
            })
        })
    })
}

#[cfg(test)]
mod tests;
