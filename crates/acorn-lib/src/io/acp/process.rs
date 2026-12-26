//! Agent process for the ACP SDK that ends together with every process it started.
//!
//! Agents are often installed behind a launcher, such as the `.cmd` file that npm writes on Windows.
//! The SDK's own process stops only the launcher there, which can leave the agent running after its request.
use acorn_cmd::{args, cmd, CommandSpec};
use agent_client_protocol::{Agent, ByteStreams, Client, ConnectTo, Error};
use alloc::{format, string::String, vec::Vec};
use command_group::{AsyncCommandGroup, AsyncGroupChild};
use core::time::Duration;
use std::{
    ffi::OsString,
    path::PathBuf,
    process::{self, ExitStatus, Stdio},
};
use tokio::{
    io::{AsyncRead, AsyncReadExt},
    process::Command,
    task::JoinHandle,
    time::timeout,
};
use tokio_util::compat::{TokioAsyncReadCompatExt, TokioAsyncWriteCompatExt};

/// Windows flag that keeps a console window from opening for the agent.
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Longest wait for the exit status and last diagnostics of an agent that ended.
const GRACE: Duration = Duration::from_secs(1);
/// Most bytes kept from the end of the agent's standard error.
const TAIL: usize = 4096;
/// Launch data for one agent process.
pub(super) struct AgentProcess {
    pub(super) arguments: Vec<String>,
    pub(super) environment: Vec<(String, String)>,
    pub(super) executable: PathBuf,
    pub(super) withheld: Vec<OsString>,
}
/// A running agent and the processes it started. Dropping it ends them all.
struct ProcessTree {
    child: AsyncGroupChild,
    diagnostics: JoinHandle<String>,
}
impl ConnectTo<Client> for AgentProcess {
    async fn connect_to(self, client: impl ConnectTo<Agent>) -> Result<(), Error> {
        let spec = cmd!(spec &self.executable, args![..self.arguments]; env: self.environment);
        let spec = self.withheld.into_iter().fold(spec, CommandSpec::env_remove);
        let mut command = Command::from(process::Command::from(&spec));
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut group = command.group();
        group.kill_on_drop(true);
        #[cfg(windows)]
        group.creation_flags(CREATE_NO_WINDOW);
        match group.spawn() {
            | Ok(mut child) => {
                let streams = child.inner();
                match (streams.stdin.take(), streams.stdout.take(), streams.stderr.take()) {
                    | (Some(input), Some(output), Some(errors)) => {
                        let diagnostics = tokio::spawn(tail(errors));
                        let mut tree = ProcessTree { child, diagnostics };
                        let transport = ByteStreams::new(input.compat_write(), output.compat());
                        tokio::select! {
                            result = ConnectTo::<Client>::connect_to(transport, client) => match result {
                                | Ok(()) => Ok(()),
                                | Err(why) => {
                                    // The exit status says more than the closed stream that followed from it.
                                    let exit = timeout(GRACE, tree.ended()).await.ok().and_then(Result::err);
                                    Err(exit.unwrap_or(why))
                                }
                            },
                            result = tree.ended() => result,
                        }
                    }
                    | _ => Err(Error::internal_error().data("agent standard streams are unavailable")),
                }
            }
            | Err(why) => Err(Error::into_internal_error(why)),
        }
    }
}
impl Drop for ProcessTree {
    fn drop(&mut self) {
        let _ = self.child.start_kill();
    }
}
impl ProcessTree {
    /// Wait for the agent to exit, then report an unsuccessful status with its last diagnostics.
    async fn ended(&mut self) -> Result<(), Error> {
        match self.child.wait().await {
            | Ok(status) if status.success() => Ok(()),
            | Ok(status) => Err(self.failed(status).await),
            | Err(why) => Err(Error::into_internal_error(why)),
        }
    }
    async fn failed(&mut self, status: ExitStatus) -> Error {
        // A process the agent started may still hold its standard error open.
        let _ = self.child.start_kill();
        let diagnostics = timeout(GRACE, &mut self.diagnostics).await.ok().and_then(Result::ok).unwrap_or_default();
        let separator = if diagnostics.is_empty() { "" } else { ": " };
        Error::internal_error().data(format!("Process exited with {status}{separator}{diagnostics}"))
    }
}
/// Read a stream to its end and return its last bytes as text.
async fn tail(mut stream: impl AsyncRead + Unpin) -> String {
    let mut kept = Vec::new();
    let mut chunk = [0; 1024];
    loop {
        match stream.read(&mut chunk).await {
            | Ok(count) if count > 0 => {
                kept.extend(chunk.iter().take(count));
                let excess = kept.len().saturating_sub(TAIL);
                kept.drain(..excess);
            }
            | Ok(_) | Err(_) => break String::from_utf8_lossy(&kept).trim().to_string(),
        }
    }
}
