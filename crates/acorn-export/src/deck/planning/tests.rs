#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unwrap_used
)]
use super::*;
use crate::deck::Template;
use acorn_schema::planning::WorkspaceFile;

const PHASED: &str = "---\ntitle: Alpha\ndescription: Alpha description.\nstatus: blocked\nexecution: phased\n---\n";
fn portfolio(files: &[(&str, String)]) -> Portfolio {
    let files: Vec<WorkspaceFile> = files
        .iter()
        .map(|(path, text)| WorkspaceFile {
            bucket: None,
            path: format!(".wiki/{path}"),
            size: text.len() as u64,
            text: Some(text.clone()),
        })
        .collect();
    Portfolio::new(&files)
}
fn project(portfolio: &Portfolio, path: &str) -> Result<Content, DeckError> {
    let plan = portfolio.plans.iter().find(|plan| plan.path == path).unwrap();
    let source = PlanSource {
        diagrams: &[],
        plan,
        portfolio,
    };
    Content::planning(&source, &ProjectionOptions::default()).map(|draft| draft.finish(&[]))
}
fn text(content: &Content, key: Key) -> String {
    let parts = content
        .overview
        .section(key)
        .map(|section| section.parts.iter().map(Block::text).collect::<Vec<_>>());
    parts.unwrap_or_default().join("\n")
}

#[test]
fn test_planning_epic_lists_children_and_leaves_proposed_hours_out() {
    let child = |title: &str, status: &str, body: &str| {
        format!("---\ntitle: {title}\nstatus: {status}\nexecution: phased\n---\n# Execution phases\n\n{body}")
    };
    let epic = "---\ntitle: Epic\ndescription: Shared.\ncode: E-AB\nstatus: blocked\nexecution: coordination\n---\n# Outcome\n\nTogether.\n\n# Child plans\n\n- [One](one.md)\n- [Two](two.md)\n- [Three](three.md)\n\n# Coordination\n\nTake turns.\n";
    let files = [
        ("epic.md", epic.to_string()),
        (
            "one.md",
            child(
                "One",
                "blocked",
                "## ONE-01 — Wait\n\n- Status: blocked\n- Budget: 3 hours\n- Prerequisites: a key\n",
            ),
        ),
        ("two.md", child("Two", "ready", "## TWO-01 — Go\n\n- Status: ready\n")),
        (
            "three.md",
            child("Three", "proposed", "## THR-01 — Maybe\n\n- Status: planned\n- Budget: 9 hours\n"),
        ),
    ];
    let content = project(&portfolio(&files), "epic.md").unwrap();
    assert_eq!(content.kind, SourceKind::Epic);
    assert_eq!(
        text(&content, Key::Children),
        "Plan | Status | Remaining hours\nOne | Blocked | 3\nThree | Proposed | Not counted\nTwo | Ready | 1 not estimated"
    );
    assert!(text(&content, Key::Identity).contains("Remaining hours: 3 and 1 not estimated"));
    assert_eq!(text(&content, Key::Blockers), "One: ONE-01 Wait: a key");
    assert!(!text(&content, Key::ChildNext).contains("Three"));
    assert_eq!(text(&content, Key::Coordination), "Take turns.");
    assert!(content.report.iter().any(|entry| entry.path.as_deref() == Some("Child plans")));
}
#[test]
fn test_planning_epic_without_children_still_presents() {
    let epic = "---\ntitle: Epic\ndescription: Shared.\nexecution: coordination\n---\n# Goal\n\nAlone.\n";
    let content = project(&portfolio(&[("epic.md", epic.to_string())]), "epic.md").unwrap();
    assert_eq!(text(&content, Key::Outcome), "Alone.");
    assert!(Template::default_for(SourceKind::Epic).unwrap().arrange(&content).is_ok());
}
#[test]
fn test_planning_hostile_markdown_stays_text() {
    let body = format!("{PHASED}# Goal\n\n<img src=x onerror=alert(1)> [x](javascript:alert(1)) [plan](other.md)\n\n# Execution phases\n\n## AA-01 — <b>Go</b>\n\n- Status: ready\n");
    let content = project(&portfolio(&[("a.md", body)]), "a.md").unwrap();
    assert!(text(&content, Key::Outcome).contains("<img src=x onerror=alert(1)>"));
    assert!(text(&content, Key::NextPhase).contains("<b>Go</b>"));
    let links = content
        .overview
        .sections
        .iter()
        .flat_map(|section| &section.parts)
        .flat_map(Block::runs)
        .filter(|run| run.href.is_some());
    assert_eq!(links.count(), 0);
    assert!(content.report.iter().any(|entry| entry.message.starts_with("2 links")));
}
#[test]
fn test_planning_names_sections_it_does_not_show() {
    let body = format!("{PHASED}# Outcome\n\nDone.\n\n# Decisions\n\nPrivate.\n\n# Execution phases\n\n## AA-01 — Go\n\n- Status: ready\n");
    let content = project(&portfolio(&[("a.md", body)]), "a.md").unwrap();
    let omitted: Vec<&str> = content.report.iter().filter_map(|entry| entry.path.as_deref()).collect();
    assert_eq!(omitted, ["Decisions", "Execution phases"]);
}
#[test]
fn test_planning_orders_phases_by_urgency_and_reads_the_next_one() {
    let body = format!("{PHASED}# Risks and mitigations\n\n- It rains\n\n# Execution phases\n\n## AA-01 — Later\n\n- Status: planned\n- Budget: 5 active hours maximum\n\n## AA-02 — Now\n\n- Status: ready\n- Outcome: It\n  works.\n- Prerequisites: none\n- Exact write set: `secret.rs`\n\n## AA-03 — Stuck\n\n- Status: blocked\n- Prerequisites: AA-02\n");
    let content = project(&portfolio(&[("a.md", body)]), "a.md").unwrap();
    assert_eq!(text(&content, Key::Outcome), "Alpha description.");
    assert_eq!(
        text(&content, Key::Phases),
        "Phase | Status | Hours\nAA-02 Now | Ready | Not estimated\nAA-03 Stuck | Blocked | Not estimated\nAA-01 Later | Planned | 5"
    );
    assert_eq!(
        text(&content, Key::NextPhase),
        "AA-02 Now\nStatus: Ready\nOutcome: It works.\nPrerequisites: none"
    );
    assert_eq!(text(&content, Key::Blockers), "AA-03 Stuck: AA-02");
    assert_eq!(text(&content, Key::Risks), "It rains");
}
#[test]
fn test_planning_own_diagram_files_are_requested_by_name() {
    let body = format!("{PHASED}# Goal\n\nGo.\n\n# Execution phases\n\n## AA-01 — Go\n\n- Status: ready\n");
    let portfolio = portfolio(&[("a/index.md", body)]);
    let files = [
        "a/_assets/work-map.pikchr",
        "a/b/flow.pikchr",
        "a/c/flow.pikchr",
        "a/c/data map.pikchr",
        "a/c/data_map.pikchr",
    ];
    let files = files.map(|path| (path.to_string(), path.to_string()));
    let source = PlanSource {
        diagrams: &files,
        plan: &portfolio.plans[0],
        portfolio: &portfolio,
    };
    let draft = Content::planning(&source, &ProjectionOptions::default()).unwrap();
    let targets: Vec<(&str, &str)> = draft
        .requests()
        .iter()
        .map(|request| (request.target.as_str(), request.caption.as_str()))
        .collect();
    let plain = [
        (".wiki/a/_assets/diagrams/work-map-file.svg", "work map"),
        (".wiki/a/_assets/diagrams/b--flow-file.svg", "flow"),
        (".wiki/a/_assets/diagrams/c--flow-file.svg", "flow"),
    ];
    assert_eq!(targets[..3], plain);
    assert_eq!(targets.len(), files.len());
    assert_ne!(targets[3].0, targets[4].0);
}
#[test]
fn test_planning_steps_follow_the_plan_and_name_what_they_wait_for() {
    let phases = "# Execution phases\n\n## A-01 \u{2014} First\n\n- Status: ready\n- Budget: 3 hours\n- Prerequisites: None.\n- Outcome: It runs.\n\n## A-02 \u{2014} Second\n\n- Status: blocked\n- Prerequisites: A-01\n";
    let one = phases.split("## A-02").next().unwrap();
    let steps = |body: &str| {
        text(
            &project(&portfolio(&[("a.md", format!("{PHASED}{body}"))]), "a.md").unwrap(),
            Key::Progression,
        )
    };
    assert_eq!(
        steps(phases),
        "1. A-01 First (Ready, 3 hours) It runs.\n2. A-02 Second (Blocked)  Needs: A-01"
    );
    assert_eq!(steps(one), "", "one phase is not a progression");
}
