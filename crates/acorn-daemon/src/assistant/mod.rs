//! Supervision of the assistant service as a separate process.
//!
//! The daemon starts `acorn serve assistant`, records its lifecycle state and last exit, and starts it again after a failure. It never
//! reads, proxies or stores chat traffic.
//!
//! The process gets its settings on standard input, so a restart uses the settings that were validated last, whatever the configuration
//! file holds by then. The daemon keeps that input open while it lives, and the process stops when it closes.
use crate::config::AssistantSettings;
use crate::util::constants::assistant::{GRACE, MAX_STARTUP_BYTES};
use crate::util::constants::env::{AGENT_VARIABLES, PLATFORM_VARIABLES, PROXY_VARIABLES};
use acorn_acre::DaemonRestartPolicy;
use acorn_assistant::Readiness;
use acorn_cmd::{args, cmd};
use command_group::{AsyncCommandGroup, AsyncGroupChild};
#[cfg(unix)]
use command_group::{Signal, UnixChildExt};
use core::net::SocketAddr;
use core::time::Duration;
use schemars::JsonSchema;
use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::{self, ExitStatus, Stdio};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Lines, Take};
use tokio::process::{ChildStdin, ChildStdout, Command};
use tokio::sync::watch;
use tokio::time::{timeout, Instant};
use tracing::{info, warn};

/// Standard output of a starting process.
type StartupLines = Lines<BufReader<Take<ChildStdout>>>;
/// Lifecycle state of the supervised service.
#[derive(Clone, Copy, Debug, Default, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AssistantState {
    /// Disabled, or ended without a failure.
    #[default]
    Stopped,
    /// Waiting to start again after a failure.
    BackingOff,
    /// Not running after a failure; a reload or daemon restart tries again.
    Failed,
    /// Listening.
    Running,
    /// Started, but not listening yet.
    Starting,
}
/// Outcome of running the service once.
enum Attempt {
    /// The process ended without being asked to. `is_stable` tells whether it ran long enough to forget earlier failures.
    Ended { exit: AssistantExit, is_stable: bool },
    /// New settings arrived, or every handle was dropped, and the process was stopped.
    Replaced,
}
/// Why a service process ended.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExitReason {
    /// The process ended by itself or was killed.
    Exited,
    /// The process did not report that it was listening in time, so the daemon stopped it.
    NotReady,
    /// The process could not be started.
    NotStarted,
}
/// Progress of a starting process.
enum Startup {
    /// Standard output closed before the readiness line.
    Closed,
    /// The service is listening. Its pipes stay open for as long as this value lives.
    Ready(SocketAddr, Box<Pipes>),
    /// New settings arrived first.
    Replaced,
    /// The readiness line did not arrive in time.
    TimedOut,
}
/// What the supervisor should be doing.
#[derive(Clone, Debug, Eq, PartialEq)]
enum Work {
    /// Run no service.
    Off,
    /// Run the service with these settings.
    Run(Box<AssistantSettings>),
    /// Stop the service and end supervision.
    Shutdown,
}
/// How the last service process ended.
#[derive(Clone, Copy, Debug, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AssistantExit {
    /// Exit code, if the operating system supplied one.
    pub code: Option<i32>,
    /// Why the process ended.
    pub reason: ExitReason,
}
/// Control over a running [`Supervisor`].
#[derive(Clone, Debug)]
pub struct AssistantHandle {
    observed: watch::Receiver<Observed>,
    requests: watch::Sender<Request>,
}
/// Observed state of the supervised service.
#[derive(Clone, Copy, Debug, Default, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AssistantStatus {
    /// Bound address while the service is running.
    pub address: Option<SocketAddr>,
    /// How the last process ended, unless the daemon stopped it.
    pub last_exit: Option<AssistantExit>,
    /// Lifecycle state.
    pub state: AssistantState,
}
/// Program and configuration of the service process.
#[derive(Clone, Debug)]
pub struct Launcher {
    binary: PathBuf,
    config: PathBuf,
}
/// Status together with the request it answers.
#[derive(Clone, Copy, Debug, Default)]
struct Observed {
    generation: u64,
    status: AssistantStatus,
}
/// Open pipes of a running process.
struct Pipes {
    /// The process stops when this closes, which also happens when the daemon is killed.
    _input: ChildStdin,
    _output: StartupLines,
}
/// Numbered instruction for the supervisor.
#[derive(Clone, Debug)]
struct Request {
    generation: u64,
    work: Work,
}
/// Timing of starts and restarts.
#[derive(Clone, Copy, Debug)]
pub struct RestartLimits {
    /// Failures in a row after which the service is not started again.
    pub failures: u32,
    /// Delay after the first failure. It doubles after each further one.
    pub initial_delay: Duration,
    /// Longest delay between starts.
    pub maximum_delay: Duration,
    /// Time allowed for the readiness line. The service may spend ten seconds of it on the version check of an agent.
    pub ready: Duration,
    /// Running time after which earlier failures no longer count.
    pub stable: Duration,
}
/// Runs the assistant service and starts it again after failures.
#[derive(Debug)]
pub struct Supervisor {
    launcher: Launcher,
    limits: RestartLimits,
    observed: watch::Sender<Observed>,
    requests: watch::Receiver<Request>,
}
impl AssistantExit {
    fn is_success(self) -> bool {
        self.reason == ExitReason::Exited && self.code == Some(0)
    }
    fn new(reason: ExitReason, status: Option<ExitStatus>) -> Self {
        Self {
            code: status.and_then(|status| status.code()),
            reason,
        }
    }
}
impl AssistantHandle {
    /// Run the service with `settings`, or stop it when there are none.
    ///
    /// A service that is already running starts again even when its settings are the same, because the files that hold its secrets may
    /// have changed.
    pub fn apply(&self, settings: Option<&AssistantSettings>) {
        let next = settings.map_or(Work::Off, |settings| Work::Run(Box::new(settings.clone())));
        self.requests.send_if_modified(|current| {
            let is_off_already = current.work == Work::Off && next == Work::Off;
            let is_new = current.work != Work::Shutdown && !is_off_already;
            if is_new {
                current.replace(next);
            }
            is_new
        });
    }
    /// Stop the service and end supervision.
    pub fn shutdown(&self) {
        self.requests.send_modify(|current| current.replace(Work::Shutdown));
    }
    /// Return the observed state. A service that was asked to run counts as starting until the supervisor acts on that.
    #[must_use]
    pub fn status(&self) -> AssistantStatus {
        let requested = {
            let request = self.requests.borrow();
            matches!(request.work, Work::Run(_)).then_some(request.generation)
        };
        let Observed { generation, status } = *self.observed.borrow();
        if requested.is_some_and(|requested| generation < requested) {
            AssistantStatus {
                address: None,
                state: AssistantState::Starting,
                ..status
            }
        } else {
            status
        }
    }
}
impl Attempt {
    /// Describe a process that never served a request.
    fn failed(reason: ExitReason, status: Option<ExitStatus>) -> Self {
        Self::Ended {
            exit: AssistantExit::new(reason, status),
            is_stable: false,
        }
    }
}
impl Launcher {
    /// Build the service process, without a shell and with only the environment variables it needs.
    fn command(&self, settings: &AssistantSettings) -> Command {
        let agent = settings.agent();
        let secrets = settings.variables();
        let environment = env::vars_os().filter(|(name, _)| {
            let name = name.to_string_lossy();
            // Windows ignores the case of variable names, so a parent may pass `SYSTEMROOT`.
            let is_named = |known: &[&str]| {
                known.iter().any(|known| match cfg!(windows) {
                    | true => name.eq_ignore_ascii_case(known),
                    | false => name == *known,
                })
            };
            let is_agent = agent.is_some_and(|agent| is_named(&AGENT_VARIABLES) || is_named(agent.sign_in_variables()));
            let is_platform = is_named(&PLATFORM_VARIABLES);
            let is_proxy = PROXY_VARIABLES.iter().any(|known| name.eq_ignore_ascii_case(known));
            is_agent || is_platform || is_proxy || secrets.contains(&name.as_ref())
        });
        let arguments = args!["--no-local-database", "serve", "assistant", "--supervised", &self.config];
        let spec = cmd!(spec &self.binary, arguments; env: environment).env_clear();
        let mut command = Command::from(process::Command::from(&spec));
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::inherit());
        command
    }
    /// Describe the service run by `binary`, which reads the `.env` file beside the ACRE document at `config`.
    #[must_use]
    pub fn new(binary: PathBuf, config: PathBuf) -> Self {
        Self { binary, config }
    }
}
impl Request {
    /// Ask for something else.
    fn replace(&mut self, work: Work) {
        self.generation = self.generation.saturating_add(1);
        self.work = work;
    }
}
impl Default for RestartLimits {
    fn default() -> Self {
        Self {
            failures: 5,
            initial_delay: Duration::from_secs(1),
            maximum_delay: Duration::from_secs(30),
            ready: Duration::from_secs(30),
            stable: Duration::from_secs(60),
        }
    }
}
impl RestartLimits {
    /// Return the delay before the start that follows `failures` failures in a row, or nothing when it is time to give up.
    fn delay(&self, failures: u32) -> Option<Duration> {
        let factor = 2_u32.saturating_pow(failures.saturating_sub(1));
        (failures < self.failures).then(|| self.initial_delay.saturating_mul(factor).min(self.maximum_delay))
    }
}
impl Supervisor {
    /// Start the service once and wait until it ends or the settings change.
    async fn attempt(&mut self, settings: &AssistantSettings) -> Attempt {
        self.observed.send_modify(|observed| {
            observed.status.address = None;
            observed.status.state = AssistantState::Starting;
        });
        let spawned = self.launcher.command(settings).group().kill_on_drop(true).spawn();
        match spawned {
            | Ok(mut child) => match self.startup(&mut child, settings).await {
                | Startup::Ready(address, _pipes) => {
                    info!(%address, "Assistant service is running");
                    self.observed.send_modify(|observed| {
                        observed.status.address = Some(address);
                        observed.status.state = AssistantState::Running;
                    });
                    let started = Instant::now();
                    let ended = tokio::select! {
                        status = child.wait() => Some(status.ok()),
                        _ = self.requests.changed() => None,
                    };
                    match ended {
                        | Some(status) => {
                            let exit = AssistantExit::new(ExitReason::Exited, status);
                            let is_stable = started.elapsed() >= self.limits.stable;
                            Attempt::Ended { exit, is_stable }
                        }
                        | None => {
                            stop(&mut child).await;
                            Attempt::Replaced
                        }
                    }
                }
                | Startup::Closed => {
                    let status = match timeout(GRACE, child.wait()).await {
                        | Ok(status) => status.ok(),
                        | Err(_) => stop(&mut child).await,
                    };
                    Attempt::failed(ExitReason::Exited, status)
                }
                | Startup::TimedOut => Attempt::failed(ExitReason::NotReady, stop(&mut child).await),
                | Startup::Replaced => {
                    stop(&mut child).await;
                    Attempt::Replaced
                }
            },
            | Err(error) => {
                warn!(%error, "Assistant service could not be started");
                Attempt::failed(ExitReason::NotStarted, None)
            }
        }
    }
    /// Record that no process is running.
    fn finish(&self, state: AssistantState, last_exit: Option<AssistantExit>) {
        self.observed.send_modify(|observed| {
            observed.status = AssistantStatus {
                address: None,
                last_exit,
                state,
            };
        });
    }
    /// Create a supervisor that starts nothing until its handle gives it settings.
    #[must_use]
    pub fn new(launcher: Launcher, limits: RestartLimits) -> (Self, AssistantHandle) {
        let (sender, requests) = watch::channel(Request {
            generation: 0,
            work: Work::Off,
        });
        let (observed, receiver) = watch::channel(Observed::default());
        let handle = AssistantHandle {
            observed: receiver,
            requests: sender,
        };
        (
            Self {
                launcher,
                limits,
                observed,
                requests,
            },
            handle,
        )
    }
    /// Supervise the service until [`AssistantHandle::shutdown`], or until every handle is dropped.
    pub async fn run(mut self) {
        loop {
            let Request { generation, work } = self.requests.borrow_and_update().clone();
            match work {
                | Work::Off => {
                    self.finish(AssistantState::Stopped, None);
                    let _ = self.requests.changed().await;
                }
                | Work::Run(settings) => {
                    self.observed.send_modify(|observed| {
                        observed.generation = generation;
                        observed.status.address = None;
                        observed.status.state = AssistantState::Starting;
                    });
                    self.supervise(&settings).await;
                }
                | Work::Shutdown => break,
            }
            if self.requests.has_changed().is_err() {
                break;
            }
        }
        // Read first: the borrow must end before the status is replaced.
        let last_exit = self.observed.borrow().status.last_exit;
        self.finish(AssistantState::Stopped, last_exit);
    }
    /// Give a new process its settings and wait for its readiness line.
    async fn startup(&mut self, child: &mut AsyncGroupChild, settings: &AssistantSettings) -> Startup {
        let process = child.inner();
        let pipes = process.stdin.take().zip(process.stdout.take());
        let document = settings.document();
        let ready = async {
            match pipes {
                | Some((mut input, stdout)) => {
                    // A process that has already ended closes its output as well, which the loop reports.
                    let _ = input.write_all(document.as_bytes()).await;
                    let _ = input.flush().await;
                    let mut lines = BufReader::new(stdout.take(MAX_STARTUP_BYTES)).lines();
                    loop {
                        match lines.next_line().await {
                            | Ok(Some(line)) => {
                                if let Some(ready) = Readiness::parse(&line) {
                                    let pipes = Box::new(Pipes {
                                        _input: input,
                                        _output: lines,
                                    });
                                    break Startup::Ready(ready.address, pipes);
                                }
                            }
                            | Ok(None) | Err(_) => break Startup::Closed,
                        }
                    }
                }
                | None => Startup::Closed,
            }
        };
        tokio::select! {
            ready = timeout(self.limits.ready, ready) => ready.unwrap_or(Startup::TimedOut),
            _ = self.requests.changed() => Startup::Replaced,
        }
    }
    /// Run the service with one group of settings, starting it again after failures, until the settings change.
    async fn supervise(&mut self, settings: &AssistantSettings) {
        let mut failures = 0_u32;
        loop {
            let (exit, is_stable) = match self.attempt(settings).await {
                | Attempt::Ended { exit, is_stable } => (exit, is_stable),
                | Attempt::Replaced => break,
            };
            failures = if is_stable { 1 } else { failures.saturating_add(1) };
            let delay = match settings.restart() {
                | DaemonRestartPolicy::Never => None,
                | DaemonRestartPolicy::OnFailure => self.limits.delay(failures).filter(|_| !exit.is_success()),
            };
            match delay {
                | Some(delay) => {
                    warn!(code = ?exit.code, reason = ?exit.reason, ?delay, "Assistant service failed and will start again");
                    self.finish(AssistantState::BackingOff, Some(exit));
                    if timeout(delay, self.requests.changed()).await.is_ok() {
                        break;
                    }
                }
                | None => {
                    let state = match exit.is_success() {
                        | true => AssistantState::Stopped,
                        | false => AssistantState::Failed,
                    };
                    warn!(code = ?exit.code, reason = ?exit.reason, ?state, "Assistant service ended");
                    self.finish(state, Some(exit));
                    let _ = self.requests.changed().await;
                    break;
                }
            }
        }
    }
}
/// Ask the process group to stop, then kill whatever is left.
async fn stop(child: &mut AsyncGroupChild) -> Option<ExitStatus> {
    #[cfg(unix)]
    let ended = match child.signal(Signal::SIGTERM) {
        | Ok(()) => timeout(GRACE, child.wait()).await.ok().and_then(Result::ok),
        | Err(_) => None,
    };
    #[cfg(not(unix))]
    let ended = None;
    match ended {
        | Some(status) => Some(status),
        | None => {
            let _ = child.start_kill();
            child.wait().await.ok()
        }
    }
}

#[cfg(test)]
mod tests;
