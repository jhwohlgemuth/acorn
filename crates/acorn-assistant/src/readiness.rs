//! The line that tells a supervising process the service is listening.
use crate::contract::ProviderKind;
use alloc::string::{String, ToString};
use core::net::SocketAddr;
use serde::{Deserialize, Serialize};

/// Event name of the readiness line.
const EVENT: &str = "ready";
/// Service name of the readiness line.
const SERVICE: &str = "acorn-assistant";
/// Readiness line, written to standard output as one JSON object.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Readiness {
    event: String,
    service: String,
    /// Bound address. It holds the real port when the configured port is `0`.
    pub address: SocketAddr,
    /// Configured provider kind.
    pub provider: ProviderKind,
}
impl Readiness {
    /// Describe a service listening on `address`.
    #[must_use]
    pub fn new(address: SocketAddr, provider: ProviderKind) -> Self {
        Self {
            event: EVENT.to_string(),
            service: SERVICE.to_string(),
            address,
            provider,
        }
    }
    /// Parse one line of the service's standard output.
    ///
    /// ### Examples
    /// ```ignore
    /// use acorn_assistant::Readiness;
    ///
    /// let line = r#"{"event":"ready","service":"acorn-assistant","address":"127.0.0.1:8787","provider":"fixture"}"#;
    /// assert_eq!(Readiness::parse(line).map(|ready| ready.address.port()), Some(8787));
    /// assert!(Readiness::parse("starting").is_none());
    /// ```
    #[must_use]
    pub fn parse(line: &str) -> Option<Self> {
        serde_json::from_str::<Self>(line)
            .ok()
            .filter(|ready| ready.event == EVENT && ready.service == SERVICE)
    }
}
