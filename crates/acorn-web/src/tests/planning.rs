use crate::planning::network::{blocked, cycles, describe, kind_label, layers, network, Filters, Grouping, Network};
use crate::planning::overview::{
    arrange, next_phase, provenance, queue, related_research, source_mode, status_label, Arrangement, Diagnostics, PlanSort, Row,
};
use crate::planning::phases::{self, cards, columns, epics, gaps, mismatch, Card, Details, Gap, PhaseSort};
use crate::planning::search::{file_types, search, snippet, Corpus, Field, Filters as SearchFilters, Hit, Problem, MATCH_LIMIT, QUERY_LIMIT};
use crate::planning::{sample, TabType};
use crate::research_graph::{DIAGRAM_EDGE_LIMIT, DIAGRAM_NODE_LIMIT};
use crate::tabs::active_name;
use crate::ui::Route;
use acorn_core::util::MimeType;
use acorn_schema::bucket::{BucketSourceIdentity, BucketSourceKind};
use acorn_schema::planning::{Impact, Kind, LinkKind, LinkTarget, Plan, SourceMode, Status};
use acorn_web::search::SearchOptions;
use acorn_web::session::{
    valid_path, FileMode, Selection, SuppliedFile, Workspace, WorkspaceBucket, WorkspacePath, WorkspaceSource, FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT,
};
use alloc::collections::{BTreeMap, BTreeSet};
use core::str::FromStr;
use serde_json::json;
use strum::IntoEnumIterator;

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
fn drawn(network: &Network<'_>) -> Vec<String> {
    network.nodes.iter().map(|node| node.plan.title().to_string()).collect()
}
fn file(path: &str, content: &str) -> SuppliedFile {
    SuppliedFile {
        path: path.into(),
        content: content.into(),
    }
}
fn found(workspace: &Workspace, query: &str, options: SearchOptions, filters: &SearchFilters) -> Vec<(Field, String, Option<usize>, Option<String>)> {
    let planning = workspace.planning();
    let corpus = Corpus::new(workspace);
    let results = search(&planning.portfolio, &corpus, query, options, filters).unwrap();
    results
        .hits
        .iter()
        .map(|hit| (hit.field, hit.path.to_string(), hit.line, hit.phase.map(|phase| phase.id.to_string())))
        .collect()
}
fn ids(rows: &[Row<'_>]) -> Vec<String> {
    rows.iter().map(|row| row.plan.title().to_string()).collect()
}
fn plan<'a>(planning: &'a acorn_web::session::Planning, title: &str) -> &'a Plan {
    planning.portfolio.plans.iter().find(|plan| plan.title() == title).unwrap()
}
fn sampled() -> Workspace {
    sample::load(&Workspace::default()).unwrap()
}
fn phase_ids(cards: &[Card<'_>]) -> Vec<String> {
    cards.iter().map(|card| card.phase.id.to_string()).collect()
}
fn regex() -> SearchOptions {
    SearchOptions {
        regex: true,
        ..SearchOptions::default()
    }
}
fn searchable() -> Workspace {
    let plan = "---\ntype: Plan\ntitle: Überprüfung café\npackage: [maps, maps]\ntags: [os:linux]\n---\n\n# Goal\n\nSearch the café ledger.\n\n# Execution phases\n\n## CAF-01 — Index entries\n\n- Status: ready\n\n```text\n# not a heading\n```\n";
    let mut files = vec![
        file("project/.wiki/cafe/index.md", plan),
        file("project/.wiki/cafe/notes.md", "# Notes\n\nLedger columns are stable.\n"),
        file("project/.wiki/cafe/flow.pikchr", "box \"flow\""),
    ];
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Workspace {
        files,
        ..Workspace::default()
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
/// One project wiki of plans named by title, each with a status and the plans it depends on.
fn wiki(plans: &[(&str, &str, &[&str])]) -> Workspace {
    let mut files: Vec<SuppliedFile> = plans
        .iter()
        .map(|(name, state, needs)| {
            let links = needs.iter().map(|need| format!("- [{need}]({need}.md)\n")).collect::<String>();
            let content = format!("---\ntype: Plan\ntitle: {name}\nstatus: {state}\n---\n\n# Goal\n\nWork.\n\n# Dependencies\n\n{links}");
            file(&format!("project/.wiki/{name}.md"), &content)
        })
        .collect();
    files.sort_by(|left, right| left.path.cmp(&right.path));
    Workspace {
        files,
        ..Workspace::default()
    }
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
fn test_overview_arrangement_sorts_and_filters_without_reassigning_top_priority() {
    let planning = sampled().planning();
    let rows = queue(&planning.portfolio);
    let arranged = |arrangement: Arrangement| arrange(&rows, &arrangement).unwrap();
    let by_title = arranged(Arrangement {
        sort: PlanSort::Title,
        ..Arrangement::default()
    });
    assert_eq!(
        ids(&by_title),
        [
            "Accessible catalog search",
            "Field notebook sync",
            "Screen reader review",
            "Sensor archive retention",
            "Spring release coordination"
        ]
    );
    let tops: Vec<(String, Option<usize>)> = by_title.iter().map(|row| (row.plan.title().to_string(), row.top())).collect();
    assert!(tops.contains(&("Accessible catalog search".into(), Some(3))));
    assert!(tops.contains(&("Field notebook sync".into(), Some(1))));
    assert!(tops.contains(&("Screen reader review".into(), None)));
    let reversed = arranged(Arrangement {
        descending: true,
        ..Arrangement::default()
    });
    assert_eq!(reversed.first().map(|row| row.plan.title()), Some("Spring release coordination"));
    assert_eq!(reversed.last().and_then(Row::top), Some(1));
    let epics = arranged(Arrangement {
        kind: Some(Kind::Epic),
        ..Arrangement::default()
    });
    assert_eq!(ids(&epics), ["Spring release coordination"]);
    let blocked = arranged(Arrangement {
        status: Some(Status::Blocked),
        ..Arrangement::default()
    });
    assert_eq!(ids(&blocked), ["Screen reader review"]);
    let critical = arranged(Arrangement {
        impact: Some(Impact::Critical),
        ..Arrangement::default()
    });
    assert_eq!(critical.iter().map(Row::top).collect::<Vec<_>>(), [Some(2)]);
    let filtered = arranged(Arrangement {
        query: "catalog-ui".into(),
        ..Arrangement::default()
    });
    assert_eq!(ids(&filtered), ["Accessible catalog search", "Screen reader review"]);
    let by_impact = arranged(Arrangement {
        sort: PlanSort::Impact,
        ..Arrangement::default()
    });
    assert_eq!(by_impact.first().map(|row| row.plan.title()), Some("Sensor archive retention"));
    assert!(arrange(
        &rows,
        &Arrangement {
            options: SearchOptions {
                regex: true,
                ..SearchOptions::default()
            },
            query: "(".into(),
            ..Arrangement::default()
        }
    )
    .is_err());
    assert_eq!(arranged(Arrangement::default()), rows);
}
#[test]
fn test_overview_dashboard_totals_match_sample_sources() {
    let planning = sampled().planning();
    let summary = &planning.summary;
    assert!(planning.portfolio.diagnostics.is_empty(), "{:?}", planning.portfolio.diagnostics);
    assert_eq!((summary.plans, summary.epics, summary.warnings, summary.errors), (4, 1, 0, 0));
    let phases: Vec<(Status, usize)> = summary.phases.iter().map(|count| (count.status, count.count)).collect();
    assert_eq!(
        phases,
        [
            (Status::Planned, 2),
            (Status::Ready, 2),
            (Status::InProgress, 1),
            (Status::WaitingOnValidation, 1),
            (Status::Blocked, 2)
        ]
    );
    assert_eq!(
        (summary.estimate.hours.get(), summary.estimate.estimated, summary.estimate.unknown),
        (31.0, 8, 0)
    );
    let modes: Vec<SourceMode> = planning.portfolio.sources.iter().map(|source| source.mode).collect();
    assert_eq!(modes, [SourceMode::StandaloneWiki]);
}
#[test]
fn test_overview_diagnostics_attach_to_plans_or_the_portfolio() {
    let workspace = Workspace::default().replace(Selection {
        files: vec![
            file(".wiki/untitled.md", "---\ntype: Plan\nexecution: phased\n---\n# Goal\n"),
            file(".wiki/titled.md", "---\ntype: Plan\ntitle: Titled\n---\n# Goal\n"),
        ],
        skipped: 0,
    });
    let planning = workspace.planning();
    let untitled = planning.portfolio.plans.iter().find(|plan| plan.path == "untitled.md").unwrap();
    let diagnostics = Diagnostics::new(&planning.portfolio);
    let codes = |found: &[&acorn_core::Diagnostic]| found.iter().map(|diagnostic| diagnostic.code.clone()).collect::<Vec<_>>();
    assert!(codes(diagnostics.for_plan(untitled)).contains(&"missing-title".to_string()));
    assert!(diagnostics.for_plan(plan(&planning, "Titled")).is_empty());
    assert_eq!(codes(&diagnostics.general), ["priority-fallback"]);
    assert!(queue(&planning.portfolio).iter().all(|row| row.top().is_none()));
}
#[test]
fn test_overview_diagnostics_keep_source_and_reporting_order() {
    let mut planning = workspace().planning();
    let warning = acorn_core::Diagnostic::decode("first")
        .with_path(Some("alpha/.wiki/alpha.md".into()))
        .with_source(Some("bucket-1".into()));
    let other = warning.clone().with_source(Some("bucket-2".into()));
    let pathless = warning.clone().with_path(None);
    let second = acorn_core::Diagnostic::decode("second")
        .with_path(warning.path.clone())
        .with_source(warning.source.clone());
    planning.portfolio.diagnostics = vec![other.clone(), warning.clone(), pathless.clone(), second.clone()];
    let diagnostics = Diagnostics::new(&planning.portfolio);
    assert_eq!(diagnostics.for_plan(plan(&planning, "Alpha plan")), [&warning, &second]);
    assert_eq!(diagnostics.general, [&other, &pathless]);
}
#[test]
fn test_overview_next_phase_prefers_the_most_urgent_status() {
    let planning = sampled().planning();
    let next = |title: &str| next_phase(plan(&planning, title)).map(|phase| phase.id.to_string());
    assert_eq!(next("Field notebook sync").as_deref(), Some("FNS-01"));
    assert_eq!(next("Sensor archive retention").as_deref(), Some("SAR-01"));
    assert_eq!(next("Accessible catalog search").as_deref(), Some("CAT-01"));
    assert_eq!(next("Screen reader review").as_deref(), Some("A11Y-01"));
    assert_eq!(next("Spring release coordination"), None);
}
#[test]
fn test_overview_queue_follows_the_index_then_fallback() {
    let planning = sampled().planning();
    let rows = queue(&planning.portfolio);
    assert_eq!(
        ids(&rows),
        [
            "Field notebook sync",
            "Sensor archive retention",
            "Accessible catalog search",
            "Screen reader review",
            "Spring release coordination"
        ]
    );
    assert_eq!(rows.iter().map(Row::top).collect::<Vec<_>>(), [Some(1), Some(2), Some(3), None, None]);
    assert_eq!(rows.iter().map(|row| row.position).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
}
#[test]
fn test_overview_queue_skips_missing_ids_and_appends_unranked_in_source_order() {
    let mut portfolio = sampled().planning().portfolio;
    portfolio.ranking.truncate(2);
    let missing = portfolio.ranking.first().unwrap();
    let ranked = portfolio.ranking.last().unwrap();
    portfolio.plans.retain(|plan| plan.id != missing.plan);
    let rows = queue(&portfolio);
    let (first, rest) = rows.split_first().unwrap();
    assert_eq!(first.rank, Some(ranked));
    assert_eq!(first.top(), Some(2));
    let unranked = portfolio.plans.iter().filter(|plan| plan.id != ranked.plan);
    assert!(rest.iter().map(|row| row.plan).eq(unranked));
    assert!(rest.iter().all(|row| row.rank.is_none()));
    assert!(rows.iter().map(|row| row.position).eq(0..portfolio.plans.len()));
}
#[test]
fn test_overview_related_research_stays_in_the_plan_project() {
    let mut workspace = workspace();
    for path in ["bucket-1/alpha/activities/index.json", "bucket-1/beta/index.json", "research/index.json"] {
        workspace.validations.insert(path.into(), json!({"valid": true, "value": {}}));
    }
    let planning = workspace.planning();
    assert_eq!(
        related_research(&workspace, &planning, plan(&planning, "Alpha plan")),
        ["bucket-1/alpha/activities/index.json"]
    );
    assert!(related_research(&workspace, &planning, plan(&planning, "Standalone plan")).is_empty());
}
#[test]
fn test_overview_source_labels_keep_repositories_and_modes_apart() {
    let planning = workspace().planning();
    let alpha = plan(&planning, "Alpha plan");
    let solo = plan(&planning, "Standalone plan");
    assert_eq!(source_mode(&planning.portfolio.sources, alpha), Some(SourceMode::ProjectWithWiki));
    assert_eq!(source_mode(&planning.portfolio.sources, solo), Some(SourceMode::StandaloneWiki));
    assert_eq!(provenance(alpha), "bucket-1 · https://github.com/org/alpha · alpha/.wiki");
    assert_eq!(provenance(solo), "bucket-2 · https://gitlab.example.org/group/plans · .wiki");
    assert_eq!(
        provenance(plan(&sampled().planning(), "Field notebook sync")),
        "Local · okf-sample-planning/.wiki"
    );
}
#[test]
fn test_phase_tracker_cards_follow_the_queue_and_skip_epics() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    assert_eq!(
        phase_ids(&all),
        ["FNS-01", "FNS-02", "FNS-03", "SAR-01", "SAR-02", "CAT-01", "CAT-02", "A11Y-01"]
    );
    assert!(all.iter().all(|card| card.plan.kind == Kind::Plan));
    assert!(cards(&Workspace::default().planning().portfolio).is_empty());
}
#[test]
fn test_phase_tracker_columns_keep_workflow_order_and_empty_columns() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let counted: Vec<(Status, usize)> = columns(&all).iter().map(|(status, members)| (*status, members.len())).collect();
    assert_eq!(
        counted,
        [
            (Status::Planned, 2),
            (Status::Ready, 2),
            (Status::InProgress, 1),
            (Status::WaitingOnValidation, 1),
            (Status::Blocked, 2)
        ]
    );
    let ready = columns(&all)
        .into_iter()
        .find(|(status, _)| *status == Status::Ready)
        .map(|(_, members)| phase_ids(&members));
    assert_eq!(ready.unwrap(), ["FNS-02", "SAR-01"]);
    assert!(columns(&[]).iter().all(|(_, members)| members.is_empty()));
    assert_eq!(columns(&[]).len(), 5);
}
#[test]
fn test_phase_tracker_details_ignore_fences_and_report_gaps() {
    let details = Details::new("- **Exact write set:** `a.rs`\n```markdown\n- Primary integration lock: fenced\n```\n- Lock: real lock\n- Handoff:\n- Exact write set: later\n");
    assert_eq!(details.write_set.as_deref(), Some("a.rs"));
    assert_eq!(details.lock.as_deref(), Some("real lock"));
    assert_eq!(details.handoff, None);
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let gaps_of = |id: &str| gaps(all.iter().find(|card| card.phase.id.as_str() == id).unwrap());
    assert!(gaps_of("FNS-01").is_empty());
    assert_eq!(gaps_of("SAR-02"), [Gap::Lock, Gap::WriteSet]);
    assert_eq!(gaps_of("CAT-02"), [Gap::Lock, Gap::WriteSet]);
    assert_eq!(gaps_of("CAT-01").first(), Some(&Gap::Lock));
}
#[test]
fn test_phase_tracker_epics_list_their_child_plans() {
    let planning = sampled().planning();
    let coordination = epics(&planning.portfolio);
    assert_eq!(coordination.len(), 1);
    let (epic, children) = coordination.first().unwrap();
    assert_eq!(epic.title(), "Spring release coordination");
    let names: Vec<&str> = children.iter().map(|plan| plan.title()).collect();
    assert_eq!(names, ["Screen reader review", "Accessible catalog search", "Field notebook sync"]);
}
#[test]
fn test_phase_tracker_follows_source_changes() {
    let loaded = sampled();
    let path = format!("{}/.wiki/field-notebook.md", sample::FOLDER);
    let original = loaded.files.iter().find(|file| file.path == path).unwrap().content.to_string();
    let edited = loaded
        .with_file(file(&path, &original.replace("- Status: blocked", "- Status: ready")))
        .unwrap();
    let planning = edited.planning();
    let ready = columns(&cards(&planning.portfolio))
        .into_iter()
        .find(|(status, _)| *status == Status::Ready)
        .map(|(_, members)| phase_ids(&members));
    assert_eq!(ready.unwrap(), ["FNS-02", "FNS-03", "SAR-01"]);
    assert!(!sample::is_loaded(&edited));
}
#[test]
fn test_phase_tracker_shows_status_mismatch_and_inherited_status() {
    let workspace = Workspace::default().replace(Selection {
        files: vec![file(
            ".wiki/stale.md",
            "---\ntype: Plan\ntitle: Stale\nstatus: in-progress\nexecution: phased\n---\n# Execution phases\n\n## STL-01 — Inherits\n\nNo status field.\n\n## STL-02 — Ready\n\n- Status: ready\n",
        )],
        skipped: 0,
    });
    let planning = workspace.planning();
    let stale = plan(&planning, "Stale");
    let (declared, effective) = mismatch(stale).unwrap();
    assert_eq!(declared, Status::InProgress);
    assert_ne!(effective, Status::InProgress);
    let declared: Vec<bool> = stale.phases.iter().map(|phase| phase.status_declared).collect();
    assert_eq!(declared, [false, true]);
    let unestimated = cards(&planning.portfolio);
    assert!(unestimated.iter().all(|card| gaps(card).contains(&Gap::Estimate)));
    assert_eq!(mismatch(plan(&sampled().planning(), "Field notebook sync")), None);
}
#[test]
fn test_phase_tracker_sorts_and_reverses_with_stable_ties() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let first = |sort: PhaseSort, descending: bool| phases::arrange(&all, sort, descending).first().map(|card| card.phase.id.to_string());
    assert_eq!(phase_ids(&phases::arrange(&all, PhaseSort::Priority, false)), phase_ids(&all));
    assert_eq!(first(PhaseSort::Priority, true).as_deref(), Some("A11Y-01"));
    assert_eq!(first(PhaseSort::Phase, false).as_deref(), Some("A11Y-01"));
    assert_eq!(first(PhaseSort::Impact, false).as_deref(), Some("SAR-01"));
    assert_eq!(first(PhaseSort::Plan, false).as_deref(), Some("CAT-01"));
    assert!(phase_ids(&phases::arrange(&all, PhaseSort::Source, false)).starts_with(&["A11Y-01".to_string(), "CAT-01".to_string()]));
}
#[test]
fn test_plan_network_blocked_paths_follow_dependencies() {
    let workspace = wiki(&[
        ("a", "ready", &["b"]),
        ("b", "planned", &["c"]),
        ("c", "blocked", &[]),
        ("d", "ready", &["a"]),
        ("e", "ready", &[]),
    ]);
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let names: BTreeSet<&str> = blocked(portfolio)
        .into_iter()
        .map(|id| portfolio.plans.iter().find(|plan| plan.id.as_str() == id).unwrap().title())
        .collect();
    assert_eq!(names, BTreeSet::from(["a", "b", "c", "d"]));
    let drawn_network = network(portfolio, &Filters::default(), "", Grouping::Layers);
    assert!(drawn_network.lines.iter().all(|line| line.blocked));
    let index = drawn_network.nodes.iter().position(|node| node.plan.title() == "a").unwrap();
    assert!(describe(&drawn_network, index).contains("on a blocked path"));
    let free = drawn_network.nodes.iter().position(|node| node.plan.title() == "e").unwrap();
    assert!(!describe(&drawn_network, free).contains("blocked path"));
}
#[test]
fn test_plan_network_caps_nodes_and_edges() {
    let names: Vec<String> = (0..1_600).map(|index| format!("p{index:04}")).collect();
    let needs: Vec<Vec<&str>> = (0..names.len())
        .map(|index| names.iter().skip(index + 1).take(3).map(String::as_str).collect())
        .collect();
    let plans: Vec<(&str, &str, &[&str])> = names
        .iter()
        .zip(&needs)
        .map(|(name, needs)| (name.as_str(), "ready", needs.as_slice()))
        .collect();
    let workspace = wiki(&plans);
    let planning = workspace.planning();
    let drawn_network = network(&planning.portfolio, &Filters::default(), "", Grouping::Layers);
    assert_eq!(drawn_network.nodes.len(), DIAGRAM_NODE_LIMIT);
    assert_eq!(drawn_network.hidden_nodes, 100);
    assert_eq!(drawn_network.lines.len(), DIAGRAM_EDGE_LIMIT);
    assert_eq!(drawn_network.hidden_edges, 3 * DIAGRAM_NODE_LIMIT - 6 - DIAGRAM_EDGE_LIMIT);
}
#[test]
fn test_plan_network_cycles_are_marked_and_layers_stay_finite() {
    let workspace = wiki(&[("x", "ready", &["y"]), ("y", "ready", &["x"]), ("z", "ready", &["x"])]);
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let title = |id: &str| portfolio.plans.iter().find(|plan| plan.id.as_str() == id).unwrap().title().to_string();
    let cyclic: Vec<String> = cycles(portfolio).into_iter().map(title).collect();
    assert_eq!(cyclic, ["x", "y"]);
    let depths: BTreeMap<String, usize> = layers(portfolio).into_iter().map(|(id, depth)| (title(id), depth)).collect();
    assert_eq!(depths, BTreeMap::from([("x".into(), 0), ("y".into(), 0), ("z".into(), 1)]));
    let drawn_network = network(portfolio, &Filters::default(), "", Grouping::Layers);
    assert_eq!(drawn_network.lines.len(), 3);
    assert!(drawn_network.nodes.iter().filter(|node| node.cycle).count() == 2);
}
#[test]
fn test_plan_network_duplicate_missing_and_external_links_draw_once_or_not_at_all() {
    let content = "---\ntype: Plan\ntitle: a\nstatus: ready\n---\n\n# Dependencies\n\n- [b](b.md)\n- [b again](b.md)\n- [gone](missing.md)\n- [site](https://example.org/plan)\n\n# Notes\n\n- [b](b.md)\n";
    let workspace = Workspace {
        files: vec![
            file("project/.wiki/a.md", content),
            file("project/.wiki/b.md", "---\ntype: Plan\ntitle: b\n---\n\n# Goal\n\nWork.\n"),
        ],
        ..Workspace::default()
    };
    let planning = workspace.planning();
    let drawn_network = network(&planning.portfolio, &Filters::default(), "", Grouping::Layers);
    assert_eq!(drawn(&drawn_network), ["a", "b"]);
    assert_eq!(drawn_network.lines.len(), 1);
    assert_eq!(drawn_network.lines.first().unwrap().kinds, [LinkKind::Dependency, LinkKind::Reference]);
    let a = plan(&planning, "a");
    assert!(a.links.iter().any(|link| matches!(link.target, LinkTarget::External { .. })));
    assert!(a.links.iter().any(|link| matches!(link.target, LinkTarget::Unresolved)));
}
#[test]
fn test_plan_network_groupings_are_deterministic_and_distinct() {
    let workspace = sampled();
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    Grouping::iter().for_each(|grouping| {
        let first = network(portfolio, &Filters::default(), "", grouping);
        assert_eq!(first, network(portfolio, &Filters::default(), "", grouping));
        let points: BTreeSet<(i64, i64)> = first.nodes.iter().map(|node| (node.x as i64, node.y as i64)).collect();
        assert_eq!(points.len(), first.nodes.len(), "{grouping:?} overlaps plans");
    });
    let by_status = network(portfolio, &Filters::default(), "", Grouping::Status);
    let labels: Vec<&str> = by_status.columns.iter().map(|(label, _)| label.as_str()).collect();
    let ordered: Vec<&str> = Status::iter().map(status_label).filter(|label| labels.contains(label)).collect();
    assert_eq!(labels, ordered);
    assert!(labels.len() >= 3);
    let by_platform = network(portfolio, &Filters::default(), "", Grouping::Platform);
    assert_eq!(by_platform.columns.last().map(|(label, _)| label.as_str()), Some("No OS label"));
    assert!(by_platform.columns.iter().any(|(label, _)| label == "Windows"));
}
#[test]
fn test_plan_network_kinds_filter_and_label_each_relationship() {
    let workspace = sampled();
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let epic_only = Filters {
        kinds: BTreeSet::from([LinkKind::EpicChild]),
        ..Filters::default()
    };
    let drawn_network = network(portfolio, &epic_only, "", Grouping::Layers);
    assert_eq!(drawn_network.lines.len(), 3);
    assert!(drawn_network
        .lines
        .iter()
        .all(|line| line.kinds == [LinkKind::EpicChild] && drawn_network.nodes.get(line.source).unwrap().plan.kind == Kind::Epic));
    let labels: BTreeSet<&str> = [LinkKind::Dependency, LinkKind::EpicChild, LinkKind::PhaseReference, LinkKind::Reference]
        .into_iter()
        .map(kind_label)
        .collect();
    assert_eq!(labels.len(), 4);
}
#[test]
fn test_plan_network_neighborhoods_limit_hops_around_the_selection() {
    let workspace = wiki(&[
        ("a", "ready", &["b"]),
        ("b", "ready", &["c"]),
        ("c", "ready", &["d"]),
        ("d", "ready", &["e"]),
        ("e", "ready", &[]),
    ]);
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let b = plan(&planning, "b").id.to_string();
    let around = |hops: Option<usize>, selected: &str| {
        let filters = Filters { hops, ..Filters::default() };
        drawn(&network(portfolio, &filters, selected, Grouping::Layers))
    };
    assert_eq!(around(Some(0), &b), ["b"]);
    assert_eq!(around(Some(1), &b), ["a", "b", "c"]);
    assert_eq!(around(Some(2), &b), ["a", "b", "c", "d"]);
    assert_eq!(around(None, &b).len(), 5);
    assert_eq!(around(Some(1), "unknown").len(), 5);
}
#[test]
fn test_plan_network_never_links_across_projects_or_to_research() {
    let workspace = workspace();
    let planning = workspace.planning();
    let drawn_network = network(&planning.portfolio, &Filters::default(), "", Grouping::Repository);
    assert!(drawn_network.lines.iter().all(|line| {
        let (source, target) = (
            drawn_network.nodes.get(line.source).unwrap().plan,
            drawn_network.nodes.get(line.target).unwrap().plan,
        );
        source.root == target.root && source.bucket == target.bucket
    }));
    assert_eq!(drawn_network.nodes.len(), planning.portfolio.plans.len());
    let columns: BTreeSet<&str> = drawn_network.nodes.iter().map(|node| node.column.as_str()).collect();
    assert_eq!(columns.len(), 2);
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
fn test_planning_route_round_trips_tab_and_plan_identifiers() {
    let route = Route::Planning {
        ptab: TabType::Overview.name().into(),
        pplan: "bucket-1:alpha/.wiki/beta folder/index.md".into(),
        pphase: "PWB-10A".into(),
    };
    assert_eq!(Route::from_str(&route.to_string()).ok(), Some(route));
    assert!(matches!(Route::from_str("/planning"), Ok(Route::Planning { .. })));
}
#[test]
fn test_planning_search_blank_empty_and_malformed_portfolios_find_nothing() {
    let empty = Workspace::default();
    assert!(found(&empty, "plan", SearchOptions::default(), &SearchFilters::default()).is_empty());
    assert!(found(&workspace(), "  ", SearchOptions::default(), &SearchFilters::default()).is_empty());
    assert!(found(&workspace(), "", regex(), &SearchFilters::default()).is_empty());
    let malformed = Workspace {
        files: vec![file(".wiki/bad.md", "---\ntype: Plan\ntitle: [unclosed\n---\n# Body")],
        ..Workspace::default()
    };
    let planning = malformed.planning();
    assert!(search(
        &planning.portfolio,
        &Corpus::new(&malformed),
        "Body",
        SearchOptions::default(),
        &SearchFilters::default()
    )
    .is_ok());
}
#[test]
fn test_planning_search_bounds_queries_results_and_snippets() {
    let lines = (0..MATCH_LIMIT + 10).map(|index| format!("row {index}")).collect::<Vec<_>>().join("\n");
    let workspace = Workspace {
        files: vec![
            file("p/.wiki/big/index.md", "---\ntype: Plan\ntitle: Big\n---\n# Goal\n"),
            file("p/.wiki/big/rows.md", &lines),
        ],
        ..Workspace::default()
    };
    let planning = workspace.planning();
    let corpus = Corpus::new(&workspace);
    let results = search(&planning.portfolio, &corpus, "row", SearchOptions::default(), &SearchFilters::default()).unwrap();
    assert!(results.more);
    assert_eq!((results.hits.len(), results.plans()), (MATCH_LIMIT, 1));
    let long = "q".repeat(QUERY_LIMIT + 1);
    assert_eq!(
        search(&planning.portfolio, &corpus, &long, SearchOptions::default(), &SearchFilters::default()),
        Err(Problem::TooLong)
    );
    let marker = regex::Regex::new("needle").ok();
    let clipped = snippet(&format!("{}needle{}", "é".repeat(100), "ü".repeat(100)), marker.as_ref());
    assert_eq!(clipped.matched, "needle");
    assert!(clipped.before.starts_with('…') && clipped.after.ends_with('…'));
    assert_eq!((clipped.before.chars().count(), clipped.after.chars().count()), (49, 49));
    assert_eq!(snippet("plain text", None).after, "plain text");
}
#[test]
fn test_planning_search_case_regex_whole_word_and_duplicate_terms() {
    let options = |case_sensitive, regex, whole_word| SearchOptions {
        case_sensitive,
        regex,
        whole_word,
    };
    let fields = |query: &str, options: SearchOptions| found(&workspace(), query, options, &SearchFilters::default());
    assert!(fields("alpha PLAN", options(false, false, false)).iter().any(|hit| hit.0 == Field::Title));
    assert!(!fields("alpha PLAN", options(true, false, false)).iter().any(|hit| hit.0 == Field::Title));
    assert_eq!(fields("plan plan", SearchOptions::default()), fields("plan", SearchOptions::default()));
    assert!(fields("Alph", options(false, false, true)).is_empty());
    let phases = fields(r"ALP-0[12] —", regex());
    assert!(!phases.is_empty() && phases.iter().all(|hit| hit.0 == Field::Phase && hit.3.is_some()));
    let planning = workspace().planning();
    let corpus = Corpus::new(&workspace());
    let invalid = search(&planning.portfolio, &corpus, "(", regex(), &SearchFilters::default());
    assert!(matches!(invalid, Err(Problem::Regex(_))));
}
#[test]
fn test_planning_search_covers_documents_tags_packages_assets_and_unicode() {
    let workspace = searchable();
    let all = SearchFilters::default();
    let hits = |query: &str| found(&workspace, query, SearchOptions::default(), &all);
    assert_eq!(hits("CAFÉ").first().map(|hit| hit.0), Some(Field::Title));
    assert_eq!(hits("os:linux").iter().map(|hit| hit.0).collect::<Vec<_>>(), [Field::Tag]);
    assert_eq!(hits("maps").iter().filter(|hit| hit.0 == Field::Package).count(), 1);
    assert_eq!(hits("stable"), [(Field::Document, "project/.wiki/cafe/notes.md".into(), Some(3), None)]);
    assert!(hits("flow").contains(&(Field::Asset, "project/.wiki/cafe/flow.pikchr".into(), None, None)));
    assert!(hits("not a heading").iter().all(|hit| hit.0 == Field::Phase));
    assert!(hits("Goal").contains(&(Field::Heading, "project/.wiki/cafe/index.md".into(), Some(8), None)));
    assert_eq!(file_types(&workspace.planning().portfolio), [MimeType::Markdown, MimeType::Pikchr]);
}
#[test]
fn test_planning_search_filters_by_source_file_type_and_path() {
    let workspace = searchable();
    let hits = |filters: SearchFilters| found(&workspace, "e", SearchOptions::default(), &filters);
    let assets = hits(SearchFilters {
        field: Some(Field::Asset),
        ..SearchFilters::default()
    });
    assert_eq!(assets.len(), 1);
    let pikchr = hits(SearchFilters {
        file_type: Some(MimeType::Pikchr),
        ..SearchFilters::default()
    });
    assert_eq!(pikchr, assets);
    let notes = hits(SearchFilters {
        path: "NOTES.md".into(),
        ..SearchFilters::default()
    });
    assert!(!notes.is_empty() && notes.iter().all(|hit| hit.1.ends_with("notes.md")));
}
#[test]
fn test_planning_search_keeps_bucket_identity_and_stable_order() {
    let plan = "---\ntype: Plan\ntitle: Twin\n---\n# Goal\n\nShared words.\n";
    let workspace = Workspace {
        files: vec![file("bucket-1/.wiki/twin.md", plan), file("bucket-2/.wiki/twin.md", plan)],
        buckets: BTreeMap::from([
            ("bucket-1".into(), bucket("github", "org/one")),
            ("bucket-2".into(), bucket("gitlab", "group/two")),
        ]),
        ..Workspace::default()
    };
    let planning = workspace.planning();
    let corpus = Corpus::new(&workspace);
    let run = || {
        search(
            &planning.portfolio,
            &corpus,
            "shared",
            SearchOptions::default(),
            &SearchFilters::default(),
        )
        .unwrap()
    };
    let results = run();
    assert_eq!(results, run());
    let plans = results.hits.iter().map(|hit| hit.plan.id.to_string()).collect::<BTreeSet<_>>();
    assert_eq!((results.hits.len(), plans.len()), (2, 2));
    let twins = found(&workspace, "twin", SearchOptions::default(), &SearchFilters::default());
    assert_eq!(
        twins.iter().map(|hit| hit.0).collect::<Vec<_>>(),
        [Field::Title, Field::Path, Field::Title, Field::Path]
    );
}
#[test]
fn test_planning_search_links_phases_to_the_tracker_and_plans_to_overview() {
    let planning = workspace().planning();
    let corpus = Corpus::new(&workspace());
    let results = search(
        &planning.portfolio,
        &corpus,
        "Remaining: 2 hours",
        SearchOptions::default(),
        &SearchFilters::default(),
    )
    .unwrap();
    let hit: &Hit<'_> = results.hits.first().unwrap();
    assert_eq!(
        (hit.field, hit.phase.map(|phase| phase.id.to_string())),
        (Field::Phase, Some("ALP-01".into()))
    );
    assert_eq!(hit.location(), "alpha/.wiki/alpha.md:32");
    assert_eq!(
        hit.route(),
        Route::Planning {
            ptab: TabType::Phases.name().into(),
            pplan: hit.plan.id.to_string(),
            pphase: "ALP-01".into()
        }
    );
    let goal = search(
        &planning.portfolio,
        &corpus,
        "Exercise phase parsing",
        SearchOptions::default(),
        &SearchFilters::default(),
    )
    .unwrap();
    let section = goal.hits.first().unwrap();
    assert_eq!((section.field, section.phase), (Field::Section, None));
    assert_eq!(
        section.route(),
        Route::Planning {
            ptab: TabType::Overview.name().into(),
            pplan: section.plan.id.to_string(),
            pphase: String::new()
        }
    );
    assert!(Route::from_str(&section.route().to_string()).is_ok());
}
#[test]
fn test_planning_search_list_phases_end_at_their_last_item_line() {
    let plan = "---\ntype: Plan\ntitle: Ledger\n---\n\n# Execution phases\n\n1. Draft the ledger\n   with continued detail\n2. Publish the ledger\nClosing remark outside the list.\n";
    let workspace = Workspace {
        files: vec![file("project/.wiki/ledger.md", plan)],
        ..Workspace::default()
    };
    let all = SearchFilters::default();
    let hits = |query: &str| found(&workspace, query, SearchOptions::default(), &all);
    assert!(hits("continued detail").iter().all(|hit| hit.0 == Field::Phase && hit.3.is_some()));
    assert!(hits("Publish").iter().any(|hit| hit.0 == Field::Phase && hit.2 == Some(10)));
    assert_eq!(
        hits("Closing remark"),
        [(Field::Section, "project/.wiki/ledger.md".into(), Some(11), None)]
    );
}
#[test]
fn test_planning_tabs_default_to_the_leftmost_overview() {
    let items = TabType::tabs();
    let names: Vec<&str> = items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(names, ["overview", "phases", "network", "search"]);
    assert_eq!(active_name(&items, ""), TabType::Overview.name());
    assert_eq!(active_name(&items, "unknown"), TabType::Overview.name());
    assert_eq!(TabType::from(""), TabType::Overview);
    assert_eq!(TabType::from("unknown"), TabType::Overview);
    assert!(TabType::ORDER.iter().all(|tab| TabType::from(tab.name()) == *tab));
}
#[test]
fn test_sample_is_synthetic_bounded_wiki_data() {
    let files = sample::files();
    assert!(files.iter().all(|file| file.path.starts_with(".wiki/") && !file.content.contains("://")));
    assert!(files.iter().map(|file| file.content.len()).sum::<usize>() < 16 * 1024);
}
#[test]
fn test_sample_loads_beside_existing_files_and_removes_only_itself() {
    let mut existing = Workspace::default().replace(Selection {
        files: vec![file("research/index.json", "{}")],
        skipped: 0,
    });
    existing
        .validations
        .insert("research/index.json".into(), json!({"valid": true, "value": {}}));
    assert!(!sample::is_loaded(&existing));
    let loaded = sample::load(&existing).unwrap();
    assert!(sample::is_loaded(&loaded));
    assert_eq!(loaded.files.len(), existing.files.len() + sample::files().len());
    assert_eq!((&loaded.selected, &loaded.validations), (&existing.selected, &existing.validations));
    assert!(loaded.related_plans(&loaded.planning(), "research/index.json").is_empty());
    assert!(sample::load(&loaded).is_err());
    let removed = sample::remove(&loaded);
    assert_eq!(removed, existing);
    let chosen = Workspace {
        selected: Some(format!("{}/.wiki/index.md", sample::FOLDER)),
        ..loaded
    };
    assert_eq!(sample::remove(&chosen).selected.as_deref(), Some("research/index.json"));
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
