//! # Input / Output Handling
//!
//! This module contains functions for handling input and output from the terminal such as handling input passed via `stdin` (e.g., `cat file.txt | acorn`).
use acorn::util::constants::app::APPLICATION;
pub use acorn_sdk::terminal::{is_stdin_piped, is_stdout_piped, read_stdin, write_stdout};
use directories::BaseDirs;
use std::path::PathBuf;

#[cfg(all(feature = "auth", test))]
pub(crate) mod auth;
pub(crate) mod interactive;

/// Resolve the directory used for downloaded Chromium artifacts
pub fn chromium_cache_dir() -> Option<PathBuf> {
    BaseDirs::new().map(|dirs| dirs.cache_dir().join(APPLICATION).join("chromiumoxide"))
}

#[cfg(test)]
mod tests;
