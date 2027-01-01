use crate::abbreviation::Abbreviated;
use crate::local_file::{use_created_sources, FileButtons, FilePlace};
use crate::location::annotate;
use crate::media::ImageCarousel;
use crate::planning::{self, detail::render::Passages};
use crate::presentations::PresentationButton;
use crate::results::ResultView;
use crate::script;
use crate::slideshow::{FullScreenButton, Slideshow};
use crate::syntax::{CodeBlock, CodeEditor};
use crate::tabs::{TabItem, TabPanels, Tabs};
use crate::ui::{Icon, Route, ScrollTopButton, SegmentedChoice, ToolSessions};
use acorn_core::util::MimeType;
use acorn_schema::planning::Plan;
use acorn_schema::standard::rads::aspect::{AspectAttribute, AspectFramework, Data};
use acorn_web::research_index::Project;
use acorn_web::util::constants::media::{EXPAND_ID, IMAGES_ID, RENDER_VIEWS, SLIDESHOW_ID};
use acorn_web::{
    deck::DeckSelection,
    geospatial::Marker,
    media::{DroneRenders, Slide},
    operations::Tool,
    presentation::text,
    session::{self, SuppliedFile, Workspace},
    source_name::source_key,
};
use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use bon::Builder;
use case::CaseExt;
use dioxus::prelude::*;
use serde_json::Value;
use strum::IntoEnumIterator;

/// One details drawer tab; [`DetailTab::name`] is the stable element ID suffix.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum DetailTab {
    /// Validation results for a file or organization.
    Checks,
    /// Plan facts and the rendered plan document.
    Plan,
    /// File, finding, project or organization overview; the default tab.
    #[default]
    Preview,
    /// Plan relations and related research.
    Related,
    /// Read-only source text.
    Source,
}
#[derive(Builder, Clone, PartialEq)]
#[builder(start_fn = init, on(String, into))]
pub(crate) struct Detail {
    title: String,
    subtitle: String,
    #[builder(default)]
    source: String,
    #[builder(default)]
    filename: String,
    language: String,
    path: Option<String>,
    value: Option<Value>,
    checks: Option<Value>,
    #[builder(default = Tool::Activity)]
    tool: Tool,
    finding: Option<Value>,
    marker: Option<Marker>,
    project: Option<Project>,
    /// Plan or Epic identifier, drawn by [`crate::planning::detail::PlanDetail`].
    plan: Option<String>,
}
/// Which detail a picked drawer tab belongs to: its title, path and plan, without its contents.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DetailKey(String, Option<String>, Option<String>);
impl From<&Detail> for DetailKey {
    fn from(detail: &Detail) -> Self {
        Self(detail.title.clone(), detail.path.clone(), detail.plan.clone())
    }
}
impl Detail {
    /// What the source preview marks: findings of the last check, then Oakley's fixes.
    fn annotations(&self, sessions: ToolSessions) -> Vec<Value> {
        let findings = self.checks.as_ref().and_then(|checks| checks["diagnostics"].as_array().cloned());
        let fixes = sessions.fix_marks(self.path(), &self.source);
        findings.into_iter().flatten().chain(fixes).collect()
    }
    pub(crate) fn file(file: &SuppliedFile, workspace: &Workspace) -> Self {
        let image = workspace.image_file(&file.path).is_some();
        let value = (!image).then(|| session::document(&file.path, &file.content)).flatten();
        let title = value
            .as_ref()
            .and_then(|value| value.get("title").and_then(Value::as_str))
            .unwrap_or(&file.path)
            .to_owned();
        Self::init()
            .title(title)
            .subtitle(workspace.source_for(&file.path).map_or_else(
                || file.path.clone(),
                |(source, relative)| {
                    format!(
                        "{} · {}/{} @ {}",
                        relative,
                        source.host,
                        source.project,
                        source.revision.chars().take(12).collect::<String>()
                    )
                },
            ))
            .maybe_source((!image).then(|| file.content.to_string()))
            .filename(file.path.rsplit('/').next().unwrap_or("source.txt"))
            .language(MimeType::from(file.path.as_str()).highlight_language().unwrap_or("auto"))
            .path(file.path.clone())
            .maybe_value(value)
            .maybe_checks(
                workspace
                    .validations
                    .get(&file.path)
                    .filter(|checks| checks["stale"] != true)
                    .cloned()
                    .map(|mut checks| {
                        annotate(&mut checks, &file.content, "json");
                        checks
                    }),
            )
            .build()
    }
    pub(crate) fn organization(marker: &Marker) -> Self {
        Self::init()
            .title(marker.name.clone())
            .subtitle("Organization · local ROR registry")
            .source(serde_json::to_string_pretty(marker).unwrap_or_default())
            .filename("organization.json")
            .language("json")
            .marker(marker.clone())
            .build()
    }
    /// Workspace path of the file this entry shows, when it shows one.
    pub(crate) fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
    /// Workspace paths of a project's activities, or of the one file shown.
    pub(crate) fn paths(&self) -> Vec<String> {
        let project = self.project.iter().flat_map(|group| group.paths.iter().cloned());
        project.chain(self.path.clone()).collect()
    }
    /// Title of the entry.
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
    /// Plan or Epic identifier when this entry shows one.
    pub(crate) fn plan_id(&self) -> Option<&str> {
        self.plan.as_deref()
    }
    /// Drawer entry for a plan or Epic; its body is drawn from the live planning projection.
    pub(crate) fn plan(plan: &Plan, workspace: &Workspace) -> Self {
        Self::init()
            .title(plan.title().to_string())
            .subtitle(format!("{} · {}/{}", planning::detail::kind_name(plan.kind), plan.root, plan.path))
            .language("markdown")
            .maybe_path(planning::detail::file(workspace, plan, &plan.path).map(|file| file.path.clone()))
            .plan(plan.id.to_string())
            .build()
    }
}
impl From<&Project> for Detail {
    fn from(project: &Project) -> Self {
        Self::from(project.clone())
    }
}
impl From<Project> for Detail {
    fn from(project: Project) -> Self {
        Self::init()
            .title(project.title.clone())
            .subtitle(format!("Project · {}", project.id))
            .language("json")
            .project(project)
            .build()
    }
}
impl DetailTab {
    /// Tabs of a file, finding or organization entry, in display order.
    const FILE: [Self; 3] = [Self::Preview, Self::Source, Self::Checks];
    /// Tabs of a plan or Epic entry, in display order.
    const PLAN: [Self; 3] = [Self::Plan, Self::Source, Self::Related];
    /// Decorative icon.
    fn icon(self) -> &'static str {
        match self {
            | Self::Checks => "check",
            | Self::Plan => "planning",
            | Self::Preview => "filecheck",
            | Self::Related => "link",
            | Self::Source => "code",
        }
    }
    /// Visible tab label.
    fn label(self) -> &'static str {
        match self {
            | Self::Checks => "Checks",
            | Self::Plan => "Plan",
            | Self::Preview => "Preview",
            | Self::Related => "Related",
            | Self::Source => "Source",
        }
    }
    /// Stable element ID suffix; Plan and Preview share the leftmost `overview` slot.
    fn name(self) -> &'static str {
        match self {
            | Self::Checks => "checks",
            | Self::Plan | Self::Preview => "overview",
            | Self::Related => "related",
            | Self::Source => "source",
        }
    }
}
#[component]
fn ActivityOverview(value: Value) -> Element {
    // What "More activity details" holds, named in its summary so readers know what opening it shows.
    let sections = value.get("sections").filter(|sections| sections.is_object());
    let areas = sections
        .and_then(|sections| sections.get("research"))
        .and_then(|research| research.get("areas"))
        .and_then(Value::as_array)
        .is_some_and(|areas| !areas.is_empty());
    let more = areas
        .then(|| "Research areas".to_owned())
        .into_iter()
        .chain(sections.into_iter().flat_map(|sections| {
            narrative_sections(sections)
                .into_iter()
                .map(|(name, _, _)| acorn_web::presentation::label(name).to_capitalized())
        }))
        .chain((!session::many(metadata(&value, "websites")).is_empty()).then(|| "Related links".to_owned()))
        .chain((!session::many(metadata(&value, "media")).is_empty()).then(|| "Media".to_owned()))
        .chain(value.get("contact").is_some_and(Value::is_object).then(|| "Contact".to_owned()))
        .collect::<Vec<_>>();
    let has_more = !more.is_empty();
    let more_summary = more.join(" · ");
    let more_unit = if more.len() == 1 { "section" } else { "sections" };
    let own = session::own_identifiers(&value).into_iter().map(|(text, _)| text);
    let entities = ["contributors", "organizations"].into_iter();
    let entities = entities.flat_map(|field| session::many(metadata(&value, field)));
    let identifiers = own
        .chain(entities.flat_map(session::entity_identifiers).map(|(_, text)| text))
        .collect::<alloc::collections::BTreeSet<_>>();
    rsx! {
        if let Some(subtitle) = value.get("subtitle").and_then(Value::as_str) { p { class: "details-description", "{subtitle}" } }
        dl { class: "details-facts",
            div { dt { "Type" } dd { "{session::activity_type(&value)}" } }
            div { dt { "Status" } dd { "{session::activity_status(&value)}" } }
        }
        if let Some(aspect) = value.get("aspect") { AspectProfile { aspect: aspect.clone() } }
        for (field, label, icon) in [("contributors", "Contributors", "users"), ("organizations", "Organizations", "globe")] {
            section { h3 { class: "details-section-title", Icon { name: icon } "{label}" span { class: "badge", "{session::many(&value[\"meta\"][field]).len()}" } }
                ul { class: "details-entities", for entity in session::many(metadata(&value, field)) {
                    li { "{entity.as_str().or_else(|| entity[\"name\"].as_str()).unwrap_or(\"Unnamed\")}" }
                } }
                if session::many(metadata(&value, field)).is_empty() { p { class: "small muted", "Not provided" } }
            }
        }
        h3 { class: "details-section-title", Icon { name: "link" } "Identifiers" span { class: "badge", "{identifiers.len()}" } }
        ul { class: "details-entities", for identifier in identifiers {
            li { if let Some(href) = identifier_href(identifier) { a { href, target: "_blank", rel: "noopener noreferrer", "{identifier}" } } else { "{identifier}" } }
        } }
        if let Some(sections) = value.get("sections").filter(|sections| sections.is_object()) {
            if let Some(focus) = sections.get("research").and_then(|research| research.get("focus")).and_then(Value::as_str) {
                h3 { class: "details-section-title", "Research focus" }
                p { class: "details-description details-lead", "{focus}" }
            }
        }
        if has_more { details { class: "card section-card activity-more",
            summary { class: "section-card-summary", title: "Show or hide more activity details",
                span { class: "section-card-mark", "aria-hidden": "true", Icon { name: "book" } }
                span { class: "activity-more-heading",
                    span { class: "section-card-title", "More activity details" }
                    span { class: "activity-more-contents", "{more_summary}" }
                }
                span { class: "section-card-meta", "{more.len()} {more_unit}" }
            }
            if let Some(sections) = value.get("sections").filter(|sections| sections.is_object()) {
                if let Some(areas) = sections.get("research").and_then(|research| research.get("areas")).and_then(Value::as_array) { if !areas.is_empty() {
                    h3 { class: "details-section-title", "Research areas" }
                    ul { class: "details-entities", for area in areas { if let Some(area) = area.as_str() { li { "{area}" } } } }
                } }
                div { class: "details-narrative",
                    for (name, paragraphs, list) in narrative_sections(sections) {
                        section { class: "details-narrative-section", "data-section": name,
                            h3 { class: "details-section-title details-narrative-title",
                                Icon { name: match name { "mission" => "compass", "challenge" => "alert", "approach" => "list", "impact" => "chart", _ => "book" } }
                                "{acorn_web::presentation::label(name)}"
                            }
                            if list { ul { class: "details-narrative-list", for paragraph in paragraphs { li { Passages { text: paragraph.to_owned() } } } } }
                            else { for paragraph in paragraphs { Passages { text: paragraph.to_owned(), class: if name == "mission" { "details-description details-lead" } else { "details-description" } } } }
                        }
                    }
                }
            }
            if !session::many(metadata(&value, "websites")).is_empty() {
                h3 { class: "details-section-title", "Related links" }
                ul { class: "details-entities", for website in session::many(metadata(&value, "websites")) {
                    if let Some(url) = website["url"].as_str().and_then(identifier_href) { li { a { href: url, target: "_blank", rel: "noopener noreferrer", "{website[\"description\"].as_str().unwrap_or(\"Website\")}" } } }
                } }
            }
            if !session::many(metadata(&value, "media")).is_empty() {
                h3 { class: "details-section-title", "Media" }
                ul { class: "details-entities", for media in session::many(metadata(&value, "media")) {
                    {let caption = media["caption"].as_str().or_else(|| media["description"].as_str()).unwrap_or("Media item"); rsx! { li {
                        if let Some(url) = media["contentUrl"].as_str().and_then(identifier_href) { a { href: url, target: "_blank", rel: "noopener noreferrer", "{caption}" } } else { "{caption}" }
                    } }}
                } }
            }
            if let Some(contact) = value.get("contact").filter(|contact| contact.is_object()) {
                h3 { class: "details-section-title", "Contact" }
                p { "{contact[\"givenName\"].as_str().unwrap_or(\"\")} {contact[\"familyName\"].as_str().unwrap_or(\"\")}" }
                if let Some(organization) = contact["organization"].as_str() { p { "{organization}" } }
                if let Some(email) = contact["email"].as_str() { if !email.is_empty() { p { a { href: "mailto:{email}", "{email}" } } } }
            }
        } }
    }
}
/// ASPECT levels beside the rose chart that presentations and exports draw, then the data the technology uses.
///
/// Pointing at a quarter, tapping it or moving the focus to it explains its level and marks its row in the legend; pointing at a row marks
/// its quarter.
#[component]
pub(crate) fn AspectProfile(aspect: Value) -> Element {
    // The marked attribute, and whether its popup is open.
    let mut marked = use_signal(|| None::<(AspectAttribute, bool)>);
    let aspect = serde_json::from_value::<AspectFramework>(aspect).unwrap_or_default();
    let levels = aspect.levels();
    let data = aspect.data.iter().flatten().filter_map(Data::summary).collect::<Vec<_>>();
    let is_marked = |attribute: AspectAttribute| marked().is_some_and(|(shown, _)| shown == attribute);
    let level_of = |attribute: AspectAttribute| levels.iter().find(|level| level.attribute == attribute);
    // A finger that is lifted leaves too, and the popup it opened has to stay.
    let unmark = move |event: Event<PointerData>| {
        if event.pointer_type() == "mouse" {
            marked.set(None);
        }
    };
    let popup = marked().filter(|(_, open)| *open).map(|(attribute, _)| (attribute, level_of(attribute)));
    rsx! {
        if !levels.is_empty() || !data.is_empty() {
            section { class: "details-aspect",
                h3 { class: "details-section-title", Icon { name: "chart" } Abbreviated { text: "ASPECT profile" } }
                div { class: "aspect-profile", style: "--aspect-disc:{AspectAttribute::DISC_COLOR}",
                    if !levels.is_empty() {
                        div { class: "aspect-figure", onpointerleave: unmark, onfocusout: move |_| marked.set(None),
                            svg { class: "aspect-rose", view_box: AspectAttribute::VIEW_BOX, role: "group", "aria-label": "ASPECT rose chart", "data-marked": marked().is_some(),
                                circle { r: "{AspectAttribute::DISC_RADIUS}" }
                                for attribute in AspectAttribute::iter() {
                                    g { key: "{attribute}", class: "aspect-sector", role: "img", tabindex: "0",
                                        "aria-label": level_of(attribute).map_or_else(|| format!("{attribute}: not stated"), |level| format!("{attribute}: {level}. {}", level.meaning)),
                                        "data-marked": is_marked(attribute),
                                        onpointerenter: move |_| marked.set(Some((attribute, true))),
                                        onfocusin: move |_| marked.set(Some((attribute, true))),
                                        onclick: move |_| marked.set(Some((attribute, true))),
                                        path { class: "aspect-area", d: attribute.sector() }
                                        if let Some(path) = level_of(attribute).and_then(|level| attribute.quarter(u64::from(level.score).saturating_mul(10))) {
                                            path { class: "aspect-quarter", d: path, fill: attribute.color() }
                                        }
                                    }
                                }
                            }
                            // Each quarter gets a popup of its own, which `details.js` puts on the side with room for it.
                            for (attribute, level) in popup {
                                div { key: "{attribute}", class: "aspect-popup", "data-below": attribute.direction().1 > 0, "aria-hidden": "true", style: "--aspect-color:{attribute.color()}", onclick: move |_| marked.set(None),
                                    p { class: "aspect-popup-title", span { class: "aspect-key" } strong { "{attribute}" } }
                                    p { class: "aspect-popup-about", "{attribute.meaning()}" }
                                    if let Some(level) = level {
                                        p { class: "aspect-popup-level", strong { "{level.name}" } span { "{level.score} of {AspectAttribute::HIGHEST}" } }
                                        p { "{level.meaning}" }
                                    } else {
                                        p { "This project does not state a level." }
                                    }
                                }
                            }
                        }
                        dl { class: "aspect-levels",
                            for level in levels.clone() {
                                div { key: "{level.attribute}", "data-marked": is_marked(level.attribute), style: "--aspect-color:{level.attribute.color()}",
                                    onpointerenter: move |_| marked.set(Some((level.attribute, false))),
                                    onpointerleave: unmark,
                                    dt { span { class: "aspect-key", "aria-hidden": "true" } "{level.attribute}" }
                                    dd { class: "aspect-level", "{level.name}" if let Some(trl) = level.trl { span { class: "badge", "TRL {trl}" } } }
                                    dd { class: "aspect-score",
                                        span { class: "aspect-meter", "aria-hidden": "true", for step in 0..AspectAttribute::HIGHEST { i { "data-filled": step < level.score } } }
                                        "{level.score} of {AspectAttribute::HIGHEST}"
                                    }
                                }
                            }
                        }
                    }
                    if !data.is_empty() {
                        dl { class: "aspect-data",
                            for (origin, details) in data { div { dt { "{origin} data" } dd { if details.is_empty() { "Not described" } else { "{details}" } } } }
                        }
                    }
                }
            }
        }
    }
}
#[component]
pub(crate) fn DetailsDrawer() -> Element {
    let mut drawer = use_context::<Signal<Option<Detail>>>();
    // The tab the reader picked, with the detail it was picked for; any other detail opens on its default tab, so a new
    // detail draws once instead of again after a tab change.
    let mut picked = use_signal(|| None::<(DetailKey, DetailTab)>);
    let sessions = use_context::<ToolSessions>();
    let workspace = use_context::<Signal<Workspace>>();
    // Rendering reads these instead of the workspace, so a new selection alone does not redraw the drawer.
    let content = use_context::<crate::WorkspaceContent>().0;
    let research = use_context::<crate::SharedResearchIndex>();
    let bookmarks = use_context::<Signal<planning::bookmarks::ActivityBookmarks>>();
    let mut input = use_context::<Signal<String>>();
    let created = use_created_sources();
    let nav = use_navigator();
    let route = use_route::<Route>();
    // The route as of the last render, read when the drawer closes outside a render.
    let mut current = use_signal(|| route.clone());
    use_future(move || async move {
        let mut channel = script::details_channel();
        while let Ok(seen) = channel.recv::<u64>().await {
            // A close reported after a newer open request belongs to the drawer the reader already replaced.
            let latest = script::details_requests().await.unwrap_or(seen);
            let superseded = latest > seen;
            script::debug_note(&format!(
                "drawer close message (open {seen}, latest {latest}){}",
                if superseded { ", ignored" } else { ", clearing the drawer" }
            ));
            // Closing a plan opened from a Planning link drops its parameters, as if the tab itself were opened.
            let closed = drawer.peek().as_ref().filter(|_| !superseded).and_then(|detail| detail.plan.clone());
            let shown = current.peek().clone();
            let unlinked = match (shown, closed) {
                | (Route::Planning { query }, Some(plan)) if query.pplan == plan => Some(query.ptab),
                | _ => None,
            };
            if !superseded {
                drawer.set(None);
            }
            if let Some(ptab) = unlinked {
                // The router scrolls to the top on every navigation; closing the drawer returns the reader to the same place.
                let (x, y) = script::page_scroll();
                nav.replace(Route::from(planning::PlanningQuery { ptab, ..Default::default() }));
                script::restore_scroll(x, y);
            }
        }
    });
    use_effect(use_reactive((&route,), move |(route,)| {
        current.set(route.clone());
        let shown = drawer.peek().as_ref().and_then(|detail| detail.plan.clone());
        let linked = match (&route, shown) {
            | (Route::Planning { query }, Some(plan)) => plan == query.pplan,
            | _ => false,
        };
        if drawer.peek().is_some() && !linked {
            script::debug_note("route changed, clearing the drawer");
            script::close_details(false);
            drawer.set(None);
        }
    }));
    let detail = drawer();
    let snapshot = content();
    let image_src = detail
        .as_ref()
        .and_then(|detail| detail.path.as_deref())
        .and_then(|path| snapshot.image_src(path));
    let image = image_src.is_some();
    let standalone = detail.as_ref().is_some_and(|detail| detail.project.is_some() || detail.plan.is_some()) || image;
    let planned = detail.as_ref().is_some_and(|detail| detail.plan.is_some());
    let reviewable = !standalone && detail.as_ref().is_some_and(|detail| detail.marker.is_none());
    let created_path = detail
        .as_ref()
        .filter(|detail| detail.plan.is_none() && detail.finding.is_none())
        .and_then(Detail::path)
        .filter(|path| created.contains(source_key(path)) && snapshot.source_for(path).is_none())
        .map(str::to_owned);
    let tabbed = !standalone || planned;
    let tabs = if planned { DetailTab::PLAN } else { DetailTab::FILE };
    let visible = detail.is_some();
    let shown = detail.as_ref().map(DetailKey::from);
    let default_tab = if planned { DetailTab::Plan } else { DetailTab::Preview };
    let tab = picked()
        .filter(|(key, _)| Some(key) == shown.as_ref())
        .map_or(default_tab, |(_, tab)| tab);
    use_effect(use_reactive((&detail,), move |(detail,)| {
        script::debug_note(&format!(
            "drawer drawn with {}",
            detail.as_ref().map_or("nothing", |detail| detail.title.as_str())
        ));
        if detail.is_some() {
            // Every new detail opens the drawer, which may have closed before the app heard of it.
            script::open_details();
            script::scroll_details_to_top();
        }
    }));
    use_effect(use_reactive((&visible,), move |(visible,)| {
        if !visible {
            picked.set(None);
            script::close_details_default();
        }
    }));
    // Activities Portfolio lists, which are index files that passed validation, edited since or not. Any other bookmarked file
    // keeps its button too, so that a bookmark can be removed after its file was renamed or left Portfolio.
    let activity_path = detail
        .as_ref()
        .filter(|detail| detail.finding.is_none() && detail.project.is_none() && detail.marker.is_none())
        .and_then(|detail| detail.path.clone())
        .filter(|path| {
            let project = snapshot.files.iter().any(|file| &file.path == path && file.is_project());
            let valid = snapshot.validations.get(path).is_some_and(|result| result["valid"] == true);
            (project && valid) || bookmarks.read().contains(&planning::bookmarks::ActivityBookmark::new(path))
        });
    // Indexing every activity is costly on slow devices, so it runs only for an open activity's related list.
    let related = detail
        .as_ref()
        .filter(|detail| detail.value.is_some())
        .and_then(|detail| detail.path.as_deref())
        .map(|path| {
            research
                .of(&snapshot)
                .related(path)
                .into_iter()
                .map(|activity| (activity.title.clone(), activity.path.clone()))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    rsx! {
        dialog { id: "details-drawer", class: "details-drawer", "aria-labelledby": "details-title",
            div { class: "details-resize", role: "separator", tabindex: "0", "aria-label": "Resize details drawer", "aria-orientation": "vertical", "aria-valuemin": "560", "aria-valuemax": "1200", "aria-valuenow": "640", title: "Drag to resize · Left/Right arrows to adjust width" }
            if let Some(detail) = detail {
                header { class: "details-header",
                    div { class: "details-heading",
                        p { class: "details-eyebrow", "{detail.subtitle}" }
                        h2 { id: "details-title", tabindex: "-1", "{detail.title}" }
                        if let Some(href) = detail.path.as_deref().and_then(|path| snapshot.source_link(path)) {
                            p { class: "details-provenance", a { href, target: "_blank", rel: "noopener noreferrer", "View source at loaded revision ↗" } }
                        }
                    }
                    div { class: "details-actions",
                        if let Some(plan) = &detail.plan { planning::bookmarks::BookmarkToggle { bookmark: planning::bookmarks::Bookmark::plan(plan), label: detail.title.clone(), class: "details-bookmark" } }
                        if let Some(path) = activity_path { planning::bookmarks::BookmarkToggle { bookmark: planning::bookmarks::ActivityBookmark::new(&path), label: detail.title.clone(), class: "details-bookmark" } }
                        button { class: "details-close", "aria-label": "Close details", title: "Close details (Esc)", onclick: move |_| { script::close_details_default(); }, Icon { name: "x" } }
                    }
                }
                if tabbed { Tabs { label: "Details view", prefix: "details", class: "details-tabs", panels: TabPanels::Shared("details-panel".into()), selected: tab.name().to_owned(),
                    items: tabs.iter().map(|item| TabItem::new(item.name(), item.label(), Some(item.icon()))).collect::<Vec<_>>(),
                    onselect: move |name: String| { if let (Some(next), Some(key)) = (tabs.iter().find(|item| item.name() == name), shown.clone()) { picked.set(Some((key, *next))); } } } }
                div { id: "details-panel", class: "details-body", role: if tabbed { "tabpanel" } else { "region" }, "aria-labelledby": if tabbed { format!("details-tab-{}", tab.name()) } else { "details-title".to_string() }, tabindex: "0",
                    if let Some(plan) = &detail.plan { planning::detail::PlanDetail { id: plan.clone(), tab } }
                    else { match tab {
                        | DetailTab::Source => rsx! {
                            p { class: "small muted", "Read-only preview · {detail.source.len()} UTF-8 bytes" }
                            CodeEditor { id: "drawer-source", label: "Source preview", hide_popout: true, value: detail.source.clone(), language: detail.language.clone(), rows: 24, readonly: true, annotations: detail.annotations(sessions), oninput: |_| {} }
                            button { class: "copy-code details-download", onclick: { let content = detail.source.clone(); let filename = detail.filename.clone(); move |_| {
                                script::download_result(&content, &filename, "text/plain;charset=utf-8");
                            } }, Icon { name: "download" } "Download source" }
                        },
                        | DetailTab::Checks => rsx! {
                            if let Some(checks) = &detail.checks {
                                ResultView { tool: detail.tool, value: checks.clone() }
                            } else if let Some(marker) = &detail.marker {
                                p { class: "small muted", "Existing checks for activities referencing this organization. No new validation is run." }
                                for path in &marker.activities {
                                    details { summary { "{path}" }
                                        if let Some(checks) = snapshot.validations.get(path).filter(|checks| checks["stale"] != true) { ResultView { tool: Tool::Activity, value: checks.clone() } }
                                        else { p { class: "muted", "No checks available for this activity." } }
                                    }
                                }
                            } else { div { class: "details-empty", Icon { name: "check" } h3 { "No checks yet" } p { "Open this file in Review to validate it." } } }
                        },
                        | _ => rsx! {
                            if let Some(finding) = &detail.finding { FindingOverview { finding: finding.clone(), value: detail.value.clone() } }
                            else if let Some(project) = &detail.project {
                                ImageGallery { slides: snapshot.project_slides(&project.paths), label: project.title.clone() }
                                div { class: "details-tools",
                                    if let Some(record) = project.paths.iter().find(|path| !snapshot.drone_models(path).is_empty()) { DroneImagePicker { record: record.clone(), label: project.title.clone() } }
                                    PresentationButton { id: "create-project-presentation", label: project.title.clone(), disabled: project.paths.iter().any(|path| snapshot.validations.get(path).is_none_or(|result| result["valid"] != true || result["stale"] == true)), selection: DeckSelection::Projects(project.paths.clone()) }
                                }
                                if !project.summary.is_empty() { p { class: "details-description", "{project.summary}" } }
                                dl { class: "details-facts", div { dt { "Identifier" } dd { "{project.id}" } } div { dt { "Activities" } dd { "{project.paths.len()}" } } }
                                h3 { class: "details-section-title", "Organizations" }
                                if project.organizations.is_empty() { p { class: "small muted", "Not provided" } }
                                else { ul { class: "details-entities", for organization in &project.organizations { li { "{organization}" } } } }
                                h3 { class: "details-section-title", "Activities" }
                                for path in &project.paths { if let Some(file) = snapshot.files.iter().find(|file| &file.path == path) {
                                    {let next = Detail::file(file, &snapshot); rsx! { button { class: "details-related", onclick: move |_| open(drawer, next.clone()), strong { "{next.title}" } small { "{path}" } } }}
                                } }
                            }
                            else if let Some(marker) = &detail.marker {
                                dl { class: "details-facts",
                                    div { dt { "ROR" } dd { a { href: marker.id.clone(), target: "_blank", rel: "noopener noreferrer", "{marker.id}" } } }
                                    div { dt { "Registry" } dd { if marker.resolved { "Found in local index" } else { "Not in local index" } } }
                                    div { dt { "References" } dd { "{marker.references}" } }
                                    if let Some(location) = &marker.location {
                                        div { dt { "Country" } dd { "{location.country}" } }
                                        div { dt { "Coordinates" } dd { "{location.latitude:.4}, {location.longitude:.4}" } }
                                    }
                                }
                                h3 { class: "details-section-title", Icon { name: "portfolio" } "Activities referencing this organization" }
                                if marker.activities.is_empty() { p { class: "small muted", "No validated activities in this session reference this organization." } }
                                for path in &marker.activities {
                                    if let Some(file) = snapshot.files.iter().find(|file| &file.path == path) {
                                        {let next = Detail::file(file, &snapshot); rsx! {
                                            button { class: "details-related", onclick: move |_| open(drawer, next.clone()), strong { "{next.title}" } small { "{path}" } }
                                        }}
                                    }
                                }
                            } else if let Some(value) = &detail.value {
                                if let Some(path) = detail.path.as_deref() { ImageGallery { slides: snapshot.slides(path, value), label: detail.title.clone() } }
                                div { class: "details-tools",
                                    if let Some(path) = detail.path.as_deref().filter(|path| !snapshot.drone_models(path).is_empty()) { DroneImagePicker { record: path.to_owned(), label: detail.title.clone() } }
                                    if let Some(path) = detail.path.as_ref().filter(|path| snapshot.validations.get(*path).is_some_and(|result| result["valid"] == true && result["stale"] != true)) { PresentationButton { id: "create-project-presentation", label: detail.title.clone(), selection: DeckSelection::Projects(vec![path.clone()]) } }
                                }
                                ActivityOverview { value: value.clone() }
                                if !related.is_empty() {
                                    h3 { class: "details-section-title", "Related activities" }
                                    p { class: "small muted", "Listed in this activity's related metadata." }
                                    for (title, path) in &related { if let Some(file) = snapshot.files.iter().find(|file| &file.path == path) {
                                        {let next = Detail::file(file, &snapshot); rsx! { button { class: "details-related", onclick: move |_| open(drawer, next.clone()), strong { "{title}" } small { "{path}" } } }}
                                    } }
                                }
                            } else if let Some(src) = image_src {
                                img { class: "details-standalone-image", src, alt: detail.title.clone() }
                            } else { div { class: "details-empty", Icon { name: "code" } h3 { "File preview" } p { "Open Source to read this file. Its original content is preserved." } } }
                        },
                    } }
                    ScrollTopButton {}
                }
                if reviewable || created_path.is_some() {
                    footer { class: "details-footer",
                        if reviewable { button { class: "primary", onclick: move |_| {
                        input.set(detail.source.clone());
                        if let Some(path) = &detail.path { let mut workspace = workspace; let mut next = workspace(); next.selected = Some(path.clone()); workspace.set(next); }
                        script::close_details(false); drawer.set(None);
                        nav.push(Route::Page { page: "review".into() });
                        script::focus_content_next_frame();
                    }, Icon { name: "code" } "Open in Review" } }
                        if let Some(path) = created_path { FileButtons { path, place: FilePlace::Drawer } }
                    }
                }
            }
        }
    }
}
#[component]
pub(crate) fn DiagnosticButton(finding: Value, source: Rc<String>, checks: Rc<Value>, tool: Tool) -> Element {
    let drawer = use_context::<Signal<Option<Detail>>>();
    rsx! { button { class: "inspect-diagnostic", r#type: "button", title: "Inspect this finding and its source", onclick: move |_| {
        let path = finding.get("path").and_then(Value::as_str).or_else(|| finding.get("field").and_then(Value::as_str)).unwrap_or("No field path");
        open(drawer, Detail::init().title("Diagnostic details").subtitle(path).source(source.to_string()).filename("input.txt").language("auto")
            .maybe_value(serde_json::from_str(&source).ok()).checks(Value::clone(&checks)).tool(tool).finding(finding.clone()).build());
    }, Icon { name: "search" } "Inspect" } }
}
/// **Select** an image for a drone project (a validated record with an `ACORN model` subject): a modal checkbox group of the
/// staged catalog drone renders, the record's own aircraft first and preselected, with a front or top view for them all.
/// Applying fetches only the chosen renders, stores them as the record's first `meta.media` images and keeps the change
/// only if the record still validates. Nothing is fetched until the dialog opens; cancelling, even while saving, or a failure leaves the record
/// untouched.
#[component]
pub(crate) fn DroneImagePicker(record: String, label: String) -> Element {
    static NEXT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut drawer = use_context::<Signal<Option<Detail>>>();
    let mut input = use_context::<Signal<String>>();
    let trigger = use_hook(|| format!("drone-image-open-{}", NEXT.fetch_add(1, core::sync::atomic::Ordering::Relaxed)));
    let mut open = use_signal(|| false);
    let mut renders = use_signal(|| None::<Result<DroneRenders, String>>);
    let mut chosen = use_signal(BTreeSet::<String>::new);
    let mut view = use_signal(|| RENDER_VIEWS[0].to_owned());
    let mut busy = use_signal(|| false);
    // Counts saves and closings, so a save that finishes after its dialog closed is dropped.
    let mut attempt = use_signal(|| 0_u32);
    let mut error = use_signal(String::new);
    let base = format!("{}/cesium/Assets/Models/", asset!("/assets/generated/geospatial"));
    let own = workspace.read().drone_models(&record);
    let closing = trigger.clone();
    let close = use_callback(move |()| {
        script::close_drone_image(&closing);
        attempt.with_mut(|count| *count = count.wrapping_add(1));
        busy.set(false);
        open.set(false);
    });
    let manifest = format!("{base}runtime.json");
    let preselected = own.iter().cloned().collect::<BTreeSet<_>>();
    let show = move |_| {
        error.set(String::new());
        chosen.set(preselected.clone());
        open.set(true);
        let missing = !matches!(&*renders.peek(), Some(Ok(_)));
        if missing {
            renders.set(None);
            let url = manifest.clone();
            spawn(async move {
                let loaded = script::load_drone_renders(&url)
                    .await
                    .and_then(|value| DroneRenders::from_manifest(&value));
                renders.set(Some(
                    loaded.map_err(|_| "The drone renders could not load. The record is unchanged.".to_string()),
                ));
            });
        }
    };
    let target = record.clone();
    let folder = base.clone();
    let leading = own.clone();
    let apply = move |event: FormEvent| {
        event.prevent_default();
        let selected = renders
            .peek()
            .as_ref()
            .and_then(|loaded| loaded.as_ref().ok())
            .map(|loaded| {
                loaded
                    .ordered(&leading)
                    .into_iter()
                    .filter(|model| chosen.peek().contains(&model.id))
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let record = target.clone();
        let folder = folder.clone();
        let shown_view = view.peek().clone();
        if !selected.is_empty() && !*busy.peek() {
            busy.set(true);
            error.set(String::new());
            attempt.with_mut(|count| *count = count.wrapping_add(1));
            let started = *attempt.peek();
            spawn(async move {
                let mut fetched = Ok(Vec::new());
                for model in selected {
                    let image = model.image(&shown_view).cloned();
                    let label = &model.label;
                    fetched = match (fetched, image) {
                        | (Ok(mut images), Some(image)) => match script::load_drone_render(&format!("{folder}{}", image.path), &image.sha256).await {
                            | Ok(data) => {
                                images.push((model, data));
                                Ok(images)
                            }
                            | Err(reason) => Err(format!("{label} could not load ({reason}). The record is unchanged.")),
                        },
                        | (Ok(_), None) => Err(format!("{label} has no {shown_view} view. The record is unchanged.")),
                        | (Err(message), _) => Err(message),
                    };
                }
                let staged = fetched.and_then(|images| {
                    let next = workspace.peek().with_drone_renders(&record, &shown_view, &images);
                    next.map(|next| (next, images))
                });
                let outcome = match staged {
                    | Ok((next, images)) => {
                        let file = next.files.iter().find(|file| file.path == record).cloned();
                        let checked = crate::ui::validate_files(file.clone().into_iter().collect())
                            .await
                            .into_iter()
                            .next()
                            .map(|(_, result)| result);
                        match (file, checked) {
                            | (Some(file), Some(Ok(result))) if result.get("valid") == Some(&Value::Bool(true)) => {
                                // The workspace may have changed during validation, so the renders are added to its current state.
                                let latest = workspace.peek().with_drone_renders(&record, &shown_view, &images);
                                latest.and_then(|latest| {
                                    if latest.files.contains(&file) {
                                        Ok(latest.with_validation(&record, &file.content, result))
                                    } else {
                                        Err("The record changed while its images were being saved. Save again to retry.".to_string())
                                    }
                                })
                            }
                            | _ => Err("With these images the record no longer validates. The record is unchanged.".to_string()),
                        }
                    }
                    | Err(message) => Err(message),
                };
                let current = *attempt.peek() == started;
                if current {
                    busy.set(false);
                }
                match outcome {
                    | _ if !current => {}
                    | Ok(next) => {
                        // An open drawer on this record holds the value it opened with; show the edited record instead.
                        let showing = drawer
                            .peek()
                            .as_ref()
                            .is_some_and(|detail| detail.path.as_deref() == Some(record.as_str()));
                        let refreshed = next
                            .files
                            .iter()
                            .find(|file| file.path == record)
                            .filter(|_| showing)
                            .map(|file| Detail::file(file, &next));
                        // Review edits the selected file's text; text the user has changed there is kept.
                        let shown = *input.peek() == workspace.peek().content();
                        let content = next.content();
                        if shown && *input.peek() != content {
                            input.set(content);
                        }
                        workspace.set(next);
                        if let Some(detail) = refreshed {
                            drawer.set(Some(detail));
                        }
                        close.call(());
                    }
                    | Err(message) => error.set(message),
                }
            });
        }
    };
    let picked = renders
        .read()
        .as_ref()
        .and_then(|loaded| loaded.as_ref().ok())
        .map_or(0, |loaded| loaded.models.iter().filter(|model| chosen.read().contains(&model.id)).count());
    let action = if picked > 1 {
        format!("Use {picked} images")
    } else {
        "Use image".to_owned()
    };
    rsx! {
        button { id: "{trigger}", r#type: "button", class: "editor-icon-action drone-image-open", "aria-haspopup": "dialog", "aria-label": "Select image for {label}", title: "Select image", onclick: show,
            Icon { name: "image" } span { class: "drone-image-open-label", "Select" }
        }
        if open() {
            dialog { id: "drone-image-dialog", class: "drone-image-dialog", "aria-labelledby": "drone-image-title",
                onmounted: move |_| script::open_drone_image(),
                onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
                form { onsubmit: apply,
                    h2 { id: "drone-image-title", "Choose an image for {label}" }
                    p { class: "small muted", "Illustrative renders of the catalog drones, not photographs. Select one or more drones; their renders are saved beside the record and shown first in Portfolio and details." }
                    match &*renders.read() {
                        | None => rsx! { p { role: "status", class: "small muted", "Loading drone renders…" } },
                        | Some(Err(message)) => rsx! { p { role: "alert", class: "error", "{message}" } },
                        | Some(Ok(loaded)) => rsx! {
                            SegmentedChoice { label: "View", class: "vocabulary-choices drone-image-views", value: view(), choices: RENDER_VIEWS.map(|option| (option.to_owned(), option.to_capitalized(), String::new())).to_vec(), icons: vec!["drone-front", "drone-top"], labeled: true, onchange: move |option: String| view.set(option) }
                            fieldset { class: "drone-image-grid",
                                legend { "Aircraft" }
                                for model in loaded.ordered(&own) {
                                    {
                                        let id = model.id.clone();
                                        let thumbnail = model.thumbnail(&view.read()).map(|image| format!("{base}{}", image.path)).unwrap_or_default();
                                        let mine = own.contains(&model.id);
                                        rsx! {
                                            label { key: "{model.id}", class: "drone-image-option",
                                                input { r#type: "checkbox", name: "drone-image-model", value: "{model.id}", checked: chosen.read().contains(&model.id), onchange: move |event| chosen.with_mut(|chosen| { if event.checked() { chosen.insert(id.clone()); } else { chosen.remove(&id); } }) }
                                                img { src: thumbnail, alt: "", loading: "lazy", width: "110", height: "110" }
                                                span { class: "drone-image-name", "{model.label}" if mine { small { " This record's aircraft" } } }
                                            }
                                        }
                                    }
                                }
                            }
                        },
                    }
                    p { class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
                    div { class: "actions drone-image-actions",
                        button { r#type: "button", onclick: move |_| close.call(()), "Cancel" }
                        button { r#type: "submit", class: "primary", disabled: busy() || picked == 0, "aria-busy": busy(), if busy() { "Saving…" } else { "{action}" } }
                    }
                }
            }
        }
    }
}
fn field_context<'a>(value: &'a Value, path: &str) -> Option<(Option<&'a Value>, &'a Value)> {
    let normalized = path.trim_start_matches('$').trim_start_matches('.').replace('[', ".").replace(']', "");
    let parts = if path.starts_with('/') {
        path.split('/')
            .skip(1)
            .map(|part| part.replace("~1", "/").replace("~0", "~"))
            .collect::<Vec<_>>()
    } else {
        normalized.split('.').filter(|part| !part.is_empty()).map(str::to_owned).collect()
    };
    if parts.is_empty() || path == "root" {
        return Some((Some(value), value));
    }
    parts.split_last().and_then(|(last, ancestors)| {
        let parent = ancestors.iter().try_fold(value, |current, part| {
            if current.is_array() {
                part.parse::<usize>().ok().and_then(|index| current.get(index))
            } else {
                current.get(part)
            }
        });
        parent.map(|parent| {
            (
                if parent.is_array() {
                    last.parse::<usize>().ok().and_then(|index| parent.get(index))
                } else {
                    parent.get(last)
                },
                parent,
            )
        })
    })
}
#[component]
fn FindingOverview(finding: Value, value: Option<Value>) -> Element {
    let path = finding
        .get("path")
        .and_then(Value::as_str)
        .or_else(|| finding.get("field").and_then(Value::as_str));
    let severity = if finding.get("indicator").is_some() {
        acorn_web::presentation::finding_severity(&finding)
    } else if finding.get("lossType").is_some() {
        acorn_analysis::CheckSeverity::Warning
    } else {
        acorn_web::presentation::diagnostic_severity(&finding)
    };
    let (label, tone) = acorn_web::presentation::severity_style(&severity);
    let located = path.and_then(|path| value.as_ref().and_then(|value| field_context(value, path)));
    rsx! {
        div { class: "diagnostic", "data-tone": tone,
            div { class: "diagnostic-heading", Icon { name: "alert" } strong { "{path.unwrap_or(\"Document\")}" } span { class: "badge diagnostic-badge", "{label}" } }
            p { "{finding[\"message\"].as_str().or_else(|| finding[\"details\"].as_str()).or_else(|| finding[\"indicator\"][\"description\"].as_str()).unwrap_or(\"Review the source and checks for this finding.\")}" }
            if finding.get("code").is_some_and(Value::is_string) { small { "Rule: {text(&finding, \"code\")}" } }
        }
        if let Some((field, parent)) = located {
            h3 { class: "details-section-title", "Affected value" }
            if let Some(field) = field { CodeBlock { text: serde_json::to_string_pretty(field).unwrap_or_default(), language: "json" } }
            else { p { class: "small muted", "This field is missing from the supplied data." } }
            h3 { class: "details-section-title", "Surrounding data" }
            CodeBlock { text: serde_json::to_string_pretty(parent).unwrap_or_default(), language: "json" }
        } else { p { class: "small muted", "No concrete JSON field could be located. The complete original input is available in Source." } }
    }
}
fn identifier_href(identifier: &str) -> Option<String> {
    if identifier.starts_with("https://") || identifier.starts_with("http://") {
        Some(identifier.into())
    } else if identifier.starts_with("10.") && identifier.contains('/') {
        Some(format!("https://doi.org/{identifier}"))
    } else {
        None
    }
}
/// A project's or activity's image carousel with a [`FullScreenButton`] over it, which opens every image in the shared
/// [`Slideshow`] at the image showing. Placeholder-only carousels get no button.
#[component]
fn ImageGallery(slides: Vec<Slide>, label: String) -> Element {
    let mut shown = use_signal(|| None::<usize>);
    let expandable = slides.iter().any(|slide| !slide.is_placeholder());
    let expand = move |_| {
        spawn(async move {
            let index = script::carousel_index(IMAGES_ID).await.unwrap_or_default();
            shown.set(Some(index));
        });
    };
    rsx! {
        div { id: IMAGES_ID, class: "details-images",
            ImageCarousel { slides: slides.clone(), label: label.clone() }
            if expandable { FullScreenButton { id: EXPAND_ID, label: "images of {label}", class: "details-images-expand", onclick: expand } }
        }
        if let Some(start) = shown() {
            Slideshow { id: SLIDESHOW_ID, label: label.clone(), item: "image", count: slides.len(), start, shown, return_focus: EXPAND_ID,
                for (index, slide) in slides.iter().enumerate() {
                    figure { class: "carousel-slide", "data-slide-index": index,
                        div { class: "slideshow-stage", img { class: "slideshow-image", src: "{slide.src()}", alt: "{slide.alt()}" } }
                        figcaption { "{slide.caption()}" }
                    }
                }
            }
        }
    }
}
fn metadata<'a>(value: &'a Value, field: &str) -> &'a Value {
    value.get("meta").and_then(|meta| meta.get(field)).unwrap_or(&Value::Null)
}
/// Narrative RAD sections in reading order (mission, challenge, approach, impact, then others by name).
///
/// Each entry holds the section name, its non-blank paragraphs, and whether it reads as a list (an array with
/// more than one paragraph). `research` and sections without text are omitted.
fn narrative_sections(sections: &Value) -> Vec<(&str, Vec<&str>, bool)> {
    let order = ["mission", "challenge", "approach", "impact"];
    let mut narrative = sections
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.as_str() != "research")
        .map(|(name, content)| {
            let paragraphs = session::many(content)
                .into_iter()
                .filter_map(Value::as_str)
                .filter(|paragraph| !paragraph.trim().is_empty())
                .collect::<Vec<_>>();
            let list = content.is_array() && paragraphs.len() > 1;
            (name.as_str(), paragraphs, list)
        })
        .filter(|(_, paragraphs, _)| !paragraphs.is_empty())
        .collect::<Vec<_>>();
    narrative.sort_by_key(|(name, _, _)| (order.iter().position(|known| known == name).unwrap_or(order.len()), *name));
    narrative
}
pub(crate) fn open(mut drawer: Signal<Option<Detail>>, detail: Detail) {
    script::debug_note(&format!("open activity: {}", detail.title));
    script::remember_details_focus();
    // The same detail again changes nothing to render, so the drawer is asked to open here.
    let unchanged = drawer.peek().as_ref() == Some(&detail);
    if unchanged {
        script::open_details();
    }
    drawer.set(Some(detail));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_field_context_preserves_missing_and_nested_values() {
        let value = json!({"meta":{"contributors":[{"name":"Ada"}]}, "a/b":{"x.y":null}});
        assert_eq!(field_context(&value, "$.meta.contributors[0].name").unwrap().0, Some(&json!("Ada")));
        assert_eq!(field_context(&value, "meta.contributors[0].email").unwrap().0, None);
        assert_eq!(field_context(&value, "/a~1b/x.y").unwrap().0, Some(&Value::Null));
        assert!(field_context(&value, "meta.unknown[0].name").is_none());
    }
    #[test]
    fn test_identifier_links_reject_active_content() {
        assert_eq!(identifier_href("javascript:alert(1)"), None);
        assert_eq!(identifier_href("10.1234/example"), Some("https://doi.org/10.1234/example".into()));
    }
    #[test]
    fn test_narrative_sections_follow_reading_order_and_skip_blank_text() {
        let sections = json!({
            "approach": ["Map glints.", "Track changes."],
            "challenge": "Why does light shift?",
            "impact": ["", "  "],
            "mission": "Build an atlas.",
            "notes": ["Single note."],
            "research": {"focus": "Light"}
        });
        assert_eq!(
            narrative_sections(&sections),
            vec![
                ("mission", vec!["Build an atlas."], false),
                ("challenge", vec!["Why does light shift?"], false),
                ("approach", vec!["Map glints.", "Track changes."], true),
                ("notes", vec!["Single note."], false),
            ]
        );
    }
}
