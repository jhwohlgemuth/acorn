//! Portable `.wiki` planning portfolios: values, a pure parser, and read models.
//!
//! [`Portfolio::new`] parses supplied [`WorkspaceFile`] values into plans, phases, links, sources, and
//! [`Diagnostic`](acorn_core::Diagnostic) values. It carries no host I/O, so the same bytes always produce the same
//! portfolio on every target, including `wasm32`. [`projection`] derives the Plan Network, rankings, and summaries.
mod document;
mod frontmatter;
mod identifier;
mod link;
mod path;
mod phase;
mod plan;
mod portfolio;
pub mod projection;
mod types;
mod values;
pub use identifier::PhaseIdentifier;
pub use path::{normalize_path, wiki_root};
pub use types::*;
pub use values::*;

#[cfg(test)]
mod tests;
