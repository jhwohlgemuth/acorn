//! Capability-scoped traversal of one explicitly selected directory.
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
use cap_std::{
    ambient_authority,
    fs::{Dir, OpenOptions},
};
use std::{
    io::{self, Read},
    path::Path,
};

#[derive(Default)]
struct Intake {
    result: TextFolder,
    bytes: usize,
    visited: usize,
}

/// Bounded text files and a partial-intake rejection count.
#[derive(Debug, Default)]
pub struct TextFolder {
    /// Sanitized relative names and UTF-8 contents in lexical order.
    pub files: Vec<(String, String)>,
    /// Rejected entries; one final rejection also represents a traversal ceiling.
    pub skipped: usize,
}
fn read_file(directory: &Dir, name: &str) -> io::Result<String> {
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
                        String::from_utf8(bytes).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
                    }
                })
            }
        })
    })
}
/// Load at most 500 UTF-8 files, 2 MiB each and 32 MiB total, without following links.
///
/// Traversal stops at 10,000 entries and 20 path components. Only the selected
/// ambient root is opened; descendant access is capability-scoped and no-follow.
pub fn read_text_folder(path: &Path) -> io::Result<TextFolder> {
    path.symlink_metadata().and_then(|metadata| {
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            Err(io::Error::new(io::ErrorKind::InvalidInput, "Select a real directory"))
        } else {
            Dir::open_ambient_dir(path, ambient_authority()).map(|directory| {
                let mut intake = Intake::default();
                visit(&directory, "", 0, &mut intake);
                intake.result.files.sort_by(|left, right| left.0.cmp(&right.0));
                intake.result
            })
        }
    })
}
fn supported(name: &str) -> bool {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            matches!(
                extension.to_ascii_lowercase().as_str(),
                "cff" | "json" | "jsonld" | "rdf" | "ttl" | "yaml" | "yml" | "md" | "txt" | "svg"
            )
        })
}
fn visit(directory: &Dir, prefix: &str, depth: usize, intake: &mut Intake) {
    if depth >= 20 || intake.visited >= 10000 || intake.result.files.len() >= 500 {
        intake.result.skipped = intake.result.skipped.saturating_add(1);
    } else {
        match directory.entries() {
            | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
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
                            | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
                            | Ok((name, kind)) => {
                                let relative = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
                                if kind.is_dir() {
                                    match directory.open_dir_nofollow(&name) {
                                        | Ok(child) => visit(&child, &relative, depth.saturating_add(1), intake),
                                        | Err(_) => intake.result.skipped = intake.result.skipped.saturating_add(1),
                                    }
                                } else if kind.is_file() && supported(&name) {
                                    match read_file(directory, &name) {
                                        | Ok(content) if intake.bytes.saturating_add(content.len()) <= 32 * 1024 * 1024 => {
                                            intake.bytes = intake.bytes.saturating_add(content.len());
                                            intake.result.files.push((relative, content));
                                        }
                                        | _ => intake.result.skipped = intake.result.skipped.saturating_add(1),
                                    }
                                } else {
                                    intake.result.skipped = intake.result.skipped.saturating_add(1);
                                }
                            }
                        }
                    }
                }
            }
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
        let result = read_text_folder(root.path()).unwrap();
        assert_eq!(
            result.files.iter().map(|file| file.0.as_str()).collect::<Vec<_>>(),
            ["a.yaml", "nested/b.json"]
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
