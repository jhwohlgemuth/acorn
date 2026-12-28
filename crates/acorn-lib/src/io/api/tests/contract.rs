use super::transport::Transport;
use crate::io::api::ror;
use crate::io::api::{diagnostic, Authenticator, Configuration, Credential, Endpoint, Environment, NoFallback, Params, RemoteResource};
use crate::io::http::{HttpResponse, HttpResponseError};
use crate::util::constants::env::{ROR_API_TOKEN, ROR_SERVER_HOST};
use secrecy::ExposeSecret;
use serde_json::{json, Value};

fn endpoint() -> Endpoint {
    Endpoint::from_template("ror").unwrap()
}

#[test]
fn test_catalog_operations_have_the_keys_their_providers_require() {
    [
        ("citeas", "record", vec!["identifier"]),
        ("citeas", "status", vec![]),
        ("harbor::api", "artifact", vec!["project", "repository", "reference"]),
        ("harbor::api", "artifacts", vec!["project", "repository"]),
        ("harbor::api", "health", vec![]),
        ("orcid", "search", vec![]),
        ("orcid", "status", vec![]),
        ("raid::api", "record", vec!["identifier"]),
        ("raid::api", "record::create", vec![]),
        ("raid::api", "service-point", vec!["identifier"]),
        ("ror", "search", vec!["identifier"]),
        ("ror", "status", vec![]),
        ("spdx", "licenses", vec![]),
    ]
    .into_iter()
    .for_each(|(provider, operation, keys)| {
        let params = keys
            .into_iter()
            .fold(Params::new(), |params, key| params.with_required_template(key, "value"))
            .build();
        let resource = Endpoint::from_template(provider).unwrap().resource(operation, &params);
        assert!(resource.is_ok(), "{provider}::{operation}: {resource:?}");
    });
}
#[test]
fn test_configuration_comes_only_from_the_environment_it_is_given() {
    let environment = [(ROR_API_TOKEN, "fixture-token"), (ROR_SERVER_HOST, "ror.example")]
        .into_iter()
        .collect::<Environment>();
    let options = temp_env::with_vars(
        [(ROR_API_TOKEN, Some("process-token")), (ROR_SERVER_HOST, Some("process.example"))],
        || ror::Options::from_environment(&environment),
    );
    assert_eq!(options.domain, "ror.example");
    assert_eq!(ExposeSecret::expose_secret(&options.token), "fixture-token");
}
#[test]
fn test_configuration_uses_defaults_without_values() {
    let options = ror::Options::from_environment(&Environment::default());
    assert_eq!(options.domain, ror::Options::default().domain);
    assert!(ExposeSecret::expose_secret(&options.token).is_empty());
}
#[test]
fn test_credential_from_environment_keeps_the_matching_header() {
    let environment = [("FIRST", " "), ("SECOND", " fixture-token ")].into_iter().collect::<Environment>();
    let credential = Credential::from_environment(&environment, &[("FIRST", "FIRST-HEADER"), ("SECOND", "SECOND-HEADER")]).unwrap();
    assert_eq!(credential.header, "SECOND-HEADER");
    assert_eq!(ExposeSecret::expose_secret(&credential.token), "fixture-token");
}
#[test]
fn test_diagnostic_bounds_long_text() {
    assert_eq!(diagnostic(&"a".repeat(100_000)).chars().count(), 4096);
}
#[test]
fn test_diagnostic_masks_credentials_in_json() {
    let detail =
        diagnostic(&json!({"access_token": "hidden-1", "nested": [{"apiKey": "hidden-2", "Password": "hidden-3"}], "title": "Kept"}).to_string());
    assert!(!detail.contains("hidden"), "{detail}");
    assert!(detail.contains("Kept"));
}
#[test]
fn test_diagnostic_masks_credentials_in_text() {
    let detail = diagnostic("request failed: Authorization: Bearer hidden-token");
    assert!(!detail.contains("hidden-token"), "{detail}");
    assert!(detail.contains("request failed"));
}
#[test]
fn test_diagnostic_masks_credentials_in_truncated_json() {
    let detail = diagnostic(r#"{"message":"down","token":"hidden-token","trace":"cut o"#);
    assert!(!detail.contains("hidden-token"), "{detail}");
    assert!(detail.contains("down"));
}
#[test]
fn test_diagnostic_names_an_empty_body() {
    assert_eq!(diagnostic("  "), "no response detail");
}
#[test]
fn test_environment_debug_hides_values() {
    let environment = [("ACORN_TEST_NAME", "fixture-secret")].into_iter().collect::<Environment>();
    let text = format!("{environment:?}");
    assert!(text.contains("ACORN_TEST_NAME"));
    assert!(!text.contains("fixture-secret"));
}
#[test]
fn test_environment_uses_first_nonblank_value() {
    let environment = [("ONE", ""), ("TWO", " second "), ("THREE", "third")]
        .into_iter()
        .collect::<Environment>();
    assert_eq!(environment.first(&["MISSING", "ONE", "TWO", "THREE"]), Some("second"));
    assert_eq!(environment.first(&["ONE", "MISSING"]), None);
}
#[tokio::test]
async fn test_fetch_reports_status_without_credentials() {
    let transport = Transport::replying(503, r#"{"message":"down","token":"hidden-token"}"#);
    let why = endpoint().fetch::<Value, NoFallback>(&transport, "status", Vec::new()).await.unwrap_err();
    assert_eq!(why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code), Some(503));
    let text = format!("{why:?}");
    assert!(text.contains("down"));
    assert!(!text.contains("hidden-token"));
}
#[test]
fn test_handle_response_accepts_only_the_listed_statuses() {
    let respond = |status_code| {
        Ok(HttpResponse {
            body: br#"{"value":1}"#.to_vec(),
            headers: http::HeaderMap::new(),
            status_code,
        })
    };
    let accepts = |status| status == 404;
    assert!(endpoint().handle_response_or::<Value, NoFallback>(respond(404), accepts).is_ok());
    assert!(endpoint().handle_response_or::<Value, NoFallback>(respond(200), accepts).is_err());
}
#[tokio::test]
async fn test_send_stops_before_transport_when_the_request_cannot_be_built() {
    let transport = Transport::replying(200, "{}");
    let blank = Params::new().with_required_template("identifier", "  ").build();
    let unplaced = Params::new().with_required_template("unknown", "value").build();
    let missing_value = endpoint().fetch::<Value, NoFallback>(&transport, "search", blank).await.unwrap_err();
    let missing_key = endpoint().fetch::<Value, NoFallback>(&transport, "search", unplaced).await.unwrap_err();
    let missing_operation = endpoint()
        .fetch::<Value, NoFallback>(&transport, "missing", Vec::new())
        .await
        .unwrap_err();
    assert!(missing_value.to_string().contains("requires a value for 'identifier'"));
    assert!(missing_key.to_string().contains("no 'unknown' placeholder"));
    assert!(missing_operation.to_string().contains("'missing' not found"));
    assert!(transport.requests().is_empty());
}
