use crate::planning::bookmarks::{ActivityBookmark, ActivityBookmarks, Bookmark, Bookmarks};
use crate::planning::detail::markdown::{anchors, markdown, parse, resolve, FrontMatter, Href, Node};
use crate::planning::detail::phase::{phase_facts, phase_links, phases_section, prose, segments, status_icon, Segment};
use crate::planning::detail::render::{asset_language, download_type, fence_language};
use crate::planning::detail::{commands, file as plan_file};
use crate::planning::network::{analysis, blocked, cycles, describe, kind_label, network, short_label, Filters, Network};
use crate::planning::overview::{arrange, groups, provenance, queue, source_mode, Arrangement, Diagnostics, PlanSort, Recency, Row, Section};
use crate::planning::phases::{self, cards, columns, epics, gaps, mismatch, Card, Details, Filter, Gap, PhaseSort};
use crate::planning::search::{file_types, search, snippet, toggled, Corpus, Field, Filters as SearchFilters, Hit, Problem};
use crate::planning::{sample, PlanningQuery, TabType};
use crate::tabs::active_name;
use crate::ui::Route;
use acorn_core::util::MimeType;
use acorn_schema::bucket::{BucketSourceIdentity, BucketSourceKind};
use acorn_schema::planning::{Impact, Kind, LinkKind, LinkTarget, Plan, Portfolio, PortfolioSummary, SourceMode, Status, WikiKey};
use acorn_schema::util::constants::workspace::keys::{BOOKMARKS_PLANNING, BOOKMARKS_PORTFOLIO};
use acorn_web::search::SearchOptions;
use acorn_web::session::{valid_path, FileMode, Selection, SuppliedFile, Workspace, WorkspaceBucket, WorkspacePath, WorkspaceSource};
use acorn_web::util::constants::graph::{DIAGRAM_EDGE_LIMIT, DIAGRAM_NODE_LIMIT};
use acorn_web::util::constants::planning::{BOOKMARK_LIMIT, MATCH_LIMIT, QUERY_LIMIT, WIKI_COLORS};
use acorn_web::util::constants::sample::PLANNING_FOLDER;
use acorn_web::util::constants::session::{FILE_COUNT, FILE_LIMIT, TOTAL_LIMIT};
use alloc::collections::{BTreeMap, BTreeSet};
use core::str::FromStr;
use serde_json::json;

const ALPHA: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/alpha.md");
const BETA: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/beta/index.md");
const BETA_NOTES: &str = include_str!("../../../../tests/fixtures/planning/project-with-wiki/.wiki/beta/notes.md");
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
        storage: Default::default(),
        manifest: Default::default(),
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
/// A project wiki holding the Beta folder plan, its notes and assets, and the Alpha plan it links to.
fn folder_plan() -> Workspace {
    Workspace {
        files: vec![
            file("p/.wiki/alpha.md", ALPHA),
            file("p/.wiki/beta/_assets/diagram.pikchr", "box \"Plan\""),
            file("p/.wiki/beta/_assets/flow.svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            file("p/.wiki/beta/index.md", BETA),
            file("p/.wiki/beta/notes.md", BETA_NOTES),
            file("p/activities/x.json", "{}"),
        ],
        ..Workspace::default()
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
/// Markdown files beneath `dir` as workspace files relative to `root`, plus their contents.
fn markdown_under(root: &std::path::Path, dir: &std::path::Path) -> (Vec<SuppliedFile>, Vec<String>) {
    let mut pending = vec![dir.to_path_buf()];
    let mut files = Vec::new();
    while let Some(next) = pending.pop() {
        for path in std::fs::read_dir(&next).unwrap().map(|entry| entry.unwrap().path()) {
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "md") {
                let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                files.push(file(&format!("acorn/{relative}"), &std::fs::read_to_string(&path).unwrap()));
            }
        }
    }
    let documents = files.iter().map(|supplied| supplied.content.to_string()).collect();
    (files, documents)
}
fn phase_ids(cards: &[Card<'_>]) -> Vec<String> {
    cards.iter().map(|card| card.phase.id.to_string()).collect()
}
fn plan<'a>(planning: &'a acorn_web::session::Planning, title: &str) -> &'a Plan {
    planning.portfolio.plans.iter().find(|plan| plan.title() == title).unwrap()
}
fn regex() -> SearchOptions {
    SearchOptions {
        regex: true,
        ..SearchOptions::default()
    }
}
fn sampled() -> Workspace {
    Workspace::default().replace(Selection {
        files: sample::files(),
        skipped: 0,
    })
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
/// Path and title of each file related to a plan.
fn related(workspace: &Workspace, title: &str) -> Vec<(String, String)> {
    let planning = workspace.planning();
    let files = workspace.related_files(plan(&planning, title));
    files.into_iter().map(|related| (related.file.path.clone(), related.title)).collect()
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
fn test_home_sample_attaches_bucket_wiki_and_keeps_planning_sample_standalone() {
    let workspace = crate::sample::add_to(&Workspace::default()).unwrap();
    assert!(crate::sample::is_loaded(&workspace));
    let planning = workspace.planning();
    let sources = &planning.portfolio.sources;
    let lunar = plan(&planning, "Lunar observation ledger");
    let notebook = plan(&planning, "Field notebook sync");
    assert_eq!(source_mode(sources, lunar), Some(SourceMode::ProjectWithWiki));
    assert_eq!(source_mode(sources, notebook), Some(SourceMode::StandaloneWiki));
    assert!(sources.iter().all(|source| source.mode != SourceMode::ProjectWithoutWiki));
    let linked = related(&workspace, "Lunar observation ledger");
    assert_eq!(
        linked.iter().map(|(path, _)| path.as_str()).collect::<Vec<_>>(),
        [
            "acorn-sample/jade-hare-observatory/index.json",
            "acorn-sample/chang-e-moon-ledger/index.json"
        ]
    );
    let bucket_plans = planning
        .portfolio
        .plans
        .iter()
        .filter(|plan| plan.root == "acorn-sample/.wiki")
        .collect::<Vec<_>>();
    assert_eq!(bucket_plans.len(), 5);
    let projects = bucket_plans
        .iter()
        .flat_map(|plan| plan.links.iter())
        .filter_map(|link| match &link.target {
            | LinkTarget::Project { path } => Some(path.clone()),
            | _ => None,
        })
        .collect::<BTreeSet<_>>();
    assert!(projects.len() >= 9, "bucket plans reference the adjacent sample projects");
    assert!(
        projects.iter().all(|path| workspace.files.iter().any(|file| file.path == *path)),
        "{projects:?}"
    );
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
    assert!(tops.contains(&("Screen reader review".into(), Some(4))));
    let highlighted: Vec<Option<usize>> = by_title.iter().map(Row::highlighted).collect();
    assert_eq!(highlighted, [Some(3), Some(1), None, Some(2), None]);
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
fn test_overview_arrangement_sorts_by_dates_newest_first_with_undated_plans_last() {
    let content = |title: &str, dates: &str| format!("---\ntype: Plan\ntitle: {title}\nstatus: ready\n{dates}---\n\n# Goal\n\nWork.\n");
    let mut files = vec![
        file(
            "project/.wiki/a.md",
            &content("A", "created: 2026-01-01\nupdated: 2026-12-01T10:00:00Z\n"),
        ),
        file("project/.wiki/b.md", &content("B", "created: 2026-06-01\nupdated: 2026-12-01\n")),
        file("project/.wiki/c.md", &content("C", "")),
        file("project/.wiki/d.md", &content("D", "created: 2026-06-01T08:00:00+02:00\n")),
    ];
    files.sort_by(|left, right| left.path.cmp(&right.path));
    let planning = Workspace {
        files,
        ..Workspace::default()
    }
    .planning();
    let invalid = planning
        .portfolio
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code != "priority-fallback")
        .collect::<Vec<_>>();
    assert!(invalid.is_empty(), "{invalid:?}");
    let rows = queue(&planning.portfolio);
    let titles = |sort: PlanSort| {
        let arrangement = Arrangement {
            sort,
            ..Arrangement::default()
        };
        arrange(&rows, &arrangement)
            .unwrap()
            .iter()
            .map(|row| row.plan.title().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(titles(PlanSort::Created), ["D", "B", "A", "C"]);
    let updated = titles(PlanSort::Updated);
    assert_eq!(updated.get(..2), Some(["A".to_string(), "B".to_string()].as_slice()));
    assert_eq!(
        updated.get(2..).map(|rest| rest.iter().cloned().collect::<BTreeSet<_>>()),
        Some(BTreeSet::from(["C".to_string(), "D".to_string()]))
    );
}
#[test]
fn test_overview_arrangement_sorts_by_plan_id_with_unidentified_plans_last() {
    let planning = sampled().planning();
    let rows = queue(&planning.portfolio);
    let sorted = arrange(
        &rows,
        &Arrangement {
            sort: PlanSort::Id,
            ..Arrangement::default()
        },
    )
    .unwrap();
    let codes = sorted.iter().map(|row| row.plan.code()).collect::<Vec<_>>();
    let identified = codes.iter().flatten().cloned().collect::<Vec<_>>();
    let mut expected = identified.clone();
    expected.sort();
    assert_eq!(identified, expected);
    assert!(codes.iter().skip_while(|code| code.is_some()).all(Option::is_none), "{codes:?}");
    let epic = sorted.iter().find(|row| row.plan.kind == Kind::Epic).and_then(|row| row.plan.code());
    assert_eq!(epic.as_deref(), Some("E-SRC"));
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
fn test_overview_fades_plans_by_their_latest_update() {
    let content = |title: &str, dates: &str| format!("---\ntype: Plan\ntitle: {title}\nstatus: ready\n{dates}---\n\n# Goal\n\nWork.\n");
    let opacities = |plans: &[(&str, &str)]| {
        let planning = Workspace {
            files: plans
                .iter()
                .map(|(title, dates)| file(&format!("project/.wiki/{title}.md"), &content(title, dates)))
                .collect(),
            ..Workspace::default()
        }
        .planning();
        let rows = queue(&planning.portfolio);
        let recency = Recency::new(rows.iter().map(|row| row.plan));
        rows.iter()
            .map(|row| (row.plan.title().to_string(), recency.map(|recency| recency.opacity(row.plan))))
            .collect::<BTreeMap<_, _>>()
    };
    let faded = opacities(&[
        ("created", "created: 2026-01-06\n"),
        ("middle", "created: 2025-01-01\nupdated: 2026-01-03\n"),
        ("newest", "updated: 2026-01-11\n"),
        ("oldest", "updated: 2026-01-01\n"),
        ("undated", ""),
    ]);
    let expected = [("created", 75), ("middle", 60), ("newest", 100), ("oldest", 50), ("undated", 50)];
    assert_eq!(faded, expected.map(|(title, opacity)| (title.to_string(), Some(opacity))).into());
    let same_day = opacities(&[("a", "updated: 2026-01-01\n"), ("b", "updated: 2026-01-01\n")]);
    assert!(same_day.values().all(|opacity| *opacity == Some(100)), "{same_day:?}");
    assert!(opacities(&[("a", "")]).values().all(Option::is_none));
}
#[test]
fn test_overview_groups_keep_arranged_order_within_each_wiki() {
    let workspace = crate::sample::add_to(&Workspace::default()).unwrap();
    let planning = workspace.planning();
    let rows = queue(&planning.portfolio);
    let grouped = groups(&rows);
    let roots = grouped.iter().map(|(key, _)| key.root.clone()).collect::<BTreeSet<_>>();
    assert_eq!(
        roots,
        BTreeSet::from(["acorn-sample/.wiki".to_string(), format!("acorn-sample/{}/.wiki", PLANNING_FOLDER)])
    );
    assert_eq!(grouped.iter().map(|(_, members)| members.len()).sum::<usize>(), rows.len());
    for (key, members) in &grouped {
        let root = &key.root;
        assert!(members.iter().all(|row| row.plan.root == *root));
        let positions = members.iter().map(|row| row.position).collect::<Vec<_>>();
        assert!(positions.windows(2).all(|pair| pair.first() < pair.last()), "{root}: {positions:?}");
    }
}
#[test]
fn test_overview_last_phase_marks_one_unblocked_phase_left() {
    let content = |title: &str, state: &str, phases: &[(&str, &str)]| {
        let body = phases
            .iter()
            .map(|(id, phase_state)| format!("## {id} — Work\n\n- Status: {phase_state}\n\n"))
            .collect::<String>();
        format!("---\ntype: Plan\ntitle: {title}\nstatus: {state}\n---\n\n# Goal\n\nWork.\n\n# Execution phases\n\n{body}")
    };
    let mut files = vec![
        file("project/.wiki/blocked.md", &content("Blocked", "blocked", &[("BLK-01", "blocked")])),
        file("project/.wiki/one.md", &content("One", "ready", &[("ONE-01", "in-progress")])),
        file("project/.wiki/proposed.md", &content("Proposed", "proposed", &[("PRO-01", "planned")])),
        file(
            "project/.wiki/two.md",
            &content("Two", "ready", &[("TWO-01", "ready"), ("TWO-02", "planned")]),
        ),
    ];
    files.sort_by(|left, right| left.path.cmp(&right.path));
    let planning = Workspace {
        files,
        ..Workspace::default()
    }
    .planning();
    let marked = ["Blocked", "One", "Proposed", "Two"].map(|title| plan(&planning, title).is_quick_win());
    assert_eq!(marked, [false, true, false, false]);
}
#[test]
fn test_overview_lists_proposed_plans_after_committed_ones() {
    let content = |title: &str, state: &str| {
        format!(
            "---\ntype: Plan\ntitle: {title}\nstatus: {state}\n---\n\n## {}-01 — Work\n\n- Status: planned\n",
            title.to_uppercase()
        )
    };
    let files = [("Ada", "proposed"), ("Bea", "planned"), ("Cid", "proposed"), ("Dot", "planned")];
    let planning = Workspace {
        files: files
            .map(|(title, state)| file(&format!("project/.wiki/{title}.md"), &content(title, state)))
            .into(),
        ..Workspace::default()
    }
    .planning();
    let sections = Section::of(queue(&planning.portfolio));
    let listed = sections.map(|section| {
        (
            section.label,
            section.rows.iter().map(|row| row.plan.title().to_owned()).collect::<Vec<_>>(),
        )
    });
    assert_eq!(
        listed,
        [
            ("Plans", vec!["Bea".to_owned(), "Dot".to_owned()]),
            ("Proposed plans", vec!["Ada".to_owned(), "Cid".to_owned()])
        ]
    );
}
#[test]
fn test_overview_next_phase_prefers_the_most_urgent_status() {
    let planning = sampled().planning();
    let next = |title: &str| plan(&planning, title).next_phase().map(|phase| phase.id.to_string());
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
    assert_eq!(rows.iter().map(Row::top).collect::<Vec<_>>(), [Some(1), Some(2), Some(3), Some(4), None]);
    assert_eq!(
        rows.iter().map(Row::highlighted).collect::<Vec<_>>(),
        [Some(1), Some(2), Some(3), None, None]
    );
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
fn test_overview_rank_past_ten_shows_no_priority() {
    let mut portfolio = sampled().planning().portfolio;
    portfolio.ranking.iter_mut().zip([10, 11]).for_each(|(ranked, rank)| ranked.rank = rank);
    let rows = queue(&portfolio);
    assert_eq!(rows.iter().take(2).map(Row::top).collect::<Vec<_>>(), [Some(10), None]);
    assert!(rows.iter().take(2).all(|row| row.highlighted().is_none()));
}
#[test]
fn test_overview_source_labels_keep_repositories_and_modes_apart() {
    let planning = workspace().planning();
    let alpha = plan(&planning, "Alpha plan");
    let solo = plan(&planning, "Standalone plan");
    assert_eq!(source_mode(&planning.portfolio.sources, alpha), Some(SourceMode::ProjectWithWiki));
    assert_eq!(source_mode(&planning.portfolio.sources, solo), Some(SourceMode::StandaloneWiki));
    assert_eq!(provenance(&workspace(), alpha), "alpha · https://github.com/org/alpha · alpha/.wiki");
    assert_eq!(provenance(&workspace(), solo), "plans · https://gitlab.example.org/group/plans · .wiki");
    assert_eq!(
        provenance(&sampled(), plan(&sampled().planning(), "Field notebook sync")),
        "Local · okf-sample-planning/.wiki"
    );
}
#[test]
fn test_overview_tags_filter_with_any_or_every_selected_tag() {
    let planning = sampled().planning();
    let rows = queue(&planning.portfolio);
    let arranged = |tags: &[&str], match_all: bool| {
        let arrangement = Arrangement {
            match_all,
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            ..Arrangement::default()
        };
        ids(&arrange(&rows, &arrangement).unwrap())
    };
    assert_eq!(arranged(&[], false).len(), rows.len());
    assert_eq!(arranged(&["coordination"], false), ["Spring release coordination"]);
    assert_eq!(arranged(&["coordination", "os:linux"], false).len(), 3);
    assert_eq!(arranged(&["feature", "os:linux"], true), ["Field notebook sync"]);
    assert!(arranged(&["coordination", "os:linux"], true).is_empty());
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
    let path = format!("{}/.wiki/field-notebook.md", PLANNING_FOLDER);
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
fn test_phase_tracker_filter_combines_status_impact_tags_and_attention() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let kept = |filter: Filter| filter.apply(&all).unwrap();
    let blocked = kept(Filter {
        status: Some(Status::Blocked),
        ..Filter::default()
    });
    assert!(!blocked.is_empty() && blocked.len() < all.len());
    assert!(blocked.iter().all(|card| card.phase.status == Status::Blocked));
    let critical = kept(Filter {
        impact: Some(Impact::Critical),
        ..Filter::default()
    });
    assert!(!critical.is_empty() && critical.len() < all.len());
    assert!(critical.iter().all(|card| card.plan.frontmatter.impact == Some(Impact::Critical)));
    let attention = kept(Filter {
        attention: true,
        ..Filter::default()
    });
    assert!(!attention.is_empty() && attention.len() < all.len());
    assert!(attention.iter().all(|card| !gaps(card).is_empty()));
    let tag = all.iter().flat_map(|card| card.plan.tags()).next().unwrap();
    let tagged = kept(Filter {
        tags: BTreeSet::from([tag.to_owned()]),
        ..Filter::default()
    });
    assert!(!tagged.is_empty() && tagged.iter().all(|card| card.plan.tags().contains(tag)));
    assert_eq!(phase_ids(&kept(Filter::default())), phase_ids(&all));
}
#[test]
fn test_phase_tracker_filter_matches_phase_and_plan_text() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let matching = |query: &str, regex: bool| {
        let filter = Filter {
            options: SearchOptions {
                regex,
                ..SearchOptions::default()
            },
            query: query.to_owned(),
            ..Filter::default()
        };
        filter.apply(&all).map(|kept| phase_ids(&kept))
    };
    assert_eq!(matching("  ", false).unwrap(), phase_ids(&all));
    assert_eq!(matching("sar-01", false).unwrap(), ["SAR-01"]);
    assert_eq!(matching("(sar|cat)-01", true).unwrap().len(), 2);
    let plan = all.first().unwrap().plan;
    let owned = all.iter().filter(|card| card.plan.id == plan.id).count();
    assert_eq!(matching(plan.title(), false).unwrap().len(), owned);
    assert!(matching("no such phase", false).unwrap().is_empty());
    assert!(matching("(", true).is_err());
}
#[test]
fn test_phase_tracker_sorts_hours_with_unestimated_phases_last() {
    let planning = sampled().planning();
    let all = cards(&planning.portfolio);
    let hours = phases::arrange(&all, PhaseSort::Hours, false)
        .iter()
        .map(|card| phases::estimate(card.plan, card.phase))
        .collect::<Vec<_>>();
    let known = hours.iter().copied().flatten().collect::<Vec<_>>();
    assert!(known.is_sorted());
    assert!(hours.iter().take(known.len()).all(Option::is_some));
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
fn test_plan_detail_assets_name_their_language_and_download_type() {
    let named = |path: &str| {
        let kind = MimeType::from(path);
        (asset_language(&kind), download_type(&kind))
    };
    assert_eq!(named("_assets/readings.csv"), ("plain", "text/csv".into()));
    assert_eq!(named("_assets/events.jsonl"), ("json", "application/x-ndjson".into()));
    assert_eq!(named("_assets/fix.patch"), ("diff", "text/plain".into()));
    assert_eq!(named("_assets/flow.pikchr"), ("pikchr", "text/x-pikchr".into()));
    assert_eq!(named("_assets/load.py"), ("python", "text/plain".into()));
    assert_eq!(named("_assets/notes.HTML"), ("markup", "text/html".into()));
    let saved = ["brief.pdf", "flow.pikchr", "photo.jpg", "sketch.svg", "tile.webp"].map(|path| download_type(&MimeType::from(path)));
    assert_eq!(saved, ["application/pdf", "text/x-pikchr", "image/jpeg", "image/svg+xml", "image/webp"]);
}
#[test]
fn test_plan_detail_commands_name_the_next_phase_and_its_source() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let prompts = commands(beta, "github.com/org/p at abc123");
    let (label, prompt) = prompts.first().unwrap();
    assert_eq!(*label, "Execute next phase");
    assert!(
        prompt.contains("BET-01 of p/.wiki/beta/index.md in github.com/org/p at abc123"),
        "{prompt}"
    );
    assert!(commands(beta, "").iter().all(|(_, prompt)| !prompt.contains(" in ")));
}
#[test]
fn test_plan_detail_fence_language_names_the_highlighter_grammar() {
    assert_eq!(fence_language("rust,ignore"), "rust");
    assert_eq!(fence_language("Shell"), "bash");
    assert_eq!(fence_language("yml {title=x}"), "yaml");
    assert_eq!(fence_language(""), "text");
    assert_eq!(fence_language("json"), "json");
    assert_eq!(fence_language("Pikchr {title=flow}"), "pikchr");
    assert_eq!(fence_language("py"), "python");
    assert_eq!(fence_language("tsx"), "javascript");
}
#[test]
fn test_plan_detail_file_finds_wiki_files_inside_their_bucket() {
    let workspace = workspace();
    let planning = workspace.planning();
    let alpha = planning.portfolio.plans.iter().find(|plan| plan.path == "alpha.md").unwrap();
    assert_eq!(
        plan_file(&workspace, alpha, "alpha.md").map(|found| found.path.as_str()),
        Some("bucket-1/alpha/.wiki/alpha.md")
    );
    assert!(plan_file(&workspace, alpha, "missing.md").is_none());
}
#[test]
fn test_plan_detail_links_resolve_inside_the_wiki_and_block_unsafe_targets() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let beta = plan(&planning, "Beta folder plan");
    let alpha = plan(&planning, "Alpha plan").id.to_string();
    let at = |href: &str, document: &str| resolve(href, document, beta, portfolio);
    assert_eq!(at("notes.md#context", "beta/index.md"), Href::Document("beta/notes.md".into()));
    assert_eq!(
        at("_assets/diagram.pikchr", "beta/index.md"),
        Href::Asset("beta/_assets/diagram.pikchr".into())
    );
    assert_eq!(at("../alpha.md", "beta/notes.md"), Href::Plan(alpha));
    assert_eq!(at("index.md", "beta/notes.md"), Href::Plan(beta.id.to_string()));
    assert_eq!(at("../missing.md", "beta/notes.md"), Href::Missing("../missing.md".into()));
    assert_eq!(
        at("../../activities/x.json", "beta/notes.md"),
        Href::Project("p/activities/x.json".into())
    );
    assert_eq!(at("../../../../escape.md", "beta/notes.md"), Href::Unsafe("../../../../escape.md".into()));
    assert_eq!(at("#context", "beta/notes.md"), Href::Anchor("context".into()));
    assert_eq!(
        at("https://example.org/a", "beta/notes.md"),
        Href::External("https://example.org/a".into())
    );
    assert_eq!(
        at("mailto:team@example.org", "beta/notes.md"),
        Href::External("mailto:team@example.org".into())
    );
    for blocked in [
        "javascript:alert(1)",
        "JavaScript:alert(1)",
        "data:text/html,x",
        "//evil.example/x",
        "",
        "a\u{7}b",
    ] {
        assert!(matches!(at(blocked, "beta/notes.md"), Href::Unsafe(_)), "{blocked:?}");
    }
}
#[test]
fn test_plan_detail_markdown_keeps_html_as_text_and_skips_front_matter() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let nodes = markdown(
        "---\ntitle: Hidden\n---\n\n# Goal\n\n<script>alert(1)</script>\n\nText <b>bold</b>\n",
        "beta/notes.md",
        beta,
        &planning.portfolio,
    );
    assert!(matches!(nodes.first(), Some(Node::Heading(1, anchor, _)) if anchor == "goal"));
    assert!(nodes.iter().any(|node| matches!(node, Node::Html(html) if html.contains("<script>"))));
    assert!(!format!("{nodes:?}").contains("Hidden"));
}
#[test]
fn test_plan_detail_markdown_of_a_message_keeps_text_between_rules() {
    let text = "Start\n\n---\n**Option A** is short.\n\n---\nEnd\n";
    let drawn = |front_matter: FrontMatter| format!("{:?}", parse(text, front_matter, |href| Href::Unsafe(href.to_owned())));
    assert!(drawn(FrontMatter::Shown).contains("Option A"));
    assert!(!drawn(FrontMatter::Skipped).contains("Option A"), "the library takes it for metadata");
}
#[test]
fn test_plan_detail_markdown_renders_tables_tasks_and_unique_anchors() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let nodes = markdown(
        "# Goal\n\n# Goal\n\n## Hello, World!\n\n| A | B |\n| - | - |\n| 1 | 2 |\n| 3 | 4 |\n\n- [x] done\n",
        "beta/notes.md",
        beta,
        &planning.portfolio,
    );
    assert_eq!(anchors(&nodes).into_iter().collect::<Vec<_>>(), ["goal", "goal-1", "hello-world"]);
    let table = nodes.iter().find_map(|node| match node {
        | Node::Table(head, rows) => Some((head.len(), rows.len())),
        | _ => None,
    });
    assert_eq!(table, Some((2, 2)));
    assert!(format!("{nodes:?}").contains("Task(true)"));
}
#[test]
fn test_plan_detail_phase_facts_read_parsed_fields_and_prose_drops_them() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let first = beta.phases.first().unwrap();
    let facts = phase_facts(first);
    assert!(facts.iter().all(|fact| !fact.values.is_empty()));
    let labels = facts.iter().map(|fact| fact.label).collect::<Vec<_>>();
    let order = [
        "Budget",
        "Remaining",
        "Write set",
        "Lock",
        "Prerequisites",
        "Validation",
        "Handoff",
        "Related phases",
    ];
    let positions = labels
        .iter()
        .map(|label| order.iter().position(|known| known == label))
        .collect::<Vec<_>>();
    assert!(positions.iter().all(Option::is_some) && positions.is_sorted());
    let nodes = markdown(
        "- Status: ready\n- Budget: 2 active hours\n- Exact write set: `a.rs`, `b.rs`\n- Keep the parser pure.\n\nStatus: blocked\n\nFree prose.\n",
        "beta/index.md",
        beta,
        &planning.portfolio,
    );
    let kept = prose(&nodes);
    assert_eq!(kept.len(), 2);
    assert!(matches!(kept.first(), Some(Node::List(_, items)) if items.len() == 1));
    assert!(matches!(kept.get(1), Some(Node::Paragraph(_))));
}
#[test]
fn test_plan_detail_phase_links_follow_plan_order_under_the_phases_heading() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let nodes = markdown(BETA, "beta/index.md", beta, &planning.portfolio);
    let links = phase_links(&nodes, beta);
    assert_eq!(
        links.iter().map(|link| (link.id.as_str(), link.anchor.as_str())).collect::<Vec<_>>(),
        [("BET-01", "bet-01--prepare-inputs"), ("BET-02", "bet-02--validate-outputs")]
    );
    let (index, anchor) = phases_section(&nodes, &links).unwrap();
    assert_eq!(anchor, "execution-phases");
    assert!(matches!(nodes.get(index), Some(Node::Heading(1, heading, _)) if heading == "execution-phases"));
    assert!(phases_section(&nodes, &[]).is_none());
}
#[test]
fn test_plan_detail_segments_group_each_phase_with_its_content() {
    let workspace = folder_plan();
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    let nodes = markdown(BETA, "beta/index.md", beta, &planning.portfolio);
    let links = phase_links(&nodes, beta);
    let pieces = segments(&nodes, &links);
    let phases = pieces
        .iter()
        .filter_map(|piece| match piece {
            | Segment::Phase { link, start, end } => Some((*link, *start, *end)),
            | Segment::Node(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(phases.iter().map(|(link, _, _)| *link).collect::<Vec<_>>(), [0, 1]);
    assert!(phases
        .iter()
        .all(|(_, start, end)| start < end && matches!(nodes.get(*start), Some(Node::Heading(..)))));
    let covered = pieces
        .iter()
        .map(|piece| match piece {
            | Segment::Phase { start, end, .. } => end - start,
            | Segment::Node(_) => 1,
        })
        .sum::<usize>();
    assert_eq!(covered, nodes.len());
    assert!(segments(&nodes, &[]).iter().all(|piece| matches!(piece, Segment::Node(_))));
}
#[test]
fn test_plan_detail_status_icon_marks_every_active_status() {
    assert_eq!(status_icon("blocked"), Some("alert"));
    assert_eq!(status_icon("in-progress"), Some("play"));
    assert_eq!(status_icon("ready"), Some("check"));
    assert_eq!(status_icon("waiting-on-validation"), Some("pause"));
    assert_eq!(status_icon("planned"), None);
}
#[test]
fn test_plan_detail_text_assets_resolve_with_escaped_source() {
    let mut workspace = folder_plan();
    let source = "<script>alert(1)</script>\n";
    workspace.files.push(file("p/.wiki/beta/_assets/run.py", source));
    let planning = workspace.planning();
    let beta = plan(&planning, "Beta folder plan");
    assert!(beta.assets.iter().any(|asset| asset.path == "beta/_assets/run.py"));
    assert_eq!(
        resolve("_assets/run.py", "beta/index.md", beta, &planning.portfolio),
        Href::Asset("beta/_assets/run.py".into())
    );
    assert_eq!(
        plan_file(&workspace, beta, "beta/_assets/run.py").map(|file| file.content.as_ref()),
        Some(source)
    );
}
#[test]
fn test_plan_network_analysis_scores_every_plan_over_all_relationships() {
    let workspace = wiki(&[
        ("hub", "ready", &["a", "b", "c"]),
        ("a", "ready", &[]),
        ("b", "ready", &[]),
        ("c", "ready", &[]),
        ("alone", "ready", &[]),
    ]);
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let measured = analysis(portfolio).unwrap();
    let id = |title: &str| plan(&planning, title).id.to_string();
    let degree = |title: &str| measured.metrics.get(&id(title)).unwrap().degree;
    assert_eq!(measured.metrics.len(), portfolio.plans.len());
    assert_eq!(measured.parameters.components, 2);
    assert!(degree("hub") > degree("a"));
    assert!((degree("alone") - 0.0).abs() < f64::EPSILON);
    assert!(measured.metrics.get(&id("hub")).unwrap().betweenness > 0.0);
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
    let drawn_network = network(portfolio, &Filters::default(), "");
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
    let drawn_network = network(&planning.portfolio, &Filters::default(), "");
    assert_eq!(drawn_network.nodes.len(), DIAGRAM_NODE_LIMIT);
    assert_eq!(drawn_network.hidden_nodes, 100);
    assert_eq!(drawn_network.lines.len(), DIAGRAM_EDGE_LIMIT);
    assert_eq!(drawn_network.hidden_edges, 3 * DIAGRAM_NODE_LIMIT - 6 - DIAGRAM_EDGE_LIMIT);
}
#[test]
fn test_plan_network_cycles_are_marked() {
    let workspace = wiki(&[("x", "ready", &["y"]), ("y", "ready", &["x"]), ("z", "ready", &["x"])]);
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let title = |id: &str| portfolio.plans.iter().find(|plan| plan.id.as_str() == id).unwrap().title().to_string();
    let cyclic: Vec<String> = cycles(portfolio).into_iter().map(title).collect();
    assert_eq!(cyclic, ["x", "y"]);
    let drawn_network = network(portfolio, &Filters::default(), "");
    assert_eq!(drawn_network.lines.len(), 3);
    assert!(drawn_network.nodes.iter().filter(|node| node.cycle).count() == 2);
}
#[test]
fn test_plan_network_cycles_need_phases_that_wait_on_each_other() {
    let plan = |name: &str, needs: &str, phases: &[(&str, &str)]| {
        let phases = phases
            .iter()
            .map(|(id, body)| format!("## {id} — Work\n\n- Status: planned\n\n{body}\n\n"))
            .collect::<String>();
        let content = format!(
            "---\ntype: Plan\ntitle: {name}\nstatus: planned\nexecution: phased\n---\n\n# Dependencies\n\n- [{needs}]({needs}.md)\n\n# Execution phases\n\n{phases}"
        );
        file(&format!("project/.wiki/{name}.md"), &content)
    };
    let workspace = Workspace {
        files: vec![
            plan("behind", "stuck", &[("BEH-01", "- Prerequisites: STK-01")]),
            plan(
                "inner",
                "stuck",
                &[("INN-01", "- Prerequisites: INN-02"), ("INN-02", "- Prerequisites: INN-01")],
            ),
            plan(
                "later",
                "sooner",
                &[("LAT-01", "- Prerequisites: none"), ("LAT-02", "- Prerequisites: SOO-01")],
            ),
            plan(
                "sooner",
                "later",
                &[
                    ("SOO-01", "- Prerequisites: LAT-01\n\nHands over to LAT-02."),
                    ("SOO-02", "- Prerequisites: SOO-01, SOO-02"),
                ],
            ),
            plan("stuck", "tied", &[("STK-01", "- Prerequisites: TIE-01 and an approval")]),
            plan("tied", "stuck", &[("TIE-01", "- Prerequisites: STK-01")]),
        ],
        ..Workspace::default()
    };
    let planning = workspace.planning();
    let drawn_network = network(&planning.portfolio, &Filters::default(), "");
    let marked: BTreeSet<&str> = drawn_network
        .nodes
        .iter()
        .filter(|node| node.cycle)
        .map(|node| node.plan.title())
        .collect();
    assert_eq!(marked, BTreeSet::from(["inner", "stuck", "tied"]));
    let mutual = drawn_network.nodes.iter().position(|node| node.plan.title() == "sooner").unwrap();
    assert!(!describe(&drawn_network, mutual).contains("dependency cycle"));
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
    let drawn_network = network(&planning.portfolio, &Filters::default(), "");
    assert_eq!(drawn(&drawn_network), ["a", "b"]);
    assert_eq!(drawn_network.lines.len(), 1);
    assert_eq!(drawn_network.lines.first().unwrap().kinds, [LinkKind::Dependency, LinkKind::Reference]);
    let a = plan(&planning, "a");
    assert!(a.links.iter().any(|link| matches!(link.target, LinkTarget::External { .. })));
    assert!(a.links.iter().any(|link| matches!(link.target, LinkTarget::Unresolved)));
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
    let drawn_network = network(portfolio, &epic_only, "");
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
        drawn(&network(portfolio, &filters, selected))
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
    let drawn_network = network(&planning.portfolio, &Filters::default(), "");
    assert!(drawn_network.lines.iter().all(|line| {
        let (source, target) = (
            drawn_network.nodes.get(line.source).unwrap().plan,
            drawn_network.nodes.get(line.target).unwrap().plan,
        );
        source.root == target.root && source.bucket == target.bucket
    }));
    assert_eq!(drawn_network.nodes.len(), planning.portfolio.plans.len());
}
#[test]
fn test_plan_network_phase_codes_use_letter_prefixes() {
    let plan = |name: &str, phases: &str| {
        file(&format!("project/.wiki/{name}.md"), &format!("---\ntype: Plan\ntitle: {name}\nstatus: ready\nexecution: phased\nphase_budget_hours: 5\n---\n\n# Goal\n\nWork.\n\n# Execution phases\n\n{phases}"))
    };
    let workspace = Workspace {
        files: vec![
            plan(
                "mixed",
                "## LUN-01 — One\n\nStatus: ready\n\n## LUN-02 — Two\n\nStatus: ready\n\n## OBS-01 — Three\n\nStatus: ready\n",
            ),
            plan("numbered", "## Phase 1 — One\n\nStatus: ready\n"),
            plan("single", "## PWB-10A — One\n\nStatus: ready\n"),
        ],
        ..Workspace::default()
    };
    let planning = workspace.planning();
    let code = |title: &str| {
        planning
            .portfolio
            .plans
            .iter()
            .find(|plan| plan.title() == title)
            .and_then(Plan::phase_code)
    };
    assert_eq!(code("mixed").as_deref(), Some("LUN/OBS"));
    assert_eq!(code("numbered"), None);
    assert_eq!(code("single").as_deref(), Some("PWB"));
}
#[test]
fn test_plan_network_seeds_a_distinct_centred_ring_deterministically() {
    let workspace = sampled();
    let planning = workspace.planning();
    let portfolio = &planning.portfolio;
    let first = network(portfolio, &Filters::default(), "");
    assert_eq!(first, network(portfolio, &Filters::default(), ""));
    let points: BTreeSet<(i64, i64)> = first.nodes.iter().map(|node| (node.x as i64, node.y as i64)).collect();
    assert_eq!(points.len(), first.nodes.len());
    let count = first.nodes.len() as f64;
    let (x, y) = first
        .nodes
        .iter()
        .fold((0.0, 0.0), |(x, y), node| (x + node.x / count, y + node.y / count));
    assert!((x - 400.0).abs() < 1.0 && (y - 400.0).abs() < 1.0);
}
#[test]
fn test_plan_network_short_labels_end_cut_titles_with_an_ellipsis() {
    let exact = "a".repeat(32);
    assert_eq!(short_label("Short title"), "Short title");
    assert_eq!(short_label(&exact), exact);
    let cut = short_label(&format!("{}é tail", "ü".repeat(31)));
    assert_eq!(cut.chars().count(), 32);
    assert_eq!(cut, format!("{}…", "ü".repeat(31)));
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
fn test_planning_activity_bookmarks_are_kept_apart_from_plans() {
    let script = include_str!("../../assets/scripts/clear-app-data.js");
    assert!(script.contains(&format!("localStorage.removeItem('{BOOKMARKS_PORTFOLIO}')")));
    assert_ne!(BOOKMARKS_PORTFOLIO, BOOKMARKS_PLANNING);
    let activity = ActivityBookmark::new("alpha/index.json");
    let saved = ActivityBookmarks::default().toggled(activity.clone());
    assert_eq!(saved.to_json(), r#"[{"activity":"alpha/index.json"}]"#);
    assert_eq!(ActivityBookmarks::parse(&saved.to_json()), saved);
    assert_eq!(ActivityBookmarks::parse(r#"[{"plan":"a.md"}]"#), ActivityBookmarks::default());
    let renamed = ActivityBookmark::new("alpha/site.json");
    let both = saved.toggled(renamed.clone());
    assert_eq!(saved.replaced(&activity, Some(&renamed)).to_json(), r#"[{"activity":"alpha/site.json"}]"#);
    assert_eq!(
        both.replaced(&activity, Some(&renamed)).iter().count(),
        1,
        "a leftover bookmark at the new path is not doubled"
    );
    assert_eq!(saved.replaced(&renamed, Some(&activity)), saved);
    assert_eq!(saved.replaced(&activity, None), ActivityBookmarks::default());
    assert_eq!(saved.toggled(activity), ActivityBookmarks::default());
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
fn test_planning_associates_only_files_that_a_plan_links_to() {
    let links = "---\ntitle: Linked\n---\n\n[Text](../data/one.json), [again](../data/one.json), [Folder](../study/), [Plot](../data/plot.csv), [Gone](../data/gone.json), [Root](..), [Other project](../../beta/index.json) and `data/two.json`.\n";
    let mut workspace = workspace();
    let added = [
        ("bucket-1/alpha/.wiki/linked.md", links),
        ("bucket-1/alpha/data/one.json", "{}"),
        ("bucket-1/alpha/data/plot.csv", "a"),
        ("bucket-1/alpha/data/two.json", "{}"),
        ("bucket-1/alpha/study/index.json", "{}"),
        ("bucket-1/alpha/study/notes.md", "Notes"),
        ("bucket-2/beta/index.json", "{}"),
    ];
    workspace.files.extend(added.map(|(path, content)| file(path, content)));
    for path in [
        "bucket-1/alpha/data/one.json",
        "bucket-1/alpha/data/two.json",
        "bucket-1/alpha/study/index.json",
    ] {
        let value = json!({"valid": true, "value": {"title": format!("Title of {path}")}});
        workspace.validations.insert(path.into(), value);
    }
    let named = |path: &str, title: &str| (path.to_owned(), title.to_owned());
    assert_eq!(
        related(&workspace, "Linked"),
        [
            named("bucket-1/alpha/data/one.json", "Title of bucket-1/alpha/data/one.json"),
            named("bucket-1/alpha/study/index.json", "Title of bucket-1/alpha/study/index.json"),
            named("bucket-1/alpha/data/plot.csv", "Plot"),
            named("bucket-1/beta/index.json", "Other project"),
        ]
    );
    assert_eq!(related(&workspace, "Alpha plan"), [], "a plan is not related to its whole project");
    let planning = workspace.planning();
    let statuses = workspace
        .related_files(plan(&planning, "Linked"))
        .into_iter()
        .map(|related| related.status.is_some());
    assert_eq!(statuses.collect::<Vec<_>>(), [true, true, false, false]);
}
#[test]
fn test_planning_bookmarks_are_cleared_with_all_data() {
    let script = include_str!("../../assets/scripts/clear-app-data.js");
    assert!(script.contains(&format!("localStorage.removeItem('{BOOKMARKS_PLANNING}')")));
}
#[test]
fn test_planning_bookmarks_arranged_follow_overview_order_and_filters() {
    let planning = sampled().planning();
    let plans = &planning.portfolio.plans;
    let rows = queue(&planning.portfolio);
    let by_title = arrange(
        &rows,
        &Arrangement {
            sort: PlanSort::Title,
            ..Arrangement::default()
        },
    )
    .unwrap();
    let [first, second, third] = by_title.first_chunk::<3>().expect("three plans by title").each_ref().map(|row| row.plan);
    let phase = first.phases.first().expect("first plan by title has phases").id.to_string();
    let saved = [
        Bookmark::plan(first.id.as_str()),
        Bookmark::plan("missing/plan.md"),
        Bookmark::plan(third.id.as_str()),
        Bookmark::phase(first.id.as_str(), &phase),
        Bookmark::plan(second.id.as_str()),
    ]
    .into_iter()
    .fold(Bookmarks::default(), |list, bookmark| list.toggled(bookmark));
    let order = |shown: &[Row<'_>]| saved.arranged(plans, shown).into_iter().cloned().collect::<Vec<_>>();
    let plan = |plan: &Plan| Bookmark::plan(plan.id.as_str());
    let phased = Bookmark::phase(first.id.as_str(), &phase);
    assert_eq!(order(&by_title), [plan(first), phased.clone(), plan(second), plan(third)]);
    let reversed = by_title.iter().rev().cloned().collect::<Vec<_>>();
    assert_eq!(order(&reversed), [plan(third), plan(second), plan(first), phased.clone()]);
    let filtered = by_title.iter().filter(|row| row.plan.id != second.id).cloned().collect::<Vec<_>>();
    assert_eq!(order(&filtered), [plan(first), phased, plan(third)]);
}
#[test]
fn test_planning_bookmarks_of_hidden_and_missing_sources_are_not_listed() {
    let planning = crate::sample::add_to(&Workspace::default()).unwrap().planning();
    let portfolio = &planning.portfolio;
    let saved = portfolio
        .plans
        .iter()
        .flat_map(|plan| {
            let phases = plan.phases.iter().map(|phase| Bookmark::phase(plan.id.as_str(), &phase.id.to_string()));
            phases.chain([Bookmark::plan(plan.id.as_str()), Bookmark::phase(plan.id.as_str(), "GONE-01")])
        })
        .chain([Bookmark::plan("missing/plan.md")])
        .fold(Bookmarks::default(), |list, bookmark| list.toggled(bookmark));
    let listed = |portfolio: &Portfolio| saved.arranged(&portfolio.plans, &queue(portfolio)).len();
    let drawn = |portfolio: &Portfolio| portfolio.plans.len() + cards(portfolio).len();
    assert_eq!(listed(portfolio), drawn(portfolio), "every plan and every phase with a card");
    let wiki = portfolio.wikis().remove(0);
    let shown = planning.without_wikis(&BTreeSet::from([wiki])).portfolio;
    assert!(!shown.plans.is_empty() && shown.plans.len() < portfolio.plans.len());
    assert_eq!(listed(&shown), drawn(&shown), "a hidden wiki leaves no bookmarks behind");
    assert!(saved.iter().len() > listed(portfolio), "bookmarks stay saved while they are not listed");
}
#[test]
fn test_planning_bookmarks_parse_drop_duplicates_and_bad_input() {
    let saved = r#"[{"plan":"a.md"},{"plan":"a.md","phase":"A-01"},{"plan":"a.md"}]"#;
    let bookmarks = Bookmarks::parse(saved);
    assert_eq!(
        bookmarks.iter().cloned().collect::<Vec<_>>(),
        [Bookmark::plan("a.md"), Bookmark::phase("a.md", "A-01")]
    );
    assert_eq!(Bookmarks::parse(&bookmarks.to_json()), bookmarks);
    assert_eq!(bookmarks.to_json(), r#"[{"plan":"a.md"},{"phase":"A-01","plan":"a.md"}]"#);
    assert_eq!(Bookmarks::parse("not json"), Bookmarks::default());
    assert_eq!(Bookmarks::parse(r#"[{"plan":"a.md","extra":1}]"#), Bookmarks::default());
    let many = (0..BOOKMARK_LIMIT + 5)
        .map(|index| format!(r#"{{"plan":"{index}.md"}}"#))
        .collect::<Vec<_>>()
        .join(",");
    assert_eq!(Bookmarks::parse(&format!("[{many}]")).iter().len(), BOOKMARK_LIMIT);
}
#[test]
fn test_planning_bookmarks_toggle_newest_first() {
    let plan = Bookmark::plan("a.md");
    let phase = Bookmark::phase("a.md", "A-01");
    let both = Bookmarks::default().toggled(plan.clone()).toggled(phase.clone());
    assert_eq!(both.iter().cloned().collect::<Vec<_>>(), [phase.clone(), plan.clone()]);
    assert!(both.contains(&plan) && both.contains(&phase));
    let removed = both.toggled(plan.clone());
    assert_eq!(removed.iter().cloned().collect::<Vec<_>>(), [phase]);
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
fn test_planning_input_metadata_mode_copies_no_text() {
    let files = workspace().planning_input(FileMode::Metadata);
    assert!(files.iter().all(|file| file.text.is_none()));
    assert_eq!(files.len(), workspace().files.len());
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
    let route = Route::from(PlanningQuery {
        ptab: TabType::Overview.name().into(),
        pplan: "bucket-1:alpha/.wiki/beta folder/index.md".into(),
        pphase: "PWB-10A".into(),
    });
    assert_eq!(Route::from_str(&route.to_string()).ok(), Some(route));
    assert!(matches!(Route::from_str("/planning"), Ok(Route::Planning { .. })));
}
#[test]
fn test_planning_route_writes_only_set_query_values() {
    let overview = Route::from(PlanningQuery {
        ptab: TabType::Overview.name().into(),
        ..PlanningQuery::default()
    });
    assert_eq!(overview.to_string(), "/planning?ptab=overview");
    assert_eq!(Route::from_str("/planning?ptab=overview&pplan=&pphase=").ok(), Some(overview));
    let phase = Route::from(PlanningQuery {
        ptab: TabType::Phases.name().into(),
        pplan: ".wiki/a.md".into(),
        pphase: "A-01".into(),
    });
    assert_eq!(phase.to_string(), "/planning?ptab=phases&pplan=.wiki/a.md&pphase=A-01");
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
fn test_planning_search_file_type_toggles_flip_one_type_and_collapse_to_every_type() {
    let all = [MimeType::Markdown, MimeType::Pikchr, MimeType::Svg];
    let without_pikchr = toggled(None, &MimeType::Pikchr, &all);
    assert_eq!(without_pikchr, Some(vec![MimeType::Markdown, MimeType::Svg]));
    assert_eq!(toggled(Some(Vec::new()), &MimeType::Svg, &all), Some(vec![MimeType::Svg]));
    assert_eq!(toggled(without_pikchr, &MimeType::Pikchr, &all), None);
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
        file_types: Some(vec![MimeType::Pikchr]),
        ..SearchFilters::default()
    });
    assert_eq!(pikchr, assets);
    let none = hits(SearchFilters {
        file_types: Some(Vec::new()),
        ..SearchFilters::default()
    });
    assert!(none.is_empty());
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
fn test_repository_wiki_loads_every_plan_and_epic() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (files, documents) = markdown_under(&root, &root.join(".wiki"));
    let declared = |pattern: &str| {
        documents
            .iter()
            .filter(|content| content.lines().any(|line| line.trim() == pattern))
            .count()
    };
    let workspace = Workspace::default().replace(Selection { files, skipped: 0 });
    let planning = workspace.planning();
    let epics = planning.portfolio.plans.iter().filter(|plan| plan.kind == Kind::Epic).count();
    assert_eq!(planning.portfolio.plans.len(), declared("type: Plan"));
    assert_eq!(epics, declared("execution: coordination"));
    assert!(epics >= 5);
}
#[test]
fn test_sample_is_synthetic_bounded_wiki_data() {
    let files = sample::files();
    let prefix = format!("{}/.wiki/", PLANNING_FOLDER);
    // The SVG namespace is a name, not a link; data URLs carry no `://`.
    let linkless = |content: &str| !content.replace("http://www.w3.org/2000/svg", "").contains("://");
    assert!(files.iter().all(|file| file.path.starts_with(&prefix) && linkless(&file.content)));
    assert!(files.iter().map(|file| file.content.len()).sum::<usize>() < 64 * 1024);
}
#[test]
fn test_sample_wiki_assets_are_searchable() {
    let workspace = crate::sample::add_to(&Workspace::default()).unwrap();
    let planning = workspace.planning();
    let sensor = plan(&planning, "Sensor archive retention");
    let illustration = plan(&planning, "Illustration set");
    let has = |plan: &Plan, kind: &MimeType| plan.assets.iter().any(|asset| &asset.kind == kind);
    for kind in [
        &MimeType::Csv,
        &MimeType::Jpeg,
        &MimeType::Pdf,
        &MimeType::Pikchr,
        &MimeType::Png,
        &MimeType::Svg,
        &MimeType::Webp,
    ] {
        assert!(has(sensor, kind), "sensor archive missing {kind}");
        assert!(has(illustration, kind), "illustration set missing {kind}");
    }
    let corpus = Corpus::new(&workspace);
    let hits = search(
        &planning.portfolio,
        &corpus,
        "field-photo",
        SearchOptions::default(),
        &SearchFilters::default(),
    )
    .expect("search");
    assert!(hits
        .hits
        .iter()
        .any(|hit| hit.field == Field::Asset && hit.path.contains("field-photo.jpg")));
    let plates = search(
        &planning.portfolio,
        &corpus,
        "plate.jpg",
        SearchOptions::default(),
        &SearchFilters::default(),
    )
    .expect("search");
    assert!(plates.hits.iter().any(|hit| hit.field == Field::Asset && hit.path.contains("plate.jpg")));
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
fn test_wiki_colors_follow_queue_order_and_stay_neutral_for_one_wiki() {
    let single = sampled().planning();
    let only = single.portfolio.wikis();
    assert_eq!(
        only,
        [WikiKey {
            bucket: None,
            root: format!("{}/.wiki", PLANNING_FOLDER)
        }]
    );
    assert!(single.portfolio.plans.iter().all(|plan| plan.wiki_color(&only, WIKI_COLORS).is_none()));
    let both = crate::sample::add_to(&Workspace::default()).unwrap().planning();
    let roots = both.portfolio.wikis();
    let names = roots.iter().map(|key| key.root.clone()).collect::<BTreeSet<_>>();
    assert_eq!(
        names,
        BTreeSet::from(["acorn-sample/.wiki".to_string(), format!("acorn-sample/{}/.wiki", PLANNING_FOLDER)])
    );
    let first = queue(&both.portfolio).first().map(|row| row.plan.root.clone());
    assert_eq!(roots.first().map(|key| key.root.clone()), first);
    assert!(both
        .portfolio
        .plans
        .iter()
        .all(|plan| plan.wiki_color(&roots, WIKI_COLORS) == roots.iter().position(|key| key.root == plan.root)));
}
#[test]
fn test_wiki_hiding_drops_plans_and_recounts_the_summary() {
    let both = crate::sample::add_to(&Workspace::default()).unwrap().planning();
    let roots = both.portfolio.wikis();
    let first = roots.first().cloned().expect("sample has a first wiki");
    let second = roots.get(1).cloned().expect("sample has a second wiki");
    let hidden = BTreeSet::from([second]);
    let shown = both.without_wikis(&hidden);
    assert_eq!(shown.portfolio.wikis(), vec![first]);
    assert!(shown.portfolio.plans.len() < both.portfolio.plans.len());
    assert_eq!(shown.summary, PortfolioSummary::new(&shown.portfolio));
    assert_eq!(both.without_wikis(&BTreeSet::new()), both);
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
    for path in [
        "repo/.wiki/intake/samples.jsonl",
        "repo/.wiki/_assets/load.py",
        ".wiki/run.SH",
        ".wiki/page.html",
        ".wiki/fix.diff",
    ] {
        assert!(WorkspacePath::from(path).is_valid(), "{path}");
    }
    assert!(!WorkspacePath::from("repo/scripts/load.py").is_valid());
    assert!(!WorkspacePath::from(".wiki/bundle.zip").is_valid());
}
