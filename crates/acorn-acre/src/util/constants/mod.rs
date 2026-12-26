//! Constants for ACRE defaults and limits.

/// Environment variable names used by configured programs.
pub mod env;

/// Provider used when `assistant.provider.baseUrl` is omitted: Ollama on this computer.
pub const DEFAULT_BASE_URL: &str = "http://127.0.0.1:11434/v1";
/// Listener address used when `assistant.bind` is omitted.
pub(crate) const DEFAULT_BIND: &str = "127.0.0.1:8787";
/// Model requested at the default base URL when `assistant.provider.model` is omitted.
pub const DEFAULT_MODEL: &str = "llama3.1:8b";
/// Origin allowed when `assistant.origins` is omitted: the published ACORN web app.
pub const DEFAULT_ORIGIN: &str = "https://www.jasonwohlgemuth.com";
/// Per-call timeout applied when an allowlisted MCP tool does not set one.
pub(crate) const DEFAULT_TIMEOUT_SECONDS: u64 = 30;
/// JSON Schema pattern accepted for an [`EnvironmentReference`](crate::EnvironmentReference).
pub(crate) const ENVIRONMENT_REFERENCE_PATTERN: &str = r"^\$\{[A-Za-z_][A-Za-z0-9_]*\}$";
/// Model name reported for the fixture provider when none is configured.
pub(crate) const FIXTURE_MODEL: &str = "fixture-1";
/// Privacy notice shown for the fixture provider when none is configured.
pub(crate) const FIXTURE_PRIVACY_NOTICE: &str = "Deterministic test replies. Nothing leaves the service and nothing is stored.";
/// Longest accepted executor binding or capability identifier, in bytes.
pub(crate) const MAX_EXECUTOR_ID_BYTES: usize = 128;
/// Longest accepted daemon job identifier, in bytes.
pub(crate) const MAX_JOB_ID_BYTES: usize = 64;
/// Longest model name the assistant contract accepts, in characters.
pub(crate) const MAX_MODEL: usize = 256;
/// Longest privacy notice the assistant contract accepts, in characters.
pub(crate) const MAX_PRIVACY_NOTICE: usize = 512;
