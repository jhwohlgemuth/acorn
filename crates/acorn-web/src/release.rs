//! Bundled desktop publication metadata; never fetched at startup.
#[path = "../../acorn-desktop/release/manifest.rs"]
mod manifest;
pub use manifest::{Artifact, Channel, Manifest, Publication, State};

/// Read and validate the desktop catalog shipped with this app version.
pub fn bundled() -> Result<Manifest, String> {
    manifest::parse(include_str!("../../acorn-desktop/release/manifest.json"), env!("CARGO_PKG_VERSION"))
}
