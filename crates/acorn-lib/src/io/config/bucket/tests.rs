#![allow(clippy::expect_used)]
use super::*;
use crate::io::archive::DeterministicZipEntry;
use acorn_core::options::CommonRuntime;
use acorn_host::netrc::Netrc;
use alloc::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use tokio_rustls::rustls::{self, ServerConfig};
use tokio_rustls::TlsAcceptor;

const CA: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../acorn-host/src/tests/fixtures/netrc/ca.der"));
const CERT: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../acorn-host/src/tests/fixtures/netrc/cert.der"));
const KEY: &[u8] = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/../acorn-host/src/tests/fixtures/netrc/key.der"));

fn context(credentials: &Netrc) -> NetrcArchiveContext<'_> {
    let root = reqwest::Certificate::from_der(CA).expect("fixture root");
    NetrcArchiveContext::new(credentials).with_http_policy(
        HttpPolicy::new()
            .without_timeout()
            .with_root_certificate(root)
            .with_root_certificates_only(),
    )
}

fn options(output: &Path, offline: bool) -> BucketOptions {
    BucketOptions::init()
        .common(CommonRuntime {
            offline,
            quiet: true,
            ..CommonRuntime::default()
        })
        .extension(BucketExtension {
            no_local_database: true,
            ..BucketExtension::default()
        })
        .output(output.to_path_buf())
        .build()
}

fn archive(valid: bool) -> Vec<u8> {
    let payload = b"{}".to_vec();
    let digest = ring::digest::digest(&ring::digest::SHA256, &payload);
    let checksum = match valid {
        | true => data_encoding::HEXLOWER.encode(digest.as_ref()),
        | false => "0".repeat(64),
    };
    let entries = [
        ("bagit.txt", b"BagIt-Version: 1.0\nTag-File-Character-Encoding: UTF-8\n".to_vec()),
        ("manifest-sha256.txt", format!("{checksum}  data/activity.json\n").into_bytes()),
        ("data/activity.json", payload),
    ]
    .into_iter()
    .map(|(name, content)| DeterministicZipEntry::from_bytes(name, content, 0o644).expect("ZIP entry"))
    .collect::<Vec<_>>();
    let directory = tempfile::tempdir().expect("archive directory");
    let path = directory.path().join("bag.zip");
    DeterministicZipEntry::create(&path, &entries).expect("BagIt ZIP");
    std::fs::read(path).expect("archive bytes")
}

async fn serve(body: Vec<u8>) -> (String, tokio::task::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("TLS listener");
    let port = listener.local_addr().expect("TLS address").port();
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .expect("TLS protocols")
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(CERT.to_vec())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(KEY.to_vec())),
        )
        .expect("TLS certificate");
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let task = tokio::spawn(async move {
        let (socket, _) = listener.accept().await.expect("TLS connection");
        let mut stream = acceptor.accept(socket).await.expect("TLS handshake");
        let mut request = Vec::new();
        loop {
            let mut chunk = [0_u8; 1024];
            let read = stream.read(&mut chunk).await.expect("read request");
            request.extend_from_slice(chunk.get(..read).unwrap_or_default());
            if read == 0 || request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }
        let header = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
        stream.write_all(header.as_bytes()).await.expect("response header");
        stream.write_all(&body).await.expect("response body");
        stream.flush().await.expect("flush response");
        String::from_utf8_lossy(&request).into_owned()
    });
    (format!("https://localhost:{port}"), task)
}

#[tokio::test]
async fn test_netrc_archive_integrity_failure_preserves_destination() {
    let records = Netrc::parse("machine localhost login alice password secret").expect("credentials");
    let (base, task) = serve(archive(false)).await;
    let directory = tempfile::tempdir().expect("destination directory");
    let output = directory.path().join("output");
    std::fs::create_dir(&output).expect("output directory");
    std::fs::write(output.join("keep.txt"), b"keep").expect("sentinel");
    let failure = Sources::from(vec![SourceInput::Uri(format!("{base}/bag.zip"))])
        .download_with_netrc(&options(&output, false), None, &context(&records))
        .await
        .expect_err("invalid BagIt manifest");
    assert!(failure.to_string().to_ascii_lowercase().contains("checksum"));
    assert_eq!(std::fs::read(output.join("keep.txt")).expect("sentinel remains"), b"keep");
    assert!(!output.join("activity.json").exists());
    assert!(task.await.expect("request capture").contains("authorization: Basic"));
}
#[tokio::test]
async fn test_netrc_batch_rejects_offline_and_mixed_sources_before_effects() {
    let records = Netrc::parse("machine localhost login alice password secret").expect("credentials");
    let directory = tempfile::tempdir().expect("destination directory");
    let output = directory.path().join("output");
    let eligible = SourceInput::Uri("https://localhost:9/bag.zip".to_string());
    let offline_sources = Sources::from(vec![eligible.clone()]);
    assert!(offline_sources
        .validate_netrc_sources(true, None)
        .expect_err("offline preflight")
        .to_string()
        .contains("Offline"));
    let offline = offline_sources
        .download_with_netrc(&options(&output, true), None, &context(&records))
        .await
        .expect_err("offline rejected");
    assert!(offline.to_string().contains("Offline"));
    let mixed_sources = Sources::from(vec![eligible, SourceInput::Uri("https://localhost:9/repository".to_string())]);
    assert!(mixed_sources.validate_netrc_sources(false, None).is_err());
    let mixed = mixed_sources
        .download_with_netrc(&options(&output, false), None, &context(&records))
        .await
        .expect_err("mixed sources rejected");
    assert!(mixed.to_string().contains("HTTPS archive sources only"));
    let wrong_format = Sources::from(vec![SourceInput::Uri("https://localhost:9/bag.zip".to_string())])
        .download_with_netrc(&options(&output, false), Some(MimeType::Json), &context(&records))
        .await
        .expect_err("non-archive format rejected");
    assert!(wrong_format.to_string().contains("HTTPS archive sources only"));
    assert!(!output.exists());
}
#[tokio::test]
async fn test_netrc_inferred_and_forced_archive_downloads() {
    let records = Netrc::parse("machine localhost login alice password secret").expect("credentials");
    for (suffix, format) in [("/bag.zip?token=private", None), ("/opaque?token=private", Some(MimeType::Zip))] {
        let (base, task) = serve(archive(true)).await;
        let directory = tempfile::tempdir().expect("destination directory");
        let output = directory.path().join("output");
        let source = format!("{base}{suffix}");
        let count = Sources::from(vec![SourceInput::Uri(source)])
            .download_with_netrc(&options(&output, false), format, &context(&records))
            .await
            .expect("authenticated archive transfer");
        assert_eq!(count, 1);
        assert_eq!(std::fs::read(output.join("activity.json")).expect("published payload"), b"{}");
        assert!(task.await.expect("request capture").contains("authorization: Basic YWxpY2U6c2VjcmV0"));
    }
}
#[tokio::test]
async fn test_netrc_resolved_archive_redacts_query_from_provenance() {
    let records = Netrc::parse("machine localhost login alice password secret").expect("credentials");
    let (base, task) = serve(archive(true)).await;
    let directory = tempfile::tempdir().expect("destination directory");
    let output = directory.path().join("output");
    let source = format!("{base}/bag.zip?access_token=private");
    let resolved = SourceInput::Uri(source)
        .resolve_with_netrc(None, false, &context(&records))
        .await
        .expect("resolved archive");
    let expected_provenance = format!("{base}/bag.zip");
    assert_eq!(resolved.provenance.as_deref(), Some(expected_provenance.as_str()));
    assert_eq!(
        resolved
            .transfer(&options(&output, false), TransferPolicy::Download)
            .await
            .expect("transfer"),
        1
    );
    assert!(task.await.expect("request capture").contains("authorization: Basic"));
}
