use super::*;
use crate::{
    tests::{at, example, matches_schema, profile as examples, replace},
    util::constants::contract::BODY_LIMIT,
};
use acorn_acre::{AssistantConfiguration, AssistantLimits, AssistantProfile, AssistantProfileKind, AssistantProvider, SecretSource};
use axum::http::HeaderName;
use reqwest::Client;
use serde_json::{json, Value};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::oneshot,
    task::JoinHandle,
};
use tracing::subscriber::DefaultGuard;

const ACCESS: &str = "test-access-bearer-0123456789abcdef-XYZ";
const ORIGIN_ALLOWED: &str = "http://127.0.0.1:4173";
/// Captured log output.
#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);
/// A running service, stopped when `stop` is sent or dropped.
struct Running {
    base: String,
    client: Client,
    server: JoinHandle<()>,
    stop: oneshot::Sender<()>,
}
impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().expect("log").extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
impl Log {
    fn capture() -> (Self, DefaultGuard) {
        let log = Self::default();
        let writer = log.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_level(false)
            .with_target(false)
            .without_time()
            .with_writer(move || writer.clone())
            .finish();
        (log, tracing::subscriber::set_default(subscriber))
    }
    fn lines(&self) -> Vec<String> {
        let bytes = self.0.lock().expect("log");
        String::from_utf8_lossy(&bytes).lines().map(ToString::to_string).collect()
    }
}
impl Running {
    async fn ask(&self, session: &str, request: &Value) -> (u16, Value) {
        self.post("/v1/chat", Some(session), request.to_string(), &[]).await
    }
    /// Send a body without saying how long it is. Return the status alone.
    async fn chunked(&self, path: &str, session: &str, body: String) -> u16 {
        let chunks = futures::stream::iter(vec![Ok::<_, io::Error>(body)]);
        let request = self.client.post(format!("{}{path}", self.base)).bearer_auth(session);
        let whole = request.header(CONTENT_TYPE, "application/json").body(reqwest::Body::wrap_stream(chunks));
        whole.send().await.expect("reply").status().as_u16()
    }
    async fn connect(&self) -> String {
        let (status, body) = self.post("/v1/sessions", Some(ACCESS), "{}".to_string(), &[]).await;
        assert_eq!(status, 201, "{body}");
        at(&body, "/session").as_str().expect("session").to_string()
    }
    async fn open(&self, profile: &str) -> String {
        let (status, body) = self.open_as(Some(ACCESS), &json!({ "profile": profile })).await;
        assert_eq!(status, 201, "{body}");
        at(&body, "/session").as_str().expect("session").to_string()
    }
    async fn open_as(&self, token: Option<&str>, request: &Value) -> (u16, Value) {
        self.post("/v1/sessions", token, request.to_string(), &[]).await
    }
    async fn post(&self, path: &str, token: Option<&str>, body: String, headers: &[(HeaderName, &str)]) -> (u16, Value) {
        let response = self.send(Method::POST, path, token, body, headers).await;
        let status = response.status().as_u16();
        (status, response.json().await.expect("JSON reply"))
    }
    async fn send(&self, method: Method, path: &str, token: Option<&str>, body: String, headers: &[(HeaderName, &str)]) -> reqwest::Response {
        let mut all = HeaderMap::from_iter([(CONTENT_TYPE, HeaderValue::from_static("application/json"))]);
        all.extend(token.map(|token| (AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {token}")).expect("bearer"))));
        headers.iter().for_each(|(name, value)| {
            all.insert(name.clone(), HeaderValue::from_str(value).expect("header"));
        });
        let request = self.client.request(method, format!("{}{path}", self.base)).headers(all).body(body);
        request.send().await.expect("reply")
    }
}
fn configuration(limits: AssistantLimits) -> AssistantConfiguration {
    AssistantConfiguration {
        access: Some(SecretSource::Environment {
            env: "${ACORN_TEST_ACCESS}".parse().expect("reference"),
        }),
        bind: "127.0.0.1:0".to_string(),
        limits,
        origins: vec![ORIGIN_ALLOWED.to_string(), "https://example.org".to_string()],
        provider: AssistantProvider::Fixture { model: None },
        ..AssistantConfiguration::default()
    }
}
/// The configured service with a general profile, a research profile, and a general one with `deadline_ms` that takes the longest messages.
fn profiled(deadline_ms: u32, limits: AssistantLimits) -> AssistantConfiguration {
    let papers = AssistantProfile {
        title: Some("Paper helper".to_string()),
        ..AssistantProfile::new(AssistantProfileKind::Research)
    };
    let long = AssistantProfile {
        deadline_ms,
        message_bytes: 2_097_152,
        ..AssistantProfile::new(AssistantProfileKind::General)
    };
    let chat = AssistantProfile::new(AssistantProfileKind::General);
    AssistantConfiguration {
        profiles: [("chat", chat), ("long", long), ("papers", papers)]
            .map(|(name, profile)| (name.to_string(), profile))
            .into(),
        ..configuration(limits)
    }
}
/// The contract's error body for a code.
fn refused(code: &str) -> Value {
    json!({ "error": code })
}
async fn start(configuration: AssistantConfiguration) -> Running {
    let config = temp_env::with_var("ACORN_TEST_ACCESS", Some(ACCESS), || ServiceConfig::resolve(&configuration)).expect("configuration");
    let listener = TcpListener::bind(config.bind()).await.expect("listener");
    let assistant = Assistant::new(config).expect("assistant");
    let ready = assistant.readiness(&listener).expect("readiness");
    let line = serde_json::to_string(&ready).expect("line");
    assert_eq!(Readiness::parse(&line), Some(ready.clone()));
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(assistant.serve(listener, async move {
        let _ = stopped.await;
    }));
    Running {
        base: format!("http://{}", ready.address),
        client: Client::builder().no_proxy().build().expect("client"),
        server,
        stop,
    }
}
fn said(message: &str) -> Value {
    json!({"message": message, "turns": []})
}
fn unshared(message: &str) -> Value {
    json!({"message": message, "turns": [], "capabilities": [], "steps": []})
}

#[tokio::test]
async fn test_bounds_return_readable_errors() {
    let service = start(configuration(AssistantLimits::default())).await;
    let session = service.connect().await;
    let post = |body: String, kind: &'static str| {
        let (service, session) = (&service, session.as_str());
        async move { service.post("/v1/chat", Some(session), body, &[(CONTENT_TYPE, kind)]).await }
    };
    let example = example("ChatRequest", 0).to_string();
    let json = "application/json";
    let large = unshared(&"x".repeat(BODY_LIMIT)).to_string();
    assert_eq!(post(large.clone(), json).await, (413, refused("payload_too_large")));
    assert_eq!(post("{\"message\":".to_string(), json).await, (422, refused("invalid_request")));
    assert_eq!(post(example.clone(), "text/plain").await, (415, refused("unsupported_media_type")));
    assert_eq!(post(example.clone(), "application/jsonp").await, (415, refused("unsupported_media_type")));
    assert_eq!(post(example, "Application/JSON ; charset=utf-8").await.0, 200);
    assert_eq!(
        service.post("/v1/other", Some(&session), "{}".to_string(), &[]).await,
        (404, refused("not_found"))
    );
    let read = service.send(Method::GET, "/v1/chat", None, String::new(), &[]).await;
    assert_eq!(read.status(), 405);
    assert_eq!(read.headers().get(ALLOW).expect("allow"), "POST, OPTIONS");
    assert_eq!(service.chunked("/v1/chat", &session, large).await, 422);
    assert_eq!(
        service.ask(&session, &unshared("fixture:general")).await.0,
        200,
        "A refused body frees the session"
    );
}
#[tokio::test]
async fn test_cancellation_frees_the_session() {
    let (log, _guard) = Log::capture();
    let service = start(configuration(AssistantLimits::default())).await;
    let session = service.connect().await;
    let slow = unshared("fixture:slow");
    let cancelled = time::timeout(Duration::from_millis(300), async {
        let mut slow = core::pin::pin!(service.ask(&session, &slow));
        let early = time::timeout(Duration::from_millis(150), &mut slow).await;
        assert!(early.is_err(), "The slow reply waits");
        assert_eq!(
            service.ask(&session, &unshared("fixture:general")).await,
            (429, json!({"error": "busy", "retry_after": 5}))
        );
        slow.await
    });
    assert!(cancelled.await.is_err(), "The slow request is abandoned");
    time::sleep(Duration::from_millis(200)).await;
    assert_eq!(service.ask(&session, &unshared("fixture:general")).await.0, 200);
    let lines = log.lines();
    assert!(lines.iter().any(|line| line.starts_with("POST /v1/chat 499 cancelled ")), "{lines:?}");
}
#[tokio::test]
async fn test_chat_requires_a_session_bearer() {
    let service = start(configuration(AssistantLimits::default())).await;
    let session = service.connect().await;
    let example = &example("ChatRequest", 1);
    let refusal = (401, refused("unauthenticated"));
    let changed: String = session.chars().rev().collect();
    assert_eq!(service.ask(ACCESS, example).await, refusal);
    assert_eq!(service.ask(&changed, example).await, refusal);
    assert_eq!(service.post("/v1/sessions", Some(&session), "{}".to_string(), &[]).await, refusal);
    assert_eq!(service.post("/v1/sessions", None, "{}".to_string(), &[]).await, refusal);
    assert_eq!(service.post("/v1/sessions", Some(&"x".repeat(40)), "{}".to_string(), &[]).await, refusal);
    let basic = [(AUTHORIZATION, "Basic dGVzdA==")];
    assert_eq!(service.post("/v1/chat", None, example.to_string(), &basic).await, refusal);
}
#[tokio::test]
async fn test_cors_allows_only_exact_origins() {
    let service = start(configuration(AssistantLimits::default())).await;
    let send = |method: Method, path: &'static str, origin: &'static str| {
        let service = &service;
        async move { service.send(method, path, Some(ACCESS), "{}".to_string(), &[(ORIGIN, origin)]).await }
    };
    let denied = send(Method::POST, "/v1/sessions", "http://127.0.0.1:9999").await;
    assert_eq!(denied.status(), 403);
    assert_eq!(denied.headers().get(ACCESS_CONTROL_ALLOW_ORIGIN), None);
    assert_eq!(denied.json::<Value>().await.expect("body"), refused("origin_forbidden"));
    assert_eq!(send(Method::OPTIONS, "/v1/chat", "https://example.org.evil.test").await.status(), 403);
    assert_eq!(send(Method::OPTIONS, "/v1/other", ORIGIN_ALLOWED).await.status(), 404);
    let preflight = send(Method::OPTIONS, "/v1/chat", ORIGIN_ALLOWED).await;
    let header = |name: HeaderName| preflight.headers().get(name).and_then(|value| value.to_str().ok());
    assert_eq!(preflight.status(), 204);
    assert_eq!(header(ACCESS_CONTROL_ALLOW_ORIGIN), Some(ORIGIN_ALLOWED));
    assert_eq!(header(ACCESS_CONTROL_ALLOW_METHODS), Some("POST"));
    assert_eq!(header(ACCESS_CONTROL_ALLOW_HEADERS), Some("authorization, content-type"));
    assert_eq!(header(ACCESS_CONTROL_MAX_AGE), Some("600"));
    let allowed = send(Method::POST, "/v1/sessions", ORIGIN_ALLOWED).await;
    assert_eq!(allowed.status(), 201);
    assert_eq!(allowed.headers().get(ACCESS_CONTROL_ALLOW_ORIGIN).expect("origin"), ORIGIN_ALLOWED);
    assert_eq!(allowed.headers().get(VARY).expect("vary"), "Origin");
    assert_eq!(allowed.headers().get(CACHE_CONTROL).expect("cache"), "no-store");
    assert_eq!(allowed.headers().get(CONTENT_TYPE).expect("type"), "application/json");
}
#[tokio::test]
async fn test_idle_and_slow_connections_are_closed() {
    let service = start(configuration(AssistantLimits::default())).await;
    let address = service.base.trim_start_matches("http://").to_string();
    time::pause();
    for sent in ["", "POST /v1/sessions HTTP/1.1\r\nHost: example.org\r\nX-Slow: "] {
        let mut stream = TcpStream::connect(&address).await.expect("connection");
        stream.write_all(sent.as_bytes()).await.expect("partial headers");
        let mut reply = Vec::new();
        let closed = time::timeout(Duration::from_secs(60), stream.read_to_end(&mut reply)).await;
        assert!(closed.is_ok(), "open after a minute: {sent:?}");
    }
}
#[tokio::test]
async fn test_logs_carry_no_content_or_bearer() {
    let (log, _guard) = Log::capture();
    let service = start(configuration(AssistantLimits::default())).await;
    let session = service.connect().await;
    service.ask(&session, &example("ChatRequest", 1)).await;
    service.ask(&session, &unshared("fixture:provider-error")).await;
    service.post("/v1/title?title=fixture:x", Some(ACCESS), "{}".to_string(), &[]).await;
    let method = Method::from_bytes(b"TITLE").expect("method");
    service.send(method, "/v1/chat", None, String::new(), &[]).await;
    let patterns = [
        "POST /v1/sessions 201 ",
        "POST /v1/chat 200 ",
        "Assistant provider failed: the fixture provider was asked to fail",
        "POST /v1/chat 502 ",
        "POST other 404 ",
        "other /v1/chat 405 ",
    ];
    let lines = log.lines();
    assert_eq!(lines.len(), patterns.len(), "{lines:?}");
    lines
        .iter()
        .zip(patterns)
        .filter(|(line, pattern)| line != pattern)
        .for_each(|(line, pattern)| {
            let elapsed = line.strip_prefix(pattern).and_then(|rest| rest.strip_suffix("ms"));
            assert!(elapsed.is_some_and(|elapsed| elapsed.parse::<u64>().is_ok()), "{line}");
        });
}
#[tokio::test]
async fn test_profile_bodies_follow_the_largest_message() {
    let large = "x".repeat(1_100_000);
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let (long, chat, oakley) = (service.open("long").await, service.open("chat").await, service.connect().await);
    let invalid = (422, refused("invalid_request"));
    assert_eq!(service.ask(&long, &said(&large)).await.0, 200);
    assert_eq!(service.ask(&chat, &said(&large)).await, invalid);
    assert_eq!(service.ask(&oakley, &unshared(&large)).await, invalid, "Oakley keeps its own limits");
    let padded = |length: usize| format!("{}{}", said("Hello"), " ".repeat(length - said("Hello").to_string().len()));
    let limit = BODY_LIMIT + 2 * (2_097_152 - 8192);
    let over = (413, refused("payload_too_large"));
    assert_eq!(service.post("/v1/chat", Some(&long), padded(limit), &[]).await.0, 200);
    assert_eq!(service.post("/v1/chat", Some(&long), padded(limit + 1), &[]).await, over);
    assert_eq!(service.post("/v1/sessions", Some(ACCESS), padded(limit + 1), &[]).await, over);
    assert_eq!(service.chunked("/v1/chat", &long, padded(limit)).await, 200);
    assert_eq!(service.chunked("/v1/chat", &long, padded(limit + 1)).await, 422);
    let small = start(AssistantConfiguration {
        profiles: [("chat".to_string(), AssistantProfile::new(AssistantProfileKind::General))].into(),
        ..configuration(AssistantLimits::default())
    })
    .await;
    let chat = small.open("chat").await;
    assert_eq!(small.post("/v1/chat", Some(&chat), padded(BODY_LIMIT), &[]).await.0, 200);
    assert_eq!(small.post("/v1/chat", Some(&chat), padded(BODY_LIMIT + 1), &[]).await, over);
    assert_eq!(small.chunked("/v1/chat", &chat, padded(BODY_LIMIT + 1)).await, 422);
}
#[tokio::test]
async fn test_profile_cancellation_frees_the_session() {
    let (log, _guard) = Log::capture();
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let session = service.open("chat").await;
    let slow = said("fixture:slow");
    let mut asking = Box::pin(service.ask(&session, &slow));
    assert!(
        time::timeout(Duration::from_millis(150), &mut asking).await.is_err(),
        "The slow reply waits"
    );
    let busy = (429, json!({"error": "busy", "retry_after": 5}));
    assert_eq!(service.ask(&session, &said("Hello")).await, busy);
    drop(asking);
    time::sleep(Duration::from_millis(200)).await;
    assert_eq!(service.ask(&session, &said("Hello")).await.0, 200);
    let lines = log.lines();
    assert!(lines.iter().any(|line| line.starts_with("POST /v1/chat 499 cancelled ")), "{lines:?}");
}
#[tokio::test]
async fn test_profile_deadlines_are_their_own() {
    let quick = AssistantLimits {
        deadline_ms: 200,
        ..AssistantLimits::default()
    };
    let waits = |service: Running, path: &'static str, token: String, body: Value| async move {
        time::timeout(Duration::from_millis(600), service.post(path, Some(&token), body.to_string(), &[]))
            .await
            .ok()
    };
    let over = Some((504, refused("timeout")));
    let service = start(profiled(60_000, quick)).await;
    let session = service.connect().await;
    assert_eq!(waits(service, "/v1/chat", session, unshared("fixture:timeout")).await, over);
    let service = start(profiled(60_000, quick)).await;
    let session = service.open("long").await;
    assert_eq!(waits(service, "/v1/chat", session, said("fixture:timeout")).await, None);
    let service = start(profiled(200, AssistantLimits::default())).await;
    let session = service.open("long").await;
    assert_eq!(waits(service, "/v1/chat", session, said("fixture:timeout")).await, over);
    let service = start(profiled(200, AssistantLimits::default())).await;
    let session = service.open("chat").await;
    assert_eq!(
        waits(service, "/v1/chat", session, said("fixture:timeout")).await,
        None,
        "Each profile has its own"
    );
    let service = start(profiled(200, AssistantLimits::default())).await;
    let session = service.connect().await;
    assert_eq!(waits(service, "/v1/chat", session, unshared("fixture:timeout")).await, None);
}
#[tokio::test]
async fn test_profile_failures_say_why_and_log_no_content() {
    let (log, _guard) = Log::capture();
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let session = service.open("chat").await;
    let wanting = |schema: Value| json!({"message": "fixture:secret", "turns": [], "output": {"schema": schema}});
    let failures = [
        (said("fixture:provider-error secret"), 502, "provider_failed"),
        (said("fixture:truncated secret"), 502, "output_truncated"),
        (wanting(json!({"type": "integer", "examples": ["secret"]})), 502, "output_invalid"),
        (wanting(json!({"$ref": "https://secret.example.org"})), 422, "invalid_request"),
    ];
    for (request, status, code) in failures {
        assert_eq!(service.ask(&session, &request).await, (status, refused(code)), "{request}");
    }
    let unknown = json!({"profile": "secret"});
    assert_eq!(service.open_as(Some(ACCESS), &unknown).await, (422, refused("unknown_profile")));
    let lines = log.lines();
    assert!(lines.iter().any(|line| line.starts_with("POST /v1/chat 502 ")), "{lines:?}");
    assert!(lines.iter().any(|line| line.starts_with("POST /v1/sessions 422 ")), "{lines:?}");
    [ACCESS, &session, "secret", "example.org"]
        .into_iter()
        .for_each(|content| assert!(!lines.iter().any(|line| line.contains(content)), "{content}: {lines:?}"));
}
#[tokio::test]
async fn test_profile_replies_match_the_contract_examples() {
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let (status, reply) = service.open_as(Some(ACCESS), &examples::example("SessionRequest", 0)).await;
    assert_eq!(status, 201);
    assert!(examples::matches_schema("SessionReply", &reply), "{reply}");
    let mut expected = examples::example("SessionReply", 0);
    replace(&mut expected, "/session", at(&reply, "/session").clone());
    assert_eq!(reply, expected);
    let (chat, papers) = (service.open("chat").await, service.open("papers").await);
    let requests = examples::examples("ChatRequest").into_iter().zip(examples::examples("ChatReply"));
    for (index, (request, reply)) in requests.enumerate() {
        let session = if index < 3 { &chat } else { &papers };
        assert_eq!(service.ask(session, &request).await, (200, reply), "{request}");
    }
    assert_eq!(
        service.ask(&papers, &examples::example("ChatRequest", 2)).await,
        (422, refused("invalid_request"))
    );
    assert_eq!(
        service.ask(&chat, &examples::example("ChatRequest", 4)).await,
        (422, refused("invalid_request"))
    );
}
#[tokio::test]
async fn test_profile_requests_follow_the_same_origin_rules() {
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let send = |method: Method, path: &'static str, origin: &'static str| {
        let service = &service;
        async move {
            service
                .send(method, path, Some(ACCESS), "{\"profile\":\"chat\"}".to_string(), &[(ORIGIN, origin)])
                .await
        }
    };
    for path in ["/v1/sessions", "/v1/chat"] {
        assert_eq!(send(Method::POST, path, "http://127.0.0.1:9999").await.status(), 403, "{path}");
        assert_eq!(send(Method::POST, path, "null").await.status(), 403, "{path}");
        assert_eq!(send(Method::OPTIONS, path, "http://127.0.0.1:9999").await.status(), 403, "{path}");
        assert_eq!(send(Method::OPTIONS, path, ORIGIN_ALLOWED).await.status(), 204, "{path}");
        assert_eq!(send(Method::GET, path, ORIGIN_ALLOWED).await.status(), 405, "{path}");
    }
    let opened = send(Method::POST, "/v1/sessions", ORIGIN_ALLOWED).await;
    assert_eq!(opened.status(), 201);
    assert_eq!(opened.headers().get(ACCESS_CONTROL_ALLOW_ORIGIN).expect("origin"), ORIGIN_ALLOWED);
    assert_eq!(opened.headers().get(CACHE_CONTROL).expect("cache"), "no-store");
    let chat = json!({"profile": "chat"});
    assert_eq!(service.open_as(Some(ACCESS), &chat).await.0, 201, "A program sends no origin");
    let refusal = (401, refused("unauthenticated"));
    assert_eq!(service.open_as(None, &chat).await, refusal);
    assert_eq!(service.open_as(Some(&"x".repeat(40)), &chat).await, refusal);
}
#[tokio::test]
async fn test_profile_sessions_are_opened_by_name() {
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let invalid = [
        json!({"profile": null}),
        json!({"profile": "Chat"}),
        json!({"profile": ""}),
        json!({"profile": "chat", "extra": 1}),
    ];
    for request in invalid {
        assert_eq!(
            service.open_as(Some(ACCESS), &request).await,
            (422, refused("invalid_request")),
            "{request}"
        );
    }
    let none = start(configuration(AssistantLimits::default())).await;
    for name in ["chat", "general", "research"] {
        let request = json!({ "profile": name });
        assert_eq!(none.open_as(Some(ACCESS), &request).await, (422, refused("unknown_profile")), "{name}");
    }
    assert_eq!(
        service.open_as(Some(ACCESS), &json!({"profile": "other"})).await,
        (422, refused("unknown_profile"))
    );
}
#[tokio::test]
async fn test_provider_failure_and_timeout_hide_details() {
    let limits = AssistantLimits {
        deadline_ms: 200,
        ..AssistantLimits::default()
    };
    let service = start(configuration(limits)).await;
    let session = service.connect().await;
    assert_eq!(
        service.ask(&session, &unshared("fixture:provider-error")).await,
        (502, refused("provider_failed"))
    );
    assert_eq!(service.ask(&session, &unshared("fixture:timeout")).await, (504, refused("timeout")));
    assert_eq!(service.ask(&session, &unshared("fixture:general")).await.0, 200);
}
#[tokio::test]
async fn test_rate_limits_say_when_to_retry() {
    let limits = AssistantLimits {
        access_rate: 2,
        session_rate: 1,
        ..AssistantLimits::default()
    };
    let service = start(configuration(limits)).await;
    let session = service.connect().await;
    let question = unshared("fixture:general");
    assert_eq!(service.ask(&session, &question).await.0, 200);
    let limited = service.send(Method::POST, "/v1/chat", Some(&session), question.to_string(), &[]).await;
    let header = limited
        .headers()
        .get(RETRY_AFTER)
        .and_then(|value| value.to_str().ok()?.parse::<u64>().ok());
    assert_eq!(limited.status(), 429);
    let body = limited.json::<Value>().await.expect("body");
    assert!(matches_schema("Error", &body), "{body}");
    assert_eq!(at(&body, "/error"), "rate_limited");
    assert_eq!(at(&body, "/retry_after").as_u64(), header);
    assert!(header.is_some_and(|seconds| (1..=60).contains(&seconds)));
    service.connect().await;
    assert_eq!(service.post("/v1/sessions", Some(ACCESS), "{}".to_string(), &[]).await.0, 429);
}
#[tokio::test]
async fn test_replies_match_the_contract_examples() {
    let service = start(configuration(AssistantLimits::default())).await;
    let (status, reply) = service.post("/v1/sessions", Some(ACCESS), "{}".to_string(), &[]).await;
    assert_eq!(status, 201);
    assert!(matches_schema("SessionReply", &reply), "{reply}");
    assert_eq!(at(&reply, "/service"), at(&example("SessionReply", 0), "/service"));
    assert_eq!(at(&reply, "/expires_in"), 1800);
    let session = at(&reply, "/session").as_str().expect("session");
    let mut proposal = example("ChatRequest", 1);
    assert_eq!(service.ask(session, &example("ChatRequest", 0)).await, (200, example("ChatReply", 0)));
    assert_eq!(service.ask(session, &proposal).await, (200, example("ChatReply", 1)));
    replace(&mut proposal, "/message", json!("fixture:proposal fix it"));
    assert_eq!(service.ask(session, &proposal).await, (200, example("ChatReply", 2)));
    replace(&mut proposal, "/source/format", json!("other"));
    let (_, explained) = service.ask(session, &proposal).await;
    assert_eq!(at(&explained, "/cards"), &json!([]), "A proposal needs a format it can edit");
    let extra = service.post("/v1/sessions", Some(ACCESS), "{\"extra\":1}".to_string(), &[]).await;
    assert_eq!(extra, (422, refused("invalid_request")));
}
#[tokio::test]
async fn test_requests_wait_for_a_free_connection() {
    let service = start(configuration(AssistantLimits::default())).await;
    let address = service.base.trim_start_matches("http://").to_string();
    let mut held = Vec::new();
    for _ in 0..MAX_CONNECTIONS {
        held.push(TcpStream::connect(&address).await.expect("connection"));
    }
    assert!(time::timeout(Duration::from_secs(1), service.connect()).await.is_err());
    drop(held);
    assert!(time::timeout(Duration::from_secs(20), service.connect()).await.is_ok());
}
#[tokio::test]
async fn test_service_answers_through_the_configured_provider() {
    let upstream = TcpListener::bind("127.0.0.1:0").await.expect("listener");
    let address = upstream.local_addr().expect("address");
    tokio::spawn(async move {
        let (mut socket, _): (TcpStream, _) = upstream.accept().await.expect("connection");
        let mut request = vec![0_u8; 64 * 1024];
        let _ = socket.read(&mut request).await;
        let body = json!({"choices": [{"message": {"content": "{\"text\":\"General.\",\"grounding\":\"general\"}"}}]}).to_string();
        let reply = format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
        socket.write_all(reply.as_bytes()).await.expect("reply");
    });
    let service = start(AssistantConfiguration {
        privacy_notice: Some("Local model; nothing stored.".to_string()),
        provider: AssistantProvider::OpenaiCompatible {
            base_url: format!("http://{address}/v1"),
            key: None,
            model: Some("local-model".to_string()),
        },
        ..configuration(AssistantLimits::default())
    })
    .await;
    let session = service.connect().await;
    let expected = json!({
        "text": "General.",
        "grounding": "general",
        "references": [],
        "cards": [],
        "provenance": {"provider": "openai-compatible", "model": "local-model"}
    });
    assert_eq!(service.ask(&session, &unshared("hello")).await, (200, expected));
}
#[tokio::test]
async fn test_sessions_take_only_their_own_requests() {
    let service = start(profiled(60_000, AssistantLimits::default())).await;
    let (oakley, app) = (service.connect().await, service.open("chat").await);
    let refusal = (401, refused("unauthenticated"));
    let invalid = (422, refused("invalid_request"));
    assert_eq!(service.ask(&app, &unshared("fixture:general")).await, invalid);
    assert_eq!(service.ask(&oakley, &said("Hello")).await, invalid);
    assert_eq!(service.ask(ACCESS, &said("Hello")).await, refusal);
    assert_eq!(service.open_as(Some(&app), &json!({"profile": "chat"})).await, refusal);
    let (_, answer) = service.ask(&oakley, &unshared("fixture:general")).await;
    assert_eq!(at(&answer, "/grounding"), "general");
    let (_, answer) = service.ask(&app, &said("Hello")).await;
    assert_eq!(answer.get("grounding"), None);
}
#[tokio::test]
async fn test_shutdown_ends_the_service() {
    let service = start(configuration(AssistantLimits::default())).await;
    service.connect().await;
    service.stop.send(()).expect("service is running");
    let stopped = time::timeout(Duration::from_secs(2), service.server)
        .await
        .expect("idle connections close");
    assert!(stopped.is_ok());
}
#[tokio::test]
async fn test_workspace_chat_carries_actions_up_to_the_body_limit() {
    let service = start(configuration(AssistantLimits::default())).await;
    let session = service.connect().await;
    let post = |body: String| {
        let (service, session) = (&service, session.as_str());
        async move { service.post("/v1/chat", Some(session), body, &[]).await }
    };
    let (first, second) = (example("ChatRequest", 2), example("ChatRequest", 3));
    assert_eq!(post(first.to_string()).await, (200, example("ChatReply", 4)));
    assert_eq!(post(second.to_string()).await, (200, example("ChatReply", 5)));
    let sized = |length: usize| {
        let mut request = first.clone();
        replace(&mut request, "/context", json!("x".repeat(length)));
        request.to_string()
    };
    assert_eq!(post(sized(200 * 1024)).await.0, 200);
    assert_eq!(post(sized(300 * 1024)).await, (422, refused("invalid_request")));
    assert_eq!(post(sized(BODY_LIMIT)).await, (413, refused("payload_too_large")));
}
