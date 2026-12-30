//! Bookmarks kept in browser local storage: plans and phases listed on Planning > Overview, and research activities
//! listed on Portfolio, each drawn like its source. A bookmark whose source is hidden or not loaded stays saved, but is
//! neither listed nor counted until the source is back.
use super::overview::Row;
use crate::ui::Icon;
use crate::view_memory;
use acorn_schema::planning::{Phase, Plan};
use acorn_schema::util::constants::workspace::keys::{BOOKMARKS_PLANNING, BOOKMARKS_PORTFOLIO};
use acorn_schema::util::constants::workspace::storage::BOOKMARKS_LIMIT;
use dioxus::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Most bookmarks kept; saving more drops the oldest.
pub(crate) const BOOKMARK_LIMIT: usize = 200;
/// Saved Portfolio activity bookmarks.
pub(crate) type ActivityBookmarks = BookmarkList<ActivityBookmark>;
/// Saved Planning bookmarks.
pub(crate) type Bookmarks = BookmarkList<Bookmark>;
/// One bookmarked research activity, named by its workspace path.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ActivityBookmark {
    /// Workspace path of the activity file.
    pub(crate) activity: String,
}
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
/// Saved bookmarks of one kind, newest first and without duplicates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct BookmarkList<T>(Vec<T>);
/// A bookmark matched against the loaded portfolio.
pub(crate) enum Target<'a> {
    /// The bookmarked phase of a loaded plan.
    Phase(&'a Plan, &'a Phase),
    /// A loaded plan.
    Plan(&'a Plan),
}
/// Something that can be bookmarked, saved under its own local storage key.
pub(crate) trait Bookmarkable: Clone + DeserializeOwned + PartialEq + Serialize + 'static {
    /// Local storage key holding this kind of bookmark.
    const STORAGE: &'static str;
}
impl ActivityBookmark {
    /// Bookmark for the activity at `path`.
    pub(crate) fn new(path: &str) -> Self {
        Self { activity: path.to_owned() }
    }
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
    /// Match against `plans`; nothing when the plan or phase is not among them.
    pub(crate) fn target<'a>(&self, plans: &'a [Plan]) -> Option<Target<'a>> {
        let plan = plans.iter().find(|plan| plan.id.as_str() == self.plan);
        let phase = plan
            .zip(self.phase.as_deref())
            .and_then(|(plan, id)| plan.phases.iter().find(|phase| phase.id.to_string() == id));
        match (plan, self.phase.is_some(), phase) {
            | (Some(plan), false, _) => Some(Target::Plan(plan)),
            | (Some(plan), true, Some(phase)) => Some(Target::Phase(plan, phase)),
            | _ => None,
        }
    }
}
impl Bookmarkable for ActivityBookmark {
    const STORAGE: &'static str = BOOKMARKS_PORTFOLIO;
}
impl Bookmarkable for Bookmark {
    const STORAGE: &'static str = BOOKMARKS_PLANNING;
}
impl BookmarkList<Bookmark> {
    /// Bookmarks to list on Overview, in the order of `shown` (the plan rows after Settings, sort and direction):
    /// a plan's own bookmark before its phases, saved order among equals.
    /// Bookmarks whose plan the Settings hide are left out, as are those with no target in `plans`, which holds the plans
    /// of the wikis that are shown, and phases of proposed plans, which have no card.
    pub(crate) fn arranged(&self, plans: &[Plan], shown: &[Row<'_>]) -> Vec<&Bookmark> {
        let at = |plan: &Plan| shown.iter().position(|row| row.plan.id == plan.id);
        let mut kept = self
            .0
            .iter()
            .filter_map(|bookmark| {
                let place = match bookmark.target(plans) {
                    | Some(Target::Phase(plan, _)) if plan.is_executable() => at(plan).map(|index| (index, 1)),
                    | Some(Target::Plan(plan)) => at(plan).map(|index| (index, 0)),
                    | _ => None,
                };
                place.map(|place| (place, bookmark))
            })
            .collect::<Vec<_>>();
        kept.sort_by_key(|(place, _)| *place);
        kept.into_iter().map(|(_, bookmark)| bookmark).collect()
    }
}
impl<T: Bookmarkable> BookmarkList<T> {
    /// Whether `bookmark` is saved.
    pub(crate) fn contains(&self, bookmark: &T) -> bool {
        self.0.contains(bookmark)
    }
    /// Remove every saved bookmark of this kind from browser storage; false when storage refuses.
    pub(crate) fn forget() -> bool {
        view_memory::forget(T::STORAGE)
    }
    /// Saved bookmarks, newest first.
    pub(crate) fn iter(&self) -> core::slice::Iter<'_, T> {
        self.0.iter()
    }
    /// Bookmarks saved in browser storage; missing or unreadable storage is no bookmarks.
    pub(crate) fn load() -> Self {
        view_memory::remembered_raw(T::STORAGE, BOOKMARKS_LIMIT)
            .map(|raw| Self::parse(&raw))
            .unwrap_or_default()
    }
    /// Bookmarks read from saved JSON, keeping the first of any duplicates and at most [`BOOKMARK_LIMIT`]; anything
    /// unreadable is no bookmarks.
    pub(crate) fn parse(raw: &str) -> Self {
        let saved = serde_json::from_str::<Vec<T>>(raw).unwrap_or_default();
        let unique = saved.into_iter().fold(Vec::new(), |mut kept: Vec<T>, bookmark| {
            if !kept.contains(&bookmark) {
                kept.push(bookmark);
            }
            kept
        });
        Self(unique.into_iter().take(BOOKMARK_LIMIT).collect())
    }
    /// These bookmarks with `from` pointing to `to` in the same place, or removed when `to` is `None`.
    pub(crate) fn replaced(&self, from: &T, to: Option<&T>) -> Self {
        let kept = self.0.iter().filter(|saved| !self.contains(from) || Some(*saved) != to);
        let moved = kept.filter_map(|saved| if saved == from { to } else { Some(saved) });
        Self(moved.cloned().collect())
    }
    /// Write these bookmarks to browser storage; storage failures are ignored.
    pub(crate) fn save(&self) {
        view_memory::remember_raw(T::STORAGE, &self.to_json());
    }
    /// JSON array saved in browser storage.
    pub(crate) fn to_json(&self) -> String {
        serde_json::to_string(&self.0).unwrap_or_else(|_| "[]".to_owned())
    }
    /// These bookmarks with `bookmark` removed when saved, otherwise added first.
    pub(crate) fn toggled(&self, bookmark: T) -> Self {
        let saved = self.contains(&bookmark);
        let rest: Vec<T> = self.0.iter().filter(|existing| **existing != bookmark).cloned().collect();
        let added = (!saved).then_some(bookmark);
        Self(added.into_iter().chain(rest).take(BOOKMARK_LIMIT).collect())
    }
}
impl<T> Default for BookmarkList<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}
/// Overview section listing saved bookmarks; `children` are the entries, each drawn as it is where it came from:
/// an Overview row for a plan or Epic and a Phase Tracker card for a phase. `layout` is the Overview's List or Cards choice.
#[component]
pub(crate) fn BookmarkGroup(count: usize, layout: String, children: Element) -> Element {
    rsx! {
        details { class: "planning-group planning-bookmark-group", open: true,
            summary { title: "Show or hide bookmarks",
                h3 { span { class: "planning-group-name", Icon { name: "bookmark" } "Bookmarks" } span { class: "planning-column-count", "{count}" } }
            }
            ol { class: "planning-plans planning-bookmarks", "data-layout": "{layout}", "aria-label": "Bookmarks", {children} }
        }
    }
}
/// Pressed-state button that saves or removes one bookmark; renders nothing without the app's bookmark context.
/// `class` replaces the default compact icon-button styling.
#[component]
pub(crate) fn BookmarkToggle<T: Bookmarkable>(bookmark: T, label: String, class: Option<String>) -> Element {
    let bookmarks = try_use_context::<Signal<BookmarkList<T>>>();
    let saved = bookmarks.is_some_and(|bookmarks| bookmarks.read().contains(&bookmark));
    let title = if saved { "Remove bookmark" } else { "Bookmark" };
    let look = class.unwrap_or_else(|| "copy-code editor-icon-action".to_owned());
    match bookmarks {
        | Some(mut bookmarks) => rsx! {
            button { r#type: "button", class: "{look} planning-bookmark-toggle", "aria-pressed": saved, "aria-label": "Bookmark {label}", title: "{title}",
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
