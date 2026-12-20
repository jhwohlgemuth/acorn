//! Deterministic read models over parsed planning values.
use super::path::{normalize_path, wiki_root};
use super::{
    DiagnosticCode, Edge, Edges, Estimate, Impact, Kind, Level, LinkKind, Plan, Portfolio, PortfolioSummary, Priority, PrioritySource, RankedPlan,
    Source, SourceMode, Status, StatusCount,
};
use crate::bucket::Bucket;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::{Diagnostic, Severity};
use alloc::collections::{BTreeMap, BTreeSet};
use strum::IntoEnumIterator;

/// Fallback rank: most urgent phase status, priority (unset ranks as medium), impact, lowercased title, then path.
type FallbackKey = (u8, u8, u8, String, String);
/// Phase owners keyed by bucket, wiki root, and phase identifier.
type Owners<'a> = BTreeMap<(Option<&'a Bucket>, &'a str, &'a str), Vec<&'a Plan>>;
impl Edges {
    /// Return the edges as a slice.
    pub fn as_slice(&self) -> &[Edge] {
        &self.0
    }
    /// Whether there are no edges.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Iterate the edges in order.
    pub fn iter(&self) -> core::slice::Iter<'_, Edge> {
        self.0.iter()
    }
    /// Links between parsed plans, Epic children, and uniquely owned phase references within one wiki root.
    pub fn new(plans: &[Plan]) -> Self {
        let by_id: BTreeMap<&str, &Plan> = plans.iter().map(|plan| (plan.id.as_str(), plan)).collect();
        let owners: Owners<'_> = plans.iter().fold(BTreeMap::new(), |owners, plan| {
            let phases: BTreeSet<&str> = plan.phases.iter().map(|phase| phase.id.as_str()).collect();
            phases.into_iter().fold(owners, |mut owners, phase| {
                owners.entry((plan.bucket.as_ref(), plan.root.as_str(), phase)).or_default().push(plan);
                owners
            })
        });
        let linked = plans.iter().flat_map(|plan| {
            let by_id = &by_id;
            plan.links.iter().filter_map(move |link| {
                let target = link.target.id().filter(|id| **id != plan.id).and_then(|id| by_id.get(id.as_str()));
                target.map(|target| Edge {
                    kind: match (plan.kind, target.kind, link.kind) {
                        | (Kind::Epic, Kind::Plan, LinkKind::Reference) => LinkKind::EpicChild,
                        | (_, _, kind) => kind,
                    },
                    source: plan.id.clone(),
                    target: target.id.clone(),
                })
            })
        });
        let referenced = plans.iter().flat_map(|plan| {
            let own: BTreeSet<&str> = plan.phases.iter().map(|phase| phase.id.as_str()).collect();
            let owners = &owners;
            plan.phase_refs
                .iter()
                .filter(move |reference| !own.contains(reference.as_str()))
                .filter_map(move |reference| {
                    match owners
                        .get(&(plan.bucket.as_ref(), plan.root.as_str(), reference.as_str()))
                        .map(Vec::as_slice)
                    {
                        | Some([target]) => Some(Edge {
                            kind: LinkKind::PhaseReference,
                            source: plan.id.clone(),
                            target: target.id.clone(),
                        }),
                        | Some(_) | None => None,
                    }
                })
        });
        let ordered: BTreeSet<(String, String, LinkKind, Edge)> = linked
            .chain(referenced)
            .map(|edge| (edge.source.to_string(), edge.target.to_string(), edge.kind, edge))
            .collect();
        Self(ordered.into_iter().map(|(_, _, _, edge)| edge).collect())
    }
}
impl<'a> IntoIterator for &'a Edges {
    type IntoIter = core::slice::Iter<'a, Edge>;
    type Item = &'a Edge;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl PortfolioSummary {
    /// Dashboard totals for a portfolio.
    pub fn new(portfolio: &Portfolio) -> Self {
        let executable: Vec<&Plan> = portfolio.plans.iter().filter(|plan| plan.is_executable()).collect();
        let phase_statuses: Vec<Status> = executable.iter().flat_map(|plan| plan.phases.iter().map(|phase| phase.status)).collect();
        let plan_statuses: Vec<Status> = portfolio.plans.iter().filter_map(|plan| plan.effective_status).collect();
        let estimate = portfolio.plans.iter().fold(Estimate::default(), |total, plan| Estimate {
            epics: total.epics.saturating_add(plan.estimate.epics),
            estimated: total.estimated.saturating_add(plan.estimate.estimated),
            hours: [total.hours, plan.estimate.hours].into_iter().sum(),
            unknown: total.unknown.saturating_add(plan.estimate.unknown),
        });
        let severity_count = |severity: Severity| portfolio.diagnostics.iter().filter(|diagnostic| diagnostic.severity == severity).count();
        Self {
            epics: portfolio.plans.iter().filter(|plan| plan.kind == Kind::Epic).count(),
            errors: severity_count(Severity::Error),
            estimate,
            phases: status_counts(&phase_statuses)
                .into_iter()
                .filter(|count| count.status.is_phase())
                .collect(),
            plan_statuses: status_counts(&plan_statuses),
            plans: executable.len(),
            proposed: portfolio.plans.iter().filter(|plan| plan.is_proposed()).count(),
            warnings: severity_count(Severity::Warning),
        }
    }
}
fn fallback_key(plan: &Plan) -> FallbackKey {
    let urgency = plan.phases.iter().map(|phase| u8::from(phase.status)).min().unwrap_or(5);
    let medium = u8::from(Priority::Level(Level::Medium));
    let priority = plan.frontmatter.priority.map_or(medium, u8::from);
    let impact = plan.frontmatter.impact.unwrap_or(Impact::NotAssessed).into();
    (urgency, priority, impact, plan.title().to_lowercase(), plan.path.clone())
}
fn index_link(cell: &str) -> Option<String> {
    cell.split_once("](")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(href, _)| href.split_once('#').map(|(path, _)| path).unwrap_or(href).trim())
        .filter(|path| path.to_ascii_lowercase().ends_with(".md"))
        .and_then(normalize_path)
}
/// Whether a research path may be associated with a plan: only files owned by the plan's own `.wiki` parent project.
pub fn is_related(plan: &Plan, sources: &[Source], bucket: Option<&Bucket>, path: &str) -> bool {
    project_source(sources, bucket, path).is_some_and(|source| source.bucket == plan.bucket && source.wiki.as_deref() == Some(plan.root.as_str()))
}
/// Ranked `(rank, wiki-relative path)` entries from a root index's `| Order | Plan |` table, ordered by rank.
pub fn priority_index(markdown: &str) -> Vec<(usize, String)> {
    let entries: BTreeSet<(usize, usize, String)> = markdown
        .lines()
        .map(|line| {
            let cells: Vec<String> = line
                .trim()
                .trim_start_matches('|')
                .trim_end_matches('|')
                .split('|')
                .map(|cell| cell.trim().into())
                .collect();
            (line, cells)
        })
        .scan(false, |in_table, (line, cells)| {
            let header = cells.first().is_some_and(|cell| cell.eq_ignore_ascii_case("order"))
                && cells.get(1).is_some_and(|cell| cell.eq_ignore_ascii_case("plan"));
            let row = *in_table && line.trim_start().starts_with('|');
            *in_table = header || row;
            Some(row.then_some(cells))
        })
        .flatten()
        .enumerate()
        .filter_map(|(position, cells)| {
            let rank = cells.first().and_then(|cell| cell.parse::<usize>().ok()).filter(|rank| *rank > 0);
            let path = cells.get(1).and_then(|cell| index_link(cell));
            rank.zip(path).map(|(rank, path)| (rank, position, path))
        })
        .collect();
    entries.into_iter().map(|(rank, _, path)| (rank, path)).collect()
}
/// The project-with-wiki source whose project owns a bucket-relative research path, preferring the deepest project.
pub fn project_source<'a>(sources: &'a [Source], bucket: Option<&Bucket>, path: &str) -> Option<&'a Source> {
    let research = wiki_root(path).is_none();
    sources
        .iter()
        .filter(|source| research && source.bucket.as_ref() == bucket && source.mode == SourceMode::ProjectWithWiki)
        .filter(|source| source.project.is_empty() || path.starts_with(&format!("{}/", source.project)))
        .max_by_key(|source| source.project.len())
}
/// Authoritative ranking for one wiki root: index order first, then the documented fallback for unlisted plans, then
/// every proposed plan in the same order.
pub(super) fn ranking(bucket: Option<&Bucket>, root: &str, plans: &[Plan], index: Option<&str>) -> (Vec<RankedPlan>, Vec<Diagnostic>) {
    let entries = index.map(priority_index).unwrap_or_default();
    let by_path: BTreeMap<&str, &Plan> = plans.iter().map(|plan| (plan.path.as_str(), plan)).collect();
    let index_path = format!("{root}/index.md");
    let locate = |diagnostic: Diagnostic| {
        diagnostic
            .with_source(bucket.map(|bucket| bucket.name.clone()))
            .with_path(Some(index_path.clone()))
    };
    let unresolved = entries
        .iter()
        .filter(|(_, path)| !by_path.contains_key(path.as_str()))
        .map(|(rank, path)| {
            let message = format!("Priority {rank} targets `{path}`, which is not a parsed plan");
            locate(DiagnosticCode::UnresolvedPriority.diagnostic(Severity::Warning, message))
        });
    let listed: Vec<&Plan> =
        entries
            .iter()
            .filter_map(|(_, path)| by_path.get(path.as_str()).copied())
            .fold(Vec::new(), |mut listed: Vec<&Plan>, plan| {
                if !listed.iter().any(|existing| existing.id == plan.id) {
                    listed.push(plan);
                }
                listed
            });
    let unlisted: BTreeSet<(FallbackKey, &str)> = plans
        .iter()
        .filter(|plan| !listed.iter().any(|existing| existing.id == plan.id))
        .map(|plan| (fallback_key(plan), plan.id.as_str()))
        .collect();
    let by_id: BTreeMap<&str, &Plan> = plans.iter().map(|plan| (plan.id.as_str(), plan)).collect();
    let fallback = (listed.is_empty() && !plans.is_empty()).then(|| {
        let message = "No usable `| Order | Plan |` table; fallback ordering is active";
        locate(DiagnosticCode::PriorityFallback.diagnostic(Severity::Warning, message))
    });
    let ordered: Vec<(&Plan, PrioritySource)> = listed
        .iter()
        .map(|plan| (*plan, PrioritySource::Index))
        .chain(
            unlisted
                .iter()
                .filter_map(|(_, id)| by_id.get(id).map(|plan| (*plan, PrioritySource::Fallback))),
        )
        .collect();
    let (proposed, committed): (Vec<_>, Vec<_>) = ordered.into_iter().partition(|(plan, _)| plan.is_proposed());
    let ranked = committed
        .into_iter()
        .chain(proposed.into_iter().map(|(plan, _)| (plan, PrioritySource::Proposed)))
        .enumerate()
        .map(|(position, (plan, source))| RankedPlan {
            plan: plan.id.clone(),
            rank: position.saturating_add(1),
            source,
        })
        .collect();
    (ranked, unresolved.chain(fallback).collect())
}
fn status_counts(statuses: &[Status]) -> Vec<StatusCount> {
    Status::iter()
        .map(|status| StatusCount {
            count: statuses.iter().filter(|candidate| **candidate == status).count(),
            status,
        })
        .collect()
}
