//! Direct SWHID command parity with the bounded native route.
use acorn::io::mcp::SwhidInput;
use acorn::io::swhid::CalculationKind;
use acorn::io::ApiResult;
use assert_cmd::Command;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

#[allow(clippy::expect_used)]
fn direct(root: &std::path::Path, args: &[&str]) -> std::process::Output {
    Command::cargo_bin("acorn")
        .expect("resolve acorn binary")
        .current_dir(root)
        .arg("--no-local-database")
        .arg("swhid")
        .args(args)
        .arg("--raw")
        .output()
        .expect("run direct SWHID command")
}
#[allow(clippy::expect_used)]
fn git(root: &std::path::Path, args: &[&str]) {
    let output = std::process::Command::new("git").current_dir(root).args(args).output().expect("run git");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
/// Every entry under `directory` with its size and permissions, so a parity failure shows the hashed tree.
fn listing(root: &Path, directory: &Path) -> Vec<String> {
    fs::read_dir(directory)
        .map(|entries| {
            entries
                .flatten()
                .flat_map(|entry| {
                    let path = entry.path();
                    let relative = path.strip_prefix(root).unwrap_or(&path).display().to_string();
                    let line = fs::symlink_metadata(&path)
                        .map(|metadata| format!("{relative} {} bytes {:?}", metadata.len(), metadata.permissions()))
                        .unwrap_or_else(|why| format!("{relative} unreadable: {why}"));
                    let children = match path.is_dir() && !path.is_symlink() {
                        | true => listing(root, &path),
                        | false => Vec::new(),
                    };
                    core::iter::once(line).chain(children)
                })
                .collect::<Vec<_>>()
        })
        .map(|mut lines| {
            lines.sort();
            lines
        })
        .unwrap_or_else(|why| vec![format!("{} unreadable: {why}", directory.display())])
}
fn native(root: &Path, path: &str, kind: CalculationKind) -> ApiResult<String> {
    SwhidInput {
        path: PathBuf::from(path),
        kind,
        reference: None,
        verify: None,
    }
    .execute(root)
    .map(|output| output.identifier)
}
#[test]
fn test_direct_swhid_file_directory_revision_and_verify_match_native() {
    let root = tempdir().expect("temporary SWHID root");
    fs::write(root.path().join("item.txt"), "bounded content").expect("write source");
    git(root.path(), &["init", "-q"]);
    git(
        root.path(),
        &["-c", "user.name=Test", "-c", "user.email=test@example.invalid", "add", "item.txt"],
    );
    git(
        root.path(),
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    let cases = [
        ("item.txt", CalculationKind::Content, "content"),
        (".", CalculationKind::Directory, "directory"),
        (".", CalculationKind::Revision, "revision"),
    ];
    for (path, kind, cli_kind) in cases {
        let expected = native(root.path(), path, kind).expect("native SWHID");
        let result = direct(root.path(), &[path, "--kind", cli_kind]);
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        assert_eq!(
            String::from_utf8_lossy(&result.stdout).trim(),
            expected,
            "{cli_kind} SWHID differs; native recalculated after the CLI run: {:?}; tree:\n{}",
            native(root.path(), path, kind),
            listing(root.path(), root.path()).join("\n")
        );
        let verified = direct(root.path(), &[path, "--kind", cli_kind, "--verify", &expected]);
        assert!(verified.status.success(), "{}", String::from_utf8_lossy(&verified.stderr));
    }
}
