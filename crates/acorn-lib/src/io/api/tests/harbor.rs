use super::transport::Transport;
use crate::io::api::harbor::{artifact, artifact_with, artifacts_with, endpoint, health_with, params, HarborError, Options};
use crate::io::api::{render, Environment, IntoHeaders, RemoteResource};
use crate::io::config::{RegistryKind, RegistryProfile};
use crate::param;
use crate::test::server::TestServer;
use axum::http::StatusCode;
use axum::routing::any;
use axum::Router;
use urlencoding::encode;

fn error(why: &color_eyre::eyre::Report) -> &HarborError {
    why.downcast_ref::<HarborError>().unwrap()
}
fn profile() -> RegistryProfile {
    RegistryProfile {
        kind: RegistryKind::Harbor,
        endpoint: "http://127.0.0.1:5000".to_string(),
        plain_http: true,
        ..Default::default()
    }
}

#[tokio::test]
async fn test_artifact_classifies_error_statuses() {
    let (profile, environment) = (profile(), Environment::default());
    let options = Options::from_repository(&profile, "ai/model", &environment).unwrap().with_reference("v1");
    let failure = |status, body: &str| {
        let transport = Transport::replying(status, body);
        let options = &options;
        async move { artifact_with(options, &transport).await.unwrap_err() }
    };
    assert!(matches!(error(&failure(401, "").await), HarborError::Authentication));
    assert!(matches!(error(&failure(403, "").await), HarborError::Forbidden));
    assert!(matches!(error(&failure(404, "").await), HarborError::NotFound));
    assert!(matches!(error(&failure(429, "").await), HarborError::RateLimited));
    let unexpected = failure(500, r#"{"token":"hidden-token"}"#).await;
    assert!(matches!(error(&unexpected), HarborError::Request(_)));
    assert!(!format!("{unexpected:?}").contains("hidden-token"));
}
/// Uses the real HTTP service, which retries a rejected credential without authentication
#[tokio::test]
async fn test_artifact_classifies_rejected_credentials() {
    let environment = [("ACORN_TEST_HARBOR_SECRET", "expired")].into_iter().collect::<Environment>();
    let classify = |status: StatusCode| {
        let environment = &environment;
        async move {
            let router = Router::new().fallback(any(move || async move { status }));
            let server = TestServer::start(router).await.unwrap();
            let profile = RegistryProfile {
                credential_env: Some("ACORN_TEST_HARBOR_SECRET".to_string()),
                endpoint: server.base_url.clone(),
                ..profile()
            };
            let options = Options::from_repository(&profile, "ai/model", environment).unwrap().with_reference("v1");
            let why = artifact(&options).await.unwrap_err();
            server.stop().await.unwrap();
            why
        }
    };
    assert!(matches!(error(&classify(StatusCode::UNAUTHORIZED).await), HarborError::Authentication));
    assert!(matches!(error(&classify(StatusCode::FORBIDDEN).await), HarborError::Forbidden));
}
#[tokio::test]
async fn test_artifact_requires_a_reference_before_any_request() {
    let (profile, environment, transport) = (profile(), Environment::default(), Transport::replying(200, "{}"));
    let options = Options::from_repository(&profile, "ai/model", &environment).unwrap();
    assert!(artifact_with(&options, &transport).await.is_err());
    assert!(artifact_with(&options.with_reference(""), &transport).await.is_err());
    assert!(transport.requests().is_empty());
}
#[tokio::test]
async fn test_artifacts_stop_at_a_short_page() {
    let (profile, environment, transport) = (profile(), Environment::default(), Transport::replying(200, "[]"));
    let options = Options::from_repository(&profile, "ai/models/qwen", &environment).unwrap();
    assert!(artifacts_with(&options, &transport).await.unwrap().is_empty());
    let requests = transport.requests();
    assert_eq!(requests.len(), 1);
    assert!(requests[0].url.contains("/projects/ai/repositories/models%2Fqwen/artifacts?"));
    assert!(requests[0].url.contains("page=1"));
}
#[tokio::test]
async fn test_health_requires_a_healthy_response() {
    let (profile, environment) = (profile(), Environment::default());
    let healthy = r#"{"status":"healthy","components":[]}"#;
    let check = |transport: Transport| {
        let (profile, environment) = (&profile, &environment);
        async move { health_with(profile, environment, &transport).await.is_ok() }
    };
    assert!(check(Transport::replying(200, healthy)).await);
    assert!(!check(Transport::replying(200, r#"{"status":"unhealthy"}"#)).await);
    assert!(!check(Transport::replying(500, healthy)).await);
    assert!(!check(Transport::replying(200, "not json")).await);
    assert!(!check(Transport::failing()).await);
}
#[test]
fn test_missing_credential_names_the_variable() {
    let profile = RegistryProfile {
        credential_env: Some("ACORN_TEST_HARBOR_SECRET".to_string()),
        ..profile()
    };
    let why = params(&profile, &Environment::default(), Vec::new()).unwrap_err();
    assert!(why.to_string().contains("ACORN_TEST_HARBOR_SECRET"));
}
#[test]
fn test_rejects_repository_without_project() {
    assert!(Options::from_repository(&profile(), "qwen", &Environment::default()).is_err());
}
#[test]
fn test_renders_artifact_requests_with_shared_api_resources() {
    let endpoint = endpoint(&profile()).unwrap();
    let params = vec![
        param!(TemplateValue, "project", "ai"),
        param!(TemplateValue, "repository", "models%2Fqwen"),
        param!(TemplateValue, "reference", "v1"),
    ];
    let context = endpoint.context(Some(params));
    let request = endpoint
        .resources
        .iter()
        .find(|resource| resource.name == "artifact")
        .map(|resource| render(&resource.template, &context));
    assert_eq!(
        request.as_deref(),
        Some("http://127.0.0.1:5000/api/v2.0/projects/ai/repositories/models%2Fqwen/artifacts/v1")
    );
}
#[test]
fn test_splits_nested_repository_and_encodes_path_segments() {
    let (profile, environment) = (profile(), Environment::default());
    let options = Options::from_repository(&profile, "ai/models/qwen", &environment).unwrap();
    assert_eq!(options.project, "ai");
    assert_eq!(encode(options.repository), "models%2Fqwen");
    assert_eq!(encode("sha256:abc"), "sha256%3Aabc");
}
#[test]
fn test_uses_basic_auth_when_profile_has_a_username() {
    let environment = [("ACORN_TEST_HARBOR_SECRET", "secret")].into_iter().collect::<Environment>();
    let profile = RegistryProfile {
        credential_env: Some("ACORN_TEST_HARBOR_SECRET".to_string()),
        username: Some("robot".to_string()),
        ..profile()
    };
    let headers = params(&profile, &environment, Vec::new()).unwrap().into_headers();
    assert_eq!(
        headers.get("authorization").and_then(|value| value.to_str().ok()),
        Some("Basic cm9ib3Q6c2VjcmV0")
    );
}
