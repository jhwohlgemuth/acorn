//! Pure portfolio parsing over supplied workspace files.
use super::document::{Document, Origin};
use super::path::{bucket_parent, normalize_path, wiki_folder, wiki_root};
use super::projection::ranking;
use super::{DiagnosticCode, Edges, Id, Kind, Link, LinkKind, LinkTarget, Plan, Portfolio, RankedPlan, Source, SourceMode, WikiKey, WorkspaceFile};
use crate::bucket::Bucket;
use crate::util::constants::app::{MAX_PLANNING_DOCUMENT_BYTES, MAX_PLANNING_FILES, MAX_PLANNING_TOTAL_BYTES, PLANNING_SKIP_DIRECTORIES};
use acorn_core::graph_analysis::{analyze, GraphAnalysis, GraphAnalysisRequest};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::MimeType;
use acorn_core::{Diagnostic, Severity};
use alloc::collections::{BTreeMap, BTreeSet};

/// Diagnostic sort key: source, path, line, code, and message.
type DiagnosticKey = (Option<String>, Option<String>, Option<usize>, String, String);
/// Bucket and bucket-relative path of a wiki root.
type RootKey<'a> = (Option<&'a Bucket>, String);
/// Plans, root index text, and diagnostics parsed from one wiki root.
type RootParse = (Vec<Plan>, Option<String>, Vec<Diagnostic>);

/// Accepted workspace file with a normalized bucket-relative path.
struct Entry<'a> {
    bucket: Option<&'a Bucket>,
    path: String,
    size: u64,
    text: Option<&'a str>,
}
/// Lookup tables for one wiki root.
pub(super) struct RootIndex<'a> {
    /// Wiki-relative viewable asset paths.
    pub assets: BTreeSet<String>,
    /// Bucket that supplied the root.
    pub bucket: Option<&'a Bucket>,
    /// Every bucket-relative path in the same bucket.
    pub bucket_paths: BTreeSet<&'a str>,
    /// Wiki-relative Markdown document paths.
    pub documents: BTreeSet<String>,
    /// Wiki-relative plan entrypoint paths.
    pub plans: BTreeSet<String>,
    /// Bucket-relative wiki root path.
    pub root: &'a str,
}
impl Entry<'_> {
    fn origin(&self) -> Origin<'_> {
        Origin {
            bucket: self.bucket,
            path: &self.path,
        }
    }
    fn size(&self) -> u64 {
        let text_size = self.text.map(|text| u64::try_from(text.len()).unwrap_or(u64::MAX)).unwrap_or_default();
        self.size.max(text_size)
    }
}
impl Portfolio {
    /// Parse every `.wiki` root in the supplied files into one deterministic portfolio.
    ///
    /// Reads only the supplied bytes; never touches a host filesystem or network.
    /// Input order does not affect the result, and diagnostics are ordered by source, path, line, code, and message.
    pub fn new(files: &[WorkspaceFile]) -> Self {
        let (entries, input_diagnostics) = accepted(files);
        let roots: BTreeSet<RootKey<'_>> = entries
            .iter()
            .filter_map(|entry| wiki_root(&entry.path).map(|root| (entry.bucket, root)))
            .collect();
        let sources = sources(&entries, &roots);
        let parsed: Vec<RootParse> = roots.iter().map(|(bucket, root)| parse_root(*bucket, root, &entries)).collect();
        let parsed_plans: Vec<Plan> = parsed.iter().flat_map(|(plans, _, _)| plans.iter().cloned()).collect();
        let edges = Edges::new(&parsed_plans);
        let (plans, epic_diagnostics) = Plan::with_epic_statuses(parsed_plans, &edges);
        let ranked: Vec<_> = roots
            .iter()
            .zip(parsed.iter())
            .map(|((bucket, root), (root_plans, index, _))| ranking(*bucket, root, root_plans, index.as_deref()))
            .collect();
        let diagnostics: BTreeSet<(DiagnosticKey, Diagnostic)> = input_diagnostics
            .into_iter()
            .chain(parsed.iter().flat_map(|(_, _, diagnostics)| diagnostics.iter().cloned()))
            .chain(ranked.iter().flat_map(|(_, diagnostics)| diagnostics.iter().cloned()))
            .chain(epic_diagnostics)
            .map(|diagnostic| {
                let key = (
                    diagnostic.source.clone(),
                    diagnostic.path.clone(),
                    diagnostic.line,
                    diagnostic.code.clone(),
                    diagnostic.message.clone(),
                );
                (key, diagnostic)
            })
            .collect();
        Self {
            diagnostics: diagnostics.into_iter().map(|(_, diagnostic)| diagnostic).collect(),
            edges,
            ranking: ranked.into_iter().flat_map(|(ranking, _)| ranking).collect(),
            plans,
            sources,
        }
    }
    /// Centrality and clustering over every relationship, ignoring direction; [`metrics`](GraphAnalysis::metrics) follow [`plans`](Portfolio::plans) order.
    pub fn analysis(&self) -> Result<GraphAnalysis, String> {
        let request = GraphAnalysisRequest {
            edges: self.edge_positions(),
            nodes: self.plans.len(),
        };
        analyze(&request)
    }
    /// Every relationship as a pair of positions in [`plans`](Portfolio::plans), source first; edges naming a plan that is not loaded are left out.
    pub fn edge_positions(&self) -> Vec<(usize, usize)> {
        let index = self
            .plans
            .iter()
            .enumerate()
            .map(|(position, plan)| (plan.id.as_str(), position))
            .collect::<BTreeMap<_, _>>();
        self.edges
            .iter()
            .filter_map(|edge| index.get(edge.source.as_str()).copied().zip(index.get(edge.target.as_str()).copied()))
            .collect()
    }
    /// Executable plans an Epic links to as children, in link order; empty for a plan that is not an Epic.
    pub fn epic_children(&self, epic: &Plan) -> Vec<&Plan> {
        self.edges
            .iter()
            .filter(|edge| edge.kind == LinkKind::EpicChild && edge.source == epic.id)
            .filter_map(|edge| self.plans.iter().find(|plan| plan.id == edge.target))
            .collect()
    }
    /// Plans in authoritative order: each root's ranking, then any plan no ranking names, with the ranking entry when there is one.
    pub fn queue(&self) -> Vec<(&Plan, Option<&RankedPlan>)> {
        let plans = self.plans.iter().map(|plan| (plan.id.as_str(), plan)).collect::<BTreeMap<_, _>>();
        let ranked_ids = self.ranking.iter().map(|rank| rank.plan.as_str()).collect::<BTreeSet<_>>();
        let ranked = self
            .ranking
            .iter()
            .filter_map(|rank| plans.get(rank.plan.as_str()).map(|&plan| (plan, Some(rank))));
        let unranked = self
            .plans
            .iter()
            .filter(|plan| !ranked_ids.contains(plan.id.as_str()))
            .map(|plan| (plan, None));
        ranked.chain(unranked).collect()
    }
    /// Distinct wikis in [queue](Portfolio::queue) order; a wiki's position is its palette slot in every Planning view.
    pub fn wikis(&self) -> Vec<WikiKey> {
        self.queue()
            .into_iter()
            .map(|(plan, _)| plan.wiki_key())
            .fold(Vec::new(), |mut keys, key| {
                if !keys.contains(&key) {
                    keys.push(key);
                }
                keys
            })
    }
    /// This portfolio without the `hidden` wikis: their plans, ranking entries, sources and diagnostics are left out
    /// and edges are rebuilt from the remaining plans, so every derived view agrees on what is shown.
    pub fn without_wikis(&self, hidden: &BTreeSet<WikiKey>) -> Self {
        let shown = |bucket: Option<&str>, root: &str| !hidden.iter().any(|key| key.bucket.as_deref() == bucket && key.root == root);
        let within = |diagnostic: &Diagnostic| {
            hidden.iter().any(|key| {
                let path = diagnostic.path.as_deref().unwrap_or_default();
                let inside = path == key.root || path.starts_with(&format!("{}/", key.root));
                key.bucket == diagnostic.source && inside
            })
        };
        let plans: Vec<Plan> = self.plans.iter().filter(|plan| !hidden.contains(&plan.wiki_key())).cloned().collect();
        let kept: BTreeSet<&str> = plans.iter().map(|plan| plan.id.as_str()).collect();
        Self {
            diagnostics: self.diagnostics.iter().filter(|diagnostic| !within(diagnostic)).cloned().collect(),
            edges: Edges::new(&plans),
            ranking: self.ranking.iter().filter(|rank| kept.contains(rank.plan.as_str())).cloned().collect(),
            sources: self
                .sources
                .iter()
                .filter(|source| {
                    let bucket = source.bucket.as_ref().map(|bucket| bucket.name.as_str());
                    source.wiki.as_deref().is_none_or(|root| shown(bucket, root))
                })
                .cloned()
                .collect(),
            plans,
        }
    }
}
fn accepted(files: &[WorkspaceFile]) -> (Vec<Entry<'_>>, Vec<Diagnostic>) {
    let normalized: BTreeMap<(Option<&Bucket>, String), &WorkspaceFile> = files
        .iter()
        .rev()
        .filter_map(|file| normalize_path(&file.path).map(|path| ((file.bucket.as_ref(), path), file)))
        .collect();
    let invalid = files.iter().filter(|file| normalize_path(&file.path).is_none()).map(|file| {
        let origin = Origin {
            bucket: file.bucket.as_ref(),
            path: &file.path,
        };
        let message = "Path is empty, absolute, or contains traversal".to_string();
        origin.report(DiagnosticCode::InvalidPath, Severity::Error, None, message)
    });
    let bounded: Vec<(bool, Entry<'_>)> = normalized
        .into_iter()
        .scan((0_usize, 0_u64), |(count, bytes), ((bucket, path), file)| {
            *count = count.saturating_add(1);
            *bytes = bytes.saturating_add(file.size);
            let within = *count <= MAX_PLANNING_FILES && *bytes <= MAX_PLANNING_TOTAL_BYTES;
            let entry = Entry {
                bucket,
                path,
                size: file.size,
                text: file.text.as_deref(),
            };
            Some((within, entry))
        })
        .collect();
    let excluded = bounded.iter().find(|(within, _)| !within).map(|(_, entry)| {
        let message =
            format!("Portfolio input exceeds {MAX_PLANNING_FILES} files or {MAX_PLANNING_TOTAL_BYTES} bytes; this and later files were skipped");
        entry.origin().report(DiagnosticCode::InputLimit, Severity::Error, None, message)
    });
    let entries = bounded.into_iter().filter(|(within, _)| *within).map(|(_, entry)| entry).collect();
    (entries, invalid.chain(excluded).collect())
}
fn owner<'p>(projects: &[&'p str], path: &str) -> Option<&'p str> {
    projects
        .iter()
        .filter(|project| project.is_empty() || path.starts_with(&format!("{project}/")))
        .max_by_key(|project| project.len())
        .copied()
}
fn parse_root<'a>(bucket: Option<&'a Bucket>, root: &'a str, entries: &'a [Entry<'a>]) -> RootParse {
    let prefix = format!("{root}/");
    let in_bucket: Vec<&Entry<'_>> = entries.iter().filter(|entry| entry.bucket == bucket).collect();
    let in_root: Vec<(&Entry<'_>, String)> = in_bucket
        .iter()
        .filter(|entry| wiki_root(&entry.path).as_deref() == Some(root))
        .filter_map(|entry| entry.path.strip_prefix(&prefix).map(|relative| (*entry, relative.to_string())))
        .filter(|(_, relative)| !relative.split('/').any(|component| PLANNING_SKIP_DIRECTORIES.contains(&component)))
        .collect();
    let markdown: Vec<&(&Entry<'_>, String)> = in_root
        .iter()
        .filter(|(_, relative)| MimeType::from(relative.as_str()).is_markdown())
        .collect();
    let oversized = markdown
        .iter()
        .filter(|(entry, _)| entry.size() > MAX_PLANNING_DOCUMENT_BYTES)
        .map(|(entry, _)| {
            let message = format!("Markdown exceeds {MAX_PLANNING_DOCUMENT_BYTES} bytes and was not parsed");
            entry.origin().report(DiagnosticCode::DocumentTooLarge, Severity::Error, None, message)
        });
    let documents: Vec<Document> = markdown
        .iter()
        .filter(|(entry, _)| entry.size() <= MAX_PLANNING_DOCUMENT_BYTES)
        .filter_map(|(entry, relative)| entry.text.map(|text| Document::new(entry.origin(), relative.clone(), text)))
        .collect();
    let candidates: BTreeSet<&str> = documents
        .iter()
        .filter(|document| document.is_plan())
        .map(|document| document.path.as_str())
        .collect();
    let folders: BTreeSet<&str> = candidates
        .iter()
        .filter_map(|path| path.strip_suffix("index.md"))
        .filter(|folder| folder.ends_with('/'))
        .collect();
    let index = RootIndex {
        assets: in_root
            .iter()
            .filter(|(_, relative)| MimeType::from(relative.as_str()).is_viewable_asset())
            .map(|(_, relative)| relative.clone())
            .collect(),
        bucket,
        bucket_paths: in_bucket.iter().map(|entry| entry.path.as_str()).collect(),
        documents: documents.iter().map(|document| document.path.clone()).collect(),
        plans: candidates
            .iter()
            .filter(|path| path.ends_with("/index.md") || !folders.contains(wiki_folder(path)))
            .map(|path| (*path).to_string())
            .collect(),
        root,
    };
    let built: Vec<(Plan, Vec<Diagnostic>)> = documents
        .iter()
        .filter(|document| index.plans.contains(&document.path))
        .map(|document| Plan::new(document, &documents, &index))
        .collect();
    let epics: BTreeSet<Id> = built
        .iter()
        .filter(|(plan, _)| plan.kind == Kind::Epic)
        .map(|(plan, _)| plan.id.clone())
        .collect();
    let diagnostics = oversized
        .chain(documents.iter().flat_map(|document| document.diagnostics.iter().cloned()))
        .chain(built.iter().flat_map(|(_, diagnostics)| diagnostics.iter().cloned()))
        .collect();
    let index_text = documents
        .iter()
        .find(|document| document.path == "index.md")
        .map(|document| document.text.clone());
    let plans = built
        .into_iter()
        .map(|(plan, _)| Plan {
            links: plan.links.into_iter().map(|link| with_epic_target(link, &epics)).collect(),
            ..plan
        })
        .collect();
    (plans, index_text, diagnostics)
}
fn sources(entries: &[Entry<'_>], roots: &BTreeSet<RootKey<'_>>) -> Vec<Source> {
    let projects: BTreeMap<Option<&Bucket>, Vec<&str>> = roots.iter().fold(BTreeMap::new(), |mut projects, (bucket, root)| {
        projects.entry(*bucket).or_insert_with(Vec::new).push(bucket_parent(root));
        projects
    });
    let research: Vec<&Entry<'_>> = entries.iter().filter(|entry| wiki_root(&entry.path).is_none()).collect();
    let wiki_sources = roots.iter().map(|(bucket, root)| {
        let project = bucket_parent(root);
        let bucket_projects = projects.get(bucket).cloned().unwrap_or_default();
        let owned = research
            .iter()
            .any(|entry| entry.bucket == *bucket && owner(&bucket_projects, &entry.path) == Some(project));
        Source {
            bucket: bucket.cloned(),
            mode: match owned {
                | true => SourceMode::ProjectWithWiki,
                | false => SourceMode::StandaloneWiki,
            },
            project: project.to_string(),
            wiki: Some(root.clone()),
        }
    });
    let unowned: BTreeSet<RootKey<'_>> = research
        .iter()
        .filter_map(|entry| {
            let bucket_projects = projects.get(&entry.bucket).cloned().unwrap_or_default();
            let owned = owner(&bucket_projects, &entry.path).is_some();
            (!owned).then(|| (entry.bucket, unowned_group(&bucket_projects, &entry.path)))
        })
        .collect();
    let research_sources = unowned.into_iter().map(|(bucket, project)| Source {
        bucket: bucket.cloned(),
        mode: SourceMode::ProjectWithoutWiki,
        project,
        wiki: None,
    });
    wiki_sources.chain(research_sources).collect::<BTreeSet<_>>().into_iter().collect()
}
fn unowned_group(projects: &[&str], path: &str) -> String {
    let directories: Vec<&str> = bucket_parent(path).split('/').filter(|component| !component.is_empty()).collect();
    let contains_project = |prefix: &str| {
        projects
            .iter()
            .any(|project| project.is_empty() || project.starts_with(&format!("{prefix}/")) || *project == prefix)
    };
    match projects.is_empty() {
        | true => String::new(),
        | false => (1..=directories.len())
            .map(|length| directories.iter().take(length).copied().collect::<Vec<_>>().join("/"))
            .find(|prefix| !contains_project(prefix))
            .unwrap_or_else(|| directories.join("/")),
    }
}
fn with_epic_target(link: Link, epics: &BTreeSet<Id>) -> Link {
    match link.target {
        | LinkTarget::Plan { id, anchor } if epics.contains(&id) => Link {
            target: LinkTarget::Epic { id, anchor },
            ..link
        },
        | target => Link { target, ..link },
    }
}
