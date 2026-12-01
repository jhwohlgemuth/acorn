//! Save bounded supplied repository files into a new native-selected directory.
use crate::fs::{BinaryFolder, SafePath};
use acorn_core::util::MimeType;
use alloc::collections::BTreeSet;
use data_encoding::BASE64;
use serde::Deserialize;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

/// Validated bytes whose names cannot collide or escape the new directory.
#[derive(Debug)]
pub struct PreparedSnapshot(BinaryFolder);
/// One supplied file; the path is a relative name, never native authority.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SnapshotFile {
    /// Normalized relative filename.
    pub path: String,
    /// UTF-8 text or a canonical image data URL.
    pub content: String,
}
impl TryFrom<SnapshotFile> for (String, Vec<u8>) {
    type Error = String;
    fn try_from(file: SnapshotFile) -> Result<Self, Self::Error> {
        let parts = file.path.split('/').collect::<Vec<_>>();
        let mime = MimeType::from(file.path.as_str());
        let supported = matches!(
            mime,
            MimeType::Cff
                | MimeType::Json
                | MimeType::LdJson
                | MimeType::RdfXml
                | MimeType::Turtle
                | MimeType::Yaml
                | MimeType::Markdown
                | MimeType::Text
                | MimeType::Svg
                | MimeType::Png
                | MimeType::Jpeg
                | MimeType::Webp
        );

        let invalid_snapshot_path = !supported
            || file.path.len() > 4096
            || file.path.contains(['\\', ':'])
            || file.path.chars().any(char::is_control)
            || parts.len() > 20
            || parts
                .iter()
                .any(|part| part.is_empty() || matches!(*part, "." | "..") || part.ends_with(['.', ' ']))
            || SafePath::new(&file.path).is_err();
        if invalid_snapshot_path {
            Err("Snapshot contains an unsupported or unsafe filename".into())
        } else if mime.is_raster_image() {
            let prefix = format!("data:{mime};base64,");
            file.content
                .strip_prefix(&prefix)
                .and_then(|payload| {
                    BASE64
                        .decode(payload.as_bytes())
                        .ok()
                        .filter(|bytes| bytes.len() <= 2 * 1024 * 1024 && mime.signature(bytes) && BASE64.encode(bytes) == payload)
                })
                .map(|bytes| (file.path, bytes))
                .ok_or_else(|| "Snapshot contains an invalid or oversized image".into())
        } else if file.content.len() > 2 * 1024 * 1024 {
            Err("Snapshot text exceeds 2 MiB per file".into())
        } else {
            Ok((file.path, file.content.into_bytes()))
        }
    }
}
impl From<PreparedSnapshot> for BinaryFolder {
    fn from(snapshot: PreparedSnapshot) -> Self {
        snapshot.0
    }
}
impl PreparedSnapshot {
    /// Write a unique private subdirectory beneath the native-selected parent.
    ///
    /// Existing files are never replaced. Failed staging is removed by the temporary-directory guard.
    pub fn save(self, parent: &Path) -> Result<String, String> {
        parent
            .symlink_metadata()
            .map_err(|_| "Cannot inspect the selected destination".to_string())
            .and_then(|metadata| {
                if metadata.is_dir() && !metadata.file_type().is_symlink() {
                    tempfile::Builder::new()
                        .prefix("acorn-snapshot-")
                        .tempdir_in(parent)
                        .map_err(|_| "Cannot create a new snapshot folder in the selected destination".to_string())
                        .and_then(|directory| {
                            self.stage(directory.path())
                                .map_err(|_| "Cannot save the complete snapshot; no existing files were replaced".to_string())
                                .map(|()| {
                                    directory
                                        .keep()
                                        .file_name()
                                        .map(|name| name.to_string_lossy().into_owned())
                                        .unwrap_or_default()
                                })
                        })
                } else {
                    Err("Select a real destination directory".into())
                }
            })
    }
    fn stage(&self, root: &Path) -> io::Result<()> {
        self.0.files.iter().try_for_each(|(name, bytes)| {
            SafePath::new(name)
                .and_then(|path| path.materialize_under(root))
                .map_err(|why| io::Error::new(io::ErrorKind::InvalidData, why))
                .and_then(|path| {
                    fs::create_dir_all(SafePath::parent_or_current(&path))
                        .and_then(|()| fs::OpenOptions::new().write(true).create_new(true).open(path))
                        .and_then(|mut file| file.write_all(bytes))
                })
        })
    }
}
impl TryFrom<Vec<SnapshotFile>> for PreparedSnapshot {
    type Error = String;
    /// Validate all supplied paths and bounds before opening a destination dialog.
    fn try_from(files: Vec<SnapshotFile>) -> Result<Self, Self::Error> {
        let total = files.iter().fold(0usize, |sum, file| sum.saturating_add(file.content.len()));
        if files.is_empty() || files.len() > 500 || total > 32 * 1024 * 1024 || files.iter().any(|file| file.path.len() > 4096) {
            Err("Choose 1–500 files with at most 32 MiB of supplied content".into())
        } else {
            let paths = files.iter().map(|file| file.path.to_lowercase()).collect::<BTreeSet<_>>();
            let collision = paths.len() != files.len()
                || paths
                    .iter()
                    .any(|path| path.match_indices('/').any(|(end, _)| paths.contains(&path[..end])));
            if collision {
                Err("Snapshot filenames collide with another file or directory".into())
            } else {
                files
                    .into_iter()
                    .map(TryInto::try_into)
                    .collect::<Result<Vec<_>, _>>()
                    .map(|files| Self(BinaryFolder { files, skipped: 0 }))
            }
        }
    }
}
