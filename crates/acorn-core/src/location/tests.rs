use super::*;
use proptest::{
    prelude::*,
    test_runner::{Config as ProptestConfig, FileFailurePersistence},
};

fn portable_path() -> impl Strategy<Value = String> {
    prop::collection::vec("[a-z][a-z0-9_-]{0,7}", 1..5).prop_map(|segments| segments.join("/"))
}
fn supported_uri() -> impl Strategy<Value = String> {
    ("[a-z][a-z0-9]{0,7}", 1_u16..=u16::MAX, portable_path()).prop_flat_map(|(host, port, path)| {
        prop_oneof![
            Just(format!("http://{host}.example.org:{port}/{path}")),
            Just(format!("https://{host}.example.org:{port}/{path}")),
            Just(format!("ssh://git@{host}.example.org:{port}/{path}")),
            Just(format!("file:/{path}")),
        ]
    })
}
proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct("tests/proptest-regressions/location/tests.txt"))),
        ..ProptestConfig::default()
    })]
    #[test]
    fn test_location_detailed_revision_round_trips_through_serde(uri in supported_uri(), revision in "[A-Za-z0-9._/-]{1,32}") {
        let value = serde_json::json!({"scheme": "https", "uri": uri, "revision": revision});
        let location = serde_json::from_value::<Location>(value).expect("generated detailed location should deserialize");
        let encoded = serde_json::to_value(&location).expect("generated detailed location should serialize");
        let decoded = serde_json::from_value::<Location>(encoded).expect("serialized detailed location should deserialize");
        prop_assert_eq!(decoded, location);
    }
    #[test]
    fn test_location_normalization_is_idempotent(path in portable_path()) {
        let decorated = format!("./{path}/../tail");
        let normalized = Location::from(decorated.as_str()).normalize();
        prop_assert_eq!(Location::from(normalized.as_str()).normalize(), normalized);
    }
    #[test]
    fn test_location_supported_values_round_trip_through_display(value in prop_oneof![portable_path(), supported_uri()]) {
        let location = Location::from(value.as_str());
        prop_assert_eq!(Location::from(location.to_string().as_str()), location);
    }
}
#[test]
fn test_default_repository_is_local_git() {
    assert!(Repository::default().is_local());
}
#[test]
fn test_location_classifies_and_normalizes_portable_paths_and_oci_references() {
    assert!(Location::from("model.gguf").is_path());
    assert!(Location::from("/models/model.gguf").is_absolute());
    assert!(Location::from("C:\\models\\model.gguf").is_absolute());
    assert_eq!(Location::from("docs/../README.md").normalize(), "README.md");
    assert!(Location::from("s3://bucket/key").is_s3());
    assert!(Location::from("registry.example.org/org/model:latest").is_oci_reference());
    assert!(!Location::from("https://example.org/model").is_local());
}
#[test]
fn test_location_classifies_non_loopback_http_locations() {
    assert!(Location::from("https://example.org/data").is_non_loopback_http_or_https());
    assert!(!Location::from("http://localhost/data").is_non_loopback_http_or_https());
    assert!(!Location::from("https://127.0.0.1/data").is_non_loopback_http_or_https());
    assert!(!Location::from("https://127.0.0.2/data").is_non_loopback_http_or_https());
    assert!(!Location::from("https://[::1]/data").is_non_loopback_http_or_https());
    assert!(!Location::from("https://").is_non_loopback_http_or_https());
    assert!(!Location::from("file:///tmp/data").is_non_loopback_http_or_https());
}
#[test]
fn test_location_detects_userinfo_only_in_the_authority() {
    assert!(Location::from("https://user:secret@example.com/mcp").has_userinfo());
    assert!(Location::from("https://user@example.com").has_userinfo());
    assert!(!Location::from("https://example.com/path@v1").has_userinfo());
    assert!(!Location::from("relative/path").has_userinfo());
}
#[test]
fn test_location_identifies_canonical_repository_paths() {
    assert!(Location::from("docs/report.json").is_canonical_repository_path());
    for path in [
        "",
        "/absolute.json",
        "../secret.json",
        "docs\\report.json",
        "docs//report.json",
        "C:/report.json",
    ] {
        assert!(!Location::from(path).is_canonical_repository_path(), "accepted {path}");
    }
}
#[test]
fn test_location_preserves_registry_ports_and_ipv6() {
    assert_eq!(
        Location::from("registry.example.org/org/model:latest").registry().as_deref(),
        Some("registry.example.org")
    );
    assert_eq!(Location::from("localhost:5000/org/model").registry().as_deref(), Some("localhost:5000"));
    assert_eq!(
        Location::from("[2001:db8::1]:5000/org/model:latest").registry().as_deref(),
        Some("[2001:db8::1]:5000")
    );
    assert_eq!(
        Location::from("https://registry.example.org:5000").registry().as_deref(),
        Some("registry.example.org:5000")
    );
    assert_eq!(
        Location::from("https://[2001:db8::1]:5000").registry().as_deref(),
        Some("[2001:db8::1]:5000")
    );
    assert_eq!(
        Location::from("oci://registry.example.org/org/model:latest").registry().as_deref(),
        Some("registry.example.org")
    );
    assert_eq!(Location::from("org/model:latest").registry(), None);
    assert_eq!(Location::from("docs/model.gguf").registry(), None);
    assert_eq!(Location::from("file:///tmp/registry.example.org/model:latest").registry(), None);
}
#[test]
fn test_location_preserves_ssh_uri_components_and_serialization() {
    let value = "ssh://git@example.org:2222/group/project.git";
    let location = Location::from(value);
    assert_eq!(location.scheme(), Scheme::SSH);
    assert_eq!(location.uri().as_deref(), Some(value));
    assert_eq!(location.host().as_deref(), Some("example.org"));
    assert_eq!(location.port(), Some(2222));
    assert_eq!(location.path().as_deref(), Some("/group/project.git"));
    let serialized = serde_json::to_string(&location).expect("location serializes");
    let round_trip: Location = serde_json::from_str(&serialized).expect("location deserializes");
    assert_eq!(round_trip, location);
}
#[test]
fn test_location_reads_windows_drive_paths_as_local_paths() {
    for path in [
        "C:/some/folder/index.json",
        "c:/some/folder/index.json",
        "C:\\some\\folder\\index.json",
        "C:/",
    ] {
        let location = Location::from(path);
        assert_eq!(location, Location::Simple(path.to_string()));
        assert_eq!(location.uri().as_deref(), Some(path));
        assert!(location.is_path(), "refused {path}");
    }
    for uri in ["s3:/bucket/key", "urn:isbn:0451450523", "x:relative"] {
        assert!(matches!(Location::from(uri), Location::Detailed { .. }), "accepted {uri} as a path");
    }
}
#[test]
fn test_location_reports_only_configured_revisions() {
    let detailed = serde_json::from_value::<Location>(serde_json::json!({
        "scheme": "https",
        "uri": "https://github.com/example/project",
        "revision": "release/v1"
    }))
    .expect("detailed location should deserialize");
    assert_eq!(detailed.revision(), Some("release/v1"));
    assert_eq!(Location::from("https://github.com/example/project").revision(), None);
}
#[test]
fn test_location_reports_public_hosts_like_the_browser_loader() {
    let public = [
        "https://github.com/o/r",
        "https://GitLab.Example.org/g/p",
        "https://8.8.8.8/g/p",
        "https://172.32.0.1/g/p",
    ];
    let refused = [
        "https://localhost/g/p",
        "https://intranet/g/p",
        "https://[::1]/g/p",
        "https://10.0.0.1/g/p",
        "https://127.0.0.1/g/p",
        "https://169.254.1.1/g/p",
        "https://172.16.0.1/g/p",
        "https://192.168.1.1/g/p",
        "https://0x7f.0.0.1/g/p",
        "https://0177.0.0.1/g/p",
        "https://127.1/g/p",
        "owner/repo",
    ];
    assert!(public.iter().all(|value| Location::from(*value).has_public_host()));
    assert!(refused.iter().all(|value| !Location::from(*value).has_public_host()));
}
#[test]
fn test_location_round_trips_supported_uri_schemes() {
    [
        ("file:///tmp/acorn.json", "file:/tmp/acorn.json", Scheme::File),
        ("http://user@example.org:8080/data", "http://user@example.org:8080/data", Scheme::HTTP),
        ("https://user@example.org:8443/data", "https://user@example.org:8443/data", Scheme::HTTPS),
        (
            "oci://registry.example.org/models/fixture:latest",
            "oci://registry.example.org/models/fixture:latest",
            Scheme::OCI,
        ),
        (
            "ssh://git@example.org:2222/group/project.git",
            "ssh://git@example.org:2222/group/project.git",
            Scheme::SSH,
        ),
    ]
    .into_iter()
    .for_each(|(value, canonical, scheme)| {
        let location = Location::from(value);
        assert_eq!(location.scheme(), scheme);
        assert_eq!(location.uri().as_deref(), Some(canonical));
    });
    assert_eq!(serde_json::to_string(&Scheme::SSH).expect("serialize SSH scheme"), "\"ssh\"");
    assert_eq!(serde_json::from_str::<Scheme>("\"ssh\"").expect("deserialize SSH scheme"), Scheme::SSH);
    assert!(Scheme::from("oci").is_oci());
    assert_eq!(Location::from("s3://bucket/key").scheme(), Scheme::S3);
    assert_eq!(serde_json::to_string(&Scheme::S3).expect("serialize S3 scheme"), "\"s3\"");
}
#[test]
fn test_repository_classification_requires_provider_domain() {
    let github = Repository::from_remote("https://github.com/openai/codex", "gitlab.com").expect("GitHub repository");
    assert!(github.is_git_hub());
    assert_eq!(github.project_path().as_deref(), Some("openai/codex"));
    assert!(Repository::from_remote("https://example.org/group/project", "gitlab.com").is_none());
}
#[test]
fn test_repository_gitlab_builder() {
    let repository = Repository::gitlab().location(Location::from("https://gitlab.com/group/project")).call();
    assert!(repository.is_gitlab());
    assert_eq!(repository.project_path().as_deref(), Some("group/project"));
}
#[test]
fn test_repository_raw_url_uses_exact_version() {
    let repository = Repository::from_remote("https://github.com/example/project", "gitlab.com").expect("GitHub repository");
    assert_eq!(
        repository.raw_url("metadata/activity.json".to_string(), Some("abc123")),
        Some("https://raw.githubusercontent.com/example/project/abc123/metadata/activity.json".to_string())
    );
}
