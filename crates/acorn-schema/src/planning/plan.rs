//! Plan construction from one entrypoint document.
use super::document::{Document, Origin};
use super::link::links;
use super::phase::sections;
use super::portfolio::RootIndex;
use super::{Asset, DiagnosticCode, Estimate, Execution, Id, Kind, Phase, PhaseIdentifier, Plan, Section, Status};
use crate::agent::FrontMatter;
use crate::infrastructure::Platform;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::{stable_deduplicate, MimeType};
use acorn_core::{Diagnostic, Severity};
use alloc::collections::BTreeSet;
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
        let default = match frontmatter.status {
            | Some(Status::InProgress) | None => Status::Planned,
            | Some(status) => status,
        };
        let lines = document.body_lines();
        let (sections, parsed_phases, invalid_statuses) = sections(&lines, default);
        let phases: Vec<Phase> = parsed_phases.into_iter().filter(|_| !coordination).collect();
        let kind = match coordination || phases.is_empty() {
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
        let mismatch = (effective_status != frontmatter.status).then(|| {
            let message = "Plan is declared in-progress but no phase is in progress".to_string();
            origin.report(DiagnosticCode::StatusMismatch, Severity::Warning, document.key_line("status"), message)
        });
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
        let assets: Vec<Asset> = folder
            .map(|folder| {
                index
                    .assets
                    .iter()
                    .filter(|path| path.starts_with(folder))
                    .map(|path| Asset {
                        kind: MimeType::from(path.as_str()),
                        path: path.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let platforms: BTreeSet<Platform> = frontmatter
            .tags
            .iter()
            .flatten()
            .filter_map(|tag| Platform::try_from(tag.as_str()).ok())
            .collect();
        let estimate = Estimate::new(kind, &phases, frontmatter.phase_budget);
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
            .chain(link_diagnostics)
            .collect();
        (value, diagnostics)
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
