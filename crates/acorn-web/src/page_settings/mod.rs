//! Each page's Settings section: what people chose in it and whether it is open, kept in browser local storage.
//!
//! Only what differs from the defaults is saved, so a section with nothing saved has nothing to reset.
//! Text that belongs to one document, such as tool input and import seeds, is never saved here.
use crate::ui::Icon;
use crate::view_memory;
use acorn_schema::browser_storage::{self, SavedSection, SavedSections};
use acorn_schema::util::constants::workspace::keys::SETTINGS_PAGES;
use acorn_schema::util::constants::workspace::storage::{SECTIONS_LIMIT, VALUE_LIMIT};
use acorn_web::operations::Tool;
use acorn_web::search::SearchOptions;
use dioxus::prelude::*;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{Map, Value};

/// Text setting that a link can also set, so it is saved only when people choose it themselves.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct LinkedSetting {
    name: &'static str,
    settings: SectionSettings,
    /// Text in use. Setting it, as a link does, leaves what is saved alone.
    pub(crate) value: Signal<String>,
}
/// Settings section of a page, tab or result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum PageSection {
    /// Portfolio dashboard.
    Dashboard,
    /// Desktop export.
    Export,
    /// Graph page, beside the diagram.
    Graph,
    /// Entities tab of the Graph page.
    GraphEntities,
    /// Relationships tab of the Graph page.
    GraphRelationships,
    /// Tag filter of the Phase Tracker.
    PhaseTags,
    /// Tag filter of the Planning overview.
    PlanTags,
    /// Planning graph.
    PlanningGraph,
    /// Planning overview.
    PlanningOverview,
    /// Phase Tracker.
    PlanningPhases,
    /// Planning search.
    PlanningSearch,
    /// Tag filter of Portfolio.
    PortfolioTags,
    /// Results of a tool.
    Results(Tool),
    /// The review tools, which share one form.
    Review,
    /// Input of any other tool.
    Tool(Tool),
}
/// Settings sections, shared by every page of this window.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct PageSettings {
    /// Values in use that differ from their defaults, also when the browser cannot save them.
    changed: Signal<Vec<(PageSection, &'static str)>>,
    saved: Signal<SavedSettings>,
}
/// Every saved section by its identifier.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(transparent)]
pub(crate) struct SavedSettings(SavedSections);
/// One section on the page being shown: a source of signals that save themselves and go back to their defaults together.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SectionSettings {
    page: PageSettings,
    resets: Signal<usize>,
    section: PageSection,
}
impl From<Tool> for PageSection {
    fn from(tool: Tool) -> Self {
        match tool {
            | Tool::Fair | Tool::Readability | Tool::Standard => Self::Review,
            | _ => Self::Tool(tool),
        }
    }
}
impl LinkedSetting {
    /// Use `value` and save it as this person's choice.
    pub(crate) fn choose(mut self, value: String) {
        self.settings.save(self.name, &value, &String::new());
        self.value.set(value);
    }
}
impl PageSettings {
    /// Forget every saved section; false when browser storage refuses.
    pub(crate) fn clear(mut self) -> bool {
        self.saved.set(SavedSettings::default());
        view_memory::forget(SETTINGS_PAGES)
    }
    /// Forget what people searched for in every section and keep their other choices; false when browser storage refuses.
    pub(crate) fn forget_searches(self) -> bool {
        self.update(SavedSettings::without_searches);
        let stored = SavedSettings::load();
        stored.clone().without_searches() == stored
    }
    pub(crate) fn load() -> Self {
        Self {
            changed: Signal::new(Vec::new()),
            saved: Signal::new(SavedSettings::load()),
        }
    }
    /// Note whether the value called `name` differs from its default.
    fn mark(mut self, section: PageSection, name: &'static str, changed: bool) {
        let value = (section, name);
        if self.changed.peek().contains(&value) != changed {
            self.changed.with_mut(|values| {
                values.retain(|other| *other != value);
                values.extend(changed.then_some(value));
            });
        }
    }
    /// Save a change on top of what is stored now, so windows keep each other's choices.
    fn update(mut self, change: impl FnOnce(SavedSettings) -> SavedSettings) {
        let stored = SavedSettings::load();
        let next = change(stored.clone());
        if next != stored {
            next.store();
        }
        if *self.saved.peek() != next {
            self.saved.set(next);
        }
    }
}
impl SavedSettings {
    /// Whether `section` has a value that differs from its default.
    fn is_changed(&self, section: PageSection) -> bool {
        self.0.get(&section.id()).is_some_and(|saved| !saved.values.is_empty())
    }
    /// Saved open state of `section`, if it differs from how the section starts.
    fn is_open(&self, section: PageSection) -> Option<bool> {
        self.0.get(&section.id()).and_then(|saved| saved.open)
    }
    /// Sections saved in this browser; anything unreadable counts as nothing saved.
    pub(crate) fn load() -> Self {
        view_memory::remembered_raw(SETTINGS_PAGES, SECTIONS_LIMIT)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }
    fn parse(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_default()
    }
    fn store(&self) {
        let text = serde_json::to_string(self).ok().filter(|text| text.len() <= SECTIONS_LIMIT);
        match text {
            | _ if self.0.is_empty() => {
                view_memory::forget(SETTINGS_PAGES);
            }
            | Some(text) => view_memory::remember_raw(SETTINGS_PAGES, &text),
            | None => {}
        }
    }
    /// Saved value called `name`, when it still reads as a `T`.
    fn value<T: DeserializeOwned>(&self, section: PageSection, name: &str) -> Option<T> {
        let saved = self.0.get(&section.id()).and_then(|saved| saved.values.get(name));
        saved.and_then(|value| serde_json::from_value(value.clone()).ok())
    }
    /// Every saved value of `section` by name.
    pub(crate) fn values(&self, section: PageSection) -> Map<String, Value> {
        self.0.get(&section.id()).map(|saved| saved.values.clone()).unwrap_or_default()
    }
    /// Change one section, dropping it once nothing is left to save.
    fn with(mut self, section: PageSection, change: impl FnOnce(&mut SavedSection)) -> Self {
        let id = section.id();
        let mut saved = self.0.remove(&id).unwrap_or_default();
        change(&mut saved);
        if saved != SavedSection::default() {
            self.0.insert(id, saved);
        }
        self
    }
    fn with_open(self, section: PageSection, open: Option<bool>) -> Self {
        self.with(section, |saved| saved.open = open)
    }
    /// Save `value` as `name`; a value that is `None` or too long is left out.
    fn with_value(self, section: PageSection, name: &str, value: Option<Value>) -> Self {
        let kept = value.filter(|value| value.to_string().len() <= VALUE_LIMIT);
        self.with(section, |saved| match kept {
            | Some(value) => {
                saved.values.insert(name.to_owned(), value);
            }
            | None => {
                saved.values.remove(name);
            }
        })
    }
    /// These sections without what people searched for.
    fn without_searches(self) -> Self {
        Self(browser_storage::without_searches(self.0))
    }
}
impl PageSection {
    /// Name of the section in storage; changing one forgets what people saved under it.
    fn id(self) -> String {
        match self {
            | Self::Dashboard => "portfolio.dashboard".into(),
            | Self::Export => "desktop.export".into(),
            | Self::Graph => "graph.diagram".into(),
            | Self::GraphEntities => "graph.entities".into(),
            | Self::GraphRelationships => "graph.relationships".into(),
            | Self::PhaseTags => "planning.phase-tags".into(),
            | Self::PlanTags => "planning.plan-tags".into(),
            | Self::PlanningGraph => "planning.graph".into(),
            | Self::PlanningOverview => "planning.overview".into(),
            | Self::PlanningPhases => "planning.phases".into(),
            | Self::PlanningSearch => "planning.search".into(),
            | Self::PortfolioTags => "portfolio.tags".into(),
            | Self::Results(tool) => format!("results.{}", tool.slug()),
            | Self::Review => "tool.review".into(),
            | Self::Tool(tool) => format!("tool.{}", tool.slug()),
        }
    }
    /// What the section's Reset button says it resets.
    fn label(self) -> &'static str {
        match self {
            | Self::Dashboard => "dashboard settings",
            | Self::Export => "export settings",
            | Self::Graph | Self::PlanningGraph => "graph settings",
            | Self::GraphEntities => "entity settings",
            | Self::GraphRelationships => "relationship settings",
            | Self::PhaseTags | Self::PlanTags | Self::PortfolioTags => "tag settings",
            | Self::PlanningOverview | Self::PlanningPhases | Self::PlanningSearch => "planning settings",
            | Self::Results(_) => "result settings",
            | Self::Review | Self::Tool(_) => "input settings",
        }
    }
    /// The settings of this section, for the component that shows them.
    pub(crate) fn use_settings(self) -> SectionSettings {
        let page = use_context::<PageSettings>();
        let resets = use_signal(|| 0);
        SectionSettings { page, resets, section: self }
    }
}
impl SectionSettings {
    /// Forget the values saved here, for a form that puts its own fields back.
    pub(crate) fn forget(self) {
        self.page.update(|saved| saved.with(self.section, |saved| saved.values.clear()));
    }
    /// Whether a value is saved here, or is in use without being saved.
    pub(crate) fn is_changed(self) -> bool {
        let in_use = self.page.changed.read().iter().any(|(section, _)| *section == self.section);
        in_use || self.page.saved.read().is_changed(self.section)
    }
    /// Save the settings that people changed in a form, leaving out those that are back to their `defaults`.
    pub(crate) fn record(self, changes: Map<String, Value>, defaults: &Map<String, Value>) {
        self.page.update(|saved| {
            changes.into_iter().fold(saved, |saved, (name, value)| {
                let kept = (defaults.get(&name) != Some(&value)).then_some(value);
                saved.with_value(self.section, &name, kept)
            })
        });
    }
    /// Put every value of this section back to its default and forget what was saved, including settings that no longer exist.
    pub(crate) fn reset(mut self) {
        self.forget();
        let next = self.resets.peek().wrapping_add(1);
        self.resets.set(next);
    }
    /// Save `value` as `name`, unless it is the default.
    fn save<T: PartialEq + Serialize>(self, name: &'static str, value: &T, default: &T) {
        let changed = (value != default).then(|| serde_json::to_value(value).ok()).flatten();
        self.page.update(|saved| saved.with_value(self.section, name, changed));
    }
    /// One of `choices`; a saved choice that no longer exists gives `fallback`.
    pub(crate) fn use_choice(self, name: &'static str, choices: &'static [&'static str], fallback: &'static str) -> Signal<&'static str> {
        let restore = move |saved: &SavedSettings| {
            let chosen = saved.value::<String>(self.section, name);
            choices.iter().copied().find(|choice| chosen.as_deref() == Some(*choice))
        };
        self.use_saved(name, restore, fallback)
    }
    /// Text that starts as people left it and that a link can also set; it is empty by default.
    pub(crate) fn use_linked(self, name: &'static str) -> LinkedSetting {
        let value = self.use_restored(name, |saved| saved.value(self.section, name), String::new());
        LinkedSetting { name, settings: self, value }
    }
    /// Run `reset` when this section is reset.
    fn use_reset(self, mut reset: impl FnMut() + 'static) {
        let mut seen = use_signal(|| *self.resets.peek());
        use_effect(move || {
            let count = (self.resets)();
            if count != *seen.peek() {
                seen.set(count);
                reset();
            }
        });
    }
    fn use_restored<T: Clone + PartialEq + 'static>(
        self,
        name: &'static str,
        restore: impl FnOnce(&SavedSettings) -> Option<T>,
        fallback: T,
    ) -> Signal<T> {
        let value = use_signal(|| restore(&SavedSettings::load()).unwrap_or_else(|| fallback.clone()));
        self.use_tracked(name, value, fallback);
        value
    }
    fn use_saved<T: Clone + PartialEq + Serialize + 'static>(
        self,
        name: &'static str,
        restore: impl FnOnce(&SavedSettings) -> Option<T>,
        fallback: T,
    ) -> Signal<T> {
        let value = self.use_restored(name, restore, fallback.clone());
        use_effect(move || self.save(name, &*value.read(), &fallback));
        value
    }
    /// Text of a search field and how it matches.
    pub(crate) fn use_search(self) -> (Signal<String>, Signal<SearchOptions>) {
        let query = self.use_value("query", String::new());
        let options = self.use_value("searchOptions", SearchOptions::default());
        (query, options)
    }
    /// Let this section's Reset button cover `value`, which something else saves, so that it goes back to `fallback` with the others.
    pub(crate) fn use_tracked<T: Clone + PartialEq + 'static>(self, name: &'static str, mut value: Signal<T>, fallback: T) {
        let default = fallback.clone();
        use_effect(move || self.page.mark(self.section, name, *value.read() != default));
        self.use_reset(move || value.set(fallback.clone()));
    }
    /// A value that is saved as people change it and restored on their next visit.
    pub(crate) fn use_value<T: Clone + DeserializeOwned + PartialEq + Serialize + 'static>(self, name: &'static str, fallback: T) -> Signal<T> {
        self.use_saved(name, move |saved| saved.value(self.section, name), fallback)
    }
}
/// Collapsible Settings section that opens as people left it and ends with a Reset button.
///
/// `badge` follows the title.
/// `changed` and `onreset` are for sections that do more than put their values back, and `resettable` is off where the content has a reset of its own.
#[component]
pub(crate) fn SettingsSection(
    settings: SectionSettings,
    class: &'static str,
    #[props(default = VNode::empty())] badge: Element,
    #[props(default)] changed: Option<bool>,
    #[props(default)] onreset: Option<EventHandler<()>>,
    #[props(default)] open: bool,
    #[props(default = true)] resettable: bool,
    children: Element,
) -> Element {
    let section = settings.section;
    let restored = move |section: PageSection| SavedSettings::load().is_open(section).unwrap_or(open);
    let mut shown = use_signal(|| restored(section));
    // Moving between tools can keep this component and change only its section.
    use_effect(use_reactive((&section,), move |(section,)| {
        let next = restored(section);
        if *shown.peek() != next {
            shown.set(next);
        }
    }));
    let is_changed = changed.unwrap_or_else(|| settings.is_changed());
    let label = section.label();
    rsx! {
        details { class, open: shown(),
            summary { onclick: move |event| {
                    event.prevent_default();
                    let next = !shown();
                    shown.set(next);
                    settings.page.update(|saved| saved.with_open(section, (next != open).then_some(next)));
                },
                Icon { name: "settings" } "Settings" {badge}
            }
            {children}
            if resettable {
                div { class: "page-settings-reset",
                    button { r#type: "button", disabled: !is_changed, "aria-label": "Reset {label}", title: if is_changed { "Go back to the default {label}" } else { "Nothing to reset" },
                        onclick: move |_| match onreset {
                            | Some(onreset) => onreset.call(()),
                            | None => settings.reset(),
                        },
                        Icon { name: "reset" } "Reset"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
