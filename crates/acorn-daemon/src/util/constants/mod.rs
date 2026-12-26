//! Constants for daemon identity and installation.

/// Application and launchd constants.
pub mod app;
/// Limits for supervising the assistant service.
pub(crate) mod assistant;
/// Environment variable names passed to supervised processes.
pub(crate) mod env;
/// Windows owner-only protection constants.
pub mod protection;
/// Windows Service Control Manager registration constants.
#[cfg(windows)]
pub mod service;
