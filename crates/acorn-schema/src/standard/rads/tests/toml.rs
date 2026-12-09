use super::*;
use crate::codec::decode_value;
use acorn_core::util::frontmatter_and_body;
use pretty_assertions::assert_eq;

fn rad_fixture(name: &str) -> String {
    std::fs::read_to_string(fixtures_dir().join("schema/rads").join(name)).expect("read RAD fixture")
}
/// Rewrite Markdown with YAML front matter to the same Markdown with TOML front matter.
fn toml_front_matter(markdown: &str) -> String {
    let (front_matter, body) = frontmatter_and_body(markdown);
    let (format, yaml) = front_matter.expect("Markdown has front matter");
    let value = format.decode_frontmatter(&yaml).expect("decode YAML front matter");
    let toml = MimeType::Toml.encode_frontmatter(&value).expect("encode TOML front matter");
    format!(
        "+++
{toml}+++
{body}"
    )
}
#[test]
fn test_decode_value_reads_toml_tables() {
    assert_eq!(
        decode_value("title = \"ACORN\"\n[meta]\nid = \"acorn\"\n", &MimeType::Toml).expect("decode TOML value"),
        serde_json::json!({"meta": {"id": "acorn"}, "title": "ACORN"})
    );
    assert!(decode_value("title = ", &MimeType::Toml).is_err());
}
#[test]
fn test_toml_markdown_rad_matches_yaml_front_matter_twin() {
    let activity = ResearchActivity::decode(&rad_fixture("valid.yaml"), &MimeType::Yaml).expect("decode YAML RAD");
    let yaml = activity.to_markdown();
    let toml = toml_front_matter(&yaml);
    assert!(toml.starts_with("+++\n"));
    assert_eq!(MimeType::infer_from(&toml), MimeType::Markdown);
    assert!(ResearchActivity::is_markdown(toml.as_str()));
    assert_eq!(
        serde_json::to_value(ResearchActivity::decode(&toml, &MimeType::Markdown).expect("decode TOML front matter RAD")).expect("serialize TOML"),
        serde_json::to_value(ResearchActivity::decode(&yaml, &MimeType::Markdown).expect("decode YAML front matter RAD")).expect("serialize YAML")
    );
    let error = ResearchActivity::from_markdown("# Title only")
        .expect_err("front matter is required")
        .to_string();
    assert!(error.contains("'+++' (TOML)"), "unexpected error: {error}");
}
#[test]
fn test_toml_markdown_rad_reads_missing_lists_as_empty() {
    let markdown = toml_front_matter(&ResearchActivity::default().to_markdown());
    assert!(!markdown.contains("keywords") && !markdown.contains("technology"), "{markdown}");
    let parsed = ResearchActivity::from_markdown(&markdown).expect("missing TOML lists are empty");
    assert!(parsed.meta.keywords.is_empty());
    assert!(parsed.meta.technology.is_empty());
}
#[test]
fn test_toml_rad_decode_reports_syntax_and_schema_errors() {
    let syntax = ResearchActivity::decode("title = ", &MimeType::Toml).expect_err("invalid TOML");
    let schema = ResearchActivity::decode("title = 7\n", &MimeType::Toml).expect_err("title must be a string");
    assert_eq!(syntax.len(), 1);
    assert!(!schema.is_empty());
}
#[test]
fn test_toml_rad_encoding_stays_deferred() {
    let activity = ResearchActivity::decode(&rad_fixture("valid.toml"), &MimeType::Toml).expect("decode TOML RAD");
    assert!(activity.encode(&MimeType::Toml).is_err());
}
#[test]
fn test_toml_rad_fixture_is_detected_as_toml() {
    let toml = rad_fixture("valid.toml");
    let yaml = rad_fixture("valid.yaml");
    assert_eq!(MimeType::infer_from(&toml), MimeType::Toml);
    assert_eq!(MimeType::infer_from(&yaml), MimeType::Yaml);
    assert!(ResearchActivity::is_toml(&toml));
    assert!(!ResearchActivity::is_toml(&yaml));
    assert!(!ResearchActivity::is_toml("name = \"not a research activity\"\n"));
}
#[test]
fn test_toml_rad_fixture_matches_yaml_twin() {
    let toml = ResearchActivity::decode(&rad_fixture("valid.toml"), &MimeType::Toml).expect("decode TOML RAD");
    let yaml = ResearchActivity::decode(&rad_fixture("valid.yaml"), &MimeType::Yaml).expect("decode YAML RAD");
    assert_eq!(
        serde_json::to_value(&toml).expect("serialize TOML RAD"),
        serde_json::to_value(&yaml).expect("serialize YAML RAD")
    );
    assert_eq!(toml.meta.identifier, "valid-project");
    assert_eq!(toml.validate().is_ok(), yaml.validate().is_ok());
}
