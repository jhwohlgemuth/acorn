#![doc = include_str!("../README.md")]
#![cfg_attr(not(any(feature = "std", test)), no_std)]
#[cfg(any(feature = "alloc", test))]
extern crate alloc;
#[cfg(feature = "server")]
mod config;
#[cfg(feature = "alloc")]
pub mod contract;
#[cfg(feature = "alloc")]
pub mod fixture;
#[cfg(feature = "alloc")]
mod proposal;
#[cfg(feature = "server")]
mod provider;
#[cfg(feature = "alloc")]
mod readiness;
#[cfg(feature = "server")]
mod server;
#[cfg(feature = "alloc")]
pub mod util;
#[cfg(feature = "server")]
pub use config::{ConfigError, Overrides, SecretError, ServiceConfig};
#[cfg(feature = "server")]
pub use provider::{Agent, AgentError, AgentReply, ProviderError};
#[cfg(feature = "alloc")]
pub use readiness::Readiness;
#[cfg(feature = "server")]
pub use server::{session::generate_bearer, Assistant};

#[cfg(test)]
mod tests;
