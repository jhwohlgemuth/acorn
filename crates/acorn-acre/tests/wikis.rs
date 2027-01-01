//! Integration tests for designated planning wikis
#![allow(clippy::expect_used)]
use acorn_acre::{AcreConfiguration, BucketSource, Wiki};
use acorn_core::{util::MimeType, Repository};
use acorn_schema::validation::Validate;

fn parse(content: &str, format: MimeType) -> AcreConfiguration {
    AcreConfiguration::parse(content, format).expect("fixture parses")
}

#[test]
fn test_wiki_detailed_source_accepts_string_or_repository() {
    let short: Wiki = serde_json::from_str(r#"{"name":"planning","source":"https://gitlab.example/research/planning"}"#).expect("string source");
    let detailed: Wiki =
        serde_json::from_str(r#"{"name":"planning","source":{"provider":"gitlab","location":"https://gitlab.example/research/planning"}}"#)
            .expect("repository source");
    assert_eq!(short, detailed);
    assert_eq!(short.name.as_deref(), Some("planning"));
    assert!(matches!(short.source, BucketSource::Repository(Repository::GitLab { id: None, .. })));
}
#[test]
fn test_wiki_fixtures_agree_across_formats() {
    let json = parse(include_str!("../../../tests/fixtures/config/with_folders.json"), MimeType::Json);
    let jsonc = parse(include_str!("../../../tests/fixtures/config/with_folders.jsonc"), MimeType::Jsonc);
    let toml = parse(include_str!("../../../tests/fixtures/config/with_folders.toml"), MimeType::Toml);
    let yaml = parse(include_str!("../../../tests/fixtures/config/with_folders.yaml"), MimeType::Yaml);
    assert_eq!(json.wikis().count(), 2);
    assert!(json.wikis().eq(toml.wikis()));
    assert!(json.wikis().eq(yaml.wikis()));
    assert!(jsonc.wikis().eq(json.wikis().take(1)));
}
#[test]
fn test_wiki_rejections_name_the_wiki_and_hide_credentials() {
    [
        r#""https://user:secret@gitlab.example/research/planning""#,
        r#"{"source":"https://user:secret@gitlab.example/research/planning"}"#,
    ]
    .into_iter()
    .for_each(|content| {
        let message = serde_json::from_str::<Wiki>(content).expect_err("credentials are rejected").to_string();
        assert!(message.starts_with("Invalid wiki source '"), "{message}");
        assert!(!message.contains("secret"), "{message}");
    });
}
#[test]
fn test_wiki_rejects_missing_source_and_unknown_attributes() {
    assert!(serde_json::from_str::<Wiki>(r#"{"name":"planning"}"#).is_err());
    assert!(serde_json::from_str::<Wiki>(r#"{"source":"./.wiki","pth":"typo"}"#).is_err());
}
#[test]
fn test_wiki_round_trips_through_serialization() {
    let wiki = Wiki::try_from("./.wiki").expect("local wiki");
    let value = serde_json::to_value(&wiki).expect("serialize wiki");
    assert_eq!(value, serde_json::json!({"source": {"provider": "git", "location": "./.wiki"}}));
    assert_eq!(serde_json::from_value::<Wiki>(value).expect("reparse wiki"), wiki);
}
#[test]
fn test_wikis_are_optional() {
    let document = parse(r#"{"schemaVersion":"2.0.0"}"#, MimeType::Json);
    assert_eq!(document.wikis().count(), 0);
    assert!(document.validate().is_ok());
    assert!(!serde_json::to_string(&document).expect("serialize document").contains("wikis"));
}
