//! Explicit loading of selected native netrc files.
use super::{Netrc, NetrcError, MAX_BYTES};
use std::fs::File;
#[cfg(windows)]
use std::io::ErrorKind;
use std::io::Read;
use std::path::{Path, PathBuf};

/// One explicitly chosen netrc location.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NetrcSelection {
    /// Discover `.netrc` in the user's home directory, with Windows `_netrc` fallback.
    Home,
    /// Read exactly the selected path.
    File(PathBuf),
}
fn home_path() -> Result<PathBuf, NetrcError> {
    #[cfg(windows)]
    let value = std::env::var_os("USERPROFILE");
    #[cfg(not(windows))]
    let value = std::env::var_os("HOME");
    value.map(PathBuf::from).filter(|path| path.is_absolute()).ok_or(NetrcError::Unavailable)
}
/// Load and parse a selected credential file before network effects.
pub fn load(selection: &NetrcSelection, offline: bool) -> Result<Netrc, NetrcError> {
    match (offline, selection) {
        | (true, _) => Err(NetrcError::Offline),
        | (false, NetrcSelection::File(path)) => load_path(path),
        | (false, NetrcSelection::Home) => home_path().and_then(|home| load_home(&home)),
    }
}
pub(super) fn load_home(home: &Path) -> Result<Netrc, NetrcError> {
    let primary = home.join(".netrc");
    #[cfg(windows)]
    let opened = File::open(&primary).or_else(|error| match error.kind() {
        | ErrorKind::NotFound => File::open(home.join("_netrc")),
        | _ => Err(error),
    });
    #[cfg(not(windows))]
    let opened = File::open(&primary);
    opened.map_err(|_| NetrcError::Unavailable).and_then(parse_opened)
}
fn load_path(path: &Path) -> Result<Netrc, NetrcError> {
    File::open(path).map_err(|_| NetrcError::Unavailable).and_then(parse_opened)
}
fn parse_opened(file: File) -> Result<Netrc, NetrcError> {
    file.metadata()
        .map_err(|_| NetrcError::Unavailable)
        .and_then(|metadata| {
            #[cfg(unix)]
            let protected = {
                use std::os::unix::fs::PermissionsExt;
                metadata.permissions().mode() & 0o077 == 0
            };
            #[cfg(not(unix))]
            let protected = true;
            match (metadata.is_file(), protected, metadata.len() <= MAX_BYTES as u64) {
                | (true, true, true) => Ok(file),
                | (true, true, false) => Err(NetrcError::TooLarge),
                | _ => Err(NetrcError::InsecureFile),
            }
        })
        .and_then(|file| {
            let mut bytes = Vec::new();
            file.take((MAX_BYTES as u64).saturating_add(1))
                .read_to_end(&mut bytes)
                .map_err(|_| NetrcError::Unavailable)
                .and_then(|_| match bytes.len() <= MAX_BYTES {
                    | true => String::from_utf8(bytes).map_err(|_| NetrcError::InvalidUtf8),
                    | false => Err(NetrcError::TooLarge),
                })
        })
        .and_then(|text| Netrc::parse(&text))
}
