//! Limits of the HTTP host, its sessions and its secrets.
use core::time::Duration;

/// Pause after the listener fails, for example because the process has no file descriptor left.
pub(crate) const ACCEPT_PAUSE: Duration = Duration::from_secs(1);
/// Seconds a caller is told to wait while its session is answering.
pub(crate) const BUSY_RETRY: u64 = 5;
/// Longest time spent on a refused body.
pub(crate) const DISCARD_TIME: Duration = Duration::from_secs(5);
/// Time that running requests get to finish after a shutdown signal.
pub(crate) const GRACE: Duration = Duration::from_secs(5);
/// Longest wait for complete request headers, also between two requests on one connection, and for the small body of a
/// session request.
pub(crate) const HEADER_TIME: Duration = Duration::from_secs(10);
/// Longest bearer accepted, in characters.
pub(crate) const MAX_BEARER: usize = 4096;
/// Most connections open at once. macOS lets a process open 256 files by default. Later connections wait for a free place.
pub(crate) const MAX_CONNECTIONS: usize = 200;
/// Largest instruction file of a profile, in bytes.
pub(crate) const MAX_INSTRUCTIONS: usize = 16_384;
/// Longest wait reported to a caller, in seconds.
pub(crate) const MAX_RETRY: u64 = 3600;
/// Most requests of apps in progress at once. The other connections stay free for Oakley.
pub(crate) const MAX_APP_REQUESTS: usize = MAX_CONNECTIONS / 2;
/// Longest secret, in characters.
pub(crate) const MAX_SECRET: usize = 4096;
/// Shortest access bearer, in characters.
pub(crate) const MIN_ACCESS: usize = 32;
/// Period over which requests are counted.
pub(crate) const WINDOW: Duration = Duration::from_secs(60);
