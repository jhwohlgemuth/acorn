use super::*;

#[tokio::test]
async fn test_offline_reviewed_transfer_refuses_before_reading_source() {
    let result = run(
        &Reviewed::Plan {
            source: "/does-not-exist/source.json".into(),
        },
        true,
    )
    .await;
    assert!(result.unwrap_err().to_string().contains("offline"));
}
#[tokio::test]
async fn test_reviewed_apply_requires_separate_consent_before_file_access() {
    let result = apply(Path::new("/does-not-exist/plan.json"), "invalid", Path::new("/new-destination"), false).await;
    assert!(result.unwrap_err().to_string().contains("--consent"));
}
