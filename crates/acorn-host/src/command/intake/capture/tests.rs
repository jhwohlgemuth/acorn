use super::*;

#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; offline source inspection only"]
fn test_real_source_inspection_does_not_initialize_selected_database() {
    let companion = PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let directory = TempDir::create("acorn-capture-source-fixture").unwrap();
    let config = directory.path().join("config.json");
    fs::write(&config,json!({"folders":[{"id":"pilot","members":["scientist@example.org"]}],"options":{"powerAutomate":{"callback_destination":"pilot-flow","gitlab_project":"42","package":"automated-artifacts","intake":{"branch":"main"}}}}).to_string()).unwrap();
    let database = directory.path().join("operations.db");
    let original = b"Source inspection must not open SQLite";
    fs::write(&database, original).unwrap();
    let prepared = Prepared::select(
        &companion,
        &digest,
        &config,
        &database,
        Source {
            origin: "https://code.ornl.gov".into(),
            kind: "jsonl".into(),
            after: String::new(),
            before: String::new(),
        },
        CancellationToken::new(),
    )
    .unwrap();
    assert_eq!(prepared.view().pointer("/review/source/project").and_then(Value::as_u64), Some(42));
    assert_eq!(prepared.view().get("captured").and_then(Value::as_bool), Some(false));
    assert!(!prepared.directory.path().join("capture.json").exists());
    assert!(prepared
        .admit(&companion, &digest, &["unknown".into()], CancellationToken::new())
        .is_err());
    assert_eq!(fs::read(&database).unwrap(), original);
    assert!(!directory.path().join("operations.db-wal").exists());
}
