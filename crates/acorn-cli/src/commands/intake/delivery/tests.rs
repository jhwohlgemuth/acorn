use super::*;

#[test]
fn test_selection_preserves_only_reviewed_ids_and_detects_tampering() {
    let snapshot = Snapshot {
        attempts: 0,
        available_at: "2026-01-01T00:00:00Z".into(),
        destination: "audit".into(),
        key: "first".into(),
        payload_sha256: "body".into(),
        summary: json!({"projectId":7}),
        state: "queued".into(),
        updated_at: "2026-01-01T00:00:00Z".into(),
    };
    let first = Candidate {
        origin: "https://callback.example".into(),
        snapshot: snapshot.clone(),
        target_sha256: "target".into(),
    };
    let second = Candidate {
        snapshot: Snapshot {
            key: "second".into(),
            ..snapshot
        },
        ..first.clone()
    };
    let plan = Plan {
        configuration_sha256: "binding".into(),
        records: vec![first, second],
        version: 1,
    };
    let sha256 = checksum(&serde_json::to_vec(&plan).unwrap());
    let mut envelope = Envelope {
        plan,
        sha256: sha256.clone(),
    };
    let chosen = envelope.selection(&sha256, &["second".into()], "binding").unwrap();
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen.first().unwrap().snapshot.key, "second");
    assert!(envelope.selection(&sha256, &["first".into(), "first".into()], "binding").is_err());
    assert!(envelope.selection(&sha256, &["first".into()], "changed-config").is_err());
    envelope.plan.records.first_mut().unwrap().target_sha256 = "different-target".into();
    assert!(envelope.selection(&sha256, &["first".into()], "binding").is_err());
}
#[test]
fn test_selection_rejects_changed_config_digest_and_unknown_ids() {
    let plan = Plan {
        configuration_sha256: "binding".into(),
        records: Vec::new(),
        version: 1,
    };
    let sha256 = checksum(&serde_json::to_vec(&plan).unwrap());
    let envelope = Envelope {
        plan,
        sha256: sha256.clone(),
    };
    assert!(envelope.selection(&sha256, &["unknown".into()], "binding").is_err());
    assert!(envelope.selection(&sha256, &[], "changed").is_err());
    assert!(envelope.selection("wrong", &[], "binding").is_err());
}
