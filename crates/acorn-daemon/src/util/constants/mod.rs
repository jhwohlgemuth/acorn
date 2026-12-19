//! Constants for daemon identity and installation.

/// Application and launchd constants.
pub mod app;
/// Windows owner-only protection constants.
pub mod protection;
/// Windows Service Control Manager registration constants.
#[cfg(windows)]
pub mod service;
