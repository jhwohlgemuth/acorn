//! Workspace session constants: limits and asset references.

/// Prefix of a reference to image or PDF bytes held by the browser's asset registry rather than in file content.
pub const ASSET_PREFIX: &str = "workspace-asset:";
/// Maximum accepted files in a session.
pub const FILE_COUNT: usize = 10_000;
/// Most characters in a file name chosen in the workspace.
pub const FILE_NAME_LIMIT: usize = 120;
/// Largest accepted individual file, in source bytes.
pub const FILE_LIMIT: usize = 16 * 1024 * 1024;
/// Human-readable workspace limits shared by loaders and error messages.
pub const LIMITS_LABEL: &str = "16 MiB per file · 10,000 files · 256 MiB stored total";
/// Total encoded content bytes accepted per session.
pub const TOTAL_LIMIT: usize = 256 * 1024 * 1024;
