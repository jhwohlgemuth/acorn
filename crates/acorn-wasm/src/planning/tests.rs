#![allow(clippy::expect_used, clippy::indexing_slicing, clippy::unwrap_used)]
use super::*;
use acorn_schema::bucket::Bucket;
use acorn_schema::planning::SourceMode;

const ALPHA: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/alpha.md");
const INDEX: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/index.md");
const SOLO: &str = include_str!("../../../../tests/fixtures/planning/standalone-wiki/.wiki/solo.md");

fn file(bucket: Option<&str>, path: &str, text: Option<&str>) -> WorkspaceFile {
    WorkspaceFile {
        bucket: bucket.map(Bucket::from),
        path: path.into(),
        size: text.map(|text| text.len() as u64).unwrap_or(2),
        text: text.map(Into::into),
    }
}
fn request() -> PlanningRequest {
    PlanningRequest {
        files: vec![
            file(Some("bucket-1"), "project/.wiki/index.md", Some(INDEX)),
            file(Some("bucket-1"), "project/.wiki/alpha.md", Some(ALPHA)),
            file(Some("bucket-1"), "project/activities/index.json", None),
            file(Some("bucket-2"), ".wiki/solo.md", Some(SOLO)),
            file(None, "research/index.json", None),
        ],
    }
}
#[test]
fn test_plan_is_deterministic_regardless_of_input_order() {
    let forward = plan(&request()).unwrap();
    let reversed = plan(&PlanningRequest {
        files: request().files.into_iter().rev().collect(),
    })
    .unwrap();
    assert_eq!(forward, reversed);
}
#[test]
fn test_plan_keeps_bucket_identity_and_source_modes() {
    let result = plan(&request()).unwrap();
    let modes: Vec<(Option<String>, SourceMode, String)> = result
        .portfolio
        .sources
        .iter()
        .map(|source| {
            (
                source.bucket.as_ref().map(|bucket| bucket.name.clone()),
                source.mode,
                source.project.clone(),
            )
        })
        .collect();
    assert_eq!(
        modes,
        [
            (None, SourceMode::ProjectWithoutWiki, String::new()),
            (Some("bucket-1".into()), SourceMode::ProjectWithWiki, "project".into()),
            (Some("bucket-2".into()), SourceMode::StandaloneWiki, String::new()),
        ]
    );
    assert!(result.portfolio.plans.iter().all(|plan| plan.id.as_str().starts_with("bucket-")));
    assert_eq!(result.summary.plans + result.summary.epics, result.portfolio.plans.len());
}
#[test]
fn test_plan_rejects_requests_over_the_file_limit() {
    let files = (0..=MAX_PLANNING_FILES).map(|index| file(None, &format!("{index}.json"), None)).collect();
    let error = plan(&PlanningRequest { files }).unwrap_err();
    assert!(error.contains("limit"), "{error}");
}
#[test]
fn test_plan_rejects_requests_over_the_byte_limit() {
    let oversized = WorkspaceFile {
        size: MAX_PLANNING_TOTAL_BYTES + 1,
        ..file(None, "large.json", None)
    };
    assert!(plan(&PlanningRequest { files: vec![oversized] }).is_err());
}
#[test]
fn test_plan_request_round_trips_through_json() {
    let json = serde_json::to_string(&request()).unwrap();
    let decoded: PlanningRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, request());
    let result = plan(&decoded).unwrap();
    let encoded = serde_json::to_string(&result).unwrap();
    assert_eq!(serde_json::from_str::<PlanningResult>(&encoded).unwrap(), result);
    assert!(serde_json::from_str::<PlanningRequest>(r#"{"files":[],"extra":1}"#).is_err());
}
#[test]
fn test_plan_returns_empty_portfolio_for_empty_and_unreadable_sources() {
    let empty = plan(&PlanningRequest::default()).unwrap();
    assert!(empty.portfolio.plans.is_empty() && empty.portfolio.sources.is_empty());
    let unreadable = plan(&PlanningRequest {
        files: vec![file(None, ".wiki/plan.md", None)],
    })
    .unwrap();
    assert!(unreadable.portfolio.plans.is_empty());
}
