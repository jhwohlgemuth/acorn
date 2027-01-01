use crate::workspace::{
    activity_keywords, batch_files, file_loadable, folder_modes, planning_folder, planning_summary, skipped_folder_names, tag_colors, tree_children,
    visible_file_paths, ModeLabel,
};
use acorn_core::util::MimeType;
use acorn_schema::planning::SourceMode;
use acorn_schema::util::constants::workspace::storage::LOADER_LIMIT;
use acorn_web::operations::Tool;
use acorn_web::research_index::Project;
use acorn_web::search::SearchPattern;
use acorn_web::session::{
    BodyState, BucketStorage, FileSet, ManifestEntry, RefreshConflict, Resolution, Selection, StorageBaseline, StoredChanges, SuppliedFile,
    Workspace, WorkspaceBucket, WorkspaceSource,
};
use acorn_web::util::constants::ui::TAG_COLOR_COUNT;
use acorn_web::util::constants::DEFAULT_SKIPPED_FOLDERS;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use serde_json::{json, Value};

fn planning_workspace() -> Workspace {
    let file = |path: &str| SuppliedFile {
        path: path.into(),
        content: "---\ntype: Plan\ntitle: Plan\n---\n# Plan".into(),
    };
    let source = WorkspaceSource {
        kind: "github".into(),
        host: "api.github.com".into(),
        project: "org/repo".into(),
        path: String::new(),
        revision: "a".repeat(40),
    };
    Workspace {
        files: vec![
            file("bucket-1/alpha/.wiki/plan.md"),
            file("bucket-1/alpha/data/index.json"),
            file("bucket-1/beta/.wiki-backup/old.md"),
            file("bucket-1/beta/data/index.json"),
            file("bucket-1/plans/.wiki/solo.md"),
        ],
        buckets: BTreeMap::from([(
            "bucket-1".into(),
            WorkspaceBucket {
                source,
                reference: "main".into(),
                file: false,
                storage: Default::default(),
                manifest: Default::default(),
            },
        )]),
        ..Workspace::default()
    }
}
/// A `remote` bucket loaded with a manifest that also lists a file the loader refused and an entry with an invalid blob id.
/// A bucket at revision `revision` listing `entries` (path, blob digit), loaded as a manifest with those bodies.
fn refreshable(revision: &str, entries: &[(&str, &str)]) -> (Selection, WorkspaceBucket) {
    let selection = Selection {
        files: entries.iter().map(|(path, digit)| supplied(path, &format!("{path}@{digit}"))).collect(),
        skipped: 0,
    };
    let bucket = WorkspaceBucket {
        source: WorkspaceSource {
            kind: "github".into(),
            host: "api.github.com".into(),
            project: "org/repo".into(),
            path: String::new(),
            revision: revision.repeat(40),
        },
        reference: "main".into(),
        file: false,
        storage: BucketStorage::Saved,
        manifest: entries
            .iter()
            .map(|(path, digit)| ManifestEntry {
                path: (*path).into(),
                size: 4,
                blob: digit.repeat(40),
                mime: "text/plain".into(),
            })
            .collect(),
    };
    (selection, bucket)
}
fn remote_workspace() -> Workspace {
    let entry = |path: &str, digit: &str| ManifestEntry {
        path: path.into(),
        size: 2,
        blob: digit.repeat(40),
        mime: "text/plain".into(),
    };
    let source = WorkspaceSource {
        kind: "github".into(),
        host: "api.github.com".into(),
        project: "org/repo".into(),
        path: String::new(),
        revision: "b".repeat(40),
    };
    let bucket = WorkspaceBucket {
        source,
        reference: "main".into(),
        file: false,
        storage: BucketStorage::Remote,
        manifest: Arc::from(vec![
            entry("b.json", "b"),
            entry("a.json", "a"),
            entry("missing.json", "c"),
            ManifestEntry {
                blob: "not-a-blob-id".into(),
                ..entry("c.json", "d")
            },
        ]),
    };
    let selection = Selection {
        files: vec![supplied("a.json", "{}"), supplied("b.json", "[]"), supplied("c.json", "{}")],
        skipped: 0,
    };
    Workspace::default().with_bucket(selection, bucket).unwrap()
}
fn supplied(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
/// `workspace` as storage restores it: the given files only, and buckets whose manifests come back separately.
fn without_bodies(workspace: &Workspace, kept: &[&str]) -> Workspace {
    Workspace {
        files: workspace
            .files
            .iter()
            .filter(|file| kept.contains(&file.path.as_str()))
            .cloned()
            .collect(),
        ..workspace.clone()
    }
}

#[test]
fn test_activity_keywords_read_unique_text_keywords() {
    let aircraft = json!({"subject": "DJI Matrice 350 RTK", "subjectScheme": "ACORN model", "valueUri": "acorn:drone/dji-matrice-350-rtk"});
    let value = json!({"meta": {"keywords": ["fusion", {"subject": "materials", "subjectScheme": "ANZSRC"}, "fusion", 7, aircraft]}});
    assert_eq!(activity_keywords(&value), BTreeSet::from(["fusion", "materials"]));
    assert!(activity_keywords(&json!({"meta": {}})).is_empty());
}
#[test]
fn test_batch_files_keep_only_json_files() {
    let file = |path: &str| SuppliedFile {
        path: path.into(),
        content: "{}".into(),
    };
    let files = [file("a/index.json"), file("a/index.yaml"), file("a/notes.md"), file("b/index.json")];
    let paths = batch_files(&files).into_iter().map(|file| file.path).collect::<Vec<_>>();
    assert_eq!(paths, ["a/index.json", "b/index.json"]);
}
#[test]
fn test_bucket_storage_names_round_trip_and_default_to_saved() {
    for mode in BucketStorage::ALL {
        assert_eq!(BucketStorage::named(mode.name()), mode);
        assert_eq!(
            serde_json::to_value(mode).unwrap(),
            json!(mode.name()),
            "interface values spell the stored names"
        );
        assert!(!mode.label().is_empty() && !mode.description().is_empty());
    }
    assert_eq!(BucketStorage::ALL.first(), Some(&BucketStorage::Saved), "the default is offered first");
    assert_eq!(BucketStorage::named("unknown"), BucketStorage::Saved);
}
#[test]
fn test_file_format_for_loaded_content() {
    assert_eq!(MimeType::from("record.json").format_name().as_deref(), Some("json"));
    assert_eq!(MimeType::from("record.yaml").format_name().as_deref(), Some("yaml"));
    assert_eq!(MimeType::from("record.md").format_name().as_deref(), Some("markdown"));
    assert_eq!(MimeType::from("record.jsonld").format_name().as_deref(), Some("json-ld"));
    assert_eq!(MimeType::from("record.toml").format_name().as_deref(), Some("toml"));
    assert_eq!(MimeType::from("project/.acorn.toml").format_name().as_deref(), Some("toml"));
    assert_eq!(MimeType::from("cover.svg").format_name().as_deref(), None);
}
#[test]
fn test_file_set_ignores_selection_and_validations_but_not_new_content() {
    let workspace = planning_workspace();
    let files = FileSet::from(&workspace);
    let first = workspace.files.first().unwrap().clone();
    let path = first.path.clone();
    let selected = Workspace {
        selected: Some(path.clone()),
        validations: BTreeMap::from([(path.clone(), json!({"valid": true}))]),
        skipped: 3,
        ..workspace.clone()
    };
    assert_eq!(
        FileSet::from(&selected),
        files,
        "selection, validations and skip count leave the file set equal"
    );
    assert!(
        files.validations.is_empty() && files.selected.is_none(),
        "the file set carries files and sources only"
    );
    let edited = workspace.with_file(SuppliedFile {
        path: path.clone(),
        content: first.content.to_string().into(),
    });
    assert_ne!(FileSet::from(&edited.unwrap()), files, "new content with equal text is a new file set");
    let unbucketed = Workspace {
        buckets: BTreeMap::new(),
        ..workspace.clone()
    };
    assert_ne!(FileSet::from(&unbucketed), files, "bucket changes are part of the file set");
}
#[test]
fn test_folder_modes_label_project_standalone_and_no_wiki_folders() {
    let workspace = planning_workspace();
    let modes = folder_modes(&workspace, &workspace.planning_sources());
    assert_eq!(
        modes,
        BTreeMap::from([
            ("bucket-1/alpha".to_string(), SourceMode::ProjectWithWiki),
            ("bucket-1/beta".to_string(), SourceMode::ProjectWithoutWiki),
            ("bucket-1/plans".to_string(), SourceMode::StandaloneWiki),
        ])
    );
    let research = Workspace {
        files: workspace.files.iter().filter(|file| !file.path.contains("/.wiki/")).cloned().collect(),
        ..workspace.clone()
    };
    assert!(folder_modes(&research, &research.planning_sources()).is_empty());
}
#[test]
fn test_held_bodies_list_present_manifest_entries_relative_to_their_bucket() {
    let held = without_bodies(&remote_workspace(), &["bucket-1/a.json"]).bodies(BodyState::Held);
    assert_eq!(held.len(), 1);
    let bucket = held.first().unwrap();
    assert_eq!(bucket.prefix, "bucket-1");
    assert_eq!(bucket.entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), ["a.json"]);
    assert!(remote_workspace()
        .bodies(BodyState::Pending)
        .iter()
        .all(|pending| pending.entries.iter().all(|entry| entry.path == "missing.json")));
}
#[test]
fn test_loaded_file_matches_page_input() {
    let json = SuppliedFile {
        path: "project/index.json".into(),
        content: "{}".into(),
    };
    let yaml = SuppliedFile {
        path: "project/index.yaml".into(),
        content: "title: Test".into(),
    };
    let svg = SuppliedFile {
        path: "project/banner.svg".into(),
        content: "<svg/>".into(),
    };
    let long_text = SuppliedFile {
        path: "project/notes.txt".into(),
        content: "x".repeat(Tool::Inspect.limit() + 1).into(),
    };
    assert!(file_loadable(&json, Tool::Activity));
    assert!(file_loadable(&json, Tool::Format));
    assert!(!file_loadable(&yaml, Tool::Activity));
    assert!(file_loadable(&yaml, Tool::Format));
    for extension in ["jsonld", "rdf", "ttl"] {
        let file = SuppliedFile {
            path: format!("project/record.{extension}"),
            content: "source".into(),
        };
        assert!(file_loadable(&file, Tool::Format));
    }
    assert!(file_loadable(
        &SuppliedFile {
            path: "project/index.md".into(),
            content: "# Project".into()
        },
        Tool::Format
    ));
    assert!(file_loadable(
        &SuppliedFile {
            path: "project/index.zonf".into(),
            content: "{}".into()
        },
        Tool::Format
    ));
    assert!(file_loadable(
        &SuppliedFile {
            path: "project/index.jsonc".into(),
            content: "{}".into()
        },
        Tool::Format
    ));
    assert!(file_loadable(&yaml, Tool::Standard));
    let toml = SuppliedFile {
        path: "project/index.toml".into(),
        content: "title = \"Test\"".into(),
    };
    assert!(!file_loadable(&toml, Tool::Activity));
    assert!([Tool::Crosswalk, Tool::Format, Tool::Standard]
        .into_iter()
        .all(|tool| file_loadable(&toml, tool)));
    assert!(!file_loadable(&svg, Tool::Standard));
    assert!(!file_loadable(&long_text, Tool::Inspect));
}
#[test]
fn test_pdf_planning_assets_are_not_loaded_into_text_tools() {
    let pdf = SuppliedFile {
        path: ".wiki/_assets/brief.pdf".into(),
        content: "data:application/pdf;base64,JVBERi0=".into(),
    };
    let pikchr = SuppliedFile {
        path: ".wiki/_assets/flow.pikchr".into(),
        content: "box".into(),
    };
    assert!(!file_loadable(&pdf, Tool::Format));
    assert!(!file_loadable(&pdf, Tool::Diff));
    assert!(file_loadable(&pikchr, Tool::Diff));
}
#[test]
fn test_pending_bodies_list_missing_manifest_entries_relative_to_their_bucket() {
    let workspace = remote_workspace();
    assert!(workspace.bodies(BodyState::Pending).is_empty(), "a loaded bucket holds every body");
    let restored = without_bodies(&workspace, &["bucket-1/a.json"]);
    let pending = restored.bodies(BodyState::Pending);
    assert_eq!(pending.len(), 1);
    let first = pending.first().unwrap();
    assert_eq!(first.prefix, "bucket-1");
    assert_eq!(first.source, workspace.buckets.get("bucket-1").unwrap().source);
    assert_eq!(
        first.entries.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(),
        ["b.json"],
        "entries name files as the repository does"
    );
    assert_eq!(first.entries.first().unwrap().blob, "b".repeat(40));
}
#[test]
fn test_planning_folder_matches_only_exact_wiki_names() {
    assert!(planning_folder(".wiki"));
    for name in [".wiki-other", ".wiki-backup", "wiki", ".Wiki", "a.wiki"] {
        assert!(!planning_folder(name), "{name}");
    }
}
#[test]
fn test_planning_summary_counts_wikis_and_source_modes() {
    let workspace = planning_workspace();
    assert_eq!(
        planning_summary(&workspace.planning_sources()).as_deref(),
        Some("2 planning wikis · 1 project with planning wiki · 1 project without planning wiki · 1 standalone planning wiki")
    );
    assert_eq!(planning_summary(&[]), None);
    assert_eq!(ModeLabel(SourceMode::StandaloneWiki).to_string(), "Standalone planning wiki");
    assert_eq!(SourceMode::StandaloneWiki.to_string(), "standalone-wiki");
}
#[test]
fn test_rebased_keeps_both_windows_changes() {
    let base = Workspace {
        files: vec![
            supplied("a.json", "{}"),
            supplied("b.json", "{}"),
            supplied("c.json", "{}"),
            supplied("d.json", "{}"),
        ],
        validations: BTreeMap::from([("a.json".into(), json!({"valid": true})), ("b.json".into(), json!({"valid": true}))]),
        selected: Some("a.json".into()),
        ..Workspace::default()
    };
    let shared = |index: usize| base.files.get(index).unwrap().clone();
    let own = Workspace {
        files: vec![supplied("a.json", "[1]"), shared(1), shared(3), supplied("own.json", "{}")],
        validations: BTreeMap::from([("b.json".into(), json!({"valid": true})), ("own.json".into(), json!({"valid": true}))]),
        selected: Some("own.json".into()),
        ..base.clone()
    };
    let stored = Workspace {
        files: vec![shared(0), supplied("b.json", "[2]"), shared(2), supplied("other.json", "{}")],
        validations: BTreeMap::from([("a.json".into(), json!({"valid": true})), ("b.json".into(), json!({"valid": false}))]),
        selected: Some("other.json".into()),
        ..base.clone()
    };
    let next = own.rebased(&StorageBaseline::from(&base), &stored);
    let contents = next.files.iter().map(|file| (file.path.as_str(), &*file.content)).collect::<Vec<_>>();
    assert_eq!(contents, [("a.json", "[1]"), ("b.json", "[2]"), ("other.json", "{}"), ("own.json", "{}")]);
    assert_eq!(next.selected.as_deref(), Some("own.json"));
    assert_eq!(
        next.validations,
        BTreeMap::from([("b.json".into(), json!({"valid": false})), ("own.json".into(), json!({"valid": true}))]),
        "a result stays only with the content it was computed for"
    );
    let update = next.storage_update(&StorageBaseline::from(&stored)).unwrap();
    let changed = update
        .get("changed")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["path"].clone())
        .collect::<Vec<_>>();
    assert_eq!(
        changed,
        [json!("a.json"), json!("own.json")],
        "only this window's changes are left to save"
    );
}
#[test]
fn test_rebased_keeps_this_window_when_the_combination_is_invalid() {
    let source = remote_workspace().buckets.get("bucket-1").unwrap().source.clone();
    let own = Workspace {
        files: vec![supplied("own.json", "{}")],
        source: Some(source),
        ..Workspace::default()
    };
    assert_eq!(
        own.rebased(&StorageBaseline::default(), &remote_workspace()),
        own,
        "one origin and buckets cannot be combined"
    );
}
#[test]
fn test_rebased_leaves_out_files_of_a_replaced_bucket() {
    let stored = Workspace {
        validations: BTreeMap::from([("bucket-1/a.json".into(), json!({"valid": true}))]),
        ..remote_workspace()
    };
    let bucket = stored.buckets.get("bucket-1").unwrap().clone();
    let source = WorkspaceSource {
        project: "org/another".into(),
        ..bucket.source.clone()
    };
    let own = Workspace {
        files: vec![supplied("bucket-1/own.json", "{}")],
        buckets: BTreeMap::from([(
            "bucket-1".into(),
            WorkspaceBucket {
                manifest: Arc::default(),
                source,
                ..bucket
            },
        )]),
        ..Workspace::default()
    };
    assert!(!stored.files.is_empty());
    assert_eq!(own.rebased(&StorageBaseline::default(), &stored), own);
}
#[test]
fn test_rebased_takes_the_stored_workspace_when_nothing_is_unsaved() {
    let base = remote_workspace();
    let baseline = StorageBaseline::from(&base);
    let stored = Workspace {
        files: vec![supplied("bucket-1/a.json", "[1]"), supplied("other.json", "{}")],
        selected: Some("other.json".into()),
        ..base.clone()
    };
    let next = base.rebased(&baseline, &stored);
    assert_eq!(next, stored);
    assert_eq!(
        next.storage_update(&StorageBaseline::from(&stored)),
        None,
        "contents are shared, so nothing is saved again"
    );
    assert_eq!(baseline.workspace(), Some(base));
    assert_eq!(StorageBaseline::default().workspace(), None);
}
#[test]
fn test_remote_bucket_restores_from_its_manifest_without_bodies() {
    let workspace = remote_workspace();
    let stored = Workspace {
        selected: Some("bucket-1/b.json".into()),
        ..without_bodies(&workspace, &[])
    };
    let value = serde_json::to_value(&stored).unwrap();
    assert_eq!(value.pointer("/buckets/bucket-1/storage"), Some(&json!("remote")));
    let restored = serde_json::from_value::<Workspace>(value).unwrap().restored();
    assert_eq!(
        restored.map(|restored| restored.bodies(BodyState::Pending).first().unwrap().entries.len()),
        Some(2),
        "a bucket with no body left restores from its manifest, selecting a file it lists"
    );
    let unlisted = Workspace {
        selected: Some("bucket-1/c.json".into()),
        ..stored.clone()
    };
    assert_eq!(unlisted.restored(), None, "the selection must name a held or listed file");
    let bare = Workspace {
        buckets: stored
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let manifest = Arc::default();
                (prefix.clone(), WorkspaceBucket { manifest, ..bucket.clone() })
            })
            .collect(),
        selected: None,
        ..stored.clone()
    };
    assert_eq!(bare.restored(), None, "a bucket needs files or a manifest");
    let escaped = Workspace {
        buckets: stored
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let manifest = Arc::from(vec![ManifestEntry {
                    path: "elsewhere/b.json".into(),
                    ..bucket.manifest.first().unwrap().clone()
                }]);
                (prefix.clone(), WorkspaceBucket { manifest, ..bucket.clone() })
            })
            .collect(),
        selected: None,
        ..stored
    };
    assert_eq!(escaped.restored(), None, "manifest entries stay inside their bucket");
}
#[test]
fn test_skipped_folder_names_fit_the_saved_limit() {
    let longest = (10..50).map(|index| format!("{index}{}", "\"".repeat(126))).collect::<Vec<_>>().join(",");
    let saved = serde_json::json!({ "skippedFolders": skipped_folder_names(&longest).join(", ") }).to_string();
    assert!(saved.len() > 8_000 && saved.len() <= LOADER_LIMIT, "{} bytes", saved.len());
    let loader = include_str!("../../assets/effects.js");
    assert!(loader.contains(&format!("const skippedFoldersLimit = {LOADER_LIMIT};")));
}
#[test]
fn test_skipped_folder_names_trim_dedupe_and_reject_paths() {
    assert_eq!(skipped_folder_names(DEFAULT_SKIPPED_FOLDERS), [".git", "node_modules", "target"]);
    assert_eq!(
        skipped_folder_names(" dist,\n.git, dist , ,a/b, ..,c\\d,build"),
        ["dist", ".git", "build"]
    );
    assert_eq!(
        skipped_folder_names(&(0..40).map(|index| format!("f{index}")).collect::<Vec<_>>().join(",")).len(),
        32
    );
    assert!(skipped_folder_names("").is_empty());
}
#[test]
fn test_storage_update_sends_manifests_apart_from_metadata_once() {
    let workspace = remote_workspace();
    let full = workspace.storage_update(&StorageBaseline::default()).unwrap();
    assert_eq!(
        full.pointer("/manifests/bucket-1")
            .and_then(Value::as_array)
            .map(|entries| entries.iter().map(|entry| entry["path"].clone()).collect::<Vec<_>>()),
        Some(vec![json!("bucket-1/a.json"), json!("bucket-1/b.json")])
    );
    assert_eq!(full.pointer("/workspace/buckets/bucket-1/storage"), Some(&json!("remote")));
    assert_eq!(
        full.pointer("/workspace/buckets/bucket-1/manifest"),
        None,
        "metadata never carries a manifest"
    );
    let saved = StorageBaseline::from(&workspace);
    let selected = Workspace {
        selected: Some("bucket-1/b.json".into()),
        ..workspace.clone()
    };
    assert_eq!(
        selected.storage_update(&saved).unwrap().pointer("/manifests"),
        None,
        "an unchanged manifest is not sent again"
    );
    let kept = Workspace {
        buckets: workspace
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let storage = BucketStorage::Saved;
                (prefix.clone(), WorkspaceBucket { storage, ..bucket.clone() })
            })
            .collect(),
        ..workspace.clone()
    };
    let promoted = kept.storage_update(&saved).unwrap();
    assert_eq!(
        promoted.pointer("/workspace/buckets/bucket-1/storage"),
        None,
        "the default mode is omitted"
    );
    assert_eq!(promoted.pointer("/manifests"), None, "a mode change keeps the manifest");
    let restored = without_bodies(&workspace, &["bucket-1/a.json", "bucket-1/c.json"]);
    let baseline = StorageBaseline::from(&restored);
    let hydrated = restored
        .with_bodies(restored.bodies(BodyState::Pending).first().unwrap(), vec![supplied("b.json", "[]")])
        .unwrap();
    assert_eq!(
        hydrated.storage_update(&baseline).unwrap().pointer("/changed/0/path"),
        Some(&json!("bucket-1/b.json")),
        "a body storage did not adopt is saved"
    );
    let adopted = baseline.with_files(hydrated.files.iter().filter(|file| file.path == "bucket-1/b.json"));
    assert_eq!(hydrated.storage_update(&adopted), None, "an adopted body counts as stored");
    let unknown = StorageBaseline::default().with_files(&hydrated.files);
    assert!(
        hydrated.storage_update(&unknown).unwrap().pointer("/paths").is_some(),
        "an unknown baseline stays unknown"
    );
}
#[test]
fn test_tag_colors_repeat_after_palette_and_ignore_project_order() {
    let tags = (0..=TAG_COLOR_COUNT).map(|index| format!("tag-{index:02}")).collect::<Vec<_>>();
    let first = tags.first().expect("first tag");
    let wrapped = tags.get(TAG_COLOR_COUNT).expect("tag after the palette");
    let project = |keywords: Vec<String>| Project {
        id: String::new(),
        title: String::new(),
        summary: String::new(),
        paths: Vec::new(),
        organizations: Vec::new(),
        keywords,
    };
    let projects = [project(tags.clone()), project(vec![first.clone()])];
    let colors = tag_colors(&projects);
    assert_eq!(colors.len(), TAG_COLOR_COUNT + 1);
    assert_eq!(colors.values().copied().collect::<BTreeSet<_>>().len(), TAG_COLOR_COUNT);
    assert_eq!(colors.get(first.as_str()), colors.get(wrapped.as_str()));
    assert_eq!(colors, tag_colors(&[projects[1].clone(), projects[0].clone()]));
}
#[test]
fn test_tree_children_keep_folders_first_in_both_directions() {
    let paths = vec!["z.txt".into(), "b/index.json".into(), "a.txt".into(), "a/index.json".into()];
    assert_eq!(
        tree_children(&paths, "", false),
        vec![(false, "a".into()), (false, "b".into()), (true, "a.txt".into()), (true, "z.txt".into())]
    );
    assert_eq!(
        tree_children(&paths, "", true),
        vec![(false, "b".into()), (false, "a".into()), (true, "z.txt".into()), (true, "a.txt".into())]
    );
}
#[test]
fn test_visible_file_paths_preserve_matching_hierarchy() {
    let files = vec![
        SuppliedFile {
            path: "Gold/index.json".into(),
            content: "{}".into(),
        },
        SuppliedFile {
            path: "Gold/banner.svg".into(),
            content: "<svg/>".into(),
        },
        SuppliedFile {
            path: "Other/notes.txt".into(),
            content: "notes".into(),
        },
    ];
    let gold = SearchPattern::new("gold", false, false).expect("literal query");
    let all = SearchPattern::new("", false, false).expect("empty query");
    let every = ["json", "yaml", "markdown", "text", "image", "other"]
        .map(str::to_owned)
        .into_iter()
        .collect::<BTreeSet<_>>();
    assert_eq!(
        visible_file_paths(&files, &gold, &every, None),
        vec!["Gold/index.json", "Gold/banner.svg"]
    );
    assert_eq!(
        visible_file_paths(&files, &all, &BTreeSet::from(["image".to_owned()]), None),
        vec!["Gold/banner.svg"]
    );
    assert_eq!(visible_file_paths(&files, &gold, &every, Some(Tool::Activity)), vec!["Gold/index.json"]);
    let case_sensitive = SearchPattern::new("gold", false, true).expect("literal query");
    assert!(visible_file_paths(&files, &case_sensitive, &every, None).is_empty());
    let regex = SearchPattern::new(r"Gold/.*\.svg$", true, true).expect("regex query");
    assert_eq!(visible_file_paths(&files, &regex, &every, None), vec!["Gold/banner.svg"]);
    let selected = BTreeSet::from(["json".to_owned(), "text".to_owned()]);
    assert_eq!(
        visible_file_paths(&files, &all, &selected, None),
        vec!["Gold/index.json", "Other/notes.txt"]
    );
    assert!(visible_file_paths(&files, &all, &BTreeSet::new(), None).is_empty());
}
#[test]
fn test_with_bodies_adds_only_listed_missing_files_and_keeps_edits() {
    let workspace = remote_workspace();
    let edited = workspace.with_file(supplied("bucket-1/a.json", r#"{"edited":true}"#)).unwrap();
    let restored = without_bodies(&edited, &["bucket-1/a.json", "bucket-1/c.json"]);
    let pending = restored.bodies(BodyState::Pending).remove(0);
    let fetched = vec![supplied("a.json", "{}"), supplied("b.json", "[]"), supplied("unlisted.json", "{}")];
    let next = restored.with_bodies(&pending, fetched.clone()).unwrap();
    assert_eq!(
        next.files.iter().map(|file| (file.path.as_str(), &*file.content)).collect::<Vec<_>>(),
        [
            ("bucket-1/a.json", r#"{"edited":true}"#),
            ("bucket-1/b.json", "[]"),
            ("bucket-1/c.json", "{}")
        ],
        "an edit made while fetching is kept, and an unlisted path is ignored"
    );
    assert_eq!(next.selected, restored.selected);
    let refreshed = Workspace {
        buckets: restored
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let source = WorkspaceSource {
                    revision: "c".repeat(40),
                    ..bucket.source.clone()
                };
                (prefix.clone(), WorkspaceBucket { source, ..bucket.clone() })
            })
            .collect(),
        ..restored.clone()
    };
    assert_eq!(
        refreshed.with_bodies(&pending, fetched.clone()),
        None,
        "a bucket moved to another commit takes no old bodies"
    );
    assert_eq!(restored.without_bucket("bucket-1").with_bodies(&pending, fetched), None);
}
#[test]
fn test_with_bucket_namespaces_the_loader_manifest() {
    let workspace = remote_workspace();
    let bucket = workspace.buckets.get("bucket-1").unwrap();
    assert_eq!(bucket.storage, BucketStorage::Remote);
    assert_eq!(
        bucket.manifest.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(),
        ["bucket-1/a.json", "bucket-1/b.json"],
        "entries for refused files and invalid blob ids are dropped, and the rest sorted into the namespace"
    );
}
#[test]
fn test_with_refresh_keeps_edits_and_reused_files_and_reports_conflicts() {
    let (selection, bucket) = refreshable(
        "a",
        &[
            ("same.md", "1"),
            ("edited.md", "2"),
            ("gone-edited.md", "3"),
            ("gone.md", "4"),
            ("plain.md", "5"),
        ],
    );
    let loaded = Workspace::default().with_bucket(selection, bucket).unwrap();
    let edited = ["bucket-1/edited.md", "bucket-1/gone-edited.md", "bucket-1/local.md"]
        .map(String::from)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut base = ["edited.md", "gone-edited.md", "local.md"].iter().fold(loaded, |next, path| {
        next.with_file(supplied(&format!("bucket-1/{path}"), "mine")).unwrap()
    });
    base.validations.insert("bucket-1/same.md".into(), json!({"valid": true}));
    base.selected = Some("bucket-1/edited.md".into());
    let same = base.files.iter().find(|file| file.path == "bucket-1/same.md").unwrap().content.clone();
    // The new commit changes edited.md and plain.md, removes both gone files, adds new.md and keeps same.md.
    let (fetched, next_bucket) = refreshable("b", &[("edited.md", "6"), ("plain.md", "7"), ("new.md", "8"), ("same.md", "1")]);
    let fetched = Selection {
        files: fetched.files.into_iter().filter(|file| file.path != "same.md").collect(),
        skipped: 0,
    };
    let (next, conflicts) = base.with_refresh(fetched, next_bucket, &["same.md".into()], &edited).unwrap();
    let contents = next
        .files
        .iter()
        .map(|file| (file.path.as_str(), &*file.content))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        contents,
        BTreeMap::from([
            ("bucket-1/edited.md", "mine"),
            ("bucket-1/gone-edited.md", "mine"),
            ("bucket-1/local.md", "mine"),
            ("bucket-1/new.md", "new.md@8"),
            ("bucket-1/plain.md", "plain.md@7"),
            ("bucket-1/same.md", "same.md@1"),
        ])
    );
    assert!(
        Arc::ptr_eq(&next.files.iter().find(|file| file.path == "bucket-1/same.md").unwrap().content, &same),
        "reused files keep their content"
    );
    assert_eq!(
        next.validations.get("bucket-1/same.md"),
        Some(&json!({"valid": true})),
        "unchanged files keep their validation"
    );
    assert_eq!(next.selected.as_deref(), Some("bucket-1/edited.md"));
    assert_eq!(next.buckets.get("bucket-1").unwrap().source.revision, "b".repeat(40));
    assert_eq!(
        conflicts,
        [
            RefreshConflict {
                path: "bucket-1/edited.md".into(),
                upstream: Some("edited.md@6".into()),
            },
            RefreshConflict {
                path: "bucket-1/gone-edited.md".into(),
                upstream: None,
            },
        ]
    );
}
#[test]
fn test_with_refresh_refuses_when_a_reused_file_is_gone() {
    let (selection, bucket) = refreshable("a", &[("same.md", "1")]);
    let base = Workspace::default().with_bucket(selection, bucket).unwrap();
    let (_, next_bucket) = refreshable("b", &[("same.md", "1"), ("other.md", "2")]);
    let refused = base.with_refresh(Selection::default(), next_bucket, &["other.md".into()], &BTreeSet::new());
    assert!(refused.unwrap_err().contains("changed while the bucket refreshed"));
}
#[test]
fn test_with_refresh_replaces_a_bucket_without_a_manifest() {
    let (selection, bucket) = refreshable("a", &[("old.md", "1")]);
    let base = Workspace::default()
        .with_bucket(
            selection,
            WorkspaceBucket {
                manifest: Arc::default(),
                ..bucket
            },
        )
        .unwrap();
    let (fetched, next_bucket) = refreshable("b", &[("new.md", "2")]);
    let edited = BTreeSet::from(["bucket-1/old.md".to_owned()]);
    let (next, conflicts) = base.with_refresh(fetched, next_bucket, &[], &edited).unwrap();
    assert_eq!(next.files.iter().map(|file| file.path.as_str()).collect::<Vec<_>>(), ["bucket-1/new.md"]);
    assert!(conflicts.is_empty());
}
#[test]
fn test_with_resolution_takes_or_keeps_the_local_file() {
    let (selection, bucket) = refreshable("a", &[("a.md", "1"), ("b.md", "2")]);
    let base = Workspace::default()
        .with_bucket(selection, bucket)
        .unwrap()
        .with_file(supplied("bucket-1/a.md", "mine"))
        .unwrap();
    let changed = RefreshConflict {
        path: "bucket-1/a.md".into(),
        upstream: Some("theirs".into()),
    };
    let removed = RefreshConflict {
        path: "bucket-1/b.md".into(),
        upstream: None,
    };
    let content = |workspace: &Workspace, path: &str| workspace.files.iter().find(|file| file.path == path).map(|file| file.content.to_string());
    let taken = base.with_resolution(&changed, Resolution::Upstream).unwrap();
    assert_eq!(content(&taken, "bucket-1/a.md").as_deref(), Some("theirs"));
    assert_eq!(
        content(&base.with_resolution(&changed, Resolution::Local).unwrap(), "bucket-1/a.md").as_deref(),
        Some("mine")
    );
    assert_eq!(
        content(&base.with_resolution(&changed, Resolution::Both).unwrap(), "bucket-1/a.md").as_deref(),
        Some("mine")
    );
    let dropped = base.with_resolution(&removed, Resolution::Upstream).unwrap();
    assert_eq!(content(&dropped, "bucket-1/b.md"), None);
    assert!(dropped.selected.as_deref().is_none_or(|path| path != "bucket-1/b.md"));
}
#[test]
fn test_with_storage_changes_only_the_named_bucket() {
    let workspace = remote_workspace();
    let saved = workspace.with_storage("bucket-1", BucketStorage::Saved).unwrap();
    let bucket = saved.buckets.get("bucket-1").unwrap();
    assert_eq!(bucket.storage, BucketStorage::Saved);
    assert!(Arc::ptr_eq(&bucket.manifest, &workspace.buckets.get("bucket-1").unwrap().manifest));
    assert_eq!((&saved.files, &saved.selected), (&workspace.files, &workspace.selected));
    let update = saved.storage_update(&StorageBaseline::from(&workspace)).unwrap();
    assert_eq!(update.pointer("/changed"), Some(&json!([])), "a mode change sends metadata alone");
    assert_eq!(update.pointer("/workspace/buckets/bucket-1/storage"), None);
    assert_eq!(workspace.with_storage("bucket-9", BucketStorage::Cached), None);
}
#[test]
fn test_with_stored_changes_keeps_the_held_manifest() {
    let workspace = remote_workspace();
    let metadata = Workspace {
        files: Vec::new(),
        buckets: workspace
            .buckets
            .iter()
            .map(|(prefix, bucket)| {
                let manifest = Arc::default();
                (prefix.clone(), WorkspaceBucket { manifest, ..bucket.clone() })
            })
            .collect(),
        ..workspace.clone()
    };
    let changes = StoredChanges {
        changed: vec![supplied("bucket-1/a.json", r#"{"x":1}"#)],
        removed: Vec::new(),
        workspace: metadata,
    };
    let next = workspace.with_stored_changes(changes).unwrap();
    let manifest = |workspace: &Workspace| Arc::clone(&workspace.buckets.get("bucket-1").unwrap().manifest);
    assert!(Arc::ptr_eq(&manifest(&next), &manifest(&workspace)));
}
