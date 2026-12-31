use super::*;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

const SOURCE: &str = include_str!("../../../../../../tests/fixtures/report/baseline/watershed-sensing/index.json");
fn proposal() -> Value {
    let activity: Value = serde_json::from_str(SOURCE).unwrap();
    json!({"status":"proposed","target":"snapshot/input.json","effects":{"elevation":false,"filesystem_write":true,"package_manager":false,"network":false,"process":false,"reversible":true,"restart":false},"actions":[{"kind":"document-change","expected":serde_json::to_string(activity.get("title").unwrap()).unwrap(),"replacement":"\"Reviewed watershed study\""}]})
}
fn source(content: &str) -> Document<'_> {
    Document {
        content,
        format: &MimeType::Json,
    }
}

#[test]
fn test_acp_invalid_source_is_rejected_before_provider_startup() {
    for agent in [AskAgent::Claude, AskAgent::Codex, AskAgent::Copilot, AskAgent::Opencode] {
        assert!(Provider::Acp(agent)
            .suggest(Path::new("missing"), "", source("[]"), &Options::default(), CancellationToken::new())
            .unwrap_err()
            .contains("Select a JSON"));
    }
}
#[test]
fn test_check_policy_requires_separate_network_consent_and_native_vale() {
    let mut checks = Checks::default();
    assert!(checks.validate_policy(false).is_ok());
    checks.skip.retain(|category| category != "link");
    assert!(checks.validate_policy(false).is_err());
    assert!(checks.validate_policy(true).is_ok());
    checks.consent = true;
    checks.websites = true;
    assert!(checks.validate_policy(false).is_ok());
    assert!(checks.validate_policy(true).is_err());
    checks.websites = false;
    checks.skip.retain(|category| category != "prose");
    assert!(Options {
        checks: checks.clone(),
        vale: None
    }
    .validate(false)
    .is_err());
    checks.skip.push("execute".into());
    assert!(checks.validate_policy(false).is_err());
    checks.skip = ["schema", "link", "prose", "quality", "compute", "fair", "readability"]
        .map(str::to_string)
        .to_vec();
    assert!(checks.validate_policy(true).is_err());
}
#[test]
fn test_only_unambiguous_inert_document_changes_become_copies() {
    let fix = proposal();
    let proposed = project(source(SOURCE), &fix).unwrap();
    let before: Value = serde_json::from_str(SOURCE).unwrap();
    let mut expected = before.clone();
    *expected.get_mut("title").unwrap() = json!("Reviewed watershed study");
    assert_eq!(serde_json::from_str::<Value>(&proposed).unwrap(), expected);
    assert_ne!(serde_json::from_str::<Value>(SOURCE).unwrap(), expected);
    for (pointer, replacement) in [
        ("/effects/process", json!(true)),
        ("/status", json!("applied")),
        ("/target", json!("elsewhere.json")),
        ("/actions/0/kind", json!("registered-recipe")),
        ("/actions/0/expected", json!("\"")),
        ("/actions/0/replacement", json!("not valid JSON")),
    ] {
        let mut invalid = fix.clone();
        *invalid.pointer_mut(pointer).unwrap() = replacement;
        assert!(project(source(SOURCE), &invalid).is_none(), "{pointer}");
    }
    let mut stale = fix.clone();
    *stale.pointer_mut("/actions/0/expected").unwrap() = json!("not present in the selected source");
    assert!(project(source(SOURCE), &stale).is_none());
}
#[test]
fn test_portable_formats_preserve_document_changes_and_reject_trailing_content() {
    let activity = ResearchActivity::decode(SOURCE, &MimeType::Json).unwrap();
    for format in [MimeType::Json, MimeType::Jsonc, MimeType::Yaml, MimeType::Markdown, MimeType::Zon] {
        let content = activity.encode(&format).unwrap();
        let mut fix = proposal();
        *fix.get_mut("target").unwrap() = json!(format!("snapshot/input.{}", format.file_type()));
        let mut changed = activity.clone();
        changed.title = "Reviewed watershed study".into();
        *fix.pointer_mut("/actions/0/expected").unwrap() = json!(content);
        *fix.pointer_mut("/actions/0/replacement").unwrap() = json!(changed.encode(&format).unwrap());
        let source = Document {
            content: &content,
            format: &format,
        };
        let proposed = project(source, &fix).unwrap();
        assert!(ResearchActivity::decode(&proposed, &format).is_ok());
        assert_eq!(proposed, changed.encode(&format).unwrap());
        let reviewed = review(source, json!({"fixes":{"categories":[{"fixes":[fix]}]}}));
        assert_eq!(reviewed.get("name").unwrap(), &format!("reviewed-copy.{}", format.file_type()));
    }
    let invalid = format!("{SOURCE} unexpected trailing content");
    let mut fix = proposal();
    *fix.pointer_mut("/actions/0/replacement").unwrap() = json!("\"Reviewed study\" trailing");
    assert!(project(source(SOURCE), &fix).is_none());
    assert!(ResearchActivity::decode(&invalid, &MimeType::Json).is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline metadata preview only"]
fn test_real_metadata_fix_preview_uses_existing_cli_contract() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let endpoint = Endpoint {
        origin: "http://127.0.0.1:0".into(),
        model: "fixture".into(),
        mode: EndpointMode::ChatCompletions,
        offline: true,
    };
    let result = Provider::Endpoint(&endpoint, None)
        .suggest(&companion, &digest, source(SOURCE), &Options::default(), CancellationToken::new())
        .unwrap();
    assert!(result.pointer("/report/checks").unwrap().is_array());
    let categories = result.pointer("/report/execution/categories").unwrap().as_array().unwrap();
    for name in ["schema", "quality", "compute", "fair", "readability"] {
        let category = categories
            .iter()
            .find(|row| row.get("category").and_then(Value::as_str) == Some(name))
            .unwrap();
        assert_eq!(category.get("state").unwrap(), "executed", "{name}");
    }
    for name in ["link", "prose", "crosswalk"] {
        let category = categories
            .iter()
            .find(|row| row.get("category").and_then(Value::as_str) == Some(name))
            .unwrap();
        assert_ne!(category.get("state").unwrap(), "executed", "{name}");
    }
    assert!(result.pointer("/report/fixes/categories").unwrap().is_array());
    assert!(result.get("proposals").unwrap().is_array());
    assert!(!result.to_string().contains("acorn-fix-review"));
    let options = Options {
        checks: Checks {
            skip: ["prose", "quality", "compute", "fair", "readability"].map(str::to_string).to_vec(),
            ..Checks::default()
        },
        vale: None,
    };
    let selected = Provider::Endpoint(&endpoint, None)
        .suggest(&companion, &digest, source(SOURCE), &options, CancellationToken::new())
        .unwrap();
    for category in selected.pointer("/report/execution/categories").unwrap().as_array().unwrap() {
        let executed = category.get("state").unwrap() == "executed";
        assert_eq!(executed, category.get("category").unwrap() == "schema", "{category}");
    }
    assert!(Provider::Endpoint(&endpoint, None)
        .suggest(&companion, &digest, source("{}"), &Options::default(), CancellationToken::new())
        .unwrap_err()
        .contains("Local checks"));
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline portable-format previews only"]
fn test_real_portable_fix_previews() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let endpoint = Endpoint {
        origin: "http://127.0.0.1:0".into(),
        model: "fixture".into(),
        mode: EndpointMode::ChatCompletions,
        offline: true,
    };
    let activity = ResearchActivity::decode(SOURCE, &MimeType::Json).unwrap();
    for format in [MimeType::Jsonc, MimeType::Yaml, MimeType::Markdown, MimeType::Zon] {
        let content = activity.encode(&format).unwrap();
        let result = Provider::Endpoint(&endpoint, None)
            .suggest(
                &companion,
                &digest,
                Document {
                    content: &content,
                    format: &format,
                },
                &Options::default(),
                CancellationToken::new(),
            )
            .unwrap();
        assert!(result.pointer("/report/checks").unwrap().is_array(), "{format}");
        assert!(result.pointer("/report/fixes/categories").unwrap().is_array(), "{format}");
        assert_eq!(result.get("name").unwrap(), &format!("reviewed-copy.{}", format.file_type()));
    }
}
#[cfg(unix)]
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; uses the existing synthetic Vale fixture pattern"]
fn test_real_prose_fix_preview_uses_only_selected_vale() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let endpoint = Endpoint {
        origin: "http://127.0.0.1:0".into(),
        model: "fixture".into(),
        mode: EndpointMode::ChatCompletions,
        offline: true,
    };
    let directory = TempDir::create("desktop-fix-vale-test").unwrap();
    let binary = directory.path().join("vale");
    fs::write(&binary, "#!/bin/sh\nprintf '{}'\n").unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o700)).unwrap();
    fs::write(directory.path().join(".vale.ini"), "StylesPath=styles\n").unwrap();
    let options = Options {
        checks: Checks {
            skip: ["schema", "link", "quality", "compute", "fair", "readability"]
                .map(str::to_string)
                .to_vec(),
            ..Checks::default()
        },
        vale: Some(directory.path()),
    };
    let report = Provider::Endpoint(&endpoint, None)
        .suggest(&companion, &digest, source(SOURCE), &options, CancellationToken::new())
        .unwrap();
    let categories = report.pointer("/report/execution/categories").unwrap().as_array().unwrap();
    assert_eq!(
        categories
            .iter()
            .find(|row| row.get("category").unwrap() == "prose")
            .unwrap()
            .get("state")
            .unwrap(),
        "executed"
    );
    assert!(!directory.path().join("styles").exists());
    assert!(!report.to_string().contains(directory.path().to_str().unwrap()));
}
#[test]
fn test_review_handles_single_and_array_groups_without_losing_diagnostics() {
    let fix = proposal();
    let report = json!({"fixes":{"categories":[{"fixes":fix},{"fixes":[fix]}],"diagnostics":[{"message":"retained"}]}});
    let reviewed = review(source(SOURCE), report.clone());
    assert_eq!(reviewed.get("proposals").unwrap().as_array().unwrap().len(), 2);
    assert_eq!(reviewed.get("report").unwrap(), &report);
}
#[test]
fn test_unapproved_remote_scope_fails_before_starting_a_companion() {
    let endpoint = Endpoint {
        origin: "https://provider.invalid".into(),
        model: "fixture".into(),
        mode: EndpointMode::Responses,
        offline: false,
    };
    assert!(Provider::Endpoint(&endpoint, None)
        .suggest(Path::new("missing"), "", source(SOURCE), &Options::default(), CancellationToken::new())
        .unwrap_err()
        .contains("saved credential"));
    assert!(Provider::Endpoint(&endpoint, Some("fixture"))
        .suggest(Path::new("missing"), "", source("[]"), &Options::default(), CancellationToken::new())
        .is_err());
}
