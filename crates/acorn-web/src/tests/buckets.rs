use crate::workspace::staged_bucket;
use acorn_web::research_index::ResearchIndex;
use acorn_web::session::{Selection, SuppliedFile, Workspace, WorkspaceBucket, WorkspaceSource, FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT};
use serde_json::{json, Value};

fn bucket(kind: &str, reference: &str) -> WorkspaceBucket {
    WorkspaceBucket {
        source: source(kind),
        reference: reference.into(),
        file: false,
    }
}
fn loaded(kind: &str, content: &str, report: &Value) -> Value {
    let base = json!({
        "source": source(kind),
        "reference": "main",
        "file": false,
        "files": [{"path": "activity.json", "content": content}],
        "skipped": 0,
        "unavailable": 0,
        "reasons": {},
        "rejected": [],
    });
    let entries = base.as_object().unwrap().clone().into_iter().chain(report.as_object().unwrap().clone());
    Value::Object(entries.collect())
}
fn selection(content: &str) -> Selection {
    Selection {
        files: vec![SuppliedFile {
            path: "activity.json".into(),
            content: content.into(),
        }],
        skipped: 0,
    }
}
fn source(kind: &str) -> WorkspaceSource {
    WorkspaceSource {
        kind: kind.into(),
        host: if kind == "github" { "api.github.com" } else { "gitlab.com" }.into(),
        project: "fixture/bucket".into(),
        path: String::new(),
        revision: "a".repeat(40),
    }
}

#[test]
fn test_bucket_limits_refuse_whole_replacement() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("github", "main")).unwrap();
    let invalid = [
        Selection { files: vec![], skipped: 0 },
        Selection {
            files: vec![
                selection("one").files.first().unwrap().clone(),
                selection("two").files.first().unwrap().clone(),
            ],
            skipped: 0,
        },
        Selection {
            files: vec![SuppliedFile {
                path: "../outside.json".into(),
                content: "{}".into(),
            }],
            skipped: 0,
        },
        selection(&"x".repeat(FILE_LIMIT + 1)),
    ];
    for candidate in invalid {
        assert!(base.with_bucket(candidate, bucket("github", "main")).is_err());
        assert_eq!(base.content(), "original");
    }
    let file_limit = Selection {
        files: (0..FILE_COUNT)
            .map(|i| SuppliedFile {
                path: format!("{i}.json"),
                content: "{}".into(),
            })
            .collect(),
        skipped: 0,
    };
    assert!(base.with_bucket(file_limit, bucket("gitlab", "main")).is_err());
    let byte_limit = Selection {
        files: (0..TOTAL_LIMIT / FILE_LIMIT)
            .map(|i| SuppliedFile {
                path: format!("{i}.txt"),
                content: "x".repeat(FILE_LIMIT).into(),
            })
            .collect(),
        skipped: 0,
    };
    assert!(base.with_bucket(byte_limit, bucket("gitlab", "main")).is_err());
    assert_eq!(base.files.len(), 1);
    assert_eq!(base.content(), "original");
}
#[test]
fn test_bucket_refresh_urls_keep_selection_and_pinned_links_separate() {
    for kind in ["github", "gitlab"] {
        let root = if kind == "github" {
            "https://github.com/fixture/bucket"
        } else {
            "https://gitlab.com/fixture/bucket/-"
        };
        for (reference, path, file, route) in [
            ("main", "", false, "tree/main/"),
            ("main", "data", false, "tree/main/data"),
            ("feature/research", "data/project.json", true, "blob/feature%2Fresearch/data/project.json"),
            ("v1.0", "project.json", true, "blob/v1.0/project.json"),
            (
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                "data",
                false,
                "tree/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb/data",
            ),
        ] {
            let bucket = WorkspaceBucket {
                source: WorkspaceSource {
                    path: path.into(),
                    ..source(kind)
                },
                reference: reference.into(),
                file,
            };
            let workspace = Workspace::default().with_bucket(selection("original"), bucket.clone()).unwrap();
            let restored = serde_json::from_str::<Workspace>(&serde_json::to_string(&workspace).unwrap())
                .unwrap()
                .restored()
                .unwrap();
            let saved = restored.buckets.values().next().unwrap();
            assert_eq!(saved.load_url(), Some(format!("{root}/{route}")));
            assert_eq!(saved, &bucket);
            assert!(saved.source.link("project.json").unwrap().contains(&"a".repeat(40)));
            assert!(!saved.load_url().unwrap().contains(&"a".repeat(40)));
        }
        let default = bucket(kind, "");
        let url = default.load_url().unwrap();
        assert_eq!(
            url,
            format!("https://{}/fixture/bucket", if kind == "github" { "github.com" } else { "gitlab.com" })
        );
        let mut unknown = default.clone();
        unknown.source.path = "folder".into();
        assert_eq!(
            unknown.load_url(),
            None,
            "An old bucket missing its branch must not silently reload the pinned SHA"
        );
        let mut legacy = serde_json::to_value(default).unwrap();
        legacy.as_object_mut().unwrap().remove("file");
        assert!(serde_json::from_value::<WorkspaceBucket>(legacy).is_ok());
    }
}
#[test]
fn test_legacy_file_bucket_keeps_file_route() {
    let mut selected = bucket("gitlab", "main");
    selected.source.path = "activity.json".into();
    let workspace = Workspace::default().with_bucket(selection("original"), selected).unwrap();
    let mut saved = serde_json::to_value(workspace).unwrap();
    saved
        .get_mut("buckets")
        .unwrap()
        .get_mut("bucket-1")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .remove("file");
    let restored = serde_json::from_value::<Workspace>(saved).unwrap().restored().unwrap();
    assert_eq!(
        restored.bucket_list().get("bucket-1").unwrap().load_url().unwrap(),
        "https://gitlab.com/fixture/bucket/-/blob/main/activity.json"
    );
}
#[test]
fn test_legacy_migration_keeps_validation_selection_and_links() {
    let mut legacy = Workspace::default().replace(selection("legacy"));
    legacy.source = Some(source("github"));
    legacy
        .validations
        .insert("activity.json".into(), json!({"valid":true,"value":{"title":"legacy"}}));
    let link = legacy.source_link("activity.json");
    let migrated = legacy.with_bucket(selection("new"), bucket("gitlab", "release")).unwrap();
    assert!(migrated.source.is_none());
    assert_eq!(migrated.buckets.len(), 2);
    assert_eq!(migrated.content(), "legacy");
    assert_eq!(migrated.validations.len(), 1);
    assert_eq!(migrated.source_link(migrated.selected.as_deref().unwrap()), link);
    let encoded = serde_json::to_string(&migrated).unwrap();
    let restored = serde_json::from_str::<Workspace>(&encoded).unwrap().restored().unwrap();
    assert_eq!(restored, migrated);
    let mut corrupt = migrated.clone();
    corrupt.buckets.values_mut().next().unwrap().source.host = "user:secret@gitlab.com".into();
    assert!(corrupt.restored().is_none());
    let mut unknown = serde_json::to_value(&migrated).unwrap();
    unknown.as_object_mut().unwrap().insert("token".into(), json!("must-not-persist"));
    assert!(serde_json::from_value::<Workspace>(unknown).is_err());
}
#[test]
fn test_project_identity_and_media_stay_with_their_bucket() {
    let first = Workspace::default().with_bucket(selection("first"), bucket("github", "main")).unwrap();
    let mut both = first.with_bucket(selection("second"), bucket("gitlab", "main")).unwrap();
    let paths = both.files.iter().map(|file| file.path.clone()).collect::<Vec<_>>();
    let value =
        json!({"name":"Shared title","meta":{"identifier":"same-slug","media":[{"caption":"Cover","contentUrl":"https://example.org/banner.png"}]}});
    for path in &paths {
        let prefix = path.split('/').next().unwrap();
        both.files.push(SuppliedFile {
            path: format!("{prefix}/banner.png"),
            content: format!("data:image/png;base64,{prefix}").into(),
        });
        both.validations.insert(path.clone(), json!({"valid":true,"value":value}));
        assert_eq!(
            both.slides(path, &value).first().unwrap().src(),
            format!("data:image/png;base64,{prefix}")
        );
    }
    let index = ResearchIndex::from(&both);
    assert_eq!(index.projects.len(), 2);
    assert_ne!(index.projects.first().unwrap().id, index.projects.last().unwrap().id);
    assert!(index.projects.iter().all(|project| project.paths.len() == 1));
    let path = paths.first().unwrap();
    let prefix = path.split('/').next().unwrap();
    both.files.retain(|file| file.path != format!("{prefix}/banner.png"));
    assert!(
        !both.slides(path, &value).first().unwrap().src().starts_with("data:"),
        "Missing image must not borrow another bucket's copy"
    );
}
#[test]
fn test_refresh_and_removal_keep_sibling_validation_and_selection() {
    let first = Workspace::default().with_bucket(selection("first"), bucket("github", "main")).unwrap();
    let mut both = first.with_bucket(selection("second"), bucket("gitlab", "main")).unwrap();
    let first_path = both.selected.clone().unwrap();
    let second_path = both.files.iter().find(|file| &*file.content == "second").unwrap().path.clone();
    both.validations
        .insert(first_path.clone(), json!({"valid":true,"value":{"title":"first"}}));
    both.validations
        .insert(second_path.clone(), json!({"valid":true,"value":{"title":"second"}}));
    let refreshed_source = WorkspaceSource {
        revision: "b".repeat(40),
        ..source("gitlab")
    };
    let refreshed = both
        .with_bucket(
            selection("updated"),
            WorkspaceBucket {
                source: refreshed_source.clone(),
                ..bucket("gitlab", "release")
            },
        )
        .unwrap();
    assert_eq!(refreshed.buckets.len(), 2);
    assert_eq!(refreshed.files.len(), 2);
    assert_eq!(refreshed.content(), "first");
    assert_eq!(refreshed.validations.len(), 1);
    assert!(refreshed.validations.contains_key(&first_path));
    assert_eq!(refreshed.source_for(&second_path).unwrap().0, &refreshed_source);
    assert_ne!(refreshed.source_link(&first_path), refreshed.source_link(&second_path));
    let second_prefix = second_path.split('/').next().unwrap();
    let removed = refreshed.without_bucket(second_prefix);
    assert_eq!(removed.files, first.files);
    assert_eq!(removed.content(), "first");
    assert_eq!(removed.validations.len(), 1);
    assert_eq!(removed.without_bucket("missing"), removed);
    let first_prefix = first_path.split('/').next().unwrap();
    let empty = removed.without_bucket(first_prefix);
    assert!(empty.files.is_empty());
    assert!(empty.validations.is_empty());
    assert!(empty.buckets.is_empty());
    assert_eq!(empty.selected, None);
    assert_eq!(empty.clone().restored(), Some(empty));
}
#[test]
fn test_refreshed_folder_replaces_only_that_folder() {
    let file = |path: &str, content: &str| SuppliedFile {
        path: path.into(),
        content: content.into(),
    };
    let local = Workspace::default().replace(Selection {
        files: vec![
            file("repo/.wiki/plan.md", "old"),
            file("repo/stale.md", "gone"),
            file("notes/a.md", "kept"),
        ],
        skipped: 0,
    });
    let base = local.with_bucket(selection("remote"), bucket("github", "main")).unwrap();
    let fresh = Selection {
        files: vec![file("repo/.wiki/plan.md", "new")],
        skipped: 2,
    };
    let next = base.with_refreshed_folder("repo", fresh).unwrap();
    let paths = next
        .files
        .iter()
        .map(|file| (file.path.clone(), file.content.to_string()))
        .collect::<Vec<_>>();
    let has = |path: &str, content: &str| paths.iter().any(|(left, right)| left == path && right == content);
    assert!(has("repo/.wiki/plan.md", "new"));
    assert!(has("notes/a.md", "kept"));
    assert!(!paths.iter().any(|(path, _)| path == "repo/stale.md"));
    assert_eq!(next.buckets.len(), 1);
    assert!(paths.iter().any(|(_, content)| content == "remote"));
    assert_eq!(next.skipped, 2);
    let empty = Selection {
        files: Vec::new(),
        skipped: 1,
    };
    assert!(base.with_refreshed_folder("repo", empty).is_err());
}
#[test]
fn test_staged_bucket_folds_results_without_changing_base() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("github", "main")).unwrap();
    let results = [loaded("github", "refreshed", &json!({})), loaded("gitlab", "second", &json!({}))];
    let staged = results
        .into_iter()
        .try_fold(base.clone(), |workspace, result| staged_bucket(&workspace, result))
        .unwrap();
    let expected = base
        .with_bucket(selection("refreshed"), bucket("github", "main"))
        .and_then(|workspace| workspace.with_bucket(selection("second"), bucket("gitlab", "main")))
        .unwrap();
    assert_eq!(staged, expected);
    assert_eq!(staged.buckets.len(), 2);
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_bucket_matches_with_bucket() {
    let base = Workspace::default();
    let staged = staged_bucket(&base, loaded("github", "{}", &json!({"skipped": 2}))).unwrap();
    let expected = base
        .with_bucket(
            Selection {
                skipped: 2,
                ..selection("{}")
            },
            bucket("github", "main"),
        )
        .unwrap();
    assert_eq!(staged, expected);
    assert_eq!(base, Workspace::default());
}
#[test]
fn test_staged_bucket_refuses_incomplete_downloads() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("github", "main")).unwrap();
    let reports = [
        json!({"unavailable": 1}),
        json!({"reasons": {"fileLimit": 1}}),
        json!({"reasons": {"invalidContent": 1}}),
        json!({"reasons": {"totalLimit": 1}}),
    ];
    for report in reports {
        let message = staged_bucket(&base, loaded("github", "{}", &report)).unwrap_err();
        assert!(
            message.starts_with("The download was incomplete or exceeded limits (16 MiB per file"),
            "{message}"
        );
        assert!(
            message.ends_with("resolve these files before retrying: no file details were reported."),
            "{message}"
        );
    }
    let rejected = json!({"unavailable": 1, "rejected": [{"path": "big.json", "reason": "fileLimit"}]});
    let message = staged_bucket(&base, loaded("github", "{}", &rejected)).unwrap_err();
    assert!(
        message.ends_with("resolve these files before retrying: big.json (fileLimit)."),
        "{message}"
    );
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_bucket_refuses_invalid_results() {
    let base = Workspace::default();
    let empty = staged_bucket(&base, loaded("github", "{}", &json!({"files": [], "unavailable": 1}))).unwrap_err();
    assert_eq!(empty, "No supported files were found in this bucket. Your previous session is unchanged.");
    let missing = staged_bucket(&base, loaded("github", "{}", &json!({"source": null}))).unwrap_err();
    assert_eq!(missing, "Repository provenance or refresh selection is missing");
    let invalid = "The repository returned an invalid file selection. Your previous session is unchanged.";
    assert_eq!(staged_bucket(&base, Value::Null).unwrap_err(), invalid);
    assert_eq!(
        staged_bucket(&base, loaded("github", "{}", &json!({"extra": true}))).unwrap_err(),
        invalid
    );
    let over_limit = staged_bucket(&base, loaded("github", &"x".repeat(FILE_LIMIT + 1), &json!({}))).unwrap_err();
    assert!(!over_limit.is_empty());
    assert_eq!(base, Workspace::default());
}
