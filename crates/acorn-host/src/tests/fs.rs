use crate::fs::{
    file_checksum, file_uri_to_path, project_cache_directory_from, project_data_directory_from, write_reviewed, FsError, SafePath, TempDir,
};
use acorn_core::util::ChecksumAlgorithm;
use ring::digest::{Algorithm, SHA1_FOR_LEGACY_USE_ONLY, SHA256, SHA384, SHA512};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Hexadecimal SHA-256 of the text `old`.
const REVIEWED: &str = "cba06b5736faf67e54b07b561eae94395e774c517a7d910a54369e1263ccfbd4";

#[test]
fn test_binary_save_replaces_existing_destination() {
    let directory = TempDir::create("binary-save").unwrap();
    let path = directory.path().join("export.pdf");
    fs::write(&path, b"old trailing contents").unwrap();
    crate::fs::write_bytes(&path, &[0, 255, 128, 10]).unwrap();
    assert_eq!(fs::read(&path).unwrap(), [0, 255, 128, 10]);
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
}
#[test]
fn test_checksum_reads_file() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let path = directory.path().join("value.txt");
    fs::write(&path, b"acorn").expect("write fixture");
    let checksum = file_checksum(&path, None).expect("checksum");
    assert_eq!(checksum.algorithm, ChecksumAlgorithm::Sha256);
    assert_eq!(checksum.checksum_value.len(), 64);
    let algorithms: [(&'static Algorithm, ChecksumAlgorithm, usize); 4] = [
        (&SHA1_FOR_LEGACY_USE_ONLY, ChecksumAlgorithm::Sha1, 40),
        (&SHA256, ChecksumAlgorithm::Sha256, 64),
        (&SHA384, ChecksumAlgorithm::Sha384, 96),
        (&SHA512, ChecksumAlgorithm::Sha512, 128),
    ];
    algorithms.into_iter().for_each(|(algorithm, expected, length)| {
        let checksum = file_checksum(&path, Some(algorithm)).expect("checksum");
        assert_eq!(checksum.algorithm, expected);
        assert_eq!(checksum.checksum_value.len(), length);
    });
}
#[test]
fn test_file_uri_conversion_reads_single_slash_uris() {
    #[cfg(unix)]
    let expected = PathBuf::from("/C:/tmp/acorn host.txt");
    #[cfg(windows)]
    let expected = PathBuf::from(r"C:\tmp\acorn host.txt");
    assert_eq!(file_uri_to_path("file:/C:/tmp/acorn%20host.txt").expect("drive file URI"), expected);
    assert_eq!(
        file_uri_to_path("file:/tmp/acorn.txt").expect("file URI"),
        PathBuf::from("/tmp/acorn.txt")
    );
    assert_eq!(
        file_uri_to_path("file:C:/tmp/acorn.txt").expect("file URI"),
        PathBuf::from("C:/tmp/acorn.txt")
    );
}
#[test]
fn test_file_uri_conversion_supports_localhost_and_escaped_segments() {
    #[cfg(unix)]
    let (uri, expected) = ("file://localhost/tmp/acorn%20host.txt", PathBuf::from("/tmp/acorn host.txt"));
    #[cfg(windows)]
    let (uri, expected) = ("file://localhost/C:/tmp/acorn%20host.txt", PathBuf::from(r"C:\tmp\acorn host.txt"));
    let path = file_uri_to_path(uri).expect("file URI");
    assert_eq!(path, expected);
}
#[test]
fn test_project_cache_directory_creates_namespace() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let namespace = SafePath::new("runs").expect("safe namespace");
    let path = project_cache_directory_from("org", "example", "xylem", &namespace, Some(directory.path())).expect("project cache namespace");
    assert_eq!(path, directory.path().join("runs"));
    assert!(path.is_dir());
}
#[test]
fn test_project_cache_directory_reports_creation_failure() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let root = directory.path().join("file");
    fs::write(&root, "not a directory").expect("write blocking file");
    let namespace = SafePath::new("runs").expect("safe namespace");
    assert!(matches!(
        project_cache_directory_from("org", "example", "xylem", &namespace, Some(&root)),
        Err(FsError::Io { path, .. }) if path == root.join("runs")
    ));
}
#[test]
fn test_project_cache_directory_reports_unavailable_root() {
    let namespace = SafePath::new("runs").expect("safe namespace");
    assert!(matches!(
        project_cache_directory_from("org", "example", "xylem", &namespace, None),
        Err(FsError::ProjectDirectoryUnavailable { qualifier, organization, application })
            if qualifier == "org" && organization == "example" && application == "xylem"
    ));
}
#[test]
fn test_project_data_directory_creates_namespace() {
    let directory = tempfile::tempdir().expect("data root");
    let namespace = SafePath::new("logs/vocabulary").expect("safe namespace");
    let path = project_data_directory_from("org", "example", "xylem", &namespace, Some(directory.path())).expect("project data namespace");
    assert!(path.is_dir());
    assert!(path.ends_with("logs/vocabulary"));
}
#[test]
fn test_reviewed_save_keeps_a_changed_file() {
    let directory = TempDir::create("reviewed-text-test").unwrap();
    let path = directory.path().join("data.json");
    assert!(!write_reviewed(&path, "new", REVIEWED).unwrap(), "a new file replaces nothing");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    let why = write_reviewed(&path, "newer", REVIEWED).unwrap_err();
    assert!(matches!(why, FsError::Changed(_)), "{why}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    std::fs::write(&path, [255]).unwrap();
    assert!(matches!(write_reviewed(&path, "newer", REVIEWED), Err(FsError::Changed(_))), "not text");
    assert_eq!(std::fs::read(&path).unwrap(), [255]);
    assert!(
        write_reviewed(directory.path(), "newer", REVIEWED).is_err(),
        "a folder is not a destination"
    );
    let left = std::fs::read_dir(directory.path()).unwrap().count();
    assert_eq!(left, 1, "no staged file is left behind");
}
#[cfg(unix)]
#[test]
fn test_reviewed_save_keeps_permissions_and_refuses_links() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let directory = TempDir::create("reviewed-text-test").unwrap();
    let path = directory.path().join("data.json");
    fs::write(&path, "old").unwrap();
    fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    let link = directory.path().join("link.json");
    symlink(&path, &link).unwrap();
    assert!(write_reviewed(&link, "new", REVIEWED).is_err());
    assert!(write_reviewed(&path, "new", REVIEWED).unwrap());
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o640);
}
#[test]
fn test_reviewed_save_refuses_a_read_only_file() {
    let directory = TempDir::create("reviewed-text-test").unwrap();
    let path = directory.path().join("data.json");
    fs::write(&path, "old").unwrap();
    let writable = fs::metadata(&path).unwrap().permissions();
    let mut read_only = writable.clone();
    read_only.set_readonly(true);
    fs::set_permissions(&path, read_only).unwrap();
    assert!(write_reviewed(&path, "new", REVIEWED).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "old");
    fs::set_permissions(&path, writable).unwrap();
}
#[test]
fn test_reviewed_save_replaces_the_reviewed_text() {
    let directory = TempDir::create("reviewed-text-test").unwrap();
    let path = directory.path().join("data.json");
    std::fs::write(&path, "\u{feff}old").unwrap();
    assert!(write_reviewed(&path, "new", REVIEWED).unwrap());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "\u{feff}new", "the byte order mark stays");
}
#[test]
fn test_safe_path_rejects_empty_traversal_and_absolute_paths() {
    assert!(SafePath::new("").is_err());
    assert!(SafePath::new("../escape").is_err());
    assert!(SafePath::new("/absolute").is_err());
    assert!(SafePath::new(r"C:\absolute").is_err());
    assert_eq!(SafePath::new("./nested/file").expect("safe path").as_path(), Path::new("nested/file"));
}
#[test]
fn test_selected_text_bounds_and_atomic_save() {
    let directory = super::super::fs::TempDir::create("selected-text-test").unwrap();
    let path = directory.path().join("data.json");
    super::super::fs::write_text(&path, "old").unwrap();
    assert_eq!(super::super::fs::read_text_bounded(&path, 3).unwrap(), "old");
    let oversize = super::super::fs::read_text_bounded(&path, 2).unwrap_err();
    assert!(oversize.to_string().contains("exceeds the size limit of 2 bytes"), "{oversize}");
    super::super::fs::write_text(&path, "new").unwrap();
    assert_eq!(super::super::fs::read_text_bounded(&path, 3).unwrap(), "new");
    std::fs::write(&path, [255]).unwrap();
    assert!(super::super::fs::read_text_bounded(&path, 3).is_err());
}
#[test]
fn test_temporary_directory_is_cleaned_up() {
    let path = {
        let directory = TempDir::create("acorn-host-test").expect("temporary directory");
        directory.path().to_path_buf()
    };
    assert!(!path.exists());
}
