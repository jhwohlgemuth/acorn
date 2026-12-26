#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::{Piece, Raster, Template};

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
fn test_activity_aspect_levels_are_compared_across_projects() {
    let project_of = |title: &str, aspect: serde_json::Value| {
        let mut value: serde_json::Value = serde_json::from_str(HECATE).unwrap();
        value["title"] = title.into();
        value["aspect"] = aspect;
        serde_json::from_value::<ResearchActivity>(value).unwrap()
    };
    let real = serde_json::json!([{ "Real": { "modality": "signal", "quality": "Gold", "license": "MIT" } }, { "Synthetic": {} }]);
    let works = [
        project_of(
            "Alpha: One",
            serde_json::json!({ "autonomy": "Manual", "portability": "AutomatedInstaller", "maturity": 9, "data": real }),
        ),
        project_of("Beta: Two", serde_json::json!({ "autonomy": "HumanPrimary", "maturity": 1 })),
        project_of("Gamma", serde_json::json!({})),
    ];
    let sources: Vec<_> = works.iter().map(|work| ActivitySource::new(work, "index.json")).collect();
    let text = |group: &Group<Part>, key: Key| {
        let section = group.section(key);
        section.and_then(|section| section.parts.first()).and_then(Piece::block).map(Block::text)
    };
    let content = project(&sources);
    let [alpha, _, gamma] = content.members.as_slice() else {
        panic!("three projects")
    };
    assert_eq!(
        text(alpha, Key::Aspect).unwrap(),
        "Autonomy: Manual (0 of 5)\nPortability: Automated installer (4 of 5)\nMaturity: Proven (5 of 5, TRL 9)\nReal data: Signal, gold quality, MIT"
    );
    assert_eq!(text(alpha, Key::AspectChart).unwrap(), "Autonomy: 0\nPortability: 4\nMaturity: 5");
    assert_eq!((text(gamma, Key::Aspect), text(gamma, Key::AspectChart)), (None, None));
    let overview = &content.overview;
    assert_eq!(text(overview, Key::AspectChart).unwrap(), "Autonomy: 1\nPortability: 4\nMaturity: 3");
    let summary = text(overview, Key::AspectSummary).unwrap();
    assert!(
        summary.starts_with("Projects: 2 of 3 state levels\nAutonomy: 1 on average, Manual to Human-as-primary"),
        "{summary}"
    );
    let table = text(overview, Key::AspectProjects).unwrap();
    assert!(
        table.starts_with("Project | Autonomy")
            && table.contains("Beta")
            && !table.contains("Beta: Two")
            && table.contains("Not stated")
            && !table.contains("Gamma"),
        "{table}"
    );
    let one = project(&sources[1..]);
    let shared = [Key::AspectChart, Key::AspectProjects, Key::AspectSummary].map(|key| text(&one.overview, key));
    assert_eq!(shared, [None, None, None], "one project is nothing to compare");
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
        Key::Aspect,
        Key::AspectChart,
        Key::Organizations,
        Key::Contact,
        Key::Credits,
    ] {
        assert!(keys.contains(&key), "{key}");
    }
    assert!(!keys.contains(&Key::Capabilities));
    assert_eq!(draft.overview.notes.len(), 1);
    let omitted: Vec<&str> = draft.report.iter().filter_map(|entry| entry.path.as_deref()).collect();
    assert_eq!(omitted, ["meta.keywords"]);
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
fn test_activity_three_projects_are_counted_and_two_are_not() {
    let project_of = |status: &str, level: u8| {
        let mut value: serde_json::Value = serde_json::from_str(HECATE).unwrap();
        value["meta"]["status"] = status.into();
        value["aspect"]["maturity"] = level.into();
        serde_json::from_value::<ResearchActivity>(value).unwrap()
    };
    let works = [project_of("active", 7), project_of("active", 2), project_of("completed", 9)];
    let sources: Vec<_> = works.iter().map(|work| ActivitySource::new(work, "index.json")).collect();
    let chart = |content: &Content<Part>, key: Key| {
        let section = content.overview.section(key);
        section.and_then(|section| section.parts.first()).and_then(Piece::block).map(Block::text)
    };
    let three = project(&sources);
    assert_eq!(chart(&three, Key::StatusChart).as_deref(), Some("Active: 2\nCompleted: 1"));
    let levels = chart(&three, Key::MaturityChart).unwrap();
    assert_eq!(levels.lines().count(), 3, "{levels}");
    assert_eq!(chart(&three, Key::References).unwrap().lines().count(), 1, "one work of three projects");
    assert_eq!(chart(&project(&sources[..2]), Key::StatusChart), None);
}
#[test]
fn test_activity_three_projects_count_once_for_each_funder_and_keyword() {
    let mut value: serde_json::Value = serde_json::from_str(HECATE).unwrap();
    value["meta"]["sponsors"] = serde_json::json!(["Alpha", "Alpha", "Beta"].map(|name| serde_json::json!({ "name": name, "awards": [] })));
    value["meta"]["keywords"] = serde_json::json!(["machine-learning", "machine learning", "networks"]);
    let work = serde_json::from_value::<ResearchActivity>(value).unwrap();
    let source = ActivitySource::new(&work, "index.json");
    let content = project(&[source.clone(), source.clone(), source]);
    let chart = |key: Key| content.overview.section(key).unwrap().parts[0].block().unwrap().text();
    assert_eq!(chart(Key::FundersChart), "Alpha: 3\nBeta: 3");
    assert_eq!(chart(Key::KeywordsChart), "Machine learning: 3\nNetworks: 3");
}
#[test]
fn test_activity_unplaced_content_is_reported_unless_it_is_elsewhere() {
    let mut work = activity(HECATE);
    if let Some(sections) = work.sections.as_mut() {
        sections.approach = vec!["```mermaid\nflowchart LR\n  A --> B\n```".to_string()];
    }
    let source = ActivitySource::new(&work, "index.json");
    let report = |id: &str, sources: &[ActivitySource<'_>]| {
        let content = Template::builtin(id).unwrap().select(project(sources));
        content.report.into_iter().filter_map(|entry| entry.path).collect::<Vec<_>>()
    };
    let highlights = report("project-highlights", core::slice::from_ref(&source));
    assert!(
        highlights.iter().any(|path| path.eq_ignore_ascii_case("approach")),
        "a diagram is content too: {highlights:?}"
    );
    assert!(highlights.iter().any(|path| path.eq_ignore_ascii_case("references")));
    let portfolio = report("portfolio-review", &[source.clone(), source]);
    assert!(
        !portfolio.iter().any(|path| path.eq_ignore_ascii_case("references")),
        "one list has them all: {portfolio:?}"
    );
}
#[test]
fn test_activity_unshown_keywords_are_reported() {
    let work = activity(HECATE);
    let source = ActivitySource::new(&work, "index.json");
    let report = |id: &str, count: usize| {
        let content = Template::builtin(id).unwrap().select(project(&vec![source.clone(); count]));
        let paths = content.report.into_iter().filter_map(|entry| entry.path);
        paths.filter(|path| path.contains("keywords")).collect::<Vec<_>>()
    };
    assert_eq!(
        report("portfolio-review", 2),
        ["meta.keywords", "meta.keywords"],
        "two projects have no chart"
    );
    assert_eq!(report("portfolio-review", 3), Vec::<String>::new(), "a chart counts them");
    assert_eq!(
        report("project-highlights", 3),
        ["Most common keywords"],
        "the template leaves the chart out"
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
