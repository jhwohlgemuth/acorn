//! Oakley's assistant service in the foreground.
use crate::{cli::arguments::ServeAssistant, commands::daemon, io::write_stdout};
use acorn::io::{config::ApplicationConfiguration, InputOutput};
use acorn::util::constants::app::{APPLICATION, ORGANIZATION, QUALIFIER};
use acorn_acre::{AssistantConfiguration, AssistantProvider, SecretSource};
use acorn_assistant::{generate_bearer, Assistant, Overrides, ServiceConfig};
use acorn_core::Location;
use acorn_host::terminal::Label;
use agent::{withheld_variables, InstalledAgent};
use alloc::sync::Arc;
use color_eyre::eyre::{eyre, Report, Result};
use core::future::pending;
use directories::ProjectDirs;
use lookup::Registries;
use secrecy::ExposeSecret;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
use std::{
    env,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{self, BufRead, ErrorKind, IsTerminal, Read, Write},
    path::{Path, PathBuf},
    thread,
};
use tokio::{net::TcpListener, signal, sync::oneshot};
use tracing::{info, warn};

mod agent;
mod lookup;

/// Name of the generated access bearer file in the ACORN data directory.
const ACCESS_FILE: &str = "assistant-access";
/// Most bytes of settings read from a supervising process.
const MAX_SETTINGS: u64 = 1024 * 1024;
/// Resolves when the supervising process is gone.
type Orphaned = oneshot::Receiver<()>;
/// Configuration file to use.
#[derive(Debug, Eq, PartialEq)]
enum Document {
    /// Found in the current folder. A project from someone else can bring one along.
    Found(PathBuf),
    /// Named by the user, or kept in their own configuration folder. There may be none.
    Own(Option<PathBuf>),
}
/// Settings that are ready to serve.
struct Launch {
    /// File holding the access bearer, when it comes from a file.
    access_file: Option<String>,
    config: ServiceConfig,
}
impl Document {
    /// Choose the given file, then one in the `project` folder under a default name, then the user's own.
    fn discover(given: Option<PathBuf>, project: &Path, own: Option<PathBuf>) -> Self {
        let found = given
            .is_none()
            .then(|| ApplicationConfiguration::resolve_in(&None, project))
            .flatten()
            .filter(|path| own.as_ref() != Some(path));
        found.map_or_else(|| Self::Own(given.or(own)), Self::Found)
    }
    fn path(&self) -> Option<&Path> {
        match self {
            | Self::Found(path) => Some(path),
            | Self::Own(path) => path.as_deref(),
        }
    }
}
impl Launch {
    /// Merge the flags over the configuration, and create a private access bearer in `directory` when neither names one.
    ///
    /// A configuration that was only found in the current folder may not name a program, a secret, an instruction file or a provider on
    /// another computer.
    fn prepare(arguments: &ServeAssistant, document: &Document, directory: &Path, offline: bool) -> Result<Self> {
        let application = match document {
            | Document::Found(path) => ApplicationConfiguration::read(path.clone()),
            | Document::Own(path) => ApplicationConfiguration::load(path),
        };
        application
            .and_then(|application| Overrides::from(arguments).apply(application.assistant).map_err(Report::from))
            .and_then(|settings| match document {
                | Document::Own(path) => Self::resolve(settings, path.as_deref(), directory, offline),
                | Document::Found(path) => {
                    let unconfirmed = arguments.unconfirmed(&settings).join(", ");
                    if unconfirmed.is_empty() {
                        Self::resolve(settings, None, directory, offline)
                    } else {
                        let path = path.display();
                        let reason = "A configuration that is only found in the current folder may come from someone else";
                        Err(eyre!(
                            "{path} sets {unconfirmed}. {reason}. If you trust it, name it: acorn serve assistant \"{path}\""
                        ))
                    }
                }
            })
    }
    /// Load the secrets of complete settings, creating a private access bearer in `directory` when they name none.
    ///
    /// An agent may use the sign-in from the `.env` file beside the configuration `file`.
    fn resolve(settings: AssistantConfiguration, file: Option<&Path>, directory: &Path, offline: bool) -> Result<Self> {
        let access = match settings.access.clone() {
            | Some(access) => Ok(access),
            | None => access_file(directory).map(|file| SecretSource::File { file }),
        };
        access
            .map(Some)
            .map(|access| AssistantConfiguration { access, ..settings })
            .and_then(|settings| {
                let access_file = match &settings.access {
                    | Some(SecretSource::File { file }) => Some(file.clone()),
                    | Some(SecretSource::Environment { .. }) | None => None,
                };
                let resolved = ServiceConfig::resolve(&settings).and_then(|config| {
                    if offline && config.has_lookups() {
                        warn!("{} offline mode turns the lookups of profiles off", Label::warning());
                    }
                    if offline {
                        config.offline()
                    } else if config.has_lookups() {
                        Ok(config.with_lookups(Arc::new(Registries)))
                    } else {
                        Ok(config)
                    }
                });
                resolved
                    .map_err(Report::from)
                    .and_then(|config| match &settings.provider {
                        | AssistantProvider::Acp { agent, executable, model } => {
                            let program = executable.as_ref().map(PathBuf::from);
                            let secret = secret_variable(&settings).map(OsString::from);
                            let withheld = withheld_variables(*agent, file).into_iter().chain(secret).collect();
                            InstalledAgent::start(*agent, program, model.clone(), withheld).map(|installed| {
                                let prepared = if config.has_profiles() {
                                    config.with_profile_agent(Arc::new(installed.separate()))
                                } else {
                                    config
                                };
                                prepared.with_agent(Arc::new(installed))
                            })
                        }
                        | AssistantProvider::Fixture { .. } | AssistantProvider::OpenaiCompatible { .. } => Ok(config),
                    })
                    .map(|config| Self { access_file, config })
            })
    }
    /// Announce the service on `listener`, then answer requests until ctrl-c or `SIGTERM`, or until the supervising process is gone.
    ///
    /// On a terminal, standard output shows what to enter in Oakley's settings. Otherwise it carries the readiness line for a supervising
    /// process, after the access bearer when `print_access` asks for it.
    async fn serve(self, listener: TcpListener, print_access: bool, orphaned: Option<Orphaned>) -> Result<()> {
        let is_terminal = io::stdout().is_terminal() && orphaned.is_none();
        let access = self.config.access().clone();
        let origins = self.config.origins().iter().cloned().collect::<Vec<_>>().join(", ");
        let service = Assistant::new(self.config).map_err(Report::from).and_then(|assistant| {
            let ready = assistant.readiness(&listener).map_err(Report::from);
            ready.and_then(|ready| {
                serde_json::to_string(&ready)
                    .map(|line| (assistant, ready.address, line))
                    .map_err(Report::from)
            })
        });
        match service {
            | Ok((assistant, address, line)) => {
                info!("{} assistant service at http://{address}", Label::run());
                info!("{} allowed origins: {origins}", Label::using());
                if let Some(file) = &self.access_file {
                    info!("{} access bearer in {file}", Label::using());
                }
                let output = match (is_terminal, print_access) {
                    | (true, _) => connection(&address.to_string(), access.expose_secret()),
                    | (false, true) => format!("{}\n{line}\n", access.expose_secret()),
                    | (false, false) => format!("{line}\n"),
                };
                write_stdout(output);
                assistant.serve(listener, shutdown(orphaned)).await;
                Ok(())
            }
            | Err(why) => Err(why),
        }
    }
}
impl From<&ServeAssistant> for Overrides {
    fn from(arguments: &ServeAssistant) -> Self {
        Self {
            access_file: arguments.access_file.clone(),
            agent: arguments.agent,
            base_url: arguments.base_url.clone(),
            bind: arguments.bind,
            executable: arguments.executable.clone(),
            key_file: arguments.provider_key_file.clone(),
            model: arguments.model.clone(),
            origins: arguments.origins.clone(),
            privacy_notice: arguments.privacy_notice.clone(),
            profiles: arguments.profiles.clone(),
            provider: arguments.provider,
        }
    }
}
impl ServeAssistant {
    /// Name the settings that come from the configuration, not from a flag, and run a program, use a secret, send a file to a model or
    /// send messages elsewhere.
    fn unconfirmed(&self, settings: &AssistantConfiguration) -> Vec<String> {
        let (base_url, executable, key) = match &settings.provider {
            | AssistantProvider::Acp { executable, .. } => (false, executable.is_some() && self.executable.is_none(), false),
            | AssistantProvider::Fixture { .. } => (false, false, false),
            | AssistantProvider::OpenaiCompatible { base_url, key, .. } => {
                let is_remote = Location::from(base_url).is_non_loopback_http_or_https();
                (
                    is_remote && self.base_url.is_none(),
                    false,
                    key.is_some() && self.provider_key_file.is_none(),
                )
            }
        };
        let profiles = settings.profiles.iter().flat_map(|(name, profile)| {
            let fields = [("instructions", profile.instructions.is_some()), ("lookups", profile.lookups)];
            let set = fields.into_iter().filter(|(_, is_set)| *is_set);
            set.map(move |(field, _)| format!("profiles.{name}.{field}"))
        });
        [
            ("access", settings.access.is_some() && self.access_file.is_none()),
            ("provider.baseUrl", base_url),
            ("provider.executable", executable),
            ("provider.key", key),
        ]
        .into_iter()
        .filter(|(_, is_set)| *is_set)
        .map(|(name, _)| name.to_string())
        .chain(profiles)
        .collect()
    }
}
/// Return the file holding the generated access bearer, creating it for its owner only on first use.
fn access_file(directory: &Path) -> Result<String> {
    let path = directory.join(ACCESS_FILE);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    options.mode(0o600);
    let opened = fs::create_dir_all(directory).and_then(|()| options.open(&path));
    let created = match opened {
        | Ok(mut file) => {
            let bearer = generate_bearer().map_err(|_| eyre!("Cannot generate an access bearer"));
            let written = bearer.and_then(|bearer| file.write_all(bearer.expose_secret().as_bytes()).map_err(Report::from));
            written.inspect_err(|_| {
                // An empty file would be reused, and refused, on every later start.
                let _ = fs::remove_file(&path);
            })
        }
        | Err(why) if why.kind() == ErrorKind::AlreadyExists => Ok(()),
        | Err(why) => Err(eyre!("Cannot create the access bearer file {} — {why}", path.display())),
    };
    created.and_then(|()| text(path))
}
/// What a person enters in Oakley's settings to reach the service at `address`.
fn connection(address: &str, bearer: &str) -> String {
    [
        String::new(),
        "In ACORN, open Settings > Oakley assistant and connect with:".to_string(),
        format!("  Service origin  http://{address}"),
        format!("  Access bearer   {bearer}"),
        String::new(),
        "Press Ctrl+C to stop.".to_string(),
        String::new(),
    ]
    .join("\n")
}
/// Return the configuration that acornd uses, or another one under a default name in the user's configuration `directory`.
fn own_configuration(directory: &Path) -> Option<PathBuf> {
    let shared = daemon::config_path(None).inspect_err(|why| warn!("{} acornd's configuration is unknown: {why}", Label::warning()));
    shared
        .ok()
        .filter(|path| path.is_file())
        .or_else(|| ApplicationConfiguration::resolve_in(&None, directory))
}
/// Serve the assistant from the merged flags and configuration.
pub async fn run(arguments: &ServeAssistant, offline: bool) -> Result<()> {
    let launch = ProjectDirs::from(QUALIFIER, ORGANIZATION, APPLICATION)
        .ok_or_else(|| eyre!("ACORN application directories are unavailable"))
        .and_then(|directories| {
            let data = directories.data_local_dir();
            if arguments.supervised {
                supervised(&arguments.config).and_then(|(settings, orphaned)| {
                    Launch::resolve(settings, arguments.config.as_deref(), data, offline).map(|launch| (launch, Some(orphaned)))
                })
            } else {
                let project = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                let document = Document::discover(arguments.config.clone(), &project, own_configuration(directories.config_dir()));
                if let Some(path) = document.path() {
                    info!("{} configuration {}", Label::using(), path.display());
                }
                Launch::prepare(arguments, &document, data, offline).map(|launch| (launch, None))
            }
        });
    match launch {
        | Ok((launch, orphaned)) => {
            let address = launch.config.bind();
            match TcpListener::bind(address).await {
                | Ok(listener) => launch.serve(listener, arguments.print_access, orphaned).await,
                | Err(why) => Err(eyre!("Cannot listen on {address} — {why}")),
            }
        }
        | Err(why) => Err(why),
    }
}
/// Return the name of the environment variable that holds the access bearer, if one does.
fn secret_variable(settings: &AssistantConfiguration) -> Option<&str> {
    match &settings.access {
        | Some(SecretSource::Environment { env }) => Some(env.name()),
        | Some(SecretSource::File { .. }) | None => None,
    }
}
/// Resolve on ctrl-c, on `SIGTERM` where the platform has it, or when the supervising process is gone.
async fn shutdown(orphaned: Option<Orphaned>) {
    let orphaned = async {
        match orphaned {
            | Some(orphaned) => {
                // The sender is only ever dropped, so either outcome means that standard input closed.
                let _ = orphaned.await;
            }
            | None => pending().await,
        }
    };
    let signalled = async {
        #[cfg(unix)]
        match signal::unix::signal(signal::unix::SignalKind::terminate()) {
            | Ok(mut terminate) => {
                tokio::select! {
                    _ = signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            | Err(_) => {
                let _ = signal::ctrl_c().await;
            }
        }
        #[cfg(not(unix))]
        let _ = signal::ctrl_c().await;
    };
    tokio::select! {
        () = orphaned => {}
        () = signalled => {}
    }
}
/// Take the settings that a supervising process writes to standard input, and watch that input for its end.
///
/// The `.env` file beside `config` still supplies variables, but the configuration itself is not read: it may have changed since the
/// supervising process checked it.
fn supervised(config: &Option<PathBuf>) -> Result<(AssistantConfiguration, Orphaned)> {
    let mut line = String::new();
    let received = io::stdin().lock().take(MAX_SETTINGS).read_line(&mut line).map_err(Report::from);
    received
        .and_then(|_| serde_json::from_str(&line).map_err(|why| eyre!("The supervising process sent unusable settings — {why}")))
        .and_then(|settings| ApplicationConfiguration::load_deployment_env(config).map(|()| settings))
        .map(|settings| {
            let (sender, orphaned) = oneshot::channel::<()>();
            // A plain thread, because the runtime would wait for a blocking read of its own when the service stops.
            thread::spawn(move || {
                let _ = io::copy(&mut io::stdin().lock(), &mut io::sink());
                drop(sender);
            });
            (settings, orphaned)
        })
}
fn text(path: PathBuf) -> Result<String> {
    path.into_os_string()
        .into_string()
        .map_err(|path| eyre!("The access bearer path is not valid text: {}", path.display()))
}

#[cfg(test)]
mod tests;
