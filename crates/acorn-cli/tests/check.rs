#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects
)]
//! Integration tests for `acorn check`
use assert_cmd::Command;
use serde_json::Value;
use std::fs::write;
use std::path::PathBuf;
use tempfile::tempdir;

fn assert_big_o_json_diagnostic(name: &str, message: &str) {
    let output = big_o_check(name, "json");
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json = stdout.find('{').map(|start| &stdout[start..]).expect("JSON check envelope");
    let report: Value = serde_json::from_str(json).expect("structured check output");
    let checks = report["checks"].as_array().expect("check array");
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check["record"], "check");
    assert_eq!(check["category"], "schema");
    assert_eq!(check["severity"], "error");
    assert_eq!(check["success"], false);
    assert_eq!(check["uri"], format!("{name}/index.json"));
    assert_eq!(check["locator"], "aspect.computation[0].stages[0].complexity.bounds[0]");
    assert_eq!(check["message"], message);
}
fn big_o_check(name: &str, output: &str) -> std::process::Output {
    Command::cargo_bin("acorn")
        .expect("ACORN binary")
        .env("NO_COLOR", "1")
        .env("CLICOLOR", "0")
        .env("TERM", "dumb")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &fixture(&format!("data/big_o/{name}")).to_string_lossy(),
            "--skip",
            "fair,link,prose,quality,readability",
            "--output",
            output,
        ])
        .output()
        .expect("Big-O check output")
}
fn dcat_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests")
        .join("fixtures")
        .join("schema")
        .join("dcat")
        .join(name)
}
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("tests")
        .join("fixtures")
        .join(name)
}
fn normalized_process(args: &[String]) -> String {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .env("NO_COLOR", "1")
        .env("CLICOLOR", "0")
        .env("TERM", "dumb")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args(args)
        .output()
        .unwrap();
    let normalize = |bytes: &[u8]| {
        let text = String::from_utf8_lossy(bytes).replace('\r', "").replace('\\', "/");
        let workspace = fixture("").parent().unwrap().parent().unwrap().to_string_lossy().replace('\\', "/");
        let emoji = [("\u{26a0}\u{fe0f} ", "!!! "), ("\u{2705} ", "☑ "), ("\u{1f504} ", "RE-RUN ")];
        let without_workspace = emoji
            .iter()
            .fold(text.replace(workspace.as_str(), "<WORKSPACE>"), |acc, (from, to)| acc.replace(from, to));
        let mut escaped = false;
        without_workspace
            .chars()
            .filter(|character| {
                if escaped {
                    if character.is_ascii_alphabetic() {
                        escaped = false;
                    }
                    false
                } else if *character == '\u{1b}' {
                    escaped = true;
                    false
                } else {
                    true
                }
            })
            .collect::<String>()
    };
    format!(
        "status: {}\nstdout:\n{}stderr:\n{}",
        output.status.code().map_or_else(|| "signal".to_string(), |code| code.to_string()),
        normalize(&output.stdout),
        normalize(&output.stderr)
    )
}

#[test]
fn test_big_o_fixture_contract_in_human_and_json_modes() {
    for output in ["human", "json"] {
        let valid = big_o_check("valid", output);
        assert!(valid.status.success(), "{}", String::from_utf8_lossy(&valid.stderr));
        assert!(!String::from_utf8_lossy(&valid.stdout).contains("Invalid complexity expression"));
    }
    for (name, message) in [
        ("invalid-reference", "Complexity variable `n` is not defined"),
        (
            "invalid-syntax",
            "Invalid complexity expression: unexpected token in Big-O expression at byte 4",
        ),
    ] {
        let human = big_o_check(name, "human");
        assert!(human.status.success(), "piped human output preserves the existing CSV behavior");
        let human = String::from_utf8_lossy(&human.stdout);
        assert!(human.contains(&format!("0,error,schema,{name}/index.json")));
        assert!(human.contains("aspect.computation[0].stages[0].complexity.bounds[0]"));
        assert!(human.contains(message));
        assert_big_o_json_diagnostic(name, message);
    }
}
#[test]
fn test_check_diagnostics_remain_on_stdout() {
    let output = Command::cargo_bin("acorn")
        .unwrap()
        .env("NO_COLOR", "1")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &fixture("malformed-rad.json").to_string_lossy(),
            "--no-fail",
            "--skip",
            "prose,readability",
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Deserialization error"));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("Deserialization error"));
}
#[test]
fn test_check_dublin_core_turtle() {
    let directory = tempdir().expect("temporary directory");
    let path = directory.path().join("metadata.ttl");
    write(
        &path,
        "@prefix dcterms: <http://purl.org/dc/terms/> .\n<https://example.org/work> dcterms:title \"Example\" .\n",
    )
    .expect("write Dublin Core fixture");
    let output = Command::cargo_bin("acorn")
        .expect("ACORN binary")
        .env("NO_COLOR", "1")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &path.to_string_lossy(),
            "--standard",
            "dcmi",
            "--no-fail",
            "--skip",
            "link,prose,readability",
        ])
        .output()
        .expect("Dublin Core check output");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
#[test]
fn test_check_fair_output_contract() {
    let path = fixture("schema/datacite.json");
    let detailed = Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .env("NO_COLOR", "1")
        .args([
            "--offline",
            "check",
            &path.to_string_lossy(),
            "--standard",
            "datacite",
            "--no-fail",
            "--all",
            "--skip",
            "link,prose,quality,readability",
        ])
        .output()
        .unwrap();
    let detailed = String::from_utf8_lossy(&detailed.stdout);
    assert!(detailed.contains("RDA-F1-01D — Findable — Essential"));
    assert!(detailed.contains("Overall"));
    let terse = Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .env("NO_COLOR", "1")
        .args([
            "--offline",
            "check",
            &path.to_string_lossy(),
            "--standard",
            "datacite",
            "--no-fail",
            "--all",
            "--terse",
            "--skip",
            "link,prose,quality,readability",
        ])
        .output()
        .unwrap();
    let terse = String::from_utf8_lossy(&terse.stdout);
    assert!(terse.contains("rule=RDA-F1-01D state=supported priority=essential"));
    assert!(!terse.contains("Overall"));
}
#[test]
fn test_check_json_execution_report_preserves_legacy_output() {
    let directory = tempdir().unwrap();
    write(directory.path().join(".acorn.json"), "{}").unwrap();
    write(directory.path().join(".env"), "").unwrap();
    write(directory.path().join("input.json"), "{}").unwrap();
    let run = |format: &str, skip: &str| {
        let output = Command::cargo_bin("acorn")
            .unwrap()
            .current_dir(directory.path())
            .args([
                "--no-local-database",
                "--no-clear-cache",
                "--quiet",
                "--offline",
                "check",
                "input.json",
                "--standard",
                "rads",
                "--output",
                format,
                "--skip",
                skip,
                "--no-fail",
                "--all",
            ])
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    let legacy = run("json", "prose");
    assert_eq!(
        legacy.as_object().unwrap().keys().map(String::as_str).collect::<Vec<_>>(),
        ["checks", "fixes"]
    );
    let report = run("json-report", "prose");
    assert_eq!(report["checks"], legacy["checks"]);
    assert_eq!(report["fixes"], legacy["fixes"]);
    assert_eq!(report["execution"]["version"], 1);
    let categories = report["execution"]["categories"].as_array().unwrap();
    assert_eq!(categories.len(), 8);
    for (category, state) in [
        ("schema", "executed"),
        ("link", "skipped"),
        ("prose", "skipped"),
        ("crosswalk", "unsupported"),
    ] {
        assert_eq!(categories.iter().find(|row| row["category"] == category).unwrap()["state"], state);
    }
    let skipped = run("json-report", "schema,link,prose,quality,compute,fair,readability,crosswalk");
    assert!(skipped["checks"].as_array().unwrap().is_empty());
    let categories = skipped["execution"]["categories"].as_array().unwrap();
    assert_eq!(categories.len(), 8);
    assert!(categories.iter().all(|row| row["state"] == "skipped" || row["state"] == "unsupported"));
}
#[test]
fn test_check_kitfile_fixtures() {
    let fixtures = [
        (
            "check_kitfile_codec_issue",
            "modelkit/check/codec-issue/Kitfile",
            "fair,link,prose,quality,readability",
        ),
        (
            "check_kitfile_many_schema_issues",
            "modelkit/check/many-schema-issues/Kitfile",
            "fair,link,prose,quality,readability",
        ),
        (
            "check_kitfile_one_schema_issue",
            "modelkit/check/one-schema-issue/Kitfile",
            "fair,link,prose,quality,readability",
        ),
        (
            "check_kitfile_quality_issues",
            "modelkit/check/quality-issues/Kitfile",
            "fair,link,prose,readability,schema",
        ),
        (
            "check_modelkit_three_schema_issues",
            "modelkit/check/three-schema-issues/modelkit.json",
            "fair,link,prose,quality,readability",
        ),
    ];
    fixtures.into_iter().for_each(|(name, path, skip)| {
        let args = [
            "--offline".to_string(),
            "check".to_string(),
            fixture(path).to_string_lossy().to_string(),
            "--skip".to_string(),
            skip.to_string(),
        ];
        insta::assert_snapshot!(name, normalized_process(&args));
    });
}
#[test]
fn test_check_pdf_as_document_text() {
    Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &fixture("gather/resume.pdf").to_string_lossy(),
            "--skip",
            "prose,readability,schema",
            "--all",
        ])
        .assert()
        .success();
}
#[test]
fn test_check_ron_acre_explicit_and_discovered() {
    let directory = tempdir().expect("temporary directory");
    let canonical = directory.path().join(".acorn.ron");
    let unrelated = directory.path().join("other.ron");
    write(&canonical, "{\"schemaVersion\": \"2.0.0\"}\n").expect("write ACRE RON");
    write(&unrelated, "invalid RON").expect("write unrelated RON");
    for (path, standard) in [(canonical.as_path(), None), (canonical.as_path(), Some("acre"))] {
        let mut command = Command::cargo_bin("acorn").expect("ACORN binary");
        command.env("ACORN_NO_LOCAL_DATABASE", "true").args([
            "--offline",
            "check",
            &path.to_string_lossy(),
            "--no-fail",
            "--skip",
            "link,prose,quality,readability",
        ]);
        if let Some(standard) = standard {
            command.args(["--standard", standard]);
        }
        let output = command.output().expect("RON check output");
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    }
    let output = Command::cargo_bin("acorn")
        .expect("ACORN binary")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &directory.path().to_string_lossy(),
            "--no-fail",
            "--skip",
            "link,prose,quality,readability",
        ])
        .output()
        .expect("directory check output");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(!String::from_utf8_lossy(&output.stdout).contains("other.ron"));
    let filtered = Command::cargo_bin("acorn")
        .expect("ACORN binary")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            &directory.path().to_string_lossy(),
            "--filter",
            r"\.acorn\.ron$",
            "--no-fail",
            "--skip",
            "link,prose,quality,readability",
        ])
        .output()
        .expect("filtered RON check output");
    assert!(filtered.status.success(), "{}", String::from_utf8_lossy(&filtered.stderr));
}
#[test]
fn test_check_ron_acre_stdin() {
    let output = Command::cargo_bin("acorn")
        .expect("ACORN binary")
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "--offline",
            "check",
            "--format",
            "ron",
            "--standard",
            "acre",
            "--no-fail",
            "--skip",
            "link,prose,quality,readability",
        ])
        .write_stdin("{\"schemaVersion\": \"2.0.0\"}\n")
        .output()
        .expect("stdin RON check output");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
#[test]
fn test_check_validation_compatibility_snapshots() {
    macro_rules! args {
        ($($value:expr),+ $(,)?) => {
            vec![$($value.to_string()),+]
        };
    }
    let fixtures = [
        (
            "check_valid_acorn",
            args![
                "--offline",
                "check",
                fixture("data/valid_project/index.json").to_string_lossy(),
                "--no-fail",
                "--all",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_acorn",
            args![
                "--offline",
                "check",
                fixture("data/invalid_project_a/index.json").to_string_lossy(),
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_acorn_no_fail",
            args![
                "--offline",
                "check",
                fixture("data/invalid_project_a/index.json").to_string_lossy(),
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_acorn_terse_raw",
            args![
                "--offline",
                "check",
                fixture("data/invalid_project_a/index.json").to_string_lossy(),
                "--no-fail",
                "--terse",
                "--raw",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_malformed_acorn_failure",
            args![
                "--offline",
                "check",
                fixture("malformed-rad.json").to_string_lossy(),
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_malformed_acorn",
            args![
                "--offline",
                "check",
                fixture("malformed-rad.json").to_string_lossy(),
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_datacite",
            args![
                "--offline",
                "check",
                fixture("schema/datacite-invalid-2-errors.json").to_string_lossy(),
                "--standard",
                "datacite",
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_dcat",
            args![
                "--offline",
                "check",
                fixture("schema/dcat-invalid-2-errors.json").to_string_lossy(),
                "--standard",
                "dcat",
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_huwise",
            args![
                "--offline",
                "check",
                fixture("schema/huwise-invalid-2-errors.json").to_string_lossy(),
                "--standard",
                "huwise",
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
        (
            "check_invalid_invenio",
            args![
                "--offline",
                "check",
                fixture("schema/invenio-invalid-2-errors.json").to_string_lossy(),
                "--standard",
                "invenio",
                "--no-fail",
                "--skip",
                "fair,link,prose,readability,quality",
            ],
        ),
    ];
    fixtures
        .into_iter()
        .for_each(|(name, args)| insta::assert_snapshot!(name, normalized_process(&args)));
}
#[ignore = "Broken for reasons unknown"]
#[test]
fn test_dcat_check_invalid_dataset() {
    Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args([
            "check",
            "--standard",
            "dcat",
            &dcat_fixture("dcat-invalid-2-errors.json").to_string_lossy(),
        ])
        .assert()
        .success();
}
#[ignore = "Broken for reasons unknown"]
#[test]
fn test_dcat_check_valid_catalog() {
    Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args(["check", "--standard", "dcat", &dcat_fixture("dcat-us-catalog.json").to_string_lossy()])
        .assert()
        .success();
}
#[ignore = "Broken for reasons unknown"]
#[test]
fn test_dcat_check_valid_dataset() {
    Command::cargo_bin("acorn")
        .unwrap()
        .env("ACORN_NO_LOCAL_DATABASE", "true")
        .args(["check", "--standard", "dcat", &dcat_fixture("dcat-us-dataset.json").to_string_lossy()])
        .assert()
        .success();
}
