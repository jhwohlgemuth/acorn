//! Deterministic extraction, bounded fetching, and explicit assisted extraction shared by gather consumers.
//!
//! The `scrape` feature adds the `pipeline` module, which composes them in a
//! fixed order: compile selectors, fetch, extract, validate, and only then,
//! when a caller supplies an assistant, ask a model about required fields that
//! deterministic extraction left empty.
pub mod backend;
pub mod extraction;
pub mod fetch;
pub mod inference;
#[cfg(feature = "scrape")]
pub mod pipeline;

#[cfg(all(test, feature = "scrape"))]
mod tests;
