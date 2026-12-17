use super::*;
use crate::test::server::TestServer;
use alloc::sync::Arc;
use axum::body::Body;
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Redirect, Response as AxumResponse};
use axum::routing::get;
use axum::Router;
use core::sync::atomic::{AtomicUsize, Ordering};

const PAGE: &str = "<!doctype html><title>ACORN</title><h1>Soil carbon</h1>";

fn html(body: &'static str) -> AxumResponse {
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], body).into_response()
}
fn local(policy: FetchPolicy) -> Fetcher {
    Fetcher::with_policy(FetchPolicy {
        destinations: Destinations::AllowPrivate,
        ..policy
    })
}
fn quick() -> FetchPolicy {
    FetchPolicy {
        destinations: Destinations::AllowPrivate,
        max_retries: 0,
        timeout: Duration::from_millis(500),
        ..FetchPolicy::default()
    }
}
fn counting(calls: &Arc<AtomicUsize>) -> Router {
    let state = Arc::clone(calls);
    Router::new().route(
        "/page",
        get(move || {
            let state = Arc::clone(&state);
            async move {
                state.fetch_add(1, Ordering::SeqCst);
                html(PAGE)
            }
        }),
    )
}

#[tokio::test]
async fn test_concurrency_is_bounded_and_order_is_preserved() {
    let active = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let (active_state, peak_state) = (Arc::clone(&active), Arc::clone(&peak));
    let router = Router::new().route(
        "/page/{id}",
        get(move |axum::extract::Path(id): axum::extract::Path<String>| {
            let (active, peak) = (Arc::clone(&active_state), Arc::clone(&peak_state));
            async move {
                let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                peak.fetch_max(now, Ordering::SeqCst);
                sleep(Duration::from_millis(60)).await;
                active.fetch_sub(1, Ordering::SeqCst);
                ([(header::CONTENT_TYPE, "text/html")], format!("<p>{id}</p>")).into_response()
            }
        }),
    );
    let server = TestServer::start(router).await.unwrap();
    let sources = (0..6).map(|id| format!("{}/page/{id}", server.base_url)).collect::<Vec<_>>();
    let fetcher = local(FetchPolicy {
        concurrency: NonZeroUsize::new(2).unwrap(),
        ..quick()
    });
    let documents = fetcher.fetch_all(&sources, false).await.unwrap();
    assert_eq!(
        documents.iter().map(FetchedDocument::body).collect::<Vec<_>>(),
        (0..6).map(|id| format!("<p>{id}</p>")).collect::<Vec<_>>()
    );
    assert!(peak.load(Ordering::SeqCst) <= 2);
    assert_eq!(fetcher.policy().concurrency.get(), 2);
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_encoding_media_type_and_charset_fail_closed() {
    let router = Router::new()
        .route(
            "/gzip",
            get(|| async { ([(header::CONTENT_TYPE, "text/html"), (header::CONTENT_ENCODING, "gzip")], PAGE).into_response() }),
        )
        .route(
            "/json",
            get(|| async { ([(header::CONTENT_TYPE, "application/json")], "{}").into_response() }),
        )
        .route(
            "/latin1",
            get(|| async { ([(header::CONTENT_TYPE, "text/html; charset=ISO-8859-1")], PAGE).into_response() }),
        )
        .route("/missing", get(|| async { Body::from(PAGE) }))
        .route(
            "/invalid",
            get(|| async { ([(header::CONTENT_TYPE, "text/html")], vec![0xff_u8, 0xfe]).into_response() }),
        )
        .route(
            "/xhtml",
            get(|| async { ([(header::CONTENT_TYPE, "Application/XHTML+XML; Charset=\"UTF-8\"")], PAGE).into_response() }),
        );
    let server = TestServer::start(router).await.unwrap();
    let fetcher = local(quick());
    for path in ["gzip", "json", "latin1", "missing", "invalid"] {
        assert!(fetcher.fetch(&format!("{}/{path}", server.base_url), false).await.is_err(), "{path}");
    }
    let document = fetcher.fetch(&format!("{}/xhtml", server.base_url), false).await.unwrap();
    assert_eq!(document.media_type(), "application/xhtml+xml");
    server.stop().await.unwrap();
}
#[test]
fn test_media_type_parameters() {
    assert_eq!(media_type("text/html").unwrap(), "text/html");
    assert_eq!(media_type(" TEXT/HTML ; charset=us-ascii").unwrap(), "text/html");
    assert!(media_type("text/plain").is_err());
    assert!(media_type("text/html; charset=windows-1252").is_err());
}
#[tokio::test]
async fn test_offline_and_invalid_sources_fail_before_io() {
    let calls = Arc::new(AtomicUsize::new(0));
    let server = TestServer::start(counting(&calls)).await.unwrap();
    let valid = format!("{}/page", server.base_url);
    let fetcher = local(quick());
    assert!(fetcher.fetch(&valid, true).await.is_err());
    let credentialed = valid.replace("http://", "http://user:secret@");
    for invalid in ["ftp://example.org/page", "not a url", "file:///etc/passwd", credentialed.as_str()] {
        assert!(fetcher.fetch_all(&[valid.as_str(), invalid], false).await.is_err(), "{invalid}");
    }
    assert!(fetcher.fetch_all(&[] as &[&str], false).await.is_err());
    let limited = local(FetchPolicy { max_sources: 1, ..quick() });
    assert!(limited.fetch_all(&[valid.as_str(), valid.as_str()], false).await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_oversized_responses_are_rejected() {
    let router = Router::new().route("/declared", get(|| async { html("<p>0123456789abcdef</p>") })).route(
        "/streamed",
        get(|| async {
            let chunks = futures::stream::iter((0..8).map(|_| Ok::<_, core::convert::Infallible>("0123456789")));
            ([(header::CONTENT_TYPE, "text/html")], Body::from_stream(chunks)).into_response()
        }),
    );
    let server = TestServer::start(router).await.unwrap();
    let fetcher = local(FetchPolicy {
        max_response_bytes: 16,
        ..quick()
    });
    for path in ["declared", "streamed"] {
        let error = fetcher.fetch(&format!("{}/{path}", server.base_url), false).await.unwrap_err();
        assert!(error.to_string().contains("exceeds 16 bytes"), "{path}: {error}");
    }
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_private_destinations_are_rejected_by_default() {
    let calls = Arc::new(AtomicUsize::new(0));
    let server = TestServer::start(counting(&calls)).await.unwrap();
    let fetcher = Fetcher::with_policy(FetchPolicy {
        max_retries: 0,
        ..FetchPolicy::default()
    });
    assert_eq!(Fetcher::default().policy().destinations, Destinations::PublicOnly);
    for source in [
        format!("{}/page", server.base_url),
        format!("{}/page", server.base_url.replace("127.0.0.1", "localhost")),
    ] {
        let error = fetcher.fetch(&source, false).await.unwrap_err();
        assert!(error.to_string().contains("non-public"), "{error}");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    server.stop().await.unwrap();
}
#[test]
fn test_public_address_classification() {
    for address in [
        "0.1.2.3",
        "10.0.0.1",
        "100.64.0.1",
        "127.0.0.1",
        "169.254.169.254",
        "172.16.0.1",
        "192.0.0.8",
        "192.0.2.1",
        "192.168.1.1",
        "198.18.0.1",
        "224.0.0.1",
        "240.0.0.1",
        "255.255.255.255",
        "::",
        "::1",
        "::ffff:127.0.0.1",
        "fc00::1",
        "fd12::1",
        "fe80::1",
        "ff02::1",
        "2001:db8::1",
    ] {
        assert!(!is_public(address.parse().unwrap()), "{address}");
    }
    for address in ["1.1.1.1", "93.184.215.14", "2606:4700::1111", "::ffff:8.8.8.8"] {
        assert!(is_public(address.parse().unwrap()), "{address}");
    }
}
#[tokio::test]
async fn test_redirects_are_followed_checked_and_limited() {
    let router = Router::new()
        .route("/start", get(|| async { Redirect::temporary("/middle") }))
        .route("/middle", get(|| async { Redirect::permanent("/page") }))
        .route("/page", get(|| async { html(PAGE) }))
        .route("/loop", get(|| async { Redirect::temporary("/loop") }))
        .route("/scheme", get(|| async { Redirect::temporary("file:///etc/passwd") }))
        .route("/credentials", get(|| async { Redirect::temporary("http://user:pw@127.0.0.1/page") }))
        .route("/bare", get(|| async { StatusCode::FOUND }));
    let server = TestServer::start(router).await.unwrap();
    let fetcher = local(FetchPolicy { max_redirects: 3, ..quick() });
    let source = format!("{}/start", server.base_url);
    let document = fetcher.fetch(&source, false).await.unwrap();
    assert_eq!(document.source_uri(), source);
    assert_eq!(document.final_uri(), format!("{}/page", server.base_url));
    assert_eq!(
        document.redirects(),
        [format!("{}/middle", server.base_url), format!("{}/page", server.base_url)]
    );
    assert_eq!(document.attempts(), 3);
    for path in ["loop", "scheme", "credentials", "bare"] {
        assert!(fetcher.fetch(&format!("{}/{path}", server.base_url), false).await.is_err(), "{path}");
    }
    let strict = local(FetchPolicy { max_redirects: 1, ..quick() });
    assert!(strict.fetch(&source, false).await.is_err());
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_retries_are_bounded_and_limited_to_transient_statuses() {
    let calls = Arc::new(AtomicUsize::new(0));
    let state = Arc::clone(&calls);
    let missing = Arc::new(AtomicUsize::new(0));
    let missing_state = Arc::clone(&missing);
    let router = Router::new()
        .route(
            "/flaky",
            get(move || {
                let state = Arc::clone(&state);
                async move {
                    match state.fetch_add(1, Ordering::SeqCst) {
                        | 0 => (StatusCode::SERVICE_UNAVAILABLE, [(header::RETRY_AFTER, "0")]).into_response(),
                        | _ => html(PAGE),
                    }
                }
            }),
        )
        .route(
            "/missing",
            get(move || {
                let state = Arc::clone(&missing_state);
                async move {
                    state.fetch_add(1, Ordering::SeqCst);
                    StatusCode::NOT_FOUND
                }
            }),
        );
    let server = TestServer::start(router).await.unwrap();
    let fetcher = local(FetchPolicy { max_retries: 2, ..quick() });
    let document = fetcher.fetch(&format!("{}/flaky", server.base_url), false).await.unwrap();
    assert_eq!(document.attempts(), 2);
    assert_eq!(document.status_code(), 200);
    assert!(fetcher.fetch(&format!("{}/missing", server.base_url), false).await.is_err());
    assert_eq!(missing.load(Ordering::SeqCst), 1);
    calls.store(0, Ordering::SeqCst);
    let no_retry = local(quick());
    assert!(no_retry.fetch(&format!("{}/flaky", server.base_url), false).await.is_err());
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_success_records_cache_provenance() {
    let router = Router::new().route(
        "/page",
        get(|| async {
            (
                [
                    (header::CONTENT_TYPE, "text/html"),
                    (header::ETAG, "\"v1\""),
                    (header::LAST_MODIFIED, "Wed, 16 Dec 2026 00:00:00 GMT"),
                ],
                PAGE,
            )
                .into_response()
        }),
    );
    let server = TestServer::start(router).await.unwrap();
    let before = Timestamp::now();
    let document = local(quick()).fetch(&format!("{}/page", server.base_url), false).await.unwrap();
    assert_eq!(document.body(), PAGE);
    assert_eq!(document.entity_tag(), Some("\"v1\""));
    assert_eq!(document.last_modified(), Some("Wed, 16 Dec 2026 00:00:00 GMT"));
    assert_eq!(document.media_type(), "text/html");
    assert!(document.redirects().is_empty());
    assert!(document.retrieved_at() >= before);
    server.stop().await.unwrap();
}
#[tokio::test]
async fn test_slow_responses_time_out() {
    let router = Router::new().route(
        "/slow",
        get(|| async {
            sleep(Duration::from_secs(2)).await;
            html(PAGE)
        }),
    );
    let server = TestServer::start(router).await.unwrap();
    let fetcher = local(FetchPolicy {
        timeout: Duration::from_millis(100),
        ..quick()
    });
    let error = fetcher.fetch(&format!("{}/slow", server.base_url), false).await.unwrap_err();
    assert!(error.to_string().contains("timed out"), "{error}");
    server.stop().await.unwrap();
}
