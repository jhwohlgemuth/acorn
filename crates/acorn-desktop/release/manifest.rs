//! Shared, offline desktop publication contract for release tooling and the Install page.
use serde::Deserialize;

/// Tauri application identity.
pub const IDENTIFIER: &str = "gov.ornl.acorn.desktop";
/// Maintainer-confirmed public download landing page.
pub const ORIGIN: &str = "https://www.jasonwohlgemuth.com/acorn";
/// GUI package identity; never replaces the CLI package or command.
pub const PACKAGE: &str = "acorn-desktop";
/// Existing ACORN publication project.
pub const PROJECT: &str = "https://code.ornl.gov/metascience/acorn";
/// Confirmed immutable desktop package namespace in the ACORN GitLab project.
pub const REGISTRY: &str = "https://code.ornl.gov/api/v4/projects/metascience%2Facorn/packages/generic/acorn-desktop";
/// Existing ACORN Homebrew tap, shared with the separately packaged CLI.
pub const TAP: &str = "https://code.ornl.gov/metascience/homebrew-acorn.git";
/// Desktop installation channel.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Channel {
    /// Linux standalone bundle.
    Appimage,
    /// Debian package.
    Debian,
    /// macOS application cask.
    Homebrew,
    /// Deferred Windows archive channel.
    Scoop,
    /// Deferred Windows installer channel.
    Winget,
}
/// Publication state, independent of intended platform support.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum State {
    /// Published and accepted artifact evidence is present.
    Available,
    /// Work intentionally excluded from the active release.
    Deferred,
    /// Publication or acceptance is outstanding.
    Pending,
    /// A previously intended channel cannot currently be used.
    Unavailable,
}
/// Verified immutable artifact and its bundled component digests.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// Exact architecture accepted for this artifact.
    pub architecture: String,
    /// SHA-256 of the bundled version-matched companion.
    pub companion_sha256: String,
    /// SHA-256 of the bundled version-matched daemon.
    pub daemon_sha256: String,
    /// SHA-256 of the shared frontend payload.
    pub frontend_sha256: String,
    /// Immutable source commit.
    pub revision: String,
    /// SHA-256 of the downloadable artifact.
    pub sha256: String,
    /// Required for an available macOS artifact.
    pub signed_and_notarized: bool,
    /// SHA-256 of the bundled ACORN skill archive (`acorn-skill.zip`), kept as the compatibility alias.
    pub skill_sha256: String,
    /// SHA-256 of the bundled skill catalog (`skills/catalog.json`), which hashes every bundled skill.
    #[serde(default)]
    pub skills_sha256: Option<String>,
    /// Absolute anonymous versioned asset URL.
    pub url: String,
    /// Exact application and component version.
    pub version: String,
}
/// Versioned desktop release catalog bundled with the application.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Exactly one entry for each supported or deferred channel.
    pub channels: Vec<Publication>,
    /// Confirmed tap repository URL.
    pub homebrew_tap: String,
    /// Native app identity.
    pub identifier: String,
    /// Confirmed public download origin.
    pub origin: String,
    /// Distinct GUI package identity.
    pub package: String,
    /// Canonical publication project.
    pub project: String,
    /// Contract version.
    pub schema_version: u32,
}
/// One installation channel and the reason for its current state.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Publication {
    /// Accepted artifacts; empty while unavailable, pending or deferred.
    pub artifacts: Vec<Artifact>,
    /// Closed channel identifier.
    pub channel: Channel,
    /// Short human-readable explanation; never interpreted as HTML.
    pub reason: String,
    /// Current publication state.
    pub state: State,
}
impl Channel {
    fn platform(self) -> &'static str {
        match self {
            | Self::Homebrew => "macos",
            | Self::Appimage | Self::Debian => "linux",
            | Self::Scoop | Self::Winget => "windows",
        }
    }
    fn suffix(self) -> &'static str {
        match self {
            | Self::Appimage => "AppImage",
            | Self::Debian => "deb",
            | Self::Homebrew => "dmg",
            | Self::Scoop => "zip",
            | Self::Winget => "msi",
        }
    }
    /// Whether this is an intentionally deferred Windows channel.
    pub fn windows(self) -> bool {
        matches!(self, Self::Scoop | Self::Winget)
    }
}
impl core::fmt::Display for Channel {
    /// Display name for the installation channel.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            | Self::Appimage => "AppImage",
            | Self::Debian => "Debian package",
            | Self::Homebrew => "Homebrew cask",
            | Self::Scoop => "Scoop",
            | Self::Winget => "WinGet",
        })
    }
}
impl core::fmt::Display for State {
    /// Visible publication status.
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            | Self::Available => "Available",
            | Self::Deferred => "Deferred",
            | Self::Pending => "Pending",
            | Self::Unavailable => "Unavailable",
        })
    }
}
fn digest(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
/// Parse bounded, bundled metadata and reject unverified or inconsistent release claims.
pub fn parse(content: &str, version: &str) -> Result<Manifest, String> {
    if content.len() > 64 * 1024 {
        Err("Desktop publication metadata exceeds 64 KiB".into())
    } else {
        serde_json::from_str::<Manifest>(content)
            .map_err(|_| "Invalid desktop publication metadata".to_string())
            .and_then(|manifest| validate(manifest, version))
    }
}
fn validate(manifest: Manifest, version: &str) -> Result<Manifest, String> {
    let identity = manifest.schema_version == 1
        && manifest.origin == ORIGIN
        && manifest.project == PROJECT
        && manifest.homebrew_tap == TAP
        && manifest.package == PACKAGE
        && manifest.identifier == IDENTIFIER;
    let channels = [Channel::Appimage, Channel::Debian, Channel::Homebrew, Channel::Scoop, Channel::Winget];
    let complete = manifest.channels.len() == channels.len()
        && channels
            .iter()
            .all(|channel| manifest.channels.iter().filter(|row| row.channel == *channel).count() == 1);
    let valid = manifest.channels.iter().all(|row| {
        let reason = !row.reason.trim().is_empty() && row.reason.len() <= 1024 && !row.reason.chars().any(char::is_control);
        let status = if row.channel.windows() {
            row.state == State::Deferred
        } else {
            row.state != State::Deferred
        };
        let artifacts = if row.state == State::Available {
            !row.artifacts.is_empty()
                && row.artifacts.len() <= 2
                && row.artifacts.iter().enumerate().all(|(index, artifact)| {
                    let architecture = matches!(artifact.architecture.as_str(), "aarch64" | "x86_64")
                        && (row.channel != Channel::Homebrew || artifact.architecture == "aarch64");
                    let unique = row.artifacts.iter().take(index).all(|prior| prior.architecture != artifact.architecture);
                    let filename = format!(
                        "{PACKAGE}-{version}-{}-{}.{}",
                        row.channel.platform(),
                        artifact.architecture,
                        row.channel.suffix()
                    );
                    let hashes = [
                        &artifact.sha256,
                        &artifact.skill_sha256,
                        &artifact.frontend_sha256,
                        &artifact.daemon_sha256,
                        &artifact.companion_sha256,
                    ]
                    .into_iter()
                    .all(|value| digest(value))
                        && artifact.skills_sha256.as_ref().is_none_or(|value| digest(value));
                    architecture
                        && unique
                        && hashes
                        && artifact.version == version
                        && artifact.url == format!("{REGISTRY}/{version}/{filename}")
                        && artifact.revision.len() == 40
                        && artifact.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
                        && (row.channel != Channel::Homebrew || artifact.signed_and_notarized)
                })
        } else {
            row.artifacts.is_empty()
        };
        reason && status && artifacts
    });
    if identity && complete && valid {
        Ok(manifest)
    } else {
        Err("Desktop publication metadata fails its identity, state, version, architecture or artifact contract".into())
    }
}

#[cfg(test)]
#[path = "manifest/tests.rs"]
mod tests;
