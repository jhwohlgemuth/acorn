//! Integration tests for portable ACRE endpoint declarations.
use acorn_acre::{Endpoint, HttpMethod, Resource};
use acorn_core::Scheme;
use acorn_schema::agent::AuthenticationScheme;

#[test]
fn test_authentication_ignores_and_never_serializes_a_token() {
    let endpoint: Endpoint = serde_json::from_str(
        r#"{"name": "api", "domain": "example.org", "authentication": {"scheme": "Bearer", "token": "literal"}, "resources": []}"#,
    )
    .expect("endpoint with authentication");
    assert!(matches!(
        endpoint.authentication.as_ref().map(|authentication| &authentication.scheme),
        Some(AuthenticationScheme::Bearer)
    ));
    let serialized = serde_json::to_string(&endpoint).expect("serialize endpoint");
    assert!(!serialized.contains("literal"), "{serialized}");
}
#[test]
fn test_endpoint_defaults_and_omits_absent_values() {
    let endpoint: Endpoint = serde_json::from_str(
        r#"{"name": "orcid", "domain": "orcid.org", "root": "v3.0", "resources": {"name": "status", "template": "{{ base }}/pubStatus"}}"#,
    )
    .expect("endpoint with one resource");
    let resource = endpoint.resources.first().expect("resource");
    assert_eq!(resource.method, HttpMethod::Get);
    assert!(endpoint.scheme.is_none());
    let serialized = serde_json::to_value(&endpoint).expect("serialize endpoint");
    ["scheme", "port", "authentication"]
        .into_iter()
        .for_each(|key| assert!(serialized.get(key).is_none(), "{key} serialized"));
    assert_eq!(serialized.get("root").and_then(serde_json::Value::as_str), Some("v3.0"));
}
#[test]
fn test_endpoint_requires_name_domain_and_resources() {
    [
        r#"{"domain": "example.org", "resources": []}"#,
        r#"{"name": "api", "resources": []}"#,
        r#"{"name": "api", "domain": "example.org"}"#,
    ]
    .into_iter()
    .for_each(|json| assert!(serde_json::from_str::<Endpoint>(json).is_err(), "accepted {json}"));
}
#[test]
fn test_endpoint_scheme_and_port_round_trip() {
    let endpoint: Endpoint = serde_json::from_str(r#"{"name": "local", "domain": "localhost", "scheme": "http", "port": 11434, "resources": []}"#)
        .expect("local endpoint");
    assert_eq!(endpoint.scheme, Some(Scheme::HTTP));
    assert_eq!(endpoint.port, Some(11434));
    let round_trip: Endpoint = serde_json::from_value(serde_json::to_value(&endpoint).expect("serialize")).expect("parse round trip");
    assert_eq!(round_trip.scheme, Some(Scheme::HTTP));
    assert_eq!(round_trip.port, Some(11434));
}
#[test]
fn test_resource_methods_are_lowercase() {
    let resource: Resource = serde_json::from_str(r#"{"name": "create", "method": "post", "template": "/items"}"#).expect("post resource");
    assert_eq!(resource.method, HttpMethod::Post);
    assert!(serde_json::from_str::<Resource>(r#"{"name": "create", "method": "POST", "template": "/items"}"#).is_err());
}
