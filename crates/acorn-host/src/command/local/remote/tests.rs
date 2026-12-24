use super::*;
use crate::tests::http::netrc::{ok, redirect, serve, CA};
use std::io::Write;

async fn fetched<R: AsRef<[u8]> + Send + 'static>(responses: Vec<R>) -> Result<Document, String> {
    let (origin, task) = serve(responses).await;
    let url = format!("{origin}/data");
    let result = transfer(&trusted(), &url, HeaderMap::new(), None, TIMEOUT, CancellationToken::new()).await;
    task.abort();
    result
}
fn gzipped(content: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(content).unwrap();
    encoder.finish().unwrap()
}
fn reply(headers: &str, body: &str) -> String {
    format!("HTTP/1.1 200 OK\r\n{headers}Connection: close\r\n\r\n{body}")
}
fn request() -> Request {
    Request {
        consent: true,
        format: Format::Txt,
        offline: false,
        profile: None,
        url: "https://example.org/document.txt".into(),
    }
}
fn trusted() -> HttpClient {
    let root = reqwest::Certificate::from_der(CA).unwrap();
    HttpClient::new(policy().with_root_certificate(root).with_root_certificates_only()).unwrap()
}

#[tokio::test]
async fn test_fetch_decodes_gzip_within_the_limit_and_refuses_other_encodings() {
    let encoded = |encoding: &str, body: &[u8]| {
        let headers = format!("Content-Encoding: {encoding}\r\nContent-Length: {}\r\n", body.len());
        [reply(&headers, "").as_bytes(), body].concat()
    };
    let document = fetched(vec![encoded("gzip", &gzipped(b"{}"))]).await.unwrap();
    assert_eq!(document.bytes, b"{}");
    for (response, expected) in [
        (encoded("GZIP", &gzipped(&vec![b'a'; LIMIT + 1])), "exceeds 2 MiB"),
        (encoded("gzip", &gzipped(b"")), "was empty"),
        (encoded("gzip", b"{}"), "could not be decompressed"),
        (encoded("br", b"{}"), "unsupported compressed form"),
        (encoded("gzip, br", b"{}"), "unsupported compressed form"),
    ] {
        let why = fetched(vec![response]).await.unwrap_err();
        assert!(why.contains(expected), "{expected}: {why}");
    }
}
#[tokio::test]
async fn test_fetch_refuses_redirects_errors_and_empty_or_oversized_replies() {
    let missing = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string();
    let oversized = "a".repeat(LIMIT + 1);
    for (responses, expected) in [
        (vec![redirect("/final"), ok()], "Redirects are refused"),
        (vec![missing], "refused this document request"),
        (vec![reply("Content-Length: 0\r\n", "")], "was empty"),
        (vec![reply(&format!("Content-Length: {}\r\n", LIMIT + 1), "")], "exceeds 2 MiB"),
        (vec![reply("", &oversized)], "exceeds 2 MiB"),
        (vec![reply("Content-Length: 9\r\n", "partial")], "interrupted"),
    ] {
        let why = fetched(responses).await.unwrap_err();
        assert!(why.contains(expected), "{expected}: {why}");
    }
}
#[tokio::test]
async fn test_fetch_returns_the_body_and_content_type() {
    let document = fetched(vec![reply("Content-Type: application/json\r\nContent-Length: 2\r\n", "{}")])
        .await
        .unwrap();
    assert_eq!(document.encoded(), json!({"content": "e30=", "contentType": "application/json"}));
    let largest = reply(&format!("Content-Length: {LIMIT}\r\n"), &"a".repeat(LIMIT));
    assert_eq!(fetched(vec![largest]).await.unwrap().bytes.len(), LIMIT);
    assert_eq!(fetched(vec![ok()]).await.unwrap().content_type, None);
}
#[tokio::test]
async fn test_fetch_stops_on_cancellation_and_timeout() {
    let silent = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("https://localhost:{}/data", silent.local_addr().unwrap().port());
    let client = trusted();
    let expired = transfer(&client, &url, HeaderMap::new(), None, Duration::from_millis(50), CancellationToken::new()).await;
    assert!(expired.unwrap_err().contains("timed out"));
    let token = CancellationToken::new();
    let (stopped, ()) = tokio::join!(transfer(&client, &url, HeaderMap::new(), None, TIMEOUT, token.clone()), async {
        tokio::time::sleep(Duration::from_millis(50)).await;
        token.cancel();
    });
    assert!(stopped.unwrap_err().contains("cancelled"));
}
#[tokio::test]
async fn test_offline_and_cancelled_capture_refuse_before_fetch() {
    let offline = Request { offline: true, ..request() };
    assert!(capture(&offline, None, CancellationToken::new()).await.unwrap_err().contains("offline"));
    let denied = Request { consent: false, ..request() };
    assert!(capture(&denied, None, CancellationToken::new()).await.is_err());
    let token = CancellationToken::new();
    token.cancel();
    assert!(capture(&request(), None, token).await.unwrap_err().contains("cancelled"));
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline captured-byte fixture"]
fn test_real_companion_discovers_identifiers_without_remote_fetch() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let result = gather(
        &companion,
        &digest,
        &request(),
        b"See doi:10.1000/182 for details.",
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(result.get("source").and_then(Value::as_str), Some("https://example.org/document.txt"));
    assert!(result.get("report").unwrap().to_string().contains("10.1000/182"));
    assert_eq!(
        result.pointer("/report/report/drafts/0/data/meta/doi/0").and_then(Value::as_str),
        Some("10.1000/182")
    );
    assert!(!result.to_string().contains("acorn-remote-gather"));
}
#[test]
fn test_source_consent_and_credentials_are_exact() {
    assert!(request().validate().is_ok());
    assert!(Request { consent: false, ..request() }.validate().is_err());
    assert!(Request { offline: true, ..request() }.validate().is_err());
    for url in [
        "file:///etc/passwd",
        "http://example.org",
        "https://user:secret@example.org",
        "https://example.org/#fragment",
    ] {
        assert!(Request {
            url: url.into(),
            ..request()
        }
        .validate()
        .is_err());
    }
    assert!(headers(&request(), Some("secret")).is_err());
    let private = Request {
        profile: Some("default".into()),
        ..request()
    };
    assert!(headers(&private, None).is_err());
    assert!(headers(&private, Some("fixture-secret"))
        .unwrap()
        .get("private-token")
        .unwrap()
        .is_sensitive());
}
