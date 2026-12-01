//! Real pinned-companion coverage using existing bounded extension fixtures.
use super::*;
use crate::fs::file_checksum;
use data_encoding::HEXLOWER;
use ring::digest::{digest, SHA256};
use std::path::PathBuf;

const SCRIPT: &str = include_str!("../../../../../tests/fixtures/exec/valid.rhai");
fn companion() -> (PathBuf, String) {
    let path = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit exec-enabled test companion"));
    let checksum = file_checksum(&path, None).unwrap().checksum_value;
    (path, checksum)
}
fn manifest(script: &str) -> String {
    json!({"version":"1.0.0","scripts":[{
        "id":"desktop-fixture","version":"0.2.0","entry":"evaluate",
        "digest":format!("sha256:{}",HEXLOWER.encode(digest(&SHA256,script.as_bytes()).as_ref())),
        "hooks":["check"],"capabilities":{}
    }]})
    .to_string()
}

#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION built with exec"]
fn test_real_extension_denies_host_functions_limits_and_cancellation() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, checksum) = companion();
    for script in [
        "// @acorn-exec-v0.2.0\nfn evaluate(context) { read_file(\"absent-private-file\"); #{findings: []} }",
        "// @acorn-exec-v0.2.0\nfn evaluate(context) { loop {} }",
        include_str!("../../../../../tests/fixtures/exec/invalid_no_header.rhai"),
    ] {
        let request = ExtensionRequest::Check {
            script: script.into(),
            input: "fixture".into(),
            consent: true,
        };
        let report = run(&path, &checksum, &request, CancellationToken::new()).unwrap();
        assert_eq!(report.get("success").and_then(Value::as_bool), Some(false), "{report}");
    }
    let token = CancellationToken::new();
    token.cancel();
    let request = ExtensionRequest::Check {
        script: SCRIPT.into(),
        input: "fixture".into(),
        consent: true,
    };
    assert!(run(&path, &checksum, &request, token).is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION built with exec"]
fn test_real_extension_static_manifest_and_restricted_hook() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, checksum) = companion();
    for request in [
        ExtensionRequest::CheckSafe { script: SCRIPT.into() },
        ExtensionRequest::Check {
            script: SCRIPT.into(),
            input: "fixture text".into(),
            consent: true,
        },
        ExtensionRequest::ManifestCheck {
            manifest: manifest(SCRIPT),
            format: MimeType::Json,
        },
        ExtensionRequest::HookCheck {
            consent: true,
            input: "{}".into(),
            input_format: MimeType::Json,
            manifest: manifest(SCRIPT),
            script: SCRIPT.into(),
        },
    ] {
        let report = run(&path, &checksum, &request, CancellationToken::new()).unwrap();
        let successful = matches!(request, ExtensionRequest::CheckSafe { .. } | ExtensionRequest::ManifestCheck { .. });
        assert_eq!(report.get("success").and_then(Value::as_bool), Some(successful), "{report}");
        if !successful {
            assert!(report.get("stdout").unwrap().as_str().unwrap().contains("example"), "{report}");
        }
        assert!(!report.to_string().contains("acorn-script-review-"), "{report}");
    }
    let changed = ExtensionRequest::HookCheck {
        consent: true,
        input: "{}".into(),
        input_format: MimeType::Json,
        manifest: manifest("different source"),
        script: SCRIPT.into(),
    };
    assert_eq!(
        run(&path, &checksum, &changed, CancellationToken::new())
            .unwrap()
            .get("success")
            .and_then(Value::as_bool),
        Some(false)
    );
    let denied = ExtensionRequest::Check {
        script: SCRIPT.into(),
        input: String::new(),
        consent: false,
    };
    assert!(run(&path, &checksum, &denied, CancellationToken::new()).is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION built with exec"]
fn test_real_trusted_automation_retains_snapshot_and_withholds_output() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, checksum) = companion();
    let directory = tempfile::tempdir().unwrap();
    let source = directory.path().join("selected.rhai");
    fs::write(&source, "print(\"PRIVATE_FIXTURE_OUTPUT\");").unwrap();
    let selected = automation::Selection::read(&source).unwrap();
    fs::write(&source, "throw \"changed source must not execute\";").unwrap();
    let preview = selected.preview();
    let approved = preview.get("sha256").unwrap().as_str().unwrap();
    assert!(selected.validate(approved, &[], false).is_err());
    selected.validate(approved, &[], true).unwrap();
    let result = automation::run(&path, &checksum, &selected, &[], CancellationToken::new()).unwrap();
    assert_eq!(result.get("sha256").and_then(Value::as_str), Some(approved));
    assert!(!result.to_string().contains("PRIVATE_FIXTURE_OUTPUT"));
    assert!(!result.to_string().contains(directory.path().to_str().unwrap()));
    let token = CancellationToken::new();
    token.cancel();
    assert!(automation::run(&path, &checksum, &selected, &[], token).is_err());
}
