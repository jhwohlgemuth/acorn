use acorn_schema::bucket::{BucketSourceIdentity, BucketSourceKind};
use acorn_schema::planning::SourceMode;
use acorn_web::session::{
    valid_path, FileMode, Selection, SuppliedFile, Workspace, WorkspaceBucket, WorkspacePath, WorkspaceSource, FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT,
};
use alloc::collections::BTreeMap;

const ALPHA: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/alpha.md");
const INDEX: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/index.md");
const SOLO: &str = include_str!("../../../../tests/fixtures/planning/standalone-wiki/.wiki/solo.md");

fn bucket(kind: &str, project: &str) -> WorkspaceBucket {
    WorkspaceBucket {
        source: WorkspaceSource {
            kind: kind.into(),
            host: if kind == "github" { "api.github.com" } else { "gitlab.example.org" }.into(),
            project: project.into(),
            path: String::new(),
            revision: "a".repeat(40),
        },
        reference: "main".into(),
        file: false,
    }
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
fn titles(workspace: &Workspace, path: &str) -> Vec<String> {
    let planning = workspace.planning();
    workspace
        .related_plans(&planning, path)
        .iter()
        .map(|plan| plan.title().to_string())
        .collect()
}
/// Two repositories with an adjacent project wiki, one standalone wiki, and local research without a wiki.
fn workspace() -> Workspace {
    let mut files = vec![
        file("bucket-1/alpha/.wiki/index.md", INDEX),
        file("bucket-1/alpha/.wiki/alpha.md", ALPHA),
        file("bucket-1/alpha/activities/index.json", "{}"),
        file("bucket-1/beta/index.json", "{}"),
        file("bucket-2/.wiki/solo.md", SOLO),
        file("research/index.json", "{}"),
    ];
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Workspace {
        files,
        buckets: BTreeMap::from([
            ("bucket-1".into(), bucket("github", "org/alpha")),
            ("bucket-2".into(), bucket("gitlab", "group/plans")),
        ]),
        ..Workspace::default()
    }
}

#[test]
fn test_planning_assets_are_accepted_only_inside_wiki_folders() {
    assert!(valid_path("project/.wiki/_assets/brief.pdf"));
    assert!(valid_path(".wiki/flow.pikchr"));
    for path in [
        "project/docs/brief.pdf",
        "project/.wiki-other/brief.pdf",
        "flow.pikchr",
        ".wiki.pdf",
        "project/.wiki/../brief.pdf",
    ] {
        assert!(!valid_path(path), "{path}");
    }
}
#[test]
fn test_planning_assets_store_only_verified_pdf_bytes() {
    let selected = Workspace::default().replace(Selection {
        files: vec![
            file(".wiki/brief.pdf", "data:application/pdf;base64,JVBERi0xLjQK"),
            file(".wiki/fake.pdf", "data:application/pdf;base64,bm90IHBkZg=="),
            file(".wiki/flow.pikchr", "box \"Plan\""),
            file(".wiki/raw.pdf", "%PDF-1.4"),
        ],
        skipped: 0,
    });
    let paths: Vec<&str> = selected.files.iter().map(|file| file.path.as_str()).collect();
    assert_eq!(paths, [".wiki/brief.pdf", ".wiki/flow.pikchr"]);
    assert_eq!(selected.skipped, 2);
    let chosen = Workspace {
        selected: Some(".wiki/brief.pdf".into()),
        ..selected
    };
    assert_eq!(chosen.content(), "");
}
#[test]
fn test_planning_associates_only_same_parent_research() {
    let workspace = workspace();
    assert!(!titles(&workspace, "bucket-1/alpha/activities/index.json").is_empty());
    assert!(titles(&workspace, "bucket-1/beta/index.json").is_empty());
    assert!(titles(&workspace, "research/index.json").is_empty());
    assert!(titles(&workspace, "bucket-1/alpha/.wiki/alpha.md").is_empty());
}
#[test]
fn test_planning_files_read_only_bounded_wiki_markdown() {
    let mut workspace = workspace();
    workspace.files.push(file("notes/readme.md", "# Notes"));
    let files = workspace.planning_input(FileMode::Read);
    let text: Vec<&str> = files.iter().filter(|file| file.text.is_some()).map(|file| file.path.as_str()).collect();
    assert_eq!(text, ["alpha/.wiki/alpha.md", "alpha/.wiki/index.md", ".wiki/solo.md"]);
    assert_eq!(files.len(), workspace.files.len());
    assert!(files.len() <= FILE_COUNT && files.iter().map(|file| file.size).sum::<u64>() <= TOTAL_LIMIT as u64);
}
#[test]
fn test_planning_is_deterministic_and_recomputed_from_files() {
    let workspace = workspace();
    assert_eq!(workspace.planning(), workspace.planning());
    let without = Workspace {
        files: workspace.files.iter().filter(|file| !file.path.contains(".wiki")).cloned().collect(),
        ..workspace.clone()
    };
    assert!(without.planning().portfolio.plans.is_empty());
    assert!(Workspace::default().planning().portfolio.sources.is_empty());
}
#[test]
fn test_planning_input_metadata_mode_copies_no_text() {
    let files = workspace().planning_input(FileMode::Metadata);
    assert!(files.iter().all(|file| file.text.is_none()));
    assert_eq!(files.len(), workspace().files.len());
}
#[test]
fn test_planning_keeps_bucket_provenance_and_source_modes() {
    let planning = workspace().planning();
    let sources: Vec<(Option<&str>, SourceMode, &str)> = planning
        .portfolio
        .sources
        .iter()
        .map(|source| {
            (
                source.bucket.as_ref().map(|bucket| bucket.name.as_str()),
                source.mode,
                source.project.as_str(),
            )
        })
        .collect();
    assert_eq!(
        sources,
        [
            (None, SourceMode::ProjectWithoutWiki, ""),
            (Some("bucket-1"), SourceMode::ProjectWithWiki, "alpha"),
            (Some("bucket-1"), SourceMode::ProjectWithoutWiki, "beta"),
            (Some("bucket-2"), SourceMode::StandaloneWiki, ""),
        ]
    );
    let kinds: Vec<(&str, BucketSourceKind, &str)> = planning
        .portfolio
        .plans
        .iter()
        .filter_map(|plan| plan.bucket.as_ref())
        .filter_map(|bucket| {
            bucket
                .source
                .as_ref()
                .map(|source| (bucket.name.as_str(), source.kind(), source.locator()))
        })
        .collect();
    assert!(kinds.contains(&("bucket-1", BucketSourceKind::GitHub, "https://github.com/org/alpha")));
    assert!(kinds.contains(&("bucket-2", BucketSourceKind::GitLab, "https://gitlab.example.org/group/plans")));
    assert!(planning.portfolio.plans.iter().all(|plan| plan.id.as_str().starts_with("bucket-")));
}
#[test]
fn test_planning_location_maps_buckets_legacy_and_local_paths() {
    let workspace = workspace();
    let (named, path) = workspace.planning_location("bucket-2/.wiki/solo.md");
    assert_eq!((named.map(|value| value.name), path.as_str()), (Some("bucket-2".into()), ".wiki/solo.md"));
    assert_eq!(workspace.planning_location("research/index.json"), (None, "research/index.json".into()));
    let legacy = Workspace {
        files: vec![file(".wiki/solo.md", SOLO)],
        source: Some(bucket("github", "org/legacy").source),
        ..Workspace::default()
    };
    let (named, path) = legacy.planning_location(".wiki/solo.md");
    assert_eq!((named.map(|value| value.name), path.as_str()), (Some("bucket-1".into()), ".wiki/solo.md"));
}
#[test]
fn test_planning_folder_and_sources_skip_plan_text() {
    let workspace = workspace();
    let sources = workspace.planning_sources();
    assert_eq!(sources, workspace.planning().portfolio.sources);
    let folders: Vec<Option<String>> = sources.iter().map(|source| workspace.planning_folder(source)).collect();
    assert_eq!(
        folders,
        [None, Some("bucket-1/alpha".into()), Some("bucket-1/beta".into()), Some("bucket-2".into())]
    );
}
#[test]
fn test_planning_source_identity_comes_from_workspace_source() {
    let github = bucket("github", "org/alpha").source;
    let gitlab = bucket("gitlab", "group/plans").source;
    let other = WorkspaceSource {
        kind: "forgejo".into(),
        ..gitlab.clone()
    };
    assert_eq!(BucketSourceKind::from(&github), BucketSourceKind::GitHub);
    assert_eq!(BucketSourceKind::from(&other), BucketSourceKind::Git);
    assert_eq!(github.locator(), "https://github.com/org/alpha");
    assert_eq!(gitlab.locator(), "https://gitlab.example.org/group/plans");
    let identity = BucketSourceIdentity::from(&gitlab);
    assert_eq!(
        (identity.kind(), identity.locator()),
        (BucketSourceKind::GitLab, "https://gitlab.example.org/group/plans")
    );
    let named = github.bucket("bucket-1");
    assert_eq!(
        (named.name.as_str(), named.source.map(|source| source.kind())),
        ("bucket-1", Some(BucketSourceKind::GitHub))
    );
}
#[test]
fn test_planning_reports_malformed_and_oversized_sources() {
    let workspace = Workspace {
        files: vec![
            file(".wiki/bad.md", "---\ntype: Plan\ntitle: [unclosed\n---\n# Body"),
            file(".wiki/large.md", &"x".repeat(2_097_153)),
        ],
        ..Workspace::default()
    };
    let planning = workspace.planning();
    assert!(planning.summary.errors >= 2, "{:?}", planning.portfolio.diagnostics);
    assert!(planning
        .portfolio
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.path.as_deref() == Some(".wiki/large.md")));
}
#[test]
fn test_supplied_file_stored_size_verifies_data_urls() {
    let size = |path: &str, content: &str| file(path, content).stored_size();
    let pdf = "data:application/pdf;base64,JVBERi0xLjQK";
    assert_eq!(size(".wiki/brief.pdf", pdf), Some(pdf.len()));
    assert_eq!(size(".wiki/brief.pdf", "data:image/png;base64,JVBERi0xLjQK"), None);
    assert_eq!(size("cover.png", pdf), None);
    assert_eq!(size("notes.md", "text"), Some(4));
    assert_eq!(size("notes.md", &"x".repeat(FILE_LIMIT + 1)), None);
}
#[test]
fn test_workspace_path_composes_safety_format_and_planning_rules() {
    let path = WorkspacePath::from("project/.wiki/_assets/flow.pikchr");
    assert_eq!(path.parts, ["project", ".wiki", "_assets", "flow.pikchr"]);
    assert!(path.is_safe() && path.has_extension() && path.is_planning_asset() && !path.is_supported() && path.is_valid());
    assert!(!WorkspacePath::from("a//b.json").is_safe());
    assert!(!WorkspacePath::from("C:/b.json").is_safe());
    assert!(!WorkspacePath::from("README").has_extension());
    assert!(!WorkspacePath::from(".wiki.pdf").is_planning_asset());
    assert!(WorkspacePath::from("a/b.json").is_supported());
}
