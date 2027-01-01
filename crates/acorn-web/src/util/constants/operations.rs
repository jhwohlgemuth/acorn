//! Tool input and result limits.

/// Most comparisons that discovering pairs accepts.
pub const BIG_O_PAIR_LIMIT: usize = 64;
/// Largest text of a Big-O input, in bytes.
pub const BIG_O_TEXT_LIMIT: usize = 16384;
/// Largest serialized result, in bytes, the browser renders.
pub const RESULT_LIMIT: usize = 262144;
