use super::*;
use std::{fs, process::Command};

fn fixture_git(root: &Path, args: &[&str]) {
    assert!(Command::new("git")
        .current_dir(root)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .status()
        .unwrap()
        .success());
}

#[test]
fn test_history_uses_committed_blobs_and_reports_deletions() {
    let root = tempfile::tempdir().unwrap();
    fixture_git(root.path(), &["init", "-q"]);
    fs::write(root.path().join("keep.json"), "original").unwrap();
    fs::write(root.path().join("gone.json"), "deleted").unwrap();
    fixture_git(root.path(), &["add", "."]);
    fixture_git(
        root.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "first",
        ],
    );
    fs::remove_file(root.path().join("gone.json")).unwrap();
    fs::write(root.path().join("keep.json"), "committed").unwrap();
    fixture_git(root.path(), &["add", "-A"]);
    fixture_git(
        root.path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "second",
        ],
    );
    fs::write(root.path().join("keep.json"), "uncommitted").unwrap();
    let (folder, identity) = snapshot(
        root.path(),
        &Selection {
            revision: "HEAD".into(),
            base: "HEAD~1".into(),
        },
        &CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(folder.files, vec![("keep.json".into(), b"committed".to_vec())]);
    assert_eq!(identity.get("deleted_files"), Some(&json!(["gone.json"])));
    assert_eq!(fs::read_to_string(root.path().join("keep.json")).unwrap(), "uncommitted");
}
#[test]
fn test_rejects_revision_options_and_ranges() {
    for revision in ["--help", "HEAD..main", "HEAD:path", "HEAD@{1}", "a\nb", ""] {
        assert!(Selection {
            revision: revision.into(),
            base: String::new()
        }
        .validate()
        .is_err());
    }
}
