use crate::workspace::{
    activity_keywords, batch_files, file_loadable, folder_modes, planning_folder, planning_summary, skipped_folder_names, tag_colors, top_topics,
    tree_children, visible_file_paths, ModeLabel, TAG_COLOR_COUNT,
};
use acorn_core::util::MimeType;
use acorn_schema::planning::SourceMode;
use acorn_web::operations::Tool;
use acorn_web::research_index::Project;
use acorn_web::search::SearchPattern;
use acorn_web::session::{FileSet, SuppliedFile, Workspace, WorkspaceBucket, WorkspaceSource};
use acorn_web::util::constants::DEFAULT_SKIPPED_FOLDERS;
use alloc::collections::{BTreeMap, BTreeSet};
use serde_json::json;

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
            },
        )]),
        ..Workspace::default()
    }
}

#[test]
fn test_activity_keywords_read_unique_text_keywords() {
    let value = json!({"meta": {"keywords": ["fusion", "materials", "fusion", 7]}});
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
fn test_top_topics_counts_activities_once_and_sorts_by_frequency() {
    let files = (0..4)
        .map(|index| SuppliedFile {
            path: format!("{index}.json"),
            content: "".into(),
        })
        .collect::<Vec<_>>();
    let values = [
        json!({"meta":{"keywords":["mapping","mapping","visualization"]}}),
        json!({"meta":{"keywords":["mapping","geospatial"]}}),
        json!({"meta":{"keywords":["geospatial","visualization"]}}),
        json!({"meta":{"keywords":["mapping"]}}),
    ];
    let records = files.iter().zip(values.iter()).collect::<Vec<_>>();
    assert_eq!(
        top_topics(&records),
        [("mapping".into(), 3), ("geospatial".into(), 2), ("visualization".into(), 2)]
    );
    assert!(top_topics(&[]).is_empty());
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
