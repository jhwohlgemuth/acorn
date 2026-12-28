use super::transport::Transport;
use crate::io::api::raid::{create_record, create_record_with, record_with, service_point_with, Extension, Options};
use crate::io::api::{Configuration, Secret};
use crate::io::http::{HttpMethod, HttpResponseError};
use crate::test::utils::fixture_path;
use acorn_schema::pid::raid::{Metadata, Title};
use serde_json::{json, Value};
use std::env::var;
use std::fs::read_to_string;

const SANDBOX: &str = "api.demo.raid.org.au";

fn fixture(name: &str) -> String {
    read_to_string(fixture_path("raid").join(name)).unwrap()
}
fn metadata(name: &str) -> Metadata {
    serde_json::from_str(&fixture(name)).unwrap()
}
/// Record a caller could submit: valid, and without the values RAiD assigns
fn new_record() -> Metadata {
    let source = metadata("response_02.json");
    let title = source
        .title
        .map(|titles| titles.into_iter().map(|title| Title { end_date: None, ..title }).collect());
    Metadata {
        identifier: None,
        metadata: None,
        title,
        ..source
    }
}
fn options() -> Options {
    Options::with_token(Secret::from("fixture-raid-token")).domain("raid.example").build()
}
fn status(why: &color_eyre::eyre::Report) -> Option<u16> {
    why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code)
}
fn with_metadata(metadata: Metadata, options: Options) -> Options {
    Options {
        extension: Extension::init().metadata(metadata).build(),
        ..options
    }
}

#[tokio::test]
async fn test_create_record_rejects_invalid_metadata_without_a_request() {
    let transport = Transport::replying(200, fixture("success.json"));
    let invalid = metadata("mint_with_errors.json");
    let why = create_record_with(&with_metadata(invalid, options()), &transport).await.unwrap_err();
    assert!(why.to_string().contains("RAiD metadata is not valid"), "{why}");
    assert!(create_record_with(&options(), &transport).await.is_err());
    assert!(transport.requests().is_empty());
}
#[tokio::test]
async fn test_create_record_reports_field_errors() {
    let transport = Transport::replying(400, fixture("errors.json"));
    let why = create_record_with(&with_metadata(new_record(), options()), &transport).await.unwrap_err();
    assert_eq!(status(&why), Some(400));
    assert!(why.to_string().contains("access.statement.language.schemaUri"), "{why}");
}
#[tokio::test]
async fn test_create_record_sends_metadata_as_json() {
    let transport = Transport::replying(201, fixture("response_02.json"));
    let source = new_record();
    let expected = serde_json::to_value(&source).unwrap();
    let created = create_record_with(&with_metadata(source, options()), &transport).await.unwrap();
    let requests = transport.requests();
    let body: Value = serde_json::from_slice(requests[0].body.as_deref().unwrap()).unwrap();
    assert_eq!(requests.len(), 1);
    assert!(matches!(requests[0].method, HttpMethod::Post));
    assert_eq!(requests[0].url, "https://raid.example/raid/");
    assert_eq!(requests[0].headers.get("content-type").unwrap(), "application/json");
    assert_eq!(requests[0].headers.get("authorization").unwrap(), "Bearer fixture-raid-token");
    assert_eq!(body, expected);
    assert!(created.identifier.is_some());
}
/// Creates a real record, so the host is fixed to the RAiD demo service whatever the environment says.
#[tokio::test]
#[ignore = "Writes to the RAiD demo service and requires ACORN_TEST_RAID_SANDBOX_TOKEN"]
async fn test_create_record_sandbox() {
    let token = var("ACORN_TEST_RAID_SANDBOX_TOKEN").unwrap();
    let options = Options::with_token(Secret::from(token)).domain(SANDBOX).build();
    let created = create_record(&with_metadata(new_record(), options)).await;
    assert!(created.is_ok(), "{created:?}");
}
#[tokio::test]
async fn test_record_requires_a_token_before_any_request() {
    let transport = Transport::replying(200, "[]");
    let options = Options::with_token(Secret::from("  ")).domain("raid.example").build();
    assert!(record_with(&options, &transport).await.is_err());
    assert!(transport.requests().is_empty());
}
#[tokio::test]
async fn test_record_reads_a_list_or_one_identifier() {
    let one = fixture("success.json");
    let list = Transport::replying(200, format!("[{one},{one}]"));
    let single = Transport::replying(200, one);
    let identified = options().with_identifier("10.83962/f2a7645d");
    assert_eq!(record_with(&options(), &list).await.unwrap().len(), 2);
    assert_eq!(record_with(&identified, &single).await.unwrap().len(), 1);
    assert_eq!(list.requests()[0].url, "https://raid.example/raid/");
    assert_eq!(single.requests()[0].url, "https://raid.example/raid/10.83962/f2a7645d");
}
#[tokio::test]
async fn test_record_reports_provider_status_without_the_token() {
    let identified = options().with_identifier("10.83962/f2a7645d");
    let unauthorized = record_with(&options(), &Transport::replying(401, r#"{"token":"fixture-raid-token"}"#))
        .await
        .unwrap_err();
    let missing = record_with(&identified, &Transport::replying(404, "")).await.unwrap_err();
    assert_eq!(status(&unauthorized), Some(401));
    assert!(!format!("{unauthorized:?}").contains("fixture-raid-token"));
    assert_eq!(status(&missing), Some(404));
    assert!(record_with(&options(), &Transport::failing()).await.is_err());
}
#[tokio::test]
async fn test_service_point_reads_a_list_or_one_identifier() {
    let one = json!({
        "id": 20_000_033,
        "name": "Oak Ridge National Laboratory",
        "identifierOwner": "https://ror.org/01qz5mb56",
        "repositoryId": "ATHH.AZKTIF",
        "prefix": "10.83962",
        "groupId": "212777f8-ecfe-43a6-a809-e6a551d393e3",
        "techEmail": "tech@example.org",
        "adminEmail": "admin@example.org",
        "enabled": true,
        "appWritesEnabled": true
    });
    let single = Transport::replying(200, one.to_string());
    let list = Transport::replying(200, json!([one]).to_string());
    let found = service_point_with(&options().with_identifier("20000033"), &single).await.unwrap();
    assert_eq!(found[0].identifier, 20_000_033);
    assert_eq!(single.requests()[0].url, "https://raid.example/service-point/20000033");
    assert_eq!(service_point_with(&options(), &list).await.unwrap().len(), 1);
}
