use super::*;
use crate::session::{BucketStorage, Selection, StorageBaseline, StoredChanges, SuppliedFile, WorkspaceBucket, WorkspaceSource};

fn bucket(project: &str) -> WorkspaceBucket {
    WorkspaceBucket {
        source: WorkspaceSource {
            kind: "github".into(),
            host: "api.github.com".into(),
            project: project.into(),
            path: String::new(),
            revision: "a".repeat(40),
        },
        reference: "main".into(),
        file: false,
        storage: BucketStorage::Saved,
        manifest: Default::default(),
    }
}
fn selection(paths: &[&str]) -> Selection {
    Selection {
        files: paths
            .iter()
            .map(|path| SuppliedFile {
                path: (*path).into(),
                content: "{}".into(),
            })
            .collect(),
        skipped: 0,
    }
}
fn two_buckets() -> Workspace {
    Workspace::default()
        .with_bucket(selection(&["a.json"]), bucket("org/indigo"))
        .and_then(|workspace| workspace.with_bucket(selection(&["b.json"]), bucket("group/sub/xylem")))
        .unwrap()
}

#[test]
fn test_buckets_are_named_after_their_project() {
    let workspace = two_buckets().with_bucket(selection(&["c.json"]), bucket("fork/indigo")).unwrap();
    assert_eq!(workspace.source_name("bucket-1"), "indigo");
    assert_eq!(workspace.source_name("bucket-2"), "xylem");
    assert_eq!(
        workspace.source_name("bucket-3"),
        "indigo-2",
        "a second project of the same name stays distinct"
    );
    let mut older = two_buckets();
    older.names.clear();
    assert_eq!(
        older.source_name("bucket-1"),
        "indigo",
        "a workspace saved before names existed shows the project"
    );
}
#[test]
fn test_local_folders_keep_their_name_and_loose_files_need_one() {
    let folder = Workspace::default().replace(selection(&["project/.wiki/plan.md", "project/index.json"]));
    assert_eq!(folder.source_name("project"), "project");
    assert_eq!(folder.unnamed_sources(), Vec::<String>::new());
    let loose = Workspace::default().replace(selection(&["index.json", ".wiki/plan.md"]));
    assert_eq!(loose.unnamed_sources(), ["", ".wiki"]);
    let named = loose.with_default_name("", "azure-cannon").with_default_name(".wiki", "jade-river");
    assert_eq!(named.unnamed_sources(), Vec::<String>::new());
    assert_eq!(named.source_name(""), "azure-cannon");
}
#[test]
fn test_legacy_repository_name_stays_off_its_folders() {
    let mut legacy = Workspace::default().replace(selection(&["alpha/index.json", "beta/index.json"]));
    legacy.source = Some(bucket("org/indigo").source);
    assert_eq!(legacy.source_name("alpha"), "alpha");
    assert_eq!(legacy.source_name("beta"), "beta");
    let key = legacy.bucket_list().into_keys().next().unwrap();
    assert_eq!(legacy.source_name(&key), "indigo", "the repository itself keeps its project name");
}
#[test]
fn test_names_follow_refresh_and_leave_with_their_source() {
    let renamed = two_buckets().with_source_name("bucket-1", "Field data").unwrap();
    let refreshed = renamed.with_bucket(selection(&["new.json"]), bucket("org/indigo")).unwrap();
    assert_eq!(refreshed.source_name("bucket-1"), "Field data");
    let removed = refreshed.without_bucket("bucket-1");
    assert_eq!(removed.names.keys().collect::<Vec<_>>(), ["bucket-2"]);
    let folder = Workspace::default()
        .replace(selection(&["old/index.json"]))
        .with_source_name("old", "Survey")
        .unwrap();
    let moved = folder.with_refreshed_folder("old", selection(&["new/index.json"])).unwrap();
    assert_eq!(moved.source_name("new"), "Survey");
    assert!(moved.without_folder("new").names.is_empty());
}
#[test]
fn test_names_reach_storage_and_other_windows() {
    let before = two_buckets();
    let after = before.with_source_name("bucket-2", "Wood anatomy").unwrap();
    let update = after.storage_update(&StorageBaseline::from(&before)).unwrap();
    assert_eq!(
        update.pointer("/workspace/names/bucket-2").and_then(|name| name.as_str()),
        Some("Wood anatomy")
    );
    assert!(update.get("paths").is_none(), "a rename moves no file");
    let changes = StoredChanges {
        changed: Vec::new(),
        removed: Vec::new(),
        workspace: serde_json::from_value(serde_json::json!({
            "files": [], "validations": {}, "selected": null, "skipped": 0, "buckets": after.buckets, "names": after.names,
        }))
        .unwrap(),
    };
    assert_eq!(before.with_stored_changes(changes).unwrap().names, after.names);
    let mut broken = after.clone();
    broken.names.insert("bucket-1".into(), "\u{7}".into());
    assert!(after.restored().is_some());
    assert!(broken.restored().is_none());
}
#[test]
fn test_random_names_are_two_words_and_vary_with_the_seed() {
    let names = (0..1024).map(random_name).collect::<alloc::collections::BTreeSet<_>>();
    assert_eq!(names.len(), 1024);
    assert!(names.contains("azure-cannon"));
    assert!(names.iter().all(|name| valid_name(name) && name.split('-').count() == 2));
    assert!(valid_name(&random_name(usize::MAX)));
}
#[test]
fn test_renaming_rejects_unusable_and_repeated_names() {
    let workspace = two_buckets();
    assert!(workspace.with_source_name("bucket-1", "  ").is_err());
    assert!(workspace.with_source_name("bucket-1", &"x".repeat(NAME_LIMIT + 1)).is_err());
    assert!(workspace
        .with_source_name("bucket-1", "XYLEM")
        .is_err_and(|error| error.contains("already named")));
    assert!(workspace
        .with_source_name("bucket-9", "Other")
        .is_err_and(|error| error.contains("no longer loaded")));
    let renamed = workspace.with_source_name("bucket-1", "  Indigo  ").unwrap();
    assert_eq!(renamed.source_name("bucket-1"), "Indigo", "a source may change the case of its own name");
    assert_eq!(renamed.files, workspace.files);
}
#[test]
fn test_wiki_names_use_the_source_name() {
    let workspace = two_buckets();
    let wiki = |bucket: Option<&str>, root: &str| {
        workspace.wiki_name(&WikiKey {
            bucket: bucket.map(str::to_owned),
            root: root.into(),
        })
    };
    assert_eq!(wiki(Some("bucket-1"), ".wiki"), "indigo");
    assert_eq!(wiki(Some("bucket-1"), "alpha/.wiki"), "indigo: alpha/.wiki");
    assert_eq!(wiki(None, "project/.wiki"), "project");
    assert_eq!(wiki(None, "project/sub/.wiki"), "project: sub/.wiki");
    assert_eq!(wiki(None, ".wiki"), ".wiki");
}
