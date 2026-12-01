use super::*;

fn prepared(directory: &Path) -> Prepared {
    let path = directory.join("settings.json");
    fs::write(&path, "before").unwrap();
    Prepared {
        path,
        before: "before".into(),
        content: "after".into(),
        models: Value::Null,
    }
}

#[test]
fn test_apply_preserves_original_backup_and_rejects_stale_or_cancelled_source() {
    let directory = tempfile::tempdir().unwrap();
    let ready = prepared(directory.path());
    let backup = ready.backup();
    let path = ready.path.clone();
    let review = ready.digest();
    ready.apply(&review, true, CancellationToken::new()).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "after");
    assert_eq!(fs::read_to_string(backup).unwrap(), "before");
    let stale = prepared(directory.path());
    let review = stale.digest();
    fs::write(&path, "changed").unwrap();
    assert!(stale.apply(&review, true, CancellationToken::new()).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "changed");
    let cancelled = prepared(directory.path());
    let review = cancelled.digest();
    let token = CancellationToken::new();
    token.cancel();
    assert!(cancelled.apply(&review, true, token).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "before");
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; uses only temporary offline settings"]
fn test_real_companion_merges_all_clients_without_touching_originals() {
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let directory = tempfile::tempdir().unwrap();
    let model = directory.path().join("Qwen-fixture-Q4_K_M.gguf");
    fs::write(&model, "GGUF").unwrap();
    for (target, original) in [
        (Target::Goose, "unrelated: retained-value\n"),
        (Target::LlamaSwap, "unrelated: retained-value\n"),
        (Target::Opencode, "{ // retained-comment\n \"username\": \"retained-value\" }"),
        (Target::Vscode, r#"[{"vendor":"other","name":"retained-value"}]"#),
    ] {
        let path = directory.path().join(target.arguments().2);
        fs::write(&path, original).unwrap();
        let prepared = Prepared::preview(
            &companion,
            &digest,
            target,
            core::slice::from_ref(&model),
            &path,
            CancellationToken::new(),
        )
        .unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), original);
        assert!(prepared.content.contains("retained-value"), "{target:?}");
        assert!(
            !prepared.content.contains("acorn-model-config"),
            "staging path leaked for {target:?}: {}",
            prepared.content
        );
        assert!(
            prepared.content.contains("Qwen-fixture"),
            "selected model missing for {target:?}: {}",
            prepared.content
        );
        if matches!(target, Target::Opencode) {
            assert!(prepared.content.contains("retained-comment"));
        }
        let backup = prepared.backup();
        let content = prepared.content.clone();
        let review = prepared.digest();
        prepared.apply(&review, true, CancellationToken::new()).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
        assert_eq!(fs::read_to_string(backup).unwrap(), original);
    }
}
