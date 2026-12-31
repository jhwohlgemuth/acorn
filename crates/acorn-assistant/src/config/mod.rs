//! Runtime configuration, resolved from ACRE settings, command-line overrides, secret files and environment variables.
//!
//! Errors name a setting and never its value.
use crate::{
    contract::{Provenance, ProviderKind, ServiceDescription},
    provider::Agent,
};
use acorn_acre::{util::constants::DEFAULT_BASE_URL, AssistantAgent, AssistantConfiguration, AssistantLimits, AssistantProvider, SecretSource};
use acorn_core::{validation::ValidationError, Location};
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{collections::BTreeSet, sync::Arc};
use core::net::SocketAddr;
use secrecy::{ExposeSecret, SecretString};
use std::{
    env,
    fs::File,
    io::{self, Read},
    path::PathBuf,
};
use thiserror::Error;

/// Longest secret, in characters.
const MAX_SECRET: usize = 4096;
/// Shortest access bearer, in characters.
const MIN_ACCESS: usize = 32;
/// Reason the service cannot start with the given settings.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Agent flags were given for another provider.
    #[error("An agent and its executable apply only to the acp provider; name the agent to use it")]
    AgentFlags,
    /// Endpoint flags were given for another provider.
    #[error("A base URL and provider key apply only to the openai-compatible provider")]
    EndpointFlags,
    /// One or more settings are invalid.
    #[error("{0}")]
    Invalid(ValidationReport),
    /// The acp provider was chosen without an agent.
    #[error("The acp provider needs an agent: claude, codex, copilot or opencode")]
    NoAgent,
    /// Offline mode forbids the configured provider.
    #[error("assistant.provider: offline mode allows only the fixture provider or a loopback base URL")]
    Offline,
    /// A secret could not be read or has the wrong form.
    #[error("{setting}: {reason}")]
    Secret {
        /// Path of the setting.
        setting: &'static str,
        /// What went wrong.
        reason: SecretError,
    },
}
/// Reason a secret cannot be used.
#[derive(Debug, Error)]
pub enum SecretError {
    /// The secret has the wrong length or holds spaces or other unprintable characters.
    #[error("the secret must be {0}-{MAX_SECRET} printable ASCII characters without spaces")]
    Form(usize),
    /// The home directory is unknown, so `~/` cannot be expanded.
    #[error("the home directory is unknown; use an absolute path")]
    Home,
    /// No source is configured.
    #[error("a secret file or environment variable is required")]
    Missing,
    /// The secret file cannot be read.
    #[error("the secret file cannot be read ({0})")]
    Unreadable(io::ErrorKind),
    /// The environment variable is not set.
    #[error("the environment variable is not set")]
    Unset,
}
/// Settings given on the command line. Each one replaces the matching ACRE setting.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Overrides {
    /// File holding the access bearer.
    pub access_file: Option<String>,
    /// Installed agent. Naming one chooses the acp provider.
    pub agent: Option<AssistantAgent>,
    /// Provider base URL. Naming one chooses the openai-compatible provider.
    pub base_url: Option<String>,
    /// Listener address.
    pub bind: Option<SocketAddr>,
    /// Path or command name of the agent's ACP program.
    pub executable: Option<String>,
    /// File holding the provider key.
    pub key_file: Option<String>,
    /// Model name.
    pub model: Option<String>,
    /// Allowed browser origins. An empty list keeps the configured origins.
    pub origins: Vec<String>,
    /// Notice shown before consent, in place of the default one.
    pub privacy_notice: Option<String>,
    /// Provider kind.
    pub provider: Option<ProviderKind>,
}
/// Validated settings with their secrets loaded. `Debug` output redacts the secrets.
#[derive(Clone, Debug)]
pub struct ServiceConfig {
    access: SecretString,
    pub(crate) agent: Option<Arc<dyn Agent>>,
    bind: SocketAddr,
    pub(crate) description: ServiceDescription,
    pub(crate) limits: AssistantLimits,
    origins: BTreeSet<String>,
    pub(crate) upstream: Option<Upstream>,
}
/// Fixed endpoint, model and key of the OpenAI-compatible provider. Callers never choose them.
#[derive(Clone, Debug)]
pub(crate) struct Upstream {
    /// Base URL without a trailing slash.
    pub(crate) base_url: String,
    /// Provider key.
    pub(crate) key: Option<SecretString>,
    /// Model name.
    pub(crate) model: String,
}
impl Overrides {
    /// Replace the settings of `document`, or the default settings when there is no document.
    ///
    /// The configured privacy notice, provider key and model belong to the configured endpoint.
    /// When the overrides send messages somewhere else, all three are dropped and must be given again.
    pub fn apply(self, document: Option<AssistantConfiguration>) -> Result<AssistantConfiguration, ConfigError> {
        let configured = document.unwrap_or_default();
        let kind = self.kind(&configured.provider);
        let has_agent_flags = self.agent.is_some() || self.executable.is_some();
        let has_endpoint_flags = self.base_url.is_some() || self.key_file.is_some();
        match kind {
            | ProviderKind::Acp | ProviderKind::Fixture if has_endpoint_flags => Err(ConfigError::EndpointFlags),
            | ProviderKind::Fixture | ProviderKind::OpenaiCompatible if has_agent_flags => Err(ConfigError::AgentFlags),
            | ProviderKind::Acp => self.agent(&configured.provider),
            | ProviderKind::Fixture => Ok(self.fixture(&configured.provider)),
            | ProviderKind::OpenaiCompatible => Ok(self.endpoint(&configured.provider)),
        }
        .map(|provider| {
            let is_same = provider.is_same_destination(&configured.provider);
            AssistantConfiguration {
                access: self.access_file.map(|file| SecretSource::File { file }).or(configured.access),
                bind: self.bind.map_or(configured.bind, |bind| bind.to_string()),
                limits: configured.limits,
                origins: if self.origins.is_empty() { configured.origins } else { self.origins },
                privacy_notice: self.privacy_notice.or(configured.privacy_notice.filter(|_| is_same)),
                provider,
            }
        })
    }
    /// Merge the agent flags. The executable and model of one agent mean nothing to another.
    fn agent(&self, configured: &AssistantProvider) -> Result<AssistantProvider, ConfigError> {
        let (current, executable, model) = match configured {
            | AssistantProvider::Acp { agent, executable, model } => (Some(*agent), executable.clone(), model.clone()),
            | AssistantProvider::Fixture { .. } | AssistantProvider::OpenaiCompatible { .. } => (None, None, None),
        };
        self.agent.or(current).ok_or(ConfigError::NoAgent).map(|agent| {
            let is_same = current == Some(agent);
            AssistantProvider::Acp {
                agent,
                executable: self.executable.clone().or(executable.filter(|_| is_same)),
                model: self.model.clone().or(model.filter(|_| is_same)),
            }
        })
    }
    /// Merge the endpoint flags. A configured key and model are sent only to the configured endpoint.
    fn endpoint(&self, configured: &AssistantProvider) -> AssistantProvider {
        let (current, key, model) = match configured {
            | AssistantProvider::OpenaiCompatible { base_url, key, model } => (Some(base_url), key.clone(), model.clone()),
            | AssistantProvider::Acp { .. } | AssistantProvider::Fixture { .. } => (None, None, None),
        };
        let is_same = self.base_url.as_ref().is_none_or(|url| Some(url) == current);
        let base_url = self.base_url.as_ref().or(current).cloned();
        let key_file = self.key_file.clone().map(|file| SecretSource::File { file });
        AssistantProvider::OpenaiCompatible {
            base_url: base_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
            key: key_file.or(key.filter(|_| is_same)),
            model: self.model.clone().or(model.filter(|_| is_same)),
        }
    }
    fn fixture(&self, configured: &AssistantProvider) -> AssistantProvider {
        let model = match configured {
            | AssistantProvider::Fixture { model } => model.clone(),
            | AssistantProvider::Acp { .. } | AssistantProvider::OpenaiCompatible { .. } => None,
        };
        AssistantProvider::Fixture {
            model: self.model.clone().or(model),
        }
    }
    /// The provider kind these flags lead to. Naming an agent or a base URL is enough to choose its provider.
    fn kind(&self, configured: &AssistantProvider) -> ProviderKind {
        let agent = self.agent.map(|_| ProviderKind::Acp);
        let endpoint = self.base_url.as_ref().map(|_| ProviderKind::OpenaiCompatible);
        self.provider.or(agent).or(endpoint).unwrap_or_else(|| ProviderKind::from(configured))
    }
}
impl From<&AssistantProvider> for ProviderKind {
    fn from(provider: &AssistantProvider) -> Self {
        match provider {
            | AssistantProvider::Acp { .. } => Self::Acp,
            | AssistantProvider::Fixture { .. } => Self::Fixture,
            | AssistantProvider::OpenaiCompatible { .. } => Self::OpenaiCompatible,
        }
    }
}
impl ServiceConfig {
    /// Return the bearer that opens sessions.
    #[must_use]
    pub const fn access(&self) -> &SecretString {
        &self.access
    }
    /// Return the listener address.
    #[must_use]
    pub const fn bind(&self) -> SocketAddr {
        self.bind
    }
    /// Return what the browser shows before asking for consent.
    #[must_use]
    pub const fn description(&self) -> &ServiceDescription {
        &self.description
    }
    /// Check that the service stays on this computer.
    pub fn offline(self) -> Result<Self, ConfigError> {
        let is_local = match self.description.provenance.provider {
            | ProviderKind::Acp => false,
            | ProviderKind::Fixture => true,
            | ProviderKind::OpenaiCompatible => self.upstream.as_ref().is_some_and(Upstream::is_loopback),
        };
        if is_local {
            Ok(self)
        } else {
            Err(ConfigError::Offline)
        }
    }
    /// Return the browser origins allowed to call the service.
    #[must_use]
    pub const fn origins(&self) -> &BTreeSet<String> {
        &self.origins
    }
    /// Validate the settings and load their secrets.
    pub fn resolve(configuration: &AssistantConfiguration) -> Result<Self, ConfigError> {
        let invalid = |report| ConfigError::Invalid(ValidationReport::new().merge("assistant", report));
        let bind = configuration.validate().map_err(invalid).and_then(|()| {
            configuration
                .bind
                .parse::<SocketAddr>()
                .map_err(|_| invalid(ValidationReport::from_error("bind", ValidationError::new("address"))))
        });
        let access = |bind| {
            secret(configuration.access.as_ref(), "assistant.access", MIN_ACCESS).and_then(|access| {
                access.map(|access| (bind, access)).ok_or(ConfigError::Secret {
                    setting: "assistant.access",
                    reason: SecretError::Missing,
                })
            })
        };
        bind.and_then(access).and_then(|(bind, access)| {
            Upstream::resolve(&configuration.provider).map(|upstream| Self {
                access,
                agent: None,
                bind,
                description: ServiceDescription {
                    data_handling: configuration.privacy_notice().into_owned(),
                    provenance: Provenance {
                        model: configuration.provider.label().into_owned(),
                        provider: ProviderKind::from(&configuration.provider),
                    },
                },
                limits: configuration.limits,
                origins: configuration.origins.iter().cloned().collect(),
                upstream,
            })
        })
    }
    /// Answer through `agent`. A service configured for an agent cannot start without it.
    #[must_use]
    pub fn with_agent(self, agent: Arc<dyn Agent>) -> Self {
        Self { agent: Some(agent), ..self }
    }
}
impl Upstream {
    /// Whether the endpoint is on this computer.
    pub(crate) fn is_loopback(&self) -> bool {
        !Location::from(self.base_url.as_str()).is_non_loopback_http_or_https()
    }
    fn resolve(provider: &AssistantProvider) -> Result<Option<Self>, ConfigError> {
        match provider {
            | AssistantProvider::Acp { .. } | AssistantProvider::Fixture { .. } => Ok(None),
            | AssistantProvider::OpenaiCompatible { base_url, key, .. } => {
                let base_url = base_url.trim_end_matches('/').to_string();
                let model = provider.model().into_owned();
                secret(key.as_ref(), "assistant.provider.key", 1).map(|key| Some(Self { base_url, key, model }))
            }
        }
    }
}
/// Replace a leading `~/` with the home directory.
fn expand(file: &str) -> Result<PathBuf, SecretError> {
    match file.strip_prefix("~/") {
        | Some(rest) => env::home_dir().map(|home| home.join(rest)).ok_or(SecretError::Home),
        | None => Ok(PathBuf::from(file)),
    }
}
fn is_secret(value: &str, min: usize) -> bool {
    (min..=MAX_SECRET).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_graphic())
}
/// Read a secret file, stopping just past the longest secret so a wrong path cannot exhaust memory.
fn read_file(file: &str) -> Result<String, SecretError> {
    const LIMIT: u64 = 2 * MAX_SECRET as u64;
    expand(file).and_then(|path| {
        let mut contents = String::new();
        File::open(path)
            .and_then(|file| file.take(LIMIT).read_to_string(&mut contents))
            .map(|_| contents.trim().to_string())
            .map_err(|why| SecretError::Unreadable(why.kind()))
    })
}
/// Load and check the secret for one setting.
fn secret(source: Option<&SecretSource>, setting: &'static str, min: usize) -> Result<Option<SecretString>, ConfigError> {
    source
        .map(|source| match source {
            | SecretSource::Environment { env } => env::var(env.name()).map_err(|_| SecretError::Unset),
            | SecretSource::File { file } => read_file(file),
        })
        .transpose()
        .map(|value| value.map(SecretString::from))
        .and_then(|value| match value {
            | Some(value) if !is_secret(value.expose_secret(), min) => Err(SecretError::Form(min)),
            | value => Ok(value),
        })
        .map_err(|reason| ConfigError::Secret { setting, reason })
}

#[cfg(test)]
mod tests;
