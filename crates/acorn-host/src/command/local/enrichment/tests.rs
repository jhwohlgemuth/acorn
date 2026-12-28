use super::*;

#[test]
fn test_enrichment_refuses_unapproved_or_authenticated_lookups_before_execution() {
    let mut request = Request {
        consent: false,
        content: include_str!("../../../../../../tests/fixtures/report/baseline/watershed-sensing/index.json").into(),
        format: MimeType::Json,
        providers: vec![Provider::Ror],
        openalex_profile: None,
        orcid_profile: None,
    };
    assert!(request.validate().is_err());
    request.consent = true;
    assert!(request.validate().is_ok());
    request.providers = vec![Provider::OpenAlex];
    assert!(request.validate().is_err());
    request.openalex_profile = Some("research".into());
    assert!(request.validate().is_ok());
    assert_eq!(request.profiles(), vec![("https://api.openalex.org", "OPENALEX_API_KEY", "research")]);
    assert!(run_with_credentials(
        Path::new("missing"),
        "",
        &request,
        &[("ORCID_API_TOKEN", "wrong-provider")],
        CancellationToken::new()
    )
    .unwrap_err()
    .contains("exact selected protected credentials"));
    request.providers.clear();
    assert!(request.validate().is_err());
}
#[test]
#[ignore = "requires ACORN_DESKTOP_TEST_COMPANION; CiteAs fixture has no identifiers and makes no provider request"]
fn test_real_empty_lookup_preserves_original_and_returns_reviewable_copy() {
    let companion = std::path::PathBuf::from(std::env::var_os("ACORN_DESKTOP_TEST_COMPANION").unwrap());
    let digest = crate::fs::file_checksum(&companion, None).unwrap().checksum_value;
    let mut activity = ResearchActivity::decode(
        include_str!("../../../../../../tests/fixtures/report/baseline/watershed-sensing/index.json"),
        &MimeType::Json,
    )
    .unwrap();
    activity.meta.pid.clear();
    activity.meta.related = None;
    let content = activity.encode(&MimeType::Json).unwrap();
    let request = Request {
        consent: true,
        content: content.clone(),
        format: MimeType::Json,
        providers: vec![Provider::CiteAs],
        openalex_profile: None,
        orcid_profile: None,
    };
    let result = run_with_credentials(&companion, &digest, &request, &[], CancellationToken::new()).unwrap();
    assert_eq!(request.content, content);
    let prepared = ResearchActivity::decode(result.get("content").unwrap().as_str().unwrap(), &MimeType::Json).unwrap();
    assert_eq!(prepared.title, activity.title);
    assert!(prepared.meta.pid.is_empty());
    assert!(!result.to_string().contains("acorn-enrichment"));
}
