//! Citation and identifier registries: configured host, health and failure handling
use super::transport::Transport;
use crate::io::api::{citeas, orcid, ror, Configuration, Params};
use crate::io::http::HttpResponseError;
use crate::test::utils::fixture_path;
use std::fs::read_to_string;

const CITEAS_STATUS: &str = r#"{"documentation_url":"https://citeas.org/api","msg":"Don't panic","version":"0.1"}"#;
const ORCID_STATUS: &str = r#"{"tomcatUp":true,"dbConnectionOk":true,"readOnlyDbConnectionOk":true,"overallOk":true}"#;

#[tokio::test]
async fn test_citeas_health_requires_a_healthy_response() {
    assert!(citeas::is_healthy_with(&citeas::Options::default(), &Transport::replying(200, CITEAS_STATUS)).await);
    assert!(
        !citeas::is_healthy_with(
            &citeas::Options::default(),
            &Transport::replying(200, CITEAS_STATUS.replace("Don't panic", "Degraded"))
        )
        .await
    );
    assert!(!citeas::is_healthy_with(&citeas::Options::default(), &Transport::replying(500, CITEAS_STATUS)).await);
    assert!(!citeas::is_healthy_with(&citeas::Options::default(), &Transport::replying(200, "not json")).await);
    assert!(!citeas::is_healthy_with(&citeas::Options::default(), &Transport::failing()).await);
}
#[tokio::test]
async fn test_citeas_search_uses_the_configured_host() {
    let transport = Transport::replying(404, "missing");
    let params = Params::new().with_template("identifier", Some("10.1000/one")).build();
    let options = citeas::Options::default().with_domain("citeas.example").with_params(params);
    let why = citeas::search_with(&options, &transport).await.unwrap_err();
    assert_eq!(why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code), Some(404));
    assert!(transport.requests()[0].url.starts_with("https://citeas.example/product/10.1000/one"));
}
#[tokio::test]
async fn test_orcid_health_requires_a_healthy_response() {
    assert!(orcid::is_healthy_with(&orcid::Options::default(), &Transport::replying(200, ORCID_STATUS)).await);
    assert!(
        !orcid::is_healthy_with(
            &orcid::Options::default(),
            &Transport::replying(200, ORCID_STATUS.replace(r#""overallOk":true"#, r#""overallOk":false"#))
        )
        .await
    );
    assert!(!orcid::is_healthy_with(&orcid::Options::default(), &Transport::replying(503, ORCID_STATUS)).await);
    assert!(!orcid::is_healthy_with(&orcid::Options::default(), &Transport::replying(200, "{}")).await);
    assert!(!orcid::is_healthy_with(&orcid::Options::default(), &Transport::failing()).await);
}
#[tokio::test]
async fn test_orcid_search_reports_error_status() {
    let why = orcid::search_with(&orcid::Options::default(), &Transport::replying(429, "slow down"))
        .await
        .unwrap_err();
    assert_eq!(why.downcast_ref::<HttpResponseError>().map(HttpResponseError::status_code), Some(429));
    assert!(why.to_string().contains("HTTP 429: slow down"), "{why}");
}
#[tokio::test]
async fn test_ror_health_requires_a_healthy_response() {
    assert!(ror::is_healthy_with(&ror::Options::default(), &Transport::replying(200, "OK")).await);
    assert!(!ror::is_healthy_with(&ror::Options::default(), &Transport::replying(200, "DEGRADED")).await);
    assert!(!ror::is_healthy_with(&ror::Options::default(), &Transport::replying(500, "OK")).await);
    assert!(!ror::is_healthy_with(&ror::Options::default(), &Transport::failing()).await);
}
#[tokio::test]
async fn test_ror_record_rejects_invalid_identifiers_without_a_request() {
    let transport = Transport::replying(200, "{}");
    let blank = ror::record_with(&ror::Options::default(), &transport).await;
    let invalid = ror::record_with(&ror::Options::default().with_identifier("nonsense"), &transport).await;
    assert!(blank.is_err());
    assert!(invalid.is_err());
    assert!(transport.requests().is_empty());
}
#[tokio::test]
async fn test_ror_record_uses_the_configured_host() {
    let transport = Transport::replying(200, read_to_string(fixture_path("response_ror_ornl.json")).unwrap());
    let options = ror::Options::default().with_domain("ror.example").with_identifier("01qz5mb56");
    let _ = ror::record_with(&options, &transport).await;
    assert_eq!(transport.requests()[0].url, "https://ror.example/v2/organizations/01qz5mb56");
}
#[tokio::test]
async fn test_ror_search_reads_places_without_a_region() {
    let fixture = read_to_string(fixture_path("response_ror_ornl.json")).unwrap();
    let mut body = serde_json::from_str::<serde_json::Value>(&fixture).unwrap();
    for field in ["country_subdivision_code", "country_subdivision_name"] {
        body["items"][0]["locations"][0]["geonames_details"][field] = serde_json::Value::Null;
    }
    let found = ror::search_with(&ror::Options::default(), &Transport::replying(200, body.to_string()))
        .await
        .unwrap();
    assert_eq!(found.items[0].locations[0].details.country_subdivision_code, None);
}
#[tokio::test]
async fn test_status_uses_the_configured_host() {
    let transport = Transport::replying(200, "{}");
    let _ = citeas::status_with(&citeas::Options::default().with_domain("citeas.example"), &transport).await;
    let _ = orcid::status_with(&orcid::Options::default().with_domain("orcid.example"), &transport).await;
    let _ = ror::status_with(&ror::Options::default().with_domain("ror.example"), &transport).await;
    let urls = transport.requests().into_iter().map(|request| request.url).collect::<Vec<_>>();
    assert!(urls[0].starts_with("https://citeas.example/"));
    assert_eq!(urls[1], "https://orcid.example/v3.0/pubStatus");
    assert_eq!(urls[2], "https://ror.example/v2/heartbeat");
}
