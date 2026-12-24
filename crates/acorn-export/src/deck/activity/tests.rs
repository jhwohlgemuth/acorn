#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Raster, Template};

const HECATE: &str = include_str!("../../../../../tests/fixtures/data/highlight/hecate/index.json");
fn activity(json: &str) -> ResearchActivity {
    serde_json::from_str(json).unwrap()
}
fn minimal(title: &str) -> ResearchActivity {
    ResearchActivity::init().title(title.to_string()).build()
}
fn png() -> ImageData {
    ImageData::Raster(Raster::new(b"\x89PNG\r\n\x1a\nrest".to_vec()).unwrap())
}
fn project(sources: &[ActivitySource<'_>]) -> Content<Part> {
    Content::activities(sources, &ProjectionOptions::default()).unwrap()
}

#[test]
fn test_activity_classification_and_draft_label_every_deck() {
    let mut secret = minimal("Secret work");
    secret.meta.classification = Some(ClassificationLevel::Secret);
    secret.meta.draft = false;
    secret.sections = Some(Sections::init().research(acorn_schema::standard::rads::Research::init().build()).build());
    let draft = minimal("Draft work");
    let sources = [ActivitySource::new(&draft, "a.json"), ActivitySource::new(&secret, "b.json")];
    assert_eq!(project(&sources).labels, ["SECRET", "DRAFT"]);
    assert_eq!(project(&sources[1..]).labels, ["SECRET"]);
}
#[test]
fn test_activity_fences_become_requests_beside_the_record() {
    let mut work = activity(HECATE);
    if let Some(sections) = work.sections.as_mut() {
        sections.approach = vec!["Plain *stars* stay".to_string(), "```mermaid\nflowchart LR\n  A --> B\n```".to_string()];
    }
    let draft = project(&[ActivitySource::new(&work, "lab/index.json")]);
    let targets: Vec<&str> = draft.requests().iter().map(|request| request.target.as_str()).collect();
    assert_eq!(targets, ["lab/acorn-diagram-approach-1.svg"]);
    let content = draft.finish(&[]);
    let approach = content.overview.section(Key::Approach).unwrap();
    assert_eq!(approach.parts[0].text(), "Plain *stars* stay");
    assert!(approach.parts[1].text().contains("could not be drawn"));
    assert!(content.report.iter().any(|entry| entry.code == "diagram-not-drawn"));
}
#[test]
fn test_activity_fences_of_records_in_one_folder_stay_apart() {
    let fenced = |label: &str| {
        let mut work = activity(HECATE);
        if let Some(sections) = work.sections.as_mut() {
            sections.mission = format!("<!-- private -->\n\n```pikchr\nbox \"{label}\"\n```");
        }
        work
    };
    let (first, second) = (fenced("A"), fenced("B"));
    let draft = project(&[ActivitySource::new(&first, "lab/a.json"), ActivitySource::new(&second, "lab/b.json")]);
    let targets: Vec<&str> = draft.requests().iter().map(|request| request.target.as_str()).collect();
    assert_eq!(targets, ["lab/acorn-diagram-a--mission-1.svg", "lab/acorn-diagram-b--mission-1.svg"]);
    let hidden = draft.report.iter().filter(|entry| entry.message.contains("1 HTML comments")).count();
    assert_eq!(hidden, 2);
}
#[test]
fn test_activity_full_record_projects_every_section() {
    let work = activity(HECATE);
    let draft = project(&[ActivitySource::new(&work, "hecate/index.json").with_image(png())]);
    let keys: Vec<Key> = draft.overview.sections.iter().map(|section| section.key).collect();
    for key in [
        Key::Identity,
        Key::Image,
        Key::Mission,
        Key::Challenge,
        Key::Approach,
        Key::Impact,
        Key::Achievements,
        Key::Research,
        Key::Organizations,
        Key::Contact,
        Key::Credits,
    ] {
        assert!(keys.contains(&key), "{key}");
    }
    assert!(!keys.contains(&Key::Capabilities));
    assert_eq!(draft.overview.notes.len(), 1);
    let omitted: Vec<&str> = draft.report.iter().filter_map(|entry| entry.path.as_deref()).collect();
    assert_eq!(omitted, ["aspect", "meta.keywords"]);
}
#[test]
fn test_activity_highlight_matches_the_reference_powerpoint_fields() {
    let work = activity(HECATE);
    let content = project(&[ActivitySource::new(&work, "hecate/index.json").with_image(png())]).finish(&[]);
    let deck = Template::builtin("research-highlight").unwrap().arrange(&content).unwrap();
    let [slide] = deck.slides.as_slice() else {
        panic!("the reference record fits one slide, not {}", deck.slides.len())
    };
    let headings: Vec<&str> = slide.panels.iter().filter_map(|panel| panel.heading.as_deref()).collect();
    assert_eq!(slide.title, "HECATE: Path to Truly Self-Driving Networks");
    assert_eq!(slide.subtitle.as_deref(), Some("Machine learning to optimize network flows in real time"));
    assert_eq!(headings, ["Scientific Achievement", "Significance and Impact", "Technical Approach"]);
    let credits = slide.panels.last().unwrap().blocks[0].text();
    for value in [
        "Mariam Kiran",
        "Federal Institute of Espírito Santo",
        "Early Career Research Program",
        "Kalyan Perumalla and Hal Finkel",
        "10.1109/SCW63240.2024.00117",
    ] {
        assert!(credits.contains(value), "{value}");
    }
    assert_eq!(slide.footer.as_ref().map(|footer| footer.end.as_str()), Some("Energy.gov/science"));
    assert!(slide.notes.iter().any(|note| note.starts_with("TALKING POINTS")));
}
#[test]
fn test_activity_missing_image_leaves_a_placeholder_and_warning() {
    let work = activity(HECATE);
    let source = ActivitySource::new(&work, "hecate/index.json").with_image(ImageData::Missing("the file is missing".to_string()));
    let content = project(&[source]).finish(&[]);
    let [Block::Image(image)] = content.overview.section(Key::Image).unwrap().parts.as_slice() else {
        panic!("one image")
    };
    assert_eq!(image.size(), 0);
    assert!(content
        .report
        .iter()
        .any(|entry| entry.code == "image-missing" && entry.message.contains("00.png")));
}
#[test]
fn test_activity_problems_are_named() {
    let message = |sources: &[ActivitySource<'_>]| Content::activities(sources, &ProjectionOptions::default()).unwrap_err().to_string();
    assert!(message(&[]).contains("at least one"));
    let untitled = minimal(" ");
    assert!(message(&[ActivitySource::new(&untitled, "a.json")]).contains("a.json has no title"));
    let mut published = minimal("Published");
    published.meta.draft = false;
    published.sections = None;
    assert!(message(&[ActivitySource::new(&published, "b.json")]).contains("no sections"));
    let one = minimal("One");
    let many: Vec<ActivitySource<'_>> = (0..=MAX_SOURCES).map(|_| ActivitySource::new(&one, "c.json")).collect();
    assert!(message(&many).contains("up to 100"));
}
#[test]
fn test_activity_several_projects_share_contents_and_contacts() {
    let (first, second) = (activity(HECATE), minimal("Second"));
    let draft = project(&[ActivitySource::new(&first, "a.json"), ActivitySource::new(&second, "b.json")]).with_title("Fall review");
    assert_eq!(
        (draft.kind, draft.members.len(), draft.overview.title.as_str()),
        (SourceKind::Projects, 2, "Fall review")
    );
    let content = draft.finish(&[]);
    assert_eq!(
        content.overview.section(Key::Contents).unwrap().parts[0].text(),
        "HECATE: Path to Truly Self-Driving Networks\nSecond"
    );
}
#[test]
fn test_activity_updates_are_optional_and_newest_first() {
    let mut json: serde_json::Value = serde_json::from_str(HECATE).unwrap();
    let entry = |day: u32| serde_json::json!({"identifier": format!("e-{day}"), "projectId": "hecate", "timestamp": format!("2026-01-{day:02}T00:00:00Z"), "category": "research", "state": "completed", "summary": format!("Day {day}")});
    json["logbook"] = serde_json::json!({"entries": (1..=8).map(entry).collect::<Vec<_>>()});
    let work: ResearchActivity = serde_json::from_value(json).unwrap();
    let source = [ActivitySource::new(&work, "a.json")];
    let left = |content: &Content<Part>| {
        content
            .report
            .iter()
            .find(|entry| entry.path.as_deref() == Some("logbook"))
            .map(|entry| entry.message.clone())
    };
    let without = project(&source);
    assert!(without.overview.section(Key::Updates).is_none());
    assert_eq!(left(&without).as_deref(), Some("8 logbook entries are not shown"));
    let options = ProjectionOptions {
        updates: Detail::Include,
        ..ProjectionOptions::default()
    };
    let with = Content::activities(&source, &options).unwrap();
    assert_eq!(left(&with).as_deref(), Some("2 logbook entries are not shown"));
    assert!(with.finish(&[]).overview.section(Key::Updates).unwrap().parts[0]
        .text()
        .starts_with("2026-01-08: Day 8\n2026-01-07"));
}
