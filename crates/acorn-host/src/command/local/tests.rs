use super::*;
#[cfg(all(unix, feature = "selected-folder"))]
use crate::command::snapshot::{PreparedSnapshot, SnapshotFile};
use serde_json::json;

fn check() -> Value {
    json!({"kind":"check","content":"{}","format":"json","standard":"rads","skip":["prose"],"offline":true,"websites":false,"consent":false})
}

#[cfg(unix)]
#[test]
fn test_fixed_check_arguments_and_cleanup() {
    let body = concat!("if [ \"$1\" = --version ]; then echo 'acorn-cli ", env!("CARGO_PKG_VERSION"), "'; exit; fi\n[ \"$1 $2 $3 $4 $5\" = '--no-local-database --no-clear-cache --quiet --offline check' ] || exit 5\n[ \"$(cat \"$6\")\" = '{}' ] || exit 6\nprintf '{\"checks\":[],\"fixes\":{},\"temporary\":\"%s\"}' \"$PWD\"");
    let (_guard, _directory, executable, digest) = super::super::tests::fixture(body);
    let result = run(
        &executable,
        &digest,
        &serde_json::from_value(check()).unwrap(),
        None,
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(result.get("checks").unwrap(), &json!([]));
    assert!(!Path::new(result.get("temporary").unwrap().as_str().unwrap()).exists());
}
#[test]
fn test_forged_authority_and_command_rejected() {
    for key in ["args", "path", "executable", "working_directory", "vale", "fix"] {
        let mut value = check();
        value.as_object_mut().unwrap().insert(key.into(), json!("untrusted"));
        assert!(serde_json::from_value::<LocalRequest>(value).is_err());
    }
    assert!(serde_json::from_value::<LocalRequest>(json!({"kind":"exec"})).is_err());
}
#[test]
fn test_options_and_network_consent() {
    let mut value = check();
    assert!(serde_json::from_value::<LocalRequest>(value.clone()).unwrap().validate().is_ok());
    value.as_object_mut().unwrap().insert("format".into(), json!("../../.env"));
    assert!(serde_json::from_value::<LocalRequest>(value.clone()).is_err());
    value = check();
    value.as_object_mut().unwrap().insert("offline".into(), json!(false));
    assert!(serde_json::from_value::<LocalRequest>(value.clone()).unwrap().validate().is_err());
    value.as_object_mut().unwrap().insert("consent".into(), json!(true));
    assert!(serde_json::from_value::<LocalRequest>(value).unwrap().validate().is_ok());
}
#[cfg(unix)]
#[test]
fn test_oversized_report_rejected() {
    let body = concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
        env!("CARGO_PKG_VERSION"),
        "'; exit; fi\n/usr/bin/yes oversized | /usr/bin/head -c 2200000"
    );
    let (_guard, _directory, executable, digest) = super::super::tests::fixture(body);
    assert!(run(&executable, &digest, &LocalRequest::Doctor, None, CancellationToken::new())
        .unwrap_err()
        .contains("exceeds"));
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION pointing to the checkout-built CLI"]
fn test_real_companion_checks_and_diagnostics() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let executable = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit companion fixture"));
    let digest = crate::fs::file_checksum(&executable, None).unwrap().checksum_value;
    let request = serde_json::from_value(check()).unwrap();
    let result = run(&executable, &digest, &request, None, CancellationToken::new()).unwrap();
    let execution = result.get("execution").unwrap();
    assert_eq!(execution.get("version").unwrap(), &json!(1));
    assert_eq!(execution.get("categories").unwrap().as_array().unwrap().len(), 8);
    assert!(result
        .get("checks")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .any(|record| record.get("category").unwrap() == "schema"));
    let mut skipped = check();
    skipped.as_object_mut().unwrap().insert(
        "skip".into(),
        json!(["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"]),
    );
    let empty = run(
        &executable,
        &digest,
        &serde_json::from_value(skipped).unwrap(),
        None,
        CancellationToken::new(),
    )
    .unwrap();
    assert!(empty.get("checks").unwrap().as_array().unwrap().is_empty());
    assert!(empty
        .get("execution")
        .unwrap()
        .get("categories")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .all(|row| row.get("state").unwrap() != "executed"));
    let diagnostics = run(&executable, &digest, &LocalRequest::Doctor, None, CancellationToken::new()).unwrap();
    assert!(diagnostics
        .as_array()
        .unwrap()
        .iter()
        .any(|record| record.get("category").unwrap() == "system"));
    assert!(!diagnostics
        .as_array()
        .unwrap()
        .iter()
        .any(|record| record.get("category").unwrap() == "network"));
}
#[cfg(all(unix, feature = "selected-folder"))]
#[test]
fn test_snapshot_checks_preserve_siblings_and_refuse_network() {
    let body = concat!(
        "if [ \"$1\" = --version ]; then echo 'acorn-cli ",
        env!("CARGO_PKG_VERSION"),
        "'; exit; fi\n",
        "[ \"$1 $2 $3 $4 $5\" = '--no-local-database --no-clear-cache --quiet --offline check' ] || exit 5\n",
        "[ -f \"$6/project.json\" ] && [ -f \"$6/sub/note.txt\" ] || exit 6\n",
        "printf '{\"checks\":[],\"uri\":\"%s/project.json\"}' \"$6\""
    );
    let (_guard, _directory, executable, digest) = super::super::tests::fixture(body);
    let snapshot = || {
        PreparedSnapshot::try_from(vec![
            SnapshotFile {
                path: "project.json".into(),
                content: "{}".into(),
            },
            SnapshotFile {
                path: "sub/note.txt".into(),
                content: "sibling".into(),
            },
        ])
        .unwrap()
    };
    let request = serde_json::from_value(check()).unwrap();
    let result = run_snapshot(&executable, &digest, &request, None, snapshot(), CancellationToken::new()).unwrap();
    assert_eq!(result.get("scope").unwrap(), "loaded-snapshot");
    assert_eq!(result.get("snapshot_files").unwrap().as_array().unwrap().len(), 2);
    assert!(!result.pointer("/report/uri").unwrap().as_str().unwrap().contains("acorn-snapshot-check"));
    let mut online = check();
    *online.get_mut("offline").unwrap() = json!(false);
    *online.get_mut("consent").unwrap() = json!(true);
    assert!(run_snapshot(
        &executable,
        &digest,
        &serde_json::from_value(online).unwrap(),
        None,
        snapshot(),
        CancellationToken::new()
    )
    .is_err());
    assert!(run_snapshot(&executable, &digest, &LocalRequest::Doctor, None, snapshot(), CancellationToken::new()).is_err());
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(run_snapshot(&executable, &digest, &request, None, snapshot(), cancelled).is_err());
    for path in ["../escape.json", "/absolute.json", "a/../../escape.json"] {
        assert!(PreparedSnapshot::try_from(vec![SnapshotFile {
            path: path.into(),
            content: "{}".into()
        }])
        .is_err());
    }
}
#[test]
fn test_typed_check_options_preserve_wire_names_and_allowlist() {
    for standard in [
        "acre", "rads", "cff", "czml", "datacite", "dcat", "dcmi", "invenio", "huwise", "kitfile", "modelkit", "raid", "text",
    ] {
        let mut value = check();
        value.as_object_mut().unwrap().insert("standard".into(), json!(standard));
        let request: LocalRequest = serde_json::from_value(value).unwrap();
        assert!(request.validate().is_ok(), "{standard}");
        if let LocalRequest::Check { standard: parsed, .. } = request {
            assert_eq!(standard_argument(&parsed), standard);
        }
    }
    for (field, unsupported) in [("format", "png"), ("standard", "oci"), ("standard", "ckan"), ("standard", "document")] {
        let mut value = check();
        value.as_object_mut().unwrap().insert(field.into(), json!(unsupported));
        assert!(serde_json::from_value::<LocalRequest>(value).unwrap().validate().is_err());
    }
}
