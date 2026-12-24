use super::{DiffFormat, DiffInput, SemanticDiff, SemanticDiffError};
use acorn_core::util::{MarkdownSupport, MimeType};
use acorn_diff::{DiffError, JsonDiffOptions, Limit, UnifiedDiffOptions};
use acorn_schema::{
    standard::rads::ResearchActivity,
    standard::{zon, Standard},
};

fn input<'a>(content: &'a str, label: &'a str, media_type: MimeType) -> DiffInput<'a> {
    DiffInput { content, label, media_type }
}
fn exceeded(limit: Limit, maximum: usize) -> Result<SemanticDiff, SemanticDiffError> {
    Err(SemanticDiffError::Limit(DiffError::LimitExceeded { limit, maximum }))
}
/// Builds a one-line CZML document with `count` named packets.
fn scene(count: usize, name: &str) -> String {
    let packets = (0..count)
        .map(|index| format!(r#",{{"id":"{index}","name":"{name}"}}"#))
        .collect::<String>();
    format!(r#"[{{"id":"document","version":"1.0"}}{packets}]"#)
}

#[test]
fn test_automatic_comparison_does_not_crosswalk_mismatched_standards() {
    let before = input(r#"{"attributes":{},"id":"10.1/example"}"#, "a/datacite.json", MimeType::Json);
    let after = input(r#"{"@type":"dcat:Dataset"}"#, "b/dcat.json", MimeType::Json);
    let patch = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, None);
    let unified = SemanticDiff::compare(&before, &after, DiffFormat::Unified, None);
    assert!(matches!(patch, Err(SemanticDiffError::StandardMismatch { .. })));
    assert!(matches!(unified, Ok(SemanticDiff::Unified(diff)) if !diff.is_empty()));
}
#[test]
fn test_automatic_unified_falls_back_for_unknown_content() {
    let before = input("old\n", "a/file.txt", MimeType::Text);
    let after = input("new\n", "b/file.txt", MimeType::Text);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::Unified, None);
    assert!(matches!(result, Ok(SemanticDiff::Unified(diff)) if diff.contains("-old") && diff.contains("+new")));
}
#[test]
fn test_canonical_expansion_over_line_limit_does_not_fall_back_to_raw_text() {
    let (old, new) = (scene(6_000, "old"), scene(6_000, "new"));
    let before = input(&old, "a/scene.czml", MimeType::Json);
    let after = input(&new, "b/scene.czml", MimeType::Json);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::Unified, None);
    assert_eq!(result, exceeded(Limit::Lines, UnifiedDiffOptions::new().max_lines()));
}
#[test]
fn test_canonical_json_ignores_object_key_order() {
    let source = include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json");
    let reordered = serde_json::from_str::<serde_json::Value>(source)
        .and_then(|value| serde_json::to_string_pretty(&value))
        .expect("fixture is valid JSON");
    let before = input(source, "a/file.json", MimeType::Json);
    let after = input(&reordered, "b/file.json", MimeType::Json);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, Some(Standard::ResearchActivityData));
    assert!(matches!(result, Ok(SemanticDiff::JsonPatch(patch)) if patch.is_empty()));
}
#[test]
fn test_cff_yaml_is_compared_semantically() {
    let source = include_str!("../../../../../tests/fixtures/CITATION.cff");
    let canonical = serde_norway::from_str::<serde_json::Value>(source)
        .and_then(|value| serde_norway::to_string(&value))
        .expect("fixture is valid CFF");
    let before = input(source, "a/CITATION.cff", MimeType::Cff);
    let after = input(&canonical, "b/CITATION.cff", MimeType::Cff);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, None);
    assert!(matches!(result, Ok(SemanticDiff::JsonPatch(patch)) if patch.is_empty()));
}
#[test]
fn test_czml_documents_are_detected_and_compared_semantically() {
    let before = input(
        r#"[{"id":"document","version":"1.0"},{"id":"entity","name":"before"}]"#,
        "a/scene.czml",
        MimeType::Json,
    );
    let after = input(
        r#"[{"id":"document","version":"1.0"},{"id":"entity","name":"after"}]"#,
        "b/scene.czml",
        MimeType::Json,
    );
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, None);
    assert!(matches!(result, Ok(SemanticDiff::JsonPatch(patch)) if !patch.is_empty()));
}
#[test]
fn test_dublin_core_diff_compares_graphs_across_rdf_syntaxes() {
    let json_ld = r#"{
        "@id": "https://example.org/work",
        "http://purl.org/dc/terms/title": { "@value": "A title", "@language": "en" }
    }"#;
    let turtle = r#"
        @prefix dcterms: <http://purl.org/dc/terms/> .
        <https://example.org/work> dcterms:title "A title"@en .
    "#;
    let before = input(json_ld, "a/work.jsonld", MimeType::LdJson);
    let after = input(turtle, "b/work.ttl", MimeType::Turtle);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, Some(Standard::DublinCore));
    assert!(matches!(result, Ok(SemanticDiff::JsonPatch(patch)) if patch.is_empty()));
}
#[test]
fn test_equal_inputs_over_line_limit_have_an_empty_diff() {
    let lines = "a\n".repeat(UnifiedDiffOptions::new().max_lines().saturating_add(1));
    let (compact, spaced) = (scene(6_000, "same"), scene(6_000, "same").replace(",{", ", {"));
    let equal = Ok(SemanticDiff::Unified(String::new()));
    [
        (lines.as_str(), lines.as_str(), MimeType::Text),
        (compact.as_str(), spaced.as_str(), MimeType::Json),
    ]
    .into_iter()
    .for_each(|(before, after, media_type)| {
        let before = input(before, "a/file", media_type.clone());
        let after = input(after, "b/file", media_type);
        assert_eq!(SemanticDiff::compare(&before, &after, DiffFormat::Unified, None), equal);
    });
}
#[test]
fn test_input_bytes_are_limited_before_parsing_in_every_format() {
    let maximum = UnifiedDiffOptions::new().max_input_bytes();
    let accepted = " ".repeat(maximum);
    let oversize = " ".repeat(maximum.saturating_add(1));
    let small = input("", "a/file.txt", MimeType::Text);
    let largest = input(&accepted, "b/file.txt", MimeType::Text);
    let large = input(&oversize, "b/file.txt", MimeType::Text);
    [DiffFormat::JsonPatch, DiffFormat::Unified].into_iter().for_each(|format| {
        assert_eq!(SemanticDiff::compare(&small, &large, format, None), exceeded(Limit::InputBytes, maximum));
        assert_eq!(SemanticDiff::compare(&large, &small, format, None), exceeded(Limit::InputBytes, maximum));
    });
    assert!(SemanticDiff::compare(&small, &largest, DiffFormat::Unified, None).is_ok());
}
#[test]
fn test_json_patch_never_falls_back() {
    let before = input("old\n", "a/file.txt", MimeType::Text);
    let after = input("new\n", "b/file.txt", MimeType::Text);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, None);
    assert!(matches!(result, Err(SemanticDiffError::UnknownStandard { .. })));
}
#[test]
fn test_json_patch_operations_are_limited() {
    let maximum = JsonDiffOptions::new().max_operations();
    let small = scene(0, "new");
    let (accepted, rejected) = (scene(maximum, "new"), scene(maximum.saturating_add(1), "new"));
    let before = input(&small, "a/scene.czml", MimeType::Json);
    let compare = |content: &str| {
        let after = input(content, "b/scene.czml", MimeType::Json);
        SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, Some(Standard::Czml))
    };
    assert!(matches!(compare(&accepted), Ok(SemanticDiff::JsonPatch(patch)) if patch.len() == maximum));
    assert_eq!(compare(&rejected), exceeded(Limit::Operations, maximum));
}
#[test]
fn test_limit_error_names_the_exceeded_ceiling() {
    let error = SemanticDiffError::Limit(DiffError::LimitExceeded {
        limit: Limit::Lines,
        maximum: 20_000,
    });
    assert_eq!(error.to_string(), "could not compare content: diff exceeded the line limit of 20000");
}
#[test]
fn test_oci_is_not_a_semantic_diff_standard() {
    let before = input("{}", "a/manifest.json", MimeType::Json);
    let after = input("{}", "b/manifest.json", MimeType::Json);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, Some(Standard::Oci));
    assert!(matches!(result, Err(SemanticDiffError::UnsupportedStandard(Standard::Oci))));
}
#[test]
fn test_rad_jsonc_yaml_zon_and_markdown_are_compared_semantically() {
    let source = include_str!("../../../../../tests/fixtures/analyzer/fair/metadata-minimal-rad.json");
    let value = serde_json::from_str::<serde_json::Value>(source).expect("fixture is valid JSON");
    let activity = serde_json::from_value::<ResearchActivity>(value.clone()).expect("fixture is valid RAD");
    let cases = [
        (format!("// comment\n{source}"), MimeType::Jsonc),
        (serde_norway::to_string(&value).expect("serialize YAML"), MimeType::Yaml),
        (zon::encode(&value).expect("serialize ZON"), MimeType::Zon),
        (activity.to_markdown(), MimeType::Markdown),
    ];
    cases.into_iter().for_each(|(content, media_type)| {
        let before = input(&content, "a/activity", media_type.clone());
        let after = input(&content, "b/activity", media_type);
        let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, Some(Standard::ResearchActivityData));
        assert!(matches!(result, Ok(SemanticDiff::JsonPatch(patch)) if patch.is_empty()));
    });
}
#[test]
fn test_raw_fallback_lines_are_limited_at_the_ceiling() {
    let maximum = UnifiedDiffOptions::new().max_lines();
    let base = "a\n".repeat(maximum.saturating_sub(1));
    let (accepted, rejected) = (format!("{base}b\n"), format!("{base}b\nc\n"));
    let before = input(&base, "a/file.txt", MimeType::Text);
    let compare = |content: &str| {
        let after = input(content, "b/file.txt", MimeType::Text);
        SemanticDiff::compare(&before, &after, DiffFormat::Unified, None)
    };
    assert!(matches!(compare(&accepted), Ok(SemanticDiff::Unified(diff)) if diff.ends_with("+b\n")));
    assert_eq!(compare(&rejected), exceeded(Limit::Lines, maximum));
}
#[test]
fn test_strict_detection_rejects_arbitrary_json_objects() {
    let before = input(r#"{"name":"before"}"#, "a/file.json", MimeType::Json);
    let after = input(r#"{"name":"after"}"#, "b/file.json", MimeType::Json);
    let result = SemanticDiff::compare(&before, &after, DiffFormat::JsonPatch, None);
    assert!(matches!(result, Err(SemanticDiffError::UnknownStandard { .. })));
}
