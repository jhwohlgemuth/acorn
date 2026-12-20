//! Owner-verified Windows named-pipe control channel for a local daemon.
//!
//! The daemon creates the pipe as its first instance, with a protected DACL that admits only its own account and SYSTEM, and it rejects remote clients.
//! Before a client writes the bearer token it sends a random nonce, and the server must answer with an HMAC of that nonce keyed by the daemon token.
//! Only a holder of the owner-only token can answer, so a pipe another account created while the daemon was stopped never receives the token.
//! Neither end reads the other's process account: an unelevated client cannot open a service process, and an unelevated daemon cannot open an elevated client.
use crate::util::constants::pipe::{HANDSHAKE_TIMEOUT, NONCE_BYTES, PROOF_BYTES, PROOF_CONTEXT};
use axum::serve::Listener;
use core::time::Duration;
use interprocess::os::windows::named_pipe::tokio::{PipeListener, PipeStream};
use interprocess::os::windows::named_pipe::{pipe_mode, PipeListenerOptions};
use interprocess::os::windows::security_descriptor::SecurityDescriptor;
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::io;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tracing::warn;
use widestring::U16CString;

/// A byte-mode duplex pipe connection.
pub type ControlStream = PipeStream<pipe_mode::Bytes, pipe_mode::Bytes>;
/// Accepts pipe connections, which the DACL limits to the listener's account and SYSTEM, and proves the daemon token to each.
pub struct OwnerPipeListener {
    inner: PipeListener<pipe_mode::Bytes, pipe_mode::Bytes>,
    token: String,
}
impl Listener for OwnerPipeListener {
    type Io = ControlStream;
    type Addr = u32;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        loop {
            match self.accept_proven().await {
                | Ok(accepted) => break accepted,
                | Err(error) if error.kind() == io::ErrorKind::TimedOut => warn!(%error, "Local daemon pipe client did not complete the challenge"),
                | Err(error) => {
                    warn!(%error, "Local daemon pipe accept failed");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }
    /// The listener has no network address; this reports the serving process ID.
    fn local_addr(&self) -> io::Result<Self::Addr> {
        Ok(std::process::id())
    }
}
impl OwnerPipeListener {
    /// Create the first instance of `name`, admitting only `account` and SYSTEM, and refusing remote clients.
    ///
    /// Creation fails when any process already serves `name`, so the daemon never shares a squatted pipe.
    pub fn bind(name: &str, account: &str, token: &str) -> io::Result<Self> {
        security_descriptor(account).and_then(|descriptor| {
            PipeListenerOptions::new()
                .path(name)
                .accept_remote(false)
                .security_descriptor(Some(descriptor))
                .create_tokio_duplex::<pipe_mode::Bytes>()
                .map(|inner| Self {
                    inner,
                    token: token.to_string(),
                })
        })
    }
    async fn accept_proven(&self) -> io::Result<(ControlStream, u32)> {
        let accepted = self
            .inner
            .accept()
            .await
            .and_then(|stream| stream.client_process_id().map(|client| (stream, client)));
        match accepted {
            | Ok((mut stream, client)) => answer_challenge(&mut stream, &self.token).await.map(|()| (stream, client)),
            | Err(error) => Err(error),
        }
    }
}
/// Read the client's nonce and answer with the token proof.
async fn answer_challenge(stream: &mut ControlStream, token: &str) -> io::Result<()> {
    let exchange = async {
        let mut nonce = [0_u8; NONCE_BYTES];
        let received = stream.read_exact(&mut nonce).await;
        match received {
            | Ok(_) => stream.write_all(proof(token, &nonce).as_ref()).await,
            | Err(error) => Err(error),
        }
    };
    within_handshake(exchange).await
}
/// Send a fresh nonce and verify the server's proof in constant time.
async fn challenge_server(stream: &mut ControlStream, token: &str) -> io::Result<()> {
    let mut nonce = [0_u8; NONCE_BYTES];
    let filled = SystemRandom::new()
        .fill(&mut nonce)
        .map_err(|_| io::Error::other("Cannot generate a local daemon pipe challenge"));
    let exchange = async {
        let sent = match filled {
            | Ok(()) => stream.write_all(&nonce).await,
            | Err(error) => Err(error),
        };
        let mut answer = [0_u8; PROOF_BYTES];
        let received = match sent {
            | Ok(()) => stream.read_exact(&mut answer).await.map(|_| ()),
            | Err(error) => Err(error),
        };
        received.and_then(|()| verify_proof(token, &nonce, &answer))
    };
    within_handshake(exchange).await
}
/// Connect to `name` and require its server to prove it holds `token` before returning the stream.
///
/// Only the random nonce is written before the proof is verified; the caller writes the bearer afterward on the same stream.
pub async fn connect_verified(name: &str, token: &str) -> io::Result<ControlStream> {
    let connected = ControlStream::connect_by_path(name).await.map_err(missing_daemon);
    match connected {
        | Ok(mut stream) => challenge_server(&mut stream, token).await.map(|()| stream),
        | Err(error) => Err(error),
    }
}
/// Account SID of the current process.
pub fn current_account() -> io::Result<String> {
    process_account(std::process::id())
}
/// Explain a missing pipe as a stopped daemon.
fn missing_daemon(error: io::Error) -> io::Error {
    let message = "no daemon is serving local control; start it with `acornd start`";
    match error.kind() {
        | io::ErrorKind::NotFound => io::Error::new(io::ErrorKind::NotFound, message),
        | _ => error,
    }
}
/// Name the control pipe for one account and configured RPC port.
#[must_use]
pub fn pipe_name(account: &str, port: u16) -> String {
    format!(r"\\.\pipe\acornd-{account}-rpc-{port}")
}
/// Account SID of a process, read from its token.
pub fn process_account(pid: u32) -> io::Result<String> {
    let process = Pid::from_u32(pid);
    let mut system = System::new();
    let refresh = ProcessRefreshKind::nothing().with_user(UpdateKind::Always);
    system.refresh_processes_specifics(ProcessesToUpdate::Some(&[process]), true, refresh);
    system
        .process(process)
        .and_then(|found| found.user_id())
        .map(|user| user.to_string())
        .ok_or_else(|| io::Error::new(io::ErrorKind::PermissionDenied, "Cannot read the account of a local daemon pipe peer"))
}
/// HMAC-SHA256 of the proof context and `nonce`, keyed by the daemon token.
fn proof(token: &str, nonce: &[u8]) -> hmac::Tag {
    let key = hmac::Key::new(hmac::HMAC_SHA256, token.as_bytes());
    hmac::sign(&key, &[PROOF_CONTEXT, nonce].concat())
}
/// Protected DACL granting full pipe access to `account` and SYSTEM only.
#[must_use]
pub fn sddl(account: &str) -> String {
    format!("D:P(A;;GA;;;{account})(A;;GA;;;SY)")
}
fn security_descriptor(account: &str) -> io::Result<SecurityDescriptor> {
    U16CString::from_str(sddl(account))
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))
        .and_then(|sddl| SecurityDescriptor::deserialize(&sddl))
}
fn verify_proof(token: &str, nonce: &[u8], answer: &[u8]) -> io::Result<()> {
    let key = hmac::Key::new(hmac::HMAC_SHA256, token.as_bytes());
    hmac::verify(&key, &[PROOF_CONTEXT, nonce].concat(), answer).map_err(|_| {
        io::Error::new(
            io::ErrorKind::PermissionDenied,
            "Local daemon pipe server did not prove it holds the daemon token",
        )
    })
}
/// Bound one side of the challenge by [`HANDSHAKE_TIMEOUT`](crate::util::constants::pipe::HANDSHAKE_TIMEOUT).
async fn within_handshake(exchange: impl core::future::Future<Output = io::Result<()>>) -> io::Result<()> {
    tokio::time::timeout(HANDSHAKE_TIMEOUT, exchange)
        .await
        .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "Local daemon pipe challenge timed out"))
        .and_then(|result| result)
}

#[cfg(test)]
mod tests;
