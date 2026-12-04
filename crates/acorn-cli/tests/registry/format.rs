//! Direct format output compared with the shared native normalization operation.
use acorn::io::mcp::{format_acre, normalize_metadata_file, FormatPreviewInput, FormatStandard, InputReference};
use acorn_schema::standard::cff::Cff;
use acorn_schema::vocabulary::VocabularyFuzzyMode;
use assert_cmd::Command;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::thread;
use tempfile::tempdir;

fn orcid_response(request: &str) -> String {
    let person = match (request.contains("Jason"), request.contains("Audrey")) {
        | (true, false) => Some(("0000-0002-2057-9115", "Jason", "Wohlgemuth")),
        | (false, true) => Some(("0009-0005-5568-6526", "Audrey", "Carson")),
        | _ => None,
    };
    // An unexpected request gets a 404, so the enrichment assertions fail instead of the server thread panicking.
    let (status, body) = person.map_or_else(
        || ("404 Not Found", format!("unexpected ORCID request: {request}")),
        |(identifier, given_names, family_names)| {
            (
                "200 OK",
                format!(
                    r#"<expanded-search:expanded-search xmlns:expanded-search="http://www.orcid.org/ns/expanded-search" num-found="1"><expanded-search:expanded-result><expanded-search:orcid-id>{identifier}</expanded-search:orcid-id><expanded-search:given-names>{given_names}</expanded-search:given-names><expanded-search:family-names>{family_names}</expanded-search:family-names></expanded-search:expanded-result></expanded-search:expanded-search>"#
                ),
            )
        },
    );
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn test_direct_acre_format_matches_native_formatter() {
    let root = tempdir().expect("temporary root");
    let path = root.path().join(".acorn.jsonc");
    let original = include_str!("../../../../tests/fixtures/config/basic.jsonc");
    fs::write(&path, original).expect("fixture");
    let expected = format_acre(&path, original).expect("native ACRE formatting");
    let output = Command::cargo_bin("acorn")
        .expect("binary")
        .current_dir(root.path())
        .args(["--no-local-database", "format", ".acorn.jsonc", "--standard", "acre"])
        .output()
        .expect("direct format");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(fs::read_to_string(path).expect("formatted ACRE"), expected);
}
#[test]
fn test_direct_cff_format_matches_native_formatter() {
    let root = tempdir().expect("temporary root");
    let path = root.path().join("CITATION.cff");
    let original = include_str!("../../../../tests/fixtures/CITATION.cff");
    fs::write(&path, original).expect("fixture");
    let normalized = normalize_metadata_file::<Cff>(&path, VocabularyFuzzyMode::Strict).expect("native formatting");
    let output = Command::cargo_bin("acorn")
        .expect("binary")
        .current_dir(root.path())
        .args(["--no-local-database", "format", "CITATION.cff", "--standard", "cff"])
        .output()
        .expect("direct format");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let expected = if normalized.before == normalized.content {
        original
    } else {
        &normalized.content
    };
    assert_eq!(fs::read_to_string(path).expect("formatted CFF"), expected);
}
#[test]
fn test_direct_enriched_format_matches_native_preview() {
    let root = tempdir().expect("temporary root");
    let path = root.path().join("CITATION.cff");
    let original = include_str!("../../../../tests/fixtures/CITATION.cff")
        .lines()
        .filter(|line| !line.trim_start().starts_with("orcid:"))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&path, &original).expect("fixture");
    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback ORCID API");
    let domain = format!("http://{}", listener.local_addr().expect("loopback address"));
    let server = thread::spawn(move || {
        for _ in 0..4 {
            let (mut stream, _) = listener.accept().expect("ORCID request");
            let mut request = [0_u8; 2048];
            let count = stream.read(&mut request).expect("read ORCID request");
            let response = orcid_response(&String::from_utf8_lossy(request.get(..count).unwrap_or_default()));
            stream.write_all(response.as_bytes()).expect("write ORCID response");
        }
    });
    let (native, output) = temp_env::with_var("ORCID_SERVER_HOST", Some(domain.as_str()), || {
        let native = tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(
                FormatPreviewInput {
                    input: InputReference::File(PathBuf::from("CITATION.cff")),
                    standard: FormatStandard::CitationFileFormat,
                    enrich: true,
                    providers: Vec::new(),
                    fuzzy: VocabularyFuzzyMode::Strict,
                }
                .preview(root.path(), false),
            )
            .expect("native enrichment preview");
        let output = Command::cargo_bin("acorn")
            .expect("binary")
            .current_dir(root.path())
            .env("ORCID_SERVER_HOST", &domain)
            .args(["--no-local-database", "format", "CITATION.cff", "--standard", "cff", "--enrich"])
            .output()
            .expect("direct enrichment");
        (native, output)
    });
    server.join().expect("ORCID server");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let change = native.changes.first().expect("change");
    let expected = if change.diff.is_empty() { &original } else { &change.content };
    assert_eq!(fs::read_to_string(path).expect("enriched CFF"), expected.as_str());
}
#[tokio::test]
async fn test_direct_format_preview_matches_native_diff_without_writing() {
    let root = tempdir().expect("temporary root");
    let path = root.path().join(".acorn.jsonc");
    let original = format!("\n{}", include_str!("../../../../tests/fixtures/config/basic.jsonc"));
    fs::write(&path, &original).expect("fixture");
    let native = FormatPreviewInput {
        input: InputReference::File(PathBuf::from(".acorn.jsonc")),
        standard: FormatStandard::ApplicationConfigurationResearchEnablement,
        enrich: false,
        providers: Vec::new(),
        fuzzy: VocabularyFuzzyMode::Strict,
    }
    .preview(root.path(), true)
    .await
    .expect("native preview");
    let change = native.changes.first().expect("first change");
    assert!(!change.diff.is_empty());
    let source = path.display().to_string();
    let output = Command::cargo_bin("acorn")
        .expect("binary")
        .current_dir(root.path())
        .args(["--no-local-database", "format", &source, "--standard", "acre", "--dry-run", "--no-color"])
        .output()
        .expect("direct preview");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let diff_body = change.diff.splitn(3, '\n').nth(2).expect("diff body");
    assert!(String::from_utf8_lossy(&output.stdout).contains(diff_body));
    assert_eq!(fs::read_to_string(path).expect("unchanged ACRE"), original);
}
