use crate::test::util::fixture_path;
use assert_cmd::Command;
use std::fs::{copy, create_dir_all, read_to_string, write};
use std::path::{Path, PathBuf};
use std::process::Output;
use tempfile::tempdir;

/// List every file below `root`, recursively.
fn files_below(root: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .expect("read directory")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .flat_map(|path| match path.is_dir() {
            | true => files_below(&path),
            | false => vec![path],
        })
        .collect()
}
/// Run `acorn link` from `root` without a local database.
fn link(root: &Path, arguments: &[&str]) -> Output {
    Command::cargo_bin("acorn")
        .expect("resolve acorn binary")
        .current_dir(root)
        .env("NO_COLOR", "1")
        .args(["--no-local-database", "link"])
        .args(arguments)
        .output()
        .expect("run link command")
}
/// Collect every `.jsonld` artifact below `root`, relative to it and sorted.
fn linked_artifacts(root: &Path) -> Vec<String> {
    let mut found = files_below(root)
        .into_iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "jsonld"))
        .map(|path| path.strip_prefix(root).expect("artifact below root").to_string_lossy().replace('\\', "/"))
        .collect::<Vec<_>>();
    found.sort();
    found
}
/// Copy a fixture to `relative` below `root` and return the destination.
fn place(root: &Path, fixture: &str, relative: &str) -> PathBuf {
    let destination = root.join(relative);
    create_dir_all(destination.parent().expect("fixture parent")).expect("create fixture directory");
    copy(fixture_path(fixture), &destination).expect("copy fixture");
    destination
}
#[cfg(not(feature = "exec"))]
#[test]
fn test_link_configuration_requires_exec_feature() {
    let root = tempdir().expect("temporary link root");
    let source = place(root.path(), "data/valid_project/index.json", "index.json");
    write(root.path().join("acorn.json"), "{}").expect("write configuration");
    let output = link(root.path(), &["index.json", "--config", "acorn.json"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("configured Rhai link hooks require the `exec` feature"));
    assert!(!source.with_extension("jsonld").exists());
}
#[test]
fn test_link_directory_dry_run_writes_nothing() {
    let root = tempdir().expect("temporary link root");
    let json = place(root.path(), "data/valid_project/index.json", "a/index.json");
    let yaml = place(root.path(), "schema/rads/valid.yaml", "b/project.yaml");
    let originals = [read_to_string(&json).expect("read JSON"), read_to_string(&yaml).expect("read YAML")];
    let output = link(root.path(), &[".", "--dry-run"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(linked_artifacts(root.path()).is_empty());
    assert_eq!(
        [read_to_string(&json).expect("read JSON"), read_to_string(&yaml).expect("read YAML")],
        originals
    );
}
#[test]
fn test_link_directory_is_deterministic_across_runs() {
    let root = tempdir().expect("temporary link root");
    place(root.path(), "data/valid_project/index.json", "a/index.json");
    place(root.path(), "schema/rads/valid.yaml", "b/project.yaml");
    place(root.path(), "data/valid_highlight/index.json", "c/index.json");
    let first = link(root.path(), &["."]);
    assert!(first.status.success(), "{}", String::from_utf8_lossy(&first.stderr));
    let artifacts = ["a/index.jsonld", "b/project.jsonld", "c/index.jsonld"]
        .map(|relative| read_to_string(root.path().join(relative)).expect("read linked artifact"));
    let second = link(root.path(), &["."]);
    assert!(second.status.success(), "{}", String::from_utf8_lossy(&second.stderr));
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(
        ["a/index.jsonld", "b/project.jsonld", "c/index.jsonld"]
            .map(|relative| read_to_string(root.path().join(relative)).expect("read relinked artifact")),
        artifacts
    );
}
#[test]
fn test_link_directory_links_every_document_beside_its_source() {
    let root = tempdir().expect("temporary link root");
    let json = place(root.path(), "data/valid_project/index.json", "a/index.json");
    let yaml = place(root.path(), "schema/rads/valid.yaml", "b/project.yaml");
    let originals = [read_to_string(&json).expect("read JSON"), read_to_string(&yaml).expect("read YAML")];
    let output = link(root.path(), &["."]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(linked_artifacts(root.path()), vec!["a/index.jsonld", "b/project.jsonld"]);
    assert_eq!(
        [read_to_string(&json).expect("read JSON"), read_to_string(&yaml).expect("read YAML")],
        originals
    );
}
#[test]
fn test_link_duplicate_destination_fails_without_writing() {
    let root = tempdir().expect("temporary link root");
    place(root.path(), "data/valid_project/index.json", "index.json");
    place(root.path(), "schema/rads/valid.yaml", "index.yaml");
    let output = link(root.path(), &["."]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("conflicting workflow destination"));
    assert!(linked_artifacts(root.path()).is_empty());
}
#[test]
fn test_link_ignore_skips_matching_documents() {
    let root = tempdir().expect("temporary link root");
    place(root.path(), "data/valid_project/index.json", "a/index.json");
    place(root.path(), "schema/rads/valid.yaml", "b/project.yaml");
    place(root.path(), "data/invalid_project_a/index.json", "skip/index.json");
    let output = link(root.path(), &[".", "--ignore", "^(b|skip)/"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(linked_artifacts(root.path()), vec!["a/index.jsonld"]);
}
#[test]
fn test_link_invalid_document_blocks_every_write() {
    let root = tempdir().expect("temporary link root");
    place(root.path(), "data/valid_project/index.json", "a/index.json");
    place(root.path(), "data/invalid_project_a/index.json", "b/index.json");
    let output = link(root.path(), &["."]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Email address must be in the format name@example.com"));
    assert!(linked_artifacts(root.path()).is_empty());
}
#[test]
fn test_link_malformed_document_fails_without_writing() {
    let root = tempdir().expect("temporary link root");
    let source = root.path().join("index.json");
    write(&source, "{\"title\":").expect("write malformed document");
    let output = link(root.path(), &["index.json"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("EOF while parsing"));
    assert_eq!(read_to_string(&source).expect("read malformed document"), "{\"title\":");
    assert!(linked_artifacts(root.path()).is_empty());
}
#[test]
fn test_link_missing_configuration_fails_without_writing() {
    let root = tempdir().expect("temporary link root");
    place(root.path(), "data/valid_project/index.json", "index.json");
    let output = link(root.path(), &["index.json", "--config", "missing.json"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Configuration file does not exist — missing.json"));
    assert!(linked_artifacts(root.path()).is_empty());
}
#[test]
fn test_link_yaml_source_writes_json_linked_data() {
    let root = tempdir().expect("temporary link root");
    let source = place(root.path(), "schema/rads/valid.yaml", "project.yaml");
    let original = read_to_string(&source).expect("read YAML");
    let output = link(root.path(), &["./project.yaml"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let linked = read_to_string(root.path().join("project.jsonld")).expect("read linked artifact");
    let value = serde_json::from_str::<serde_json::Value>(&linked).expect("linked artifact is JSON");
    assert!(value.get("@context").is_some(), "{linked}");
    assert_eq!(read_to_string(&source).expect("read YAML"), original);
}
