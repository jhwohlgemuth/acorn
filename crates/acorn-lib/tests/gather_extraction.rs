//! Exercise gather contracts without enabling host analysis or adding parser dependencies.
#![cfg(feature = "std")]

extern crate alloc;

#[path = "../src/io/gather/extraction.rs"]
mod extraction;
