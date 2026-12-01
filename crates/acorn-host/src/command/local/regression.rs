//! Real companion fixtures for desktop category findings and network policy.
use super::*;
#[cfg(feature = "selected-folder")]
use crate::command::snapshot::{PreparedSnapshot, SnapshotFile};
use crate::fs::file_checksum;
use alloc::sync::Arc;
use axum::{http::StatusCode, routing::get, Router};
use core::sync::atomic::{AtomicUsize, Ordering};
use serde_json::json;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const CATEGORIES: [&str; 8] = ["schema", "link", "prose", "quality", "compute", "fair", "readability", "crosswalk"];
fn category<'a>(report: &'a Value, name: &str) -> &'a Value {
    report
        .get("execution")
        .unwrap()
        .get("categories")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row.get("category").and_then(Value::as_str) == Some(name))
        .unwrap()
}
fn companion() -> (PathBuf, String) {
    let path = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").expect("explicit test companion"));
    let digest = file_checksum(&path, None).unwrap().checksum_value;
    (path, digest)
}
fn request(content: &str, format: &str, standard: &str, enabled: &[&str]) -> LocalRequest {
    serde_json::from_value(json!({"kind":"check","content":content,"format":format,"standard":standard,
        "skip": CATEGORIES.into_iter().filter(|category| !enabled.contains(category)).collect::<Vec<_>>(),
        "offline":true,"websites":false,"consent":false}))
    .unwrap()
}

#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION"]
fn test_real_category_findings() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, digest) = companion();
    let report = run(
        &path,
        &digest,
        &request(
            include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json"),
            "json",
            "rads",
            &["schema", "quality", "compute", "fair", "readability", "crosswalk"],
        ),
        None,
        CancellationToken::new(),
    )
    .unwrap();
    for name in ["schema", "quality", "compute", "fair", "readability"] {
        assert_eq!(category(&report, name).get("state").unwrap(), "executed", "{name}");
    }
    assert_eq!(category(&report, "crosswalk").get("state").unwrap(), "unsupported");
    let findings = report.get("checks").unwrap().as_array().unwrap();
    assert_eq!(findings.len(), 3, "{report}");
    for (name, success, severity, message) in [
        ("quality", true, "error", Some("")),
        (
            "fair",
            false,
            "suggestion",
            Some("Add structured meta.outputs entries to assess FAIR support"),
        ),
        ("readability", true, "error", Some("FKGL = 4.35/12")),
    ] {
        let finding = findings.iter().find(|row| row.get("category").unwrap() == name).unwrap();
        assert_eq!(finding.get("success").unwrap(), &json!(success), "{name}");
        assert_eq!(finding.get("severity").unwrap(), severity, "{name}");
        assert_eq!(finding.get("message").and_then(Value::as_str), message, "{name}");
    }
    let invalid = run(
        &path,
        &digest,
        &request("{}", "json", "rads", &["schema"]),
        None,
        CancellationToken::new(),
    )
    .unwrap();
    assert!(invalid
        .get("checks")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .any(|row| row.get("category").unwrap() == "schema" && row.get("success").unwrap() == false));
    for standard in [
        "acre", "cff", "czml", "datacite", "dcat", "dcmi", "huwise", "invenio", "kitfile", "modelkit", "rads", "raid", "text",
    ] {
        let report = run(
            &path,
            &digest,
            &request("{}", "json", standard, &["schema"]),
            None,
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(
            report.get("execution").unwrap().get("categories").unwrap().as_array().unwrap().len(),
            8,
            "{standard}"
        );
        assert_eq!(category(&report, "schema").get("state").unwrap(), "executed", "{standard}");
        assert_eq!(category(&report, "crosswalk").get("state").unwrap(), "unsupported", "{standard}");
    }
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION"]
fn test_real_czml_schema_rejects_malformed_packets() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, digest) = companion();
    let valid = run(
        &path,
        &digest,
        &request(
            include_str!("../../../../../tests/fixtures/schema/czml/acorn/scene.czml"),
            "json",
            "czml",
            &["schema"],
        ),
        None,
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(category(&valid, "schema").get("state").unwrap(), "executed");
    assert!(
        valid
            .get("checks")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .all(|finding| finding.get("success").unwrap() == true),
        "{valid}"
    );
    let invalid: Value = serde_json::from_str(include_str!("../../../../../tests/fixtures/schema/czml/acorn/malformed.json")).unwrap();
    for (name, packets) in invalid.as_object().unwrap() {
        let report = run(
            &path,
            &digest,
            &request(&packets.to_string(), "json", "czml", &["schema"]),
            None,
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(category(&report, "schema").get("state").unwrap(), "executed", "{name}");
        assert!(
            report.get("checks").unwrap().as_array().unwrap().iter().any(|finding| {
                finding.get("category").unwrap() == "schema"
                    && finding.get("success").unwrap() == false
                    && finding.get("severity").unwrap() == "error"
            }),
            "{name}: {report}"
        );
        assert!(CATEGORIES
            .into_iter()
            .filter(|category| *category != "schema")
            .all(|name| category(&report, name).get("state").unwrap() != "executed"));
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; binds only loopback"]
async fn test_real_link_network_policy() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let observed = count.clone();
    let router = Router::new().route(
        "/missing",
        get(move || {
            observed.fetch_add(1, Ordering::SeqCst);
            async { StatusCode::NOT_FOUND }
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, router).await });
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, digest) = companion();
    let content = format!("<urn:acorn:fixture> <http://purl.org/dc/terms/relation> <http://{address}/missing> .");
    for (offline, websites, enabled, expected) in [
        (false, true, true, "executed"),
        (true, false, true, "skipped"),
        (false, false, true, "skipped"),
        (false, true, false, "skipped"),
    ] {
        let before = count.load(Ordering::SeqCst);
        let request = LocalRequest::Check {
            content: content.clone(),
            format: "ttl".into(),
            standard: super::Standard::DublinCore,
            skip: CATEGORIES
                .into_iter()
                .filter(|category| *category != "link" || !enabled)
                .map(str::to_string)
                .collect(),
            offline,
            websites,
            consent: !offline,
        };
        let report = run(&path, &digest, &request, None, CancellationToken::new()).unwrap();
        assert_eq!(category(&report, "link").get("state").unwrap(), expected, "{report}");
        let findings = report.get("checks").unwrap().as_array().unwrap();
        if expected == "executed" {
            assert!(count.load(Ordering::SeqCst) > before);
            assert!(
                findings
                    .iter()
                    .any(|row| row.get("category").unwrap() == "link" && row.get("success").unwrap() == false),
                "{report}"
            );
        } else {
            assert_eq!(count.load(Ordering::SeqCst), before);
            assert!(findings.is_empty(), "{report}");
        }
    }
    server.abort();
}
#[cfg(feature = "selected-folder")]
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline loaded repository snapshot"]
fn test_real_loaded_snapshot_checks() {
    let (path, digest) = companion();
    let content = "{}";
    let snapshot = PreparedSnapshot::try_from(vec![
        SnapshotFile {
            path: "project.json".into(),
            content: content.into(),
        },
        SnapshotFile {
            path: "notes.txt".into(),
            content: "Sibling documentation".into(),
        },
    ])
    .unwrap();
    let result = run_snapshot(
        &path,
        &digest,
        &request("loaded snapshot", "json", "rads", &["schema"]),
        None,
        snapshot,
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(result.get("scope").unwrap(), "loaded-snapshot");
    let report = result.get("report").unwrap();
    assert_eq!(category(report, "schema").get("state").unwrap(), "executed");
    assert!(!report.to_string().contains("acorn-snapshot-check"), "{report}");
    assert!(!report.get("checks").unwrap().as_array().unwrap().is_empty());
}
#[cfg(unix)]
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; uses a synthetic Vale executable"]
fn test_real_prose_and_missing_prerequisites() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, digest) = companion();
    let directory = TempDir::create("desktop-vale-test").unwrap();
    let request = request("The fixture contains prose.", "txt", "text", &["prose"]);
    assert!(run(&path, &digest, &request, None, CancellationToken::new())
        .unwrap_err()
        .contains("Select an existing Vale"));
    let missing = run(&path, &digest, &request, Some(directory.path()), CancellationToken::new()).unwrap_err();
    assert!(missing.contains("Selected Vale folder must contain"), "{missing}");
    let binary = directory.path().join("vale");
    fs::write(&binary, "#!/bin/sh\nprintf '{\"%s\":[{\"Action\":{\"Name\":\"\",\"Params\":null},\"Span\":[1,3],\"Check\":\"Fixture.Prose\",\"Description\":\"\",\"Link\":\"\",\"Message\":\"Synthetic prose finding\",\"Severity\":\"warning\",\"Match\":\"The\",\"Line\":1}]}' \"$7\"\n").unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(directory.path().join(".vale.ini"), "StylesPath=styles\n").unwrap();
    let report = run(&path, &digest, &request, Some(directory.path()), CancellationToken::new()).unwrap();
    assert_eq!(category(&report, "prose").get("state").unwrap(), "executed");
    assert!(
        report
            .get("checks")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row.get("category").unwrap() == "prose"
                && row.get("success").unwrap() == false
                && row.get("message").and_then(Value::as_str) == Some("Synthetic prose finding")),
        "{report}"
    );
    assert!(
        !directory.path().join("styles").exists(),
        "Explicit Vale installation must not be synchronized"
    );
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION"]
fn test_real_standard_schema_findings_match_cli_goldens() {
    let _guard = super::super::tests::FIXTURE_LOCK.lock().unwrap();
    let (path, digest) = companion();
    for (standard, format, content, expected) in [
        (
            "datacite",
            "json",
            include_str!("../../../../../tests/fixtures/schema/datacite-invalid-2-errors.json"),
            &["Provide valid DOI value", "url"][..],
        ),
        (
            "dcat",
            "json",
            include_str!("../../../../../tests/fixtures/schema/dcat-invalid-2-errors.json"),
            &["url", "url"][..],
        ),
        (
            "huwise",
            "json",
            include_str!("../../../../../tests/fixtures/schema/huwise-invalid-2-errors.json"),
            &["email", "url"][..],
        ),
        (
            "invenio",
            "json",
            include_str!("../../../../../tests/fixtures/schema/invenio-invalid-2-errors.json"),
            &["required", "required"][..],
        ),
        (
            "kitfile",
            "yaml",
            include_str!("../../../../../tests/fixtures/modelkit/check/one-schema-issue/Kitfile"),
            &["Provide valid semantic version"][..],
        ),
        (
            "modelkit",
            "json",
            include_str!("../../../../../tests/fixtures/modelkit/check/three-schema-issues/modelkit.json"),
            &[
                "Absolute paths are not supported (/absolute/model.gguf)",
                "Provide valid semantic version",
                "Provide valid semantic version",
            ][..],
        ),
    ] {
        let report = run(
            &path,
            &digest,
            &request(content, format, standard, &["schema"]),
            None,
            CancellationToken::new(),
        )
        .unwrap();
        let findings = report.get("checks").unwrap().as_array().unwrap();
        assert_eq!(findings.len(), expected.len(), "{standard}: {report}");
        assert!(findings.iter().all(|finding| finding.get("category").unwrap() == "schema"
            && finding.get("success").unwrap() == false
            && finding.get("severity").unwrap() == "error"));
        let mut messages = findings
            .iter()
            .map(|finding| finding.get("message").unwrap().as_str().unwrap())
            .collect::<Vec<_>>();
        messages.sort_unstable();
        assert_eq!(messages, expected, "{standard}");
        assert_eq!(category(&report, "schema").get("state").unwrap(), "executed");
        assert!(CATEGORIES
            .into_iter()
            .filter(|name| *name != "schema")
            .all(|name| category(&report, name).get("state").unwrap() != "executed"));
    }
}
