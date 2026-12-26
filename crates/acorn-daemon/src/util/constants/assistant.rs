//! Limits for supervising the assistant service.
use core::time::Duration;

/// Time the service may take to finish open requests after it is asked to stop. It allows itself five seconds.
pub(crate) const GRACE: Duration = Duration::from_secs(6);
/// Most bytes read from standard output while waiting for the readiness line.
pub(crate) const MAX_STARTUP_BYTES: u64 = 64 * 1024;
