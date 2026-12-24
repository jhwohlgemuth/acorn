#![allow(
    clippy::arithmetic_side_effects,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::std_instead_of_alloc,
    clippy::std_instead_of_core,
    clippy::unwrap_used
)]
use super::projection::{is_related, priority_index, project_source};
use super::*;
use crate::agent::FrontMatter;
use crate::bucket::Bucket;
use crate::infrastructure::Platform;
use crate::util::constants::app::{MAX_PLANNING_DOCUMENT_BYTES, MAX_PLANNING_FILES, MAX_PLANNING_TOTAL_BYTES};
use crate::validation::Validate;
use acorn_core::time::Hours;
use acorn_core::util::{MarkdownSupport, MimeType};
use acorn_core::{Diagnostic, Severity};
use alloc::collections::BTreeSet;
use pretty_assertions::assert_eq;
use std::fs;
use std::path::Path;

fn by_path<'a>(portfolio: &'a Portfolio, bucket: &str, path: &str) -> &'a Plan {
    portfolio
        .plans
        .iter()
        .find(|plan| plan.bucket.as_ref().map(|value| value.name.as_str()) == Some(bucket) && plan.path == path)
        .unwrap_or_else(|| panic!("missing plan {bucket}:{path}"))
}
fn code(value: DiagnosticCode) -> String {
    value.to_string()
}
fn codes(portfolio: &Portfolio, path: &str) -> Vec<String> {
    portfolio
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.path.as_deref() == Some(path))
        .map(|diagnostic| diagnostic.code.clone())
        .collect()
}
fn file(bucket: &str, path: &str, text: &str) -> WorkspaceFile {
    WorkspaceFile {
        bucket: Some(Bucket::from(bucket)),
        path: path.to_string(),
        size: text.len() as u64,
        text: Some(text.to_string()),
    }
}
fn fixture(case: &str) -> Vec<WorkspaceFile> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/planning").join(case);
    walk(&base, &base, case, "")
}
fn fixtures(cases: &[&str]) -> Vec<WorkspaceFile> {
    cases.iter().flat_map(|case| fixture(case)).collect()
}
fn id(bucket: &str, path: &str) -> Id {
    Id::new(Some(&Bucket::from(bucket)), ".wiki", path)
}
fn phase_ids(values: &[&str]) -> Vec<PhaseIdentifier> {
    values.iter().map(|value| value.parse().unwrap()).collect()
}
fn phase_statuses(plan: &Plan) -> Vec<(String, Status, bool)> {
    plan.phases
        .iter()
        .map(|phase| (phase.id.to_string(), phase.status, phase.status_declared))
        .collect()
}
fn phased(title: &str, status: &str, id: &str, phase: &str) -> String {
    format!("---\ntype: Plan\ntitle: {title}\nstatus: {status}\nexecution: phased\nphase_budget_hours: 5\n---\n\n# Execution phases\n\n## {id} — Work\n\n- Status: {phase}\n- Budget: 2 hours\n")
}
fn walk(base: &Path, directory: &Path, bucket: &str, prefix: &str) -> Vec<WorkspaceFile> {
    let mut entries: Vec<_> = fs::read_dir(directory).unwrap().map(|entry| entry.unwrap().path()).collect();
    entries.sort();
    entries
        .into_iter()
        .flat_map(|path| match path.is_dir() {
            | true => walk(base, &path, bucket, prefix),
            | false => {
                let relative = path.strip_prefix(base).unwrap().to_string_lossy().replace('\\', "/");
                let text = relative.ends_with(".md").then(|| fs::read_to_string(&path).unwrap());
                vec![WorkspaceFile {
                    bucket: Some(Bucket::from(bucket)),
                    path: format!("{prefix}{relative}"),
                    size: fs::metadata(&path).unwrap().len(),
                    text,
                }]
            }
        })
        .collect()
}

#[test]
fn test_analysis_scores_every_plan_in_plan_order() {
    let portfolio = Portfolio::new(&fixtures(&["project-with-wiki"]));
    let measured = portfolio.analysis().expect("small portfolio");
    assert_eq!(measured.metrics.len(), portfolio.plans.len());
    let alpha = portfolio
        .plans
        .iter()
        .position(|plan| plan.id.as_str().ends_with("alpha.md"))
        .expect("alpha plan");
    let linked = portfolio
        .edge_positions()
        .iter()
        .filter(|(source, target)| *source == alpha || *target == alpha)
        .count();
    assert!(linked > 0);
    assert!(measured.metrics.iter().all(|metric| (0.0..=1.0).contains(&metric.degree)));
    assert!(measured.metrics.get(alpha).is_some_and(|metric| metric.degree > 0.0));
}
#[test]
fn test_bom_and_crlf_are_normalized() {
    let text = "\u{feff}---\r\ntype: Plan\r\ntitle: Windows plan\r\nstatus: ready\r\n---\r\n\r\n# Execution phases\r\n\r\n## WIN-01 — Normalize\r\n\r\n- Status: blocked\r\n- Budget: 2 hours\r\n";
    let portfolio = Portfolio::new(&[file("crlf", ".wiki/win.md", text)]);
    let plan = by_path(&portfolio, "crlf", "win.md");
    assert_eq!(plan.title(), "Windows plan");
    assert_eq!(phase_statuses(plan), vec![("WIN-01".to_string(), Status::Blocked, true)]);
    assert_eq!(plan.phases[0].line, 9);
    assert_eq!(plan.estimate.hours, Hours::new(2.0).unwrap());
    assert!(!plan.search_text.contains('\r'));
}
#[test]
fn test_code_identifies_epics_and_rejects_malformed_or_phased_values() {
    let doc = |execution: &str, code: &str| {
        let status = if execution == "coordination" { "proposed" } else { "ready" };
        format!("---\ntype: Plan\ntitle: T\nstatus: {status}\nexecution: {execution}\ncode: {code}\n---\n\n# Outcome\n")
    };
    let portfolio = Portfolio::new(&[
        file("cd", ".wiki/epic.md", &doc("coordination", "E-PAI")),
        file("cd", ".wiki/bad.md", &doc("coordination", "PAI")),
        file(
            "cd",
            ".wiki/plan.md",
            &format!("{}\n## PLN-01 — Work\n\n- Status: ready\n", doc("phased", "E-PLN")),
        ),
    ]);
    assert_eq!(by_path(&portfolio, "cd", "epic.md").code(), Some("E-PAI".to_string()));
    assert_eq!(by_path(&portfolio, "cd", "bad.md").code(), None);
    assert_eq!(by_path(&portfolio, "cd", "plan.md").code(), Some("PLN".to_string()));
    let message = |path: &str| {
        portfolio
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.path.as_deref() == Some(path))
            .map(|diagnostic| diagnostic.message.clone())
            .collect::<Vec<_>>()
    };
    assert!(message(".wiki/epic.md").is_empty());
    assert!(message(".wiki/bad.md").iter().any(|text| text.contains("must be `E-`")));
    assert!(message(".wiki/plan.md").iter().any(|text| text.contains("is for Epics only")));
}
#[test]
fn test_coordination_epic_has_no_phases() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let epic = by_path(&portfolio, "project-with-wiki", "epic.md");
    assert_eq!(epic.kind, Kind::Epic);
    assert!(phase_statuses(epic).is_empty());
    assert_eq!(
        epic.estimate,
        Estimate {
            epics: 1,
            ..Estimate::default()
        }
    );
    assert_eq!(epic.phase_refs, phase_ids(&["EPC-01"]));
}
#[test]
fn test_deterministic_parse_ignores_input_order() {
    let files = fixtures(&["project-with-wiki", "standalone-wiki", "no-wiki-project", "mixed-collection", "malformed"]);
    let reversed: Vec<WorkspaceFile> = files.iter().rev().cloned().collect();
    let first = Portfolio::new(&files);
    assert_eq!(first, Portfolio::new(&files));
    assert_eq!(first, Portfolio::new(&reversed));
    assert_eq!(
        serde_json::to_string(&first).unwrap(),
        serde_json::to_string(&Portfolio::new(&reversed)).unwrap()
    );
}
#[test]
fn test_difficulty_aliases_and_assessment_values() {
    assert_eq!("easy".parse::<Difficulty>().unwrap(), Difficulty::Level(Level::Low));
    assert_eq!("HARD".parse::<Difficulty>().unwrap(), Difficulty::Level(Level::High));
    assert_eq!("medium".parse::<Impact>().unwrap(), Impact::from(Level::Medium));
    assert_eq!("High".parse::<Priority>().unwrap(), Priority::Level(Level::High));
    assert_eq!("mixed".parse::<Difficulty>().unwrap(), Difficulty::Mixed);
    assert_eq!("not-assessed".parse::<Impact>().unwrap(), Impact::NotAssessed);
    assert_eq!(serde_json::from_str::<Difficulty>("\"hard\"").unwrap(), Difficulty::Level(Level::High));
    assert_eq!(serde_json::to_string(&Priority::Level(Level::Low)).unwrap(), "\"low\"");
    assert_eq!(serde_json::to_string(&Difficulty::NotAssessed).unwrap(), "\"not-assessed\"");
    assert!("extreme".parse::<Difficulty>().is_err());
}
#[test]
fn test_document_too_large_is_skipped() {
    let large = WorkspaceFile {
        size: MAX_PLANNING_DOCUMENT_BYTES + 1,
        ..file("big", ".wiki/big.md", "---\ntype: Plan\ntitle: Big\n---\n")
    };
    let portfolio = Portfolio::new(&[large]);
    assert!(portfolio.plans.is_empty());
    assert_eq!(codes(&portfolio, ".wiki/big.md"), vec![code(DiagnosticCode::DocumentTooLarge)]);
}
#[test]
fn test_duplicate_phases_and_status_mismatch() {
    let portfolio = Portfolio::new(&fixture("malformed"));
    let plan = by_path(&portfolio, "malformed", "duplicate-phases.md");
    assert_eq!(plan.title(), "Untitled");
    assert_eq!(
        phase_statuses(plan),
        vec![
            ("DUP-01".to_string(), Status::Planned, false),
            ("DUP-01".to_string(), Status::Blocked, true)
        ]
    );
    assert_eq!(plan.frontmatter.status, Some(Status::InProgress));
    assert_eq!(plan.effective_status, Some(Status::Blocked));
    let mut found = codes(&portfolio, ".wiki/duplicate-phases.md");
    found.sort();
    assert_eq!(
        found,
        vec![
            code(DiagnosticCode::DuplicatePhase),
            code(DiagnosticCode::InvalidField),
            code(DiagnosticCode::MissingTitle),
            code(DiagnosticCode::StatusMismatch)
        ]
    );
}
#[test]
fn test_edge_positions_index_loaded_plans_and_skip_missing_ends() {
    let mut portfolio = Portfolio::new(&fixtures(&["project-with-wiki"]));
    let position = |id: &Id| portfolio.plans.iter().position(|plan| plan.id == *id);
    let expected: Vec<(usize, usize)> = portfolio
        .edges
        .iter()
        .filter_map(|edge| position(&edge.source).zip(position(&edge.target)))
        .collect();
    assert_eq!(portfolio.edge_positions(), expected);
    assert_eq!(expected.len(), portfolio.edges.iter().count());
    let removed = portfolio.plans.remove(0).id;
    let kept = portfolio
        .edges
        .iter()
        .filter(|edge| edge.source != removed && edge.target != removed)
        .count();
    assert_eq!(portfolio.edge_positions().len(), kept);
    assert!(kept < portfolio.edges.iter().count());
}
#[test]
fn test_edges_cover_every_kind_without_crossing_roots() {
    let portfolio = Portfolio::new(&fixtures(&["project-with-wiki", "mixed-collection", "standalone-wiki"]));
    let edges: Vec<(Id, Id, LinkKind)> = portfolio
        .edges
        .iter()
        .map(|edge| (edge.source.clone(), edge.target.clone(), edge.kind))
        .collect();
    let id = |path: &str| id("project-with-wiki", path);
    assert_eq!(
        edges,
        vec![
            (id("alpha.md"), id("beta/index.md"), LinkKind::Dependency),
            (id("alpha.md"), id("beta/index.md"), LinkKind::PhaseReference),
            (id("alpha.md"), id("gamma.md"), LinkKind::Reference),
            (id("beta/index.md"), id("alpha.md"), LinkKind::PhaseReference),
            (id("epic.md"), id("alpha.md"), LinkKind::EpicChild),
            (id("epic.md"), id("gamma.md"), LinkKind::EpicChild),
        ]
    );
}
#[test]
fn test_enums_reject_unknown_values() {
    assert!(serde_json::from_str::<Status>("\"done\"").is_err());
    assert!(serde_json::from_str::<Execution>("\"serial\"").is_err());
    assert!(serde_json::from_str::<Impact>("\"huge\"").is_err());
    assert!(serde_json::from_str::<Priority>("\"urgent\"").is_err());
}
#[test]
fn test_epic_children_follow_epic_links_only() {
    let portfolio = Portfolio::new(&fixtures(&["project-with-wiki"]));
    let id = |path: &str| id("project-with-wiki", path);
    let plan = |path: &str| portfolio.plans.iter().find(|plan| plan.id == id(path)).expect("fixture plan");
    let children = portfolio
        .epic_children(plan("epic.md"))
        .into_iter()
        .map(|child| child.id.clone())
        .collect::<Vec<_>>();
    assert_eq!(children, vec![id("alpha.md"), id("gamma.md")]);
    assert!(portfolio.epic_children(plan("alpha.md")).is_empty());
}
#[test]
fn test_epic_status_is_derived_from_children() {
    let epic = |status: &str, links: &str| {
        format!("---\ntype: Plan\ntitle: Epic\ncode: E-EP\nstatus: {status}\nexecution: coordination\n---\n\n# Child plans\n\n{links}\n")
    };
    let portfolio = Portfolio::new(&[
        file("ep", ".wiki/blocked.md", &phased("Blocked", "blocked", "BLK-01", "blocked")),
        file("ep", ".wiki/idea.md", &phased("Idea", "proposed", "IDE-01", "planned")),
        file("ep", ".wiki/ready.md", &phased("Ready", "ready", "RDY-01", "ready")),
        file(
            "ep",
            ".wiki/epic.md",
            &epic("planned", "- [Blocked](blocked.md)\n- [Idea](idea.md)\n- [Ready](ready.md)"),
        ),
        file("ep", ".wiki/proposal.md", &epic("proposed", "- [Idea](idea.md)")),
    ]);
    assert_eq!(by_path(&portfolio, "ep", "epic.md").effective_status, Some(Status::Ready));
    assert_eq!(codes(&portfolio, ".wiki/epic.md"), vec![code(DiagnosticCode::StatusMismatch)]);
    assert_eq!(by_path(&portfolio, "ep", "proposal.md").effective_status, Some(Status::Proposed));
    assert!(codes(&portfolio, ".wiki/proposal.md").is_empty());
}
#[test]
fn test_estimates_prefer_remaining_then_budget_then_default() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let alpha = by_path(&portfolio, "project-with-wiki", "alpha.md");
    let phases: Vec<(Option<Hours>, Option<Hours>)> = alpha.phases.iter().map(|phase| (phase.remaining, phase.budget)).collect();
    assert_eq!(phases, vec![(Hours::new(2.0), Hours::new(5.0)), (None, Hours::new(4.0))]);
    assert_eq!(
        alpha.estimate,
        Estimate {
            estimated: 2,
            hours: Hours::new(6.0).unwrap(),
            ..Estimate::default()
        }
    );
    let beta = by_path(&portfolio, "project-with-wiki", "beta/index.md");
    assert_eq!(
        beta.estimate,
        Estimate {
            estimated: 2,
            hours: Hours::new(6.5).unwrap(),
            ..Estimate::default()
        }
    );
    let gamma = by_path(&portfolio, "project-with-wiki", "gamma.md");
    assert_eq!(
        gamma.estimate,
        Estimate {
            unknown: 2,
            ..Estimate::default()
        }
    );
}
#[test]
fn test_fenced_examples_are_ignored() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let alpha = by_path(&portfolio, "project-with-wiki", "alpha.md");
    assert_eq!(
        phase_statuses(alpha),
        vec![
            ("ALP-01".to_string(), Status::InProgress, true),
            ("ALP-02".to_string(), Status::Planned, true)
        ]
    );
    assert!(!alpha.phase_refs.contains(&"ALP-99".parse().unwrap()));
    assert!(alpha.links.iter().all(|link| link.text != "Fenced link"));
    assert_eq!(alpha.phases[0].refs, phase_ids(&["BET-02"]));
    assert_eq!(alpha.platforms, vec![Platform::Darwin]);
}
#[test]
fn test_folder_plan_documents_and_assets() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let beta = by_path(&portfolio, "project-with-wiki", "beta/index.md");
    assert_eq!(beta.documents, vec!["beta/notes.md".to_string()]);
    assert_eq!(
        beta.assets,
        vec![
            Asset {
                kind: MimeType::Pdf,
                path: "beta/_assets/brief.pdf".to_string()
            },
            Asset {
                kind: MimeType::Pikchr,
                path: "beta/_assets/diagram.pikchr".to_string()
            },
            Asset {
                kind: MimeType::Svg,
                path: "beta/_assets/flow.svg".to_string()
            },
        ]
    );
    assert_eq!(beta.frontmatter.package, Some(vec!["acorn-web".to_string(), "acorn-desktop".to_string()]));
    assert_eq!(beta.platforms, vec![Platform::Linux, Platform::Win32]);
    assert_eq!(
        beta.frontmatter.tags,
        Some(vec!["browser".to_string(), "os:linux".to_string(), "Windows".to_string()])
    );
    assert!(beta.search_text.contains("adjacent markdown document owned by the beta folder plan"));
    assert!(beta.search_text.contains("beta/_assets/diagram.pikchr"));
    let targets: Vec<LinkTarget> = beta.links.iter().map(|link| link.target.clone()).collect();
    assert_eq!(
        targets,
        vec![
            LinkTarget::Document {
                path: "beta/notes.md".to_string()
            },
            LinkTarget::Asset {
                path: "beta/_assets/flow.svg".to_string()
            },
            LinkTarget::Asset {
                path: "beta/_assets/brief.pdf".to_string()
            },
            LinkTarget::Asset {
                path: "beta/_assets/diagram.pikchr".to_string()
            },
        ]
    );
    assert!(portfolio.plans.iter().all(|plan| plan.path != "beta/notes.md"));
}
#[test]
fn test_frontmatter_round_trip_and_unknown_fields() {
    let value = FrontMatter::init()
        .difficulty(Difficulty::Mixed)
        .execution(Execution::Phased)
        .phase_budget(Hours::new(5.0).unwrap())
        .status(Status::WaitingOnValidation)
        .tags(vec!["os:macos".to_string()])
        .title("Round trip".to_string())
        .r#type("Plan".to_string())
        .build();
    let yaml = value.to_front_matter().unwrap();
    assert!(yaml.contains("type: Plan"));
    assert!(yaml.contains("status: waiting-on-validation"));
    assert!(yaml.contains("phase_budget_hours: 5"));
    assert_eq!(FrontMatter::from_front_matter(&yaml).unwrap(), value);
    let other = FrontMatter::from_front_matter("title: x\nowner: y\n").unwrap();
    assert_eq!(other.title.as_deref(), Some("x"));
    assert_eq!(other.extra.get("owner").and_then(serde_json::Value::as_str), Some("y"));
    assert!(FrontMatter::from_front_matter("status: done\n").is_err());
}
#[test]
fn test_input_limit_is_reported() {
    let files: Vec<WorkspaceFile> = (0..=MAX_PLANNING_FILES)
        .map(|index| file("many", &format!("data/{index:05}.json"), "{}"))
        .collect();
    let portfolio = Portfolio::new(&files);
    let limits: Vec<&Diagnostic> = portfolio
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == code(DiagnosticCode::InputLimit))
        .collect();
    assert_eq!(limits.len(), 1);
    assert_eq!(limits[0].path, Some(format!("data/{MAX_PLANNING_FILES:05}.json")));
    let bytes = WorkspaceFile {
        size: MAX_PLANNING_TOTAL_BYTES + 1,
        ..file("huge", "data/huge.json", "{}")
    };
    assert_eq!(codes(&Portfolio::new(&[bytes]), "data/huge.json"), vec![code(DiagnosticCode::InputLimit)]);
}
#[test]
fn test_invalid_paths_are_rejected() {
    assert_eq!(normalize_path("a\\b/./c.md"), Some("a/b/c.md".to_string()));
    assert_eq!(normalize_path("../outside.md"), None);
    assert_eq!(normalize_path("/etc/passwd"), None);
    assert_eq!(normalize_path("C:/wiki/plan.md"), None);
    assert_eq!(normalize_path(""), None);
    let portfolio = Portfolio::new(&[file("bad", ".wiki/../escape.md", "---\ntitle: Escape\n---\n")]);
    assert!(portfolio.plans.is_empty());
    assert_eq!(codes(&portfolio, ".wiki/../escape.md"), vec![code(DiagnosticCode::InvalidPath)]);
}
#[test]
fn test_is_valid_date() {
    assert!(FrontMatter::is_valid_date("2026-12-10"));
    assert!(FrontMatter::is_valid_date("2026-12-10T08:30:00Z"));
    assert!(FrontMatter::is_valid_date("2026-12-10T08:30:00-05:00"));
    assert!(!FrontMatter::is_valid_date("2026-13-45"));
    assert!(!FrontMatter::is_valid_date("2026-02-30"));
    assert!(!FrontMatter::is_valid_date("2026-12-10T08:30:00"));
    assert!(!FrontMatter::is_valid_date("December 10"));
}
#[test]
fn test_link_targets_are_bounded() {
    let portfolio = Portfolio::new(&fixtures(&["malformed", "standalone-wiki"]));
    let links = by_path(&portfolio, "malformed", "links.md");
    let targets: Vec<LinkTarget> = links.links.iter().map(|link| link.target.clone()).collect();
    assert_eq!(
        targets,
        vec![
            LinkTarget::Unsafe,
            LinkTarget::Unresolved,
            LinkTarget::Project {
                path: "README.md".to_string()
            },
            LinkTarget::External {
                url: "mailto:someone@example.com".to_string()
            },
            LinkTarget::Unresolved,
        ]
    );
    let mut found = codes(&portfolio, ".wiki/links.md");
    found.sort();
    assert_eq!(
        found,
        vec![
            code(DiagnosticCode::MissingAsset),
            code(DiagnosticCode::UnresolvedLink),
            code(DiagnosticCode::UnsafeLink)
        ]
    );
    let solo = by_path(&portfolio, "standalone-wiki", "solo.md");
    assert_eq!(solo.links[0].target, LinkTarget::Unsafe);
}
#[test]
fn test_links_to_epics_use_epic_target() {
    let epic = "---\ntype: Plan\ntitle: Coordination\nexecution: coordination\n---\n\n# Children\n\n- [Child](child.md)\n";
    let child = "---\ntype: Plan\ntitle: Child\n---\n\n# Execution phases\n\n## CHD-01 — Work\n\nCoordinated by [the Epic](epic.md#scope).\n";
    let portfolio = Portfolio::new(&[file("links", ".wiki/epic.md", epic), file("links", ".wiki/child.md", child)]);
    let plan = by_path(&portfolio, "links", "child.md");
    assert_eq!(
        plan.links[0].target,
        LinkTarget::Epic {
            id: id("links", "epic.md"),
            anchor: Some("scope".to_string())
        }
    );
    let edges: Vec<(Id, Id, LinkKind)> = portfolio
        .edges
        .iter()
        .map(|edge| (edge.source.clone(), edge.target.clone(), edge.kind))
        .collect();
    assert_eq!(
        edges,
        vec![
            (id("links", "child.md"), id("links", "epic.md"), LinkKind::Reference),
            (id("links", "epic.md"), id("links", "child.md"), LinkKind::EpicChild),
        ]
    );
}
#[test]
fn test_list_phases_under_phase_heading() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let gamma = by_path(&portfolio, "project-with-wiki", "gamma.md");
    assert_eq!(gamma.kind, Kind::Plan);
    assert_eq!(
        phase_statuses(gamma),
        vec![
            ("Phase 1".to_string(), Status::Ready, true),
            ("Phase 2".to_string(), Status::Ready, false)
        ]
    );
    let titles: Vec<&str> = gamma.phases.iter().map(|phase| phase.title.as_str()).collect();
    assert_eq!(titles, vec!["Qualify the legacy syntax", "Document the fallback"]);
    assert_eq!(gamma.platforms, vec![Platform::FreeBsd]);
    assert_eq!(gamma.frontmatter.difficulty, Some(Difficulty::Mixed));
}
#[test]
fn test_malformed_frontmatter_diagnostics() {
    let portfolio = Portfolio::new(&fixture("malformed"));
    assert!(portfolio
        .plans
        .iter()
        .all(|plan| plan.path != "bad-yaml.md" && plan.path != "no-frontmatter.md"));
    assert_eq!(codes(&portfolio, ".wiki/bad-yaml.md"), vec![code(DiagnosticCode::InvalidYaml)]);
    let plan = by_path(&portfolio, "malformed", "unknown-field.md");
    assert_eq!(plan.frontmatter.status, None);
    assert_eq!(plan.frontmatter.difficulty, None);
    assert_eq!(plan.frontmatter.impact, Some(Impact::Level(Level::High)));
    assert_eq!(plan.frontmatter.phase_budget, None);
    assert_eq!(plan.frontmatter.tags, None);
    assert_eq!(plan.frontmatter.created, None);
    let diagnostics: Vec<(String, Severity, Option<usize>)> = portfolio
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.path.as_deref() == Some(".wiki/unknown-field.md"))
        .map(|diagnostic| (diagnostic.code.clone(), diagnostic.severity, diagnostic.line))
        .collect();
    assert_eq!(
        diagnostics,
        vec![
            (code(DiagnosticCode::UnknownField), Severity::Warning, Some(4)),
            (code(DiagnosticCode::InvalidField), Severity::Error, Some(5)),
            (code(DiagnosticCode::InvalidField), Severity::Error, Some(6)),
            (code(DiagnosticCode::InvalidField), Severity::Error, Some(8)),
            (code(DiagnosticCode::InvalidField), Severity::Error, Some(9)),
            (code(DiagnosticCode::InvalidField), Severity::Error, Some(10)),
        ]
    );
}
#[test]
fn test_mixed_collection_source_modes() {
    let portfolio = Portfolio::new(&fixture("mixed-collection"));
    let sources: Vec<(String, SourceMode, Option<String>)> = portfolio
        .sources
        .iter()
        .map(|source| (source.project.clone(), source.mode, source.wiki.clone()))
        .collect();
    assert_eq!(
        sources,
        vec![
            (
                "alpha-project".to_string(),
                SourceMode::ProjectWithWiki,
                Some("alpha-project/.wiki".to_string())
            ),
            ("beta-research".to_string(), SourceMode::ProjectWithoutWiki, None),
            (
                "planning-only".to_string(),
                SourceMode::StandaloneWiki,
                Some("planning-only/.wiki".to_string())
            ),
        ]
    );
    let titles: Vec<&str> = portfolio.plans.iter().map(Plan::title).collect();
    assert_eq!(titles, vec!["Alpha project plan", "Planning-only plan"]);
    assert!(portfolio.edges.is_empty());
}
#[test]
fn test_phase_identifier_standard() {
    let parsed: Vec<String> = ["PWB-10A", "PWB-01", "phase 2", "PHASE\t7", " 4 "]
        .iter()
        .map(|value| value.parse::<PhaseIdentifier>().unwrap().to_string())
        .collect();
    assert_eq!(parsed, vec!["PWB-10A", "PWB-01", "Phase 2", "Phase 7", "4"]);
    let rejected = ["", "pwb-10", "PWB-", "PWB-10a", "PWB-10AB", "Phase", "Phase two", "PWB-10 extra"];
    assert!(rejected.iter().all(|value| value.parse::<PhaseIdentifier>().is_err()));
    let round_trip: PhaseIdentifier = serde_json::from_str("\"Phase 3\"").unwrap();
    assert_eq!(serde_json::to_string(&round_trip).unwrap(), "\"Phase 3\"");
    assert!(serde_json::from_str::<PhaseIdentifier>("\"step 3\"").is_err());
    let schema = serde_json::to_value(schemars::schema_for!(PhaseIdentifier)).unwrap();
    assert_eq!(schema["pattern"], crate::util::constants::app::PHASE_IDENTIFIER_PATTERN);
}
#[test]
fn test_phase_ids_accept_suffixes_and_legacy_forms() {
    let text = "---\ntype: Plan\ntitle: Suffixes\nexecution: phased\n---\n\n# Execution phases\n\n## PWB-10 — Base\n\nSee PWB-10A and PWB-10B, not UTF-8a.\n\n## PWB-10A — Consolidate\n\n## PWB-10B: Rules\n\n## Phase 3 - Legacy\n\n## 4. Numbered\n\n## Not a phase\n\n## ABC-1abc lowercase tail\n";
    let portfolio = Portfolio::new(&[file("ids", ".wiki/ids.md", text)]);
    let plan = by_path(&portfolio, "ids", "ids.md");
    let phases: Vec<(&str, &str)> = plan.phases.iter().map(|phase| (phase.id.as_str(), phase.title.as_str())).collect();
    assert_eq!(
        phases,
        vec![
            ("PWB-10", "Base"),
            ("PWB-10A", "Consolidate"),
            ("PWB-10B", "Rules"),
            ("Phase 3", "Legacy"),
            ("4", "Numbered")
        ]
    );
    assert_eq!(plan.phases[0].refs, phase_ids(&["PWB-10A", "PWB-10B"]));
}
#[test]
fn test_plan_and_phase_validate() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    assert!(portfolio.plans.iter().all(|plan| plan.validate().is_ok()));
    let alpha = by_path(&portfolio, "project-with-wiki", "alpha.md");
    let invalid = Phase {
        line: 0,
        ..alpha.phases[0].clone()
    };
    let issues = invalid.validate().unwrap_err();
    assert_eq!(issues.iter().map(|issue| issue.path.as_str()).collect::<Vec<_>>(), vec!["line"]);
    let plan = Plan {
        phases: vec![invalid],
        ..alpha.clone()
    };
    assert!(plan.validate().is_err());
}
#[test]
fn test_plan_id_includes_bucket_and_root() {
    let repo = Bucket::from("repo");
    assert_eq!(
        Id::new(Some(&repo), "project/.wiki", "beta/index.md").as_str(),
        "repo:project/.wiki/beta/index.md"
    );
    assert_ne!(id("one", "plan.md"), id("two", "plan.md"));
    assert_eq!(Id::new(None, ".wiki", "plan.md").to_string(), ".wiki/plan.md");
}
#[test]
fn test_planning_status_labels() {
    assert_eq!(Status::from_label("In Progress"), Some(Status::InProgress));
    assert_eq!(Status::from_label("waiting on validation"), Some(Status::WaitingOnValidation));
    assert_eq!(Status::from_label("blocked by PWB-04"), Some(Status::Blocked));
    assert_eq!(Status::from_label("done"), None);
    assert_eq!(Status::from_label("proposed"), Some(Status::Proposed));
    assert_eq!(
        Status::derive([Status::Planned, Status::WaitingOnValidation, Status::Blocked]),
        Some(Status::Blocked)
    );
    assert_eq!(Status::derive([Status::Proposed]), None);
    assert_eq!(serde_json::to_string(&Status::InProgress).unwrap(), "\"in-progress\"");
}
#[test]
fn test_platform_tags() {
    assert_eq!(Platform::try_from("os:macos"), Ok(Platform::Darwin));
    assert_eq!(Platform::try_from("Darwin"), Ok(Platform::Darwin));
    assert_eq!(Platform::try_from("platform:rhel"), Ok(Platform::RedHat));
    assert_eq!(Platform::try_from("free_bsd"), Ok(Platform::FreeBsd));
    assert_eq!(Platform::try_from("windows"), Ok(Platform::Win32));
    assert!(Platform::try_from("browser").is_err());
    assert_eq!(Platform::RedHat.tag(), "os:redhat");
    assert_eq!(Platform::Ipados.to_string(), "iPadOS");
    assert_eq!(serde_json::to_string(&Platform::Win32).unwrap(), "\"win32\"");
}
#[test]
fn test_priority_fallback_order() {
    let portfolio = Portfolio::new(&fixture("malformed"));
    let ranked: Vec<(Id, usize, PrioritySource)> = portfolio
        .ranking
        .iter()
        .map(|ranked| (ranked.plan.clone(), ranked.rank, ranked.source))
        .collect();
    let id = |path: &str| id("malformed", path);
    assert_eq!(
        ranked,
        vec![
            (id("duplicate-phases.md"), 1, PrioritySource::Fallback),
            (id("unknown-field.md"), 2, PrioritySource::Fallback),
            (id("links.md"), 3, PrioritySource::Fallback),
        ]
    );
    assert_eq!(codes(&portfolio, ".wiki/index.md"), vec![code(DiagnosticCode::PriorityFallback)]);
}
#[test]
fn test_priority_fallback_ranks_unset_priority_as_medium() {
    let epic = |title: &str, priority: &str| {
        format!("---\ntype: Plan\ntitle: {title}\nstatus: planned\nexecution: coordination\n{priority}---\n\n# Outcome\n")
    };
    let portfolio = Portfolio::new(&[
        file("fb", ".wiki/a-low.md", &epic("A low", "priority: low\n")),
        file("fb", ".wiki/b-unset.md", &epic("B unset", "")),
        file("fb", ".wiki/c-high.md", &epic("C high", "priority: high\n")),
    ]);
    let ranked = portfolio.ranking.iter().map(|ranked| ranked.plan.clone()).collect::<Vec<_>>();
    assert_eq!(ranked, vec![id("fb", "c-high.md"), id("fb", "b-unset.md"), id("fb", "a-low.md")]);
}
#[test]
fn test_priority_index_order() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let ranked: Vec<(Id, usize, PrioritySource)> = portfolio
        .ranking
        .iter()
        .map(|ranked| (ranked.plan.clone(), ranked.rank, ranked.source))
        .collect();
    let id = |path: &str| id("project-with-wiki", path);
    assert_eq!(
        ranked,
        vec![
            (id("beta/index.md"), 1, PrioritySource::Index),
            (id("alpha.md"), 2, PrioritySource::Index),
            (id("gamma.md"), 3, PrioritySource::Index),
            (id("epic.md"), 4, PrioritySource::Fallback),
        ]
    );
    assert_eq!(
        priority_index(
            "| Order | Plan |\n| --- | --- |\n| 2 | [B](./b.md#x) |\n| x | [Skip](skip.md) |\n| 1 | [A](a/index.md) |\n\n| 3 | [After](c.md) |"
        ),
        vec![(1, "a/index.md".to_string()), (2, "b.md".to_string())]
    );
    let unresolved = Portfolio::new(&[file(
        "idx",
        ".wiki/index.md",
        "| Order | Plan |\n| --- | --- |\n| 1 | [Gone](gone.md) |\n",
    )]);
    assert_eq!(codes(&unresolved, ".wiki/index.md"), vec![code(DiagnosticCode::UnresolvedPriority)]);
}
#[test]
fn test_project_association_is_local() {
    let portfolio = Portfolio::new(&fixtures(&[
        "project-with-wiki",
        "no-wiki-project",
        "mixed-collection",
        "standalone-wiki",
    ]));
    let alpha = by_path(&portfolio, "project-with-wiki", "alpha.md");
    let project_plan = by_path(&portfolio, "mixed-collection", "plan.md");
    let standalone = by_path(&portfolio, "standalone-wiki", "solo.md");
    let sources = &portfolio.sources;
    let bucket = |name: &str| Some(Bucket::from(name));
    assert!(is_related(
        alpha,
        sources,
        bucket("project-with-wiki").as_ref(),
        "activities/sample-activity.json"
    ));
    assert!(!is_related(
        alpha,
        sources,
        bucket("no-wiki-project").as_ref(),
        "activities/other-activity.json"
    ));
    assert!(!is_related(alpha, sources, bucket("project-with-wiki").as_ref(), ".wiki/alpha.md"));
    assert!(is_related(
        project_plan,
        sources,
        bucket("mixed-collection").as_ref(),
        "alpha-project/data/a.json"
    ));
    assert!(!is_related(
        project_plan,
        sources,
        bucket("mixed-collection").as_ref(),
        "beta-research/data/b.json"
    ));
    assert!(!is_related(
        standalone,
        sources,
        bucket("no-wiki-project").as_ref(),
        "activities/other-activity.json"
    ));
    assert!(!is_related(
        standalone,
        sources,
        bucket("standalone-wiki").as_ref(),
        "activities/other-activity.json"
    ));
    assert_eq!(
        project_source(sources, bucket("mixed-collection").as_ref(), "planning-only/notes.json"),
        None
    );
    assert_eq!(project_plan.root, "alpha-project/.wiki");
}
#[test]
fn test_repository_wiki_parses() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.wiki");
    let files = walk(&base, &base, "acorn", ".wiki/");
    let declared: BTreeSet<String> = files
        .iter()
        .filter(|file| {
            file.text
                .as_deref()
                .is_some_and(|text| text.starts_with("---") && text.replace("\r\n", "\n").contains("\ntype: Plan\n"))
        })
        .map(|file| file.path.trim_start_matches(".wiki/").to_string())
        .collect();
    let portfolio = Portfolio::new(&files);
    let invalid: Vec<&Diagnostic> = portfolio
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == code(DiagnosticCode::InvalidYaml))
        .collect();
    assert!(invalid.is_empty(), "{invalid:#?}");
    assert_eq!(portfolio.plans.iter().map(|plan| plan.path.clone()).collect::<BTreeSet<_>>(), declared);
    assert!(portfolio.ranking.iter().take(3).all(|ranked| ranked.source == PrioritySource::Index));
    assert_eq!(portfolio.sources.len(), 1);
}
#[test]
fn test_proposed_plans_are_inert() {
    let index = "# Portfolio\n\n| Order | Plan |\n| --- | --- |\n| 1 | [Idea](idea.md) |\n| 2 | [Work](work.md) |\n";
    let portfolio = Portfolio::new(&[
        file("pr", ".wiki/index.md", index),
        file("pr", ".wiki/idea.md", &phased("Idea", "proposed", "IDE-01", "planned")),
        file("pr", ".wiki/early.md", &phased("Early", "proposed", "EAR-01", "ready")),
        file(
            "pr",
            ".wiki/empty.md",
            "---\ntype: Plan\ntitle: Empty\nstatus: proposed\nexecution: phased\n---\n\n# Goal\n",
        ),
        file("pr", ".wiki/odd.md", &phased("Odd", "planned", "ODD-01", "proposed")),
        file("pr", ".wiki/work.md", &phased("Work", "ready", "WRK-01", "ready")),
    ]);
    let idea = by_path(&portfolio, "pr", "idea.md");
    assert!(idea.is_proposed() && !idea.is_executable());
    assert_eq!(
        (idea.kind, idea.effective_status, idea.estimate),
        (Kind::Plan, Some(Status::Proposed), Estimate::default())
    );
    assert_eq!(by_path(&portfolio, "pr", "empty.md").kind, Kind::Plan);
    assert_eq!(codes(&portfolio, ".wiki/early.md"), vec![code(DiagnosticCode::StatusMismatch)]);
    assert_eq!(
        phase_statuses(by_path(&portfolio, "pr", "odd.md")),
        vec![("ODD-01".to_string(), Status::Planned, false)]
    );
    assert_eq!(codes(&portfolio, ".wiki/odd.md"), vec![code(DiagnosticCode::InvalidField)]);
    let ranked: Vec<(String, PrioritySource)> = portfolio.ranking.iter().map(|ranked| (ranked.plan.to_string(), ranked.source)).collect();
    assert_eq!(ranked[0], ("pr:.wiki/work.md".to_string(), PrioritySource::Index));
    assert_eq!(ranked[2], ("pr:.wiki/idea.md".to_string(), PrioritySource::Proposed));
    assert_eq!(ranked.iter().filter(|(_, source)| *source == PrioritySource::Proposed).count(), 3);
    let totals = PortfolioSummary::new(&portfolio);
    assert_eq!((totals.plans, totals.proposed, totals.epics), (2, 3, 0));
    assert!(totals.phases.iter().all(|count| count.status != Status::Proposed));
    assert_eq!(totals.phases.iter().map(|count| count.count).sum::<usize>(), 2);
}
#[test]
fn test_snapshot_projection() {
    let portfolio = Portfolio::new(&fixtures(&[
        "project-with-wiki",
        "standalone-wiki",
        "no-wiki-project",
        "mixed-collection",
        "malformed",
    ]));
    let compact = serde_json::json!({
        "diagnostics": portfolio.diagnostics.iter().map(|diagnostic| format!("{} {}:{} {:?} {}", diagnostic.severity, diagnostic.source.as_deref().unwrap_or_default(), diagnostic.path.as_deref().unwrap_or_default(), diagnostic.line, diagnostic.code)).collect::<Vec<_>>(),
        "edges": portfolio.edges,
        "plans": portfolio.plans.iter().map(|plan| serde_json::json!({
            "effective_status": plan.effective_status,
            "estimate": plan.estimate,
            "id": plan.id,
            "kind": plan.kind,
            "phases": phase_statuses(plan),
        })).collect::<Vec<_>>(),
        "ranking": portfolio.ranking,
        "sources": portfolio.sources,
        "summary": PortfolioSummary::new(&portfolio),
    });
    insta::assert_json_snapshot!(compact);
}
#[test]
fn test_source_mode_serialization() {
    assert_eq!(serde_json::to_string(&SourceMode::ProjectWithWiki).unwrap(), "\"project-with-wiki\"");
    assert_eq!(serde_json::to_string(&SourceMode::StandaloneWiki).unwrap(), "\"standalone-wiki\"");
    assert_eq!(
        serde_json::to_string(&SourceMode::ProjectWithoutWiki).unwrap(),
        "\"project-without-wiki\""
    );
    let source = Source {
        bucket: Some(Bucket::from("b")),
        mode: SourceMode::StandaloneWiki,
        project: String::new(),
        wiki: Some(".wiki".to_string()),
    };
    assert_eq!(serde_json::from_str::<Source>(&serde_json::to_string(&source).unwrap()).unwrap(), source);
    assert!(serde_json::from_str::<Source>("{\"bucket\":{\"name\":\"b\"},\"mode\":\"standalone-wiki\",\"project\":\"\",\"extra\":1}").is_err());
}
#[test]
fn test_standalone_and_no_wiki_modes() {
    let portfolio = Portfolio::new(&fixtures(&["project-with-wiki", "standalone-wiki", "no-wiki-project"]));
    let sources: Vec<(String, String, SourceMode)> = portfolio
        .sources
        .iter()
        .map(|source| {
            (
                source.bucket.clone().map(|bucket| bucket.name).unwrap_or_default(),
                source.project.clone(),
                source.mode,
            )
        })
        .collect();
    assert_eq!(
        sources,
        vec![
            ("no-wiki-project".to_string(), String::new(), SourceMode::ProjectWithoutWiki),
            ("project-with-wiki".to_string(), String::new(), SourceMode::ProjectWithWiki),
            ("standalone-wiki".to_string(), String::new(), SourceMode::StandaloneWiki),
        ]
    );
    assert!(portfolio.plans.iter().all(|plan| plan.bucket != Some(Bucket::from("no-wiki-project"))));
}
#[test]
fn test_summary_counts() {
    let portfolio = Portfolio::new(&fixture("project-with-wiki"));
    let totals = PortfolioSummary::new(&portfolio);
    assert_eq!((totals.plans, totals.epics), (3, 1));
    let phases: Vec<(Status, usize)> = totals.phases.iter().map(|count| (count.status, count.count)).collect();
    assert_eq!(
        phases,
        vec![
            (Status::Planned, 1),
            (Status::Ready, 3),
            (Status::InProgress, 1),
            (Status::WaitingOnValidation, 0),
            (Status::Blocked, 1),
        ]
    );
    assert_eq!(
        totals.estimate,
        Estimate {
            epics: 1,
            estimated: 4,
            hours: Hours::new(12.5).unwrap(),
            unknown: 2
        }
    );
    let warnings: Vec<String> = portfolio
        .diagnostics
        .iter()
        .map(|diagnostic| format!("{:?} {}", diagnostic.path, diagnostic.message))
        .collect();
    assert_eq!((totals.errors, totals.warnings), (0, 0), "{warnings:?}");
}
#[test]
fn test_viewable_assets() {
    assert!(MimeType::from("_assets/flow.SVG").is_viewable_asset());
    assert!(MimeType::from("brief.pdf").is_viewable_asset());
    assert!(MimeType::from("diagram.pikchr").is_viewable_asset());
    assert!(!MimeType::from("notes.md").is_viewable_asset());
    assert!(!MimeType::from("Makefile").is_viewable_asset());
}
#[test]
fn test_wiki_key_label_prefixes_the_bucket() {
    let local = WikiKey {
        bucket: None,
        root: ".wiki".into(),
    };
    let bucketed = WikiKey {
        bucket: Some("lab".into()),
        root: "project/.wiki".into(),
    };
    assert_eq!(local.label(), ".wiki");
    assert_eq!(bucketed.label(), "lab: project/.wiki");
}
#[test]
fn test_wiki_removal_keeps_only_shown_wikis() {
    let portfolio = Portfolio::new(&fixtures(&["project-with-wiki", "standalone-wiki"]));
    let wikis = portfolio.wikis();
    assert!(wikis.len() >= 2, "fixtures must load two wikis: {wikis:?}");
    let hidden = wikis.iter().skip(1).cloned().collect::<BTreeSet<_>>();
    let shown = portfolio.without_wikis(&hidden);
    assert_eq!(shown.wikis(), vec![wikis[0].clone()]);
    assert!(shown.plans.iter().all(|plan| plan.wiki_key() == wikis[0]));
    assert!(shown.ranking.iter().all(|rank| shown.plans.iter().any(|plan| plan.id == rank.plan)));
    assert!(shown.edges.iter().all(|edge| shown.plans.iter().any(|plan| plan.id == edge.source)));
    assert_eq!(portfolio.without_wikis(&BTreeSet::new()), portfolio);
}
#[test]
fn test_wiki_root_requires_exact_component() {
    assert_eq!(wiki_root(".wiki/plan.md"), Some(".wiki".to_string()));
    assert_eq!(wiki_root("project/.wiki/beta/index.md"), Some("project/.wiki".to_string()));
    assert_eq!(wiki_root("project/.wiki/nested/.wiki/plan.md"), Some("project/.wiki".to_string()));
    assert_eq!(wiki_root("project/.wiki-backup/plan.md"), None);
    assert_eq!(wiki_root("project/wiki/plan.md"), None);
    assert_eq!(wiki_root("project/.WIKI/plan.md"), None);
    assert_eq!(wiki_root("project/.wiki"), None);
}
#[test]
fn test_single_file_plan_owns_its_saved_drawings() {
    let plan = "---\ntype: Plan\ntitle: One\n---\n";
    let files = [
        file("p", ".wiki/a/one.md", plan),
        file("p", ".wiki/a/one-more.md", plan),
        file("p", ".wiki/_assets/diagrams/a/one/flow-1.svg", "<svg/>"),
        file("p", ".wiki/_assets/shared.svg", "<svg/>"),
    ];
    let portfolio = Portfolio::new(&files);
    let owned = |path: &str| {
        by_path(&portfolio, "p", path)
            .assets
            .iter()
            .map(|asset| asset.path.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(owned("a/one.md"), ["_assets/diagrams/a/one/flow-1.svg"]);
    assert!(owned("a/one-more.md").is_empty());
}
#[test]
fn test_wiki_text_assets_resolve_as_assets_and_reject_missing_files() {
    let mut files = fixture("project-with-wiki");
    let source = files.iter_mut().find(|entry| entry.path.ends_with("beta/index.md")).unwrap();
    let content = source.text.as_mut().unwrap();
    content.push_str("\n[Rows](_assets/rows.CSV) [Absent](_assets/absent.py)\n");
    source.size = content.len() as u64;
    files.push(file("project-with-wiki", ".wiki/beta/_assets/rows.CSV", "a,b\n1,2\n"));
    let portfolio = Portfolio::new(&files);
    let beta = by_path(&portfolio, "project-with-wiki", "beta/index.md");
    assert!(MimeType::from("rows.CSV").is_text_asset());
    assert!(!MimeType::from("rows.md").is_text_asset());
    assert!(beta.assets.iter().any(|asset| asset.path == "beta/_assets/rows.CSV"));
    assert!(beta
        .links
        .iter()
        .any(|link| matches!(&link.target, LinkTarget::Asset { path } if path == "beta/_assets/rows.CSV")));
    assert!(beta
        .links
        .iter()
        .any(|link| link.href == "_assets/absent.py" && matches!(link.target, LinkTarget::Unresolved)));
    assert!(codes(&portfolio, ".wiki/beta/index.md").contains(&code(DiagnosticCode::MissingAsset)));
}
