//! Native filesystem primitives
use acorn_core::util::{Checksum, ChecksumAlgorithm};
use core::future::Future;
use data_encoding::HEXLOWER;
use directories::ProjectDirs;
use ring::digest::{Algorithm, Context, SHA256};
#[cfg(feature = "selected-folder")]
pub use selected_folder::{read_binary_folder, read_text_folder, BinaryFolder, SelectedFolder, TextFolder};
#[cfg(unix)]
use std::fs::set_permissions;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::{
    fs::{self, create_dir_all, read_to_string, remove_dir_all, File, OpenOptions},
    io::{self, BufReader, Read, Write},
    path::{Component, Path, PathBuf},
    sync::Mutex,
};
use thiserror::Error;

#[cfg(feature = "selected-folder")]
#[path = "selected_folder.rs"]
mod selected_folder;

/// Largest text file saved after a review, in bytes.
const REVIEWED_LIMIT: usize = 2 * 1024 * 1024;
/// Compatibility name for consumers that prefer the explicit type name.
pub type TemporaryDirectory = TempDir;
/// Failure from a native filesystem operation.
#[derive(Debug, Error)]
pub enum FsError {
    /// A destination no longer holds the text that was reviewed.
    #[error("file contents differ from the reviewed text: {0:?}")]
    Changed(PathBuf),
    /// A path is empty after lexical normalization.
    #[error("safe path cannot be empty")]
    EmptySafePath,
    /// A file URI cannot be converted to a local path.
    #[error("invalid file URI: {0}")]
    InvalidFileUri(String),
    /// A filesystem operation failed.
    #[error("filesystem operation failed for {path:?}: {source}")]
    Io {
        /// Path involved in the operation.
        path: PathBuf,
        /// Underlying filesystem error.
        #[source]
        source: io::Error,
    },
    /// The platform could not resolve project directories for an application.
    #[error("project directories are unavailable for {qualifier}.{organization}.{application}")]
    ProjectDirectoryUnavailable {
        /// Reverse-domain qualifier.
        qualifier: String,
        /// Organization name.
        organization: String,
        /// Application name.
        application: String,
    },
    /// A filesystem write lock was poisoned.
    #[error("filesystem write lock is poisoned")]
    PoisonedLock,
    /// A relative path can escape its trusted root.
    #[error("unsafe relative path: {0:?}")]
    UnsafePath(PathBuf),
    /// An existing destination component is a link or is not a directory.
    #[error("unsafe destination component: {0:?}")]
    UnsafeDestination(PathBuf),
}
/// A normalized, non-empty relative path without traversal components.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SafePath(PathBuf);
/// A uniquely named temporary directory removed when dropped.
#[derive(Debug)]
pub struct TempDir(PathBuf);
impl AsRef<Path> for SafePath {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}
impl SafePath {
    /// Borrow the normalized relative path.
    pub fn as_path(&self) -> &Path {
        &self.0
    }
    /// Consume this value and return its normalized relative path.
    pub fn into_path_buf(self) -> PathBuf {
        self.0
    }
    /// Resolve this path beneath `root` after rejecting unsafe existing components.
    pub fn materialize_under(&self, root: &Path) -> Result<PathBuf, FsError> {
        self.0
            .ancestors()
            .skip(1)
            .map(|parent| root.join(parent))
            .try_for_each(|parent| match parent.symlink_metadata() {
                | Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => Err(FsError::UnsafeDestination(parent)),
                | Ok(_) => Ok(()),
                | Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(()),
                | Err(source) => Err(FsError::Io { path: parent, source }),
            })
            .map(|()| root.join(&self.0))
    }
    /// Normalize and validate a relative path.
    pub fn new(path: impl AsRef<Path>) -> Result<Self, FsError> {
        let path = path.as_ref();
        let bytes = path.as_os_str().as_encoded_bytes();
        let foreign_absolute = matches!(bytes, [b'\\', ..]) || matches!(bytes, [drive, b':', ..] if drive.is_ascii_alphabetic());
        let foreign_traversal = bytes.split(|byte| matches!(byte, b'/' | b'\\')).any(|component| component == b"..");
        match foreign_absolute || foreign_traversal {
            | true => Err(FsError::UnsafePath(path.to_path_buf())),
            | false => path
                .components()
                .try_fold(PathBuf::new(), |normalized, component| match component {
                    | Component::CurDir => Ok(normalized),
                    | Component::Normal(value) => Ok(normalized.join(value)),
                    | Component::ParentDir | Component::Prefix(_) | Component::RootDir => Err(FsError::UnsafePath(path.to_path_buf())),
                })
                .and_then(|normalized| match normalized.as_os_str().is_empty() {
                    | true => Err(FsError::EmptySafePath),
                    | false => Ok(Self(normalized)),
                }),
        }
    }
    /// Return the directory that contains this path, resolving a bare relative name to `.`.
    ///
    /// Staging files and directories are written beside their final destination, and a name without a parent component needs the working directory to keep the sibling next to it.
    pub fn parent_or_current(path: &Path) -> PathBuf {
        path.parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| PathBuf::from("."), Path::to_path_buf)
    }
    /// Prepare this path beneath `root`, replacing conflicting destinations without following links.
    pub fn prepare(&self, root: &Path) -> Result<PathBuf, FsError> {
        let remove = |path: &Path| match path.symlink_metadata() {
            | Ok(metadata) if metadata.file_type().is_symlink() || metadata.is_file() => fs::remove_file(path).map_err(|source| FsError::Io {
                path: path.to_path_buf(),
                source,
            }),
            | Ok(_) => remove_dir_all(path).map_err(|source| FsError::Io {
                path: path.to_path_buf(),
                source,
            }),
            | Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(()),
            | Err(source) => Err(FsError::Io {
                path: path.to_path_buf(),
                source,
            }),
        };
        let target = root.join(&self.0);
        self.0
            .parent()
            .into_iter()
            .flat_map(Path::ancestors)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|parent| root.join(parent))
            .try_for_each(|parent| match parent.symlink_metadata() {
                | Ok(metadata) if metadata.is_dir() => Ok(()),
                | Ok(_) => remove(&parent).and_then(|()| create_dir_all(&parent).map_err(|source| FsError::Io { path: parent, source })),
                | Err(source) if source.kind() == io::ErrorKind::NotFound => {
                    create_dir_all(&parent).map_err(|source| FsError::Io { path: parent, source })
                }
                | Err(source) => Err(FsError::Io { path: parent, source }),
            })
            .and_then(|()| remove(&target))
            .map(|()| target)
    }
    /// Write bytes to this path beneath `root`, optionally replacing an existing destination.
    pub async fn write_file<F, Fut>(&self, root: &Path, clobber: bool, write_lock: &Mutex<()>, get_bytes: F) -> Result<(), FsError>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<Vec<u8>, FsError>>,
    {
        match clobber {
            | false => match self.materialize_under(root) {
                | Ok(target) => {
                    let file = target.parent().map_or_else(
                        || Err(FsError::UnsafeDestination(target.clone())),
                        |parent| {
                            create_dir_all(parent)
                                .map_err(|source| FsError::Io {
                                    path: parent.to_path_buf(),
                                    source,
                                })
                                .and_then(|()| {
                                    OpenOptions::new()
                                        .write(true)
                                        .create_new(true)
                                        .open(&target)
                                        .map_err(|source| FsError::Io {
                                            path: target.clone(),
                                            source,
                                        })
                                })
                        },
                    );
                    match file {
                        | Ok(mut file) => match get_bytes().await {
                            | Ok(bytes) => file.write_all(&bytes).map_err(|source| FsError::Io { path: target, source }),
                            | Err(why) => Err(why),
                        },
                        | Err(why) => Err(why),
                    }
                }
                | Err(why) => Err(why),
            },
            | true => match get_bytes().await {
                | Ok(bytes) => match write_lock.lock() {
                    | Ok(_guard) => match self.prepare(root) {
                        | Ok(target) => fs::write(&target, bytes).map_err(|source| FsError::Io { path: target, source }),
                        | Err(why) => Err(why),
                    },
                    | Err(_) => Err(FsError::PoisonedLock),
                },
                | Err(why) => Err(why),
            },
        }
    }
}
impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        self.path()
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = remove_dir_all(&self.0);
    }
}
impl TempDir {
    /// Create a temporary directory with `namespace` in its name.
    pub fn create(namespace: &str) -> Result<Self, FsError> {
        let path = std::env::temp_dir().join(format!("{namespace}-{}", nanoid::nanoid!()));
        create_dir_all(&path)
            .map(|()| Self(path.clone()))
            .map_err(|source| FsError::Io { path, source })
    }
    /// Return the temporary directory path.
    pub fn path(&self) -> &Path {
        &self.0
    }
}
/// Calculate a file checksum, using SHA-256 when no algorithm is supplied.
pub fn file_checksum(path: impl AsRef<Path>, algorithm: Option<&'static Algorithm>) -> Result<Checksum, FsError> {
    let path = path.as_ref();
    let algorithm = algorithm.unwrap_or(&SHA256);
    File::open(path)
        .map_err(|source| FsError::Io {
            path: path.to_path_buf(),
            source,
        })
        .and_then(|file| {
            let mut buffer = [0_u8; 8192];
            let mut context = Context::new(algorithm);
            let mut reader = BufReader::new(file);
            loop {
                match reader.read(&mut buffer) {
                    | Ok(0) => {
                        break Ok(Checksum {
                            algorithm: ChecksumAlgorithm::from(algorithm),
                            checksum_value: HEXLOWER.encode(context.finish().as_ref()),
                        });
                    }
                    | Ok(count) => context.update(buffer.get(..count).unwrap_or_default()),
                    | Err(source) => {
                        break Err(FsError::Io {
                            path: path.to_path_buf(),
                            source,
                        });
                    }
                }
            }
        })
}
/// Convert a file URI to a local path, leaving ordinary paths unchanged.
///
/// A drive letter after a single slash, as in `file:/C:/data`, reads the same as `file:///C:/data`.
pub fn file_uri_to_path(value: impl AsRef<Path>) -> Result<PathBuf, FsError> {
    let path = value.as_ref();
    let value = path.to_string_lossy();
    let rooted = value.strip_prefix("file:/").map(str::as_bytes);
    let has_drive = matches!(rooted, Some([drive, b':', b'/', ..]) if drive.is_ascii_alphabetic());
    match (value.starts_with("file:"), value.starts_with("file://") || has_drive) {
        | (false, _) => Ok(path.to_path_buf()),
        | (true, false) => Ok(PathBuf::from(value.trim_start_matches("file:"))),
        | (true, true) => {
            let normalized = value.replacen("file://localhost/", "file:///", 1);
            url::Url::parse(&normalized)
                .map_err(|_| FsError::InvalidFileUri(value.to_string()))
                .and_then(|uri| uri.to_file_path().map_err(|()| FsError::InvalidFileUri(value.to_string())))
        }
    }
}
/// Set executable permissions on a file.
#[cfg(unix)]
pub fn make_executable(path: impl AsRef<Path>) -> Result<(), FsError> {
    let path = path.as_ref();
    fs::metadata(path)
        .map_err(|source| FsError::Io {
            path: path.to_path_buf(),
            source,
        })
        .and_then(|metadata| {
            let mut permissions = metadata.permissions();
            match permissions.mode() & 0o100 {
                | mode if mode != 0 => Ok(()),
                | _ => {
                    permissions.set_mode(permissions.mode() | 0o111);
                    set_permissions(path, permissions).map_err(|source| FsError::Io {
                        path: path.to_path_buf(),
                        source,
                    })
                }
            }
        })
}
/// Confirm that a Windows executable path exists.
#[cfg(windows)]
pub fn make_executable(path: impl AsRef<Path>) -> Result<(), FsError> {
    let path = path.as_ref();
    path.is_file().then_some(()).ok_or_else(|| FsError::Io {
        path: path.to_path_buf(),
        source: std::io::Error::new(io::ErrorKind::NotFound, "executable does not exist"),
    })
}
/// Resolve and create a stable namespace beneath an application's platform cache directory.
pub fn project_cache_directory(qualifier: &str, organization: &str, application: &str, namespace: &SafePath) -> Result<PathBuf, FsError> {
    let directories = ProjectDirs::from(qualifier, organization, application);
    project_cache_directory_from(
        qualifier,
        organization,
        application,
        namespace,
        directories.as_ref().map(ProjectDirs::cache_dir),
    )
}
pub(crate) fn project_cache_directory_from(
    qualifier: &str,
    organization: &str,
    application: &str,
    namespace: &SafePath,
    cache_root: Option<&Path>,
) -> Result<PathBuf, FsError> {
    cache_root
        .ok_or_else(|| FsError::ProjectDirectoryUnavailable {
            qualifier: qualifier.to_string(),
            organization: organization.to_string(),
            application: application.to_string(),
        })
        .and_then(|root| {
            let path = root.join(namespace.as_path());
            create_dir_all(&path)
                .map(|()| path.clone())
                .map_err(|source| FsError::Io { path, source })
        })
}
/// Resolve and create a stable namespace beneath an application's platform data directory.
pub fn project_data_directory(qualifier: &str, organization: &str, application: &str, namespace: &SafePath) -> Result<PathBuf, FsError> {
    let directories = ProjectDirs::from(qualifier, organization, application);
    project_data_directory_from(
        qualifier,
        organization,
        application,
        namespace,
        directories.as_ref().map(ProjectDirs::data_local_dir),
    )
}
pub(crate) fn project_data_directory_from(
    qualifier: &str,
    organization: &str,
    application: &str,
    namespace: &SafePath,
    data_root: Option<&Path>,
) -> Result<PathBuf, FsError> {
    data_root
        .ok_or_else(|| FsError::ProjectDirectoryUnavailable {
            qualifier: qualifier.to_string(),
            organization: organization.to_string(),
            application: application.to_string(),
        })
        .and_then(|root| {
            let path = root.join(namespace.as_path());
            create_dir_all(&path)
                .map(|()| path.clone())
                .map_err(|source| FsError::Io { path, source })
        })
}
/// Read a UTF-8 file completely.
pub fn read_text(path: impl AsRef<Path>) -> Result<String, FsError> {
    let path = path.as_ref();
    read_to_string(path).map_err(|source| FsError::Io {
        path: path.to_path_buf(),
        source,
    })
}
/// Read at most `limit` bytes from a user-selected UTF-8 file.
pub fn read_text_bounded(path: impl AsRef<Path>, limit: usize) -> Result<String, FsError> {
    let path = path.as_ref();
    File::open(path)
        .and_then(|file| {
            let mut bytes = Vec::new();
            file.take(u64::try_from(limit).unwrap_or(u64::MAX).saturating_add(1))
                .read_to_end(&mut bytes)
                .and_then(|_| {
                    if bytes.len() > limit {
                        Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!("Selected file exceeds the size limit of {limit} bytes"),
                        ))
                    } else {
                        String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
                    }
                })
        })
        .map_err(|source| FsError::Io {
            path: path.to_path_buf(),
            source,
        })
}
/// Atomically save bounded caller-owned bytes at a user-selected destination.
pub fn write_bytes(path: impl AsRef<Path>, content: &[u8]) -> Result<(), FsError> {
    let path = path.as_ref();
    tempfile::NamedTempFile::new_in(SafePath::parent_or_current(path))
        .and_then(|mut file| {
            file.write_all(content)
                .and_then(|()| file.as_file().sync_all())
                .and_then(|()| file.persist(path).map(|_| ()).map_err(|error| error.error))
        })
        .map_err(|source| FsError::Io {
            path: path.to_path_buf(),
            source,
        })
}
/// Save `content` at a user-selected destination, without losing changes made there since the review.
///
/// `original` is the hexadecimal SHA-256 of the reviewed text.
/// An existing file is replaced only while it still holds that text, and it keeps its permissions and byte order mark. Returns whether a file was replaced.
pub fn write_reviewed(path: impl AsRef<Path>, content: &str, original: &str) -> Result<bool, FsError> {
    const MARK: &str = "\u{feff}";
    let path = path.as_ref();
    let changed = || FsError::Changed(path.to_path_buf());
    let failed = |source: io::Error| FsError::Io {
        path: path.to_path_buf(),
        source,
    };
    let staged = |mark: &str| {
        let file = tempfile::NamedTempFile::new_in(SafePath::parent_or_current(path)).and_then(|mut file| {
            file.write_all(mark.as_bytes())
                .and_then(|()| file.write_all(content.as_bytes()))
                .and_then(|()| file.as_file().sync_all())
                .map(|()| file)
        });
        file.map_err(failed)
    };
    let reviewed = || {
        let text = read_text_bounded(path, REVIEWED_LIMIT).map_err(|why| match why {
            | FsError::Io { source, .. } if source.kind() == io::ErrorKind::InvalidData => changed(),
            | other => other,
        });
        text.and_then(|text| {
            let (mark, text) = text.strip_prefix(MARK).map_or(("", text.as_str()), |text| (MARK, text));
            let digest = HEXLOWER.encode(ring::digest::digest(&SHA256, text.as_bytes()).as_ref());
            (digest == original).then_some(mark).ok_or_else(changed)
        })
    };
    let create = || {
        staged("").and_then(|file| {
            let created = file.persist_noclobber(path).map(|_| false).map_err(|why| why.error);
            created.map_err(|why| {
                if why.kind() == io::ErrorKind::AlreadyExists {
                    changed()
                } else {
                    failed(why)
                }
            })
        })
    };
    let replace = |permissions: std::fs::Permissions| {
        let ready = reviewed().and_then(staged);
        let ready = ready.and_then(|file| file.as_file().set_permissions(permissions).map(|()| file).map_err(failed));
        // Writing takes time, so look again right before the replacement.
        let checked = ready.and_then(|file| reviewed().map(|_| file));
        checked.and_then(|file| file.persist(path).map(|_| true).map_err(|why| failed(why.error)))
    };
    match path.symlink_metadata() {
        | Ok(metadata) if metadata.is_file() && metadata.permissions().readonly() => Err(failed(io::ErrorKind::PermissionDenied.into())),
        | Ok(metadata) if metadata.is_file() => replace(metadata.permissions()),
        | Ok(_) => Err(FsError::UnsafeDestination(path.to_path_buf())),
        | Err(why) if why.kind() == io::ErrorKind::NotFound => create(),
        | Err(why) => Err(failed(why)),
    }
}
/// Atomically save UTF-8 text at a user-selected destination.
pub fn write_text(path: impl AsRef<Path>, content: &str) -> Result<(), FsError> {
    write_bytes(path, content.as_bytes())
}
