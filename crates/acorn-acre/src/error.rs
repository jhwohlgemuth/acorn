//! Error returned when a value violates an ACRE constraint.
use alloc::string::String;
use core::fmt;

/// Invalid ACRE value, carrying a human-readable explanation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AcreError {
    message: String,
}
impl AcreError {
    /// Return the human-readable explanation.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}
impl core::error::Error for AcreError {}
impl fmt::Display for AcreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}
