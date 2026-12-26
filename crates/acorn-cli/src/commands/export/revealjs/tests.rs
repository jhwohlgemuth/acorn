#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use std::fs::{copy, write};
use tempfile::{tempdir, TempDir};

const EPIC: &str = "---\ntype: Plan\ntitle: Shared work\ndescription: Two plans.\nstatus: ready\nexecution: coordination\ncode: E-TST\n---\n\n# Outcome\n\nBoth plans land.\n";
const PLAN: &str = "---\ntype: Plan\ntitle: Test plan\ndescription: A plan.\nstatus: ready\n---\n\n# Outcome\n\nIt works.\n\n```pikchr\nbox \"A\"; arrow; box \"B\"\n```\n\n# Execution phases\n\n## TST-01 — Do it\n\n- Status: ready\n";
/// A project beside its image, as `<root>/hecate/index.json`.
fn project(root: &TempDir) -> PathBuf {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/data/highlight/hecate");
    let folder = root.path().join("hecate");
    create_dir_all(&folder).unwrap();
    copy(fixture.join("index.json"), folder.join("index.json")).unwrap();
    copy(fixture.join("00.png"), folder.join("00.png")).unwrap();
    folder.join("index.json")
}
fn render(job: &Job, deck: &DeckOptions) -> String {
    job.render(&[], deck).unwrap().html
}
fn wiki(root: &TempDir) -> PathBuf {
    let wiki = root.path().join(".wiki");
    create_dir_all(wiki.join("features/folder/_assets")).unwrap();
    write(wiki.join("features/single.md"), PLAN).unwrap();
    write(wiki.join("features/folder/index.md"), PLAN).unwrap();
    write(wiki.join("features/folder/_assets/flow.pikchr"), "circle").unwrap();
    write(wiki.join("epic.md"), EPIC).unwrap();
    wiki
}

#[test]
fn test_deck_options_reach_the_presentation() {
    let root = tempdir().unwrap();
    let path = project(&root);
    let options = DeckOptions {
        notes: Notes::Omit,
        template: Some("research-highlight".to_string()),
        theme: Some(Theme::Uswds),
        ..DeckOptions::default()
    };
    let jobs = Records::new(Some(&path), vec![path.clone()]).unwrap().jobs(false, &options).unwrap();
    let html = render(jobs.first().unwrap(), &options);
    assert_eq!(jobs.first().unwrap().name, "hecate");
    assert!(html.contains("layout-highlight") && html.contains("data:image/png;base64,"));
    assert!(!html.contains("hecate/index.json"), "notes hold the source path");
    let folder = root.path().to_string_lossy().replace('\\', "/");
    let html = render(jobs.first().unwrap(), &DeckOptions::default());
    assert!(
        html.contains("Source: hecate/index.json") && !html.contains(&folder),
        "only the relative path is shown"
    );
}
#[test]
fn test_deck_options_read_plugin_files() {
    let root = tempdir().unwrap();
    let path = root.path().join("clock.js");
    write(&path, "window.RevealClock = { id: 'clock', init: () => {} };").unwrap();
    let with = |builtin: Option<Vec<Plugin>>, files: Vec<PathBuf>| DeckOptions {
        builtin,
        files,
        ..DeckOptions::default()
    };
    let plugins = with(None, vec![path]).plugins().unwrap();
    assert_eq!(plugins.extension.names(), ["clock.js"]);
    assert_eq!(plugins.builtin, Plugins::default().builtin);
    assert_eq!(with(Some(Vec::new()), Vec::new()).plugins().unwrap(), Plugins::none());
    let missing = with(None, vec![root.path().join("missing.js")]).plugins().unwrap_err().to_string();
    assert!(missing.contains("missing.js"), "{missing}");
}
#[test]
fn test_diagram_renderers_match_the_browser_workspace() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let copies = [
        ("diagram.js", "diagram.js"),
        ("vendor/mermaid/LICENSE", "vendor/mermaid.LICENSE"),
        ("vendor/mermaid/mermaid.min.js", "vendor/mermaid/mermaid.min.js"),
        ("vendor/pikchr/LICENSE", "vendor/pikchr/LICENSE"),
        ("vendor/pikchr/pikchr.js", "vendor/pikchr/pikchr.js"),
        ("vendor/pikchr/pikchr.wasm", "vendor/pikchr/pikchr.wasm"),
    ];
    for (copy, original) in copies {
        let ours = read(root.join("assets").join(copy)).unwrap();
        let theirs = read(root.join("../acorn-web/assets").join(original)).unwrap();
        assert!(ours == theirs, "copy {original} to assets/{copy}");
    }
}
#[test]
fn test_job_refuses_templates_for_other_sources() {
    let root = tempdir().unwrap();
    let path = project(&root);
    let refused = |template: &str| {
        let options = DeckOptions {
            template: Some(template.to_string()),
            ..DeckOptions::default()
        };
        let jobs = Records::new(Some(&path), vec![path.clone()]).unwrap().jobs(false, &options);
        jobs.err().unwrap().to_string()
    };
    assert!(refused("plan-review").contains("use one of: project-brief"));
    assert!(refused("missing").contains("Unknown slide template"));
}
#[test]
fn test_job_saves_drawings_beside_the_source_and_reuses_them() {
    let root = tempdir().unwrap();
    let path = project(&root);
    let mut record: serde_json::Value = serde_json::from_str(&read_text(&path).unwrap()).unwrap();
    record["sections"]["mission"] = "```pikchr\nbox \"A\"\n```".into();
    write(&path, serde_json::to_string_pretty(&record).unwrap()).unwrap();
    let load = || {
        let records = Records::new(Some(&path), vec![path.clone()]).unwrap();
        records.jobs(false, &DeckOptions::default()).unwrap().remove(0)
    };
    let job = load();
    let requests = job.content.requests();
    let request = *requests.first().unwrap();
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\"/>";
    let drawing = request.accept(svg, &request.target).unwrap();
    assert!(matches!(job.saved(request), SavedFile::New(_)));
    job.save(request, &drawing).unwrap();
    assert!(matches!(job.saved(request), SavedFile::Current(_)));
    let saved = read_text(&path).unwrap();
    assert!(saved.contains("acorn-diagram-mission-1.svg"), "{saved}");
    let again = load();
    assert_eq!(
        again.render(core::slice::from_ref(&drawing), &DeckOptions::default()).unwrap(),
        job.render(&[drawing], &DeckOptions::default()).unwrap()
    );
}
#[test]
fn test_records_combine_or_keep_projects_apart() {
    let root = tempdir().unwrap();
    let path = project(&root);
    let records = || Records::new(Some(root.path()), vec![path.clone(), path.clone()]).unwrap();
    let combined = records().jobs(true, &DeckOptions::default()).unwrap();
    assert_eq!(combined.iter().map(|job| job.name.as_str()).collect::<Vec<_>>(), [COMBINED_NAME]);
    assert!(records()
        .jobs(false, &DeckOptions::default())
        .err()
        .unwrap()
        .to_string()
        .contains("share an identifier"));
    assert!(Records::new(Some(root.path()), Vec::new()).is_err());
}
#[test]
fn test_records_image_never_leaves_the_selected_folder() {
    let root = tempdir().unwrap();
    let path = project(&root);
    write(root.path().join("outside.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    let records = Records::new(Some(&path.with_file_name("")), vec![path.clone()]).unwrap();
    let mut activity = ResearchActivity::read(path.clone()).unwrap();
    assert!(matches!(records.image(&path, &activity), Some(ImageData::Raster(_))));
    let mut image = |url: &str| {
        let record = format!("{{\"media\": [{{\"caption\": \"A\", \"contentUrl\": \"{url}\"}}]}}");
        let media: serde_json::Value = serde_json::from_str(&record).unwrap();
        activity.meta.media = serde_json::from_value(media["media"].clone()).unwrap();
        match records.image(&path, &activity) {
            | Some(ImageData::Missing(reason)) => reason,
            | other => panic!("{url} gave {other:?}"),
        }
    };
    assert!(image("https://example.com/a.png").contains("web address"));
    assert!(image("../outside.png").contains("not found"));
    assert!(image("gone.png").contains("not found"));
}
#[test]
fn test_supplied_template_file_arranges_the_deck() {
    let root = tempdir().unwrap();
    let path = project(&root);
    let file = root.path().join("ours.json");
    let options = DeckOptions {
        template: Some(file.to_string_lossy().to_string()),
        ..DeckOptions::default()
    };
    let jobs = || Records::new(Some(&path), vec![path.clone()]).unwrap().jobs(false, &options);
    let refused = || jobs().err().unwrap().to_string();
    assert!(refused().contains("Read slide template"));
    let ours = r#"{"version":1,"id":"ours","title":"Ours","description":"One slide.","sources":["project"],"slides":[{"layout":"title"}]}"#;
    write(&file, ours).unwrap();
    assert_eq!(render(jobs().unwrap().first().unwrap(), &options).matches("<section class=").count(), 1);
    write(&file, ours.replace("[\"project\"]", "[\"plan\"]")).unwrap();
    assert!(refused().contains("does not accept this source"));
    write(&file, ours.replace("\"version\":1", "\"version\":9")).unwrap();
    assert!(refused().contains("version 9"));
}
#[test]
fn test_wiki_path_loads_plans_and_epics() {
    let root = tempdir().unwrap();
    let wiki = wiki(&root);
    let job = |path: &str| {
        let plan = WikiPath::locate(&wiki.join(path)).unwrap();
        let content = plan.content().unwrap();
        Job::new(plan.base, plan.name, content, &DeckOptions::default()).unwrap()
    };
    let single = job("features/single.md");
    assert_eq!((single.name.as_str(), single.template.id.as_str()), ("features-single", "plan-review"));
    let targets: Vec<&str> = single.content.requests().iter().map(|request| request.target.as_str()).collect();
    assert_eq!(targets, [".wiki/_assets/diagrams/features/single/outcome-1.svg"]);
    assert_eq!(job("features/folder").name, "features-folder");
    assert_eq!(job("epic.md").template.id, "epic-overview");
}
#[test]
fn test_wiki_path_refuses_what_is_not_a_plan() {
    let root = tempdir().unwrap();
    let wiki = wiki(&root);
    let refused = |path: &str| WikiPath::locate(&wiki.join(path)).unwrap().content().err().unwrap().to_string();
    write(wiki.join("note.md"), "# A note\n").unwrap();
    write(wiki.join("large.md"), "x".repeat(2_097_153)).unwrap();
    assert!(refused("gone.md").contains("Read plan"));
    assert!(refused("large.md").contains("plan limit"));
    assert!(refused("note.md").contains("not a plan"));
    assert!(WikiPath::locate(&root.path().join("README.md")).is_none());
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(wiki.join("epic.md"), wiki.join("link.md")).unwrap();
        assert!(refused("link.md").contains("not a regular file"));
    }
}
