//! Limits, wire names and fixed texts of the assistant service.

/// Limits of the checks that ACORN runs for a research profile.
#[cfg(feature = "server")]
pub(crate) mod check;
/// Limits and names of the wire contract.
pub mod contract;
/// Texts and limits of the fixture provider.
pub(crate) mod fixture;
/// Bounds on the JSON Schemas that callers supply.
#[cfg(feature = "server")]
pub(crate) mod output;
/// Limits of the model providers.
#[cfg(feature = "server")]
pub(crate) mod provider;
/// Limits of the HTTP host, its sessions and its secrets.
#[cfg(feature = "server")]
pub(crate) mod server;
/// Limits and texts of the ACORN tools that a research profile can use.
#[cfg(feature = "server")]
pub(crate) mod tool;
