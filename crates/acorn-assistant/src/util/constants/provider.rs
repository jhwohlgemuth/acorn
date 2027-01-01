//! Limits of the model providers.
use super::contract::MAX_ACTION_BYTES;

/// Output token bound sent when an endpoint refuses [`OUTPUT_TOKENS`], for models that write or hold less.
pub(crate) const FEWER_OUTPUT_TOKENS: usize = 4096;
/// Most finding cards drawn from an answer's references.
pub(crate) const MAX_FINDING_CARDS: usize = 4;
/// Largest provider reply read, in bytes.
pub(crate) const MAX_REPLY_BYTES: usize = 1024 * 1024;
/// Most places in a reply where its JSON object is looked for.
pub(crate) const MAX_REPLY_STARTS: usize = 32;
/// Output token bound asked for first, so one action that edits a file can reach its size limit at about four characters per token.
pub(crate) const OUTPUT_TOKENS: usize = MAX_ACTION_BYTES / 4;
