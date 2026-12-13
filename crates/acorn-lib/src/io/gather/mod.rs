//! Deterministic extraction contracts shared by gather consumers.
pub mod extraction;

#[cfg(all(test, feature = "scrape"))]
mod tests;
