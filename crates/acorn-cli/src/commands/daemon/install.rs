//! Transactional activation of a signed Linux or Windows daemon bundle.

use super::{
    bundle::{extract_verified, read_signature, verify_bundle},
    client, project_directories,
};
use acorn::util::constants::app::DAEMON_NAMESPACE;
#[cfg(windows)]
use acorn_daemon::install::windows::{self, prepare_private_dir};
#[cfg(target_os = "linux")]
use acorn_server::local::prepare_private_dir;
use color_eyre::{eyre::eyre, Result};
use core::time::Duration;
use data_encoding::HEXLOWER;
#[cfg(target_os = "linux")]
use directories::BaseDirs;
use ring::rand::{SecureRandom, SystemRandom};
use std::env::consts::EXE_SUFFIX;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
const TARGET: &str = if cfg!(target_arch = "x86_64") {
    "x86_64-pc-windows-msvc"
} else {
    "unsupported-windows-architecture"
};
#[cfg(target_os = "linux")]
const TARGET: &str = if cfg!(target_arch = "aarch64") {
    "aarch64-unknown-linux-musl"
} else if cfg!(target_arch = "x86_64") {
    "x86_64-unknown-linux-musl"
} else {
    "unsupported-linux-architecture"
};
pub(super) fn active_directory() -> Result<Option<PathBuf>> {
    project_directories().and_then(|directories| {
        let data = directories.data_local_dir().join(DAEMON_NAMESPACE);
        active_name(&data).map(|name| name.map(|name| data.join("releases").join(name)))
    })
}
fn active_name(data: &Path) -> Result<Option<String>> {
    match fs::read_to_string(data.join("active-release")) {
        | Ok(name) => {
            let name = name.trim();
            let valid = !name.is_empty()
                && name.bytes().next().is_some_and(|byte| byte.is_ascii_alphanumeric())
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_'));
            valid
                .then(|| Some(name.to_string()))
                .ok_or_else(|| eyre!("Active release marker is invalid"))
        }
        | Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        | Err(error) => Err(eyre!("Cannot read active release marker: {error}")),
    }
}
pub(super) fn clear_active() -> Result<()> {
    project_directories().and_then(|directories| {
        let path = directories.data_local_dir().join(DAEMON_NAMESPACE).join("active-release");
        match fs::remove_file(&path) {
            | Ok(()) => Ok(()),
            | Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            | Err(error) => Err(eyre!("Cannot clear active release marker: {error}")),
        }
    })
}
/// Create a release directory only its owner can read; on Windows it inherits the protected parent's access list.
fn create_release(directory: &Path) -> Result<()> {
    #[cfg(unix)]
    let created = fs::DirBuilder::new().mode(0o700).create(directory);
    #[cfg(windows)]
    let created = fs::create_dir(directory);
    created.map_err(|error| eyre!("Cannot create staged release: {error}"))
}
fn daemon_action(binary: &Path, action: &str, config: Option<&Path>, linger: bool) -> Result<()> {
    let mut command = Command::new(binary);
    command.arg(action);
    if let Some(config) = config {
        command.arg("--config").arg(config);
    }
    if linger {
        command.arg("--linger");
    }
    command
        .status()
        .map_err(|error| eyre!("Cannot run staged acornd {action}: {error}"))
        .and_then(|status| {
            status
                .success()
                .then_some(())
                .ok_or_else(|| eyre!("Staged acornd {action} failed: {status}"))
        })
}
fn daemon_binary(directory: &Path) -> PathBuf {
    directory.join(format!("acornd{EXE_SUFFIX}"))
}
fn ensure_token(data: &Path) -> Result<()> {
    let path = data.join("token");
    match fs::symlink_metadata(&path) {
        | Ok(_) => super::read_token(&path).map(|_| ()),
        | Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let mut random = [0u8; 32];
            SystemRandom::new()
                .fill(&mut random)
                .map_err(|_| eyre!("Cannot generate daemon token"))
                .and_then(|()| private_file(&path, HEXLOWER.encode(&random).as_bytes()))
                .or_else(|error| {
                    if path.exists() {
                        super::read_token(&path).map(|_| ())
                    } else {
                        Err(error)
                    }
                })
        }
        | Err(error) => Err(eyre!("Cannot inspect daemon token: {error}")),
    }
}
#[cfg(windows)]
fn preflight_existing_service(releases: &Path, marker: Option<String>) -> Result<Option<String>> {
    windows::registered_binary()
        .map_err(|error| eyre!("Cannot inspect the Windows service: {error}"))
        .and_then(|registered| previous_release(registered, releases, marker))
        .and_then(|previous| {
            let restorable = previous.as_deref().is_none_or(restores_over_ssh);
            if restorable || !windows::is_ssh_session() {
                Ok(previous)
            } else {
                Err(eyre!(
                    "The active release cannot be restored over SSH if the update fails; install this bundle from a desktop session"
                ))
            }
        })
}
#[cfg(target_os = "linux")]
fn preflight_existing_service(_releases: &Path, marker: Option<String>) -> Result<Option<String>> {
    let unmarked = || eyre!("An existing daemon service has no signed release marker; uninstall it before installing a bundle");
    let inspect = || {
        BaseDirs::new()
            .map(|directories| directories.config_dir().join("systemd/user/acornd.service"))
            .ok_or_else(|| eyre!("Cannot inspect the current user service"))
            .and_then(|path| match fs::symlink_metadata(&path) {
                | Ok(_) => Err(unmarked()),
                | Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                | Err(error) => Err(eyre!("Cannot inspect the current user service: {error}")),
            })
    };
    marker.map_or_else(inspect, |marker| Ok(Some(marker)))
}
/// Refuse `--linger` before staging where the service manager has no such setting.
fn preflight_linger(linger: bool) -> Result<()> {
    if linger && cfg!(windows) {
        Err(eyre!("--linger only applies to Linux"))
    } else {
        Ok(())
    }
}
/// Previous release that rollback may restore, given the executable the service manager runs.
///
/// A marker without a registered service is stale and names nothing to restore.
#[cfg(windows)]
pub(super) fn previous_release(registered: Option<PathBuf>, releases: &Path, marker: Option<String>) -> Result<Option<String>> {
    let resolve = |path: PathBuf| fs::canonicalize(&path).unwrap_or(path);
    match (registered, marker) {
        | (None, _) => Ok(None),
        | (Some(binary), Some(name)) if resolve(binary.clone()) == resolve(daemon_binary(&releases.join(&name))) => Ok(Some(name)),
        | (Some(binary), _) => {
            let registered = binary.display();
            Err(eyre!(
                "The registered daemon service runs {registered}, which is not the active signed release; uninstall it before installing a bundle"
            ))
        }
    }
}
/// Create `path` for its owner only: by mode on Unix, by the protected parent directory's inherited access list on Windows.
fn private_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    options
        .open(path)
        .and_then(|mut file| file.write_all(bytes).and_then(|()| file.sync_all()))
        .map_err(|error| eyre!("Cannot stage {}: {error}", path.display()))
}
async fn ready(config: &Path) -> Result<()> {
    let mut last = eyre!("Daemon did not become ready");
    let mut success = false;
    for _ in 0..20 {
        let result = match client(Some(config)) {
            | Ok(client) => client
                .call::<_, serde_json::Value>("acorn.jobs.list", &serde_json::json!({}))
                .await
                .map(|_| ())
                .map_err(color_eyre::Report::from),
            | Err(error) => Err(error),
        };
        match result {
            | Ok(()) => {
                success = true;
                break;
            }
            | Err(error) => {
                last = eyre!("Daemon readiness check failed: {error}");
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
        }
    }
    if success {
        Ok(())
    } else {
        Err(last)
    }
}
/// Point the service back at `binary` and start it.
///
/// On Windows a refused approval leaves the service on the prior release, which then needs only an unelevated start.
fn restore(binary: &Path, config: &Path) -> Result<()> {
    #[cfg(windows)]
    let unchanged = windows::registered_binary()
        .ok()
        .flatten()
        .and_then(|registered| fs::canonicalize(registered).ok())
        .is_some_and(|registered| fs::canonicalize(binary).is_ok_and(|binary| binary == registered));
    #[cfg(not(windows))]
    let unchanged = false;
    let (action, config) = if unchanged { ("start", None) } else { ("install", Some(config)) };
    daemon_action(binary, action, config, false)
}
/// Whether the release named `name` can restore its own registration from an SSH session; v0.9.0 and earlier only prompt.
#[cfg(windows)]
pub(super) fn restores_over_ssh(name: &str) -> bool {
    let version = name.split('-').next().unwrap_or_default();
    let parts = version.split('.').map(str::parse::<u64>).collect::<core::result::Result<Vec<_>, _>>();
    parts.is_ok_and(|parts| parts > vec![0, 9, 0])
}
async fn rollback(data: &Path, previous: Option<&str>, new_binary: &Path) -> Result<()> {
    match previous {
        | Some(previous) => {
            let directory = data.join("releases").join(previous);
            let config = directory.join("config.jsonc");
            match restore(&daemon_binary(&directory), &config) {
                | Ok(()) => ready(&config).await,
                | Err(error) => Err(error),
            }
        }
        | None => daemon_action(new_binary, "uninstall", None, false),
    }
}
/// Verify, stage, and activate a signed daemon release with rollback.
pub(super) async fn run(bundle: &Path, config: &Path, linger: bool) -> Result<()> {
    let prepared = preflight_linger(linger).and_then(|()| version_from_name(bundle)).and_then(|version| {
        project_directories().and_then(|directories| {
            let data = directories.data_local_dir().join(DAEMON_NAMESPACE);
            prepare_private_dir(&data)
                .map_err(|error| eyre!("Cannot protect daemon data directory: {error}"))
                .and_then(|()| active_name(&data))
                .and_then(|previous| preflight_existing_service(&data.join("releases"), previous))
                .and_then(|previous| {
                    let releases = data.join("releases");
                    prepare_private_dir(&releases)
                        .map_err(|error| eyre!("Cannot protect release directory: {error}"))
                        .and_then(|()| {
                            let name = format!("{version}-{TARGET}-{}", nanoid::nanoid!());
                            let directory = releases.join(&name);
                            create_release(&directory).map(|()| (data, directory, name, previous, version))
                        })
                })
        })
    });
    match prepared {
        | Err(error) => Err(error),
        | Ok((data, directory, name, previous, version)) => {
            let binary = daemon_binary(&directory);
            let staged_config = directory.join("config.jsonc");
            let staged = stage_archive(bundle, &directory.join("bundle.tar.gz"), &version)
                .and_then(|()| fs::read(config).map_err(|error| eyre!("Cannot read daemon configuration: {error}")))
                .and_then(|bytes| private_file(&staged_config, &bytes))
                .and_then(|()| stage_environment(config, &directory))
                .and_then(|()| ensure_token(&data));
            match staged {
                | Err(error) => {
                    let _ = fs::remove_dir_all(&directory);
                    Err(error)
                }
                | Ok(()) => {
                    let activated = daemon_action(&binary, "install", Some(&staged_config), linger);
                    let activated = match activated {
                        | Ok(()) => ready(&staged_config).await,
                        | Err(error) => Err(error),
                    };
                    match activated.and_then(|()| set_active(&data, &name)) {
                        | Ok(()) => Ok(()),
                        | Err(error) => match rollback(&data, previous.as_deref(), &binary).await {
                            | Ok(()) => {
                                let _ = fs::remove_dir_all(&directory);
                                Err(error)
                            }
                            | Err(rollback_error) => Err(eyre!("Activation failed: {error}; rollback failed: {rollback_error}")),
                        },
                    }
                }
            }
        }
    }
}
fn set_active(data: &Path, name: &str) -> Result<()> {
    let temporary = data.join(format!(".active-release-{}", nanoid::nanoid!()));
    private_file(&temporary, name.as_bytes())
        .and_then(|()| fs::rename(&temporary, data.join("active-release")).map_err(|error| eyre!("Cannot activate release marker: {error}")))
}
fn stage_archive(bundle: &Path, destination: &Path, version: &str) -> Result<()> {
    let signature_path = PathBuf::from(format!("{}.minisig", bundle.display()));
    read_signature(&signature_path).and_then(|signature| {
        fs::metadata(bundle)
            .map_err(|error| eyre!("Cannot inspect bundle: {error}"))
            .and_then(|metadata| {
                (metadata.len() <= 512 * 1024 * 1024)
                    .then_some(())
                    .ok_or_else(|| eyre!("Bundle exceeds the size limit"))
            })
            .and_then(|()| fs::copy(bundle, destination).map_err(|error| eyre!("Cannot stage bundle: {error}")))
            .and_then(|_| File::open(destination).map_err(|error| eyre!("Cannot open staged bundle: {error}")))
            .and_then(|mut archive| {
                verify_bundle(&mut archive, &signature, version, TARGET)
                    .and_then(|_| extract_verified(&mut archive, destination.parent().unwrap_or_else(|| Path::new("."))))
            })
    })
}
/// Copy the `.env` file beside `config`, if there is one. acornd and its services look for it beside their own copy of the configuration.
pub(super) fn stage_environment(config: &Path, directory: &Path) -> Result<()> {
    let source = config.with_file_name(".env");
    if source.is_file() {
        fs::read(&source)
            .map_err(|error| eyre!("Cannot read {}: {error}", source.display()))
            .and_then(|bytes| private_file(&directory.join(".env"), &bytes))
    } else {
        Ok(())
    }
}
fn version_from_name(path: &Path) -> Result<String> {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("acornd-v"))
        .and_then(|name| name.strip_suffix(&format!("-{TARGET}.tar.gz")))
        .filter(|version| {
            version.split('.').count() == 3
                && version
                    .split('.')
                    .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
        })
        .map(str::to_owned)
        .ok_or_else(|| eyre!("Bundle name must be acornd-vVERSION-{TARGET}.tar.gz"))
}
