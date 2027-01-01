//! Portable configuration for the Oakley assistant service.
//!
//! Validation here is pure: it checks shapes, ranges and URLs without reading a secret or contacting a provider. A secret is always
//! named by file path or environment reference, never written in the document.
use crate::{
    mcp::is_secure_http_url,
    util::constants::{
        env::{CLAUDE_SIGN_IN, CODEX_SIGN_IN, COPILOT_SIGN_IN, OPENCODE_SIGN_IN},
        DEFAULT_BASE_URL, DEFAULT_BIND, DEFAULT_MODEL, DEFAULT_ORIGIN, DEFAULT_PROFILE_DATA_BYTES, DEFAULT_PROFILE_DEADLINE_MS,
        DEFAULT_PROFILE_MESSAGE_BYTES, FIXTURE_MODEL, FIXTURE_PRIVACY_NOTICE, MAX_MODEL, MAX_PRIVACY_NOTICE, MAX_PROFILES, MAX_PROFILE_NAME,
        MAX_PROFILE_TITLE, PROFILE_DATA_BYTES, PROFILE_DEADLINE_MS, PROFILE_MESSAGE_BYTES,
    },
    EnvironmentReference,
};
use acorn_core::{validation::ValidationError, Location};
use acorn_schema::validation::{Validate, ValidationReport};
use alloc::{
    borrow::Cow,
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::{fmt, net::SocketAddr, ops::RangeInclusive};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Agent installed beside the assistant service. The service starts it for each request, over the Agent Client Protocol (ACP).
///
/// It displays as the product name. Settings and command options use the lowercase name, which `&'static str::from` returns.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, strum::EnumString, strum::IntoStaticStr, strum::VariantNames)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum AssistantAgent {
    /// Claude Code, through `claude-agent-acp`.
    Claude,
    /// OpenAI Codex, through `codex-acp`.
    Codex,
    /// GitHub Copilot CLI.
    Copilot,
    /// OpenCode.
    OpenCode,
}
/// Where the text that an operator adds to a profile is read from. There is no form for inline text, and no error repeats any.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, untagged)]
pub enum AssistantInstructions {
    /// Read the text from a file when the service starts.
    File {
        /// Path of a UTF-8 text file of at most 16 KiB. A leading `~/` is the home directory.
        file: String,
    },
}
/// What an assistant profile is for.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize, strum::EnumString)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum AssistantProfileKind {
    /// Chat, with data in the caller's own form on request.
    General,
    /// Tasks whose answers quote the documents the caller sends.
    Research,
}
/// Model provider answering assistant requests. Browsers can never choose or change it.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case", rename_all_fields = "camelCase", tag = "type")]
pub enum AssistantProvider {
    /// An agent installed beside the service, signed in to its own account. It answers without tools.
    Acp {
        /// Agent to start.
        agent: AssistantAgent,
        /// Path or command name of the agent's ACP program. Defaults to the agent's usual command.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        executable: Option<String>,
        /// Model to ask the agent for, written as the agent lists it. Defaults to the agent's own choice.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    /// Deterministic replies without network access.
    Fixture {
        /// Reported model name. Defaults to `fixture-1`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
    /// An OpenAI-compatible Chat Completions endpoint.
    OpenaiCompatible {
        /// Base URL: HTTPS, or HTTP on loopback. Defaults to Ollama on this computer, `http://127.0.0.1:11434/v1`.
        #[serde(default = "default_base_url")]
        base_url: String,
        /// Optional provider key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        key: Option<SecretSource>,
        /// Model requested from the provider. Defaults to `llama3.1:8b` at the default base URL and is required at any other.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        model: Option<String>,
    },
}
/// Where a secret is read from when the service starts. There is no form for an inline value.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, untagged)]
pub enum SecretSource {
    /// Read the secret from an environment variable.
    Environment {
        /// Reference written as `${NAME}`.
        env: EnvironmentReference,
    },
    /// Read the secret from a file.
    File {
        /// File path. A leading `~/` is the home directory.
        file: String,
    },
}
/// Assistant service settings shared by `acorn serve assistant` and acornd.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct AssistantConfiguration {
    /// Bearer that browsers exchange for a session. When omitted, the service generates one in the ACORN data directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access: Option<SecretSource>,
    /// Listener address with a literal IP address.
    pub bind: String,
    /// Session, deadline and rate limits.
    pub limits: AssistantLimits,
    /// Exact browser origins allowed to call the service. Defaults to the published ACORN web app.
    pub origins: Vec<String>,
    /// Notice shown before consent, in place of the default one that says where messages go.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub privacy_notice: Option<String>,
    /// Assistants that apps other than Oakley can open by name. There are none by default.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub profiles: BTreeMap<String, AssistantProfile>,
    /// Model provider. Defaults to Ollama on this computer.
    pub provider: AssistantProvider,
}
/// Session, deadline and rate limits for the assistant service.
#[derive(Clone, Copy, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct AssistantLimits {
    /// Sessions created per minute with the access bearer, from 1 to 1000.
    pub access_rate: u32,
    /// Milliseconds before a chat request times out, from 100 to 60000.
    pub deadline_ms: u32,
    /// Sessions held at once, from 1 to 10000.
    pub max_sessions: u32,
    /// Chat requests per minute in one session, from 1 to 1000.
    pub session_rate: u32,
    /// Seconds before an idle session expires, from 60 to 1800.
    pub session_seconds: u32,
}
/// An assistant that apps other than Oakley can open by name.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AssistantProfile {
    /// Bytes of the largest structured reply, from 65536 to 524288. Defaults to 65536.
    #[serde(default = "default_data_bytes")]
    pub data_bytes: u32,
    /// Milliseconds before a request times out, from 100 to 1800000. Defaults to 120000.
    #[serde(default = "default_deadline_ms")]
    pub deadline_ms: u32,
    /// Text that follows the built-in instructions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<AssistantInstructions>,
    /// What the profile is for.
    #[serde(rename = "use")]
    pub kind: AssistantProfileKind,
    /// Whether ACORN may look things up in public research registries for a research profile, which sends them short search words from a request.
    // Defaults to false.
    #[serde(default)]
    pub lookups: bool,
    /// Bytes of the largest message, from 8192 to 2097152. Defaults to 8192.
    #[serde(default = "default_message_bytes")]
    pub message_bytes: u32,
    /// Name for people, of 1 to 128 characters. Defaults to the profile's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}
impl AssistantAgent {
    /// Return the variables that can hold or locate the agent's sign-in. No other agent receives them.
    #[must_use]
    pub const fn sign_in_variables(self) -> &'static [&'static str] {
        match self {
            | Self::Claude => &CLAUDE_SIGN_IN,
            | Self::Codex => &CODEX_SIGN_IN,
            | Self::Copilot => &COPILOT_SIGN_IN,
            | Self::OpenCode => &OPENCODE_SIGN_IN,
        }
    }
}
impl fmt::Display for AssistantAgent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            | Self::Claude => "Claude",
            | Self::Codex => "Codex",
            | Self::Copilot => "GitHub Copilot",
            | Self::OpenCode => "OpenCode",
        })
    }
}
impl AssistantConfiguration {
    /// Return the configured privacy notice, or the default one for the provider.
    #[must_use]
    pub fn privacy_notice(&self) -> Cow<'_, str> {
        self.privacy_notice
            .as_deref()
            .map_or_else(|| self.provider.privacy_notice(), Cow::Borrowed)
    }
}
impl Default for AssistantConfiguration {
    fn default() -> Self {
        Self {
            access: None,
            bind: DEFAULT_BIND.to_string(),
            limits: AssistantLimits::default(),
            origins: vec![DEFAULT_ORIGIN.to_string()],
            privacy_notice: None,
            profiles: BTreeMap::new(),
            provider: AssistantProvider::default(),
        }
    }
}
impl Validate for AssistantConfiguration {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        if self.bind.parse::<SocketAddr>().is_err() {
            report.add(
                "bind",
                ValidationError::new("address").with_message("Assistant bind must be an IP address and port, such as 127.0.0.1:8787"),
            );
        }
        if self.origins.is_empty() {
            report.add(
                "origins",
                ValidationError::new("required").with_message("At least one browser origin must be allowed"),
            );
        }
        self.origins
            .iter()
            .enumerate()
            .filter(|(_, origin)| !is_exact_origin(origin))
            .for_each(|(index, _)| {
                report.add(
                    format!("origins[{index}]"),
                    ValidationError::new("origin").with_message("Origins must be exact HTTPS origins, or HTTP on loopback, without a path"),
                );
            });
        if !is_bounded(&self.privacy_notice(), MAX_PRIVACY_NOTICE) {
            report.add(
                "privacyNotice",
                ValidationError::new("length").with_message("The privacy notice must have 1-512 characters"),
            );
        }
        if self.access.as_ref().is_some_and(|source| !source.is_named()) {
            report.add("access.file", SecretSource::unnamed());
        }
        if self.profiles.len() > MAX_PROFILES {
            report.add(
                "profiles",
                ValidationError::new("length").with_message(format!("At most {MAX_PROFILES} profiles can be configured")),
            );
        }
        let provider = self.provider.validate().err().unwrap_or_default();
        let limits = self.limits.validate().err().unwrap_or_default();
        let merged = report.merge("provider", provider).merge("limits", limits);
        self.profiles
            .iter()
            .fold(merged, |report, (name, profile)| {
                let path = format!("profiles.{name}");
                let problem = ValidationError::new("name")
                    .with_message("A profile name has 1-64 lowercase letters, digits and hyphens, and starts with a letter");
                let named = (!is_profile_name(name)).then(|| ValidationReport::from_error("", problem));
                let invalid = profile.validate().err().unwrap_or_default();
                report.merge(&path, named.unwrap_or_default()).merge(&path, invalid)
            })
            .finish()
    }
}
impl Default for AssistantLimits {
    fn default() -> Self {
        Self {
            access_rate: 30,
            deadline_ms: 60_000,
            max_sessions: 256,
            session_rate: 20,
            session_seconds: 1800,
        }
    }
}
impl Validate for AssistantLimits {
    fn validate(&self) -> Result<(), ValidationReport> {
        let checks: [(&str, u32, RangeInclusive<u32>); 5] = [
            ("accessRate", self.access_rate, 1..=1000),
            ("deadlineMs", self.deadline_ms, 100..=60_000),
            ("maxSessions", self.max_sessions, 1..=10_000),
            ("sessionRate", self.session_rate, 1..=1000),
            ("sessionSeconds", self.session_seconds, 60..=1800),
        ];
        out_of_range(checks).finish()
    }
}
impl AssistantProfile {
    /// Create a profile with the default limits and no instructions of its own.
    #[must_use]
    pub const fn new(kind: AssistantProfileKind) -> Self {
        Self {
            data_bytes: DEFAULT_PROFILE_DATA_BYTES,
            deadline_ms: DEFAULT_PROFILE_DEADLINE_MS,
            instructions: None,
            kind,
            lookups: false,
            message_bytes: DEFAULT_PROFILE_MESSAGE_BYTES,
            title: None,
        }
    }
}
impl Validate for AssistantProfile {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = out_of_range([
            ("dataBytes", self.data_bytes, PROFILE_DATA_BYTES),
            ("deadlineMs", self.deadline_ms, PROFILE_DEADLINE_MS),
            ("messageBytes", self.message_bytes, PROFILE_MESSAGE_BYTES),
        ]);
        if self.lookups && self.kind != AssistantProfileKind::Research {
            report.add(
                "lookups",
                ValidationError::new("lookups").with_message("Only a research profile can look things up"),
            );
        }
        if self.title.as_ref().is_some_and(|title| !is_bounded(title, MAX_PROFILE_TITLE)) {
            report.add(
                "title",
                ValidationError::new("length").with_message("A profile title must have 1-128 characters"),
            );
        }
        let is_unnamed = |AssistantInstructions::File { file }: &AssistantInstructions| file.trim().is_empty();
        if self.instructions.as_ref().is_some_and(is_unnamed) {
            report.add(
                "instructions.file",
                ValidationError::new("required").with_message("Instruction file path must not be empty"),
            );
        }
        report.finish()
    }
}
impl AssistantProvider {
    /// Whether messages go to the same place, whatever the model or key.
    #[must_use]
    pub fn is_same_destination(&self, other: &Self) -> bool {
        match (self, other) {
            | (Self::Acp { agent, .. }, Self::Acp { agent: other, .. }) => agent == other,
            | (Self::Fixture { .. }, Self::Fixture { .. }) => true,
            | (Self::OpenaiCompatible { base_url, .. }, Self::OpenaiCompatible { base_url: other, .. }) => base_url == other,
            | (Self::Acp { .. } | Self::Fixture { .. } | Self::OpenaiCompatible { .. }, _) => false,
        }
    }
    /// Return the model name reported to browsers: an agent's name, with its model when one is configured, or the requested model.
    #[must_use]
    pub fn label(&self) -> Cow<'_, str> {
        match (self, self.model()) {
            | (Self::Acp { agent, model: Some(_), .. }, name) => Cow::Owned(format!("{agent} ({name})")),
            | (_, name) => name,
        }
    }
    /// Return the model requested from the provider. It is empty when a required name is missing, and an agent's name when it chooses.
    #[must_use]
    pub fn model(&self) -> Cow<'_, str> {
        let (Self::Acp { model, .. } | Self::Fixture { model } | Self::OpenaiCompatible { model, .. }) = self;
        match (model, self) {
            | (Some(model), _) => Cow::Borrowed(model),
            | (None, Self::Acp { agent, .. }) => Cow::Owned(agent.to_string()),
            | (None, Self::Fixture { .. }) => Cow::Borrowed(FIXTURE_MODEL),
            | (None, Self::OpenaiCompatible { base_url, .. }) if base_url.trim_end_matches('/') == DEFAULT_BASE_URL => Cow::Borrowed(DEFAULT_MODEL),
            | (None, Self::OpenaiCompatible { .. }) => Cow::Borrowed(""),
        }
    }
    /// Say where messages go, for a service whose operator has not.
    fn privacy_notice(&self) -> Cow<'static, str> {
        match self {
            | Self::Acp { agent, .. } => {
                let route = "on the computer that runs the assistant service, then to the model provider it is signed in to";
                Cow::Owned(format!("Messages go to {agent} {route}. Both may keep a history."))
            }
            | Self::Fixture { .. } => Cow::Borrowed(FIXTURE_PRIVACY_NOTICE),
            | Self::OpenaiCompatible { base_url, .. } => {
                let location = Location::from(base_url.as_str());
                let is_remote = location.is_non_loopback_http_or_https();
                Cow::Owned(match location.registry() {
                    | Some(host) if is_remote => format!("Messages go to {host}, whose operator decides how long to keep them."),
                    | Some(host) => format!("Messages go to the model server at {host}, on the computer that runs the assistant service."),
                    | None => "Messages go to the configured model provider.".to_string(),
                })
            }
        }
    }
}
impl Default for AssistantProvider {
    fn default() -> Self {
        Self::OpenaiCompatible {
            base_url: default_base_url(),
            key: None,
            model: None,
        }
    }
}
impl Validate for AssistantProvider {
    fn validate(&self) -> Result<(), ValidationReport> {
        let mut report = ValidationReport::new();
        let model = self.model();
        if model.is_empty() || !is_bounded(&self.label(), MAX_MODEL) || model.chars().any(|character| character.is_ascii_control()) {
            report.add(
                "model",
                ValidationError::new("model")
                    .with_message("Model must be 1-256 characters without control characters, and only Ollama at its usual address has a default"),
            );
        }
        let executable = match self {
            | Self::Acp { executable, .. } => executable.as_deref(),
            | Self::Fixture { .. } | Self::OpenaiCompatible { .. } => None,
        };
        if executable.is_some_and(|name| name.trim().is_empty() || name.chars().any(char::is_control)) {
            report.add(
                "executable",
                ValidationError::new("required").with_message("Agent executable must be a path or command name"),
            );
        }
        if let Self::OpenaiCompatible { base_url, key, .. } = self {
            if !is_secure_http_url(base_url) || base_url.contains(['?', '#']) {
                report.add(
                    "baseUrl",
                    ValidationError::new("url")
                        .with_message("Base URL must use HTTPS, or HTTP on loopback, without credentials, a query or a fragment"),
                );
            }
            if key.as_ref().is_some_and(|source| !source.is_named()) {
                report.add("key.file", SecretSource::unnamed());
            }
        }
        report.finish()
    }
}
impl SecretSource {
    /// Whether the source names something to read. An environment reference is checked when it is parsed.
    fn is_named(&self) -> bool {
        match self {
            | Self::Environment { .. } => true,
            | Self::File { file } => !file.trim().is_empty(),
        }
    }
    fn unnamed() -> ValidationError {
        ValidationError::new("required").with_message("Secret file path must not be empty")
    }
}
fn default_base_url() -> String {
    DEFAULT_BASE_URL.to_string()
}
const fn default_data_bytes() -> u32 {
    DEFAULT_PROFILE_DATA_BYTES
}
const fn default_deadline_ms() -> u32 {
    DEFAULT_PROFILE_DEADLINE_MS
}
const fn default_message_bytes() -> u32 {
    DEFAULT_PROFILE_MESSAGE_BYTES
}
fn is_bounded(value: &str, limit: usize) -> bool {
    !value.is_empty() && value.chars().count() <= limit
}
/// Whether `value` is written exactly as a browser sends it in an `Origin` header, over HTTPS or HTTP on loopback.
fn is_exact_origin(value: &str) -> bool {
    is_secure_http_url(value) && Location::from(value).origin().as_deref() == Some(value)
}
/// Whether `name` is a lowercase letter followed by lowercase letters, digits and hyphens.
fn is_profile_name(name: &str) -> bool {
    let is_allowed = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-';
    name.len() <= MAX_PROFILE_NAME && name.starts_with(|letter: char| letter.is_ascii_lowercase()) && name.chars().all(is_allowed)
}
/// Report each setting whose value is outside its range.
fn out_of_range<const COUNT: usize>(checks: [(&str, u32, RangeInclusive<u32>); COUNT]) -> ValidationReport {
    checks
        .into_iter()
        .filter(|(_, value, range)| !range.contains(value))
        .fold(ValidationReport::new(), |mut report, (name, _, range)| {
            let message = format!("{name} must be an integer from {} to {}", range.start(), range.end());
            report.add(name, ValidationError::new("range").with_message(message));
            report
        })
}

#[cfg(test)]
mod tests;
