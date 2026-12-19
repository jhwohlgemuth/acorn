//! Plan and phase bookmarks kept in browser local storage and listed on Planning > Overview.
use super::{TabType, WikiScope};
use crate::details::{self, Detail};
use crate::ui::{Icon, Route};
use crate::view_memory;
use acorn_schema::planning::{Phase, Plan};
use acorn_web::session::Workspace;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

/// Most bookmarks kept; saving more drops the oldest.
pub(crate) const BOOKMARK_LIMIT: usize = 200;
/// Local storage key holding Planning bookmarks; Settings and Delete all data remove it.
pub(crate) const BOOKMARK_STORAGE: &str = "acorn.planning.bookmarks.v1";
/// Largest saved value read back; anything bigger is treated as corrupt.
const BOOKMARK_STORAGE_LIMIT: usize = 64 * 1024;
/// One bookmarked plan, or one phase of it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Bookmark {
    /// Phase identifier; absent for a whole-plan bookmark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) phase: Option<String>,
    /// Plan identifier.
    pub(crate) plan: String,
}
/// Saved bookmarks, newest first and without duplicates.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Bookmarks(Vec<Bookmark>);
/// A bookmark matched against the loaded portfolio.
enum Target<'a> {
    /// The bookmarked phase of a loaded plan.
    Phase(&'a Plan, &'a Phase),
    /// A loaded plan.
    Plan(&'a Plan),
    /// A plan or phase that is not in the loaded workspace.
    Missing,
}
impl Bookmark {
    /// Bookmark for one phase of a plan.
    pub(crate) fn phase(plan: &str, phase: &str) -> Self {
        Self {
            phase: Some(phase.to_owned()),
            plan: plan.to_owned(),
        }
    }
    /// Bookmark for a whole plan.
    pub(crate) fn plan(plan: &str) -> Self {
        Self {
            phase: None,
            plan: plan.to_owned(),
        }
    }
    /// Visible name used when the bookmark no longer matches a loaded plan or phase.
    pub(crate) fn label(&self) -> String {
        match &self.phase {
            | Some(phase) => format!("{phase} · {}", self.plan),
            | None => self.plan.clone(),
        }
    }
    fn target<'a>(&self, plans: &'a [Plan]) -> Target<'a> {
        let plan = plans.iter().find(|plan| plan.id.as_str() == self.plan);
        let phase = plan
            .zip(self.phase.as_deref())
            .and_then(|(plan, id)| plan.phases.iter().find(|phase| phase.id.to_string() == id));
        match (plan, self.phase.is_some(), phase) {
            | (Some(plan), false, _) => Target::Plan(plan),
            | (Some(plan), true, Some(phase)) => Target::Phase(plan, phase),
            | _ => Target::Missing,
        }
    }
}
impl Bookmarks {
    /// Whether `bookmark` is saved.
    pub(crate) fn contains(&self, bookmark: &Bookmark) -> bool {
        self.0.contains(bookmark)
    }
    /// Remove every saved bookmark from browser storage; false when storage refuses.
    pub(crate) fn forget() -> bool {
        view_memory::forget(BOOKMARK_STORAGE)
    }
    /// Whether no bookmark is saved.
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// Saved bookmarks, newest first.
    pub(crate) fn iter(&self) -> core::slice::Iter<'_, Bookmark> {
        self.0.iter()
    }
    /// Number of saved bookmarks.
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }
    /// Bookmarks saved in browser storage; missing or unreadable storage is no bookmarks.
    pub(crate) fn load() -> Self {
        view_memory::remembered_raw(BOOKMARK_STORAGE, BOOKMARK_STORAGE_LIMIT)
            .map(|raw| Self::parse(&raw))
            .unwrap_or_default()
    }
    /// Bookmarks read from saved JSON, keeping the first of any duplicates and at most [`BOOKMARK_LIMIT`]; anything
    /// unreadable is no bookmarks.
    pub(crate) fn parse(raw: &str) -> Self {
        let saved = serde_json::from_str::<Vec<Bookmark>>(raw).unwrap_or_default();
        let unique = saved.into_iter().fold(Vec::new(), |mut kept: Vec<Bookmark>, bookmark| {
            if !kept.contains(&bookmark) {
                kept.push(bookmark);
            }
            kept
        });
        Self(unique.into_iter().take(BOOKMARK_LIMIT).collect())
    }
    /// Write these bookmarks to browser storage; storage failures are ignored.
    pub(crate) fn save(&self) {
        view_memory::remember_raw(BOOKMARK_STORAGE, &self.to_json());
    }
    /// JSON array saved in browser storage.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_else(|_| "[]".to_owned())
    }
    /// These bookmarks with `bookmark` removed when saved, otherwise added first.
    pub(crate) fn toggled(&self, bookmark: Bookmark) -> Self {
        let saved = self.contains(&bookmark);
        let rest: Vec<Bookmark> = self.0.iter().filter(|existing| **existing != bookmark).cloned().collect();
        let added = (!saved).then_some(bookmark);
        Self(added.into_iter().chain(rest).take(BOOKMARK_LIMIT).collect())
    }
}
/// Overview section listing saved bookmarks, hidden when there are none. Each entry opens its plan details or its phase in the Phase Tracker; an
/// entry whose plan or phase is not loaded keeps its name and can be removed.
#[component]
pub(crate) fn BookmarkList() -> Element {
    let bookmarks = use_context::<Signal<Bookmarks>>();
    let scope = use_context::<WikiScope>();
    let workspace = use_context::<Signal<Workspace>>();
    let drawer = use_context::<Signal<Option<Detail>>>();
    let nav = use_navigator();
    let projection = scope.all.read();
    let plans = &projection.portfolio.plans;
    let saved = bookmarks.read().clone();
    let count = saved.len();
    let entry = |bookmark: &Bookmark| {
        let key = bookmark.label();
        let body = match bookmark.target(plans) {
            | Target::Plan(plan) => {
                let target = plan.id.to_string();
                rsx! {
                    button { r#type: "button", class: "planning-bookmark-open", "aria-haspopup": "dialog", title: "Open plan details", onclick: move |_| {
                        let snapshot = workspace.peek();
                        if let Some(found) = snapshot.planning().portfolio.plans.iter().find(|plan| plan.id.as_str() == target) { details::open(drawer, Detail::plan(found, &snapshot)); }
                        nav.push(Route::Planning { ptab: TabType::Overview.name().into(), pplan: target.clone(), pphase: String::new() });
                    },
                        span { class: "planning-kind", "Plan" }
                        strong { "{plan.title()}" }
                    }
                }
            }
            | Target::Phase(plan, phase) => {
                let target = (plan.id.to_string(), phase.id.to_string());
                rsx! {
                    button { r#type: "button", class: "planning-bookmark-open", title: "Show this phase in the Phase Tracker", onclick: move |_| {
                        let (pplan, pphase) = target.clone();
                        nav.push(Route::Planning { ptab: TabType::Phases.name().into(), pplan, pphase });
                    },
                        span { class: "planning-kind", "Phase" }
                        strong { "{phase.id}" }
                        span { "{phase.title}" }
                        span { class: "small muted", "{plan.title()}" }
                    }
                }
            }
            | Target::Missing => rsx! {
                span { class: "planning-bookmark-open planning-bookmark-missing", Icon { name: "alert" } span { "{key}" } span { class: "small muted", "Not in the loaded workspace" } }
            },
        };
        rsx! {
            li { key: "{key}", class: "planning-bookmark",
                {body}
                BookmarkToggle { bookmark: bookmark.clone(), label: key.clone() }
            }
        }
    };
    rsx! {
        if !saved.is_empty() {
            details { class: "planning-group planning-bookmark-group", open: true,
                summary { title: "Show or hide bookmarks",
                    h3 { span { class: "planning-group-name", Icon { name: "bookmark" } "Bookmarks" } span { class: "planning-column-count", "{count}" } }
                }
                ol { class: "planning-bookmarks", "aria-label": "Bookmarks", for bookmark in saved.iter() { {entry(bookmark)} } }
            }
        }
    }
}
/// Pressed-state button that saves or removes one bookmark; renders nothing outside the Planning page.
#[component]
pub(crate) fn BookmarkToggle(bookmark: Bookmark, label: String) -> Element {
    let bookmarks = try_use_context::<Signal<Bookmarks>>();
    let saved = bookmarks.is_some_and(|bookmarks| bookmarks.read().contains(&bookmark));
    let title = if saved { "Remove bookmark" } else { "Bookmark" };
    match bookmarks {
        | Some(mut bookmarks) => rsx! {
            button { r#type: "button", class: "copy-code editor-icon-action planning-bookmark-toggle", "aria-pressed": saved, "aria-label": "Bookmark {label}", title: "{title}",
                onclick: move |event: MouseEvent| {
                    event.stop_propagation();
                    let next = bookmarks.peek().toggled(bookmark.clone());
                    next.save();
                    bookmarks.set(next);
                },
                Icon { name: "bookmark" }
            }
        },
        | None => rsx! {},
    }
}
