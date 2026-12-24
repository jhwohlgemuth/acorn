use crate::http::{redact_url, AllowedAuthorities, HttpClient, HttpError, HttpPolicy, ProbeMethod};
use axum::{
    http::{header::LOCATION, StatusCode},
    routing::{get, head},
    Router,
};
use core::time::Duration;
#[cfg(feature = "netrc")]
use reqwest::header::{HeaderMap, HeaderValue};
#[cfg(feature = "netrc")]
use reqwest::Method;
use url::Url;

async fn serve(app: Router) -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind test server");
    let address = listener.local_addr().expect("test server address");
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.expect("serve test application");
    });
    (format!("http://{address}"), task)
}

#[test]
fn authority_matching_is_exact_and_port_aware() {
    let allowed = AllowedAuthorities::parse(["example.org", "api.example.org:8443", "[::1]:8080"]).expect("allow list");
    assert!(allowed.allows(&Url::parse("https://example.org/path").expect("URL")));
    assert!(allowed.allows(&Url::parse("https://api.example.org:8443/path").expect("URL")));
    assert!(allowed.allows(&Url::parse("http://[::1]:8080/path").expect("URL")));
    assert!(!allowed.allows(&Url::parse("https://example.org.evil.test/path").expect("URL")));
    assert!(!allowed.allows(&Url::parse("https://api.example.org/path").expect("URL")));
}
#[test]
fn diagnostics_remove_secrets() {
    let value = redact_url("https://user:secret@example.org/path?token=secret#fragment");
    assert_eq!(value, "https://example.org/path");
    assert!(!value.contains("secret"));
    assert!(!value.contains("token"));
}
#[test]
fn explicit_default_port_matches_an_implicit_url_port() {
    let allowed = AllowedAuthorities::parse(["example.org:443"]).expect("allow list");
    assert!(allowed.allows(&Url::parse("https://example.org/path").expect("URL")));
}
#[tokio::test]
async fn probe_falls_back_to_a_bounded_get() {
    let app = Router::new().route("/probe", head(|| async { StatusCode::METHOD_NOT_ALLOWED }).get(|| async { "available" }));
    let (base, task) = serve(app).await;
    let authority = base.trim_start_matches("http://");
    let allowed = AllowedAuthorities::parse([authority]).expect("allow list");
    let client = HttpClient::new(HttpPolicy::new().with_allowed_authorities(allowed)).expect("HTTP client");
    let probe = client.probe(&format!("{base}/probe")).await.expect("probe");
    assert_eq!(probe.method, ProbeMethod::Get);
    task.abort();
}
#[tokio::test]
async fn redirect_targets_are_revalidated() {
    let app = Router::new().route(
        "/redirect",
        get(|| async { (StatusCode::FOUND, [(LOCATION, "http://localhost.evil.invalid/secret?token=value")]) }),
    );
    let (base, task) = serve(app).await;
    let authority = base.trim_start_matches("http://");
    let allowed = AllowedAuthorities::parse([authority]).expect("allow list");
    let client = HttpClient::new(HttpPolicy::new().with_allowed_authorities(allowed)).expect("HTTP client");
    let error = client
        .get_bytes(&format!("{base}/redirect"))
        .await
        .expect_err("redirect must be rejected");
    assert!(matches!(
        error,
        HttpError::Request {
            kind: "redirect rejected",
            ..
        }
    ));
    assert!(!error.to_string().contains("token=value"));
    task.abort();
}
#[tokio::test]
async fn request_timeout_is_enforced() {
    let app = Router::new().route(
        "/slow",
        get(|| async {
            tokio::time::sleep(Duration::from_millis(200)).await;
            "late"
        }),
    );
    let (base, task) = serve(app).await;
    let client = HttpClient::new(HttpPolicy::new().with_timeout(Duration::from_millis(20))).expect("HTTP client");
    let result = client.get_bytes(&format!("{base}/slow")).await;
    assert!(matches!(
        result,
        Err(HttpError::Request {
            kind: "request timed out",
            ..
        })
    ));
    task.abort();
}
#[tokio::test]
async fn response_limit_is_enforced() {
    let (base, task) = serve(Router::new().route("/large", get(|| async { "too large" }))).await;
    let client = HttpClient::new(HttpPolicy::new().with_max_response_bytes(3)).expect("HTTP client");
    let result = client.get_bytes(&format!("{base}/large")).await;
    assert!(matches!(result, Err(HttpError::ResponseTooLarge { .. })));
    task.abort();
}
#[tokio::test]
async fn test_policy_without_proxy_connects_directly() {
    const CHILD: &str = "ACORN_TEST_PROXY_CHILD";
    if std::env::var_os(CHILD).is_some() {
        let (base, task) = serve(Router::new().route("/", get(|| async { "direct" }))).await;
        let direct = HttpClient::new(HttpPolicy::new().without_proxy()).expect("direct client");
        assert_eq!(direct.get_bytes(&base).await.expect("direct reply"), b"direct");
        let proxied = HttpClient::new(HttpPolicy::new()).expect("proxied client");
        assert!(proxied.get_bytes(&base).await.is_err(), "The unreachable proxy is used by default");
        task.abort();
    } else {
        // Proxy variables are read per process, so the check runs in one of its own.
        let status = std::process::Command::new(std::env::current_exe().expect("test binary"))
            .args(["--exact", "tests::http::test_policy_without_proxy_connects_directly"])
            .env(CHILD, "1")
            .env("HTTP_PROXY", "http://127.0.0.1:1")
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .status();
        assert!(status.expect("run test binary").success());
    }
}
#[cfg(feature = "netrc")]
#[tokio::test]
async fn test_request_with_headers_strips_custom_credentials_on_redirect() {
    let destination_app = Router::new().route(
        "/final",
        get(|headers: axum::http::HeaderMap| async move {
            format!(
                "{}|{}",
                headers.get("x-api-key").and_then(|value| value.to_str().ok()).unwrap_or_default(),
                headers.get("x-trace-id").and_then(|value| value.to_str().ok()).unwrap_or_default()
            )
        }),
    );
    let (destination, destination_task) = serve(destination_app).await;
    let location = format!("{destination}/final");
    let source_app = Router::new().route(
        "/start",
        get(move || {
            let location = location.clone();
            async move { (StatusCode::FOUND, [(LOCATION, location)]) }
        }),
    );
    let (source, source_task) = serve(source_app).await;
    let client = HttpClient::new(HttpPolicy::new()).expect("HTTP client");
    let mut headers = HeaderMap::new();
    headers.insert("x-api-key", HeaderValue::from_static("private-token"));
    headers.insert("x-trace-id", HeaderValue::from_static("public-trace"));
    let response = client
        .request_with_headers(Method::GET, &format!("{source}/start"), headers)
        .await
        .expect("redirected response");
    assert_eq!(response.text().await.expect("response body"), "|public-trace");
    source_task.abort();
    destination_task.abort();
}

#[cfg(feature = "netrc")]
pub(crate) mod netrc {
    use crate::http::{AllowedAuthorities, HttpClient, HttpError, HttpPolicy, ProbeMethod};
    use crate::netrc::Netrc;
    use alloc::sync::Arc;
    use reqwest::header::{HeaderMap, AUTHORIZATION, COOKIE, RANGE};
    use reqwest::{Client, Method};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
    use tokio_rustls::rustls::{self, ClientConfig, RootCertStore, ServerConfig};
    use tokio_rustls::TlsAcceptor;

    pub(crate) const CA: &[u8] = include_bytes!("fixtures/netrc/ca.der");
    const CERT: &[u8] = include_bytes!("fixtures/netrc/cert.der");
    const KEY: &[u8] = include_bytes!("fixtures/netrc/key.der");

    fn client(initial: &str, records: &Netrc) -> HttpClient {
        client_with_policy(initial, records, HttpPolicy::new())
    }
    fn client_with_policy(initial: &str, records: &Netrc, policy: HttpPolicy) -> HttpClient {
        let root = reqwest::Certificate::from_der(CA).expect("fixture root");
        HttpClient::with_netrc(policy.with_root_certificate(root).with_root_certificates_only(), records, initial).expect("selected HTTPS origin")
    }
    pub(crate) fn ok() -> String {
        "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".to_string()
    }
    pub(crate) fn redirect(location: &str) -> String {
        format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
    }
    pub(crate) async fn serve<R: AsRef<[u8]> + Send + 'static>(responses: Vec<R>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind TLS fixture");
        let port = listener.local_addr().expect("TLS fixture address").port();
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("TLS protocols")
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(CERT.to_vec())],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(KEY.to_vec())),
            )
            .expect("TLS fixture certificate");
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let task = tokio::spawn(async move {
            let mut requests = Vec::new();
            for response in responses {
                let (socket, _) = listener.accept().await.expect("accept TLS fixture");
                let mut stream = acceptor.accept(socket).await.expect("TLS handshake");
                let mut bytes = Vec::new();
                loop {
                    let mut chunk = [0_u8; 1024];
                    let read = stream.read(&mut chunk).await.expect("read request");
                    bytes.extend_from_slice(chunk.get(..read).unwrap_or_default());
                    if read == 0 || bytes.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }
                requests.push(String::from_utf8_lossy(&bytes).into_owned());
                stream.write_all(response.as_ref()).await.expect("write response");
                stream.flush().await.expect("flush response");
            }
            requests
        });
        (format!("https://localhost:{port}"), task)
    }
    fn tls_client() -> Client {
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from(CA.to_vec())).expect("fixture root");
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("TLS protocols")
            .with_root_certificates(roots)
            .with_no_client_auth();
        Client::builder()
            .use_preconfigured_tls(config)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("trusted TLS client")
    }
    #[tokio::test]
    async fn test_concurrent_contexts_keep_separate_credentials() {
        let (first_source, first_task) = serve(vec![ok()]).await;
        let (second_source, second_task) = serve(vec![ok()]).await;
        let first_records = Netrc::parse("machine localhost login alice password first").expect("fixture");
        let second_records = Netrc::parse("machine localhost login bob password second").expect("fixture");
        let first = client(&first_source, &first_records);
        let second = client(&second_source, &second_records);
        let first_url = format!("{first_source}/one");
        let second_url = format!("{second_source}/two");
        let (first_response, second_response) = tokio::join!(
            first.request_with_headers(Method::GET, &first_url, HeaderMap::new()),
            second.request_with_headers(Method::GET, &second_url, HeaderMap::new())
        );
        assert!(first_response.expect("first response").status().is_success());
        assert!(second_response.expect("second response").status().is_success());
        let first_requests = first_task.await.expect("first capture");
        let second_requests = second_task.await.expect("second capture");
        assert!(first_requests
            .first()
            .expect("first request")
            .contains("authorization: Basic YWxpY2U6Zmlyc3Q="));
        assert!(second_requests
            .first()
            .expect("second request")
            .contains("authorization: Basic Ym9iOnNlY29uZA=="));
    }
    #[tokio::test]
    async fn test_explicit_headers_are_stripped_on_origin_change() {
        let (destination, destination_task) = serve(vec![ok()]).await;
        let (source, source_task) = serve(vec![redirect(&format!("{destination}/final"))]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, "Bearer provider".parse().expect("authorization"));
        headers.insert(COOKIE, "session=private".parse().expect("cookie"));
        headers.insert("x-trace", "safe".parse().expect("trace"));
        let response = client(&source, &records)
            .request_with_headers(Method::GET, &format!("{source}/start"), headers)
            .await
            .expect("redirect response");
        assert!(response.status().is_success());
        let first = source_task.await.expect("source capture");
        let second = destination_task.await.expect("destination capture");
        let first = first.first().expect("source request");
        let second = second.first().expect("destination request");
        assert!(first.contains("authorization: Bearer provider"));
        assert!(first.contains("cookie: session=private"));
        assert!(!second.to_ascii_lowercase().contains("authorization:"));
        assert!(!second.to_ascii_lowercase().contains("cookie:"));
        assert!(second.contains("x-trace: safe"));
    }

    #[cfg(feature = "download")]
    #[tokio::test]
    async fn test_explicit_url_auth_does_not_turn_into_netrc_after_redirect() {
        let (source, task) = serve(vec![redirect("/final"), ok()]).await;
        let explicit = source.replacen("https://", "https://bob:other@", 1);
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let response = client(&source, &records)
            .get_bytes(&format!("{explicit}/start"))
            .await
            .expect("redirect response");
        assert_eq!(response, b"ok");
        let requests = task.await.expect("request capture");
        assert!(requests.first().expect("initial request").contains("authorization: Basic Ym9iOm90aGVy"));
        assert!(!requests.get(1).expect("redirect request").to_ascii_lowercase().contains("authorization:"));
    }
    #[tokio::test]
    async fn test_https_download_uses_selected_client() {
        use crate::download::{download_to, DownloadExpectation};

        let (source, task) = serve(vec![ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let directory = tempfile::tempdir().expect("download directory");
        let destination = directory.path().join("artifact");
        let receipt = download_to(
            &client(&source, &records),
            &format!("{source}/artifact"),
            &destination,
            DownloadExpectation::new(),
        )
        .await
        .expect("verified download");
        assert_eq!(receipt.bytes, 2);
        assert_eq!(std::fs::read(destination).expect("installed bytes"), b"ok");
        assert!(task
            .await
            .expect("request capture")
            .first()
            .expect("request")
            .contains("authorization: Basic YWxpY2U6c2VjcmV0"));
    }
    #[tokio::test]
    async fn test_https_explicit_url_credentials_take_precedence() {
        let (source, task) = serve(vec![ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let explicit = source.replacen("https://", "https://bob:other@", 1);
        let response = client(&source, &records)
            .get_bytes(&format!("{explicit}/resource"))
            .await
            .expect("explicit credential response");
        assert_eq!(response, b"ok");
        let requests = task.await.expect("request capture");
        let authorization = requests
            .first()
            .expect("request")
            .lines()
            .filter(|line| line.to_ascii_lowercase().starts_with("authorization:"))
            .collect::<Vec<_>>();
        assert_eq!(authorization.len(), 1);
        assert_eq!(
            authorization.first().map(|header| header.trim_end()),
            Some("authorization: Basic Ym9iOm90aGVy")
        );
    }
    #[tokio::test]
    async fn test_https_probe_fallback_keeps_scoped_credentials() {
        let (source, task) = serve(vec![
            "HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
            ok(),
        ])
        .await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let probe = client(&source, &records).probe(&format!("{source}/probe")).await.expect("probe fallback");
        assert_eq!(probe.method, ProbeMethod::Get);
        let requests = task.await.expect("probe capture");
        assert!(requests
            .iter()
            .all(|request| request.to_ascii_lowercase().contains("authorization: basic")));
        assert!(requests.get(1).expect("GET fallback").to_ascii_lowercase().contains("range: bytes=0-0"));
    }
    #[tokio::test]
    async fn test_https_redirect_rejects_downgrade_without_secret_diagnostic() {
        let (source, task) = serve(vec![redirect("http://localhost:9/unsafe?token=secret")]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let failure = client(&source, &records)
            .get_bytes(&format!("{source}/start"))
            .await
            .expect_err("downgrade rejected");
        assert!(matches!(
            failure,
            HttpError::Request {
                kind: "redirect rejected",
                ..
            }
        ));
        assert!(!failure.to_string().contains("secret"));
        assert_eq!(task.await.expect("source capture").len(), 1);
    }
    #[tokio::test]
    async fn test_https_redirect_respects_authority_policy() {
        let (destination, destination_task) = serve(vec![ok()]).await;
        let (source, source_task) = serve(vec![redirect(&format!("{destination}/final"))]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let authority = source.trim_start_matches("https://");
        let policy = HttpPolicy::new().with_allowed_authorities(AllowedAuthorities::parse([authority]).expect("source authority"));
        let selected = client_with_policy(&source, &records, policy);
        let failure = selected.get_bytes(&format!("{source}/start")).await.expect_err("destination denied");
        assert!(matches!(
            failure,
            HttpError::Request {
                kind: "redirect rejected",
                ..
            }
        ));
        assert_eq!(source_task.await.expect("source capture").len(), 1);
        destination_task.abort();
    }
    #[tokio::test]
    async fn test_https_redirect_strips_credentials_on_origin_change() {
        let (destination, destination_task) = serve(vec![ok()]).await;
        let (source, source_task) = serve(vec![redirect(&format!("{destination}/final"))]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let response = client(&source, &records)
            .get_bytes(&format!("{source}/start"))
            .await
            .expect("cross-origin response");
        assert_eq!(response, b"ok");
        let source_requests = source_task.await.expect("source capture");
        let destination_requests = destination_task.await.expect("destination capture");
        assert!(source_requests
            .first()
            .expect("source request")
            .contains("authorization: Basic YWxpY2U6c2VjcmV0"));
        assert!(!destination_requests
            .first()
            .expect("destination request")
            .to_ascii_lowercase()
            .contains("authorization:"));
    }
    #[tokio::test]
    async fn test_https_repeated_request_preserves_scoped_credentials() {
        let unavailable = "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string();
        let (source, task) = serve(vec![unavailable, ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let selected = client(&source, &records);
        assert!(matches!(
            selected.get_bytes(&format!("{source}/resource")).await,
            Err(HttpError::Status { .. })
        ));
        assert_eq!(
            selected.get_bytes(&format!("{source}/resource")).await.expect("subsequent request"),
            b"ok"
        );
        let requests = task.await.expect("request capture");
        assert!(requests.iter().all(|request| request.contains("authorization: Basic YWxpY2U6c2VjcmV0")));
    }
    #[tokio::test]
    async fn test_https_same_origin_redirect_retains_credentials() {
        let (source, task) = serve(vec![redirect("/final"), ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let response = client(&source, &records)
            .get_bytes(&format!("{source}/start"))
            .await
            .expect("same-origin response");
        assert_eq!(response, b"ok");
        let requests = task.await.expect("request capture");
        assert_eq!(requests.len(), 2);
        assert!(requests.iter().all(|request| request.contains("authorization: Basic YWxpY2U6c2VjcmV0")));
    }
    #[cfg(feature = "source")]
    #[tokio::test]
    async fn test_https_source_read_uses_selected_client() {
        use crate::source::{read_bytes, SourcePolicy};
        use acorn_core::Location;

        let (source, task) = serve(vec![ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let location = Location::from(format!("{source}/resource").as_str());
        assert_eq!(
            read_bytes(&client(&source, &records), &location, SourcePolicy::new())
                .await
                .expect("source read"),
            b"ok"
        );
        assert!(task
            .await
            .expect("request capture")
            .first()
            .expect("request")
            .contains("authorization: Basic YWxpY2U6c2VjcmV0"));
    }
    #[tokio::test]
    async fn test_https_without_matching_entry_remains_anonymous() {
        let (source, task) = serve(vec![ok()]).await;
        let records = Netrc::parse("machine other.example login alice password secret").expect("fixture");
        assert_eq!(
            client(&source, &records)
                .get_bytes(&format!("{source}/resource"))
                .await
                .expect("anonymous response"),
            b"ok"
        );
        assert!(!task
            .await
            .expect("request capture")
            .first()
            .expect("request")
            .to_ascii_lowercase()
            .contains("authorization:"));
    }
    #[tokio::test]
    async fn test_origin_scopes_credentials() {
        let (source, source_task) = serve(vec![ok()]).await;
        let (other, other_task) = serve(vec![ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let selected = client(&source, &records);
        assert_eq!(selected.get_bytes(&format!("{source}/archive")).await.expect("same origin"), b"ok");
        assert_eq!(selected.get_bytes(&format!("{other}/archive")).await.expect("other port"), b"ok");
        let source_requests = source_task.await.expect("source capture");
        let other_requests = other_task.await.expect("other port capture");
        assert!(source_requests
            .first()
            .expect("source request")
            .contains("authorization: Basic YWxpY2U6c2VjcmV0"));
        assert!(!other_requests
            .first()
            .expect("other port request")
            .to_ascii_lowercase()
            .contains("authorization:"));
        assert!(HttpClient::with_netrc(HttpPolicy::new(), &records, "http://localhost/archive").is_err());
    }
    #[tokio::test]
    async fn test_stream_headers_preserve_range_and_explicit_auth_precedence() {
        let (source, task) = serve(vec![ok(), ok()]).await;
        let records = Netrc::parse("machine localhost login alice password secret").expect("fixture");
        let client = client(&source, &records);
        let range = HeaderMap::from_iter([(RANGE, "bytes=2-".parse().expect("range"))]);
        let explicit = HeaderMap::from_iter([(AUTHORIZATION, "Bearer provider".parse().expect("authorization"))]);
        let first = client
            .request_with_headers(Method::GET, &format!("{source}/range"), range)
            .await
            .expect("range response");
        let second = client
            .request_with_headers(Method::GET, &format!("{source}/provider"), explicit)
            .await
            .expect("explicit response");
        assert!(first.status().is_success() && second.status().is_success());
        let requests = task.await.expect("request capture");
        let first = requests.first().expect("range request");
        let second = requests.get(1).expect("provider request");
        assert!(first.contains("range: bytes=2-"));
        assert!(first.contains("authorization: Basic YWxpY2U6c2VjcmV0"));
        assert!(second.contains("authorization: Bearer provider"));
        assert!(!second.contains("Basic YWxpY2U6c2VjcmV0"));
    }
    #[tokio::test]
    async fn test_tls_fixture_connection() {
        let (source, task) = serve(vec![ok()]).await;
        let response = tls_client().get(format!("{source}/test")).send().await.expect("TLS fixture handshake");
        assert!(response.status().is_success());
        assert_eq!(task.await.expect("request capture").len(), 1);
    }
}
