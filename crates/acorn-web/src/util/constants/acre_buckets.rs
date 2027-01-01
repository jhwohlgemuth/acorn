//! ACRE bucket and wiki configuration limits and remote-loader results.
use acorn_core::util::MimeType;

/// Keys of a remote-loader result that describe the download rather than its [`Selection`](crate::session::Selection).
pub const BUCKET_RESULT_KEYS: [&str; 6] = ["file", "reasons", "reference", "rejected", "source", "unavailable"];
/// Largest ACRE configuration the workspace reads, in bytes.
pub const CONFIGURATION_LIMIT: usize = 1024 * 1024;
/// Most diagnostics reported for one invalid configuration, matching the Review page.
pub const DIAGNOSTIC_LIMIT: usize = 100;
/// Download reasons that mark a bucket result as incomplete or over a limit.
pub const DOWNLOAD_LIMIT_REASONS: [&str; 3] = ["fileLimit", "invalidContent", "totalLimit"];
/// Host names the browser loader treats as GitHub.
pub const GITHUB_HOSTS: [&str; 2] = ["github.com", "www.github.com"];
/// Repository routes the browser loader accepts after the project path.
pub const REPOSITORY_ROUTES: [&str; 3] = ["blob", "raw", "tree"];
/// File formats the workspace reads as ACRE configuration, chosen by [`MimeType::from`] on the file name.
pub const SUPPORTED_FORMATS: [MimeType; 5] = [MimeType::Json, MimeType::Jsonc, MimeType::Ron, MimeType::Toml, MimeType::Yaml];
