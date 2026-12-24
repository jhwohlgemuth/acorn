//! Plan construction from one entrypoint document.
use super::document::{Document, Origin};
use super::link::links;
use super::phase::sections;
use super::portfolio::RootIndex;
use super::{Asset, DiagnosticCode, Edges, Estimate, Execution, Id, Kind, LinkKind, Phase, PhaseIdentifier, Plan, Section, Status};
use crate::agent::FrontMatter;
use crate::infrastructure::Platform;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::{stable_deduplicate, MimeType};
use acorn_core::{Diagnostic, Severity};
use alloc::collections::{BTreeMap, BTreeSet};
use core::iter::once;

/// Values folded into a plan's lowercased search haystack.
struct Search<'a> {
    assets: &'a [Asset],
    documents: &'a [&'a Document],
    frontmatter: &'a FrontMatter,
    index: &'a RootIndex<'a>,
    kind: Kind,
    path: &'a str,
    phases: &'a [Phase],
    sections: &'a [Section],
}
impl Plan {
    /// Build a plan from its entrypoint, the root's other documents, and the root's lookup tables.
    pub(super) fn new(document: &Document, documents: &[Document], index: &RootIndex<'_>) -> (Self, Vec<Diagnostic>) {
        let bucket_path = format!("{}/{}", index.root, document.path);
        let origin = Origin {
            bucket: index.bucket,
            path: &bucket_path,
        };
        let (frontmatter, frontmatter_diagnostics) = FrontMatter::plan(document);
        let coordination = frontmatter.execution == Some(Execution::Coordination);
        let proposed = !coordination && frontmatter.status == Some(Status::Proposed);
        let default = match frontmatter.status {
            | Some(Status::InProgress | Status::Proposed) | None => Status::Planned,
            | Some(status) => status,
        };
        let lines = document.body_lines();
        let (sections, parsed_phases, invalid_statuses) = sections(&lines, default);
        let phases: Vec<Phase> = parsed_phases.into_iter().filter(|_| !coordination).collect();
        let kind = match coordination || (phases.is_empty() && !proposed) {
            | true => Kind::Epic,
            | false => Kind::Plan,
        };
        let status_diagnostics = invalid_statuses
            .into_iter()
            .filter(|_| !coordination)
            .map(|(line, message)| origin.report(DiagnosticCode::InvalidField, Severity::Warning, Some(line), message));
        let duplicate_diagnostics: Vec<Diagnostic> = phases
            .iter()
            .enumerate()
            .filter(|(position, phase)| phases.iter().take(*position).any(|earlier| earlier.id == phase.id))
            .map(|(_, phase)| {
                let message = format!("Phase {} appears more than once", phase.id);
                origin.report(DiagnosticCode::DuplicatePhase, Severity::Warning, Some(phase.line), message)
            })
            .collect();
        let statuses: Vec<Status> = phases.iter().map(|phase| phase.status).collect();
        let effective_status = Status::effective(frontmatter.status, coordination, &statuses);
        let mismatch = (frontmatter.status.is_some() && effective_status != frontmatter.status).then(|| {
            let declared = frontmatter.status.map_or_else(|| "nothing".to_string(), |status| format!("`{status}`"));
            let derived = effective_status.map_or_else(|| "nothing".to_string(), |status| format!("`{status}`"));
            let message = format!("Plan declares {declared} but its phases derive {derived}");
            origin.report(DiagnosticCode::StatusMismatch, Severity::Warning, document.key_line("status"), message)
        });
        let premature: Vec<Diagnostic> = phases
            .iter()
            .filter(|phase| proposed && phase.status.is_work())
            .map(|phase| {
                let message = format!("Proposed plan has {} phase {}; promote the plan to planned first", phase.status, phase.id);
                origin.report(DiagnosticCode::StatusMismatch, Severity::Warning, Some(phase.line), message)
            })
            .collect();
        let (plan_links, link_diagnostics) = links(&lines, &bucket_path, index, origin);
        let folder = document.path.strip_suffix("index.md").filter(|folder| folder.ends_with('/'));
        let owned_documents: Vec<&Document> = folder
            .map(|folder| {
                documents
                    .iter()
                    .filter(|candidate| candidate.path != document.path)
                    .filter(|candidate| candidate.path.strip_prefix(folder).is_some_and(|rest| !rest.contains('/')))
                    .collect()
            })
            .unwrap_or_default();
        // A single-file plan has no folder of its own, so its saved drawings are in one named after it.
        let stem = document.path.strip_suffix(".md").unwrap_or(&document.path);
        let owned = folder.map_or_else(|| format!("_assets/diagrams/{stem}/"), ToString::to_string);
        let assets: Vec<Asset> = index
            .assets
            .iter()
            .filter(|path| path.starts_with(&owned))
            .map(|path| Asset {
                kind: MimeType::from(path.as_str()),
                path: path.clone(),
            })
            .collect();
        let platforms: BTreeSet<Platform> = frontmatter
            .tags
            .iter()
            .flatten()
            .filter_map(|tag| Platform::try_from(tag.as_str()).ok())
            .collect();
        let estimate = match proposed {
            | true => Estimate::default(),
            | false => Estimate::new(kind, &phases, frontmatter.phase_budget),
        };
        let search = Search {
            assets: &assets,
            documents: &owned_documents,
            frontmatter: &frontmatter,
            index,
            kind,
            path: &document.path,
            phases: &phases,
            sections: &sections,
        };
        let value = Self {
            bucket: index.bucket.cloned(),
            documents: owned_documents.iter().map(|owned| owned.path.clone()).collect(),
            effective_status,
            estimate,
            id: Id::new(index.bucket, index.root, &document.path),
            kind,
            links: plan_links,
            path: document.path.clone(),
            phase_refs: stable_deduplicate(lines.iter().filter(|line| !line.fenced).flat_map(|line| PhaseIdentifier::scan(line.text))),
            platforms: platforms.into_iter().collect(),
            root: index.root.to_string(),
            search_text: search.text(),
            assets,
            frontmatter,
            phases,
            sections,
        };
        let diagnostics = frontmatter_diagnostics
            .into_iter()
            .map(|diagnostic| origin.locate(diagnostic))
            .chain(status_diagnostics)
            .chain(duplicate_diagnostics)
            .chain(mismatch)
            .chain(premature)
            .chain(link_diagnostics)
            .collect();
        (value, diagnostics)
    }
    /// Derive each Epic's effective status from its executable children: their most urgent status, ignoring proposed
    /// children, or [`Status::Proposed`] when no other child is linked. A differing declaration is a status mismatch.
    pub(super) fn with_epic_statuses(plans: Vec<Self>, edges: &Edges) -> (Vec<Self>, Vec<Diagnostic>) {
        let statuses: BTreeMap<&str, Option<Status>> = plans.iter().map(|plan| (plan.id.as_str(), plan.effective_status)).collect();
        let derived: BTreeMap<String, Status> = plans
            .iter()
            .filter(|plan| plan.kind == Kind::Epic && plan.frontmatter.execution == Some(Execution::Coordination))
            .map(|epic| {
                let children = edges
                    .iter()
                    .filter(|edge| edge.kind == LinkKind::EpicChild && edge.source == epic.id)
                    .filter_map(|edge| statuses.get(edge.target.as_str()).copied().flatten());
                (epic.id.to_string(), Status::derive(children).unwrap_or(Status::Proposed))
            })
            .collect();
        let diagnostics = plans
            .iter()
            .filter_map(|plan| derived.get(plan.id.as_str()).map(|status| (plan, *status)))
            .filter(|(plan, status)| plan.frontmatter.status != Some(*status))
            .map(|(plan, status)| {
                let declared = plan
                    .frontmatter
                    .status
                    .map_or_else(|| "nothing".to_string(), |declared| format!("`{declared}`"));
                let message = format!("Epic declares {declared} but its child plans derive `{status}`");
                DiagnosticCode::StatusMismatch
                    .diagnostic(Severity::Warning, message)
                    .with_source(plan.bucket.as_ref().map(|bucket| bucket.name.clone()))
                    .with_path(Some(format!("{}/{}", plan.root, plan.path)))
            })
            .collect();
        let updated = plans
            .into_iter()
            .map(|plan| Self {
                effective_status: derived.get(plan.id.as_str()).copied().or(plan.effective_status),
                ..plan
            })
            .collect();
        (updated, diagnostics)
    }
}
impl Search<'_> {
    fn text(&self) -> String {
        let label = match self.kind {
            | Kind::Epic => "epic",
            | Kind::Plan => "phased plan",
        };
        let frontmatter = self.frontmatter;
        let bucket = self.index.bucket.map(|bucket| bucket.name.clone());
        once(label.to_string())
            .chain(frontmatter.title.clone())
            .chain(Some(frontmatter.description.clone()).filter(|description| !description.is_empty()))
            .chain(frontmatter.created.clone())
            .chain(frontmatter.updated.clone())
            .chain(frontmatter.tags.iter().flatten().cloned())
            .chain(frontmatter.package.iter().flatten().cloned())
            .chain(self.sections.iter().map(|section| format!("{} {}", section.heading, section.body)))
            .chain(self.phases.iter().map(|phase| format!("{} {}", phase.id, phase.title)))
            .chain(self.documents.iter().map(|document| format!("{} {}", document.path, document.text)))
            .chain(self.assets.iter().map(|asset| asset.path.clone()))
            .chain(bucket)
            .chain([self.index.root.to_string(), self.path.to_string()])
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
    }
}
