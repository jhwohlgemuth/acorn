use super::*;

fn request() -> Request {
    Request {
        consent: true,
        offset: 20,
        offline: false,
        organization: Some("ORNL".into()),
        query: "climate models".into(),
        view: View::Projects,
    }
}

#[test]
fn test_search_refuses_offline_missing_consent_and_unbounded_pages() {
    assert!(Request { consent: false, ..request() }.validate().is_err());
    assert!(Request { offline: true, ..request() }.validate().is_err());
    assert!(Request { offset: 1, ..request() }.validate().is_err());
    assert!(Request { offset: 10020, ..request() }.validate().is_err());
    assert!(Request {
        query: "".into(),
        ..request()
    }
    .validate()
    .is_err());
}
#[test]
#[cfg(unix)]
fn test_search_uses_fixed_public_page_and_disposable_output() {
    let body = format!(
        r#"if [ "$1" = '--version' ]; then
printf 'acorn-cli {}\n'
else
printf '%s\n' "$@" > "$(dirname "$0")/arguments"
[ -z "$GITLAB_TOKEN" ] && [ -z "$OPENALEX_API_KEY" ] && printf '{{"results":[]}}' > search-report.json
fi"#,
        env!("CARGO_PKG_VERSION")
    );
    let (_guard, directory, companion, digest) = crate::command::tests::fixture(&body);
    let result = run(&companion, &digest, &request(), CancellationToken::new()).unwrap();
    assert_eq!(result.get("offset").and_then(Value::as_u64), Some(20));
    let arguments = fs::read_to_string(directory.path().join("arguments")).unwrap();
    assert!(arguments.contains("--osti\nprojects\n--limit\n20\n--offset\n20\n"));
    assert!(arguments.ends_with("--organization\nORNL\n--\nclimate models\n"));
    assert!(arguments.contains("--no-local-database"));
    assert!(!arguments.contains("--enrich"));
}
