//! Windows named-pipe local control constants.
use core::time::Duration;

/// Longest wait for either side of the challenge.
pub(crate) const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(5);
/// Bytes in the client's challenge nonce.
pub(crate) const NONCE_BYTES: usize = 32;
/// Bytes in an HMAC-SHA256 proof.
pub(crate) const PROOF_BYTES: usize = 32;
/// Domain separation for the token proof, so the tag cannot be reused for any other purpose.
pub(crate) const PROOF_CONTEXT: &[u8] = b"acornd local control pipe v1";
