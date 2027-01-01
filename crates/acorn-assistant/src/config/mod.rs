//! Runtime configuration, resolved from ACRE settings, command-line overrides, secret files and environment variables.
//!
//! Errors name a setting and never its value.
use crate::{
    contract::{
        profile::{ProfileDescription, ProfileKind},
        Provenance, ProviderKind, ServiceDescription,
    },
    provider::Agent,
    tool::Lookups,
    util::constants::{
        contract::{BODY_LIMIT, QUESTION_LIMIT},
        server::{MAX_INSTRUCTIONS, MAX_SECRET, MIN_ACCESS},
    },
};
use acorn_acre::{
    util::constants::DEFAULT_BASE_URL, AssistantAgent, AssistantConfiguration, AssistantInstructions, AssistantLimits, AssistantProfile,
    AssistantProfileKind, AssistantProvider, SecretSource,
};
use acorn_core::{validation::ValidationError, Location};
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use core::net::SocketAddr;
use secrecy::{ExposeSecret, SecretString};
use std::{
    env,
    fs::File,
    io::{self, Read},
    path::PathBuf,
};
use thiserror::Error;

/// Reason the service cannot start with the given settings.
#[derive(Debug, Error)]
pub enum ConfigError {
    /// Agent flags were given for another provider.
    #[error("An agent and its executable apply only to the acp provider; name the agent to use it")]
    AgentFlags,
    /// Endpoint flags were given for another provider.
    #[error("A base URL and provider key apply only to the openai-compatible provider")]
    EndpointFlags,
    /// The instruction file of a profile could not be read or has the wrong form.
    #[error("assistant.profiles.{profile}.instructions.file: {reason}")]
    Instructions {
        /// Name of the profile.
        profile: String,
        /// What went wrong.
        reason: InstructionsError,
    },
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
    /// A profile was asked for that is neither configured nor built in.
    #[error("There is no profile named {0}. Configure it in assistant.profiles, or use general or research")]
    UnknownProfile(String),
}
/// Reason an instruction file cannot be used.
#[derive(Debug, Error)]
pub enum InstructionsError {
    /// The file is blank.
    #[error("the file is empty")]
    Empty,
    /// The file is not UTF-8.
    #[error("the file is not UTF-8 text")]
    Encoding,
    /// The home directory is unknown, so `~/` cannot be expanded.
    #[error("the home directory is unknown; use an absolute path")]
    Home,
    /// The file is too large.
    #[error("the file is larger than {MAX_INSTRUCTIONS} bytes")]
    Oversized,
    /// The file cannot be read.
    #[error("the file cannot be read ({0})")]
    Unreadable(io::ErrorKind),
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
    /// Names of the profiles to serve, configured or built in. An empty list keeps the configured profiles.
    pub profiles: Vec<String>,
    /// Provider kind.
    pub provider: Option<ProviderKind>,
}
/// A profile with its instruction file loaded.
#[derive(Clone, Debug)]
pub(crate) struct ProfileSettings {
    /// What apps learn about the profile.
    pub(crate) description: ProfileDescription,
    /// The operator's text, held as a secret so that no log or error repeats it.
    pub(crate) instructions: Option<SecretString>,
}
/// Validated settings with their secrets loaded. `Debug` output redacts the secrets.
#[derive(Clone, Debug)]
pub struct ServiceConfig {
    access: SecretString,
    pub(crate) agent: Option<Arc<dyn Agent>>,
    bind: SocketAddr,
    pub(crate) description: ServiceDescription,
    pub(crate) limits: AssistantLimits,
    pub(crate) lookups: Option<Arc<dyn Lookups>>,
    origins: BTreeSet<String>,
    pub(crate) profile_agent: Option<Arc<dyn Agent>>,
    pub(crate) profiles: BTreeMap<String, ProfileSettings>,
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
        .and_then(|provider| self.profiles(&configured.profiles).map(|profiles| (provider, profiles)))
        .map(|(provider, profiles)| {
            let is_same = provider.is_same_destination(&configured.provider);
            AssistantConfiguration {
                access: self.access_file.map(|file| SecretSource::File { file }).or(configured.access),
                bind: self.bind.map_or(configured.bind, |bind| bind.to_string()),
                limits: configured.limits,
                origins: if self.origins.is_empty() { configured.origins } else { self.origins },
                privacy_notice: self.privacy_notice.or(configured.privacy_notice.filter(|_| is_same)),
                profiles,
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
    /// Choose the named profiles. A name means its configured profile, then the built-in one for that use.
    fn profiles(&self, configured: &BTreeMap<String, AssistantProfile>) -> Result<BTreeMap<String, AssistantProfile>, ConfigError> {
        if self.profiles.is_empty() {
            Ok(configured.clone())
        } else {
            let chosen = self.profiles.iter().map(|name| {
                let built_in = || name.parse::<AssistantProfileKind>().ok().map(AssistantProfile::new);
                let profile = configured.get(name).cloned().or_else(built_in);
                profile
                    .map(|profile| (name.clone(), profile))
                    .ok_or_else(|| ConfigError::UnknownProfile(name.clone()))
            });
            chosen.collect()
        }
    }
}
impl From<AssistantProfileKind> for ProfileKind {
    fn from(kind: AssistantProfileKind) -> Self {
        match kind {
            | AssistantProfileKind::General => Self::General,
            | AssistantProfileKind::Research => Self::Research,
        }
    }
}
impl ProfileSettings {
    /// Load the instruction file of the profile called `name`.
    fn resolve(name: &str, profile: &AssistantProfile) -> Result<Self, ConfigError> {
        let bytes = |limit: u32| usize::try_from(limit).unwrap_or(usize::MAX);
        let read = |AssistantInstructions::File { file }: &AssistantInstructions| read_instructions(file);
        let file = profile.instructions.as_ref().map(read);
        let loaded = file.transpose().map_err(|reason| ConfigError::Instructions {
            profile: name.to_string(),
            reason,
        });
        loaded.map(|instructions| Self {
            description: ProfileDescription {
                data_bytes: bytes(profile.data_bytes),
                deadline_ms: profile.deadline_ms,
                kind: ProfileKind::from(profile.kind),
                lookups: profile.lookups,
                message_bytes: bytes(profile.message_bytes),
                name: name.to_string(),
                title: profile.title.clone().unwrap_or_else(|| name.to_string()),
            },
            instructions: instructions.map(SecretString::from),
        })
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
    /// Return the largest request body, in bytes.
    ///
    /// JSON writes a quotation mark, a backslash or a line break as two bytes, so each byte of a raised message limit counts twice.
    pub(crate) fn body_limit(&self) -> usize {
        let largest = self.profiles.values().map(|profile| profile.description.message_bytes).max();
        let raised = largest.unwrap_or_default().saturating_sub(QUESTION_LIMIT);
        raised.saturating_mul(2).saturating_add(BODY_LIMIT)
    }
    /// Return what the browser shows before asking for consent.
    #[must_use]
    pub const fn description(&self) -> &ServiceDescription {
        &self.description
    }
    /// Whether a profile may look things up in public research registries.
    #[must_use]
    pub fn has_lookups(&self) -> bool {
        self.profiles.values().any(|profile| profile.description.lookups)
    }
    /// Whether apps other than Oakley can open a session.
    #[must_use]
    pub fn has_profiles(&self) -> bool {
        !self.profiles.is_empty()
    }
    /// Check that the service stays on this computer, and turn the lookups of its profiles off.
    pub fn offline(mut self) -> Result<Self, ConfigError> {
        let is_local = match self.description.provenance.provider {
            | ProviderKind::Acp => false,
            | ProviderKind::Fixture => true,
            | ProviderKind::OpenaiCompatible => self.upstream.as_ref().is_some_and(Upstream::is_loopback),
        };
        if is_local {
            self.profiles.values_mut().for_each(|profile| profile.description.lookups = false);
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
        let profiles = |(bind, access)| {
            let loaded = configuration
                .profiles
                .iter()
                .map(|(name, profile)| ProfileSettings::resolve(name, profile).map(|settings| (name.clone(), settings)));
            loaded.collect::<Result<BTreeMap<_, _>, _>>().map(|profiles| (bind, access, profiles))
        };
        bind.and_then(access).and_then(profiles).and_then(|(bind, access, profiles)| {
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
                lookups: None,
                origins: configuration.origins.iter().cloned().collect(),
                profile_agent: None,
                profiles,
                upstream,
            })
        })
    }
    /// Answer Oakley through `agent`. A service configured for an agent cannot start without it.
    #[must_use]
    pub fn with_agent(self, agent: Arc<dyn Agent>) -> Self {
        Self { agent: Some(agent), ..self }
    }
    /// Look things up through `lookups`. A service with a profile that may do so cannot start without it.
    #[must_use]
    pub fn with_lookups(self, lookups: Arc<dyn Lookups>) -> Self {
        Self {
            lookups: Some(lookups),
            ..self
        }
    }
    /// Answer other apps through `agent`. A service configured for an agent and with profiles cannot start without it.
    ///
    /// Requests of other apps can take half an hour, so this agent must not share its places with Oakley's.
    #[must_use]
    pub fn with_profile_agent(self, agent: Arc<dyn Agent>) -> Self {
        Self {
            profile_agent: Some(agent),
            ..self
        }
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
///
/// Returns nothing when the path needs a home directory that is unknown.
fn expand(file: &str) -> Option<PathBuf> {
    match file.strip_prefix("~/") {
        | Some(rest) => env::home_dir().map(|home| home.join(rest)),
        | None => Some(PathBuf::from(file)),
    }
}
fn is_secret(value: &str, min: usize) -> bool {
    (min..=MAX_SECRET).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_graphic())
}
/// Read a secret file, stopping just past the longest secret so a wrong path cannot exhaust memory.
fn read_file(file: &str) -> Result<String, SecretError> {
    const LIMIT: u64 = 2 * MAX_SECRET as u64;
    expand(file).ok_or(SecretError::Home).and_then(|path| {
        let mut contents = String::new();
        File::open(path)
            .and_then(|file| file.take(LIMIT).read_to_string(&mut contents))
            .map(|_| contents.trim().to_string())
            .map_err(|why| SecretError::Unreadable(why.kind()))
    })
}
/// Read the instruction file of a profile, stopping just past the limit so a wrong path cannot exhaust memory.
fn read_instructions(file: &str) -> Result<String, InstructionsError> {
    const LIMIT: u64 = MAX_INSTRUCTIONS as u64 + 1;
    let contents = expand(file).ok_or(InstructionsError::Home).and_then(|path| {
        let mut contents = Vec::new();
        File::open(path)
            .and_then(|file| file.take(LIMIT).read_to_end(&mut contents))
            .map(|_| contents)
            .map_err(|why| InstructionsError::Unreadable(why.kind()))
    });
    contents.and_then(|contents| {
        if contents.len() > MAX_INSTRUCTIONS {
            Err(InstructionsError::Oversized)
        } else {
            match String::from_utf8(contents) {
                | Ok(text) if text.trim().is_empty() => Err(InstructionsError::Empty),
                | Ok(text) => Ok(text),
                | Err(_) => Err(InstructionsError::Encoding),
            }
        }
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
