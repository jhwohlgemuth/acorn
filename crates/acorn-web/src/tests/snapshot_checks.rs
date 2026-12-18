use super::selection;
use acorn_web::session::{SuppliedFile, Workspace, WorkspaceBucket, WorkspaceSource};

fn workspace() -> Workspace {
    Workspace {
        files: ["one/project.json", "one/sub/image.svg", "two/project.json", "local.json"]
            .into_iter()
            .map(|path| SuppliedFile {
                path: path.into(),
                content: "{}".into(),
            })
            .collect(),
        buckets: ["one", "two"]
            .into_iter()
            .map(|name| {
                (
                    name.into(),
                    WorkspaceBucket {
                        source: WorkspaceSource {
                            kind: "gitlab".into(),
                            host: "example.org".into(),
                            project: name.into(),
                            path: String::new(),
                            revision: "abc".into(),
                        },
                        reference: "main".into(),
                        file: false,
                        storage: Default::default(),
                        manifest: Default::default(),
                    },
                )
            })
            .collect(),
        ..Workspace::default()
    }
}

#[test]
fn test_bucket_keeps_siblings_and_revision() {
    let workspace = workspace();
    let selected = selection(&workspace, "one").unwrap();
    assert_eq!(
        selected.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(),
        ["project.json", "sub/image.svg"]
    );
    assert_eq!(selected.source.unwrap().revision, "abc");
    assert!(selection(&workspace, "missing").is_none());
}
#[test]
fn test_legacy_bucket_keeps_original_paths() {
    let mut workspace = workspace();
    workspace.source = workspace.buckets.remove("one").map(|bucket| bucket.source);
    workspace.buckets.clear();
    let key = workspace.bucket_list().into_keys().next().unwrap();
    let selected = selection(&workspace, &key).unwrap();
    assert!(selected.files == workspace.files);
}
#[test]
fn test_snapshot_identity_tracks_edits_and_refresh() {
    let mut workspace = workspace();
    let original = selection(&workspace, "one");
    workspace.files.first_mut().unwrap().content = "changed".into();
    assert!(original != selection(&workspace, "one"));
    workspace.files.first_mut().unwrap().content = "{}".into();
    workspace.buckets.get_mut("one").unwrap().source.revision = "def".into();
    assert!(original != selection(&workspace, "one"));
    assert!(selection(&workspace, "").unwrap().files == workspace.files);
}
