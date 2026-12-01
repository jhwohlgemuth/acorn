use super::*;

fn envelope() -> Envelope {
    let records = [("first", None), ("second", None), ("invalid", Some("Rejected".into()))]
        .into_iter()
        .map(|(id, disabled_reason)| Candidate {
            id: id.into(),
            label: id.into(),
            disabled_reason,
            kind: "notes".into(),
            evidence: json!({}),
            payload: json!({"id":id}),
        })
        .collect();
    let plan = Plan {
        binding: "source-and-database".into(),
        created: 1000,
        records,
        source: json!({}),
        version: 1,
    };
    let sha256 = checksum(&serde_json::to_vec(&plan).unwrap());
    Envelope { plan, sha256 }
}

#[test]
fn test_capture_selection_refuses_stale_changed_unknown_and_duplicate_items() {
    let mut captured = envelope();
    let ids = vec!["second".into()];
    let selected = captured.selection(&captured.sha256, "source-and-database", &ids, 1001).unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected.first().unwrap().id, "second");
    for ids in [
        vec![],
        vec!["missing".into()],
        vec!["invalid".into()],
        vec!["first".into(), "first".into()],
    ] {
        assert!(captured.selection(&captured.sha256, "source-and-database", &ids, 1001).is_err());
    }
    assert!(captured.selection(&captured.sha256, "changed-config-or-database", &ids, 1001).is_err());
    for time in [999, 1901] {
        assert!(captured.selection(&captured.sha256, "source-and-database", &ids, time).is_err());
    }
    captured.plan.records.get_mut(1).unwrap().payload = json!({"changed":true});
    assert!(captured.selection(&captured.sha256, "source-and-database", &ids, 1001).is_err());
}
#[cfg(unix)]
#[test]
fn test_database_binding_detects_replacement_without_binding_queue_contents() {
    let directory = acorn_host::fs::TempDir::create("acorn-reviewed-database").unwrap();
    let path = directory.path().join("operations.db");
    fs::write(&path, b"original").unwrap();
    let before = database_identity(&path).unwrap();
    fs::write(&path, b"queue contents changed").unwrap();
    assert_eq!(before, database_identity(&path).unwrap());
    let replacement = directory.path().join("replacement.db");
    fs::write(&replacement, b"replacement").unwrap();
    fs::rename(replacement, &path).unwrap();
    assert_ne!(before, database_identity(&path).unwrap());
}
#[test]
fn test_receipt_journal_preserves_completed_and_uncertain_items() {
    let directory = acorn_host::fs::TempDir::create("acorn-reviewed-receipts").unwrap();
    let path = directory.path().join("receipts.json");
    create(&path, b"{}").unwrap();
    let receipts = json!({"records":[{"id":"first","status":"admitted"},{"id":"second","status":"uncertain"}]});
    journal(&path, &receipts).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&read(&path, LIMIT).unwrap()).unwrap(), receipts);
    assert!(create(&path, b"overwrite").is_err());
}
