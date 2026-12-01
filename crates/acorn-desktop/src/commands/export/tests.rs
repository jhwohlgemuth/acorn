use super::*;

fn artifact() -> Artifact {
    Artifact {
        bytes: b"%PDF-fixture".to_vec(),
        name: "fixture.pdf".into(),
        report: None,
    }
}

#[test]
fn test_binary_export_metadata_omits_preview() {
    let mut cache = ExportCache::default();
    let result = cache.store(artifact()).unwrap();
    assert!(result.get("preview").is_some_and(Value::is_null));
    assert_eq!(result.get("preview_truncated").and_then(Value::as_bool), Some(false));
    assert!(!result.to_string().contains("%PDF"));
}
#[test]
fn test_only_latest_generation_can_be_saved_once() {
    let mut cache = ExportCache::default();
    let first = cache.store(artifact()).unwrap().get("id").and_then(Value::as_u64).unwrap();
    let second = cache.store(artifact()).unwrap().get("id").and_then(Value::as_u64).unwrap();
    assert!(cache.take(first).is_err());
    assert_eq!(cache.take(second).unwrap().bytes, b"%PDF-fixture");
    assert!(cache.take(second).is_err());
}
#[test]
fn test_text_preview_preserves_utf8_and_complete_saved_artifact() {
    let mut cache = ExportCache::default();
    let text = format!("{}é end", "a".repeat(PREVIEW_LIMIT - 1));
    let result = cache
        .store(Artifact {
            bytes: text.as_bytes().to_vec(),
            name: "export.md".into(),
            report: None,
        })
        .unwrap();
    let preview = result.get("preview").and_then(Value::as_str).unwrap();
    assert_eq!(preview.len(), PREVIEW_LIMIT - 1);
    assert!(text.starts_with(preview));
    assert_eq!(result.get("preview_truncated").and_then(Value::as_bool), Some(true));
    assert_eq!(
        cache.take(result.get("id").and_then(Value::as_u64).unwrap()).unwrap().bytes,
        text.as_bytes()
    );
}
