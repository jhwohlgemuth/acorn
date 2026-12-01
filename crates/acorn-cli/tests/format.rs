//! Integration tests for terminal formatting behavior.
use std::process::{Command, Stdio};

#[test]
fn test_interactive_format_rejects_non_terminal_streams() {
    let output = Command::new(env!("CARGO_BIN_EXE_acorn"))
        .args(["--no-local-database", "format", "--interactive"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("run acorn with non-terminal streams");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "interactive format should reject non-terminal streams");
    assert!(stderr.contains("terminal input and output"), "unexpected error: {stderr}");
}
#[test]
fn test_offline_format_normalizes_locally_and_refuses_enrichment() {
    let root = tempfile::tempdir().expect("offline formatting fixture");
    let path = root.path().join("input.json");
    let input: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/fixtures/data/valid_project/index.json")).expect("offline formatting fixture");
    let compact = serde_json::to_string(&input).expect("offline formatting fixture");
    std::fs::write(&path, &compact).expect("offline formatting fixture");
    std::fs::write(root.path().join(".acorn.json"), "{}").expect("offline formatting fixture");
    std::fs::write(root.path().join(".env"), "").expect("offline formatting fixture");
    for enrich in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_acorn"));
        command.current_dir(root.path()).args([
            "--offline",
            "--no-local-database",
            "--no-clear-cache",
            "format",
            "input.json",
            "--standard",
            "rads",
        ]);
        if enrich {
            command.arg("--enrich");
        }
        let output = command.output().expect("offline formatting fixture");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), !enrich, "{stderr}");
        if enrich {
            assert!(stderr.contains("--enrich cannot be used with --offline"), "{stderr}");
        }
    }
    let formatted = std::fs::read_to_string(path).expect("offline formatting fixture");
    assert_ne!(formatted, compact);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&formatted)
            .expect("offline formatting fixture")
            .get("title"),
        input.get("title")
    );
}
