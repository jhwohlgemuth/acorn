use super::*;
use crate::codec::{decode_value, encode_value};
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
fn test_toml_markdown_rad_writes_plus_delimited_front_matter() {
    let activity = ResearchActivity::decode(&rad_fixture("valid.yaml"), &MimeType::Yaml).expect("decode YAML RAD");
    let toml = activity.to_markdown_as(&MimeType::Toml).expect("render TOML front matter");
    let yaml = activity.to_markdown_as(&MimeType::Yaml).expect("render YAML front matter");
    assert!(
        toml.starts_with(
            "+++
"
        ),
        "{toml}"
    );
    assert_eq!(yaml, activity.to_markdown());
    assert_eq!(toml, toml_front_matter(&yaml));
    assert_eq!(
        serde_json::to_value(ResearchActivity::decode(&toml, &MimeType::Markdown).expect("decode TOML front matter RAD")).expect("serialize TOML"),
        serde_json::to_value(ResearchActivity::decode(&yaml, &MimeType::Markdown).expect("decode YAML front matter RAD")).expect("serialize YAML")
    );
    assert!(activity.to_markdown_as(&MimeType::Json).is_err());
}
#[test]
fn test_toml_rad_encoding_round_trips_every_rad_fixture() {
    let failures = ["data", "report", "schema/rads", "analyzer", "export"]
        .iter()
        .flat_map(|folder| {
            let pattern = fixtures_dir().join(folder).join("**/*").display().to_string();
            glob::glob(&pattern).expect("valid fixture pattern").flatten()
        })
        .filter_map(|path| {
            let format = MimeType::from(path.to_string_lossy().as_ref());
            std::fs::read_to_string(&path)
                .ok()
                .and_then(|content| ResearchActivity::decode(&content, &format).ok())
                .map(|activity| (path, activity))
        })
        .map(|(path, activity)| {
            let encoded = activity.encode(&MimeType::Toml).map_err(|error| error.to_string());
            let markdown = activity.to_markdown_as(&MimeType::Toml).map_err(|error| error.to_string());
            let round_trip = encoded.and_then(|toml| ResearchActivity::decode(&toml, &MimeType::Toml).map_err(|errors| format!("{errors:?}")));
            let markdown_round_trip =
                markdown.and_then(|markdown| ResearchActivity::decode(&markdown, &MimeType::Markdown).map_err(|errors| format!("{errors:?}")));
            let yaml_markdown = ResearchActivity::decode(&activity.to_markdown(), &MimeType::Markdown).ok();
            let matches = round_trip.as_ref().ok().map(|value| serde_json::to_value(value).ok()) == Some(serde_json::to_value(&activity).ok())
                && markdown_round_trip.as_ref().ok().map(|value| serde_json::to_value(value).ok())
                    == yaml_markdown.map(|value| serde_json::to_value(value).ok());
            (path, matches, round_trip.err().or(markdown_round_trip.err()))
        })
        .collect::<Vec<_>>();
    assert!(failures.len() >= 10, "expected the RAD fixtures to decode, found {}", failures.len());
    let failed = failures
        .into_iter()
        .filter(|(_, matches, _)| !matches)
        .map(|(path, _, error)| format!("{}: {error:?}", path.display()))
        .collect::<Vec<_>>();
    assert!(
        failed.is_empty(),
        "TOML round trip changed RAD fixtures:
{}",
        failed.join(
            "
"
        )
    );
}
#[test]
fn test_toml_rad_encoding_round_trips_the_toml_fixture() {
    let activity = ResearchActivity::decode(&rad_fixture("valid.toml"), &MimeType::Toml).expect("decode TOML RAD");
    let encoded = activity.encode(&MimeType::Toml).expect("encode TOML RAD");
    let decoded = ResearchActivity::decode(&encoded, &MimeType::Toml).expect("decode encoded TOML RAD");
    assert_eq!(MimeType::infer_from(&encoded), MimeType::Toml);
    assert_eq!(
        serde_json::to_value(&decoded).expect("serialize decoded RAD"),
        serde_json::to_value(&activity).expect("serialize original RAD")
    );
    assert_eq!(
        encode_value(&serde_json::json!({"title": "ACORN", "meta": {"doi": null}}), &MimeType::Toml).expect("encode TOML value"),
        "title = \"ACORN\"

[meta]
"
    );
    assert!(encode_value(&serde_json::json!({"keywords": [null]}), &MimeType::Toml).is_err());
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
