//! Lifecycle authority for exact verified Docker containers created by this desktop session.
use super::{checksum, read_source};
use crate::command::command;
use acorn_cmd::{CancellationToken, CaptureLimits, ExecutionOptions};
use core::time::Duration;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Available lifecycle actions; resource removal and arbitrary Docker arguments are excluded.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    /// Start the exact stopped container after checking its configuration snapshot.
    Start,
    /// Read the exact container state.
    Status,
    /// Stop the exact container, preserving its configuration and volume.
    Stop,
}
/// Native-only container identity and configuration binding.
#[derive(Clone)]
pub struct Owned {
    target: Option<super::target::Target>,
    configuration: PathBuf,
    hash: String,
    id: String,
    name: String,
}
impl Owned {
    /// Verify a successful native creation receipt against Docker's immutable ID, image and read-only mount.
    ///
    /// The receipt must come from the native provisioning adapter, never from IPC.
    pub fn capture(receipt: &Value, cancellation: CancellationToken) -> Result<Self, String> {
        let fields = receipt
            .get("container")
            .and_then(Value::as_str)
            .zip(receipt.get("directory").and_then(Value::as_str))
            .zip(receipt.get("image").and_then(Value::as_str))
            .zip(receipt.get("configuration_sha256").and_then(Value::as_str));
        match fields {
            | None => Err("Creation receipt cannot establish container ownership".into()),
            | Some((((name, directory), image), hash)) => {
                let configuration = Path::new(directory).join("configuration.json");
                let target = receipt
                    .get("docker_target")
                    .filter(|value| !value.is_null())
                    .map(|value| {
                        serde_json::from_value::<super::target::Target>(value.clone()).map_err(|_| "Invalid retained Docker target".to_string())
                    })
                    .transpose();
                target.and_then(|target| {
                    let arguments = &[
                        "inspect",
                        "--type",
                        "container",
                        "--format",
                        r#"{"id":{{json .Id}},"image":{{json .Config.Image}},"mounts":{{json .Mounts}}}"#,
                        name,
                    ];
                    let output = match &target {
                        | Some(target) => target.execute(arguments, cancellation.clone()),
                        | None => execute(arguments, cancellation.clone()),
                    };
                    output
                        .and_then(|text| eserde::json::from_str::<Value>(&text).map_err(|_| "Cannot decode created container identity".to_string()))
                        .and_then(|value| {
                            Self::verified(
                                name,
                                configuration,
                                image,
                                hash,
                                &value,
                                receipt.get("configuration_volume").and_then(Value::as_str),
                                target,
                            )
                        })
                        .and_then(|owned| {
                            owned
                                .target
                                .as_ref()
                                .map(|target| target.verify_configuration(&owned.id, &owned.hash, cancellation))
                                .transpose()
                                .map(|_| owned)
                        })
                })
            }
        }
    }
    /// Control only the retained immutable container ID with explicit mutation consent.
    pub fn control(&self, action: Action, consent: bool, cancellation: CancellationToken) -> Result<Value, String> {
        let allowed = match action {
            | Action::Status => Ok(()),
            | _ if !consent => Err("Confirm the selected bot lifecycle action".into()),
            | Action::Start => read_source(&self.configuration).and_then(|content| {
                if checksum(content.as_bytes()) == self.hash {
                    Ok(())
                } else {
                    Err("Bot configuration changed; starting it requires a new deployment review".into())
                }
            }),
            | Action::Stop => Ok(()),
        };
        allowed.and_then(|()|self.target.as_ref().map(|target|match action {Action::Start=>target.verify_configuration(&self.id,&self.hash,cancellation.clone()),Action::Status|Action::Stop=>target.verify(cancellation.clone())}).transpose().map(|_|())).and_then(|()|match action{
            | Action::Status=>Ok(String::new()),
            | Action::Start=>self.execute(&["start",&self.id],cancellation.clone()),
            | Action::Stop=>self.execute(&["stop","--time","10",&self.id],cancellation.clone()),
        }).and_then(|_|self.execute(&["inspect","--type","container","--format","{{json .State}}",&self.id],cancellation))
            .and_then(|text|eserde::json::from_str::<Value>(&text).map_err(|_|"Cannot decode bot container status".to_string())).map(|value|{
                let status=value.get("Status").and_then(Value::as_str).filter(|status|matches!(*status,"created"|"running"|"paused"|"restarting"|"removing"|"exited"|"dead")).unwrap_or("unknown");
                json!({"id":self.id,"name":self.name,"status":status,"running":value.get("Running").and_then(Value::as_bool),"exit_code":value.get("ExitCode").and_then(Value::as_i64),"message":"Container state only; use Bot status for application readiness. Configuration and state volume are retained."})
            })
    }
    fn execute(&self, arguments: &[&str], cancellation: CancellationToken) -> Result<String, String> {
        match &self.target {
            | Some(target) => target.execute(arguments, cancellation),
            | None => execute(arguments, cancellation),
        }
    }
    /// Immutable container identifier retained by the native controller.
    pub fn id(&self) -> &str {
        &self.id
    }
    /// Displayable identity; contains no credential or original configuration content.
    pub fn summary(&self) -> Value {
        json!({"id":self.id,"name":self.name,"configuration":self.configuration,"docker_target":self.target})
    }
    fn verified(
        name: &str,
        configuration: PathBuf,
        image: &str,
        hash: &str,
        value: &Value,
        volume: Option<&str>,
        target: Option<super::target::Target>,
    ) -> Result<Self, String> {
        let id = value.get("id").and_then(Value::as_str);
        let mounted = value.get("mounts").and_then(Value::as_array).is_some_and(|mounts| {
            mounts.iter().any(|mount| {
                (if let Some(volume) = volume {
                    target.is_some()
                        && mount.get("Type").and_then(Value::as_str) == Some("volume")
                        && mount.get("Name").and_then(Value::as_str) == Some(volume)
                        && mount.get("Destination").and_then(Value::as_str) == Some("/etc/acorn")
                } else {
                    target.is_none()
                        && mount.get("Type").and_then(Value::as_str) == Some("bind")
                        && mount.get("Source").and_then(Value::as_str) == configuration.to_str()
                        && mount.get("Destination").and_then(Value::as_str) == Some("/etc/acorn/.acorn")
                }) && mount.get("RW").and_then(Value::as_bool) == Some(false)
            })
        });
        let valid_identity = id.is_some_and(|id| {
            id.len() == 64
                && id.bytes().all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
                && mounted
                && value.get("image").and_then(Value::as_str) == Some(image)
        });
        match id {
            | Some(id) if valid_identity => Ok(Self {
                target,
                configuration,
                hash: hash.into(),
                id: id.into(),
                name: name.into(),
            }),
            | _ => Err("Created container does not match the reviewed image and configuration mount; lifecycle authority was withheld".into()),
        }
    }
}
fn execute(arguments: &[&str], cancellation: CancellationToken) -> Result<String, String> {
    command(Path::new("docker"), None)
        .env("DOCKER_CONTEXT", "default")
        .args(arguments)
        .checked_execute(
            &ExecutionOptions::new()
                .with_cancellation(cancellation)
                .with_timeout(Duration::from_secs(30))
                .with_capture_limits(CaptureLimits::new(Some(64 * 1024), Some(2048))),
        )
        .map_err(|_| {
            "Docker control failed, timed out or was cancelled. Inspect the container before retrying; completed changes are not rolled back."
                .to_string()
        })
        .and_then(|output| {
            if output.stdout().truncated_bytes() > 0 || output.stdout().truncated_lines() > 0 {
                Err("Docker response exceeded its limit".into())
            } else {
                String::from_utf8(output.stdout().bytes().to_vec()).map_err(|_| "Docker returned invalid status text".into())
            }
        })
}

#[cfg(test)]
mod tests;
