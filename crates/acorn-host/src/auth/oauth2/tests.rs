use super::*;
use crate::auth::tests::{
    device::{response, FakeHttp},
    identity::{signed_token, PRIVATE_KEY},
};
use crate::auth::{config::Resource, entra::Cloud};
use openidconnect::{core::CoreRsaPrivateSigningKey, PrivateSigningKey};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum CallbackExpectation {
    Denied,
    Error,
    Ok,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CallbackCase {
    expected: CallbackExpectation,
    name: String,
    target: String,
}
fn profile(cloud: Cloud, tenant: &str, audience: &str) -> (Profile, TokenRequest) {
    let resource = Resource::try_new(audience, ["Files.Read".to_string()]).expect("test resource should be valid");
    let profile = Profile::try_new(
        cloud,
        "00000000-0000-0000-0000-000000000002".to_string(),
        GrantFlow::Browser,
        Persistence::Preferred,
        tenant.to_string(),
        vec![resource.clone()],
    )
    .expect("test profile should be valid");
    let request = TokenRequest { account: None, resource };
    (profile, request)
}
#[tokio::test]
async fn test_browser_builds_exact_loopback_pkce_requests_for_supported_clouds() {
    let cases = [
        profile(Cloud::Public, "00000000-0000-0000-0000-000000000001", "https://graph.microsoft.com"),
        profile(Cloud::GccHigh, "00000000-0000-0000-0000-000000000003", "https://graph.microsoft.us"),
    ];
    for (profile, request) in cases {
        let pending = BrowserAuthorization
            .prepare(&profile, &request)
            .await
            .expect("browser request should prepare");
        let challenge = pending.challenge();
        let authorization = Url::parse(challenge.authorization_url()).expect("authorization URL should be valid");
        let redirect = Url::parse(challenge.redirect_uri()).expect("redirect URL should be valid");
        let query: Vec<(String, String)> = authorization
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        assert_eq!(authorization.host_str(), profile.authority().host_str());
        assert_eq!(authorization.path(), format!("/{}/oauth2/v2.0/authorize", profile.tenant_id()));
        assert_eq!(redirect.host_str(), Some("127.0.0.1"));
        assert_eq!(redirect.path(), CALLBACK_PATH);
        assert!(single_query_value(&query, "state").expect("state query should parse").is_some());
        assert_eq!(
            single_query_value(&query, "code_challenge_method").expect("challenge method query should parse"),
            Some("S256".to_string())
        );
        assert!(single_query_value(&query, "nonce").expect("nonce query should parse").is_some());
        assert!(single_query_value(&query, "scope")
            .expect("scope query should parse")
            .is_some_and(|value| value.contains(&format!("{}Files.Read", request.resource.audience()))
                && value.contains("openid")
                && value.contains("offline_access")));
        assert!(!format!("{pending:?}").contains("state="));
    }
}
#[tokio::test]
async fn test_browser_exchanges_and_refreshes_verified_grants() {
    for (profile, request) in [
        profile(Cloud::Public, "00000000-0000-0000-0000-000000000001", "https://graph.microsoft.com"),
        profile(Cloud::GccHigh, "00000000-0000-0000-0000-000000000003", "https://graph.microsoft.us"),
    ] {
        let pending = BrowserAuthorization.prepare(&profile, &request).await.expect("browser challenge");
        let issuer = IssuerUrl::new(profile.issuer().to_string()).expect("issuer");
        let token = |nonce| {
            let (id, _) = signed_token(&issuer, profile.client_id(), chrono::Duration::minutes(5), nonce);
            response(
                200,
                &serde_json::json!({
                    "access_token":"synthetic-access", "refresh_token":"synthetic-refresh", "token_type":"Bearer",
                    "scope": format!("{}Files.Read openid", request.resource.audience()), "id_token":id
                })
                .to_string(),
            )
        };
        let signing = CoreRsaPrivateSigningKey::from_pem(PRIVATE_KEY, None).expect("synthetic key");
        let keys = CoreJsonWebKeySet::new(vec![signing.as_verification_key()]);
        let jwks = serde_json::to_string(&keys).expect("keys");
        let metadata = serde_json::json!({
            "issuer":issuer.as_str(), "authorization_endpoint":authorization_endpoint(&profile).expect("endpoint").as_str(),
            "jwks_uri":profile.authority().join("keys").expect("keys endpoint").as_str(),
            "response_types_supported":["code"], "subject_types_supported":["public"], "id_token_signing_alg_values_supported":["RS256"]
        })
        .to_string();
        let http = FakeHttp::new([
            token(Some(pending.nonce.secret())),
            response(200, &metadata),
            response(200, &jwks),
            token(None),
            response(200, &metadata),
            response(200, &jwks),
        ]);
        let mut stream = TcpStream::connect(pending.listener.local_addr().expect("listener"))
            .await
            .expect("callback connection");
        let line = format!("GET {CALLBACK_PATH}?code=synthetic&state={} HTTP/1.1\r\n\r\n", pending.state.secret());
        stream.write_all(line.as_bytes()).await.expect("callback");
        let (sender, mut cancel) = watch::channel(false);
        let grant = BrowserAuthorization
            .complete_with(pending, &mut cancel, &http)
            .await
            .expect("verified grant");
        assert_eq!(grant.grant().account.issuer(), issuer.as_str());
        assert_eq!(grant.grant().access_token.expose_secret(), "synthetic-access");
        assert!(!format!("{grant:?}").contains("synthetic-"));
        let (_, refresh) = grant.into_parts();
        let refresh = refresh.expect("refresh material");
        let renewed = BrowserAuthorization
            .refresh_with(&profile, &request, &refresh, &mut cancel, &http)
            .await
            .expect("refresh");
        assert_eq!(renewed.grant().scopes, ["Files.Read"]);
        assert_eq!(renewed.grant().audience, request.resource.audience().as_str());
        sender.send(true).expect("signal");
        let result = BrowserAuthorization.refresh_with(&profile, &request, &refresh, &mut cancel, &http).await;
        assert!(matches!(result, Err(AuthError::Cancelled)));
        assert_eq!(http.calls(), 6);
    }
}
#[test]
fn test_callback_fixtures_validate_state_errors_and_duplicates() {
    let cases: Vec<CallbackCase> = serde_json::from_str(include_str!("../../../../../tests/fixtures/oauth2/browser/callbacks.json"))
        .expect("browser callback fixture should parse");
    let redirect = Url::parse("http://127.0.0.1:43123/oauth/callback").expect("test redirect should be valid");
    let state = CsrfToken::new("expected-state".to_string());
    for case in cases {
        let result = parse_callback(&case.target, &redirect, &state);
        match case.expected {
            | CallbackExpectation::Denied => assert!(matches!(result, Err(AuthError::Denied)), "{}", case.name),
            | CallbackExpectation::Error => assert!(matches!(result, Err(AuthError::Provider(_))), "{}", case.name),
            | CallbackExpectation::Ok => assert_eq!(result.expect("callback should pass").secret(), "accepted-code", "{}", case.name),
        }
    }
}
#[test]
fn test_interaction_precedes_browser_setup_and_noninteractive_fails() {
    let (profile, request) = profile(Cloud::Public, "00000000-0000-0000-0000-000000000001", "https://graph.microsoft.com");
    let interaction = BrowserAuthorization::interaction("fixture", &profile, &request).expect("interaction should validate");
    assert_eq!(interaction.flow, GrantFlow::Browser);
    assert_eq!(interaction.resource, request.resource);
    assert!(matches!(
        BrowserAuthorization.noninteractive(&profile, &request),
        Err(AuthError::InteractionRequired)
    ));
    assert!(BrowserAuthorization::interaction("", &profile, &request).is_err());
}
#[tokio::test]
async fn test_pending_callback_cancellation_is_prompt_and_redacted() {
    let (profile, request) = profile(Cloud::Public, "00000000-0000-0000-0000-000000000001", "https://graph.microsoft.com");
    let pending = BrowserAuthorization
        .prepare(&profile, &request)
        .await
        .expect("browser request should prepare");
    let (sender, mut receiver) = watch::channel(false);
    sender.send(true).expect("cancellation receiver should remain live");
    let result = wait_for_callback(pending.listener, &pending.redirect_uri, &pending.state, pending.deadline, &mut receiver).await;
    assert!(matches!(result, Err(AuthError::Cancelled)));
}
#[tokio::test]
async fn test_pending_callback_idle_connection_expires() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind callback listener");
    let address = listener.local_addr().expect("read callback address");
    let redirect = Url::parse(&format!("http://{address}{CALLBACK_PATH}")).expect("test redirect should be valid");
    let state = CsrfToken::new("expected-state".to_string());
    let (_sender, mut receiver) = watch::channel(false);
    let connection = TcpStream::connect(address);
    let callback = wait_for_callback(listener, &redirect, &state, Instant::now() + Duration::from_millis(50), &mut receiver);
    let (connected, result) = tokio::join!(connection, callback);
    assert!(connected.is_ok());
    assert!(matches!(result, Err(AuthError::Expired)));
}
#[tokio::test]
async fn test_pending_callback_skips_stray_requests_before_the_redirect() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await.expect("bind callback listener");
    let address = listener.local_addr().expect("read callback address");
    let redirect = Url::parse(&format!("http://{address}{CALLBACK_PATH}")).expect("test redirect should be valid");
    let state = CsrfToken::new("expected-state".to_string());
    let (_sender, mut receiver) = watch::channel(false);
    let browser = async {
        drop(TcpStream::connect(address).await.expect("preconnect"));
        let mut stray = TcpStream::connect(address).await.expect("connect stray request");
        stray.write_all(b"GET /favicon.ico HTTP/1.1\r\n\r\n").await.expect("send stray request");
        let mut answer = String::new();
        stray.read_to_string(&mut answer).await.expect("read stray answer");
        let mut redirect = TcpStream::connect(address).await.expect("connect redirect");
        let request = format!("GET {CALLBACK_PATH}?code=accepted-code&state=expected-state HTTP/1.1\r\n\r\n");
        redirect.write_all(request.as_bytes()).await.expect("send redirect");
        answer
    };
    let callback = wait_for_callback(listener, &redirect, &state, Instant::now() + Duration::from_secs(5), &mut receiver);
    let (answer, result) = tokio::join!(browser, callback);
    assert!(answer.starts_with("HTTP/1.1 404"), "{answer}");
    assert_eq!(result.ok().map(|code| code.secret().clone()), Some("accepted-code".to_string()));
}
#[test]
fn test_wrong_cloud_resource_is_rejected_before_interaction() {
    let allowed = Resource::try_new("https://graph.microsoft.us", ["Files.Read".to_string()]).expect("resource should be valid");
    let profile = Profile::try_new(
        Cloud::GccHigh,
        "00000000-0000-0000-0000-000000000002".to_string(),
        GrantFlow::Browser,
        Persistence::Preferred,
        "00000000-0000-0000-0000-000000000001".to_string(),
        vec![allowed],
    )
    .expect("profile should be valid");
    let wrong = TokenRequest {
        account: None,
        resource: Resource::try_new("https://graph.microsoft.com", ["Files.Read".to_string()]).expect("resource should be valid"),
    };
    assert!(BrowserAuthorization::interaction("fixture", &profile, &wrong).is_err());
}
