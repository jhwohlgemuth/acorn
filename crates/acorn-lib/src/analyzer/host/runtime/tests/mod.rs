#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
#[cfg(feature = "dataframe")]
use crate::analyzer::host::tabular::checks_to_dataframe;
#[cfg(windows)]
use crate::analyzer::host::vale::ValeOutput;
use crate::analyzer::host::{
    render::{CheckRender, CheckSeverityRender},
    runtime::CheckBatchExt,
    DocumentTargetQuery,
};
use crate::{
    analyzer::host::{
        context::{ExecutionExtension, ExecutionOptions},
        license::LicenseCatalog,
        runtime::{
            check_activity_path, check_schema_path, collect_validation_checks, parse_vale_checksums, vale_package_url, ContentPaths, KitfileStandard,
            LinkEvidence, LinkOutcome, ModelKitStandard, StaticAnalyzer, StaticAnalyzerConfig,
        },
        service::Analysis,
        vale::{parse_vale_output, preprocess_vale_output, try_parse_vale_output, Vale, ValeConfig, ValeOutputItem, ValeOutputItemSeverity},
    },
    io::{
        document::{DocumentIndex, DocumentMatch, DocumentQuery, SourceDocument},
        InputOutput,
    },
    test::utils::{fixture_path, unique_path},
};
use acorn_analysis::error::{DocumentTarget, ErrorCode, ErrorKind, ValidatorIssue, ValidatorIssues};
use acorn_analysis::{check, check_ok, Check, CheckBatch, CheckCategory, CheckSeverity, CheckSummary, IntoChecks};
use acorn_core::{
    options::CommonRuntime,
    prelude::{Arc, HashMap},
    validation::ValidationError,
};
use acorn_host::fs::make_executable;
use acorn_schema::{
    standard::rads::output::Funding,
    standard::rads::ResearchActivity,
    standard::{
        cff::Cff,
        crosswalk::ConversionWarning,
        czml,
        dublin_core::{DublinCoreDescription, DublinCoreDocument, DublinCoreLiteral, DublinCoreResource, DublinCoreValue, DCTERMS_NAMESPACE},
        modelkit::kitfile::Kitfile,
        Standard,
    },
    validation::{Validate, ValidationReport},
    vocabulary::{VocabularyFuzzyMode, VocabularyKind},
    OneOrMany,
};
use alloc::collections::{BTreeMap, BTreeSet};
use ariadne::{Color, ReportKind};
use core::sync::atomic::{AtomicUsize, Ordering};
use jiff::SignedDuration;
use serde_json::Value;
use std::{
    fs::{create_dir_all, read_to_string, remove_dir_all, remove_file, write, File},
    io::Write,
    path::PathBuf,
};
use tempfile::tempdir;
use zip::{write::SimpleFileOptions, ZipWriter};

const MODELKIT_DIGEST: &str = "sha256:0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
static VALIDATION_CALLS: AtomicUsize = AtomicUsize::new(0);
#[derive(Validate)]
struct ArrayParamModel {
    #[validate(length(min = 3))]
    tags: Vec<String>,
}
#[derive(Validate)]
struct ChildModel {
    #[validate(email)]
    email: String,
}
#[derive(Validate)]
struct FieldModel {
    #[validate(length(min = 3, max = 3))]
    name: String,
}
#[derive(Validate)]
struct ParentListModel {
    #[validate(nested)]
    children: Vec<ChildModel>,
}
#[derive(Validate)]
struct ParentModel {
    #[validate(nested)]
    child: ChildModel,
}
#[derive(Validate)]
struct RepeatedChildModel {
    #[validate(email)]
    email: String,
}
#[derive(Validate)]
struct RepeatedNameModel {
    #[validate(nested)]
    child: RepeatedChildModel,
}
#[derive(Validate)]
struct RepeatedNameParentModel {
    #[validate(nested)]
    child: RepeatedNameModel,
}
struct ValidationProbe;
impl Validate for ValidationProbe {
    fn validate(&self) -> Result<(), ValidationReport> {
        VALIDATION_CALLS.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}
fn prose_check(source: &str, content: &str, analyzed: &str, item: ValeOutputItem) -> (Check, Arc<DocumentIndex>) {
    let document = SourceDocument::init().content(content).format(source).source(source).build();
    let document = Arc::new(DocumentIndex::new(document));
    let check = Check::init()
        .category(CheckCategory::Prose)
        .errors(ErrorKind::Vale(vec![item]))
        .message("prose issue")
        .uri(source)
        .build()
        .with_data(analyzed.to_string())
        .resolve_locator(&document);
    (check, document)
}
fn write_mcp_bundle(path: &PathBuf, include_entry_point: bool) {
    let mut archive = ZipWriter::new(File::create(path).expect("MCP bundle should be created"));
    archive
        .start_file("manifest.json", SimpleFileOptions::default())
        .expect("MCP manifest entry should be created");
    archive
        .write_all(br#"{"manifest_version":"0.3","name":"demo","version":"1.0.0","server":{"type":"node","entry_point":"server.js"}}"#)
        .expect("MCP manifest should be written");
    if include_entry_point {
        archive
            .start_file("server.js", SimpleFileOptions::default())
            .expect("MCP server entry should be created");
        archive.write_all(b"console.log('ready');").expect("MCP server entry should be written");
    }
    archive.finish().expect("MCP bundle should be finalized");
}

#[tokio::test]
async fn test_activity_checks_of_one_run_share_the_license_list() {
    let directory = tempfile::tempdir().expect("create activity directory");
    let source = include_str!("../../../../../../../tests/fixtures/data/valid_project/index.json");
    let mut document: serde_json::Value = serde_json::from_str(source).expect("parse activity fixture");
    document["meta"]["rights"] = serde_json::json!(["MIT"]);
    let licenses = std::sync::OnceLock::from(LicenseCatalog::Unreadable("the shared list was asked".to_string()));
    for name in ["first.json", "second.json"] {
        let path = directory.path().join(name);
        write(&path, document.to_string()).expect("write activity");
        let checks = check_activity_path(&path, &licenses).await;
        let answers = checks.iter().filter(|check| check.message.contains("the shared list was asked"));
        assert_eq!(answers.count(), 1, "{name}");
    }
}
#[tokio::test]
async fn test_cff_check_quality_returns_ok_for_readable_file() {
    let path = unique_path("cff-quality-valid", "cff");
    if let Some(parent) = path.parent() {
        create_dir_all(parent).expect("failed to create test_artifacts directory");
    }
    let cff = Cff {
        title: "Valid CFF".to_string(),
        message: "Message".to_string(),
        ..Cff::default()
    };
    let yaml = serde_norway::to_string(&cff).expect("failed to serialize CFF fixture");
    write(path.clone(), yaml).expect("failed to write CFF fixture");
    let checks = Cff::check_quality(core::slice::from_ref(&path), None).await;
    assert_eq!(checks.len(), 1);
    assert!(checks.as_slice()[0].success);
    assert_eq!(checks.as_slice()[0].category, CheckCategory::Quality);
    let _cleanup = remove_file(path);
}
#[tokio::test]
async fn test_cff_check_schema_returns_errors_for_invalid_file() {
    let path = unique_path("cff-schema-invalid", "cff");
    if let Some(parent) = path.parent() {
        create_dir_all(parent).expect("failed to create test_artifacts directory");
    }
    let cff = Cff {
        title: "Invalid DOI".to_string(),
        message: "Message".to_string(),
        doi: Some("not-a-doi".to_string()),
        ..Cff::default()
    };
    let yaml = serde_norway::to_string(&cff).expect("failed to serialize CFF fixture");
    write(path.clone(), yaml).expect("failed to write CFF fixture");
    let checks = Cff::check_schema(core::slice::from_ref(&path), None).await;
    assert!(!checks.is_empty());
    assert!(checks.iter().any(|check| check.category == CheckCategory::Schema));
    let _cleanup = remove_file(path);
}
#[tokio::test]
async fn test_cff_validation_issues_invalid_doi() {
    let cff = Cff {
        title: "Invalid DOI".to_string(),
        message: "Message".to_string(),
        doi: Some("not-a-doi".to_string()),
        ..Cff::default()
    };
    let issues = collect_validation_checks(&cff).await;
    assert!(!issues.is_empty());
    assert_eq!(issues.as_slice()[0].category, CheckCategory::Schema);
}
#[test]
fn test_check_severity_default() {
    let check = check_ok!(CheckCategory::Prose);
    assert_eq!(check.severity, CheckSeverity::Error);
}
#[test]
fn test_check_severity_from_vale_output_item_severity_matrix() {
    let matrix = [
        (ValeOutputItemSeverity::Error, CheckSeverity::Error),
        (ValeOutputItemSeverity::Suggestion, CheckSeverity::Suggestion),
        (ValeOutputItemSeverity::Warning, CheckSeverity::Warning),
    ];
    matrix
        .into_iter()
        .for_each(|(input, expected)| assert_eq!(CheckSeverity::from(input), expected));
}
#[test]
fn test_check_severity_to_ariadne_color_matrix() {
    let matrix = [
        (CheckSeverity::Error, Color::Red),
        (CheckSeverity::Suggestion, Color::Blue),
        (CheckSeverity::Warning, Color::Yellow),
    ];
    matrix
        .into_iter()
        .for_each(|(input, expected)| assert_eq!(input.ariadne_color(), expected));
}
#[test]
fn test_check_severity_to_ariadne_report_kind_matrix() {
    let error_kind = CheckSeverity::Error.report_kind();
    let suggestion_kind = CheckSeverity::Suggestion.report_kind();
    let warning_kind = CheckSeverity::Warning.report_kind();
    assert!(matches!(error_kind, ReportKind::Error));
    assert!(matches!(warning_kind, ReportKind::Warning));
    match suggestion_kind {
        | ReportKind::Custom(label, color) => {
            assert_eq!(label, "Suggestion");
            assert_eq!(color, Color::Blue);
        }
        | _ => panic!("Suggestion severity should map to custom report kind"),
    }
}
#[test]
#[cfg(feature = "dataframe")]
fn test_checks_to_dataframe() {
    let check = check_ok!(CheckCategory::Prose);
    let checks = vec![check.clone(), check.clone(), check];
    let df = checks_to_dataframe(&checks).expect("Failed to convert checks to dataframe");
    let reason = "Failed to convert checks to dataframe";
    assert_eq!(df.shape(), (checks.len(), 8), "{reason}");
    assert_eq!(df["fair"].null_count(), checks.len());
}
#[tokio::test]
async fn test_collect_validation_checks_avoids_duplicate_wrapper_field_paths_in_display() {
    let cff = Cff {
        title: "Invalid License".to_string(),
        message: "Message".to_string(),
        license: Some(OneOrMany::One(" ".to_string())),
        ..Cff::default()
    };
    let checks = collect_validation_checks(&cff).await;
    let schema_check = checks
        .iter()
        .find(|check| check.category == CheckCategory::Schema)
        .expect("expected schema check");
    let rendered = schema_check.row();
    assert_eq!(schema_check.context.as_deref(), Some("license"));
    assert!(rendered.contains("license"), "expected license path in display output: {rendered}");
    assert!(
        !rendered.contains("license.license"),
        "expected duplicated wrapper path to be removed: {rendered}"
    );
}
#[tokio::test]
async fn test_collect_validation_checks_awaits_async_rules() {
    async fn reject(value: &str) -> Result<(), ValidationError> {
        match value {
            | "invalid" => Err(ValidationError::new("async_rejected")),
            | _ => Ok(()),
        }
    }
    #[derive(Validate)]
    struct AsyncModel {
        #[validate(async(function = "reject"))]
        value: String,
    }
    let checks = collect_validation_checks(&AsyncModel {
        value: "invalid".to_string(),
    })
    .await;
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].context.as_deref(), Some("value"));
}
#[tokio::test]
async fn test_collect_validation_checks_preserves_independent_failures() {
    #[derive(Validate)]
    struct IndependentModel {
        #[validate(email)]
        email: String,
        #[validate(length(min = 3))]
        name: String,
    }
    let checks = collect_validation_checks(&IndependentModel {
        email: "invalid".to_string(),
        name: "x".to_string(),
    })
    .await;
    assert_eq!(checks.len(), 2);
    assert_eq!(
        checks.iter().filter_map(|check| check.context.as_deref()).collect::<Vec<_>>(),
        ["email", "name"]
    );
}
#[tokio::test]
async fn test_collect_validation_checks_preserves_nested_indexed_paths_in_display() {
    #[derive(Validate)]
    struct ChildModel {
        #[validate(email)]
        email: String,
    }
    #[derive(Validate)]
    struct ParentListModel {
        #[validate(nested)]
        children: Vec<ChildModel>,
    }
    let value = ParentListModel {
        children: vec![
            ChildModel {
                email: "valid@example.com".to_string(),
            },
            ChildModel {
                email: "invalid".to_string(),
            },
        ],
    };
    let checks = collect_validation_checks(&value).await;
    assert_eq!(checks.len(), 1);
    let rendered = checks.as_slice()[0].row();
    assert!(
        rendered.contains("children[1].email"),
        "expected nested indexed path in display output: {rendered}"
    );
    assert!(rendered.contains("EMAIL"), "expected EMAIL code in display output: {rendered}");
}
#[test]
fn test_conversion_warnings_use_into_checks_trait() {
    let warnings = vec![ConversionWarning::no_equivalent("datacite", "dcat", "attributes.publisher")];
    let checks = warnings.to_checks(Some("record.json".to_string()));
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].category, CheckCategory::Crosswalk);
    assert_eq!(checks.as_slice()[0].severity, CheckSeverity::Warning);
    assert_eq!(checks.as_slice()[0].issue_count(), 1);
    assert_eq!(checks.as_slice()[0].uri.as_deref(), Some("record.json"));
    assert_eq!(checks.as_slice()[0].locator.as_deref(), Some("attributes.publisher"));
}
#[tokio::test]
async fn test_czml_malformed_fixtures_report_schema_paths() {
    let directory = tempdir().expect("temporary directory");
    let malformed: serde_json::Map<String, Value> = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/schema/czml/acorn/malformed.json"
    )))
    .expect("malformed fixture map");
    for (name, value) in malformed {
        let field = match name.as_str() {
            | "misplacedClock" => "clock",
            | "misplacedVersion" => "version",
            | "rgbaFraction" => "billboard",
            | _ => "position",
        };
        let path = directory.path().join(format!("{name}.czml"));
        write(&path, serde_json::to_vec(&value).expect("serialize malformed fixture")).expect("write malformed fixture");
        let checks = czml::Document::check_schema(core::slice::from_ref(&path), None).await;
        assert!(
            checks.iter().any(|check| {
                check.is_failure()
                    && (check.locator.as_deref().is_some_and(|locator| locator.contains(field))
                        || check.context.as_deref().is_some_and(|context| context.contains(field)))
            }),
            "{name}: {checks:?}"
        );
    }
}
#[test]
fn test_dublin_core_quality_reports_advisory_domain_guidance() {
    let document = DublinCoreDocument::new(vec![DublinCoreDescription {
        properties: BTreeMap::from([(
            format!("{DCTERMS_NAMESPACE}medium"),
            vec![DublinCoreValue::Literal(DublinCoreLiteral {
                datatype: None,
                language: None,
                value: "paper".to_string(),
            })],
        )]),
        subject: DublinCoreResource::iri("https://example.org/work"),
        types: Vec::new(),
    }]);
    let checks = super::dublin_core_quality_checks(&document, "work.ttl".to_string());
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].rule_id.as_deref(), Some("dublin-core.domain"));
    assert_eq!(checks.as_slice()[0].severity, CheckSeverity::Suggestion);
}
#[test]
fn test_kitfile_content_paths_preserves_section_order_and_remote_filtering() {
    let kitfile = Kitfile::from_yaml(
        "manifestVersion: v1.0.0\nmodel:\n  path: model.gguf\n  parts:\n    - path: model.part\ncode:\n  - path: src\ndatasets:\n  - path: local-data\n  - path: remote-data\n    remotePath: registry.example.org/org/data:latest\n  - path: later-local-data\ndocs:\n  - path: README.md\nprompts:\n  - path: prompt.md\nmcpServers:\n  - name: demo\n    path: server.mcpb\n",
    )
    .expect("Kitfile should be valid");
    assert_eq!(
        ContentPaths::new(&kitfile).iter().collect::<Vec<_>>(),
        vec![
            ("model.path".to_string(), "model.gguf", false),
            ("model.parts[0].path".to_string(), "model.part", false),
            ("code[0].path".to_string(), "src", false),
            ("datasets[0].path".to_string(), "local-data", false),
            ("datasets[2].path".to_string(), "later-local-data", false),
            ("docs[0].path".to_string(), "README.md", false),
            ("prompts[0].path".to_string(), "prompt.md", false),
            ("mcpServers[0].path".to_string(), "server.mcpb", true),
        ]
    );
}
#[tokio::test]
async fn test_kitfile_quality_checks_content_and_mcp_bundle_readiness() {
    let directory = tempdir().expect("temporary directory should be created");
    let kitfile_path = directory.path().join("Kitfile");
    let bundle_path = directory.path().join("server.mcpb");
    write(directory.path().join("README.md"), "ready").expect("documentation should be written");
    write_mcp_bundle(&bundle_path, true);
    write(
        &kitfile_path,
        "manifestVersion: v1.0.0\ndocs:\n  - path: README.md\nmcpServers:\n  - name: demo\n    path: server.mcpb\n",
    )
    .expect("Kitfile should be written");
    let checks = KitfileStandard::check_quality(core::slice::from_ref(&kitfile_path), None).await;
    assert_eq!(checks.len(), 1);
    assert!(checks.as_slice()[0].success);
    write_mcp_bundle(&bundle_path, false);
    let checks = KitfileStandard::check_quality(core::slice::from_ref(&kitfile_path), None).await;
    assert!(checks.iter().any(|check| check.message.contains("entry_point is missing")));
    write(
        &kitfile_path,
        "manifestVersion: v1.0.0\ndocs:\n  - path: missing.md\n  - path: ../escape.md\n",
    )
    .expect("Kitfile should be updated");
    let checks = KitfileStandard::check_quality(core::slice::from_ref(&kitfile_path), None).await;
    assert!(checks.iter().any(|check| check.message.contains("does not exist")));
    assert!(checks.iter().any(|check| check.message.contains("not safe for packaging")));
}
#[cfg(unix)]
#[tokio::test]
async fn test_kitfile_quality_rejects_symlinks_outside_its_root() {
    use std::os::unix::fs::symlink;

    let directory = tempdir().expect("temporary directory should be created");
    let outside = tempdir().expect("outside directory should be created");
    let kitfile_path = directory.path().join("Kitfile");
    write(outside.path().join("README.md"), "outside").expect("outside file should be written");
    symlink(outside.path().join("README.md"), directory.path().join("README.md")).expect("symlink should be created");
    write(&kitfile_path, "manifestVersion: v1.0.0\ndocs:\n  - path: README.md\n").expect("Kitfile should be written");

    let checks = KitfileStandard::check_quality(core::slice::from_ref(&kitfile_path), None).await;
    assert!(checks.iter().any(|check| check.message.contains("outside the Kitfile directory")));
}
#[tokio::test]
async fn test_link_evidence_policy_suppresses_pending_and_retains_observed_outcomes() {
    let pending = LinkEvidence::pending(
        Some("https://example.invalid".to_string()),
        Some("url".to_string()),
        Some("input.json".to_string()),
    );
    let observed = LinkEvidence::observed(
        "10.1234/example",
        Some("provider failure".to_string()),
        Some("input.json".to_string()),
        LinkOutcome::lifecycle(false, CheckSeverity::Error, "failed"),
    );
    let checks = CheckBatch::evaluate_link_evidence([pending, observed], false).await;
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].message, "failed");
    assert_eq!(checks.as_slice()[0].context.as_deref(), Some("provider failure"));
}
#[tokio::test]
async fn test_link_evidence_reports_missing_url_without_network() {
    let evidence = LinkEvidence::pending(None, Some("url".to_string()), Some("input.json".to_string()));
    let checks = CheckBatch::evaluate_link_evidence([evidence], true).await;
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].message, "Missing URL");
    assert_eq!(checks.as_slice()[0].locator.as_deref(), Some("url"));
}
#[tokio::test]
async fn test_modelkit_quality_warns_for_missing_diff_ids_without_requiring_unpacked_content() {
    let directory = tempdir().expect("temporary directory should be created");
    let path = directory.path().join("modelkit.json");
    write(
        &path,
        format!(r#"{{"manifestVersion":"v1.0.0","docs":[{{"path":"README.md","digest":"{MODELKIT_DIGEST}"}}]}}"#),
    )
    .expect("ModelKit config should be written");
    let checks = ModelKitStandard::check_quality(core::slice::from_ref(&path), None).await;
    assert_eq!(checks.len(), 1);
    assert!(checks.as_slice()[0].message.contains("omit diffId"));
}
#[test]
fn test_parse_vale_output() {
    let path = "/root/.cache/acorn/acornProject";
    let data = r#"
{
  "/root/.cache/acorn/acornProject": [
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [
        192,
        254
      ],
      "Check": "Google.OxfordComma",
      "Description": "",
      "Link": "https://developers.google.com/style/commas",
      "Message": "Use the Oxford comma in 'Once created, there is often no version control, stewardship or'.",
      "Severity": "warning",
      "Match": "Once created, there is often no version control, stewardship or",
      "Line": 8
    },
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [
        360,
        46
      ],
      "Check": "Vale.Avoid",
      "Description": "",
      "Link": "",
      "Message": "Avoid using 'geo-spatial'.",
      "Severity": "error",
      "Match": "geo-spatial",
      "Line": 170
    },
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [
        36,
        46
      ],
      "Check": "Vale.Avoid",
      "Description": "",
      "Link": "",
      "Message": "Avoid using 'geo-spatial'.",
      "Severity": "suggestion",
      "Match": "geo-spatial",
      "Line": 17
    }
  ]
}
    "#;
    let parsed: Vec<ValeOutputItem> = parse_vale_output(data, PathBuf::from(path));
    assert_eq!(parsed.len(), 3);
}
#[test]
fn test_portable_validation_codes_map_to_dedicated_analyzer_kinds() {
    assert!(matches!(ErrorCode::from("angle"), ErrorCode::Angle));
    assert!(matches!(ErrorCode::from("country"), ErrorCode::Country));
    assert!(matches!(ErrorCode::from("digest"), ErrorCode::Digest));
    assert!(matches!(ErrorCode::from("epoch"), ErrorCode::Epoch));
    assert!(matches!(ErrorCode::from("nonempty"), ErrorCode::Nonempty));
    assert!(matches!(ErrorCode::from("not"), ErrorCode::Not));
    assert!(matches!(ErrorCode::from("or"), ErrorCode::Or));
    assert!(matches!(ErrorCode::from("timestamp"), ErrorCode::Timestamp));
    assert!(matches!(ErrorCode::from("unique"), ErrorCode::Unique));
}
#[test]
#[cfg(any(unix, target_os = "wasi", target_os = "redox"))]
fn test_preprocess_vale_output_unix() {
    let path = PathBuf::from("/tmp/acorn/cache/check/test-file");
    let input = r#"{
  "/tmp/acorn/cache/check/test-file": [
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [192, 254],
      "Check": "Google.OxfordComma",
      "Description": "",
      "Link": "https://developers.google.com/style/commas",
      "Message": "Use the Oxford comma in 'Once created, there is often no version control, stewardship or'.",
      "Severity": "warning",
      "Match": "Once created, there is often no version control, stewardship or",
      "Line": 38
    }
  ]
}"#;

    let result = preprocess_vale_output(path, input);
    assert!(result.contains("\"items\":"));
    assert!(!result.contains("/tmp/acorn/cache/check/test-file"));

    // Verify the JSON is still valid after preprocessing
    let parsed: serde_json::Result<serde_json::Value> = serde_json::from_str(&result);
    assert!(parsed.is_ok(), "Preprocessed output should be valid JSON");
}
#[test]
#[cfg(windows)]
fn test_preprocess_vale_output_windows() {
    let path = PathBuf::from(r"C:\Users\jason\AppData\Local\ornl\acorn\cache\check\cyzdN-Q4Nt\invalid-project-a");
    let input = r#"{
  "\\\\?\\C:\\Users\\jason\\AppData\\Local\\ornl\\acorn\\cache\\check\\cyzdN-Q4Nt\\invalid-project-a": [
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [192, 254],
      "Check": "Google.OxfordComma",
      "Description": "",
      "Link": "https://developers.google.com/style/commas",
      "Message": "Use the Oxford comma in 'Once created, there is often no version control, stewardship or'.",
      "Severity": "warning",
      "Match": "Once created, there is often no version control, stewardship or",
      "Line": 38
    }
  ]
}"#;

    let result = preprocess_vale_output(path.clone(), input);

    assert!(result.contains("\"items\":"), "Result should contain 'items' key");
    assert!(!result.contains("\\\\"), "Result should not contain double backslashes");
    assert!(!result.contains("C:/Users/jason"), "Result should not contain the path");
    assert!(!result.contains("//?/"), "Result should not contain extended path prefix");

    // Verify the JSON is still valid after preprocessing
    let parsed: serde_json::Result<serde_json::Value> = serde_json::from_str(&result);
    assert!(parsed.is_ok(), "Preprocessed output should be valid JSON");
}
#[test]
#[cfg(windows)]
fn test_preprocess_vale_output_windows_full_example() {
    let path = PathBuf::from(r"C:\Users\jason\AppData\Local\ornl\acorn\cache\check\cyzdN-Q4Nt\invalid-project-a");
    let input = r#"{
  "\\\\?\\C:\\Users\\jason\\AppData\\Local\\ornl\\acorn\\cache\\check\\cyzdN-Q4Nt\\invalid-project-a": [
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [192, 254],
      "Check": "Google.OxfordComma",
      "Description": "",
      "Link": "https://developers.google.com/style/commas",
      "Message": "Use the Oxford comma in 'Once created, there is often no version control, stewardship or'.",
      "Severity": "warning",
      "Match": "Once created, there is often no version control, stewardship or",
      "Line": 38
    },
    {
      "Action": {
        "Name": "suggest",
        "Params": ["spellings"]
      },
      "Span": [23, 31],
      "Check": "Vale.Spelling",
      "Description": "",
      "Link": "",
      "Message": "Did you really mean 'Indexable'?",
      "Severity": "error",
      "Match": "Indexable",
      "Line": 47
    },
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [80, 82],
      "Check": "Google.Acronyms",
      "Description": "",
      "Link": "https://developers.google.com/style/abbreviations",
      "Message": "Spell out 'MNA', if it's unfamiliar to the audience.",
      "Severity": "suggestion",
      "Match": "MNA",
      "Line": 48
    },
    {
      "Action": {
        "Name": "",
        "Params": null
      },
      "Span": [84, 87],
      "Check": "Google.Will",
      "Description": "",
      "Link": "https://developers.google.com/style/tense",
      "Message": "Avoid using 'will'.",
      "Severity": "warning",
      "Match": "will",
      "Line": 48
    },
    {
      "Action": {
        "Name": "replace",
        "Params": ["geospatial"]
      },
      "Span": [36, 46],
      "Check": "Science.use-instead",
      "Description": "",
      "Link": "",
      "Message": "Use 'geospatial' instead of 'geo-spatial'.",
      "Severity": "error",
      "Match": "geo-spatial",
      "Line": 49
    },
    {
      "Action": {
        "Name": "suggest",
        "Params": ["spellings"]
      },
      "Span": [9, 15],
      "Check": "Vale.Spelling",
      "Description": "",
      "Link": "",
      "Message": "Did you really mean 'Jasdrey'?",
      "Severity": "error",
      "Match": "Jasdrey",
      "Line": 61
    },
    {
      "Action": {
        "Name": "suggest",
        "Params": ["spellings"]
      },
      "Span": [17, 23],
      "Check": "Vale.Spelling",
      "Description": "",
      "Link": "",
      "Message": "Did you really mean 'Wohlson'?",
      "Severity": "error",
      "Match": "Wohlson",
      "Line": 61
    },
    {
      "Action": {
        "Name": "replace",
        "Params": ["email"]
      },
      "Span": [3, 7],
      "Check": "Google.WordList",
      "Description": "",
      "Link": "https://developers.google.com/style/word-list",
      "Message": "Use 'email' instead of 'Email'.",
      "Severity": "warning",
      "Match": "Email",
      "Line": 62
    }
  ]
}"#;
    let result = preprocess_vale_output(path, input);
    // Verify the JSON is valid and can be parsed as ValeOutput
    let parsed: serde_json::Result<ValeOutput> = serde_json::from_str(&result);
    assert!(parsed.is_ok(), "Should parse as valid ValeOutput");
    if let Ok(vale_output) = parsed {
        assert_eq!(vale_output.items.len(), 8, "Should contain 8 items");
        assert_eq!(vale_output.items[0].check, "Google.OxfordComma");
        assert_eq!(vale_output.items[1].check, "Vale.Spelling");
        assert_eq!(vale_output.items[1].line, 47);
        assert_eq!(vale_output.items[7].check, "Google.WordList");
    }
}
#[test]
fn test_process_preserves_non_wrapper_repeated_segment_paths() {
    let value = RepeatedNameParentModel {
        child: RepeatedNameModel {
            child: RepeatedChildModel {
                email: "invalid".to_string(),
            },
        },
    };
    let errors = value.validate().expect_err("expected validation failure");
    let issues = ErrorKind::Validator(errors).process("");
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert_eq!(issue.path(), Some("child.child.email"));
}
#[test]
fn test_process_returns_field_issue_tuple() {
    let value = FieldModel { name: "x".to_string() };
    let errors = value.validate().expect_err("expected validation failure");
    let issues = ErrorKind::Validator(errors).process("");
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert!(matches!(issue.code(), ErrorCode::Length));
    assert_eq!(issue.path(), Some("name"));
    assert_eq!(issue.message(), "length");
    assert_eq!(issue.params().get("value").map(|v| v.as_str()), Some(Some("x")));
    assert_eq!(issue.params().get("min").and_then(|v| v.as_i64()), Some(3));
    assert_eq!(issue.params().get("max").and_then(|v| v.as_i64()), Some(3));
}
#[test]
fn test_process_returns_nested_list_index_path() {
    let value = ParentListModel {
        children: vec![
            ChildModel {
                email: "valid@example.com".to_string(),
            },
            ChildModel {
                email: "invalid".to_string(),
            },
        ],
    };
    let errors = value.validate().expect_err("expected validation failure");
    let issues = ErrorKind::Validator(errors).process("");
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert!(matches!(issue.code(), ErrorCode::Email));
    assert_eq!(issue.path(), Some("children[1].email"));
    assert_eq!(issue.params().get("value").map(|v| v.as_str()), Some(Some("invalid")));
}
#[test]
fn test_process_returns_nested_struct_path() {
    let value = ParentModel {
        child: ChildModel {
            email: "not-an-email".to_string(),
        },
    };
    let errors = value.validate().expect_err("expected validation failure");
    let issues = ErrorKind::Validator(errors).process("");
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert!(matches!(issue.code(), ErrorCode::Email));
    assert_eq!(issue.path(), Some("child.email"));
    assert_eq!(issue.params().get("value").map(|v| v.as_str()), Some(Some("not-an-email")));
}
#[test]
fn test_process_returns_none_path_for_root_field_errors() {
    let value = FieldModel { name: "x".to_string() };
    let errors = value.validate().expect_err("expected validation failure");
    let issue = errors
        .into_issues()
        .into_iter()
        .next()
        .expect("expected field-level validation error for name");
    let mut report = ValidationReport::new();
    report.add("", issue.error);
    let issues = ValidatorIssues::from(report);
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert!(matches!(issue.code(), ErrorCode::Length));
    assert_eq!(issue.path(), None);
    assert_eq!(issue.message(), "length");
    assert_eq!(issue.params().get("value").map(|v| v.as_str()), Some(Some("x")));
    assert_eq!(issue.params().get("min").and_then(|v| v.as_i64()), Some(3));
}
#[test]
fn test_process_serializes_array_param_values() {
    let value = ArrayParamModel {
        tags: vec!["one".to_string(), "two".to_string()],
    };
    let errors = value.validate().expect_err("expected validation failure");
    let issues = ErrorKind::Validator(errors).process("");
    assert_eq!(issues.len(), 1);
    let issue = issues.iter().next().expect("expected validator issue");
    assert!(matches!(issue.code(), ErrorCode::Length));
    assert_eq!(issue.path(), Some("tags"));
    assert_eq!(issue.message(), "length");
    assert_eq!(
        issue.params().get("value").and_then(|v| v.as_array()).map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .map(|item| item.to_string())
                .collect::<Vec<String>>()
        }),
        Some(vec!["one".to_string(), "two".to_string()])
    );
    assert_eq!(issue.params().get("min").and_then(|v| v.as_i64()), Some(3));
}
#[test]
fn test_prose_location_maps_extracted_document_coordinates() {
    let content = "# Title\n\nbad prose";
    let item = ValeOutputItem::new("Vale.Spelling", 3, "Prose issue", ValeOutputItemSeverity::Error, vec![1, 3], "bad");
    let (check, document) = prose_check("paper.pdf", content, content, item);
    assert_eq!(check.locator.as_deref(), Some("Line 3, Character 1"));
    assert!(check.terse(Some(&document)).contains("path=paper.pdf:3:1"));
}
#[test]
fn test_prose_location_maps_structured_prose_to_full_source() {
    let content = "{\n  \"ignored\": \"metadata\",\n  \"description\": \"geo-spatial science\"\n}";
    let (check, document) = prose_check(
        "index.json",
        content,
        "geo-spatial science",
        ValeOutputItem::new(
            "Vale.Spelling",
            1,
            "Prose issue",
            ValeOutputItemSeverity::Error,
            vec![1, 11],
            "geo-spatial",
        ),
    );
    assert_eq!(check.locator.as_deref(), Some("Line 3, Character 19"));
    assert!(check.row().contains("Line 3, Character 19"));
    assert!(check.terse(Some(&document)).contains("path=index.json:3:19"));
}
#[test]
fn test_prose_location_omits_ambiguous_structured_match() {
    let content = "{\"title\":\"repeat\",\"description\":\"repeat\"}";
    let (check, document) = prose_check(
        "index.json",
        content,
        "repeat\n\nrepeat",
        ValeOutputItem::new("Vale.Spelling", 3, "Prose issue", ValeOutputItemSeverity::Error, vec![1, 6], "repeat"),
    );
    assert_eq!(check.locator, None);
    assert!(check.row().contains("Unlocated"));
    assert!(check.terse(Some(&document)).contains("path=index.json"));
    assert!(!check.terse(Some(&document)).contains("path=index.json:"));
}
#[test]
fn test_prose_location_omits_invalid_analyzer_span() {
    let content = "first\nsecond";
    let item = ValeOutputItem::new("Vale.Spelling", 9, "Prose issue", ValeOutputItemSeverity::Error, vec![1, 3], "bad");
    let (check, document) = prose_check("notes.md", content, content, item);
    assert_eq!(check.locator, None);
    assert!(check.row().contains("Unlocated"));
    assert!(!check.terse(Some(&document)).contains("path=notes.md:"));
}
#[test]
fn test_prose_location_uses_full_text_coordinates_with_duplicate_words() {
    let content = "repeat\nclean\nrepeat problem";
    let item = ValeOutputItem::new("Vale.Spelling", 3, "Prose issue", ValeOutputItemSeverity::Error, vec![1, 6], "repeat");
    let (check, document) = prose_check("notes.md", content, content, item);
    assert_eq!(check.locator.as_deref(), Some("Line 3, Character 1"));
    assert!(check.terse(Some(&document)).contains("path=notes.md:3:1"));
}
#[test]
fn test_report_schema_with_missing_value_param_does_not_panic() {
    let mut validation_errors = ValidationReport::new();
    let mut error = ValidationError::new("license");
    error.params.clear();
    validation_errors.add("license", error);
    let issue = Check::init()
        .index(0)
        .category(CheckCategory::Schema)
        .severity(CheckSeverity::Error)
        .errors(ErrorKind::Validator(validation_errors))
        .uri("fixtures/CITATION.cff")
        .build();
    issue.report(None);
}
#[test]
fn test_resolve_vale_package_source() {
    let value = ValeConfig::resolve_package("Google");
    assert_eq!(value, "https://github.com/errata-ai/Google/releases/latest/download/Google.zip");
    let value = ValeConfig::resolve_package("https://example.org/custom-style.zip");
    assert_eq!(value, "https://example.org/custom-style.zip");
    let value = ValeConfig::resolve_package("file:///tmp/custom-style");
    assert_eq!(value, "file:///tmp/custom-style");
    let value = ValeConfig::resolve_package(" /tmp/custom-style ");
    assert_eq!(value, "/tmp/custom-style");
    let values = ["Google".to_string(), "https://example.org/custom-style.zip".to_string()];
    let resolved = values.iter().map(ValeConfig::resolve_package).collect::<Vec<String>>();
    assert_eq!(
        resolved,
        vec![
            "https://github.com/errata-ai/Google/releases/latest/download/Google.zip".to_string(),
            "https://example.org/custom-style.zip".to_string(),
        ]
    );
}
#[tokio::test]
async fn test_schema_parse_failure_skips_dependent_validation() {
    VALIDATION_CALLS.store(0, Ordering::SeqCst);
    let checks = check_schema_path::<ValidationProbe, _>(PathBuf::from("invalid.json"), Err("parse failure")).await;
    assert_eq!(VALIDATION_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(checks.len(), 1);
    assert_eq!(checks.as_slice()[0].context.as_deref(), Some("parse failure"));
}
#[test]
fn test_source_text_formats_array_values_as_markdown_list() {
    let mut params: HashMap<String, Value> = HashMap::new();
    params.insert("value".to_string(), serde_json::json!(["alpha", "beta"]));
    let issue = ValidatorIssue::init()
        .code(ErrorCode::Section)
        .maybe_path(Some("sections.impact".to_string()))
        .message("section")
        .params(params)
        .build();
    let source = issue.source_text();
    assert!(source.contains("- \"alpha\""));
    assert!(source.contains("- \"beta\""));
}
#[test]
fn test_standard_detection_distinguishes_kitfile_and_modelkit() {
    let kitfile = serde_json::json!({"manifestVersion": "v1.0.0", "docs": [{"path": "README.md"}]});
    let modelkit = serde_json::json!({
        "manifestVersion": "v1.0.0",
        "docs": [{"path": "README.md", "digest": "sha256:fixture"}]
    });
    assert_eq!(Standard::from(kitfile.as_object().unwrap()), Standard::Kitfile);
    assert_eq!(Standard::from(modelkit.as_object().unwrap()), Standard::ModelKit);
}
#[test]
fn test_standard_detection_recognizes_rad_and_raid() {
    let rad = serde_json::json!({"contact": {}, "meta": {}, "title": "RAD"});
    let raid = serde_json::json!({"access": {}, "contributor": [], "date": {}, "metadata": {}, "title": []});
    assert_eq!(Standard::from(rad.as_object().unwrap()), Standard::ResearchActivityData);
    assert_eq!(Standard::from(raid.as_object().unwrap()), Standard::Raid);
}
#[test]
fn test_standard_detection_uses_dcat_jsonld_type() {
    let value: Value = serde_json::json!({
        "@type": "dcat:Dataset",
        "metadata": {}
    });
    let object = value.as_object().unwrap();
    assert_eq!(Standard::from(object), Standard::Dcat);
}
#[test]
fn test_summary_includes_crosswalk_warnings() {
    let warnings = vec![
        ConversionWarning::no_equivalent("datacite", "dcat", "attributes.publisher"),
        ConversionWarning::no_equivalent("datacite", "dcat", "attributes.subjects"),
    ];
    let checks = warnings.to_checks(None);
    assert_eq!(CheckSummary::from(checks).crosswalk, 2);
}
#[test]
fn test_terse_output_includes_resolved_line_and_column() {
    let content = "{\n  \"url\": \"target\"\n}";
    let document = SourceDocument::init().content(content).format("json").source("index.json").build();
    let check = Check::init()
        .category(CheckCategory::Link)
        .locator("url")
        .context("target")
        .message("Unreachable")
        .uri("index.json")
        .build();
    let document = DocumentIndex::new(document);
    assert!(check.terse(Some(&document)).contains("path=index.json:2:11"));
}
#[test]
fn test_vale_checksums_accept_variable_length_versions() {
    let content = "abc123  vale_3.28.1_Linux_64-bit.tar.gz\ndef456  vale_3.28.1_macOS_arm64.tar.gz\nold789  vale_3.9.4_Linux_64-bit.tar.gz\n";
    let checksums = parse_vale_checksums(content, acorn_core::util::SemanticVersion::from("3.28.1"));
    assert_eq!(checksums.get("Linux_64-bit.tar.gz").map(String::as_str), Some("abc123"));
    assert_eq!(checksums.get("macOS_arm64.tar.gz").map(String::as_str), Some("def456"));
    assert_eq!(checksums.len(), 2);
}
#[test]
fn test_vale_config_normalization_is_ordered_and_idempotent() {
    let config = ValeConfig::init()
        .path(PathBuf::from("custom/.vale.ini"))
        .packages(vec![" Google ".to_string(), "Custom".to_string(), "Custom".to_string(), String::new()])
        .vocabularies(vec![" Project ".to_string(), "Project".to_string()])
        .disabled(vec![" Custom.Rule ".to_string(), "Custom.Rule".to_string()])
        .build();
    let packages_normalized = config.clone().normalize_packages();
    assert_eq!(packages_normalized.packages, vec!["Google", "Custom", "Custom"]);
    assert_eq!(packages_normalized.vocabularies, vec!["Project", "Project"]);
    assert_eq!(packages_normalized.disabled, vec!["Custom.Rule", "Custom.Rule"]);
    let policy_merged = packages_normalized.clone().merge_policy();
    assert_eq!(policy_merged.packages.first().map(String::as_str), Some("Google"));
    assert_eq!(policy_merged.packages.last().map(String::as_str), Some("Custom"));
    let deduplicated = policy_merged.clone().deduplicate();
    assert_eq!(deduplicated.packages.iter().filter(|package| package.as_str() == "Google").count(), 1);
    assert_eq!(deduplicated.packages.iter().filter(|package| package.as_str() == "Custom").count(), 1);
    let normalized = config.normalize();
    assert_eq!(normalized, deduplicated);
    assert_eq!(normalized.path, PathBuf::from("custom/.vale.ini"));
    assert_eq!(normalized.packages.iter().filter(|package| package.as_str() == "Google").count(), 1);
    assert_eq!(normalized.packages.iter().filter(|package| package.as_str() == "Custom").count(), 1);
    assert_eq!(
        normalized
            .vocabularies
            .iter()
            .filter(|vocabulary| vocabulary.as_str() == "Project")
            .count(),
        1
    );
    assert_eq!(normalized.disabled.iter().filter(|rule| rule.as_str() == "Custom.Rule").count(), 1);
    assert!(normalized.packages.iter().all(|package| !package.trim().is_empty()));
    assert_eq!(normalized.clone().normalize(), normalized);
}
#[test]
fn test_vale_config_unwrap_or_default_uses_default_values() {
    let value: Option<ValeConfig> = Vec::<ValeConfig>::new().into_iter().next();
    let config = value.unwrap_or_default();
    assert!(config.path.as_os_str().is_empty());
    assert!(!config.packages.is_empty());
    assert!(!config.vocabularies.is_empty());
    assert!(!config.disabled.is_empty());
}
#[tokio::test]
async fn test_vale_custom_directory_is_read_only() {
    let root = unique_path("vale-custom", "dir");
    create_dir_all(&root).unwrap();
    let binary = root.join(if cfg!(windows) { "vale.exe" } else { "vale" });
    let config_path = root.join(".vale.ini");
    write(&binary, []).unwrap();
    assert!(make_executable(&binary).is_ok());
    write(&config_path, "StylesPath=styles").unwrap();
    let vale = Vale::resolve(ValeConfig::default().with_directory(root.clone()), false, false)
        .await
        .unwrap();
    assert_eq!(vale.binary.as_ref(), Some(&binary));
    assert_eq!(vale.config.as_ref().map(|config| &config.path), Some(&config_path));
    assert!(!root.join("styles").exists());
    vale.sync(false, true).await.unwrap();
    assert!(!root.join("styles").exists());
    remove_dir_all(root).unwrap();
}
#[tokio::test]
async fn test_vale_custom_directory_missing_binary_fails_without_fallback() {
    let root = unique_path("vale-custom-missing", "dir");
    create_dir_all(&root).unwrap();
    write(root.join(".vale.ini"), "StylesPath=styles").unwrap();
    let error = Vale::resolve(ValeConfig::default().with_directory(root.clone()), false, false)
        .await
        .expect_err("missing custom Vale binary should fail");
    assert!(error.to_string().contains("Custom Vale executable"));
    remove_dir_all(root).unwrap();
}
#[test]
fn test_vale_managed_directory_uses_project_cache() {
    let expected = directories::ProjectDirs::from(
        crate::util::constants::app::QUALIFIER,
        crate::util::constants::app::ORGANIZATION,
        crate::util::constants::app::APPLICATION,
    )
    .unwrap()
    .cache_dir()
    .join("vale")
    .join(crate::util::constants::vale::VALE_VERSION);
    let vale = Vale::default();
    assert_eq!(vale.managed_directory().unwrap(), expected);
    let config = ValeConfig {
        path: expected.join(".vale.ini"),
        ..ValeConfig::default()
    };
    assert!(!config.custom_directory());
    let previous = Vale::init().version(acorn_core::util::SemanticVersion::from("3.9.4")).build();
    assert_eq!(previous.managed_directory().unwrap(), expected.parent().unwrap().join("3.9.4"));
}
#[test]
fn test_vale_materialization_preserves_ini_order_and_names() {
    let config = ValeConfig::init().packages(vec![" Google ".to_string()]).build().normalize();
    let ini = config.materialize("https://example.org/science.zip");
    let mut output = Vec::new();
    ini.write_to(&mut output).unwrap();
    let output = String::from_utf8(output).unwrap();
    assert!(output.find("StylesPath=styles").unwrap() < output.find("Vocab=").unwrap());
    assert!(output.contains("https://github.com/errata-ai/Google/releases/latest/download/Google.zip"));
    assert!(output.contains("https://example.org/science.zip"));
    assert!(output.contains("BasedOnStyles=Vale, Science, Google, proselint, write-good, Joblint"));
}
#[tokio::test]
async fn test_vale_offline_package_url_uses_fallback() {
    assert_eq!(
        vale_package_url(true).await,
        "https://code.ornl.gov/metascience/vale-package/-/archive/v0.0.1/vale-package-v0.0.1.zip"
    );
}
#[tokio::test]
async fn test_vale_offline_save_writes_normalized_configuration() {
    let path = unique_path("vale-offline", "ini");
    let config = ValeConfig::init()
        .path(path.clone())
        .packages(vec![" Google ".to_string(), "Google".to_string()])
        .build()
        .save(true)
        .await
        .unwrap();
    let output = read_to_string(&path).unwrap();
    remove_file(path).unwrap();
    assert_eq!(config.packages.iter().filter(|package| package.as_str() == "Google").count(), 1);
    assert!(output.contains("https://code.ornl.gov/metascience/vale-package/-/archive/v0.0.1/vale-package-v0.0.1.zip"));
}
#[test]
fn test_vale_output_item_location_matches_prose_display_format() {
    let item = ValeOutputItem::new(
        "Vale.Spelling",
        17,
        "Did you really mean 'Indexable'?",
        ValeOutputItemSeverity::Error,
        vec![23, 31],
        "Indexable",
    );
    assert_eq!(item.locator(), "Line 17, Character 23");
}
#[test]
fn test_vale_output_item_query_uses_word_match_without_renderer_data() {
    let item = ValeOutputItem::new(
        "Science.use-instead",
        19,
        "Use 'geospatial' instead of 'geo-spatial'.",
        ValeOutputItemSeverity::Error,
        vec![36, 46],
        "geo-spatial",
    );
    assert_eq!(item.query(), DocumentQuery::new().with_needle("geo-spatial"));
}
#[test]
fn test_vale_output_item_source_text_uses_word_match() {
    let item = ValeOutputItem::new(
        "Science.use-instead",
        19,
        "Use 'geospatial' instead of 'geo-spatial'.",
        ValeOutputItemSeverity::Error,
        vec![36, 46],
        "geo-spatial",
    );
    assert_eq!(item.source_text(), "geo-spatial");
}
#[test]
fn test_vale_output_parse_empty() {
    let path = PathBuf::from("test-file");
    let empty_output = "{}";
    let result = parse_vale_output(empty_output, path);
    assert_eq!(result.len(), 0, "Empty output should return empty vector");
}
#[test]
fn test_vale_output_try_parse_reports_malformed_json() {
    let result = try_parse_vale_output("{invalid", PathBuf::from("test-file"));
    assert!(result.is_err());
}
#[test]
fn test_vale_package_source_transformation_is_idempotent() {
    let config = ValeConfig::init()
        .packages(vec![
            "Google".to_string(),
            "https://example.org/custom-style.zip".to_string(),
            "/tmp/custom-style".to_string(),
        ])
        .build();
    let resolved = config.resolve_package_sources();
    assert_eq!(
        resolved.packages,
        vec![
            "https://github.com/errata-ai/Google/releases/latest/download/Google.zip".to_string(),
            "https://example.org/custom-style.zip".to_string(),
            "/tmp/custom-style".to_string(),
        ]
    );
    assert_eq!(resolved.clone().resolve_package_sources(), resolved);
}
#[tokio::test]
async fn test_vale_retry_sync_can_ignore_exhaustion() {
    let vale = Vale::default().with_binary(unique_path("missing-vale", "bin"));
    let options = ExecutionOptions::init()
        .common(CommonRuntime {
            quiet: true,
            ..Default::default()
        })
        .extension(
            ExecutionExtension::init()
                .ignore_sync_failure(true)
                .sync_retry_interval(SignedDuration::ZERO)
                .build(),
        )
        .build();
    assert!(vale.retry_sync(&options).await.is_ok());
}
#[tokio::test]
async fn test_vale_retry_sync_reports_exhaustion() {
    let vale = Vale::default().with_binary(unique_path("missing-vale", "bin"));
    let options = ExecutionOptions::init()
        .common(CommonRuntime {
            quiet: true,
            ..Default::default()
        })
        .extension(ExecutionExtension::init().sync_retry_interval(SignedDuration::ZERO).build())
        .build();
    let error = vale.retry_sync(&options).await.expect_err("missing Vale binary should exhaust retries");
    assert!(error.to_string().contains("failed after 3 attempts"));
}
#[test]
fn test_validator_query_selects_indexed_array_value() {
    let mut params: HashMap<String, Value> = HashMap::new();
    params.insert("index".to_string(), serde_json::json!(1));
    params.insert("value".to_string(), serde_json::json!(["first phrase", "second phrase"]));
    let issue = ValidatorIssue::init()
        .code(ErrorCode::Section)
        .maybe_path(Some("sections.impact".to_string()))
        .message("section")
        .params(params)
        .build();
    let content = "sections:\n  impact:\n    - first phrase\n    - second phrase\n";
    let document = SourceDocument::init().content(content).format("yaml").source("index.yaml").build();
    let index = DocumentIndex::new(document);
    let matched = index.resolve(&issue.query());
    let DocumentMatch::Unique(span) = matched else {
        panic!("expected indexed YAML value to resolve uniquely");
    };
    assert_eq!(&content[span.0], "second phrase");
}
#[test]
fn test_validator_query_uses_source_path_override() {
    let mut params: HashMap<String, Value> = HashMap::new();
    params.insert("source_path".to_string(), serde_json::json!("mcpServers[0].path"));
    params.insert("value".to_string(), serde_json::json!("server.zip"));
    let issue = ValidatorIssue::init()
        .code(ErrorCode::Other)
        .maybe_path(Some("mcpServers[0].name".to_string()))
        .message("MCP server must have a name")
        .params(params)
        .build();
    let content = "mcpServers:\n  - path: server.zip\n";
    let document = SourceDocument::init().content(content).format("text").source("Kitfile").build();
    let index = DocumentIndex::new(document);
    let matched = index.resolve(&issue.query());
    let DocumentMatch::Unique(span) = matched else {
        panic!("expected source path override to resolve the MCP bundle path");
    };
    assert_eq!(&content[span.0], "server.zip");
}
#[test]
fn test_vocabulary_checks_classify_strict_and_relaxed_changes() {
    let strict = CheckBatch::resolve_vocabulary(
        VocabularyKind::Keywords,
        vec![("meta.keywords[0]".to_string(), "alternative-fuel".to_string())],
        VocabularyFuzzyMode::Strict,
        "activity.json",
    );
    assert_eq!(strict.len(), 1);
    let strict_check = &strict.as_slice()[0];
    assert_eq!(strict_check.rule_id.as_deref(), Some("vocabulary.canonical-change"));
    assert_eq!(strict_check.severity, CheckSeverity::Info);
    assert!(!strict_check.is_failure());

    let relaxed = CheckBatch::resolve_vocabulary(
        VocabularyKind::Keywords,
        vec![("meta.keywords[0]".to_string(), "chemistrx".to_string())],
        VocabularyFuzzyMode::Relaxed,
        "activity.json",
    );
    assert_eq!(relaxed.len(), 1);
    let relaxed_check = &relaxed.as_slice()[0];
    assert_eq!(relaxed_check.rule_id.as_deref(), Some("vocabulary.relaxed-match"));
    assert_eq!(relaxed_check.severity, CheckSeverity::Warning);
    assert!(relaxed_check.is_failure());
    let advisory = relaxed_check.vocabulary_advisory.as_deref().expect("vocabulary advisory");
    assert_eq!(advisory.source_locator, "meta.keywords[0]");
    assert_eq!(advisory.replacement.as_deref(), Some("chemistry"));
    assert!(advisory.candidates.len() <= 3);
}
#[test]
fn test_vocabulary_checks_cover_all_authored_rad_surfaces() {
    let mut data = ResearchActivity::read(fixture_path("data/valid_project/index.json")).expect("RAD fixture");
    data.meta.keywords = serde_json::from_value(serde_json::json!([
        {"subject":"alternative-fuel"},
        {"subject":"alternative-fuel", "subjectScheme":"ANZSRC"},
        {"subject":"alternative-fuel", "valueUri":"https://example.org/fuel"},
        {"subject":"alternative-fuel", "subjectScheme":"ACORN", "valueUri":"https://example.org/fuel"},
        {"subject":"alternative-fuel", "valueUri":"acorn:keyword/fuel"}
    ]))
    .expect("keywords");
    data.meta.technology = vec!["airflo".to_string()];
    data.meta.partners = Some(vec!["Kitware, Inc.".to_string()].into());
    data.meta.funders = Some(vec![Funding::init().name("Scientific Discovery through Advanced Computign").build()].into());
    data.contact.organization = "Materials Science and Technology Divisio".to_string();
    data.contact.affiliation = Some("Physics Divisio".to_string());
    let checks = super::vocabulary_checks(
        fixture_path("data/valid_project/index.json").as_path(),
        &data,
        VocabularyFuzzyMode::Strict,
    );
    let locators = checks.iter().filter_map(|check| check.locator.as_deref()).collect::<BTreeSet<_>>();
    assert_eq!(
        locators,
        BTreeSet::from([
            "contact.affiliation",
            "contact.organization",
            "meta.funders[0].name",
            "meta.keywords[0]",
            "meta.keywords[3]",
            "meta.keywords[4]",
            "meta.partners[0]",
            "meta.technology[0]",
        ])
    );
}
#[test]
fn test_vocabulary_checks_emit_ambiguity_warning() {
    let checks = CheckBatch::resolve_vocabulary(
        VocabularyKind::Partners,
        vec![("meta.partners[0]".to_string(), "OSU".to_string())],
        VocabularyFuzzyMode::Relaxed,
        "activity.json",
    );
    assert_eq!(checks.len(), 1);
    let check = &checks.as_slice()[0];
    assert_eq!(check.rule_id.as_deref(), Some("vocabulary.ambiguous"));
    assert_eq!(check.severity, CheckSeverity::Warning);
    assert!(check.is_failure());
}
#[test]
fn test_vocabulary_checks_skip_canonical_and_off_values() {
    let canonical = CheckBatch::resolve_vocabulary(
        VocabularyKind::Keywords,
        vec![("meta.keywords[0]".to_string(), "chemistry".to_string())],
        VocabularyFuzzyMode::Relaxed,
        "activity.json",
    );
    assert!(canonical.is_empty());
    let off = CheckBatch::resolve_vocabulary(
        VocabularyKind::Keywords,
        vec![("meta.keywords[0]".to_string(), "chemistrx".to_string())],
        VocabularyFuzzyMode::Off,
        "activity.json",
    );
    assert!(off.is_empty());
}
#[test]
fn test_with_context_and_with_uri_preserve_severity() {
    let check = check!(
      CheckCategory::Link,
      false,
      severity: CheckSeverity::Warning,
      message: "link check"
    );
    let with_context = check.clone().with_context("content/index.json".to_string());
    let with_uri = check.with_uri(Some("https://example.org".to_string()));
    assert_eq!(with_context.severity, CheckSeverity::Warning);
    assert_eq!(with_uri.severity, CheckSeverity::Warning);
}
