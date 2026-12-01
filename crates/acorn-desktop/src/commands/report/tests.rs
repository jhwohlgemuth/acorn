use super::check_queue;
use serde_json::{json, Value};

fn review(project: u64, file: &str, bytes: u64) -> Value {
    json!({"manifest":{"authenticatedUrl":format!("https://gitlab.example/api/v4/projects/{project}/packages/generic/reports/version/{file}")},"pdf_bytes":bytes})
}

#[test]
fn test_queue_accepts_distinct_projects_and_enforces_aggregate_bytes() {
    let existing = [(1024, review(1, "report.pdf", 4 * 1024 * 1024))];
    assert!(check_queue(
        existing.clone().into_iter(),
        2 * 1024 * 1024 - 1024,
        &review(2, "report.pdf", 4 * 1024 * 1024)
    )
    .is_ok());
    assert!(check_queue(existing.clone().into_iter(), 2 * 1024 * 1024 - 1023, &review(2, "report.pdf", 0)).is_err());
    assert!(check_queue(existing.into_iter(), 1024, &review(2, "report.pdf", 4 * 1024 * 1024 + 1)).is_err());
}
#[test]
fn test_queue_limits_report_count_and_rejects_invalid_metadata() {
    let reports = (1..500).map(|project| (1, review(project, "manifest.json", 0))).collect::<Vec<_>>();
    assert!(check_queue(reports.clone().into_iter(), 1, &review(500, "manifest.json", 0)).is_ok());
    assert!(check_queue(
        reports.into_iter().chain(core::iter::once((1, review(500, "manifest.json", 0)))),
        1,
        &review(501, "manifest.json", 0)
    )
    .is_err());
    assert!(check_queue(core::iter::empty(), 1, &json!({"pdf_bytes":0})).is_err());
    assert!(check_queue(
        core::iter::empty(),
        1,
        &json!({"manifest":{"authenticatedUrl":"https://gitlab.example/a/report.pdf"}})
    )
    .is_err());
}
#[test]
fn test_queue_rejects_same_package_version_across_pdf_and_no_change() {
    assert!(check_queue(core::iter::once((1, review(1, "report.pdf", 42))), 1, &review(1, "manifest.json", 0)).is_err());
}
