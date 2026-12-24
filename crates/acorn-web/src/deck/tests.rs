#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::session::{WorkspaceBucket, WorkspaceSource};
use serde_json::json;

const FIXTURE: &str = include_str!("../../../../tests/fixtures/data/highlight/hecate/index.json");
const PLAN: &str = "---\ntype: Plan\ntitle: Drawn plan\nstatus: ready\n---\n\n# Outcome\n\n```pikchr\nbox \"A\"\n```\n\n# Execution phases\n\n## DRW-01 — Draw\n\n- Status: ready\n";
const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\" viewBox=\"0 0 10 10\"><path d=\"M0 0h10\"/></svg>";
/// The Hecate project with a Pikchr fence in its mission, validated.
fn activity() -> Workspace {
    let mut value: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    value["sections"]["mission"] = json!("```pikchr\nbox \"A\"\n```");
    let content = serde_json::to_string_pretty(&value).unwrap();
    let mut workspace = Workspace {
        files: vec![
            file("hecate/index.json", &content),
            file("hecate/00.png", "data:image/png;base64,iVBORw0KGgo="),
        ],
        ..Workspace::default()
    };
    workspace
        .validations
        .insert("hecate/index.json".into(), json!({"valid": true, "value": value}));
    workspace
}
fn drawn(workspace: &Workspace, selection: &DeckSelection) -> (Request, Drawing) {
    let content = workspace.deck_content(selection, &DeckImages::new()).unwrap();
    let request = content.requests().first().copied().cloned().unwrap();
    let drawing = request.accept(SVG, &request.target).unwrap();
    (request, drawing)
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
fn plan(workspace: &Workspace) -> DeckSelection {
    DeckSelection::Plan(workspace.planning().portfolio.plans.first().unwrap().id.to_string())
}
fn text<'a>(workspace: &'a Workspace, path: &str) -> &'a str {
    let found = workspace.files.iter().find(|file| file.path == path);
    found.map(|file| &*file.content).unwrap_or_else(|| panic!("no {path}"))
}

#[test]
fn test_images_come_from_the_same_source_as_the_record() {
    let workspace = activity();
    let selection = DeckSelection::Projects(vec!["hecate/index.json".into()]);
    let images = workspace.deck_images(&selection);
    assert_eq!(images.keys().collect::<Vec<_>>(), ["hecate/index.json"]);
    let report = |images: &DeckImages| {
        let report = workspace.deck_content(&selection, images).unwrap().report;
        report.into_iter().filter(|entry| entry.code == "image-missing").count()
    };
    assert_eq!((report(&images), report(&DeckImages::new())), (0, 1));
}
#[test]
fn test_names_keep_their_extension() {
    let path = format!("p/.wiki/{}/{}.md", "deep-folder".repeat(6), "long plan".repeat(6));
    let workspace = Workspace {
        files: vec![file(&path, PLAN)],
        ..Workspace::default()
    };
    let name = workspace.deck_name(&plan(&workspace));
    assert_eq!(name.len(), 100);
    assert!(
        name.starts_with("deep-folder") && name.ends_with(".html") && !name.contains(' '),
        "{name}"
    );
}
#[test]
fn test_only_current_validated_projects_are_presented() {
    let mut workspace = activity();
    let path = "hecate/index.json".to_string();
    let selection = DeckSelection::Projects(vec![path.clone()]);
    assert_eq!(workspace.deck_name(&selection), "hecate.html");
    assert_eq!(
        workspace.deck_name(&DeckSelection::Projects(vec![path.clone(), path.clone()])),
        "acorn-combined.html"
    );
    workspace.validations.get_mut(&path).unwrap()["stale"] = json!(true);
    assert!(workspace
        .deck_content(&selection, &DeckImages::new())
        .unwrap_err()
        .contains("Validate hecate/index.json"));
}
#[test]
fn test_plan_drawings_stay_in_the_repository_that_holds_the_plan() {
    let source = WorkspaceSource {
        kind: "gitlab".into(),
        host: "gitlab.example.org".into(),
        project: "team/repo".into(),
        path: String::new(),
        revision: "a".repeat(40),
    };
    let bucket = WorkspaceBucket {
        source,
        reference: "main".into(),
        file: false,
        storage: Default::default(),
        manifest: Default::default(),
    };
    let local = Workspace {
        files: vec![file("p/.wiki/features/drawn.md", PLAN)],
        ..Workspace::default()
    };
    let namespaced = Workspace {
        files: vec![file("repo/.wiki/features/drawn.md", PLAN)],
        buckets: [("repo".to_string(), bucket)].into(),
        ..Workspace::default()
    };
    for (workspace, saved) in [
        (local, "p/.wiki/_assets/diagrams/features/drawn/outcome-1.svg"),
        (namespaced, "repo/.wiki/_assets/diagrams/features/drawn/outcome-1.svg"),
    ] {
        let selection = plan(&workspace);
        assert_eq!(workspace.deck_name(&selection), "features-drawn.html");
        let (request, drawing) = drawn(&workspace, &selection);
        assert!(matches!(workspace.deck_saved(&selection, &request), SavedFile::New(_)));
        let (next, warning) = workspace.with_drawing(&selection, &request, &drawing).unwrap();
        assert_eq!((text(&next, saved), warning), (drawing.svg(), None));
        assert!(matches!(next.deck_saved(&selection, &request), SavedFile::Current(_)));
    }
}
#[test]
fn test_project_drawings_join_the_project_media_once() {
    let workspace = activity();
    let selection = DeckSelection::Projects(vec!["hecate/index.json".into()]);
    let (request, drawing) = drawn(&workspace, &selection);
    let (next, warning) = workspace.with_drawing(&selection, &request, &drawing).unwrap();
    let name = drawing.target().rsplit('/').next().unwrap();
    assert_eq!(warning, None);
    assert_eq!(text(&next, &format!("hecate/{name}")), drawing.svg());
    assert_eq!(text(&next, "hecate/index.json").matches(name).count(), 1);
    let (again, _) = next.with_drawing(&selection, &request, &drawing).unwrap();
    assert_eq!(text(&again, "hecate/index.json"), text(&next, "hecate/index.json"));
}
