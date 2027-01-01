//! Limits and names of the wire contract, which `crates/acorn-web/assistant/contract.md` defines.

/// Limits of profiles.
pub mod profile;

/// Largest request body, in bytes.
pub const BODY_LIMIT: usize = 1_048_576;
/// Largest serialized capability list, in bytes.
pub(crate) const CAPABILITIES_BYTES: usize = 49_152;
/// Largest workspace context, in bytes.
pub(crate) const CONTEXT_BYTES: usize = 262_144;
/// Largest serialized action, in bytes.
pub const MAX_ACTION_BYTES: usize = 32_768;
/// Most actions in one reply.
pub const MAX_ACTIONS: usize = 8;
/// Most cards in one reply.
pub(crate) const MAX_CARDS: usize = 8;
/// Longest diagnostic code, in characters.
pub(crate) const MAX_CODE: usize = 128;
/// Longest capability description, in characters.
pub(crate) const MAX_DESCRIPTION: usize = 512;
/// Most diagnostics in one request.
pub(crate) const MAX_DIAGNOSTICS: usize = 50;
/// Longest text on either side of an edit, in characters.
pub(crate) const MAX_EDIT_TEXT: usize = 4096;
/// Most edits in one proposal.
pub(crate) const MAX_EDITS: usize = 8;
/// Longest source label, in characters.
pub(crate) const MAX_LABEL: usize = 256;
/// Longest diagnostic message, in characters.
pub(crate) const MAX_MESSAGE: usize = 1024;
/// Longest name of an action that ran or was refused, in characters.
pub(crate) const MAX_NAME: usize = 64;
/// Longest diagnostic path, in characters.
pub(crate) const MAX_PATH: usize = 512;
/// Most model proposals considered in one reply.
pub(crate) const MAX_PROPOSALS: usize = 4;
/// Most diagnostic references in one reply.
pub const MAX_REFERENCES: usize = 16;
/// Largest integer JavaScript represents exactly, which bounds every count on the wire.
pub(crate) const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;
/// Most action results in one request.
pub(crate) const MAX_STEPS: usize = 40;
/// Longest proposal summary, in characters.
pub(crate) const MAX_SUMMARY: usize = 512;
/// Most earlier turns in one request.
pub(crate) const MAX_TURNS: usize = 18;
/// Wire name of a format that can be explained and never gets fix proposals.
pub(crate) const OTHER_FORMAT: &str = "other";
/// Longest question, in both characters and UTF-8 bytes.
pub(crate) const QUESTION_LIMIT: usize = 8192;
/// Event name of the readiness line.
pub(crate) const READY_EVENT: &str = "ready";
/// Service name of the readiness line.
pub(crate) const READY_SERVICE: &str = "acorn-assistant";
/// Longest answer text, in characters.
pub const REPLY_TEXT: usize = 16_384;
/// Largest serialized source, in bytes.
pub(crate) const SOURCE_BYTES: usize = 122_880;
/// Largest output of one action, in bytes.
pub(crate) const STEP_OUTPUT: usize = 65_536;
/// Largest serialized list of action results, in bytes.
pub(crate) const STEPS_BYTES: usize = 262_144;
/// Largest serialized turn list, in bytes.
pub(crate) const TURNS_BYTES: usize = 24_576;
/// Name of a refused action that the model gave none.
pub(crate) const UNNAMED: &str = "unnamed";
