use super::*;

fn source() -> Request {
    Request {
        provider: Provider::Gitlab,
        origin: "https://gitlab.example".into(),
        repository: "group/project".into(),
        revision: "a".repeat(40),
        files: vec!["input.json".into()],
    }
}

#[tokio::test]
#[cfg(unix)]
async fn test_cancelled_apply_cleans_new_directory_and_preserves_neighbors() {
    let root = tempfile::tempdir().unwrap();
    let parent = fs::canonicalize(root.path()).unwrap();
    fs::write(parent.join("keep"), b"unchanged").unwrap();
    let plan = Plan {
        version: 1,
        source: source(),
        files: vec![File {
            path: "input.json".into(),
            bytes: Some(4),
            sha256: Some("b".repeat(64)),
        }],
        license: None,
    };
    let cancellation = CancellationToken::new();
    cancellation.cancel();
    let failure = apply(&plan, &plan.digest().unwrap(), &parent, "new", None, false, cancellation)
        .await
        .unwrap_err();
    assert!(failure.contains("cancelled"));
    assert!(!parent.join("new").exists());
    assert_eq!(fs::read(parent.join("keep")).unwrap(), b"unchanged");
    assert!(apply(&plan, &"0".repeat(64), &parent, "new", None, false, CancellationToken::new())
        .await
        .is_err());
    assert!(!parent.join("new").exists());
}
#[test]
fn test_destination_refuses_existing_paths_and_unsafe_names() {
    let root = tempfile::tempdir().unwrap();
    assert!(destination(root.path(), "new").is_ok());
    fs::create_dir(root.path().join("new")).unwrap();
    assert!(destination(root.path(), "new").is_err());
    assert!(destination(root.path(), "../escape").is_err());
    #[cfg(unix)]
    assert!(available_bytes(root.path()).unwrap() > 0);
    #[cfg(not(unix))]
    assert!(available_bytes(root.path()).is_err());
}
#[test]
fn test_model_evidence_is_pinned_public_and_complete() {
    let mut source = source();
    source.provider = Provider::Huggingface;
    source.origin = "https://huggingface.co".into();
    source.files = vec!["model.gguf".into()];
    let value = json!({"sha":source.revision,"private":false,"gated":false,"cardData":{"license":"mit"},"siblings":[{"rfilename":"model.gguf","size":4,"lfs":{"sha256":"b".repeat(64)}}]});
    let plan = model_plan(source.clone(), &value).unwrap();
    assert_eq!(plan.ready_bytes().unwrap(), 4);
    let mut changed = value.clone();
    changed.as_object_mut().unwrap().insert("sha".into(), json!("c".repeat(40)));
    assert!(model_plan(source, &changed).is_err());
}
#[test]
fn test_plan_digest_binds_evidence_and_missing_evidence_disables_transfer() {
    let mut plan = Plan {
        version: 1,
        source: source(),
        files: vec![File {
            path: "input.json".into(),
            bytes: Some(4),
            sha256: Some("b".repeat(64)),
        }],
        license: None,
    };
    let initial = plan.digest().unwrap();
    assert_eq!(plan.ready_bytes().unwrap(), 4);
    plan.files.first_mut().unwrap().bytes = None;
    assert_ne!(initial, plan.digest().unwrap());
    assert!(plan.ready_bytes().is_err());
}
#[test]
fn test_request_rejects_escape_collisions_and_mutable_revisions() {
    for paths in [
        vec!["../escape"],
        vec!["A", "a"],
        vec!["one", "one/two"],
        vec!["one//two"],
        vec!["one%2Ftwo"],
    ] {
        let mut value = source();
        value.files = paths.into_iter().map(str::to_string).collect();
        assert!(value.validate().is_err());
    }
    let mut value = source();
    value.revision = "main".into();
    assert!(value.validate().is_err());
}
