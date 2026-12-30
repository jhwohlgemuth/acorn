use crate::workspace::{PickedSelection, StagedBucket};
use acorn_web::research_index::ResearchIndex;
use acorn_web::session::{BucketStorage, Selection, SuppliedFile, Workspace, WorkspaceBucket, WorkspaceSource};
use acorn_web::util::constants::session::{FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT};
use alloc::collections::BTreeSet;
use serde_json::{json, Value};

fn bucket(kind: &str, reference: &str) -> WorkspaceBucket {
    WorkspaceBucket {
        source: source(kind),
        reference: reference.into(),
        file: false,
        storage: Default::default(),
        manifest: Default::default(),
    }
}
fn loaded(content: &str) -> Value {
    json!({
        "source": source("github"),
        "reference": "main",
        "file": false,
        "files": [{"path": "activity.json", "content": content}],
        "skipped": 0,
        "unavailable": 0,
        "reasons": {},
        "rejected": [],
    })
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
fn with(result: Value, key: &str, value: Value) -> Value {
    let mut result = result;
    if let Some(object) = result.as_object_mut() {
        object.insert(key.into(), value);
    }
    result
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
                storage: Default::default(),
                manifest: Default::default(),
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
        assert_eq!(unknown.load_scope(), "bucket");
        let mut wiki = default.clone();
        wiki.source.path = ".wiki".into();
        assert_eq!(
            wiki.load_url(),
            Some(url.clone()),
            "A default-branch wiki refreshes from its repository URL"
        );
        assert_eq!(wiki.load_scope(), "wiki");
        let mut branch_wiki = wiki.clone();
        branch_wiki.reference = "main".into();
        assert_eq!(branch_wiki.load_scope(), "bucket");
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
fn test_picked_configuration_is_offered_instead_of_loaded() {
    let configuration = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/fixtures/acre-buckets.acorn.yaml")).unwrap();
    let file = json!({"path": "acre-buckets.acorn.yaml", "content": configuration});
    let picked = serde_json::from_value::<PickedSelection>(json!({"files": [file], "skipped": 0, "configuration": file})).unwrap();
    let (recognized, selection) = picked.split();
    assert_eq!(
        recognized.map(|(name, buckets)| (name, buckets.len())),
        Some(("acre-buckets.acorn.yaml".to_owned(), 3))
    );
    assert_eq!(selection.files.len(), 1);
    let activity = json!({"path": "activity.json", "content": "{\"title\": \"Activity\"}"});
    let plain = serde_json::from_value::<PickedSelection>(json!({"files": [activity], "skipped": 0, "configuration": activity})).unwrap();
    let (recognized, selection) = plain.split();
    assert!(recognized.is_none());
    assert_eq!(
        selection,
        Selection {
            files: vec![SuppliedFile {
                path: "activity.json".into(),
                content: "{\"title\": \"Activity\"}".into()
            }],
            skipped: 0
        }
    );
    let folder = serde_json::from_value::<PickedSelection>(json!({"files": [], "skipped": 2})).unwrap();
    assert_eq!(
        folder.split(),
        (
            None,
            Selection {
                files: Vec::new(),
                skipped: 2
            }
        )
    );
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
    let other = Selection {
        files: vec![file("notes/b.md", "other folder")],
        skipped: 0,
    };
    let error = base.with_refreshed_folder("repo", other).unwrap_err();
    assert!(error.contains("folder name notes is already loaded"), "{error}");
}
#[test]
fn test_staged_batch_adds_every_bucket_in_order() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let start = StagedBucket {
        conflicts: Vec::new(),
        downloaded: 0,
        workspace: base.clone(),
    };
    let github = json!({ "ok": loaded("{}"), "history": {} });
    let gitlab = json!({ "ok": with(with(loaded("{}"), "source", json!(source("gitlab"))), "reference", json!("v1")) });
    let staged = start
        .fold("Bucket 1 of 2: github", Ok(github), BucketStorage::Saved)
        .and_then(|staged| staged.fold("Bucket 2 of 2: gitlab", Ok(gitlab), BucketStorage::Saved))
        .unwrap();
    assert_eq!(staged.downloaded, 2);
    assert_eq!(staged.workspace.buckets.len(), 2);
    assert!(staged.workspace.buckets.values().any(|bucket| bucket.reference == "v1"));
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_batch_refuses_a_combined_workspace_over_limits() {
    let files = |prefix: &str| {
        (0..FILE_COUNT / 2 + 1)
            .map(|i| json!({"path": format!("{prefix}/{i}.json"), "content": "{}"}))
            .collect::<Value>()
    };
    let start = StagedBucket {
        conflicts: Vec::new(),
        downloaded: 0,
        workspace: Workspace::default(),
    };
    let first = json!({ "ok": with(loaded("{}"), "files", files("one")) });
    let second = json!({ "ok": with(with(loaded("{}"), "files", files("two")), "source", json!(source("gitlab"))) });
    let staged = start.fold("Bucket 1 of 2: one", Ok(first), BucketStorage::Saved).unwrap();
    assert_eq!(staged.downloaded, FILE_COUNT / 2 + 1);
    let refused = staged.fold("Bucket 2 of 2: two", Ok(second), BucketStorage::Saved);
    assert!(refused
        .is_err_and(|message| message.starts_with("Loading stopped at Bucket 2 of 2: two.") && message.contains("Existing sources are unchanged")));
}
#[test]
fn test_staged_batch_stops_at_the_first_failure() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let start = || StagedBucket {
        conflicts: Vec::new(),
        downloaded: 0,
        workspace: base.clone(),
    };
    let first = start()
        .fold("Bucket 1 of 2: github", Ok(json!({ "ok": loaded("{}") })), BucketStorage::Saved)
        .unwrap();
    let missing = first.clone().fold(
        "Bucket 2 of 2: gitlab",
        Ok(json!({ "error": "Repository not found." })),
        BucketStorage::Saved,
    );
    assert_eq!(
        missing,
        Err("Loading stopped at Bucket 2 of 2: gitlab. No bucket from this configuration was added. Repository not found.".into())
    );
    let transport = first.fold("Bucket 2 of 2: gitlab", Err("closed".into()), BucketStorage::Saved);
    assert!(transport.is_err_and(|message| message.ends_with("Could not load this repository.")));
    let refused = start().fold(
        "Bucket 1 of 1: empty",
        Ok(json!({ "ok": with(loaded("{}"), "files", json!([])) })),
        BucketStorage::Saved,
    );
    assert!(refused.is_err_and(|message| message.contains("No supported files were found in this bucket.")));
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_bucket_merges_complete_download() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let staged = StagedBucket::stage(&base, &loaded("{}"), &Value::Null, BucketStorage::Saved).unwrap();
    assert_eq!(staged.downloaded, 1);
    assert_eq!(staged.workspace.buckets.len(), 2);
    assert_eq!(staged.workspace, base.with_bucket(selection("{}"), bucket("github", "main")).unwrap());
    assert_eq!(base.buckets.len(), 1);
}
#[test]
fn test_staged_bucket_refresh_keeps_unchanged_files_when_nothing_was_fetched() {
    let manifest = json!([{"path": "activity.json", "size": 2, "blob": "a".repeat(40), "mime": "text/plain"}]);
    let first = StagedBucket::refresh(
        &Workspace::default(),
        &json!({"ok": loaded("{}"), "manifest": manifest}),
        BucketStorage::Saved,
        &BTreeSet::new(),
    )
    .unwrap();
    assert!(first.conflicts.is_empty());
    let moved = WorkspaceSource {
        revision: "c".repeat(40),
        ..source("github")
    };
    let unchanged = with(with(loaded("{}"), "files", json!([])), "source", json!(moved));
    let reply = json!({"ok": unchanged, "manifest": manifest, "reused": ["activity.json"]});
    let refreshed = StagedBucket::refresh(&first.workspace, &reply, BucketStorage::Saved, &BTreeSet::new()).unwrap();
    assert_eq!(refreshed.downloaded, 0);
    assert_eq!(refreshed.workspace.files, first.workspace.files);
    assert_eq!(
        refreshed.workspace.buckets.get("bucket-1").map(|bucket| bucket.source.revision.clone()),
        Some("c".repeat(40))
    );
    let empty = with(with(loaded("{}"), "files", json!([])), "source", json!(moved));
    assert!(StagedBucket::refresh(
        &first.workspace,
        &json!({"ok": empty, "manifest": manifest}),
        BucketStorage::Saved,
        &BTreeSet::new()
    )
    .is_err());
}
#[test]
fn test_staged_bucket_refuses_combined_limit() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let oversized = loaded(&"x".repeat(FILE_LIMIT + 1));
    let expected = base
        .with_bucket(selection(&"x".repeat(FILE_LIMIT + 1)), bucket("github", "main"))
        .unwrap_err();
    assert_eq!(StagedBucket::stage(&base, &oversized, &Value::Null, BucketStorage::Saved), Err(expected));
    let files = (0..FILE_COUNT).map(|i| json!({"path": format!("{i}.json"), "content": "{}"})).collect();
    let many = with(loaded("{}"), "files", files);
    assert!(StagedBucket::stage(&base, &many, &Value::Null, BucketStorage::Saved)
        .is_err_and(|message| message.contains("Existing sources are unchanged")));
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_bucket_refuses_empty_invalid_and_unattributed_results() {
    let base = Workspace::default();
    let empty = with(loaded("{}"), "files", json!([]));
    let unknown = with(loaded("{}"), "extra", json!(true));
    let mut unattributed = loaded("{}");
    unattributed.as_object_mut().unwrap().remove("source");
    let cases = [
        (empty, "No supported files were found in this bucket. Your previous session is unchanged."),
        (
            unknown,
            "The repository returned an invalid file selection. Your previous session is unchanged.",
        ),
        (
            Value::Null,
            "The repository returned an invalid file selection. Your previous session is unchanged.",
        ),
        (unattributed, "Repository provenance or refresh selection is missing"),
    ];
    for (result, message) in cases {
        assert_eq!(
            StagedBucket::stage(&base, &result, &Value::Null, BucketStorage::Saved),
            Err(message.to_string())
        );
    }
}
#[test]
fn test_staged_bucket_refuses_incomplete_and_over_limit_downloads() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let rejected = json!([{"path": "large.json", "reason": "file limit"}]);
    let unavailable = with(with(loaded("{}"), "unavailable", json!(1)), "rejected", rejected);
    let limited = ["fileLimit", "invalidContent", "totalLimit"].map(|reason| with(loaded("{}"), "reasons", json!({ reason: 1 })));
    let refused = core::iter::once(unavailable)
        .chain(limited)
        .map(|result| StagedBucket::stage(&base, &result, &Value::Null, BucketStorage::Saved).unwrap_err())
        .collect::<Vec<_>>();
    assert_eq!(refused.len(), 4);
    assert!(refused
        .iter()
        .all(|message| message.starts_with("The download was incomplete or exceeded limits (")));
    assert!(refused.first().is_some_and(|message| message.ends_with("large.json (file limit).")));
    assert_eq!(base.content(), "original");
}
#[test]
fn test_staged_bucket_takes_the_configured_name() {
    let base = Workspace::default().with_bucket(selection("original"), bucket("gitlab", "main")).unwrap();
    let known = base.buckets.keys().cloned().collect::<BTreeSet<_>>();
    let project = base.source_name("bucket-1");
    let staged = StagedBucket::stage(&base, &loaded("{}"), &Value::Null, BucketStorage::Saved).unwrap();
    let named = staged.clone().named(&known, Some("Field data"));
    assert_eq!(named.workspace.source_name("bucket-2"), "Field data");
    assert_eq!(
        named.workspace.source_name("bucket-1"),
        project,
        "a bucket that was already loaded keeps its name"
    );
    assert_eq!(staged.clone().named(&known, None), staged);
}
