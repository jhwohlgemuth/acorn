//! Deterministic extraction and bounded fetching shared by gather consumers.
pub mod extraction;
pub mod fetch;
pub mod inference;

#[cfg(all(test, feature = "scrape"))]
mod tests;
