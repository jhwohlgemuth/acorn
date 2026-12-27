#![allow(clippy::unwrap_used)]
//! Runs the built binary.
use assert_cmd::Command;
use std::{env, fs, process};

fn check(name: &str, content: &str) -> assert_cmd::assert::Assert {
    let path = env::temp_dir().join(format!("sprout-{}-{name}.json", process::id()));
    fs::write(&path, content).unwrap();
    let assert = Command::cargo_bin("sprout")
        .unwrap()
        .args(["-vv", "check", "--format", "json"])
        .arg(&path)
        .assert();
    fs::remove_file(&path).unwrap();
    assert
}

#[test]
fn test_check_keeps_stdout_parseable() {
    let output = check("complete", r#"{"title": "a", "body": "b"}"#).success().get_output().clone();
    assert!(serde_json::from_slice::<serde_json::Value>(&output.stdout).is_ok());
    assert!(!output.stderr.is_empty());
}
#[test]
fn test_check_fails_on_findings() {
    check("empty", r#"{"title": "", "body": "b"}"#).failure().code(exitcode::SOFTWARE);
}
#[test]
fn test_completions_need_no_command() {
    let output = Command::cargo_bin("sprout")
        .unwrap()
        .args(["--show-completions", "bash"])
        .assert()
        .success();
    assert!(String::from_utf8_lossy(&output.get_output().stdout).contains("sprout"));
}
