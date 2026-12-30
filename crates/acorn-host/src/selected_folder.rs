//! Capability-scoped traversal of one explicitly selected directory.
use super::SafePath;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use std::{
    fs,
    io::{self, Read},
    path::Path,
};

/// Bounded binary files from a selected directory.
pub type BinaryFolder = SelectedFolder<Vec<u8>>;
/// Bounded UTF-8 files from a selected directory.
pub type TextFolder = SelectedFolder<String>;
#[derive(Default)]
struct Intake<T> {
    result: SelectedFolder<T>,
    bytes: usize,
    visited: usize,
}
/// Bounded files and a partial-intake rejection count.
#[derive(Debug, Default)]
pub struct SelectedFolder<T> {
    /// Sanitized relative names and contents in lexical order.
    pub files: Vec<(String, T)>,
    /// Rejected entries; one final rejection also represents a traversal ceiling.
    pub skipped: usize,
}
impl BinaryFolder {
    /// Stage all files beneath a caller-owned private root, rejecting partial snapshots.
    ///
    /// The caller must own the destination exclusively. Empty directories are not payload files.
    pub fn stage_complete(&self, root: &Path) -> io::Result<()> {
        let total = self.files.iter().fold(0usize, |sum, (_, bytes)| sum.saturating_add(bytes.len()));

        let invalid_selected_folder = self.skipped != 0
            || self.files.is_empty()
            || self.files.len() > 500
            || total > 32 * 1024 * 1024
            || self.files.iter().any(|(_, bytes)| bytes.len() > 2 * 1024 * 1024);
        if invalid_selected_folder {
            Err(io::Error::new(io::ErrorKind::InvalidData, "Incomplete or oversized folder snapshot"))
        } else {
            self.files.iter().try_for_each(|(name, bytes)| {
                SafePath::new(name)
                    .and_then(|path| path.materialize_under(root))
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
                    .and_then(|path| fs::create_dir_all(SafePath::parent_or_current(&path)).and_then(|()| fs::write(path, bytes)))
            })
        }
    }
}
/// Load regular files of any format using the same bounds as [`read_text_folder`].
///
/// Callers requiring a complete snapshot must reject any nonzero `skipped` count.
pub fn read_binary_folder(path: &Path) -> io::Result<BinaryFolder> {
    read_folder(path, |_| true, Ok)
}
fn read_file(directory: &Dir, name: &str) -> io::Result<Vec<u8>> {
    let mut options = OpenOptions::new();
    options.read(true).follow(FollowSymlinks::No);
    directory.open_with(name, &options).and_then(|file| {
        file.metadata().and_then(|metadata| {
            if !metadata.is_file() {
                Err(io::Error::new(io::ErrorKind::InvalidData, "Expected regular file"))
            } else {
                let mut bytes = Vec::new();
                file.take(2 * 1024 * 1024 + 1).read_to_end(&mut bytes).and_then(|_| {
                    if bytes.len() > 2 * 1024 * 1024 {
                        Err(io::Error::new(io::ErrorKind::InvalidData, "File too large"))
                    } else {
                        Ok(bytes)
                    }
                })
            }
        })
    })
}
fn read_folder<T: Default>(path: &Path, supported: fn(&str) -> bool, decode: fn(Vec<u8>) -> io::Result<T>) -> io::Result<SelectedFolder<T>> {
    path.symlink_metadata().and_then(|metadata| {
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            Err(io::Error::new(io::ErrorKind::InvalidInput, "Select a real directory"))
        } else {
            Dir::open_ambient_dir(path, ambient_authority()).map(|directory| {
                let mut intake = Intake::default();
                visit(&directory, "", 0, &mut intake, supported, decode);
                intake.result.files.sort_by(|left, right| left.0.cmp(&right.0));
                intake.result
            })
        }
    })
}
/// Load at most 500 UTF-8 files, 2 MiB each and 32 MiB total, without following links.
///
/// Traversal stops at 10,000 entries and 20 path components. Only the selected
/// ambient root is opened; descendant access is capability-scoped and no-follow.
pub fn read_text_folder(path: &Path) -> io::Result<TextFolder> {
    read_folder(path, supported, |bytes| {
        String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
    })
}
fn supported(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "cff" | "json" | "jsonc" | "jsonld" | "md" | "rdf" | "svg" | "toml" | "ttl" | "txt" | "yaml" | "yml" | "zonf"
            )
        })
}
fn visit<T>(directory: &Dir, prefix: &str, depth: usize, intake: &mut Intake<T>, supported: fn(&str) -> bool, decode: fn(Vec<u8>) -> io::Result<T>) {
    if depth >= 20 || intake.visited >= 10000 || intake.result.files.len() >= 500 {
        intake.result.skipped = intake.result.skipped.saturating_add(1);
    } else {
        match directory.entries() {
            | Ok(entries) => {
                let remaining = 10000usize.saturating_sub(intake.visited);
                let mut entries = entries.take(remaining.saturating_add(1)).collect::<Vec<_>>();
                entries.sort_by_key(|entry| entry.as_ref().ok().map(|entry| entry.file_name()));
                for entry in entries {
                    if intake.visited >= 10000 || intake.result.files.len() >= 500 {
                        intake.result.skipped = intake.result.skipped.saturating_add(1);
                    } else {
                        intake.visited = intake.visited.saturating_add(1);
                        let entry = entry.and_then(|entry| {
                            let name = entry
                                .file_name()
                                .into_string()
                                .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Non-UTF8 filename"));
                            name.and_then(|name| {
                                if name.chars().any(|c| c.is_control() || matches!(c, ':' | '\\' | '/')) || name == "." || name == ".." {
                                    Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid filename"))
                                } else {
                                    entry.file_type().map(|kind| (name, kind))
                                }
                            })
                        });
                        match entry {
                            | Ok((name, kind)) => {
                                let relative = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
                                if kind.is_dir() {
                                    match directory.open_dir_nofollow(&name) {
                                        | Ok(child) => visit(&child, &relative, depth.saturating_add(1), intake, supported, decode),
                                        | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
                                    }
                                } else if kind.is_file() && supported(&name) {
                                    let loaded_file = read_file(directory, &name).and_then(|bytes| {
                                        let length = bytes.len();
                                        decode(bytes).map(|content| (content, length))
                                    });
                                    match loaded_file {
                                        | Ok((content, length)) if intake.bytes.saturating_add(length) <= 32 * 1024 * 1024 => {
                                            intake.bytes = intake.bytes.saturating_add(length);
                                            intake.result.files.push((relative, content));
                                        }
                                        | _ => intake.result.skipped = intake.result.skipped.saturating_add(1),
                                    }
                                } else {
                                    intake.result.skipped = intake.result.skipped.saturating_add(1);
                                }
                            }
                            | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
                        }
                    }
                }
            }
            | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_depth_and_total_byte_limits() {
        let root = tempfile::tempdir().unwrap();
        let nested = (0..20).fold(root.path().to_path_buf(), |path, _| path.join("nested"));
        fs::create_dir_all(&nested).unwrap();
        fs::write(nested.join("too-deep.txt"), "excluded").unwrap();
        for index in 0..17 {
            fs::write(root.path().join(format!("file-{index:02}.txt")), vec![b'a'; 2 * 1024 * 1024]).unwrap();
        }
        let result = read_text_folder(root.path()).unwrap();
        assert_eq!(result.files.len(), 16);
        assert_eq!(result.files.iter().map(|file| file.1.len()).sum::<usize>(), 32 * 1024 * 1024);
        assert_eq!(result.skipped, 2);
    }
    #[test]
    fn test_nested_text_and_rejection_summary() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("nested")).unwrap();
        fs::write(root.path().join("nested/b.json"), "{}").unwrap();
        fs::write(root.path().join("a.yaml"), "name: example").unwrap();
        fs::write(root.path().join("bad.txt"), [255]).unwrap();
        fs::write(root.path().join("ignored.exe"), "ignored").unwrap();
        fs::write(root.path().join("nested/c.toml"), "name = \"example\"").unwrap();
        fs::write(root.path().join("nested/d.jsonc"), "{}").unwrap();
        fs::write(root.path().join("nested/e.zonf"), "name:example").unwrap();
        let result = read_text_folder(root.path()).unwrap();
        assert_eq!(
            result.files.iter().map(|file| file.0.as_str()).collect::<Vec<_>>(),
            ["a.yaml", "nested/b.json", "nested/c.toml", "nested/d.jsonc", "nested/e.zonf"]
        );
        assert_eq!(result.skipped, 2);
    }
    #[test]
    fn test_selection_count_and_file_size_limits() {
        let root = tempfile::tempdir().unwrap();
        fs::write(root.path().join("000-too-big.txt"), vec![b'a'; 2 * 1024 * 1024 + 1]).unwrap();
        for index in 0..501 {
            fs::write(root.path().join(format!("file-{index:03}.json")), "{}").unwrap();
        }
        let result = read_text_folder(root.path()).unwrap();
        assert_eq!(result.files.len(), 500);
        assert_eq!(result.skipped, 2);
    }
    #[cfg(unix)]
    #[test]
    fn test_symlinks_cannot_read_outside_selected_root() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("secret.txt"), "private").unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("linked-directory")).unwrap();
        std::os::unix::fs::symlink(outside.path().join("secret.txt"), root.path().join("linked.txt")).unwrap();
        let result = read_text_folder(root.path()).unwrap();
        assert!(result.files.is_empty());
        assert_eq!(result.skipped, 2);
        assert!(read_text_folder(&root.path().join("linked-directory")).is_err());
    }
}
