//! Limits of profiles, which `crates/acorn-assistant/contract/profiles.md` defines. A profile can raise some of them.

/// Largest serialized document list, in bytes.
pub(crate) const DOCUMENTS_BYTES: usize = 122_880;
/// Most uses of ACORN's tools for one request.
pub(crate) const MAX_CALLS: usize = 8;
/// Most citations in one reply, which is room for every quote of every item.
pub(crate) const MAX_CITATIONS: usize = MAX_ITEMS * MAX_ITEM_CITATIONS;
/// Most documents in one request.
pub(crate) const MAX_DOCUMENTS: usize = 8;
/// Most identifiers told to a model and returned to an app.
pub(crate) const MAX_FINDINGS: usize = 64;
/// Most citations of one item.
pub(crate) const MAX_ITEM_CITATIONS: usize = 4;
/// Longest item text, in characters.
pub(crate) const MAX_ITEM_TEXT: usize = 1024;
/// Most items in one reply.
pub(crate) const MAX_ITEMS: usize = 64;
/// Longest profile name, in characters.
pub(crate) const MAX_PROFILE_NAME: usize = 64;
/// Longest quote, in characters.
pub(crate) const MAX_QUOTE: usize = 1024;
/// Largest serialized output form, in bytes.
pub(crate) const SCHEMA_BYTES: usize = 16_384;
