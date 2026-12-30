//! Lists of loaded sources and what this browser keeps for each.
use crate::local_source::{loaded, LocalKind, LocalSource};
use crate::saved_data::saved_sources;
use acorn_web::session::{SuppliedFile, Workspace, WorkspaceBucket};
use alloc::collections::BTreeMap;
use serde_json::json;

fn mixed_workspace() -> Workspace {
    let source = json!({"kind": "gitlab", "host": "gitlab.com", "project": "acorn-test/bucket", "path": "", "revision": "b".repeat(40)});
    let bucket: WorkspaceBucket = serde_json::from_value(json!({"source": source, "reference": "main"})).expect("bucket");
    let files = [
        "2026-12-29/index.json",
        "bucket-1/index.json",
        "device/index.json",
        "loose.json",
        "single-activity/index.json",
    ]
    .into_iter()
    .map(|path| SuppliedFile {
        path: path.into(),
        content: "{}".into(),
    })
    .collect();
    Workspace {
        files,
        buckets: BTreeMap::from([("bucket-1".to_owned(), bucket)]),
        ..Workspace::default()
    }
}
fn remembered_folder() -> LocalSource {
    LocalSource {
        live: true,
        mode: "folder".into(),
        root: "device".into(),
    }
}

#[test]
fn test_loaded_lists_every_local_file_once() {
    let workspace = mixed_workspace();
    let sources = loaded(&workspace, &[remembered_folder()]);
    let kinds = sources.iter().map(|source| (source.key.as_str(), source.kind)).collect::<Vec<_>>();
    assert_eq!(
        kinds,
        [
            ("device", LocalKind::Remembered { live: true, wiki: false }),
            ("", LocalKind::Loose),
            ("2026-12-29", LocalKind::Dated),
            ("single-activity", LocalKind::Project),
        ]
    );
    assert_eq!(sources.iter().map(|source| source.count).sum::<usize>(), 4, "bucket files are not local");
    assert!(sources.iter().all(|source| !source.name.is_empty()), "every source has a visible name");
}
#[test]
fn test_saved_sources_name_where_files_live() {
    let workspace = mixed_workspace();
    let kept = BTreeMap::from([("bucket-1".to_owned(), 2048_u64)]);
    let sources = saved_sources(&workspace, &[remembered_folder()], &kept);
    assert_eq!(sources.iter().map(|source| source.count).sum::<usize>(), workspace.files.len());
    let place = |key: &str| {
        sources
            .iter()
            .find(|source| source.key == key)
            .map(|source| source.place.clone())
            .unwrap_or_default()
    };
    assert!(place("2026-12-29").contains("on this date"));
    assert!(place("single-activity").contains("only copy"));
    assert!(place("device").contains("Folder on this device"));
    assert!(place("bucket-1").contains("gitlab.com/acorn-test/bucket"));
    assert_eq!(sources.last().map(|source| source.bytes), Some(2048));
}
