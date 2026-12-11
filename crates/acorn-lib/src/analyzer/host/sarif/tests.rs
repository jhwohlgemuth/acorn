#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::panic, clippy::unwrap_used)]
use super::{normalize_rule_segment, to_sarif, ArtifactLocation};
use crate::{
    analyzer::{
        check::{Check, CheckCategory, CheckSeverity},
        error::ErrorKind,
        host::render::{CheckRender, DocumentIndexes},
        vale::{ValeOutputItem, ValeOutputItemSeverity},
    },
    io::document::{DocumentIndex, SourceDocument},
    util::constants::app::{SARIF_SCHEMA, SARIF_VERSION},
};
use acorn_core::{
    prelude::{Arc, HashMap},
    validation::ValidationError,
};
use acorn_schema::validation::ValidationReport;
use serde_json::{json, Value};

fn documents(source: &str, format: &str, content: &str) -> DocumentIndexes {
    let document = SourceDocument::init().content(content).format(format).source(source).build();
    HashMap::from([(source.to_string(), Arc::new(DocumentIndex::new(document)))])
}
fn link_check(locator: &str, context: &str) -> Check {
    Check::init()
        .category(CheckCategory::Link)
        .locator(locator)
        .context(context)
        .message("Unreachable")
        .severity(CheckSeverity::Error)
        .uri("index.json")
        .build()
}
fn log(checks: &[Check], documents: Option<&DocumentIndexes>) -> Value {
    serde_json::from_str(&to_sarif(checks, documents).expect("SARIF should serialize")).expect("SARIF should parse")
}
fn result(log: &Value, index: usize) -> &Value {
    &log["runs"][0]["results"][index]
}
fn validation_check(uri: &str) -> Check {
    let mut report = ValidationReport::new();
    let mut length = ValidationError::new("length").with_message("Title is too short");
    length.add_param("value".into(), "x");
    report.add("title", length);
    let mut url = ValidationError::new("url").with_message("Website is not a URL");
    url.add_param("value".into(), "not a url");
    report.add("website", url);
    Check::init()
        .category(CheckCategory::Schema)
        .errors(ErrorKind::Validator(report))
        .severity(CheckSeverity::Error)
        .uri(uri)
        .build()
}
#[test]
fn test_sarif_ambiguous_and_missing_locations_have_no_region() {
    let content = "{\n  \"a\": \"same\",\n  \"b\": \"same\"\n}";
    let documents = documents("index.json", "json", content);
    let ambiguous = Check::init()
        .category(CheckCategory::Link)
        .context("same")
        .message("Unreachable")
        .uri("index.json")
        .build();
    let checks = [ambiguous, link_check("missing", "absent")];
    let log = log(&checks, Some(&documents));
    [0, 1].into_iter().for_each(|index| {
        let location = &result(&log, index)["locations"][0];
        assert_eq!(location["physicalLocation"]["artifactLocation"]["uri"], "index.json");
        assert!(location["physicalLocation"].get("region").is_none());
    });
    assert_eq!(result(&log, 1)["locations"][0]["logicalLocations"][0]["fullyQualifiedName"], "missing");
}
#[test]
fn test_sarif_artifact_uris_normalize_paths_and_preserve_qualified_references() {
    assert_eq!(ArtifactLocation::from(r"project\data\index.json").uri, "project/data/index.json");
    assert_eq!(
        ArtifactLocation::from(r"C:\Users\me\My Data\index.json").uri,
        "file:///C:/Users/me/My%20Data/index.json"
    );
    assert_eq!(ArtifactLocation::from("/srv/data/index.json").uri, "file:///srv/data/index.json");
    assert_eq!(ArtifactLocation::from("https://example.org/a b.json").uri, "https://example.org/a b.json");
    assert_eq!(
        ArtifactLocation::from("oci://registry.example/repo:tag").uri,
        "oci://registry.example/repo:tag"
    );
    assert_eq!(ArtifactLocation::from("s3://bucket/data/index.json").uri, "s3://bucket/data/index.json");
    assert_eq!(ArtifactLocation::from("input/stdin.json").uri, "input/stdin.json");
    assert_eq!(ArtifactLocation::from("données/résumé.md").uri, "donn%C3%A9es/r%C3%A9sum%C3%A9.md");
}
#[test]
fn test_sarif_checks_without_location_omit_locations() {
    let check = Check::init()
        .category(CheckCategory::Compute)
        .message("GPU memory is insufficient")
        .build();
    let log = log(&[check], None);
    assert!(result(&log, 0).get("locations").is_none());
    assert_eq!(result(&log, 0)["message"]["text"], "GPU memory is insufficient");
}
#[test]
fn test_sarif_conflicting_rule_descriptors_are_rejected() {
    let prose = Check::init().category(CheckCategory::Prose).message("one").rule_id("custom.rule").build();
    let link = Check::init().category(CheckCategory::Link).message("two").rule_id("custom.rule").build();
    let error = to_sarif(&[prose, link], None).expect_err("conflicting descriptors should fail");
    assert!(error.to_string().contains("custom.rule"));
}
#[test]
fn test_sarif_derived_rule_segments_are_normalized() {
    assert_eq!(normalize_rule_segment("Vale.Spelling"), "vale.spelling");
    assert_eq!(normalize_rule_segment("Google.We (first person)"), "google.we-first-person");
    assert_eq!(normalize_rule_segment("  "), "unknown");
}
#[test]
fn test_sarif_envelope_has_one_run_with_acorn_driver() {
    let log = log(&[link_check("url", "target")], None);
    assert_eq!(log["$schema"], SARIF_SCHEMA);
    assert_eq!(log["version"], SARIF_VERSION);
    assert_eq!(log["runs"].as_array().map(Vec::len), Some(1));
    let run = &log["runs"][0];
    assert_eq!(run["columnKind"], "unicodeCodePoints");
    assert_eq!(run["tool"]["driver"]["name"], "acorn");
    assert_eq!(run["tool"]["driver"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        run["tool"]["driver"]["rules"],
        json!([{"id": "acorn.link", "properties": {"category": "link"}, "shortDescription": {"text": "URL"}}])
    );
    assert_eq!(
        result(&log, 0),
        &json!({
            "kind": "fail",
            "level": "error",
            "locations": [{
                "logicalLocations": [{"fullyQualifiedName": "url"}],
                "physicalLocation": {"artifactLocation": {"uri": "index.json"}}
            }],
            "message": {"text": "Unreachable"},
            "properties": {"category": "link", "severity": "error"},
            "ruleId": "acorn.link",
            "ruleIndex": 0
        })
    );
}
#[test]
fn test_sarif_explicit_rule_ids_are_preserved_and_deduplicated() {
    let first = Check::init()
        .category(CheckCategory::Prose)
        .message("Use 'canonical'")
        .severity(CheckSeverity::Info)
        .rule_id("vocabulary.canonical-change")
        .build();
    let second = first.clone().with_message("Use 'other'".to_string());
    let link = link_check("url", "target");
    let log = log(&[first, link, second], None);
    let rules = log["runs"][0]["tool"]["driver"]["rules"].as_array().expect("rules");
    let ids = rules.iter().map(|rule| rule["id"].as_str().unwrap_or_default()).collect::<Vec<_>>();
    assert_eq!(ids, ["vocabulary.canonical-change", "acorn.link"]);
    let indices = (0..3).map(|index| result(&log, index)["ruleIndex"].as_u64()).collect::<Vec<_>>();
    assert_eq!(indices, [Some(0), Some(1), Some(0)]);
    assert_eq!(result(&log, 2)["ruleId"], "vocabulary.canonical-change");
}
#[test]
fn test_sarif_json_locator_resolves_one_based_region() {
    let documents = documents("index.json", "json", "{\n  \"url\": \"target\"\n}");
    let log = log(&[link_check("url", "target")], Some(&documents));
    assert_eq!(
        result(&log, 0)["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 2, "startColumn": 11, "endLine": 2, "endColumn": 17})
    );
}
#[test]
fn test_sarif_non_physical_documents_have_no_region() {
    let documents = documents("report.pdf", "pdf", "{\n  \"url\": \"target\"\n}");
    let check = link_check("url", "target").with_uri(Some("report.pdf".to_string()));
    let log = log(&[check], Some(&documents));
    assert!(result(&log, 0)["locations"][0]["physicalLocation"].get("region").is_none());
}
#[test]
fn test_sarif_severity_and_success_map_to_kind_and_level() {
    let checks = [
        (false, CheckSeverity::Error),
        (false, CheckSeverity::Warning),
        (false, CheckSeverity::Suggestion),
        (false, CheckSeverity::Info),
        (true, CheckSeverity::Error),
        (true, CheckSeverity::Info),
    ]
    .map(|(success, severity)| {
        Check::init()
            .category(CheckCategory::Quality)
            .message("q")
            .success(success)
            .severity(severity)
            .build()
    });
    let log = log(&checks, None);
    let mapped = (0..checks.len())
        .map(|index| (result(&log, index)["kind"].clone(), result(&log, index)["level"].clone()))
        .collect::<Vec<_>>();
    let expected = [
        ("fail", "error"),
        ("fail", "warning"),
        ("fail", "note"),
        ("fail", "note"),
        ("pass", "none"),
        ("pass", "none"),
    ]
    .map(|(kind, level)| (json!(kind), json!(level)));
    assert_eq!(mapped, expected);
}
#[test]
fn test_sarif_vale_items_expand_with_unicode_regions() {
    let content = "# Title\n\nCafé teh text.\nSecond lien here.\n";
    let documents = documents("notes.md", "md", content);
    let items = vec![
        ValeOutputItem::new(
            "Vale.Spelling",
            3,
            "Did you really mean 'teh'?",
            ValeOutputItemSeverity::Error,
            vec![6, 8],
            "teh",
        ),
        ValeOutputItem::new(
            "Vale.Spelling",
            4,
            "Did you really mean 'lien'?",
            ValeOutputItemSeverity::Warning,
            vec![8, 11],
            "lien",
        ),
        ValeOutputItem::new(
            "Google.We",
            3,
            "Avoid first-person plural.",
            ValeOutputItemSeverity::Suggestion,
            vec![1, 4],
            "Café",
        ),
    ];
    let document = documents.get("notes.md").expect("indexed document");
    let check = Check::init()
        .category(CheckCategory::Prose)
        .errors(ErrorKind::Vale(items))
        .message("prose issue")
        .uri("notes.md")
        .build()
        .with_data(content.to_string())
        .resolve_locator(document);
    let log = log(&[check], Some(&documents));
    let results = log["runs"][0]["results"].as_array().expect("results");
    assert_eq!(results.len(), 3);
    assert_eq!(results[0]["ruleId"], "acorn.prose.vale.spelling");
    assert_eq!(results[1]["ruleIndex"], results[0]["ruleIndex"]);
    assert_eq!(results[2]["ruleId"], "acorn.prose.google.we");
    let levels = results
        .iter()
        .map(|result| result["level"].as_str().unwrap_or_default())
        .collect::<Vec<_>>();
    assert_eq!(levels, ["error", "warning", "note"]);
    assert_eq!(
        results[0]["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 3, "startColumn": 6, "endLine": 3, "endColumn": 9})
    );
    assert_eq!(
        results[1]["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 4, "startColumn": 8, "endLine": 4, "endColumn": 12})
    );
    assert_eq!(
        results[2]["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 3, "startColumn": 1, "endLine": 3, "endColumn": 5})
    );
    assert_eq!(
        results[1]["locations"][0]["logicalLocations"][0]["fullyQualifiedName"],
        "Line 4, Character 8"
    );
    assert_eq!(log["runs"][0]["tool"]["driver"]["rules"].as_array().map(Vec::len), Some(2));
}
#[test]
fn test_sarif_validator_issues_expand_with_yaml_regions() {
    let content = "title: x\nwebsite: not a url\n";
    let documents = documents("activity.yaml", "yaml", content);
    let log = log(&[validation_check("activity.yaml")], Some(&documents));
    let results = log["runs"][0]["results"].as_array().expect("results");
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["ruleId"], "acorn.schema.length");
    assert_eq!(results[0]["message"]["text"], "Title is too short");
    assert_eq!(results[0]["locations"][0]["logicalLocations"][0]["fullyQualifiedName"], "title");
    assert_eq!(
        results[0]["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 1, "startColumn": 8, "endLine": 1, "endColumn": 9})
    );
    assert_eq!(results[1]["ruleId"], "acorn.schema.url");
    assert_eq!(
        results[1]["locations"][0]["physicalLocation"]["region"],
        json!({"startLine": 2, "startColumn": 10, "endLine": 2, "endColumn": 19})
    );
}
#[test]
fn test_sarif_validator_issues_without_document_keep_logical_locations() {
    let log = log(&[validation_check("activity.yaml")], None);
    let location = &result(&log, 1)["locations"][0];
    assert_eq!(location["logicalLocations"][0]["fullyQualifiedName"], "website");
    assert!(location["physicalLocation"].get("region").is_none());
}
