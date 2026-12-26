//! Local daemon lifecycle and authenticated job control.
mod assets;
pub(crate) mod bundle;
#[cfg(any(target_os = "linux", windows))]
mod install;
mod remote;
use crate::cli::arguments::DaemonCommand;
use acorn::io::{config::application::ApplicationConfiguration, InputOutput, Remote};
#[cfg(any(unix, windows))]
use acorn::util::constants::app::DAEMON_NAMESPACE;
use acorn::util::constants::app::{APPLICATION, DEFAULT_CONFIG_FILENAMES, ORGANIZATION, QUALIFIER};
use acorn_cmd::{args, cmd};
use acorn_host::terminal::Label;
use acorn_server::client::JsonRpcClient;
#[cfg(any(unix, windows))]
use acorn_service::Memory;
use color_eyre::{eyre::eyre, Result};
#[cfg(any(unix, windows))]
use core::net::SocketAddr;
use core::{future::Future, time::Duration};
use directories::ProjectDirs;
use serde_json::{json, Value};
use std::env;
#[cfg(any(unix, windows))]
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tracing::{info, warn};

/// Time between two looks at an assistant service that is starting.
const ASSISTANT_POLL: Duration = Duration::from_millis(250);
/// Longest wait for an assistant service that is starting. The daemon itself gives up on one after thirty seconds.
const ASSISTANT_WAIT: Duration = Duration::from_secs(35);
/// Report the state of the assistant service, when the configuration has one. The daemon's own status stands without it.
async fn assistant_status(config: Option<&Path>) {
    match has_assistant(config) {
        | Ok(true) => match settled(|| request("acorn.assistant.status", json!({}), config)).await {
            | Ok(status) => info!("{} {status}", Label::output()),
            | Err(error) => warn!("{} assistant service state is unavailable: {error}", Label::warning()),
        },
        | Ok(false) => {}
        | Err(error) => warn!("{} assistant service state is unknown: {error}", Label::warning()),
    }
}
async fn call(method: &str, params: Value, config: Option<&Path>) -> Result<()> {
    request(method, params, config).await.map(|value| info!("{} {value}", Label::output()))
}
fn client(config: Option<&Path>) -> Result<JsonRpcClient> {
    config_path(config)
        .and_then(ApplicationConfiguration::read)
        .and_then(|application| {
            application
                .daemon
                .and_then(|daemon| daemon.bind.rpc)
                .filter(|address| address.ip().is_loopback())
                .ok_or_else(|| eyre!("Daemon configuration needs a local JSON-RPC listener"))
        })
        .and_then(|address| {
            #[cfg(any(unix, windows))]
            let result = project_directories().and_then(|dirs| local_client(address, &dirs.data_local_dir().join(DAEMON_NAMESPACE)));
            #[cfg(not(any(unix, windows)))]
            let result = {
                let _ = address;
                Err(eyre!("Local daemon job control requires an owner-verified transport"))
            };
            result
        })
}
/// Return the configuration that acornd uses: the given one, the active release's own copy, or the one at the default path.
pub(crate) fn config_path(override_path: Option<&Path>) -> Result<PathBuf> {
    override_path.map_or_else(
        || {
            #[cfg(any(target_os = "linux", windows))]
            let active = install::active_directory();
            #[cfg(not(any(target_os = "linux", windows)))]
            let active: Result<Option<PathBuf>> = Ok(None);
            active.and_then(|directory| {
                directory.map_or_else(
                    || project_directories().map(|dirs| dirs.config_dir().join(DEFAULT_CONFIG_FILENAMES[1])),
                    |directory| Ok(directory.join("config.jsonc")),
                )
            })
        },
        |path| Ok(path.to_path_buf()),
    )
}
/// Whether the daemon's configuration mentions the assistant service.
fn has_assistant(config: Option<&Path>) -> Result<bool> {
    config_path(config).and_then(|path| {
        let advice = "pass the configuration that acornd was installed with as --config";
        if path.is_file() {
            ApplicationConfiguration::read(path.clone()).and_then(|application| {
                application
                    .daemon
                    .map(|daemon| daemon.assistant.is_some())
                    .ok_or_else(|| eyre!("{} has no daemon section; {advice}", path.display()))
            })
        } else {
            Err(eyre!("There is no configuration at {}; {advice}", path.display()))
        }
    })
}
fn lifecycle(action: &str, config: Option<&Path>, linger: bool) -> Result<()> {
    let active = if action == "install" {
        Ok(None)
    } else {
        #[cfg(any(target_os = "linux", windows))]
        let result = install::active_directory();
        #[cfg(not(any(target_os = "linux", windows)))]
        let result: Result<Option<PathBuf>> = Ok(None);
        result
    };
    active
        .and_then(|active| {
            active.map_or_else(
                || env::current_exe().map_err(|error| eyre!("Cannot locate the paired daemon executable: {error}")),
                |directory| Ok(directory.join("acorn")),
            )
        })
        .and_then(|executable| {
            executable
                .parent()
                .map(|parent| parent.join(format!("acornd{}", env::consts::EXE_SUFFIX)))
                .ok_or_else(|| eyre!("Cannot locate the paired daemon executable"))
        })
        .and_then(|binary| {
            let arguments = args![
                action,
                ..config.map_or_else(|| args![], |path| args!["--config", path]),
                ..if linger { args!["--linger"] } else { args![] },
            ];
            cmd!(status binary, arguments).map_err(|error| eyre!("Cannot run acornd {action}: {error}"))
        })
        .and_then(|status| status.success().then_some(()).ok_or_else(|| eyre!("acornd {action} failed: {status}")))
        .and_then(|()| {
            #[cfg(any(target_os = "linux", windows))]
            let cleared = if action == "uninstall" || action == "install" {
                install::clear_active()
            } else {
                Ok(())
            };
            #[cfg(not(any(target_os = "linux", windows)))]
            let cleared = Ok(());
            cleared
        })
}
#[cfg(unix)]
fn local_client(address: SocketAddr, directory: &Path) -> Result<JsonRpcClient> {
    acorn_server::local::verify_private_dir(directory)
        .map_err(|error| eyre!("Daemon control directory is not private: {error}"))
        .and_then(|()| read_token(&directory.join("token")))
        .and_then(|token| {
            let socket = acorn_server::local::socket_path(directory, address.port());
            JsonRpcClient::new_unix_socket(&socket, token, Duration::from_secs(5), Memory::mb(1)).map_err(color_eyre::Report::from)
        })
}
/// Build a client for the daemon's owner-verified named pipe; the pipe server's account is checked before the token is sent.
#[cfg(windows)]
fn local_client(address: SocketAddr, directory: &Path) -> Result<JsonRpcClient> {
    read_token(&directory.join("token")).and_then(|token| {
        acorn_server::pipe::current_account()
            .map_err(|error| eyre!("Cannot identify the current account for daemon control: {error}"))
            .and_then(|account| {
                let pipe = acorn_server::pipe::pipe_name(&account, address.port());
                JsonRpcClient::new_windows_pipe(&pipe, token, Duration::from_secs(5), Memory::mb(1)).map_err(color_eyre::Report::from)
            })
    })
}
fn project_directories() -> Result<ProjectDirs> {
    ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION).ok_or_else(|| eyre!("ACORN application directories are unavailable"))
}
#[cfg(any(unix, windows))]
fn read_token(path: &Path) -> Result<String> {
    fs::symlink_metadata(path)
        .map_err(|error| eyre!("Cannot inspect daemon token {}: {error}", path.display()))
        .and_then(|metadata| {
            #[cfg(unix)]
            let private = {
                use std::os::unix::fs::PermissionsExt;
                metadata.permissions().mode() & 0o077 == 0
            };
            // The daemon refuses to start unless its token and data directory are owner-only, and the pipe client sends the
            // token only to a server running as this account.
            #[cfg(windows)]
            let private = true;
            (metadata.file_type().is_file() && private)
                .then_some(())
                .ok_or_else(|| eyre!("Daemon token must be a private regular file: {}", path.display()))
        })
        .and_then(|()| fs::read_to_string(path).map_err(|error| eyre!("Cannot read daemon token {}: {error}", path.display())))
        .and_then(|contents| {
            let token = contents.trim();
            (!token.is_empty() && !token.chars().any(char::is_control))
                .then(|| token.to_string())
                .ok_or_else(|| eyre!("Daemon token is empty or malformed: {}", path.display()))
        })
}
async fn request(method: &str, params: Value, config: Option<&Path>) -> Result<Value> {
    match client(config) {
        | Ok(client) => {
            let reply = client.call::<_, Value>(method, &params).await;
            reply.map_err(|error| eyre!("Daemon request failed: {error}"))
        }
        | Err(error) => Err(error),
    }
}
/// Execute a local or SSH daemon command.
pub async fn run(command: &DaemonCommand, host: Option<&Remote>, offline: bool) -> Result<()> {
    if let Some(host) = host {
        remote::run(command, host, offline)
    } else {
        run_local(command).await
    }
}
async fn run_local(command: &DaemonCommand) -> Result<()> {
    match command {
        | DaemonCommand::VerifyBundle { bundle } => bundle::verify_path(bundle).map(|()| info!("{} verified {}", Label::pass(), bundle.display())),
        | DaemonCommand::Install {
            config,
            bundle,
            linger,
            release_url,
        } => match release_url {
            | Some(_) => Err(eyre!("--release-url requires --host")),
            | None => match bundle {
                | Some(bundle) => {
                    #[cfg(any(target_os = "linux", windows))]
                    let result = install::run(bundle, config, *linger).await;
                    #[cfg(not(any(target_os = "linux", windows)))]
                    let result = {
                        let _ = bundle;
                        Err(eyre!("Signed bundle activation awaits this platform's release bundle"))
                    };
                    result
                }
                | None => lifecycle("install", Some(config), *linger),
            },
        },
        | DaemonCommand::Uninstall => lifecycle("uninstall", None, false),
        | DaemonCommand::Start => lifecycle("start", None, false),
        | DaemonCommand::Stop => lifecycle("stop", None, false),
        | DaemonCommand::Restart => lifecycle("restart", None, false),
        | DaemonCommand::ServiceStatus { config } => match lifecycle("status", None, false) {
            | Ok(()) => {
                assistant_status(config.as_deref()).await;
                Ok(())
            }
            | Err(error) => Err(error),
        },
        | DaemonCommand::List { config } => call("acorn.jobs.list", json!({}), config.as_deref()).await,
        | DaemonCommand::Status { job_id, config } => call("acorn.jobs.status", json!({"jobId":job_id}), config.as_deref()).await,
        | DaemonCommand::History { job_id, limit, config } => {
            call("acorn.jobs.history", json!({"jobId":job_id,"limit":limit}), config.as_deref()).await
        }
        | DaemonCommand::Run { job_id, config } => call("acorn.jobs.run", json!({"jobId":job_id}), config.as_deref()).await,
        | DaemonCommand::Pause { job_id, config } => call("acorn.jobs.pause", json!({"jobId":job_id}), config.as_deref()).await,
        | DaemonCommand::Resume { job_id, config } => call("acorn.jobs.resume", json!({"jobId":job_id}), config.as_deref()).await,
        | DaemonCommand::Reload { config } => call("acorn.jobs.reload", json!({}), config.as_deref()).await,
    }
}
/// Return the assistant service's status, waiting for one that is starting.
async fn settled<F>(mut observe: impl FnMut() -> F) -> Result<Value>
where
    F: Future<Output = Result<Value>>,
{
    let started = Instant::now();
    loop {
        let status = observe().await;
        let is_starting = status
            .as_ref()
            .is_ok_and(|status| status.get("state").and_then(Value::as_str) == Some("starting"));
        if !is_starting || started.elapsed() >= ASSISTANT_WAIT {
            break status;
        }
        tokio::time::sleep(ASSISTANT_POLL).await;
    }
}

#[cfg(test)]
mod tests;
