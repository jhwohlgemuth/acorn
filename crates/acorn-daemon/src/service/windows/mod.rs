//! Windows Service Control Manager host for acornd.
use acorn_daemon::{run_until, DaemonError};
use alloc::sync::Arc;
use core::sync::atomic::{AtomicBool, Ordering};
use core::time::Duration;
use std::path::PathBuf;
use std::process;
use std::sync::{mpsc, Mutex};
use std::thread::{self, JoinHandle};
use thiserror::Error;
use tokio::runtime;
use tokio::sync::oneshot;
use windows_services::{Command, Service};

const STOP_TIMEOUT: Duration = Duration::from_secs(20);
type HostResult<T> = Result<T, HostError>;
type Exit = fn(i32);
type Runner = fn(PathBuf, oneshot::Receiver<()>) -> HostResult<()>;
#[derive(Debug, Error)]
pub(crate) enum HostError {
    #[error("Windows service control dispatcher failed: {0}")]
    Dispatch(&'static str),
    #[error("Windows service host state is unavailable")]
    HostState,
    #[error("acornd is already running under the Windows service host")]
    AlreadyRunning,
    #[error("cannot initialize the Windows service runtime: {0}")]
    Runtime(#[source] std::io::Error),
    #[error("cannot deliver the Windows service stop request")]
    ShutdownSignal,
    #[error("acornd did not stop within the Windows service timeout")]
    StopTimedOut,
    #[error("the Windows service worker ended without a result")]
    WorkerDisconnected,
    #[error("the Windows service worker panicked")]
    WorkerPanicked,
    #[error(transparent)]
    Daemon(#[from] DaemonError),
}
struct Host {
    config: PathBuf,
    exit: Exit,
    failure: Option<HostError>,
    runner: Runner,
    stop_timeout: Duration,
    worker: Option<Worker>,
}
struct Worker {
    completed: mpsc::Receiver<HostResult<()>>,
    exit: Exit,
    handle: JoinHandle<()>,
    shutdown: Option<oneshot::Sender<()>>,
    stopping: Arc<AtomicBool>,
}
impl Host {
    fn new(config: PathBuf) -> Self {
        Self::with(config, run_daemon, exit_process, STOP_TIMEOUT)
    }
    fn with(config: PathBuf, runner: Runner, exit: Exit, stop_timeout: Duration) -> Self {
        Self {
            config,
            exit,
            failure: None,
            runner,
            stop_timeout,
            worker: None,
        }
    }
    fn handle(&mut self, command: Command) -> HostResult<()> {
        match command {
            | Command::Start => self.start(),
            | Command::Stop => self.stop(),
            | Command::Pause | Command::Resume | Command::Extended(_) => Ok(()),
        }
    }
    fn record(&mut self, command: Command) {
        if self.failure.is_none() {
            if let Err(error) = self.handle(command) {
                self.failure = Some(error);
            }
        }
    }
    fn start(&mut self) -> HostResult<()> {
        match self.worker {
            | Some(_) => Err(HostError::AlreadyRunning),
            | None => {
                self.worker = Some(Worker::start(self.config.clone(), self.runner, self.exit));
                Ok(())
            }
        }
    }
    fn stop(&mut self) -> HostResult<()> {
        self.worker.take().map_or(Ok(()), |worker| worker.stop(self.stop_timeout))
    }
}
impl Worker {
    fn start(config: PathBuf, runner: Runner, exit: Exit) -> Self {
        let (shutdown_sender, shutdown_receiver) = oneshot::channel();
        let (completed_sender, completed_receiver) = mpsc::channel();
        let stopping = Arc::new(AtomicBool::new(false));
        let worker_stopping = Arc::clone(&stopping);
        let handle = thread::spawn(move || {
            let result = runner(config, shutdown_receiver);
            let _ = completed_sender.send(result);
            if !worker_stopping.load(Ordering::Acquire) {
                exit(exitcode::SOFTWARE);
            }
        });
        Self {
            completed: completed_receiver,
            exit,
            handle,
            shutdown: Some(shutdown_sender),
            stopping,
        }
    }
    fn stop(mut self, timeout: Duration) -> HostResult<()> {
        self.stopping.store(true, Ordering::Release);
        let signaled = self
            .shutdown
            .take()
            .ok_or(HostError::ShutdownSignal)
            .and_then(|sender| sender.send(()).map_err(|_| HostError::ShutdownSignal));
        signaled.and_then(|()| match self.completed.recv_timeout(timeout) {
            | Ok(result) => self.handle.join().map_err(|_| HostError::WorkerPanicked).and(result),
            | Err(mpsc::RecvTimeoutError::Disconnected) => self
                .handle
                .join()
                .map_err(|_| HostError::WorkerPanicked)
                .and(Err(HostError::WorkerDisconnected)),
            | Err(mpsc::RecvTimeoutError::Timeout) => {
                (self.exit)(exitcode::SOFTWARE);
                Err(HostError::StopTimedOut)
            }
        })
    }
}
fn exit_process(code: i32) {
    process::exit(code)
}
/// Run acornd under Windows Service Control Manager.
pub(crate) fn run(config: PathBuf) -> HostResult<()> {
    let host = Mutex::new(Host::new(config));
    let mut service = Service::new();
    service.can_stop();
    let dispatched = service.run(|_, command| {
        if let Ok(mut host) = host.lock() {
            host.record(command);
        }
    });
    drop(service);
    match host.into_inner() {
        | Ok(host) => match host.failure {
            | Some(error) => Err(error),
            | None => dispatched.map_err(HostError::Dispatch),
        },
        | Err(_) => Err(HostError::HostState),
    }
}
fn run_daemon(config: PathBuf, shutdown: oneshot::Receiver<()>) -> HostResult<()> {
    runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(HostError::Runtime)
        .and_then(|runtime| {
            runtime
                .block_on(run_until(config, async move { shutdown.await.map_err(std::io::Error::other) }))
                .map_err(HostError::Daemon)
        })
}

#[cfg(test)]
mod tests;
