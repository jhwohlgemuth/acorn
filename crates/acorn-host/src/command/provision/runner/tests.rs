use super::*;

fn request() -> Request {
    Request {
        consent: false,
        description: "Research runner".into(),
        name: "acorn-runner".into(),
        origin: "https://code.ornl.gov".into(),
        profile: "default".into(),
        project: 42,
        tags: vec!["acorn".into()],
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn test_preview_and_mutation_authority_are_separate() {
    let request = request();
    assert!(request.preview().is_ok());
    assert!(run(Path::new("missing"), "", &request, "token", CancellationToken::new())
        .unwrap_err()
        .contains("authorize"));
}
#[test]
fn test_runner_rejects_forged_targets_and_ambient_config() {
    for origin in [
        "http://code.ornl.gov",
        "https://user@code.ornl.gov",
        "https://code.ornl.gov/path",
        "https://code.ornl.gov?token=x",
    ] {
        assert!(Request {
            origin: origin.into(),
            ..request()
        }
        .validate()
        .is_err());
    }
    let mut value = serde_json::to_value(request()).unwrap();
    value.as_object_mut().unwrap().insert("config".into(), json!("/tmp/unreviewed.json"));
    assert!(serde_json::from_value::<Request>(value).is_err());
    assert!(Request {
        tags: vec!["tag,--untagged".into()],
        ..request()
    }
    .validate()
    .is_err());
}
