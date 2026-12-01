use super::*;
use serde_json::{json, Value};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    thread,
};

fn catalog(directory: &Path) -> Value {
    let name = "acorn-desktop-1.2.3-linux-aarch64.deb";
    fs::write(directory.join(name), b"accepted desktop bytes").unwrap();
    let mut value: Value = serde_json::from_str(include_str!("../../../../crates/acorn-desktop/release/manifest.json")).unwrap();
    let row = value
        .get_mut("channels")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|row| row["channel"] == "debian")
        .unwrap();
    row["state"] = json!("available");
    row["artifacts"] = json!([{"architecture":"aarch64","companion_sha256":"a".repeat(64),"daemon_sha256":"b".repeat(64),"frontend_sha256":"c".repeat(64),"revision":"d".repeat(40),"sha256":format!("{:x}",Sha256::digest(b"accepted desktop bytes")),"signed_and_notarized":false,"skill_sha256":"e".repeat(64),"url":format!("{}/1.2.3/{name}",manifest::REGISTRY),"version":"1.2.3"}]);
    value
}

#[test]
fn test_public_download_requires_exact_bytes_without_credentials_or_redirects() {
    for (status, body, valid) in [(200, "accepted desktop bytes", true), (200, "different", false), (302, "", false)] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/artifact", listener.local_addr().unwrap());
        let server = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let request = BufReader::new(&stream)
                .lines()
                .map(|line| line.unwrap())
                .take_while(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join("\n")
                .to_ascii_lowercase();
            assert!(!request.contains("authorization:") && !request.contains("job-token:"));
            write!(
                stream,
                "HTTP/1.1 {status} Result\r\nContent-Length: {}\r\nConnection: close\r\nLocation: http://127.0.0.1:1/refused\r\n\r\n{body}",
                body.len()
            )
            .unwrap();
        });
        let file = ReleaseFile {
            bytes: 22,
            path: PathBuf::new(),
            sha256: format!("{:x}", Sha256::digest(b"accepted desktop bytes")),
            url,
        };
        assert_eq!(verify_public(&file).is_ok(), valid);
        server.join().unwrap();
    }
}
#[cfg(unix)]
#[test]
fn test_publication_review_refuses_symlinked_artifacts() {
    let directory = tempfile::tempdir().unwrap();
    let value = catalog(directory.path());
    let files = review(&value.to_string(), directory.path(), "1.2.3").unwrap();
    let path = &files.first().unwrap().path;
    let actual = directory.path().join("actual.deb");
    fs::rename(path, &actual).unwrap();
    std::os::unix::fs::symlink(actual, path).unwrap();
    assert!(review(&value.to_string(), directory.path(), "1.2.3").is_err());
}
#[test]
fn test_publication_review_requires_exact_local_bytes_and_accepted_catalog() {
    let directory = tempfile::tempdir().unwrap();
    let value = catalog(directory.path());
    let files = review(&value.to_string(), directory.path(), "1.2.3").unwrap();
    assert_eq!(files.len(), 1);
    fs::write(&files.first().unwrap().path, b"changed").unwrap();
    assert!(review(&value.to_string(), directory.path(), "1.2.3").is_err());
    assert!(review(
        include_str!("../../../../crates/acorn-desktop/release/manifest.json"),
        directory.path(),
        "1.2.3"
    )
    .is_err());
}
