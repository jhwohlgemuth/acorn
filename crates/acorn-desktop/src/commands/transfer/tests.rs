use super::*;

#[test]
fn test_review_binds_native_destination_and_credential_profile() {
    let mut prepared = Prepared {
        plan: Plan {
            version: 1,
            source: transfer::Request {
                provider: Provider::Gitlab,
                origin: "https://gitlab.example".into(),
                repository: "group/project".into(),
                revision: "a".repeat(40),
                files: vec!["file.json".into()],
            },
            files: vec![transfer::File {
                path: "file.json".into(),
                bytes: Some(4),
                sha256: Some("b".repeat(64)),
            }],
            license: None,
        },
        profile: None,
        target: None,
    };
    let before = prepared.review().unwrap();
    prepared.target = Some(PathBuf::from("/tmp/new-folder"));
    assert_ne!(before, prepared.review().unwrap());
    let before = prepared.review().unwrap();
    prepared.profile = Some("research".into());
    assert_ne!(before, prepared.review().unwrap());
}
