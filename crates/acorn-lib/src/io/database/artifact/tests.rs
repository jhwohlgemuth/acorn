use super::*;
use crate::io::database::schema::{ResearchActivityRevisionRow, ResearchActivityRow};
use crate::io::database::Operations;
use tempfile::TempDir;

fn seeded_database() -> (TempDir, Database<Table>) {
    let directory = tempfile::tempdir().expect("create artifact database directory");
    let database = Database::<Table>::from_path(Some(directory.path().join("artifacts.sqlite")));
    database.migrate_table(Table::ResearchActivities).expect("migrate research activities");
    database
        .migrate_table(Table::ResearchActivityRevisions)
        .expect("migrate research activity revisions");
    let created_at = "2026-01-02T03:04:05Z".parse::<Timestamp>().expect("parse creation time");
    let updated_at = "2026-02-03T04:05:06Z".parse::<Timestamp>().expect("parse update time");
    let current = ResearchActivity {
        title: "Current artifact".to_string(),
        ..ResearchActivity::default()
    };
    let historical = ResearchActivity {
        title: "Historical artifact".to_string(),
        ..ResearchActivity::default()
    };
    database
        .insert(
            ResearchActivityRow::init()
                .iid("activity-01")
                .rad_json(serde_json::to_string(&current).expect("serialize current activity"))
                .identity_keys_json("[]")
                .provenance_json("[]")
                .created_at(created_at)
                .updated_at(updated_at)
                .build(),
        )
        .expect("insert current activity");
    database
        .insert(
            ResearchActivityRevisionRow::init()
                .iid("revision-01")
                .research_activity_iid("activity-01")
                .rad_json(serde_json::to_string(&historical).expect("serialize historical activity"))
                .reason("test-snapshot")
                .created_at(created_at)
                .build(),
        )
        .expect("insert historical activity");
    (directory, database)
}

#[test]
fn test_resolve_rejects_invalid_linked_activity_identity() {
    let row = ResearchActivityRevisionRow::init()
        .iid("revision-01")
        .research_activity_iid("invalid/id")
        .rad_json(serde_json::to_string(&ResearchActivity::default()).expect("serialize activity"))
        .reason("snapshot")
        .created_at("2026-01-02T03:04:05Z".parse::<Timestamp>().expect("parse creation time"))
        .build();
    let error = resolved_revision_row(&row, "revision-01").expect_err("invalid provenance");
    assert!(error.to_string().contains("Artifact database identifier"));
}
#[test]
fn test_resolve_reports_missing_and_non_database_sources() {
    let (_directory, database) = seeded_database();
    let missing_activity = ArtifactSource::current_activity("missing-activity").expect("select missing activity");
    let missing_revision = ArtifactSource::revision("missing-revision").expect("select missing revision");
    let file = ArtifactSource::file("activity.json").expect("select file");
    assert!(missing_activity.resolve(&database).is_err());
    assert!(missing_revision.resolve(&database).is_err());
    assert!(file.resolve(&database).is_err());
}
#[test]
fn test_resolve_returns_current_and_historical_sources() {
    let (_directory, database) = seeded_database();
    let current = ArtifactSource::current_activity("activity-01")
        .expect("select current activity")
        .resolve(&database)
        .expect("resolve current activity");
    let historical = ArtifactSource::revision("revision-01")
        .expect("select historical activity")
        .resolve(&database)
        .expect("resolve historical activity");
    assert_eq!(current.activity.title, "Current artifact");
    assert!(matches!(
        current.provenance,
        ArtifactProvenance::CurrentActivity { activity_iid, .. } if activity_iid == "activity-01"
    ));
    assert_eq!(historical.activity.title, "Historical artifact");
    assert!(matches!(
        historical.provenance,
        ArtifactProvenance::Revision { activity_iid, reason, revision_iid, .. }
            if activity_iid == "activity-01" && reason == "test-snapshot" && revision_iid == "revision-01"
    ));
}
