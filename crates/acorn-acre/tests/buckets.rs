#![allow(clippy::expect_used, clippy::unwrap_used)]
//! Integration tests for ACRE bucket, folder and whitelist values
use acorn_acre::{Bucket, BucketReference, BucketSource, Folder, WhitelistLookup};
use acorn_core::{OneOrMany, Repository};
use acorn_schema::bucket::BucketSourceKind;

#[test]
fn test_bucket_detailed_aliases_normalize_and_serialize_to_source() {
    let repository = r#"{"provider":"git","location":"file:./science"}"#;
    let legacy: Bucket = serde_json::from_str(&format!(r#"{{"repository":{repository}}}"#)).unwrap();
    let code_repository: Bucket = serde_json::from_str(&format!(r#"{{"codeRepository":{repository}}}"#)).unwrap();
    let canonical: Bucket = serde_json::from_str(&format!(r#"{{"source":{repository}}}"#)).unwrap();
    assert_eq!(legacy, canonical);
    assert_eq!(code_repository, canonical);
    assert_eq!(
        serde_json::to_value(&legacy).unwrap(),
        serde_json::json!({"source": {"provider": "git", "location": "file:./science"}})
    );
}
#[test]
fn test_bucket_reference_parses_identifier_and_index() {
    assert_eq!(serde_json::from_str::<BucketReference>("0").unwrap(), BucketReference::Index(0));
    assert_eq!(
        serde_json::from_str::<BucketReference>(r#""nssd""#).unwrap(),
        BucketReference::Identifier("nssd".to_string())
    );
}
#[test]
fn test_bucket_reference_resolves_by_index_and_unique_name() {
    let names = [Some("alpha"), Some("beta"), Some("beta"), None].map(|name| name.map(str::to_string));
    let name = Option::<String>::as_deref;
    assert_eq!(BucketReference::Index(1).resolve(&names, name).unwrap().as_deref(), Some("beta"));
    assert_eq!(
        BucketReference::Identifier("alpha".to_string()).resolve(&names, name).unwrap().as_deref(),
        Some("alpha")
    );
    assert_eq!(
        BucketReference::Index(9).resolve(&names, name).unwrap_err().message(),
        "Bucket index 9 does not resolve"
    );
    assert_eq!(
        BucketReference::Identifier("beta".to_string())
            .resolve(&names, name)
            .unwrap_err()
            .message(),
        "Bucket name 'beta' does not resolve uniquely"
    );
    assert!(BucketReference::Identifier("gamma".to_string()).resolve(&names, name).is_err());
}
#[test]
fn test_bucket_rejects_unknown_detailed_attributes() {
    assert!(serde_json::from_str::<Bucket>(r#"{"source":"./science","descripton":"typo"}"#).is_err());
    assert!(serde_json::from_str::<Bucket>(r#"{"source":"./science","description":"ok"}"#).is_ok());
}
#[test]
fn test_bucket_shorthand_classification_is_exact_and_fallible() {
    let local = Bucket::try_from("../science").unwrap();
    let drive = Bucket::try_from(r"C:\research\science").unwrap();
    let file = Bucket::try_from("file:///srv/science").unwrap();
    let github = Bucket::try_from("https://www.github.com/acme/science").unwrap();
    let lookalike = Bucket::try_from("https://github.com.example/acme/science").unwrap();
    assert!(BucketSource::try_from("https://github.com/acme/science")
        .unwrap()
        .repository()
        .is_git_hub());
    assert!(matches!(local.source, BucketSource::Repository(Repository::Git { .. })));
    assert!(matches!(drive.source, BucketSource::Repository(Repository::Git { .. })));
    assert!(matches!(file.source, BucketSource::Repository(Repository::Git { .. })));
    assert!(matches!(github.source, BucketSource::Repository(Repository::GitHub { .. })));
    assert!(matches!(lookalike.source, BucketSource::Repository(Repository::GitLab { id: None, .. })));
    [
        "",
        " https://github.com/acme/science",
        "http://github.com/acme/science",
        "ssh://git@github.com/acme/science",
        "https://user:secret@github.com/acme/science",
        "https://",
        "oci://registry.example/acme/science:latest",
    ]
    .into_iter()
    .for_each(|value| assert!(Bucket::try_from(value).is_err(), "{value} should be rejected"));
    let message = Bucket::try_from("https://user:secret@github.com/acme/science").unwrap_err().to_string();
    assert!(!message.contains("secret"));
    assert!(message.starts_with("Invalid bucket source '"));
}
#[test]
fn test_bucket_source_identity_and_project() {
    let source = BucketSource::try_from("https://code.example.org/group/project").unwrap();
    let identity = source.identity();
    assert_eq!(identity.kind(), BucketSourceKind::from(source.repository().clone()));
    assert_eq!(identity.locator(), "https://code.example.org/group/project");
    assert_eq!(source.project(), source.repository().project_path());
    assert!(!source.is_local());
    assert!(BucketSource::try_from("./science").unwrap().is_local());
}
#[test]
fn test_bucket_string_rejected_through_serde() {
    let error = serde_json::from_str::<Bucket>(r#""https://user:secret@github.com/acme/science""#).unwrap_err();
    assert!(error.to_string().contains("embedded URL credentials are unsupported"));
    assert!(!error.to_string().contains("secret@"));
}
#[test]
fn test_folder_rejects_unknown_detailed_attributes() {
    assert!(serde_json::from_str::<Folder>(r#"{"id":"projects","pth":"custom/index.json"}"#).is_err());
    assert!(serde_json::from_str::<Folder>(r#"{"id":"projects","path":"custom/index.json"}"#).is_ok());
}
#[test]
fn test_folder_shorthand_selection_and_default_path() {
    let short: Folder = serde_json::from_str(r#""projects""#).unwrap();
    let detailed: Folder = serde_json::from_str(r#"{"id":"projects","aliases":["Projects","work"],"bucket":0,"path":"p/index.json"}"#).unwrap();
    assert_eq!(short.id, "projects");
    assert_eq!(short.path_or_default(), "projects/index.json");
    assert_eq!(detailed.path_or_default(), "p/index.json");
    assert_eq!(detailed.bucket, Some(BucketReference::Index(0)));
    assert!(detailed.selects("projects"));
    assert!(detailed.selects("work"));
    assert!(!detailed.selects("Work"));
    assert!(!short.selects("work"));
}
#[test]
fn test_whitelist_lookup_round_trips_one_or_many() {
    let lookup: WhitelistLookup = serde_json::from_str(r#"{"buckets":["a","b"],"models":"https://example.org/whitelist.json"}"#).unwrap();
    assert_eq!(lookup.models, Some(OneOrMany::One("https://example.org/whitelist.json".to_string())));
    assert_eq!(serde_json::to_value(WhitelistLookup::init().build()).unwrap(), serde_json::json!({}));
}
