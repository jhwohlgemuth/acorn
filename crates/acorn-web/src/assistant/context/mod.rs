//! What Oakley knows about the workspace: what the person has open, what is connected to it, and the loaded data.
//!
//! The shared file's own validation stays with Oakley: the workspace keeps showing an edited file as not validated until the person validates it.
use super::capability::{clipped, Workbench};
use super::notes::Notes;
use crate::planning::detail;
use crate::research_graph::{self, project};
use acorn_core::util::MimeType;
use acorn_schema::planning::{LinkTarget, Plan, Portfolio};
use acorn_schema::standard::zon;
use acorn_web::operations::{example_request, run, Request, Tool};
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::assistant::{FINDING_LIMIT, NOTES_SHARE, RELATED_LIMIT};
use alloc::collections::{BTreeMap, BTreeSet};
use dioxus::prelude::*;
use serde_json::{json, Map, Value};

/// Unsaved text by path, each after the text it was made from.
type Drafts = BTreeMap<String, (String, String)>;
/// What the person has open.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum Focus {
    /// Nothing in particular.
    #[default]
    Nothing,
    /// A person, organization or other entity of the research graph, by its identifier or name.
    Entity(String),
    /// Files, such as the activities of a project, with a title for them.
    Files(String, Vec<String>),
    /// A plan or Epic, by its identifier.
    Plan(String),
}
/// Fills a context up to its size, without repeating a file.
struct Room {
    left: usize,
    seen: BTreeSet<String>,
}
/// The workspace as the person has it in front of them.
pub(crate) struct Scene<'a> {
    /// Unsaved text.
    pub(crate) drafts: &'a Drafts,
    /// What is open.
    pub(crate) focus: Focus,
    /// What Oakley noted in earlier chats.
    pub(crate) notes: &'a Notes,
    /// Slug of the page.
    pub(crate) page: &'a str,
    /// Path of the file that the request carries on its own.
    pub(crate) sent: Option<&'a str>,
    /// Loaded files.
    pub(crate) workspace: &'a Workspace,
}
impl Focus {
    /// The focus as the model and the person read it.
    fn describe(&self, scene: &Scene<'_>, portfolio: &Portfolio) -> Value {
        match self {
            | Self::Entity(name) => json!({"kind": "research graph entity", "name": entity_label(scene.workspace, name)}),
            | Self::Files(title, paths) => json!({"kind": "file", "title": title, "paths": paths}),
            | Self::Nothing => Value::Null,
            | Self::Plan(id) => {
                let plan = portfolio.plans.iter().find(|candidate| candidate.id.as_str() == id);
                json!({"kind": "plan", "id": id, "title": plan.map(|plan| plan.title().to_string())})
            }
        }
    }
}
impl Room {
    /// The entries of `paths`, by path, that still fit and were not taken before.
    fn take(&mut self, scene: &Scene<'_>, paths: impl IntoIterator<Item = String>) -> Map<String, Value> {
        let fresh = paths.into_iter().filter_map(|path| {
            let entry = (!self.seen.contains(&path)).then(|| scene.entry(&path)).flatten();
            let size = entry.as_ref().map_or(0, |entry| entry.to_string().len().saturating_add(path.len()));
            entry.filter(|_| size <= self.left).map(|entry| {
                self.left = self.left.saturating_sub(size);
                self.seen.insert(path.clone());
                (path, entry)
            })
        });
        fresh.collect()
    }
}
impl Scene<'_> {
    /// Everything loaded, in the order that matters most for a page that shows the whole portfolio; nothing on other pages.
    fn all(&self, portfolio: &Portfolio) -> Vec<String> {
        let activities = self.workspace.activities().into_iter().map(|(file, _)| file.path.clone());
        let plans = portfolio.plans.iter().filter_map(|plan| self.plan_path(plan));
        let files = self.workspace.files.iter().map(|file| file.path.clone());
        match self.page {
            | "planning" => plans.chain(activities).chain(files).collect(),
            | "dashboard" | "geospatial" | "graph" | "home" | "portfolio" => activities.chain(plans).chain(files).collect(),
            | _ => Vec::new(),
        }
    }
    /// The scene as ZON of at most `budget` bytes. Files that do not fit are listed by path.
    pub(crate) fn describe(&self, budget: usize) -> String {
        let portfolio = self.workspace.planning().portfolio;
        let smaller = [budget, budget.saturating_sub(budget / 4), budget / 2, budget / 4, budget / 16];
        let fitting = smaller.into_iter().map(|budget| {
            let value = self.within(budget, &portfolio);
            zon::encode(&value).unwrap_or_else(|_| value.to_string())
        });
        fitting.into_iter().find(|text| text.len() <= budget).unwrap_or_default()
    }
    /// What the context holds for one file: the validated activity, or its text. Images and PDFs have none.
    fn entry(&self, path: &str) -> Option<Value> {
        let file = self.workspace.files.iter().find(|candidate| candidate.path == path);
        let is_media = MimeType::from(path).is_media();
        let validation = self
            .workspace
            .validations
            .get(path)
            .filter(|value| value.get("stale") != Some(&Value::Bool(true)));
        let is_valid = validation.is_some_and(|value| value.get("valid") == Some(&Value::Bool(true)));
        let activity = validation
            .and_then(|value| value.get("value"))
            .filter(|value| is_valid && value.is_object());
        let findings = validation.and_then(|value| value.get("diagnostics")).and_then(Value::as_array);
        let messages: Vec<&Value> = findings
            .into_iter()
            .flatten()
            .filter_map(|finding| finding.get("message"))
            .take(FINDING_LIMIT)
            .collect();
        file.filter(|_| !is_media).map(|file| match (self.sent == Some(path), activity) {
            | (true, _) => json!({"note": "The request carries this file on its own, as the selected file."}),
            | (false, Some(activity)) => json!({"activity": activity, "findings": messages}),
            | (false, None) => json!({"text": &*file.content, "findings": messages}),
        })
    }
    /// Paths of what is open.
    fn focused(&self, portfolio: &Portfolio) -> Vec<String> {
        match &self.focus {
            | Focus::Files(_, paths) => paths.clone(),
            | Focus::Plan(id) => {
                let plan = portfolio.plans.iter().find(|candidate| candidate.id.as_str() == id);
                plan.and_then(|plan| self.plan_path(plan)).into_iter().collect()
            }
            | Focus::Entity(_) | Focus::Nothing => Vec::new(),
        }
    }
    /// Workspace path of a plan's own document.
    fn plan_path(&self, plan: &Plan) -> Option<String> {
        detail::file(self.workspace, plan, &plan.path).map(|file| file.path.clone())
    }
    /// Paths of what is connected to what is open, the closest first.
    pub(crate) fn related(&self, portfolio: &Portfolio) -> Vec<String> {
        let ranked = match &self.focus {
            | Focus::Entity(name) => self.related_to_entity(name),
            | Focus::Files(_, paths) => self.related_to_files(paths, portfolio),
            | Focus::Nothing => Vec::new(),
            | Focus::Plan(id) => self.related_to_plan(id, portfolio),
        };
        ranked.into_iter().take(RELATED_LIMIT).collect()
    }
    /// Activities that name the entity.
    fn related_to_entity(&self, name: &str) -> Vec<String> {
        let graph = project(self.workspace).unwrap_or_default();
        let wanted = name.to_lowercase();
        let is_named = |id: &str, label: &str| id == name || label.to_lowercase() == wanted;
        let ids: BTreeSet<&str> = graph
            .nodes
            .iter()
            .filter(|node| is_named(&node.id, &node.label))
            .map(|node| node.id.as_str())
            .collect();
        let edges = graph
            .edges
            .iter()
            .filter(|edge| ids.contains(edge.source.as_str()) || ids.contains(edge.target.as_str()));
        let paths: BTreeSet<String> = edges.map(|edge| edge.path.clone()).collect();
        paths.into_iter().collect()
    }
    /// Activities by how many entities of the research graph they share with `paths`, then the plans that link to `paths`.
    fn related_to_files(&self, paths: &[String], portfolio: &Portfolio) -> Vec<String> {
        let graph = project(self.workspace).unwrap_or_default();
        let entities = graph
            .edges
            .iter()
            .fold(BTreeMap::new(), |mut found: BTreeMap<&str, BTreeSet<&str>>, edge| {
                found.entry(&edge.path).or_default().extend([edge.source.as_str(), edge.target.as_str()]);
                found
            });
        let own: BTreeSet<&str> = paths.iter().filter_map(|path| entities.get(path.as_str())).flatten().copied().collect();
        let is_own = |path: &str| paths.iter().any(|own| own == path);
        let shared: BTreeSet<(core::cmp::Reverse<usize>, &str)> = entities
            .iter()
            .filter(|(path, _)| !is_own(path))
            .map(|(path, named)| (core::cmp::Reverse(named.intersection(&own).count()), *path))
            .filter(|(count, _)| count.0 > 0)
            .collect();
        let located: Vec<_> = paths.iter().map(|path| self.workspace.planning_location(path)).collect();
        let is_target = |plan: &Plan, target: &str| {
            located.iter().any(|(bucket, path)| {
                let folder = path.rsplit_once('/').map(|(parent, _)| parent);
                *bucket == plan.bucket && (path == target || folder == Some(target))
            })
        };
        let is_linked = |plan: &&Plan| {
            plan.links.iter().any(|link| match &link.target {
                | LinkTarget::Project { path } => is_target(plan, path),
                | _ => false,
            })
        };
        let plans = portfolio.plans.iter().filter(is_linked).filter_map(|plan| self.plan_path(plan));
        shared.into_iter().map(|(_, path)| path.to_owned()).chain(plans).collect()
    }
    /// Research that the plan links to, then the plans connected to it.
    fn related_to_plan(&self, id: &str, portfolio: &Portfolio) -> Vec<String> {
        let plan = portfolio.plans.iter().find(|candidate| candidate.id.as_str() == id);
        let research = plan.map(|plan| self.workspace.related_files(plan)).unwrap_or_default();
        let connected: BTreeSet<&str> = portfolio
            .edges
            .iter()
            .filter(|edge| edge.source.as_str() == id || edge.target.as_str() == id)
            .flat_map(|edge| [edge.source.as_str(), edge.target.as_str()])
            .filter(|other| *other != id)
            .collect();
        let plans = portfolio.plans.iter().filter(|plan| connected.contains(plan.id.as_str()));
        research
            .into_iter()
            .map(|related| related.file.path.clone())
            .chain(plans.filter_map(|plan| self.plan_path(plan)))
            .collect()
    }
    /// The scene with as many whole files as fit about `budget` bytes, up to a quarter of which lists the paths of the others.
    fn within(&self, budget: usize, portfolio: &Portfolio) -> Value {
        let notes: Vec<Value> = self
            .notes
            .iter()
            .map(|note| json!({"id": note.id, "saved": note.saved, "text": note.text}))
            .collect();
        let recent = notes.iter().rev().scan(budget / NOTES_SHARE, |left, note| {
            let rest = left.checked_sub(note.to_string().len().saturating_add(1));
            *left = rest.unwrap_or_default();
            rest.map(|_| note)
        });
        let forgotten = notes.len().saturating_sub(recent.count());
        let known = notes.get(forgotten..).unwrap_or_default();
        let mut room = Room {
            left: budget.saturating_sub(json!(known).to_string().len()).saturating_sub(1024),
            seen: BTreeSet::new(),
        };
        let focus = room.take(self, self.focused(portfolio));
        let unsaved: Map<String, Value> = self
            .drafts
            .iter()
            .map(|(path, (_, text))| {
                let fits = text.len() < room.left;
                room.left = room.left.saturating_sub(if fits { text.len() } else { path.len() });
                let whole = json!({"text": text});
                let named = json!({"note": "Too large to include. Use read_file."});
                (path.clone(), if fits { whole } else { named })
            })
            .collect();
        let related = room.take(self, self.related(portfolio));
        let listing: usize = self.workspace.files.iter().map(|file| file.path.len().saturating_add(4)).sum();
        let reserve = listing.min(budget / 4);
        room.left = room.left.saturating_sub(reserve);
        let data = room.take(self, self.all(portfolio));
        let others = self
            .workspace
            .files
            .iter()
            .map(|file| file.path.as_str())
            .filter(|path| !room.seen.contains(*path));
        let listed: Vec<&str> = others
            .scan(reserve, |left, path| {
                let rest = left.checked_sub(path.len().saturating_add(4));
                *left = rest.unwrap_or_default();
                rest.map(|_| path)
            })
            .collect();
        let omitted = self.workspace.files.len().saturating_sub(room.seen.len());
        let is_listed = omitted == listed.len();
        let note = match (omitted, is_listed) {
            | (0, _) => "Every loaded file is included.".to_owned(),
            | (_, true) => format!("{omitted} loaded files are listed by path only. Use read_file or search_files for their content."),
            | (_, false) => {
                format!(
                    "{omitted} loaded files are left out, {} of them listed by path. Use list_files, search_files and read_file.",
                    listed.len()
                )
            }
        };
        let unread = match forgotten {
            | 0 => String::new(),
            | count => format!(" {count} of your oldest notes are left out."),
        };
        json!({
            "view": {
                "page": self.page,
                "focus": self.focus.describe(self, portfolio),
                "selected_file": self.workspace.selected,
            },
            "loaded": {
                "files": self.workspace.files.len(),
                "validated_activities": self.workspace.activities().len(),
                "plans": portfolio.plans.len(),
            },
            "your_notes": known,
            "focus": focus,
            "unsaved_changes": unsaved,
            "related": related,
            "data": data,
            "other_files": listed,
            "completeness": format!("{note}{unread}"),
        })
    }
}
impl Workbench {
    /// The workspace as the person has it in front of them now, as ZON of at most `budget` bytes.
    pub(crate) fn describe(&self, sent: Option<&str>, budget: usize) -> String {
        let workspace = self.workspace.peek();
        let drafts = workspace.current_drafts(&self.sessions.drafts());
        let page = self.page();
        let scene = Scene {
            drafts: &drafts,
            focus: self.focus(&page),
            notes: &self.notes.peek(),
            page: &page,
            sent,
            workspace: &workspace,
        };
        scene.describe(budget)
    }
    /// What the person has open: the details drawer, else the graph's selection, the file in the editor or the selected file.
    pub(crate) fn focus(&self, page: &str) -> Focus {
        let drawer = self.drawer.peek();
        let selected = || self.workspace.peek().selected.clone();
        let opened = drawer.as_ref().map(|detail| match (detail.plan_id(), detail.paths()) {
            | (Some(plan), _) => Focus::Plan(plan.to_owned()),
            | (None, paths) if paths.is_empty() => Focus::Entity(detail.title().to_owned()),
            | (None, paths) => Focus::Files(detail.title().to_owned(), paths),
        });
        let file = |path: String| Focus::Files(path.clone(), vec![path]);
        let shown = match page {
            | "dashboard" | "geospatial" | "home" | "planning" | "portfolio" => None,
            | "graph" => research_graph::selected().map(Focus::Entity),
            | "review" => self.sessions.edited_path().or_else(selected).map(file),
            | _ => selected().map(file),
        };
        opened.or(shown).unwrap_or_default()
    }
    /// What `describe` gives without a file sent on its own. A component that shows it is drawn again when the content changes.
    pub(crate) fn preview(&self, budget: usize) -> String {
        let _ = (self.drawer.read(), self.notes.read(), self.workspace.read());
        self.describe(None, budget)
    }
}
/// Label of the entity in the research graph, or `name` itself when it has none.
fn entity_label(workspace: &Workspace, name: &str) -> String {
    let graph = project(workspace).unwrap_or_default();
    let node = graph.nodes.into_iter().find(|candidate| candidate.id == name);
    node.map_or_else(|| clipped(name, 256).to_owned(), |known| known.label)
}
/// The selected JSON file, when the workspace holds no current validation of it.
pub(crate) fn unvalidated_selection(workspace: &Workspace) -> Option<SuppliedFile> {
    workspace
        .selected_file()
        .filter(|file| !workspace.is_validated(&file.path) && MimeType::from(file.path.as_str()).is_json())
        .cloned()
}
/// Runs the portable research-activity validation on `content`; `None` outside the browser or on an operation error.
pub(crate) fn validate_activity(content: &str) -> Option<Value> {
    let request = Request {
        input: content.to_owned(),
        ..example_request(Tool::Activity)
    };
    run(Tool::Activity, &request).ok()
}

#[cfg(test)]
mod tests;
