//! Existing ACRE fixtures parse through the portable document.
#![allow(clippy::expect_used)]
use acorn_acre::AcreConfiguration;
use acorn_core::util::MimeType;
use acorn_schema::validation::Validate;

fn parse(content: &str, format: MimeType) -> AcreConfiguration {
    AcreConfiguration::parse(content, format).expect("fixture parses")
}

#[test]
fn test_fixture_endpoints_parse() {
    let document = parse(include_str!("../../../tests/fixtures/config/with_endpoints.json"), MimeType::Json);
    assert!(document.endpoints.is_some());
    assert!(document.validate().is_ok());
}
#[test]
fn test_fixture_folders_parse_in_json_jsonc_yaml_and_toml() {
    let json = parse(include_str!("../../../tests/fixtures/config/with_folders.json"), MimeType::Json);
    let jsonc = parse(include_str!("../../../tests/fixtures/config/with_folders.jsonc"), MimeType::Jsonc);
    let yaml = parse(include_str!("../../../tests/fixtures/config/with_folders.yaml"), MimeType::Yaml);
    let toml = parse(include_str!("../../../tests/fixtures/config/with_folders.toml"), MimeType::Toml);
    assert!(json.folders.is_some());
    assert!(jsonc.folders.is_some());
    assert!(yaml.folders.is_some());
    assert!(toml.folders.is_some());
    assert!(json.validate().is_ok());
}
#[test]
fn test_fixture_models_and_runners_parse() {
    let models = parse(include_str!("../../../tests/fixtures/config/with_models.json"), MimeType::Json);
    let runners = parse(include_str!("../../../tests/fixtures/config/with_runners.json"), MimeType::Json);
    assert!(models.models.is_some());
    assert!(runners.runners.is_some());
}
#[test]
fn test_fixture_simple_parses_and_validates() {
    let document = parse(include_str!("../../../tests/fixtures/config/simple.json"), MimeType::Json);
    assert_eq!(document.buckets().count(), 1);
    assert_eq!(document.wikis().count(), 1);
    assert!(document.validate().is_ok());
}
