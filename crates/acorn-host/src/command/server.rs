//! Fixed authenticated loopback protocol servers, owned by a native lifecycle controller.
use super::{command, private_directory, verify};
use crate::fs::TempDir;
use acorn_cmd::{CancellationToken, CaptureLimits, CommandError, ExecutionOptions};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

/// Protocols with an authenticated loopback listener in the companion.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Typed gRPC operations.
    Grpc,
    /// JSON-RPC operations over HTTP.
    Rpc,
}
impl Protocol {
    fn name(self) -> &'static str {
        match self {
            | Self::Grpc => "grpc",
            | Self::Rpc => "rpc",
        }
    }
}
/// Run a verified read-only, offline companion until cancelled or exited.
///
/// The caller owns cancellation and must reap this operation when its window closes.
/// Bearer secrets and child output never appear in returned errors.
pub fn run(companion: &Path, digest: &str, protocol: Protocol, port: u16, secret: &str, cancellation: CancellationToken) -> Result<(), String> {
    if port < 1024 || secret.is_empty() || secret.len() > 8192 || secret.chars().any(char::is_control) {
        Err("Use a port from 1024–65535 and a saved bearer credential".into())
    } else {
        verify(companion, digest, cancellation.clone()).and_then(|_| {
            TempDir::create("acorn-server")
                .map_err(|_| "Cannot create private server workspace".to_string())
                .and_then(|directory| {
                    private_directory(directory.path())
                        .and_then(|()| {
                            fs::write(directory.path().join(".acorn.json"), "{}")
                                .and_then(|()| fs::write(directory.path().join(".env"), ""))
                                .map_err(|_| "Cannot isolate server configuration".to_string())
                        })
                        .and_then(|()| {
                            let options = ExecutionOptions::new()
                                .with_cancellation(cancellation.clone())
                                .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(1024)));
                            let result = command(companion, None)
                                .args([
                                    "--quiet",
                                    "--offline",
                                    "--no-local-database",
                                    "--no-clear-cache",
                                    "serve",
                                    protocol.name(),
                                    "--bind",
                                ])
                                .arg(format!("127.0.0.1:{port}"))
                                .env("ACORN_SERVICE_TOKEN", secret)
                                .current_dir(directory.path())
                                .env("TMPDIR", directory.path())
                                .env("TMP", directory.path())
                                .env("TEMP", directory.path())
                                .checked_execute(&options);
                            match result {
                                | Ok(_) | Err(CommandError::Cancelled(_)) => Ok(()),
                                | Err(_) => Err("Server exited unsuccessfully. Check the port, saved credential and companion configuration.".into()),
                            }
                        })
                })
        })
    }
}

#[cfg(test)]
mod tests;
