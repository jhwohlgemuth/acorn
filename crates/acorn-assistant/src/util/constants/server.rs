//! Limits of the HTTP host, its sessions and its secrets.
use super::contract::BODY_LIMIT;
use core::time::Duration;

/// Pause after the listener fails, for example because the process has no file descriptor left.
pub(crate) const ACCEPT_PAUSE: Duration = Duration::from_secs(1);
/// Seconds a caller is told to wait while its session is answering.
pub(crate) const BUSY_RETRY: u64 = 5;
/// Most bytes read and dropped from a refused body: twice the largest body, so a client that sends a little too much can read why.
pub(crate) const DISCARD_LIMIT: usize = 2 * BODY_LIMIT;
/// Longest time spent on a refused body.
pub(crate) const DISCARD_TIME: Duration = Duration::from_secs(5);
/// Time that running requests get to finish after a shutdown signal.
pub(crate) const GRACE: Duration = Duration::from_secs(5);
/// Longest wait for complete request headers, also between two requests on one connection.
pub(crate) const HEADER_TIME: Duration = Duration::from_secs(10);
/// Longest bearer accepted, in characters.
pub(crate) const MAX_BEARER: usize = 4096;
/// Most connections open at once. macOS lets a process open 256 files by default. Later connections wait for a free place.
pub(crate) const MAX_CONNECTIONS: usize = 200;
/// Longest wait reported to a caller, in seconds.
pub(crate) const MAX_RETRY: u64 = 3600;
/// Longest secret, in characters.
pub(crate) const MAX_SECRET: usize = 4096;
/// Shortest access bearer, in characters.
pub(crate) const MIN_ACCESS: usize = 32;
/// Period over which requests are counted.
pub(crate) const WINDOW: Duration = Duration::from_secs(60);
