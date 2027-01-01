//! Limits, wire names and fixed texts of the assistant service.

/// Limits and names of the wire contract.
pub mod contract;
/// Texts and limits of the fixture provider.
pub(crate) mod fixture;
/// Limits of the model providers.
#[cfg(feature = "server")]
pub(crate) mod provider;
/// Limits of the HTTP host, its sessions and its secrets.
#[cfg(feature = "server")]
pub(crate) mod server;
