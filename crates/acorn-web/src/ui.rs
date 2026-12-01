#![allow(unreachable_code, reason = "Dioxus Routable emits unreachable code for the route layout")]
use crate::abbreviation::Abbreviated;
use crate::assistant::capability::edit::rewritten;
use crate::assistant::fixes::FileFixes;
use crate::assistant::notes::{Notes, OakleyNotes};
use crate::details::DetailsDrawer;
use crate::geospatial_page::{Geospatial, MapPins};
use crate::host::LocalFormats;
use crate::icon::IconName;
use crate::local_file::FileDialogs;
use crate::oakley::{self, AvatarStyle, DockEdge, OakleyAvatar, OakleyDock, OakleyHidden, OakleyNotices, OakleyState};
use crate::page_settings::{PageSection, PageSettings, SavedSettings, SettingsSection};
use crate::planning::Planning;
use crate::presentations::Presentations;
use crate::research_graph::ResearchGraphPage;
use crate::results::ResultView;
use crate::sample;
use crate::saved_data::{ProtectData, SavedNoteHidden, SavedSources, StorageStatus};
use crate::script;
use crate::settings_file::SettingsTransfer;
use crate::skill::{Install, SkillPanel, Skills};
use crate::source_naming::added_folder;
use crate::syntax::{Code, CodeEditor};
use crate::tabs::{TabItem, TabPanels, Tabs};
use crate::url_intent::{Intent, UrlEntry};
use crate::view_memory;
use crate::webmcp::WebMcp;
use crate::window_sync::{self, DraftMessage, ToolSignals};
use crate::workspace::{skipped_folder_names, LoadedFiles, Loader, Portfolio};
use acorn_analysis::readability::ReadabilityType;
use acorn_core::util::MimeType;
use acorn_schema::structured_data::{ANY_STANDARD, READABLE_FORMATS, WRITABLE_FORMATS};
use acorn_schema::util::constants::workspace::keys::{MESSAGE_DRAFTS, WORKSPACE_CHANGED};
use acorn_schema::{pid::PID, standard::Standard};
use acorn_web::date_folder::dated_path;
use acorn_web::operations::{self, Mode, Request, Tool};
use acorn_web::presentation;
use acorn_web::search::ui::SearchField;
use acorn_web::search::{SearchOptions, SearchPattern};
use acorn_web::session::{Selection, SuppliedFile, Workspace};
use acorn_web::source_name::source_key;
use acorn_web::templates;
use acorn_web::util::constants::abbreviation::ACORN;
use acorn_web::util::constants::sample::SAMPLE_FOLDER;
use acorn_web::util::constants::session::{FILE_LIMIT, TOTAL_LIMIT};
use acorn_web::util::constants::ui::{
    ACTIVITY_CHECKS, APP_NAME, BANNER_ACORN, BANNER_ACORN_PIXEL, BANNER_GRID, BANNER_LEAF, BANNER_MARK, DESKTOP_URL_LIMIT, DOCUMENTATION_URL,
    FAIR_CHECKS, FORMAT_CHOICES, FORMAT_WIDTHS, GIB, KIB, MIB, RAD_TITLE, REVIEW_PAGE, REVIEW_TOOLS, STANDARD_CHOICES, TEMPLATE_GROUP_ORDER,
    USWDS_FLAG, VERSION,
};
use acorn_web::util::constants::DEFAULT_SKIPPED_FOLDERS;
use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt;
use core::iter::once;
use core::str::FromStr;
use dioxus::html::FileData;
use dioxus::prelude::*;
use dioxus::router::routable::SiteMapSegment;
use serde_json::Value;
use strum::{EnumIs, IntoEnumIterator};

#[derive(Clone, Debug, PartialEq, Routable)]
pub(crate) enum Route {
    #[route("/")]
    Home {},
    #[route("/graph?:gkind&:gedge&:gsel&:gsig")]
    Graph {
        gkind: String,
        gedge: String,
        gsel: String,
        gsig: String,
    },
    /// The dashboard alone; `source` names what its tiles count.
    #[route("/dashboard?:source", DashboardPage)]
    Dashboard { source: String },
    #[route("/planning?:..query")]
    Planning { query: crate::planning::PlanningQuery },
    #[route("/:page")]
    Page { page: String },
    /// Every address no other route matches. Without it the router cannot parse the address and draws nothing.
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}
#[derive(Clone, Copy, EnumIs)]
enum WindowType {
    CodeEditor,
    Dashboard,
    OakleyChat,
    Workspace,
}
/// An address drawn in the frame that every page shares.
///
/// The frame is not a `#[layout]` of [`Route`]: the router draws a layout once for each route, and only an optimized build takes those for the same frame.
/// Elsewhere, going to another route would build the frame anew and lose what it holds, such as Oakley's open chat.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FramedRoute(Route);
/// In-memory tool forms and results retained while navigating between tools.
#[derive(Clone, Copy)]
pub(crate) struct ToolSessions {
    activity: ToolSignals,
    big_o: ToolSignals,
    crosswalk: ToolSignals,
    diff: ToolSignals,
    discover: ToolSignals,
    fair: ToolSignals,
    /// Oakley's fixes, for every editor that shows the text they belong to.
    fixes: Signal<Vec<FileFixes>>,
    format: ToolSignals,
    inspect: ToolSignals,
    readability: ToolSignals,
    /// Review tool that this window shows.
    shown: Signal<Option<Tool>>,
    standard: ToolSignals,
}
impl fmt::Display for FramedRoute {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}
impl FromStr for FramedRoute {
    type Err = <Route as FromStr>::Err;
    fn from_str(address: &str) -> Result<Self, Self::Err> {
        address.parse().map(Self)
    }
}
impl Routable for FramedRoute {
    const SITE_MAP: &'static [SiteMapSegment] = Route::SITE_MAP;
    fn render(&self, _level: usize) -> Element {
        rsx! { Shell {} }
    }
}
impl Route {
    /// Name of the page in the navigation, or the address that no route matches.
    pub(crate) fn slug(&self) -> String {
        match self {
            | Self::Dashboard { .. } => "dashboard".to_owned(),
            | Self::Graph { .. } => "graph".to_owned(),
            | Self::Home {} => "home".to_owned(),
            | Self::NotFound { segments } => segments.join("/"),
            | Self::Page { page } if page == "skill" => "skills".to_owned(),
            | Self::Page { page } => page.clone(),
            | Self::Planning { .. } => "planning".to_owned(),
        }
    }
}
impl ToolSessions {
    fn clear_review_results(mut self) {
        self.fair.result.set(None);
        self.readability.result.set(None);
        self.standard.result.set(None);
    }
    fn clear_running(self) {
        for mut signals in [
            self.activity,
            self.big_o,
            self.crosswalk,
            self.diff,
            self.discover,
            self.fair,
            self.format,
            self.inspect,
            self.readability,
            self.standard,
        ] {
            signals.running.set(false);
        }
    }
    fn for_tool(self, tool: Tool) -> ToolSignals {
        match tool {
            | Tool::Activity => self.activity,
            | Tool::BigO => self.big_o,
            | Tool::Crosswalk => self.crosswalk,
            | Tool::Diff => self.diff,
            | Tool::Discover => self.discover,
            | Tool::Fair => self.fair,
            | Tool::Format => self.format,
            | Tool::Inspect => self.inspect,
            | Tool::Readability => self.readability,
            | Tool::Standard => self.standard,
        }
    }
    /// Drop the unsaved Review text of the file at `path`; false when it has none.
    pub(crate) fn discard_draft(self, path: &str) -> bool {
        let dropped = self.standard.drafts.peek().get(path).cloned();
        dropped.is_some_and(|(original, _)| {
            self.put_draft(path, &original, None);
            self.share_draft(path, &original);
            true
        })
    }
    /// Unsaved Review text of the file at `path`.
    pub(crate) fn draft(self, path: &str) -> Option<String> {
        self.standard.drafts.peek().get(path).map(|(_, draft)| draft.clone())
    }
    /// Unsaved Review text by path, each after the text it was made from.
    pub(crate) fn drafts(self) -> BTreeMap<String, (String, String)> {
        self.standard.drafts.read().clone()
    }
    /// Path of the file in the Review editor.
    pub(crate) fn edited_path(self) -> Option<String> {
        self.standard.editor_source.peek().as_ref().map(|file| file.path.clone())
    }
    /// Marks for Oakley's fixes in the file at `path` while it holds exactly `text`.
    pub(crate) fn fix_marks(self, path: Option<&str>, text: &str) -> Vec<Value> {
        FileFixes::marks_in(&self.fixes.read(), path, text)
    }
    /// Follow the file at `from` to its new path `to` in every tool and window, or let go of it when it was deleted.
    pub(crate) fn move_file(self, from: &str, to: Option<&str>) {
        self.follow_file(from, to);
        DraftMessage::Moved {
            from: from.to_owned(),
            to: to.map(str::to_owned),
        }
        .publish();
    }
    /// Follow the file at `from` to its new path `to` in every tool of this window, with its unsaved changes.
    fn follow_file(self, from: &str, to: Option<&str>) {
        Tool::iter().map(|tool| self.for_tool(tool)).for_each(|mut signals| {
            let draft = signals.drafts.write().remove(from);
            if let Some((path, draft)) = to.zip(draft) {
                signals.drafts.write().insert(path.to_owned(), draft);
            }
            let open = signals.editor_source.peek().clone().filter(|file| file.path == from);
            if let Some(file) = open {
                signals.editor_source.set(to.map(|path| SuppliedFile {
                    path: path.to_owned(),
                    ..file
                }));
            }
        });
    }
    pub(crate) fn new() -> Self {
        let review = saved_request_for(Tool::Standard);
        let review_request = Signal::new(review.clone());
        let review_last_request = Signal::new(review);
        let review_seen_session = Signal::new(String::new());
        let review_drafts = Signal::new(BTreeMap::new());
        let review_editor_source = Signal::new(None);
        let review_example_loaded = Signal::new(false);
        Self {
            activity: ToolSignals::isolated_with_request(saved_request_for(Tool::Activity)),
            big_o: ToolSignals::isolated_with_request(saved_request_for(Tool::BigO)),
            crosswalk: ToolSignals::isolated_with_request(saved_request_for(Tool::Crosswalk)),
            diff: ToolSignals::isolated_with_request(saved_request_for(Tool::Diff)),
            discover: ToolSignals::isolated_with_request(saved_request_for(Tool::Discover)),
            fair: ToolSignals::new(
                review_request,
                review_last_request,
                review_seen_session,
                review_drafts,
                review_editor_source,
                review_example_loaded,
            ),
            fixes: Signal::new(Vec::new()),
            format: ToolSignals::isolated_with_request(saved_request_for(Tool::Format)),
            inspect: ToolSignals::isolated_with_request(saved_request_for(Tool::Inspect)),
            readability: ToolSignals::new(
                review_request,
                review_last_request,
                review_seen_session,
                review_drafts,
                review_editor_source,
                review_example_loaded,
            ),
            shown: Signal::new(None),
            standard: ToolSignals::new(
                review_request,
                review_last_request,
                review_seen_session,
                review_drafts,
                review_editor_source,
                review_example_loaded,
            ),
        }
    }
    /// Make `text` the unsaved Review text of the file at `path` that holds `content`, or drop what it has. An open editor follows.
    fn put_draft(self, path: &str, content: &str, text: Option<&str>) {
        let ToolSignals {
            mut drafts,
            mut editor_source,
            mut request,
            ..
        } = self.standard;
        match text {
            | Some(text) => drafts.write().insert(path.to_owned(), (content.to_owned(), text.to_owned())),
            | None => drafts.write().remove(path),
        };
        let open = editor_source.peek().clone().filter(|file| file.path == path);
        if let Some(file) = open {
            let input = text.unwrap_or(content);
            if *file.content != *content {
                editor_source.set(Some(SuppliedFile {
                    content: content.into(),
                    ..file
                }));
            }
            if request.peek().input != input {
                request.write().input = input.to_owned();
                self.clear_review_results();
            }
        }
    }
    /// Do what another window did with unsaved Review text.
    fn receive_draft(self, message: DraftMessage) {
        let drafts = self.standard.drafts;
        match message {
            | DraftMessage::Changed { tool, .. } if tool.is_some() && tool == *self.shown.peek() => {}
            | DraftMessage::Changed { content, path, text, .. } => self.put_draft(&path, &content, text.as_deref()),
            | DraftMessage::Held { drafts: held } => {
                let missing = held.into_iter().filter(|(path, _)| !drafts.peek().contains_key(path)).collect::<Vec<_>>();
                missing
                    .iter()
                    .for_each(|(path, (content, text))| self.put_draft(path, content, Some(text)));
            }
            | DraftMessage::Moved { from, to } => self.follow_file(&from, to.as_deref()),
            | DraftMessage::Request => {
                let held = drafts.peek().clone();
                if !held.is_empty() {
                    DraftMessage::Held { drafts: held }.publish();
                }
            }
        }
    }
    /// Save the unsaved Review text of the file at `path` to the workspace, as Save does in the editor.
    pub(crate) fn save_draft(self, path: &str, mut workspace: Signal<Workspace>, mut session: Signal<String>) -> Result<(), String> {
        let draft = self.standard.drafts.peek().get(path).cloned();
        let saved = draft.map(|(original, text)| {
            let source = SuppliedFile {
                path: path.to_owned(),
                content: original.into(),
            };
            saved_editor_workspace(&workspace.peek(), Some(&source), &text, Tool::Standard.limit())
        });
        match saved {
            | Some(Some((next, file))) => {
                let is_selected = next.selected.as_deref() == Some(path);
                let content = file.content.to_string();
                self.put_draft(path, &content, None);
                self.share_draft(path, &content);
                workspace.set(next);
                if is_selected {
                    session.set(content);
                }
                Ok(())
            }
            | Some(None) => {
                let why = "the file changed since, or the text is empty or larger than the editor allows";
                Err(format!("The changes to {path} cannot be saved: {why}."))
            }
            | None => Err(format!("{path} has no unsaved changes.")),
        }
    }
    /// Tell the other windows which unsaved Review text the file at `path` has, now that it holds `content`.
    fn share_draft(self, path: &str, content: &str) {
        DraftMessage::Changed {
            content: content.to_owned(),
            path: path.to_owned(),
            text: self.draft(path),
            tool: *self.shown.peek(),
        }
        .publish();
    }
    /// Mark `fixes` in every editor that shows the text they belong to.
    pub(crate) fn show_fixes(self, fixes: Vec<FileFixes>) {
        let Self { fixes: mut shown, .. } = self;
        shown.set(fixes);
    }
    /// Keep the unsaved Review text the same in every window, also while a window shows another page.
    ///
    /// [`window_sync::use_tool_sync`] shares all of a tool's state, but only between windows that show that tool.
    pub(crate) fn use_shared_drafts(self) {
        use_future(move || async move {
            let mut messages = window_sync::subscribe(MESSAGE_DRAFTS);
            if !editor_popout() {
                DraftMessage::Request.publish();
            }
            while let Ok(value) = messages.recv::<Value>().await {
                if let Ok(message) = serde_json::from_value::<DraftMessage>(value) {
                    self.receive_draft(message);
                }
            }
        });
    }
    /// Keep `text` as the unsaved Review text of `file`, as typing it in the editor does.
    pub(crate) fn write_draft(self, file: &SuppliedFile, text: &str) {
        self.put_draft(&file.path, &file.content, Some(text));
        self.share_draft(&file.path, &file.content);
    }
    /// Put the settings of every tool back to their defaults, keeping what was typed or loaded.
    fn reset_all_settings(self) {
        Tool::iter().for_each(|tool| self.reset_settings(tool));
    }
    /// Put one tool's settings back to their defaults, keeping what was typed or loaded.
    pub(crate) fn reset_settings(self, tool: Tool) {
        let mut signals = self.for_tool(tool);
        let previous = signals.request.peek().clone();
        let source = signals.editor_source.peek().as_ref().map(|file| file.path.clone());
        let defaults = settings_for_file(source.as_deref(), tool, default_request_for(tool));
        signals.request.set(Request {
            input: previous.input,
            after: previous.after,
            ..defaults
        });
    }
    /// Text that people typed and that loading files replaces: unsaved changes to files, and text of no file.
    ///
    /// Text that is the same as the open `session`, and the built-in examples, are not among it.
    pub(crate) fn typed_texts(self, session: &str) -> BTreeSet<String> {
        Tool::iter()
            .map(|tool| self.for_tool(tool))
            .flat_map(|signals| {
                let is_loose = signals.editor_source.peek().is_none() && !*signals.example_loaded.peek();
                let input = signals.request.peek().input.clone();
                let loose = (is_loose && input != session).then_some(input);
                let drafts = signals.drafts.peek().values().map(|(_, draft)| draft.clone()).collect::<Vec<_>>();
                drafts.into_iter().chain(loose)
            })
            .filter(|text| !text.trim().is_empty())
            .collect()
    }
}
impl WindowType {
    fn for_route(route: &Route, editor_popout: bool, oakley_chat: bool) -> Self {
        match route {
            | _ if oakley_chat => Self::OakleyChat,
            | _ if editor_popout => Self::CodeEditor,
            | Route::Dashboard { .. } => Self::Dashboard,
            | Route::Home {} | Route::Graph { .. } | Route::NotFound { .. } | Route::Page { .. } | Route::Planning { .. } => Self::Workspace,
        }
    }
}
fn acre_configuration_path(path: &str) -> bool {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let mime = MimeType::from(name);
    let supported = matches!(mime, MimeType::Json | MimeType::Jsonc | MimeType::Toml | MimeType::Yaml);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    supported && stem.to_ascii_lowercase().ends_with(".acorn")
}
fn acre_review_format(standard: &str, format: &str) -> String {
    let mime = MimeType::from(format);
    let supported = matches!(mime, MimeType::Json | MimeType::Jsonc | MimeType::Toml | MimeType::Yaml) && mime.metadata_format_key() == format;
    if acre_standard(standard) && !supported {
        MimeType::Json.metadata_format_key().to_owned()
    } else {
        format.to_owned()
    }
}
fn acre_standard(value: &str) -> bool {
    value == "application-configuration-research-enablement"
}
#[component]
fn AppName() -> Element {
    rsx! { Abbreviated { text: APP_NAME } }
}
#[component]
fn BigOInputMode(discovered: bool, onchange: EventHandler<String>) -> Element {
    let value = if discovered { "discover".to_owned() } else { "pair".to_owned() };
    let choices = vec![
        ("pair".into(), "Pair".into(), "Compare two expressions"),
        (
            "discover".into(),
            "Discover pairs".into(),
            "Find and compare consecutive Big-O expressions in pasted text",
        ),
    ];
    rsx! {
        div { class: "big-o-input-mode",
            ChoiceField { label: "Input mode", value, choices, width: 110, widths: Vec::new(), onchange }
            p { class: "small muted", hidden: !discovered, "Paste prose containing O(...) expressions. Consecutive expressions form pairs in reading order, up to 64 pairs; each expression may contain up to 256 bytes." }
        }
    }
}
/// Render a scrollable choice bar with a sliding selection indicator.
#[component]
pub(crate) fn ChoiceField(
    label: &'static str,
    value: String,
    choices: Vec<(String, String, &'static str)>,
    width: usize,
    widths: Vec<usize>,
    #[props(default)] disabled: bool,
    #[props(default)] icons: Vec<&'static str>,
    #[props(default)] leading: Vec<Element>,
    /// Tighter option padding for short labels such as file formats.
    #[props(default)]
    compact: bool,
    /// Shorter visible label for a section whose title already gives the rest; `label` stays the unique accessible name.
    #[props(default = label)]
    caption: &'static str,
    /// Options shown per page when the bar overflows into chevron mode.
    #[props(default = 3)]
    page: usize,
    onchange: EventHandler<String>,
) -> Element {
    let widths: Vec<_> = (0..choices.len()).map(|index| widths.get(index).copied().unwrap_or(width)).collect();
    let selected = choices.iter().position(|(option, _, _)| option == &value).unwrap_or_default();
    let offset = widths.iter().take(selected).sum::<usize>().saturating_add(selected);
    let selected_width = widths.get(selected).copied().unwrap_or(width);
    let columns = widths.iter().map(|width| format!("{width}px")).collect::<Vec<_>>().join(" ");
    let count = choices.len();
    // Every new value rewrites the bar's inline highlight size, so place the highlight again after that render, whether a
    // click or a parent such as Reset changed it.
    use_effect(use_reactive((&value,), move |_| {
        script::scroll_choice_into_view(label);
    }));
    rsx! {
        fieldset { class: "field vocabulary-field choice-field", legend { Abbreviated { text: caption } }
            div { class: "choice-control", "data-choice-page": page,
                button { class: "choice-arrow", r#type: "button", "aria-label": "Previous {label} options", title: "Previous {label} options",
                    onclick: move |_| script::scroll_choice(label, -1),
                    svg { class: "choice-chevron", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
                        path { d: "m15 6-6 6 6 6" }
                    }
                }
                div { class: "choice-scroll", "data-choice-group": label,
                    div { class: if compact { "choice-bar compact-choice-bar" } else { "choice-bar" }, style: "--choice-columns:{columns};--choice-count:{count};--choice-index:{selected};--choice-offset:{offset}px;--choice-width:{selected_width}px", role: "group", "aria-label": "{label}",
                        for (index, (option, abbreviation, title)) in choices.into_iter().enumerate() {
                            button { r#type: "button", title: if title.is_empty() { abbreviation.clone() } else { title.to_owned() }, disabled, "data-value": option.clone(), "aria-pressed": value.as_str() == option.as_str(), "aria-label": icons.get(index).map(|_| abbreviation.clone()),
                                onclick: move |_| { onchange.call(option.clone()); script::scroll_choice_into_view(label); },
                                if let Some(icon) = icons.get(index).copied() { Icon { name: icon } } else { {leading.get(index).cloned()} "{abbreviation}" }
                            }
                        }
                    }
                }
                button { class: "choice-arrow", r#type: "button", "aria-label": "Next {label} options", title: "Next {label} options",
                    onclick: move |_| script::scroll_choice(label, 1),
                    svg { class: "choice-chevron", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
                        path { d: "m9 6 6 6-6 6" }
                    }
                }
            }
        }
    }
}
fn conversion_overview(request: &Request, result: Option<&Value>) -> Option<(String, String, String)> {
    let resolved = |selected: &str, key: &str| {
        if selected == "auto" {
            result
                .and_then(|value| value.get(key))
                .and_then(Value::as_str)
                .unwrap_or("auto")
                .to_owned()
        } else {
            selected.to_owned()
        }
    };
    let source = resolved(&request.standard, "source");
    let input_format = resolved(&request.format, "inputFormat");
    let target = match request.target.as_str() {
        | "same" => source.clone(),
        | "auto" => result
            .and_then(|value| value.get("target"))
            .and_then(Value::as_str)
            .unwrap_or("auto")
            .to_owned(),
        | selected => selected.to_owned(),
    };
    let output_format = match request.output_format.as_str() {
        | "same" => input_format.clone(),
        | "auto" => result
            .and_then(|value| value.get("format"))
            .and_then(Value::as_str)
            .unwrap_or("auto")
            .to_owned(),
        | selected => selected.to_owned(),
    };
    let short_standard = |value: &str| match value {
        | "auto" => String::new(),
        | selected => STANDARD_CHOICES
            .iter()
            .find(|(standard, _, _)| standard.to_string() == selected)
            .map_or_else(|| selected.to_uppercase(), |(_, short, _)| (*short).to_owned()),
    };
    let short_format = |value: &str| match value {
        | "auto" => String::new(),
        | selected => FORMAT_CHOICES
            .iter()
            .find(|(format, _, _)| format.metadata_format_key() == selected)
            .map_or_else(|| selected.to_uppercase(), |(_, short, _)| (*short).to_owned()),
    };
    let side = |standard: &str, format: &str| {
        [short_standard(standard), short_format(format)]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let from = if source == target && source != "auto" {
        short_format(&input_format)
    } else {
        side(&source, &input_format)
    };
    let to = if source == target && source != "auto" {
        short_format(&output_format)
    } else {
        side(&target, &output_format)
    };
    let full = match (from.is_empty(), to.is_empty()) {
        | (false, false) => format!("{from} to {to}"),
        | (false, true) => format!("From {from}"),
        | (true, false) => format!("To {to}"),
        | (true, true) => String::new(),
    };
    (!full.is_empty()).then_some((from, to, full))
}
/// Create a project from a bundled template once each of its records validates, and select it.
///
/// It joins the workspace as it is after validation, as a named local source: loaded folders, files and buckets stay.
pub(crate) async fn create_project(id: &str, format: &MimeType, mut workspace: Signal<Workspace>, mut session: Signal<String>) -> Result<(), String> {
    match templates::find(id) {
        | Some(template) => {
            let folder = template.free_folder(&workspace.peek());
            let records = template.records(format, &folder);
            let checked = validate_files(records.clone())
                .await
                .into_iter()
                .filter_map(|(path, result)| result.ok().map(|value| (path, value)))
                .filter(|(_, value)| value.get("valid").and_then(Value::as_bool) == Some(true))
                .collect::<BTreeMap<_, _>>();
            let invalid = records.iter().find(|file| !checked.contains_key(&file.path));
            let added = match invalid {
                | Some(file) => Err(format!("The bundled template file {} did not validate.", file.path)),
                | None => template.add_to(&workspace.peek(), format, &folder, checked),
            };
            added.map(|loaded| {
                let key = loaded.selected.as_deref().map(source_key).unwrap_or_default().to_owned();
                let name = loaded.source_name(&key);
                script::forget_local_source(&key);
                session.set(loaded.content());
                workspace.set(loaded);
                script::notify_dashboard(&format!("Created {name} in this browser, beside your other sources."), "success");
            })
        }
        | None => Err("This template is unavailable. Choose one from the template picker.".into()),
    }
}
/// Automatic selection and the formats that `offered` accepts, with their button widths.
fn crosswalk_format_choices(offered: impl Fn(&MimeType) -> bool) -> (Vec<(String, String, &'static str)>, Vec<usize>) {
    once((("auto".into(), "AUTO".into(), "Infer a supported format"), 48))
        .chain(
            FORMAT_CHOICES
                .into_iter()
                .zip(FORMAT_WIDTHS)
                .filter(|((format, _, _), _)| offered(format))
                .map(|((format, short, title), width)| ((format.metadata_format_key().into(), short.into(), title), width)),
        )
        .unzip()
}
fn crosswalk_standard_choices() -> Vec<(String, String, &'static str)> {
    let any = (
        ANY_STANDARD.into(),
        "ANY".into(),
        "Any data: change only the file format, without a metadata standard",
    );
    [("auto".into(), "AUTO".into(), "Infer the associated standard"), any]
        .into_iter()
        .chain(
            STANDARD_CHOICES
                .into_iter()
                .filter(|(standard, _, _)| {
                    matches!(
                        standard,
                        Standard::Datacite | Standard::DublinCore | Standard::Raid | Standard::ResearchActivityData
                    )
                })
                .map(|(standard, short, title)| (standard.to_string(), short.into(), title)),
        )
        .collect()
}
/// Default form state for one browser tool.
pub(crate) fn default_request_for(tool: Tool) -> Request {
    let default = Request::default();
    if tool == Tool::Crosswalk {
        Request {
            format: "auto".into(),
            output_format: "auto".into(),
            standard: "auto".into(),
            ..default
        }
    } else if tool == Tool::Format {
        Request {
            fuzzy: "strict".into(),
            ..default
        }
    } else if tool == Tool::BigO {
        Request { mode: Mode::Pair, ..default }
    } else {
        default
    }
}
/// Settings saved for `tool` in this browser, over its defaults.
fn saved_request_for(tool: Tool) -> Request {
    default_request_for(tool).with_settings(&SavedSettings::load().values(PageSection::from(tool)))
}
/// Send one serialized message to the operation worker; `None` when no worker can run it, so the caller runs in-thread.
pub(crate) async fn dispatch(message: String) -> Option<Result<Value, String>> {
    let channel = script::operation_channel();
    let reply = match channel.send(message) {
        | Ok(()) => channel.join::<Value>().await.unwrap_or(Value::Null),
        | Err(_) => Value::Null,
    };
    match (reply.get("reply").and_then(Value::as_str), reply.get("error").and_then(Value::as_str)) {
        | (Some(text), _) => Some(operations::decode(text)),
        | (None, Some(message)) => Some(Err(message.to_owned())),
        | (None, None) => None,
    }
}
pub(crate) fn editor_popout() -> bool {
    let initial = js_sys::Reflect::get(&js_sys::global(), &"acornInitialEditorId".into())
        .ok()
        .and_then(|value| value.as_string())
        .is_some_and(|id| !id.is_empty());
    let name = js_sys::Reflect::get(&js_sys::global(), &"name".into())
        .ok()
        .and_then(|value| value.as_string())
        .is_some_and(|name| name.starts_with("acorn-editor:"));
    let query = js_sys::Reflect::get(&js_sys::global(), &"location".into())
        .ok()
        .and_then(|location| js_sys::Reflect::get(&location, &"search".into()).ok())
        .and_then(|search| search.as_string())
        .unwrap_or_default();
    let has_search_param = query
        .trim_start_matches('?')
        .split('&')
        .any(|parameter| parameter.strip_prefix("acorn-editor=").is_some_and(|id| !id.is_empty()));
    initial || name || has_search_param
}
fn editor_save_allowed(workspace: &Workspace, file: &SuppliedFile, input: &str, limit: usize) -> bool {
    input.len() <= limit.min(FILE_LIMIT) && workspace.bytes().saturating_sub(file.content.len()).saturating_add(input.len()) <= TOTAL_LIMIT
}
/// Find the unchanged workspace file represented by the editor source.
pub(crate) fn editor_source_file(workspace: &Workspace, source: Option<&SuppliedFile>) -> Option<SuppliedFile> {
    source.and_then(|source| {
        workspace
            .files
            .iter()
            .find(|file| file.path == source.path && file.content == source.content)
            .cloned()
    })
}
#[component]
fn DashboardPage(source: String) -> Element {
    rsx! { InfoPage { page: "dashboard", source } }
}
/// Centered page message with an icon, heading and actions for loading data.
#[component]
pub(crate) fn EmptyPage(icon: &'static str, title: &'static str, children: Element) -> Element {
    rsx! {
        div { class: "card empty page-empty",
            Icon { name: icon }
            h2 { "{title}" }
            {children}
        }
    }
}
fn example_title(tool: Tool, standard: &str) -> &'static str {
    let acre = tool == Tool::Standard && acre_standard(standard);
    if acre {
        "Load the bundled ACRE example"
    } else {
        match tool {
            | Tool::Activity | Tool::Standard => "Load intentionally flawed RAD with multiple validation issues",
            | Tool::Diff => "Load a nested JSON example for semantic diff",
            | _ => "Load a detailed example",
        }
    }
}
/// The single dispatch seam for browser operations: the operation worker when available, otherwise in-thread.
pub(crate) async fn execute(tool: Tool, request: Request) -> Result<Value, String> {
    let message = serde_json::to_string(&(tool, &request)).unwrap_or_default();
    match dispatch(message).await {
        | Some(result) => result,
        | None => {
            // Let the busy state paint before the synchronous computation holds the main thread.
            let _ = script::yield_main_thread().await;
            operations::run(tool, &request)
        }
    }
}
#[component]
pub(crate) fn FileInput(
    onload: EventHandler<SuppliedFile>,
    limit: usize,
    tool: Tool,
    ontemplate: EventHandler<(String, MimeType)>,
    #[props(default)] initial_url: String,
) -> Element {
    let mut error = use_signal(String::new);
    let mut via_url = use_signal(|| false);
    let mut via_template = use_signal(|| false);
    let mut generation = use_signal(|| 0_usize);
    use_effect(use_reactive((&tool,), move |_| {
        let next = generation.peek().wrapping_add(1);
        generation.set(next);
        via_url.set(false);
        via_template.set(false);
        error.set(String::new());
    }));
    use_effect(use_reactive((&initial_url,), move |(initial_url,)| {
        if !initial_url.is_empty() {
            via_url.set(true);
        }
    }));
    let mut finish = move |file: SuppliedFile| {
        error.set(String::new());
        via_url.set(false);
        onload.call(file);
        script::focus_content_editor();
    };
    rsx! {
        div { class: "file-picker",
            div { class: "source-choices",
                button { r#type: "button", class: "source-option", onclick: move |_| {
                    via_url.set(false); via_template.set(false); error.set(String::new());
                    script::open_file_picker(tool.slug());
                }, span { class: "source-option-icon", Icon { name: "folder-open" } } span { strong { "Choose file" } small { "From your device" } } }
                button { r#type: "button", class: "source-option source-option-link", "aria-expanded": via_url(), onclick: move |_| {
                    let next = !via_url(); via_url.set(next); via_template.set(false); error.set(String::new());
                    if next { script::focus_url_file_input(); }
                }, span { class: "source-option-icon", Icon { name: "link" } } span { strong { "From URL" } small { "A link from the web" } } }
                button { r#type: "button", class: "source-option source-option-link", "data-template-trigger": "true", "aria-expanded": via_template(), onclick: move |_| {
                    let next = !via_template(); via_template.set(next); via_url.set(false); error.set(String::new());
                }, span { class: "source-option-icon", Icon { name: "filecheck" } } span { strong { "From Template" } small { "Start a RADS project" } } }
            }
            input { id: "source-file-{tool.slug()}", r#type: "file", hidden: true, "aria-label": "Choose file", onchange: move |event: FormEvent| async move {
                script::cancel_remote_file_load();
                let started = generation();
                if let Some(file) = event.files().into_iter().next() {
                    let path = file.name();
                    let result = read_local_file(file, limit).await;
                    if started == generation() {
                        match result {
                            Ok(content) => finish(SuppliedFile { path, content: content.into() }),
                            Err(message) => error.set(message),
                        }
                    }
                }
            } }
            if via_url() { UrlFileInput { limit, reset_key: tool.slug().to_owned(), initial_url, onload: finish } }
            if via_template() { TemplatePicker { onselect: move |template| { via_template.set(false); ontemplate.call(template); } } }
            if !error().is_empty() { p { role: "alert", class: "source-feedback", "data-tone": "error", Icon { name: "alert" } "{error}" } }
        }
    }
}
#[component]
fn Footer() -> Element {
    rsx! { footer { div { class: "credit-line", "Made with ❤️ by " a { href: "https://github.com/jhwohlgemuth", target: "_blank", rel: "noopener noreferrer", strong { "jhwohlgemuth" } } } } }
}
#[component]
fn Graph(gkind: String, gedge: String, gsel: String, gsig: String) -> Element {
    let _ = (gkind, gedge, gsel, gsig);
    rsx! {
        document::Title { "Graph · {APP_NAME}" }
        section { class: "page info-page", "data-page": "graph",
            h1 { class: "page-title", title: RAD_TITLE, Icon { name: "graph" } "Graph" }
            ResearchGraphPage {}
        }
    }
}
#[component]
fn Home() -> Element {
    // The full name around the banner is its tooltip, which a title inside the drawing would hide.
    let banner_mark = BANNER_MARK
        .replace("<title>ACORN</title>", "")
        .replace("acorn.svg", &BANNER_ACORN.to_string())
        .replace("leaf.svg", &BANNER_LEAF.to_string());
    let banner_grid = BANNER_GRID
        .replace("<title>ACORN</title>", "")
        .replace(" id=\"", " id=\"grid-")
        .replace("url(#", "url(#grid-")
        .replace("href=\"#", "href=\"#grid-")
        .replace("../../acorn-pixel.svg", &BANNER_ACORN_PIXEL.to_string())
        .replace("../../leaf.svg", &BANNER_LEAF.to_string());
    let mut session = use_context::<Signal<String>>();
    let nav = use_navigator();
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut loading = use_signal(|| false);
    let url_entry = use_context::<Signal<Option<UrlEntry>>>();
    let mut selected_template = use_signal(|| None::<(String, MimeType)>);
    let mut template_error = use_signal(String::new);
    let mut last_intent = use_signal(|| None::<Intent>);
    use_effect(move || {
        if let Some(entry) = url_entry() {
            let intent = entry.intent();
            if last_intent.peek().as_ref() != Some(&intent) {
                last_intent.set(Some(intent.clone()));
                template_error.set(String::new());
                match intent {
                    | Intent::Template(id) => selected_template.set(Some((id, MimeType::Json))),
                    | Intent::Invalid(message) => template_error.set(message.into()),
                    | _ => {}
                }
            }
        }
    });
    let sample_loaded = sample::is_loaded(&workspace());
    rsx! {
        document::Title { "{APP_NAME}" }
        section { class: "home",
            div { class: "home-banner",
                abbr { class: "banner-grid", title: ACORN, dangerous_inner_html: banner_grid }
                abbr { class: "banner-mark", title: ACORN, dangerous_inner_html: banner_mark }
            }
            div { class: "home-brand",
                h1 { class: "home-subtitle", "Research Intelligence" }
            }
            div { class: "home-cta",
                p { class: "home-tagline", "Plant an acorn, grow your science 🌱" }
                div { id: "home-actions", class: "actions centered",
                    button { id: "tour-start", class: "primary home-action", "data-driver": asset!("/assets/vendor/driver.js"), onclick: move |_| { script::start_tour(); }, Icon { name: "compass" } "Take a tour" }
                    if !sample_loaded { button { id: "sample-data", class: "sample-action home-action", disabled: loading(), "aria-busy": loading(), onclick: move |_| async move {
                        loading.set(true);
                        let pending = sample::add_to(&Workspace::default()).unwrap_or_default().files.into_iter().filter(|file| matches!(MimeType::from(file.path.as_str()), MimeType::Json)).collect();
                        let validations = validate_files(pending).await;
                        // Added to the workspace as it is now, so a source loaded while the sample was validated stays.
                        let added = sample::add_to(&workspace.peek());
                        loading.set(false);
                        match added {
                            Ok(mut loaded) => {
                                loaded.validations.extend(validations.into_iter().filter_map(|(path, result)| result.ok().map(|value| (path, value))));
                                loaded.selected = sample_activity_path(&loaded).or(loaded.selected);
                                session.set(loaded.content()); workspace.set(loaded); nav.push(Route::Page { page: "portfolio".into() });
                                script::notify_sample_loaded();
                            }
                            Err(message) => script::notify_dashboard(&message, "error"),
                        }
                    }, Icon { name: "database" } if loading() { "Loading samples…" } else { "Try Sample Data" } } }
                    if !oakley::available() { a { class: "dashboard-open home-action home-docs", href: DOCUMENTATION_URL, target: "_blank", rel: "noopener", Icon { name: "docs" } "Read the docs" } }
                }
            }
            Loader { ontemplate: move |selection| { template_error.set(String::new()); selected_template.set(Some(selection)); } }
            if let Some((id, format)) = selected_template() { TemplatePrompt { id, initial_format: format, busy: loading(), shareable: true, oncancel: move |_| selected_template.set(None), oncreate: move |(id, format): (String, MimeType)| async move {
                loading.set(true);
                let created = create_project(&id, &format, workspace, session).await;
                loading.set(false);
                match created {
                    Ok(()) => {
                        selected_template.set(None);
                        script::clear_template_link();
                        nav.push(Route::Page { page: "review".into() });
                    }
                    Err(message) => template_error.set(message),
                }
            } } }
            if !template_error().is_empty() || url_entry().is_some_and(|entry| !entry.parameters.template.is_empty()) {
                div { class: "home-project-actions",
                    if !template_error().is_empty() { p { role: "alert", class: "source-feedback", "{template_error()}" } }
                    if url_entry().is_some_and(|entry| !entry.parameters.template.is_empty()) {
                        button { r#type: "button", class: "source-submit", onclick: move |_| script::clear_template_link(), "Clear template link" }
                    }
                }
            }
            if !oakley::available() { p { class: "home-desktop-note", "The desktop app adds PDF and PowerPoint export, native saves, local models and integrations." br {} Link { to: Route::Page { page: "install".into() }, "View install options →" } } }
            Footer {}
        }
    }
}
#[component]
pub(crate) fn Icon(name: &'static str) -> Element {
    let icon = name.parse::<IconName>().unwrap_or(IconName::Unknown);
    let artwork = icon.legacy_artwork();
    let uswds_artwork = icon
        .uswds_symbol()
        .map(|id| format!(r#"<use href="{}#{id}"></use>"#, asset!("/assets/vendor/uswds-sprite.svg")));
    rsx! {
        svg { class: if icon == IconName::Bot { "nav-icon bot-icon" } else { "nav-icon" }, view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.6", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", "focusable": "false", role: "img",
            g { class: "legacy-icon", dangerous_inner_html: artwork }
            if let Some(uswds_artwork) = uswds_artwork {
                g { class: "usa-icon", dangerous_inner_html: uswds_artwork }
            }
        }
    }
}
fn identifier_choices() -> Vec<(String, &'static str, &'static str)> {
    once((String::new(), "AUTO", "Auto-detect identifier kind"))
        .chain(PID::iter().filter_map(|kind| {
            let label = match &kind {
                | PID::ARK => Some(("ARK", "Archival Resource Key")),
                | PID::Arxiv => Some(("ARXIV", "arXiv identifier")),
                | PID::DOI => Some(("DOI", "Digital Object Identifier")),
                | PID::Handle => Some(("HDL", "Handle identifier")),
                | PID::ISBN => Some(("ISBN", "International Standard Book Number")),
                | PID::ISNI => Some(("ISNI", "International Standard Name Identifier")),
                | PID::ORCID => Some(("ORCID", "Open Researcher and Contributor ID")),
                | PID::Patent => Some(("PAT", "Patent number")),
                | PID::RAID => Some(("RAiD", "Research Activity Identifier")),
                | PID::ROR => Some(("ROR", "Research Organization Registry")),
                | PID::RRID => Some(("RRID", "Research Resource Identifier")),
                | PID::SWHID => Some(("SWHID", "Software Heritage Identifier")),
                | PID::URN => Some(("URN", "Uniform Resource Name")),
                | _ => None,
            };
            label.map(|(abbreviation, title)| (kind.to_string(), abbreviation, title))
        }))
        .collect()
}
#[component]
fn InfoPage(page: String, #[props(default)] source: String) -> Element {
    let mut collapsed = use_context::<Signal<bool>>();
    let mut oakley_avatar = use_context::<OakleyAvatar>().0;
    let mut oakley_dock = use_context::<OakleyDock>().0;
    let mut oakley_hidden = use_context::<OakleyHidden>().0;
    let mut oakley_notices = use_context::<OakleyNotices>().0;
    let mut oakley_notes = use_context::<OakleyNotes>().0;
    let chat = use_context::<OakleyState>();
    let mut saved_note_hidden = use_context::<SavedNoteHidden>().0;
    let mut map_pins = use_context::<Signal<MapPins>>();
    let mut bookmarks = use_context::<Signal<crate::planning::bookmarks::Bookmarks>>();
    let mut activity_bookmarks = use_context::<Signal<crate::planning::bookmarks::ActivityBookmarks>>();
    let mut session = use_context::<Signal<String>>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let mut storage_status = use_context::<Signal<StorageStatus>>();
    let recovery_timed_out = use_context::<crate::RecoveryTimedOut>().0;
    let mut storage_error = use_signal(String::new);
    let mut storage_message = use_signal(String::new);
    let mut settings_message = use_signal(String::new);
    let mut skipped_folders = use_signal(|| view_memory::remembered_skipped_folders().join(", "));
    let page_settings = use_context::<PageSettings>();
    let sessions = use_context::<ToolSessions>();
    let mut credential_status = use_signal(String::new);
    let mut credential_error = use_signal(String::new);
    let mut credential_message = use_signal(String::new);
    let mut recent_inputs = use_signal(|| (0_usize, 0_usize));
    let mut debug_log = use_signal(|| false);
    use_future(move || async move {
        if let Ok(shown) = script::debug_log_shown().await {
            debug_log.set(shown);
        }
    });
    use_future(move || async move {
        if let Ok(value) = script::read_storage_status().await {
            storage_status.set(StorageStatus::from(&value));
        }
    });
    use_future(move || async move {
        if let Ok(host) = script::credential_status().await {
            credential_status.set(host);
        }
    });
    use_future(move || async move {
        if let Ok(counts) = script::read_remote_history_counts().await {
            recent_inputs.set(counts);
        }
    });
    let title = match page.as_str() {
        | "portfolio" => "Portfolio",
        | "graph" => "Graph",
        | "dashboard" => "Dashboard",
        | "geospatial" => "Geospatial",
        | "install" => "Install ACORN Research Intelligence",
        | "host" => "Desktop",
        | "bot" => "Bot",
        | "export" => "Export",
        | "skill" | "skills" => "Skills",
        | "settings" => "Settings",
        | "webmcp" => "WebMCP",
        | "about" => "About ACORN Research Intelligence",
        | _ => "Page not found",
    };
    let document_title = if title.ends_with(APP_NAME) {
        title.to_owned()
    } else {
        format!("{title} · {APP_NAME}")
    };
    let sources = workspace.read().bucket_list();
    let source_summary = (!sources.is_empty()).then(|| {
        sources
            .values()
            .map(|bucket| format!("{} · {}/{}", bucket.source.kind, bucket.source.host, bucket.source.project))
            .collect::<Vec<_>>()
            .join("; ")
    });
    let StorageStatus {
        bytes: saved_bytes,
        failed: save_failed,
        usage: site_usage,
        quota: site_quota,
        ..
    } = storage_status();
    let site_estimate = site_usage.zip(site_quota).filter(|(_, quota)| *quota > 0);
    let saved_label = if recovery_timed_out() {
        "Unavailable while recovery is stalled".to_string()
    } else if saved_bytes > 0 {
        storage_size(saved_bytes as u64)
    } else {
        "No saved files".to_string()
    };
    rsx! {
        document::Title { "{document_title}" }
        section { class: if page == "export" { "page tool-page" } else { "page info-page" }, "data-page": "{page}", h1 { class: "page-title", title: RAD_TITLE, Icon { name: match page.as_str() { "portfolio" | "dashboard" => "portfolio", "graph" => "graph", "geospatial" => "globe", "install" | "export" => "download", "skill" | "skills" => "book", "settings" => "settings", "bot" => "bot", "webmcp" => "link", _ => "info" } }
            Abbreviated { text: title }
        }
            match page.as_str() {
                "portfolio" => rsx! { Portfolio {} },
                "graph" => rsx! { ResearchGraphPage {} },
                "dashboard" => rsx! { Portfolio { source } },
                "geospatial" => rsx! { Geospatial {} },
                "host" => rsx! { crate::host::Host {} },
                "bot" => rsx! { crate::host::Bots {} },
                "export" => rsx! { crate::host::Exports {} },
                "install" => rsx! { Install {} },
                "skill" | "skills" => rsx! { Skills { initial: "acorn" } },
                "webmcp" => rsx! { WebMcp {} },
                "settings" => rsx! { p { class: "lede", "Appearance and your local session." }
                    details { class: "card settings-section", id: "appearance-settings", summary { class: "settings-section-summary", h2 { Icon { name: "eye" } "Appearance" } }
                        div { class: "theme-selector-grid", role: "group", "aria-label": "Themes",
                            div { class: "theme-selector theme-selector-acorn", role: "group", "aria-label": "ACORN theme",
                                button { class: "theme-selector-activate theme-selector-acorn-activate", r#type: "button", "aria-label": "Use ACORN theme (System)", title: "Use ACORN theme, following your system preference", onclick: move |_| { script::choose_theme("system"); },
                                    span { class: "theme-thumbnail", "aria-hidden": "true",
                                        span { class: "theme-thumbnail-half theme-thumbnail-half-light", span { class: "theme-thumbnail-sidebar" } span { class: "theme-thumbnail-content" } }
                                        span { class: "theme-thumbnail-half theme-thumbnail-half-dark", span { class: "theme-thumbnail-sidebar" } span { class: "theme-thumbnail-content" } }
                                    }
                                    span { class: "theme-selector-name", Abbreviated { text: "ACORN" } }
                                }
                                div { class: "theme-choices", role: "group", "aria-label": "ACORN color mode",
                                    for theme in crate::themes_generated::THEMES.iter().filter(|theme| theme.group == "ACORN").rev() {
                                        button { "aria-label": theme.label, "data-theme-choice": theme.id, "aria-pressed": "false", onclick: move |_| { script::choose_theme(theme.id); }, "{theme.label}" }
                                    }
                                    button { "aria-label": "System", "data-theme-choice": "system", "aria-pressed": "false", onclick: move |_| { script::choose_theme("system"); }, "System" }
                                }
                            }
                            for theme in crate::themes_generated::THEMES.iter().filter(|theme| theme.group != "ACORN") {
                                if theme.accents.is_empty() {
                                    button { class: "theme-selector {theme.picker_class}", "data-theme-choice": theme.id, "aria-pressed": "false", onclick: move |_| { script::choose_theme(theme.id); },
                                        span { class: "theme-thumbnail", "aria-hidden": "true", span { class: "theme-thumbnail-sidebar" } span { class: "theme-thumbnail-content" } }
                                        span { class: "theme-selector-name", "{theme.label}" }
                                        span { class: "theme-selector-note", "{theme.note}" }
                                    }
                                } else {
                                    div { class: "theme-selector {theme.picker_class}", role: "group", "aria-label": "{theme.label} theme", "data-grid-accent": "tron",
                                        button { class: "theme-selector-activate", "data-theme-choice": theme.id, "aria-label": "Use {theme.label} theme", "aria-pressed": "false", onclick: move |_| { script::choose_theme(theme.id); },
                                            span { class: "theme-thumbnail", "aria-hidden": "true", span { class: "theme-thumbnail-sidebar" } span { class: "theme-thumbnail-content" } }
                                            span { class: "theme-selector-name", "{theme.label}" }
                                        }
                                        span { class: "theme-selector-note", "{theme.note}" }
                                        div { class: "grid-accent-choices", role: "group", "aria-label": "Grid accent color",
                                            for (accent, label) in theme.accents.iter().copied() {
                                                button { class: "grid-accent-choice", "data-grid-accent-choice": accent, "aria-label": "{label} accent", "aria-pressed": "false", onclick: move |_| { script::choose_grid_accent(accent); } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        p { id: "theme-mode", class: "small muted", "Following your system preference." }
                        div { class: "syntax-theme-field",
                            span { id: "syntax-theme-label", "Code syntax highlighting" }
                            div { class: "syntax-theme-choices", role: "group", "aria-labelledby": "syntax-theme-label",
                                for (choice, label) in [("auto", "Match theme"), ("acorn-light", "ACORN Light"), ("dracula", "Dracula"), ("github", "GitHub"), ("gruvbox", "Gruvbox"), ("material-dark", "Material Dark"), ("night-owl", "Night Owl"), ("nord", "Nord"), ("one-dark", "One Dark Pro"), ("solarized", "Solarized"), ("uswds", "USWDS"), ("vscode", "VS Code")] {
                                    button { r#type: "button", "data-syntax-theme-choice": choice, "aria-pressed": "false", onclick: move |_| { script::choose_syntax_theme(choice); }, Abbreviated { text: label } }
                                }
                            }
                        }
                        div { class: "code-block syntax-theme-preview", "aria-label": "Syntax theme preview",
                            pre { code { class: "syntax",
                                span { class: "token keyword", "const" } " oakley = {{\n  "
                                span { class: "token property", "name" } ": " span { class: "token string", "\"Oakley\"" } ",\n  "
                                span { class: "token property", "blinks" } ": " span { class: "token number", "2" } "\n}};\n"
                                span { class: "token keyword", "function" } " " span { class: "token function", "greet" } "(agent) {{\n  "
                                span { class: "token keyword", "return" } " " span { class: "token string", "\"Hello, \"" } " + agent.name;\n}}\n"
                                span { class: "token function", "greet" } "(oakley);"
                            } }
                        }
                        SettingsTransfer {}
                        div { class: "settings-reset", role: "group", "aria-labelledby": "clear-settings-title",
                            div { class: "settings-reset-note", id: "clear-settings-note",
                                h3 { id: "clear-settings-title", "Go back to the default settings" }
                                p { "This clears your theme, code colors, sidebar, selected tabs and dashboard layout, your Portfolio, graph and globe views, the folders skipped when loading, and what you chose in each page's Settings. Oakley, the tour and any notices you closed go back to how they started." }
                                p { class: "settings-reset-kept", Icon { name: "check" } "Your files and bookmarks are kept." }
                            }
                            button { class: "danger", "aria-describedby": "clear-settings-note", onclick: move |_| async move {
                                collapsed.set(false);
                                oakley_avatar.set(AvatarStyle::default());
                                oakley_dock.set(DockEdge::default());
                                oakley_hidden.set(oakley::initially_hidden(None, oakley::available()));
                                oakley_notices.set(oakley::available());
                                saved_note_hidden.set(false);
                                skipped_folders.set(DEFAULT_SKIPPED_FOLDERS.to_owned());
                                let _ = js_sys::Reflect::set(&js_sys::global(), &"acornInitialSidebarCollapsed".into(), &false.into());
                                let settings_cleared = page_settings.clear();
                                sessions.reset_all_settings();
                                let cleared = script::clear_appearance().await.unwrap_or(false) && settings_cleared;
                                settings_message.set(if cleared {
                                    "Saved appearance, sidebar, tour, dashboard, graph, globe, Portfolio view, skipped folders, page settings, settings section, and tab states cleared."
                                } else {
                                    "Some saved settings could not be cleared. Check browser storage and retry."
                                }.into());
                            }, "Clear saved settings" }
                            if !settings_message().is_empty() { p { role: "status", class: "status", "{settings_message}" } }
                        }
                    }
                    details { class: "card settings-section", id: "assistant-settings", summary { class: "settings-section-summary", h2 { Icon { name: "bot" } "Oakley assistant" } }
                        p { class: "small muted", "Oakley is the AI chat assistant docked at the edge of each page. It starts hidden in the browser and shown in the desktop app. Your choice is saved until you change it or clear saved settings." }
                        div { class: "oakley-visibility",
                            oakley::OakleyToggle { icon: "bot", label: "Show Oakley", checked: !oakley_hidden(), disabled: false, onchange: move |shown: bool| { oakley_hidden.set(!shown); script::set_oakley_hidden(!shown); } }
                            oakley::OakleyNoticeChoice {}
                        }
                        if oakley_hidden() {
                            p { class: "small muted", "Show Oakley to set up its connection, research context and permissions." }
                        } else {
                            div { class: "oakley-visibility oakley-choice-fields", oakley::OakleyDockChoice {} oakley::OakleyAvatarChoice {} }
                            oakley::OakleySettings {}
                        }
                    }
                    details { class: "card settings-section", id: "app-data", summary { class: "settings-section-summary", h2 { Icon { name: "folder-open" } "Your data" } }
                        dl { class: "result-fields", dt { "Loaded now" } dd { "{workspace.read().files.len()} files · {workspace.read().portfolio().len()} validated activities" } if let Some(source_summary) = source_summary { dt { "Bucket source" } dd { "{source_summary}" } } }
                        SkippedFoldersField { value: skipped_folders }
                        p { class: "small muted", "Download includes the workspace currently open in this tab. It cannot include saved files that browser storage could not recover." }
                        div { class: "actions",
                            button { disabled: workspace.read().files.is_empty(), onclick: move |_| {
                                script::download_workspace(&workspace.read());
                            }, "Download open workspace" }
                            if !oakley::available() {
                                button { disabled: workspace.read().files.is_empty() || workspace.read().bytes() > 2 * 1024 * 1024, title: "Export project files as ZIP (up to 2 MiB)", onclick: move |_| script::download_project(&workspace().files), "Download current project ZIP" }
                            }
                        }
                        if oakley::available() {
                            p { class: "small muted", "To save the project files as a folder, review them under Workspace folder on the Export page. " Link { to: Route::Page { page: "export".into() }, "Save project folder →" } }
                        }
                    }
                    details { class: "card browser-storage settings-section", id: "browser-storage", summary { class: "settings-section-summary", h2 { Icon { name: "database" } "Browser storage" }
                        if recovery_timed_out() || save_failed || !storage_error().is_empty() { span { class: "settings-section-alert", "Needs attention" } }
                    }
                        SavedSources {}
                        ProtectData {}
                        if let Some((site_usage, site_quota)) = site_estimate {
                            div { class: "storage-usage-label", span { "Site usage" } strong { "{storage_size(site_usage)} of about {storage_size(site_quota)}" } }
                            progress { value: "{site_usage}", max: "{site_quota}", "aria-label": "Site storage used" }
                            p { class: "small muted", Abbreviated { text: "The browser estimates this usage and sets the quota. Values may be rounded or delayed; ACORN cannot increase the quota." } }
                        } else {
                            p { class: "small muted", "Site usage estimate unavailable in this browser." }
                        }
                        dl { class: "result-fields", dt { Abbreviated { text: "ACORN saved workspace" } } dd { "{saved_label}" } dt { "Latest save" } dd { if save_failed { "Failed" } else { "No failure reported" } } }
                        p { class: "small muted", Abbreviated { text: "The saved-workspace size measures ACORN content. Site usage is the browser’s estimate for this origin, not total disk space or downloaded assets; cache coverage varies by browser." } }
                        if recovery_timed_out() { p { role: "alert", class: "error", Abbreviated { text: "The saved workspace database is not responding. Reloading repeats the same read. Close and reopen the browser to try recovery. ACORN has not erased that database. Deletion is disabled until storage responds." } } }
                        div { class: "actions",
                            button { onclick: move |_| async move {
                                storage_message.set("Refreshing browser estimate…".into());
                                let estimate = script::refresh_storage_status().await;
                                if let Ok(value) = estimate {
                                    storage_status.set(StorageStatus::from(&value));
                                    storage_message.set("Browser estimate refreshed.".into());
                                } else {
                                    storage_message.set("Could not refresh the browser estimate.".into());
                                }
                            }, "Refresh estimate" }
                            button { onclick: move |_| {
                                let plans_cleared = crate::planning::bookmarks::Bookmarks::forget();
                                let activities_cleared = crate::planning::bookmarks::ActivityBookmarks::forget();
                                if plans_cleared { bookmarks.set(crate::planning::bookmarks::Bookmarks::default()); }
                                if activities_cleared { activity_bookmarks.set(crate::planning::bookmarks::ActivityBookmarks::default()); }
                                storage_message.set(if plans_cleared && activities_cleared { "Planning and Portfolio bookmarks cleared." } else { "Bookmarks could not be cleared. Check browser storage and retry." }.into());
                            }, "Clear bookmarks" }
                            button { class: "danger", disabled: recovery_timed_out(), onclick: move |_| async move {
                                let deleted = script::clear_app_data().await;
                                let searches_deleted = page_settings.forget_searches();
                                workspace.set(Workspace::default());
                                session.set(String::new());
                                map_pins.set(MapPins::default());
                                bookmarks.set(crate::planning::bookmarks::Bookmarks::default());
                                activity_bookmarks.set(crate::planning::bookmarks::ActivityBookmarks::default());
                                oakley_notes.set(Notes::default());
                                chat.forget();
                                credential_error.set(String::new());
                                credential_message.set(String::new());
                                if let Ok((workspace_deleted, remote_deleted, traces_deleted)) = deleted {
                                    if workspace_deleted { storage_status.set(StorageStatus::default()); window_sync::notify_storage(WORKSPACE_CHANGED); }
                                    if remote_deleted { recent_inputs.set((0, 0)); credential_status.set(String::new()); }
                                    if workspace_deleted && remote_deleted && traces_deleted && searches_deleted {
                                        storage_error.set(String::new());
                                        script::notify_workspace_deleted();
                                    } else {
                                        storage_error.set("Open session cleared, but some saved browser data could not be deleted. Clear this site's data in your browser and retry.".into());
                                    }
                                } else {
                                    storage_error.set("Open session cleared, but saved browser data could not be verified. Clear this site's data in your browser and retry.".into());
                                }
                            }, "Delete all data" }
                        }
                        if !storage_message().is_empty() { p { role: "status", class: "status", "{storage_message}" } }
                        if !storage_error().is_empty() { p { role: "alert", class: "error", "{storage_error}" } }
                        if save_failed && !recovery_timed_out() { p { role: "alert", class: "error", "Workspace saving failed. Your current session remains open, but the saved copy was not updated. Free browser storage or reload if another tab changed this workspace." } }
                        p { class: "small muted", "Deletes loaded and saved files, tool input, map pins, Planning and Portfolio bookmarks, recent bucket inputs, opened folders, Oakley's notes and conversation, saved graph layouts, saved searches, and repository tokens in this tab. Clear bookmarks removes only Planning and Portfolio bookmarks. Other settings, such as your theme, dashboard layout and what you chose on each page, remain until Clear saved settings is used." } }
                    details { class: "card settings-section", id: "repository-access", summary { class: "settings-section-summary", h2 { Icon { name: "shield" } "Repository access" } }
                        p { class: "small muted", "Repository tokens are scoped to each provider and HTTPS host. Add or replace them beside the repository loader on Home." }
                        p { class: "small", if credential_status().is_empty() { "No repository tokens in this tab." } else { "Repository tokens stored for {credential_status}." } }
                        div { class: "actions credential-actions", Link { to: Route::Home {}, "Add or replace token on Home →" }
                            button { class: "danger", disabled: credential_status().is_empty(), onclick: move |_| async move { if matches!(script::clear_credential().await, Ok(true)) { credential_status.set(String::new()); credential_error.set(String::new()); credential_message.set("Repository tokens removed from this tab.".into()); } else { credential_error.set("Could not remove repository tokens from this tab.".into()); credential_message.set(String::new()); } }, "Forget all repository tokens" } }
                        if !credential_message().is_empty() { p { role: "status", class: "status", "{credential_message}" } }
                        if !credential_error().is_empty() { p { role: "alert", class: "error", "{credential_error}" } }
                        p { class: "small muted", "Tokens use session storage only in a secure browser context. They survive reloads in this tab, remain separate from saved workspace data, and expire when this tab session ends. Revoke a token at its provider if needed." }
                    }
                    details { class: "card settings-section", id: "recent-bucket-inputs", summary { class: "settings-section-summary", h2 { Icon { name: "list" } "Recent bucket inputs" } }
                        p { class: "small muted", "This browser remembers repository URLs and branch, tag, or commit entries for suggestions. It does not store a token in this history." }
                        p { class: "small", "{recent_inputs().0} repository URLs · {recent_inputs().1} refs remembered" }
                        div { class: "actions", button { class: "danger", disabled: recent_inputs() == (0, 0), onclick: move |_| async move {
                            if let Ok(counts) = script::clear_remote_history_counts().await { recent_inputs.set(counts); }
                        }, "Clear recent bucket inputs" } }
                    }
                    details { class: "card settings-section", id: "release-settings", summary { class: "settings-section-summary", h2 { Icon { name: "download" } "Release" } } p { title: RAD_TITLE, Abbreviated { text: "{APP_NAME} · v{VERSION}" } } SkillPanel { id: "acorn", compact: true }
                        div { class: "actions", Link { to: Route::Page { page: "skills".into() }, "Skills →" } Link { to: Route::Page { page: "install".into() }, "Install options →" } }
                    }
                    details { class: "card settings-section", id: "debug-settings", summary { class: "settings-section-summary", h2 { Icon { name: "code" } "Debugging" } }
                        p { class: "small muted", "The debug log records script errors, console warnings, pauses where the page stops responding, and slow details panels from the moment the page loads. Show it to read them on devices without a developer console, such as an iPad. Your choice is saved in this browser." }
                        div { class: "oakley-visibility",
                            oakley::OakleyToggle { icon: "code", label: "Show debug log", checked: debug_log(), disabled: false, onchange: move |shown: bool| { debug_log.set(shown); script::show_debug_log(shown); } }
                        }
                    }
                },
                "about" => rsx! { p { class: "lede", {ACORN} } a { class: "card source-card", href: "https://code.ornl.gov/metascience/acorn", target: "_blank", rel: "noopener noreferrer", div { img { src: BANNER_ACORN, alt: "", width: "32" } h2 { AppName {} } } span { "View source ↗" } } h2 { "Agent skills" } p { Abbreviated { text: "ACORN Research Intelligence provides local research tools. The matching ACORN, Diagrams, Planning and Praxis skills explain their workflows in your agent environment." } } div { class: "actions", Link { to: Route::Page { page: "skills".into() }, "Explore the skills →" } Link { to: Route::Page { page: "install".into() }, "Install options →" } } div { class: "about-principles", div { class: "card", h2 { "Local by default" } p { "Local tools run on this device. Remote sources load when requested. Desktop agents receive content only with your consent. No telemetry." } } div { class: "card", h2 { "One workspace" } p { Abbreviated { text: "ACORN Research Intelligence combines portable research tools, read-only planning portfolios and four agent skills. Desktop development builds add native file dialogs and opt-in agent assistance." } } } } PlanningAbout {} Technology {} div { class: "card ai-disclosure", a { href: "https://www.aihonestybadge.com/ai-assisted-badge", target: "_blank", rel: "noopener noreferrer", img { src: asset!("/assets/ai-assisted.svg"), alt: "AI Assisted", width: "113", height: "20" } } h2 { "AI-use disclosure" } p { "AI tools assisted with code, documentation and design under human direction. The maintainer reviews and tests the work. Review generated code before use." } div { class: "agent-links",
                    for (id, name, url) in [("claude", "Claude", "https://claude.com/product/overview"), ("codex", "Codex", "https://openai.com/codex/"), ("copilot", "GitHub Copilot", "https://github.com/features/copilot"), ("microsoft", "Microsoft 365 Copilot", "https://www.microsoft.com/microsoft-365/copilot")] {
                        a { href: url, target: "_blank", rel: "noopener noreferrer", img { src: format!("{}#{id}", asset!("/assets/agent-marks.svg")), alt: "", width: "20", height: "20", "data-mark": id } "{name}" }
                    }
                } } p { class: "muted", "Developed at Oak Ridge National Laboratory · Open-source research tools" } },
                _ => rsx! { div { class: "card missing-page-card",
                    div { class: "missing-page-copy", p { "This route is not available." } Link { to: Route::Home {}, "Return Home" } }
                    img { class: "missing-page-gif", src: asset!("/assets/my_acorn_is_missing.gif"), alt: "My acorn is missing", width: "400", height: "237" }
                } },
            }
        }
    }
}
/// Review tab named by the URL fragment, else the last saved Review tab.
fn initial_review_tab() -> Tool {
    let current = js_sys::Reflect::get(&js_sys::global(), &"location".into())
        .ok()
        .and_then(|location| js_sys::Reflect::get(&location, &"hash".into()).ok())
        .and_then(|hash| hash.as_string())
        .unwrap_or_default();
    let initial = js_sys::Reflect::get(&js_sys::global(), &"acornInitialReviewFragment".into())
        .ok()
        .and_then(|hash| hash.as_string())
        .unwrap_or_default();
    let requested = if current.is_empty() {
        initial
    } else {
        current.trim_start_matches('#').to_owned()
    };
    let fragment = if requested.is_empty() {
        view_memory::remembered(REVIEW_PAGE).unwrap_or_default()
    } else {
        requested
    };
    Tool::from(fragment.as_str())
}
fn metadata_format_choice(tool: Tool, standard: &str, format: &MimeType) -> bool {
    let acre = matches!(tool, Tool::Format | Tool::Standard) && acre_standard(standard);
    if acre {
        matches!(format, MimeType::Json | MimeType::Jsonc | MimeType::Toml | MimeType::Yaml)
    } else if tool != Tool::Format {
        true
    } else {
        let dublin_core = matches!(
            format,
            MimeType::Json | MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle | MimeType::Yaml
        );
        let activity = matches!(
            format,
            MimeType::Json | MimeType::Jsonc | MimeType::Markdown | MimeType::Toml | MimeType::Yaml | MimeType::Zon
        );
        match standard {
            | "citation-file-format" => matches!(format, MimeType::Cff | MimeType::Json | MimeType::Yaml),
            | "datacite" | "invenio" => matches!(format, MimeType::Json | MimeType::Yaml),
            | "dublin-core" => dublin_core,
            | _ => activity,
        }
    }
}
pub(crate) fn metadata_standard_choices(include_acre: bool) -> Vec<(String, String, &'static str)> {
    STANDARD_CHOICES
        .iter()
        .copied()
        .flat_map(|(standard, abbreviation, title)| {
            let acre = include_acre && standard == Standard::ResearchActivityData;
            let inserted = acre.then_some((
                "application-configuration-research-enablement".to_owned(),
                "ACRE".to_owned(),
                "Application Configuration for Research Enablement",
            ));
            inserted
                .into_iter()
                .chain(core::iter::once((standard.to_string(), abbreviation.to_owned(), title)))
        })
        .collect()
}
/// The "Page not found" page inside the workspace, for an address no other route matches.
#[component]
fn NotFound(segments: Vec<String>) -> Element {
    rsx! { InfoPage { page: segments.join("/") } }
}
/// Render an editable number with touch-sized increment and decrement controls.
#[component]
pub(crate) fn NumberStepper(
    label: &'static str,
    value: String,
    fallback: f64,
    #[props(default)] min: Option<f64>,
    #[props(default)] max: Option<f64>,
    #[props(default)] disabled: bool,
    #[props(default)] step: Option<&'static str>,
    onchange: EventHandler<String>,
) -> Element {
    let current = value.parse::<f64>().unwrap_or(fallback);
    let lower = min.unwrap_or(f64::NEG_INFINITY);
    let upper = max.unwrap_or(f64::INFINITY);
    let min_value = min.map(|n| n.to_string());
    let max_value = max.map(|n| n.to_string());
    rsx! {
        input { class: "number-plain", r#type: "number", step: step.unwrap_or("1"), min: min_value.clone(), max: max_value.clone(), disabled, value: value.clone(), placeholder: "{fallback}", "aria-label": "{label}", oninput: move |event| onchange.call(event.value()) }
        div { class: "integer-stepper",
            button { r#type: "button", "aria-label": "Decrease {label}", disabled: disabled || current <= lower, onclick: move |_| onchange.call((current - 1.0).max(lower).to_string()),
                svg { class: "choice-chevron", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", path { d: "m15 6-6 6 6 6" } }
            }
            input { r#type: "number", step: step.unwrap_or("1"), min: min_value, max: max_value, disabled, value, placeholder: "{fallback}", "aria-label": "{label}", oninput: move |event| onchange.call(event.value()) }
            button { r#type: "button", "aria-label": "Increase {label}", disabled: disabled || current >= upper, onclick: move |_| onchange.call((current + 1.0).min(upper).to_string()),
                svg { class: "choice-chevron", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true", path { d: "m9 6 6 6-6 6" } }
            }
        }
    }
}
/// The OFF and ON options of a two-state [`SegmentedChoice`].
pub(crate) fn off_on_choices() -> Vec<(String, String, String)> {
    vec![("off".into(), "OFF".into(), String::new()), ("on".into(), "ON".into(), String::new())]
}
#[component]
fn Page(page: String) -> Element {
    if page == "home" {
        rsx! { Home {} }
    } else if matches!(page.as_str(), "metadata" | "review" | "research-activity" | "metadata-standard") {
        rsx! { ToolWorkspace { key: "{page}", initial_tool: Tool::Standard, review: true } }
    } else if matches!(page.as_str(), "software" | "big-o") {
        rsx! { crate::software::Software { key: "{page}", page } }
    } else if let Some(tool) = Tool::iter().find(|tool| tool.slug() == page) {
        rsx! { ToolWorkspace { key: "{page}", initial_tool: tool, review: tool.is_review() } }
    } else {
        rsx! { InfoPage { page } }
    }
}
#[component]
fn PlanningAbout() -> Element {
    rsx! {
        section { class: "card about-planning", h2 { "Research and planning in one workspace" }
            p { "Browse research activities alongside read-only planning portfolios. Load a local folder, a public GitHub or GitLab repository, or an authorized repository snapshot; each source keeps its own identity." }
            p { "Planning includes an ordered Overview, Phase Tracker, Graph and Search. A plan is related to the plans it shares links with and to the research files it links to in its own repository or folder." }
            div { class: "actions", Link { to: Route::Page { page: "planning".into() }, "Open Planning →" } }
            p { class: "small muted", Abbreviated { text: "Planning behavior draws on the open-source OKF Plan Browser. ACORN implements it in the existing workspace; viewing a plan does not execute it or change its source." } }
        }
        section { class: "card about-planning about-okf", h2 { "Open Knowledge Format" }
            p { "Planning portfolios follow the idea behind the Open Knowledge Format (OKF), an open, vendor-neutral specification introduced by Google Cloud for knowledge that people and AI agents both read: a directory of Markdown files with YAML frontmatter, cross-linked with ordinary Markdown links and kept in version control." }
            p { "A " code { ".wiki" } " portfolio uses the same building blocks. Each plan is a Markdown file whose frontmatter names its " code { "type" } ", such as " code { "Plan" } " or " code { "Epic" } Abbreviated { text: "; plans link to each other and to the code they change, and agents maintain them through the Planning skill. ACORN does not validate portfolios against OKF: folder plans use " } code { "index.md" } " as the plan itself, a filename OKF reserves for directory listings." }
            div { class: "actions",
                a { href: "https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md", target: "_blank", rel: "noopener noreferrer", "Read the OKF specification ↗" }
                a { href: "https://cloud.google.com/blog/products/data-analytics/how-the-open-knowledge-format-can-improve-data-sharing", target: "_blank", rel: "noopener noreferrer", "Google Cloud announcement ↗" }
            }
            p { class: "small muted", "OKF v0.3 · Apache-2.0 · announced June 12, 2026." }
        }
        section { class: "card about-planning", h2 { "Skills and releases" }
            p { Abbreviated { text: "The ACORN, Diagrams, Planning and Praxis agent skills can be inspected and downloaded. Contributors can check them with offline Waza evaluations; model-backed comparisons are optional and may contact a configured provider." } }
            p { "Browser tools run locally by default. Repository downloads contact the selected host, and Desktop agent assistance requires a separate selection and consent. Desktop installation channels are listed on Install with their current availability." }
            div { class: "actions", Link { to: Route::Page { page: "skills".into() }, "View Skills →" } Link { to: Route::Page { page: "install".into() }, "View release options →" } }
        }
    }
}
async fn prepare_url_draft(content: String) -> Result<Workspace, String> {
    let path = dated_path("index.json", &added_folder().await);
    let file = SuppliedFile {
        path: path.clone(),
        content: content.into(),
    };
    let mut loaded = Workspace::default().replace(Selection {
        files: vec![file],
        skipped: 0,
    });
    if loaded.files.len() != 1 || loaded.skipped != 0 {
        Err("This draft exceeds the workspace limits.".into())
    } else {
        let validations = validate_files(loaded.files.clone()).await;
        match validations.into_iter().find(|(checked, _)| checked == &path) {
            | Some((_, Ok(value))) if value.get("valid").and_then(Value::as_bool) == Some(true) => {
                loaded.validations.insert(path, value);
                Ok(loaded)
            }
            | _ => Err("This draft must be valid RADS JSON before creating a project.".into()),
        }
    }
}
pub(crate) async fn read_local_file(file: FileData, limit: usize) -> Result<String, String> {
    if file.size() > limit as u64 {
        Err(format!("File exceeds the {limit}-byte limit. Current content is unchanged."))
    } else {
        file.read_bytes()
            .await
            .map_err(|_| "Could not read this file. Current content is unchanged.".into())
            .and_then(|bytes| {
                String::from_utf8(bytes.to_vec())
                    .map_err(|_| "Choose a UTF-8 text file. Current content is unchanged.".into())
                    .and_then(|text| {
                        if text.len() <= limit {
                            Ok(text)
                        } else {
                            Err(format!("File exceeds the {limit}-byte limit. Current content is unchanged."))
                        }
                    })
            })
    }
}
#[component]
fn ReadabilityControls(
    label: &'static str,
    metric: String,
    threshold: String,
    onmetric: EventHandler<String>,
    onthreshold: EventHandler<String>,
) -> Element {
    let selected_metric = ReadabilityType::from(metric.as_str());
    let fallback = selected_metric.maximum_allowed();
    let score_label = if selected_metric == ReadabilityType::FRES {
        "Minimum readability score"
    } else {
        "Maximum readability score"
    };
    rsx! {
        div { class: "readability-controls",
            ChoiceField { label, value: metric, choices: ReadabilityType::iter().map(|choice| { let value = choice.to_string(); (value.clone(), value.to_uppercase(), choice.full_name()) }).collect(), width: 52, widths: Vec::new(), onchange: onmetric }
            div { class: "readability-threshold-field",
                span { if selected_metric == ReadabilityType::FRES { "Min" } else { "Max" } }
                NumberStepper { label: score_label, value: threshold, fallback, step: Some("any"), onchange: onthreshold }
            }
        }
    }
}
#[component]
pub(crate) fn ResultTree(value: Value, depth: usize) -> Element {
    match value {
        | Value::Object(fields) => {
            rsx! { dl { class: "result-fields", for (name, value) in fields { div { class: "result-field", dt { "{name}" } dd { ResultTree { value, depth: depth.saturating_add(1) } } } } } }
        }
        | Value::Array(items) => {
            let count = items.len();
            rsx! { div { if count == 0 { span { class: "muted", "None" } } for (index, item) in items.into_iter().take(100).enumerate() { div { class: "result-item", key: "{index}", ResultTree { value: item, depth: depth.saturating_add(1) } } } if count > 100 { p { "Showing 100 of {count} entries. Download JSON for the full result." } } } }
        }
        | Value::String(text) => rsx! { span { class: "result-text", "{text}" } },
        | Value::Null => rsx! { span { class: "muted", "Not provided" } },
        | other => rsx! { span { "{other}" } },
    }
}
/// URL fragment of a Review tab; empty for the default Metadata Standard tab.
fn review_fragment(tool: Tool) -> &'static str {
    match tool {
        | Tool::Fair => "fair",
        | Tool::Readability => "readability",
        | Tool::Activity | Tool::Standard | Tool::Crosswalk | Tool::Diff | Tool::Discover | Tool::Format | Tool::Inspect | Tool::BigO => "",
    }
}
fn sample_activity_path(workspace: &Workspace) -> Option<String> {
    workspace
        .activities()
        .into_iter()
        .find(|(file, _)| source_key(&file.path) == SAMPLE_FOLDER && file.path.ends_with("/index.json"))
        .map(|(file, _)| file.path.clone())
}
/// Replace a still-loaded source after rechecking content and workspace limits.
pub(crate) fn saved_editor_workspace(
    workspace: &Workspace,
    source: Option<&SuppliedFile>,
    content: &str,
    limit: usize,
) -> Option<(Workspace, SuppliedFile)> {
    editor_source_file(workspace, source)
        .filter(|file| !content.trim().is_empty() && &*file.content != content && editor_save_allowed(workspace, file, content, limit))
        .and_then(|file| {
            let mut next = workspace.clone();
            next.files
                .iter_mut()
                .find(|stored| stored.path == file.path)
                .map(|stored| stored.content = content.into())
                .map(|()| {
                    (
                        next.with_stale_validation(&file.path),
                        SuppliedFile {
                            path: file.path,
                            content: content.into(),
                        },
                    )
                })
        })
}
/// "Scroll to top" icon button for a scrolling details panel. Place it last inside the element that scrolls: it sticks
/// to that panel's lower right corner, and `scroll-top.js` shows it once the panel has scrolled down and scrolls the
/// panel back to the top when clicked.
#[component]
pub(crate) fn ScrollTopButton() -> Element {
    rsx! { button { r#type: "button", class: "scroll-top", "data-shown": "false", "aria-label": "Scroll to top", title: "Scroll to top", Icon { name: "chevron-up" } } }
}
/// Render an equal-width segmented toggle group whose highlight slides to the selected option.
///
/// Each choice is `(value, label, title)`. With `icons`, each option shows its icon and uses the label as its accessible name;
/// with `labeled` too, the label is also shown beside the icon.
/// When `value` names no choice, no option is pressed and the highlight is hidden.
#[component]
pub(crate) fn SegmentedChoice(
    label: String,
    value: String,
    choices: Vec<(String, String, String)>,
    #[props(default = "vocabulary-choices")] class: &'static str,
    #[props(default)] disabled: bool,
    #[props(default)] icons: Vec<&'static str>,
    #[props(default)] labeled: bool,
    /// The enclosing fieldset's legend already names the group, so the options are not wrapped in a second named group.
    #[props(default)]
    legend: bool,
    onchange: EventHandler<String>,
) -> Element {
    let count = choices.len();
    let position = choices.iter().position(|(option, _, _)| option == &value);
    let selected = position.unwrap_or_default();
    rsx! {
        div { class, role: (!legend).then_some("group"), "aria-label": (!legend).then_some(label), "data-selected": position.is_some(), style: "--choice-count:{count};--choice-index:{selected}",
            for (index, (option, text, title)) in choices.into_iter().enumerate() {
                button { r#type: "button", disabled, title: (!title.is_empty()).then_some(title), "aria-pressed": option == value, "aria-label": icons.get(index).filter(|_| !labeled).map(|_| text.clone()),
                    onclick: move |_| onchange.call(option.clone()),
                    if let Some(icon) = icons.get(index).copied() { Icon { name: icon } }
                    if labeled || icons.get(index).is_none() { "{text}" }
                }
            }
        }
    }
}
#[component]
fn Shell() -> Element {
    let mut collapsed = use_context::<Signal<bool>>();
    let oakley_avatar = use_context::<OakleyAvatar>().0;
    let oakley_hidden = use_context::<OakleyHidden>().0;
    let mut drawer = use_signal(|| false);
    let initial_theme = js_sys::Reflect::get(&js_sys::global(), &"acornInitialTheme".into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| "light".into());
    let initial_grid_accent = js_sys::Reflect::get(&js_sys::global(), &"acornInitialGridAccent".into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| "tron".into());
    let initial_syntax_theme = js_sys::Reflect::get(&js_sys::global(), &"acornInitialSyntaxTheme".into())
        .ok()
        .and_then(|value| value.as_string())
        .unwrap_or_else(|| "auto".into());
    let initial_color_scheme = crate::themes_generated::THEMES
        .iter()
        .find(|theme| theme.id == initial_theme)
        .map_or("dark", |theme| theme.color_scheme);
    let initial_branding = crate::themes_generated::THEMES
        .iter()
        .find(|theme| theme.id == initial_theme)
        .map_or("dark", |theme| theme.branding);
    let initially_dark = initial_theme == "dark";
    let initially_uswds = initial_theme == "uswds";
    let initially_retro = initial_theme == "retro";
    let route = use_route::<Route>();
    let window_type = WindowType::for_route(&route, editor_popout(), oakley::is_chat_window());
    // A window keeps its type for as long as it is open.
    if !oakley::is_chat_window() {
        oakley::use_chat_window();
    }
    match (oakley::is_chat_window(), editor_popout()) {
        | (true, _) => {}
        | (false, true) => oakley::use_opener_fixes(),
        | (false, false) => oakley::use_fixes(),
    }
    let current = route.slug();
    let review_active = matches!(current.as_str(), "review" | "metadata" | "research-activity" | "metadata-standard")
        || Tool::iter().any(|tool| tool.is_review() && current == tool.slug());
    let software_active = matches!(current.as_str(), "software" | "big-o");
    use_effect(use_reactive!(|current| {
        let _ = current;
        script::sync_page_navigation();
    }));
    if !window_type.is_workspace() {
        rsx! {
            div { class: if window_type.is_oakley_chat() { "workspace standalone-window oakley-window" } else { "workspace standalone-window" }, "data-theme": initial_theme, "data-color-scheme": initial_color_scheme, "data-branding": initial_branding, "data-grid-accent": initial_grid_accent.clone(), "data-syntax-theme": initial_syntax_theme.clone(), "data-oakley-avatar": oakley_avatar().as_ref(),
                div { id: "notifications", class: "notifications", "aria-live": "polite", "aria-relevant": "additions", crate::FetchStatus {} }
                div { id: "notification-template", class: "notification", "data-kind": "info", hidden: true,
                    span { class: "notification-icon notification-icon-success", Icon { name: "check" } }
                    span { class: "notification-icon notification-icon-warning", Icon { name: "alert" } }
                    span { class: "notification-icon notification-icon-info", Icon { name: "info" } }
                    span { class: "notification-text" }
                    button { "aria-label": "Dismiss notification", "Dismiss" } }
                main { id: "content-main", tabindex: "-1", if window_type.is_oakley_chat() { oakley::OakleyWindow {} } else { Outlet::<Route> {} } }
            }
        }
    } else {
        rsx! {
            document::Link { rel: "stylesheet", href: asset!("/assets/vendor/driver.css") }
            div { class: format!("workspace {} {}", if collapsed() { "compact" } else { "" }, if drawer() { "drawer-open" } else { "" }), onkeydown: move |event| { if event.key() == Key::Escape && drawer() { drawer.set(false); script::focus_nav_toggle(); } }, "data-theme": initial_theme, "data-color-scheme": initial_color_scheme, "data-branding": initial_branding, "data-grid-accent": initial_grid_accent, "data-syntax-theme": initial_syntax_theme, "data-oakley-avatar": oakley_avatar().as_ref(),
                a { class: "skip", href: "#content-main", "Skip to content" }
                header { class: "mobile-bar", button { id: "nav-toggle", onclick: move |_| { drawer.toggle(); if drawer() { script::focus_nav_link(); } }, "aria-expanded": drawer(), "aria-controls": "workspace-navigation", "aria-label": "Toggle navigation", Icon { name: "menu" } } span { AppName {} } }
                if drawer() { div { class: "drawer-backdrop", "aria-hidden": "true", onclick: move |_| { drawer.set(false); script::focus_nav_toggle(); } } }
                aside { id: "workspace-navigation", class: "sidebar", "aria-label": "Workspace navigation",
                    div { class: "nav-controls",
                        Link { to: Route::Home {}, class: "sidebar-brand", title: "ACORN home", "aria-label": "ACORN home", onclick: move |_| { if drawer() { drawer.set(false); } },
                            img { class: "brand-icon-dark", src: asset!("/assets/generated/themes/dark/app-icon.svg"), alt: "", width: "28", height: "28" }
                            img { class: "brand-icon-grid", src: asset!("/assets/generated/themes/grid/app-icon.png"), alt: "", width: "28", height: "28" }
                            img { class: "brand-icon-light", src: asset!("/assets/generated/themes/light/app-icon.svg"), alt: "", width: "28", height: "28" }
                            img { class: "brand-icon-retro", src: asset!("/assets/generated/themes/retro/app-icon.svg"), alt: "", width: "28", height: "28" }
                            img { class: "brand-icon-uswds", src: asset!("/assets/generated/themes/uswds/app-icon.svg"), alt: "", width: "28", height: "28" }
                            span { class: "sidebar-brand-name", "aria-hidden": "true", Abbreviated { text: "ACORN" } }
                        }
                        button { class: "collapse", onclick: move |_| {
                            let next = !collapsed();
                            collapsed.set(next);
                            let _ = js_sys::Reflect::set(&js_sys::global(), &"acornInitialSidebarCollapsed".into(), &next.into());
                            script::set_sidebar_collapsed(next);
                        }, title: if collapsed() { "Expand sidebar" } else { "Collapse sidebar" }, "aria-label": if collapsed() { "Expand sidebar" } else { "Collapse sidebar" }, "aria-expanded": !collapsed(), "aria-controls": "workspace-navigation", Icon { name: match collapsed() { true => "panel-open", false => "panel" } } }
                    }
                    SidebarSession { onopen: move |_| { if drawer() { drawer.set(false); script::focus_main_heading(); } } }
                    nav { "aria-label": "Primary", onclick: move |_| { if drawer() { drawer.set(false); script::focus_main_heading(); } },
                        span { class: "nav-slide-highlight", "data-nav-section": "0", "aria-hidden": "true" }
                        p { class: "nav-heading", "WORKSPACE" }
                        Link { to: Route::Home {}, class: if current == "home" { "nav-item active" } else { "nav-item" }, title: "Home", "aria-label": "Home", "aria-current": if current == "home" { "page" } else { "false" }, Icon { name: "home" } span { class: "nav-label", "Home" } }
                        Link { to: Route::Page { page: "portfolio".into() }, class: if current == "portfolio" { "nav-item active" } else { "nav-item" }, title: "Portfolio", "aria-label": "Portfolio", "aria-current": if current == "portfolio" { "page" } else { "false" }, Icon { name: "portfolio" } span { class: "nav-label", "Portfolio" } }
                        Link { to: Route::Page { page: "planning".into() }, class: if current == "planning" { "nav-item active" } else { "nav-item" }, title: "Planning", "aria-label": "Planning", "aria-current": if current == "planning" { "page" } else { "false" }, Icon { name: "planning" } span { class: "nav-label", "Planning" } }
                        span { class: "nav-slide-highlight", "data-nav-section": "1", "aria-hidden": "true" }
                        p { class: "nav-heading", "METADATA" }
                        Link { to: Route::Page { page: "review".into() }, class: if review_active { "nav-item active" } else { "nav-item" }, title: "Review", "aria-label": "Review", "aria-current": if review_active { "page" } else { "false" }, Icon { name: "filecheck" } span { class: "nav-label", "Review" } }
                        for (tool, label) in [(Tool::Format, "Format"), (Tool::Discover, "Discover"), (Tool::Inspect, "Inspect"), (Tool::Diff, "Compare"), (Tool::Crosswalk, "Convert")] {
                            Link { to: Route::Page { page: tool.slug().into() }, class: if current == tool.slug() { "nav-item active" } else { "nav-item" }, title: tool.to_string(), "aria-label": tool.to_string(), "aria-current": if current == tool.slug() { "page" } else { "false" }, Icon { name: tool.icon() } span { class: "nav-label", "{label}" } }
                        }
                        if oakley::available() {
                            Link { to: Route::Page { page: "export".into() }, class: if current == "export" { "nav-item active" } else { "nav-item" }, title: "Export", "aria-label": "Export", "aria-current": if current == "export" { "page" } else { "false" }, Icon { name: "download" } span { class: "nav-label", "Export" } }
                        }
                        span { class: "nav-slide-highlight", "data-nav-section": "2", "aria-hidden": "true" }
                        p { class: "nav-heading", "ANALYZE" }
                        for (slug, name, icon) in [("geospatial", "Geospatial", "globe"), ("graph", "Graph", "graph")] {
                            Link { to: Route::Page { page: slug.into() }, class: if current == slug { "nav-item active" } else { "nav-item" }, title: name, "aria-label": name, "aria-current": if current == slug { "page" } else { "false" }, Icon { name: icon } span { class: "nav-label", "{name}" } }
                        }
                        Link { to: Route::Page { page: "software".into() }, class: if software_active { "nav-item active" } else { "nav-item" }, title: "Code", "aria-label": "Code", "aria-current": if software_active { "page" } else { "false" }, Icon { name: "code" } span { class: "nav-label", "Code" } }
                        span { class: "nav-slide-highlight", "data-nav-section": "3", "aria-hidden": "true" }
                        p { class: "nav-heading", "APPLICATION" }
                        for (slug, name, icon) in [("host", "Desktop", "settings"), ("bot", "Bot", "bot"), ("install", "Install", "download"), ("webmcp", "WebMCP", "link"), ("skills", "Skills", "book"), ("settings", "Settings", "settings"), ("about", "About", "info")].into_iter().filter(|(slug, _, _)| match *slug { "host" | "bot" => oakley::available(), "install" => !oakley::available(), _ => true }) {
                            Link { to: Route::Page { page: slug.into() }, class: if current == slug { "nav-item active" } else { "nav-item" }, title: name, "aria-label": name, "aria-current": if current == slug { "page" } else { "false" }, Icon { name: icon } span { class: "nav-label", "{name}" } }
                        }
                    }
                    div { class: "sidebar-bottom",

                        if oakley::available() {
                            a { id: "app-version", class: "version-badge", href: "https://code.ornl.gov/metascience/acorn/-/releases/v{VERSION}", target: "_blank", rel: "noopener noreferrer", title: "{APP_NAME} {VERSION} release notes", span { class: "version-label", "Version" } " " span { class: "version-value", "{VERSION}" } }
                        }
                        a { id: "webmcp-status", href: "https://mcpservers.org/learn/what-is-webmcp", target: "_blank", rel: "noopener noreferrer", "data-adapter": asset!("/assets/generated/webmcp.js"), span { class: "webmcp-label", "WebMCP" } " " span { class: "webmcp-state", span { class: "webmcp-icon", "aria-hidden": "true" } span { class: "webmcp-reason", "initializing" } } }
                    }
                }
                div { id: "notifications", class: "notifications", "aria-live": "polite", "aria-relevant": "additions", crate::FetchStatus {} }
                div { id: "notification-template", class: "notification", "data-kind": "info", hidden: true,
                    span { class: "notification-icon notification-icon-success", Icon { name: "check" } }
                    span { class: "notification-icon notification-icon-warning", Icon { name: "alert" } }
                    span { class: "notification-icon notification-icon-info", Icon { name: "info" } }
                    span { class: "notification-text" }
                    button { "aria-label": "Dismiss notification", "Dismiss" } }
                main { id: "content-main", inert: drawer().then_some(""), tabindex: "-1", div { class: "page-toolbar", button { id: "theme-toggle", class: "theme-toggle", "aria-label": if initially_dark { "Switch to light theme (current: Dark)" } else if initially_uswds { "Switch to dark theme (current: USWDS)" } else { "Switch to dark theme (current: Light)" }, title: "Switch between dark and light themes", "aria-pressed": if initially_uswds { None } else { Some(initially_dark) }, onclick: move |_| { script::toggle_theme(); }, span { class: "switch-track", span { class: "switch-thumb" } } span { class: "theme-icon", "aria-hidden": "true", span { class: "theme-moon", "☾" } span { class: "theme-sun", "☀" } } span { id: "theme-label", class: "nav-label", if initially_uswds { "USWDS" } else if initially_dark { "Dark" } else { "Light" } } } span { class: "theme-static", img { class: "theme-flag", src: USWDS_FLAG, alt: "", width: "21", height: "16" } a { href: "https://designsystem.digital.gov/", target: "_blank", rel: "noopener noreferrer", "USWDS" } } span { class: "theme-static-retro theme-static-package", hidden: !initially_retro, "Retro" } span { class: "theme-static-grid", span { "Grid" } span { class: "grid-accent-choices grid-toolbar-accents", role: "group", "aria-label": "Grid accent color",
                    for (accent, label) in [("tron", "Tron"), ("clu", "Clu"), ("quorra", "Quorra"), ("rinzler", "Hot pink"), ("neon", "Neon green")] {
                        button { class: "grid-accent-choice", "data-grid-accent-choice": accent, "aria-label": "{label} accent", "aria-pressed": "false", onclick: move |_| { script::choose_grid_accent(accent); } }
                    }
                } } } Outlet::<Route> {} }
                if !oakley_hidden() { oakley::OakleyChat {} }
                DetailsDrawer {}
                FileDialogs {}
                Presentations {}
            }
        }
    }
}
#[component]
fn SidebarSession(onopen: EventHandler<()>) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let snapshot = workspace.read();
    let files = snapshot.files.len();
    let validated = snapshot.portfolio().len();
    let selected = snapshot.selected.as_deref().unwrap_or("No file selected");
    let activity_label = if validated == 1 { "activity" } else { "activities" };
    let file_label = if files == 1 { "file" } else { "files" };
    let summary = format!("{validated} validated {activity_label} · {files} {file_label}. Selected: {selected}");
    rsx! {
        Link { to: Route::Page { page: "portfolio".into() }, class: "sidebar-session", title: summary.clone(), "aria-label": summary, onclick: move |_| onopen.call(()),
            span { class: "session-stats session-detail", "{validated} {activity_label} · {files} {file_label}" }
            span { class: "session-count", "{validated} · {files}" }
        }
    }
}
/// Folder names skipped when a folder loads, saved for the loader script; a blank entry restores the defaults.
#[component]
fn SkippedFoldersField(mut value: Signal<String>) -> Element {
    let mut save = move |input: String| {
        let blank = input.trim().is_empty();
        let names = skipped_folder_names(if blank { DEFAULT_SKIPPED_FOLDERS } else { &input });
        view_memory::remember_skipped_folders(&names);
        value.set(names.join(", "));
    };
    rsx! {
        div { class: "skipped-folders-field",
            label { class: "field", span { "Skip folders when loading" }
                input { r#type: "text", value: value(), spellcheck: false, autocomplete: "off", placeholder: DEFAULT_SKIPPED_FOLDERS, "aria-describedby": "skipped-folders-help", onchange: move |event| save(event.value()) }
            }
            p { id: "skipped-folders-help", class: "small muted", "Comma-separated folder names. Opening or dropping a folder ignores every folder with one of these names, so large trees do not crowd out research data or .wiki plans." }
            div { class: "actions",
                button { r#type: "button", disabled: value() == DEFAULT_SKIPPED_FOLDERS, onclick: move |_| save(String::new()), "Restore defaults" }
            }
        }
    }
}
/// Keep the selected standard aligned with unambiguous source files.
/// `previous` with the format and standard that the file at `path` calls for, where the tool uses them.
pub(crate) fn settings_for_file(path: Option<&str>, tool: Tool, previous: Request) -> Request {
    // The review tools share one request, so each keeps what metadata validation reads from the file.
    let reader = if tool.is_review() { Tool::Standard } else { tool };
    let reads_format = matches!(reader, Tool::Standard | Tool::Crosswalk | Tool::Format);
    let detected = path.filter(|_| reads_format).and_then(|path| MimeType::from(path).format_name());
    let standard = standard_for_format_file(reader, path, &previous.standard);
    let format = detected.unwrap_or_else(|| previous.format.clone());
    let settings = Request {
        format,
        standard,
        ..previous
    };
    if tool == Tool::Crosswalk {
        settings.with_supported_formats()
    } else {
        settings
    }
}
pub(crate) fn standard_for_format_file(tool: Tool, path: Option<&str>, previous: &str) -> String {
    let acre_file = path.is_some_and(acre_configuration_path);
    let mime = path.map(MimeType::from);
    let selected = match (tool, mime) {
        | (Tool::Format, Some(MimeType::Cff)) => "citation-file-format",
        | (Tool::Format, Some(MimeType::LdJson | MimeType::RdfXml | MimeType::Turtle)) => "dublin-core",
        | (Tool::Format | Tool::Standard, _) if acre_file => "application-configuration-research-enablement",
        | _ => previous,
    };
    selected.to_owned()
}
#[component]
fn StandardField(label: &'static str, value: String, #[props(default)] include_acre: bool, onchange: EventHandler<String>) -> Element {
    let choices = metadata_standard_choices(include_acre);
    rsx! { ChoiceField { label, value, choices, width: 37, widths: Vec::new(), onchange } }
}
/// `bytes` in the largest binary unit it fills.
pub(crate) fn storage_size(bytes: u64) -> String {
    if bytes >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB as f64)
    } else if bytes >= MIB {
        format!("{:.1} MiB", bytes as f64 / MIB as f64)
    } else if bytes >= KIB {
        format!("{:.1} KiB", bytes as f64 / KIB as f64)
    } else {
        format!("{bytes} B")
    }
}
#[component]
fn Technology() -> Element {
    rsx! {
        h2 { "Built with" }
        div { class: "technology-grid",
            for (id, name, purpose, url) in [
                ("rust", "Rust", "Portable computation", "https://www.rust-lang.org/"),
                ("webassembly", "WebAssembly", "Local browser runtime", "https://webassembly.org/"),
                ("dioxus", "Dioxus", "Shared interface", "https://dioxuslabs.com/"),
                ("tauri", "Tauri", "Native desktop shell · development", "https://tauri.app/"),
            ] {
                a { class: "technology-card", href: url, target: "_blank", rel: "noopener noreferrer",
                    img { class: "technology-mark", src: format!("{}#{id}", asset!("/assets/technology.svg")), alt: "", width: "32", height: "32", "data-mark": id }
                    if id == "dioxus" { img { class: "technology-mark", src: format!("{}#dioxus-dark", asset!("/assets/technology.svg")), alt: "", width: "32", height: "32", "data-mark": "dioxus-dark" } }
                    span { strong { "{name}" } small { "{purpose}" } }
                }
            }
            a { class: "technology-card", href: "https://driverjs.com/", target: "_blank", rel: "noopener noreferrer",
                img { src: asset!("/assets/javascript-logo.svg"), alt: "", width: "32", height: "32" }
                span { strong { "Driver.js" } small { "Guided tour" } }
            }
            a { class: "technology-card", href: "https://webmachinelearning.github.io/webmcp/", target: "_blank", rel: "noopener noreferrer",
                Icon { name: "shield" }
                span { strong { "WebMCP" } small { "Optional agent tools" } }
            }
        }
        p { class: "small muted", "Technology names and marks identify their respective projects; no endorsement is implied. " a { href: asset!("/assets/NOTICE.md"), "Artwork sources and notices" } }
    }
}
fn template_format_choices() -> Vec<(String, String, &'static str)> {
    [(MimeType::Json, "JSON starter files"), (MimeType::Yaml, "YAML starter files")]
        .into_iter()
        .map(|(format, title)| {
            let value = format.file_type();
            (value.clone(), value.to_uppercase(), title)
        })
        .collect()
}
#[component]
pub(crate) fn TemplatePicker(onselect: EventHandler<(String, MimeType)>) -> Element {
    let template_query = use_signal(String::new);
    let template_search_options = use_signal(SearchOptions::default);
    let mut template_format = use_signal(|| MimeType::Json);
    let mut template_descending = use_signal(|| false);
    let pattern = SearchPattern::with_options(&template_query(), template_search_options());
    let mut visible_templates = pattern
        .as_ref()
        .map(|pattern| {
            templates::TEMPLATES
                .iter()
                .filter(|template| {
                    [
                        template.group.as_str(),
                        template.title.as_str(),
                        template.description.as_str(),
                        template.includes.as_str(),
                        template.replace.as_str(),
                    ]
                    .iter()
                    .any(|text| pattern.matches(text))
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let descending = template_descending();
    visible_templates.sort_by(|left, right| {
        let title = left
            .title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.id.cmp(&right.id));
        let recommended = right.recommended.cmp(&left.recommended);
        if descending {
            title.reverse()
        } else {
            recommended.then(title)
        }
    });
    let groups = TEMPLATE_GROUP_ORDER
        .iter()
        .filter_map(|name| {
            let templates = visible_templates
                .iter()
                .copied()
                .filter(|template| template.group == *name)
                .collect::<Vec<_>>();
            (!templates.is_empty()).then_some((*name, templates))
        })
        .collect::<Vec<_>>();
    rsx! { div { class: "template-picker", role: "region", "aria-label": "Project templates",
        div { class: "template-picker-controls",
            SearchField { label: "Search templates", visible_label: Some("Search"), placeholder: "Search templates…", query: template_query, options: template_search_options, error: pattern.as_ref().err().cloned(), compact: true }
            ChoiceField { label: "Format", compact: true, value: template_format().file_type(), choices: template_format_choices(), width: 48, widths: vec![48, 52], onchange: move |value: String| template_format.set(MimeType::from(value.as_str())) }
            ChoiceField { label: "Sort", value: if template_descending() { "desc" } else { "asc" }, choices: vec![("asc".into(), "Name A to Z".into(), "Name A–Z"), ("desc".into(), "Name Z to A".into(), "Name Z–A")], width: 36, widths: Vec::new(), icons: vec!["sort-asc", "sort-desc"], onchange: move |value: String| template_descending.set(value == "desc") }
        }
        p { class: "small muted template-picker-count", role: "status", "{visible_templates.len()} of {templates::TEMPLATES.len()} templates" }
        if visible_templates.is_empty() && pattern.is_ok() { p { class: "small muted template-picker-empty", "No templates match your search." } }
        if !visible_templates.is_empty() { div { class: "template-list",
            for (name, templates) in groups {
                div { class: "template-group",
                    h4 { span { "{name}" } span { class: "template-group-count", "{templates.len()}" } }
                    for template in templates {
                        button { r#type: "button", class: if template.recommended { "template-option recommended" } else { "template-option" }, "data-template-id": template.id.as_str(), "data-template-group": name, onclick: move |_| onselect.call((template.id.clone(), template_format())),
                            span { class: "template-icon", "aria-hidden": "true", Icon { name: template.icon() } }
                            span { class: "template-body",
                                span { class: "template-title", strong { "{template.title}" } if template.recommended { small { class: "template-recommended", "Recommended" } } }
                                span { class: "template-description", "{template.description}" }
                                small { class: "template-includes", "{template.includes}" }
                            }
                            small { class: "template-files", if template.project_files(&template_format()).len() == 1 { "1 file" } else { "{template.project_files(&template_format()).len()} files" } }
                        }
                    }
                }
            }
        } }
    } }
}
/// Preview a template and confirm adding its project to the workspace.
#[component]
pub(crate) fn TemplatePrompt(
    id: String,
    #[props(default = MimeType::Json)] initial_format: MimeType,
    #[props(default)] busy: bool,
    #[props(default)] shareable: bool,
    oncancel: EventHandler<()>,
    oncreate: EventHandler<(String, MimeType)>,
) -> Element {
    let template = templates::find(&id);
    let mut format = use_signal(|| initial_format);
    let chosen_format = format();
    let share_id = id.clone();
    let cancel_id = id.clone();
    let close_id = id.clone();
    use_effect(script::focus_template_create);
    rsx! {
        div { class: "template-prompt card", role: "region", "aria-label": "Template preview",
            if let Some(template) = template {
                h3 { "{template.title}" }
                p { "{template.description}" }
                p { class: "small", "Includes: {template.includes}. Replace: {template.replace}." }
                p { class: "muted small", "These fictional details are editable. The project is added beside your loaded sources and saved in this browser." }
                ChoiceField { label: "Format", compact: true, value: chosen_format.file_type(), choices: template_format_choices(), width: 48, widths: vec![48, 52], onchange: move |value: String| format.set(MimeType::from(value.as_str())) }
                ul {
                    for file in template.files_for(&chosen_format) { li { "{file.path}" } }
                    for file in &template.images { li { "{file.path}" } }
                }
                if let Some(file) = template.files_for(&chosen_format).first() { pre { class: "template-preview", Code { text: file.content.clone(), language: chosen_format.file_type() } } }
                div { class: "actions",
                    button { r#type: "button", class: "primary template-create", disabled: busy, "aria-busy": busy, onclick: move |_| oncreate.call((id.clone(), chosen_format.clone())), if busy { "Creating…" } else { "Create from template" } }
                    button { r#type: "button", disabled: busy, onclick: move |_| { oncancel.call(()); script::focus_template_trigger(&cancel_id); }, "Cancel" }
                    if shareable { button { r#type: "button", disabled: busy, onclick: move |_| script::share_template_link(&share_id), "Copy template link" } }
                }
            } else {
                p { role: "alert", "This template is unavailable. Choose one from the template picker." }
                button { r#type: "button", onclick: move |_| { oncancel.call(()); script::focus_template_trigger(&close_id); }, "Close" }
            }
        }
    }
}
/// Render an explicit OFF/ON setting using the shared choice bar.
#[component]
pub(crate) fn ToggleField(label: &'static str, checked: bool, disabled: bool, onchange: EventHandler<bool>) -> Element {
    rsx! {
        ChoiceField { label, value: (if checked { "on" } else { "off" }).to_owned(),
            choices: vec![("off".into(), "OFF".into(), "Off"), ("on".into(), "ON".into(), "On")],
            width: 42, widths: Vec::new(), disabled,
            onchange: move |value: String| { if (value == "on") != checked { onchange.call(value == "on"); } }
        }
    }
}
/// Shared tool form and results; `embedded` omits the heading when a parent page provides it.
#[component]
pub(crate) fn ToolWorkspace(initial_tool: Tool, review: bool, #[props(default)] embedded: bool) -> Element {
    let mut session = use_context::<Signal<String>>();
    let nav = use_navigator();
    let oakley = use_context::<OakleyState>();
    let mut workspace = use_context::<Signal<Workspace>>();
    let url_entry = use_context::<Signal<Option<UrlEntry>>>();
    let sync_review_url = review && initial_tool == Tool::Standard;
    let mut selected_tool = use_signal(|| if sync_review_url { initial_review_tab() } else { initial_tool });
    use_hook(move || {
        let restored = review_fragment(*selected_tool.peek());
        if sync_review_url && !restored.is_empty() {
            script::set_review_fragment(restored);
        }
    });
    let is_editor_popout = editor_popout();
    let mut results_expanded = use_signal(|| !is_editor_popout);
    use_future(move || async move {
        if sync_review_url {
            let mut channel = window_sync::fragments();
            while let Ok(fragment) = channel.recv::<String>().await {
                selected_tool.set(Tool::from(fragment.as_str()));
            }
        }
    });
    let tool = if review { selected_tool() } else { initial_tool };
    let sessions = use_context::<ToolSessions>();
    let mut shown = sessions.shown;
    use_effect(use_reactive!(|tool| shown.set(review.then_some(tool))));
    use_drop(move || {
        sessions.clear_running();
        shown.set(None);
    });
    // Windows with another Review tool, or another page, share only the unsaved text.
    let share_draft = move |file: &SuppliedFile| {
        if review {
            sessions.share_draft(&file.path, &file.content);
        }
    };
    let signals = sessions.for_tool(tool);
    let mut request = signals.request;
    let mut result = signals.result;
    use_effect(move || {
        if is_editor_popout {
            results_expanded.set(result().is_some());
        }
    });
    let mut running = signals.running;
    let mut last_request = signals.last_request;
    let mut seen_session = signals.seen_session;
    let mut drafts = signals.drafts;
    let mut editor_source = signals.editor_source;
    let mut example_loaded = signals.example_loaded;
    let mut format_source = signals.format_source;
    let mut last_url_intent = use_signal(|| None::<Intent>);
    let mut pending_code = use_signal(|| None::<String>);
    let mut url_draft = use_signal(|| false);
    let mut confirm_draft = use_signal(|| false);
    let mut draft_error = use_signal(String::new);
    let mut url_prefill = use_signal(String::new);
    let mut url_error = use_signal(String::new);
    let mut toolbar_template = use_signal(|| None::<(String, MimeType)>);
    let mut toolbar_template_error = use_signal(String::new);
    let mut template_loading = use_signal(|| false);
    let mut commit = move |next: Workspace, file: SuppliedFile| {
        let selected = next.selected.as_deref() == Some(file.path.as_str());
        let content = file.content.to_string();
        workspace.set(next);
        if selected {
            session.set(content);
        }
        drafts.write().remove(&file.path);
        share_draft(&file);
        editor_source.set(Some(file));
    };
    use_effect(move || {
        if review && !is_editor_popout {
            if let Some(entry) = url_entry() {
                let intent = entry.intent();
                if last_url_intent.peek().as_ref() != Some(&intent) {
                    last_url_intent.set(Some(intent.clone()));
                    url_error.set(String::new());
                    match intent {
                        | Intent::Code(content) if !request.peek().input.is_empty() && request.peek().input != content => {
                            seen_session.set(session.peek().clone());
                            pending_code.set(Some(content));
                        }
                        | Intent::Code(content) => {
                            seen_session.set(session.peek().clone());
                            editor_source.set(None);
                            example_loaded.set(false);
                            url_draft.set(true);
                            // Everyone who opens the link sees the same check, whatever settings they saved.
                            request.set(Request {
                                input: content,
                                ..default_request_for(tool)
                            });
                            result.set(None);
                        }
                        | Intent::Template(id) => toolbar_template.set(Some((id, MimeType::Json))),
                        | Intent::Url(url) => url_prefill.set(url),
                        | Intent::Invalid(message) => url_error.set(message.into()),
                        | Intent::None => {}
                    }
                }
            }
        }
    });
    window_sync::use_tool_sync(tool, signals, session, is_editor_popout);
    use_hook(|| {
        script::warm_operations();
    });
    use_effect(move || {
        let current = request();
        if *last_request.peek() != current {
            last_request.set(current);
            if review {
                sessions.clear_review_results();
            } else {
                result.set(None);
                format_source.set(None);
            }
            script::cancel_remote_file_load();
        }
    });
    use_effect(move || {
        let content = session();
        if *seen_session.peek() != content {
            seen_session.set(content.clone());
            let snapshot = workspace();
            let source_is_current = editor_source
                .peek()
                .as_ref()
                .is_some_and(|source| Some(&source.path) == snapshot.selected.as_ref() && *source.content == *content);
            if !source_is_current {
                // Unsaved changes to files that are still there wait until those files are selected again.
                let kept = snapshot.current_drafts(&drafts.peek());
                let source = snapshot
                    .files
                    .iter()
                    .find(|file| Some(&file.path) == snapshot.selected.as_ref() && *file.content == *content)
                    .cloned();
                let settings = settings_for_file(source.as_ref().map(|file| file.path.as_str()), tool, request.peek().clone());
                let draft = source.as_ref().and_then(|file| kept.get(&file.path)).map(|(_, draft)| draft.clone());
                drafts.set(kept);
                editor_source.set(source);
                example_loaded.set(false);
                request.set(Request {
                    input: draft.unwrap_or(content),
                    ..settings
                });
            }
        }
    });
    use_effect(move || {
        let content = request().input;
        if editor_source().as_ref().is_some_and(|source| *source.content != *content) {
            script::schedule_draft_banner();
        }
    });
    let settings = PageSection::from(tool).use_settings();
    // Only what people choose is saved, so a format detected from a file or an example's settings are not.
    let mut choose = move |next: Request| {
        let changes = next.changed_settings(&request.peek());
        settings.record(changes, &default_request_for(tool).settings());
        request.set(next);
    };
    let current = request.read();
    let source_path = editor_source().map(|file| file.path);
    let default_settings = settings_for_file(source_path.as_deref(), tool, default_request_for(tool));
    let seeded = !current.contact.is_empty() || !current.local_identifier.is_empty();
    let settings_changed = settings.is_changed() || seeded || current.without_content() != default_settings;
    let discovered = tool == Tool::BigO && current.mode == Mode::Discover;
    let title = if review { "Review".to_owned() } else { tool.to_string() };
    let field_label = match tool {
        | Tool::BigO if discovered => "Text with Big-O pairs",
        | Tool::BigO => "Left expression",
        | Tool::Diff => "Before",
        | _ => "Content",
    };
    let editor_label = if is_editor_popout {
        match tool {
            | Tool::Standard if review => "Review Metadata".to_owned(),
            | Tool::Fair if review => "Review FAIR".to_owned(),
            | Tool::Readability if review => "Review Readability".to_owned(),
            | Tool::Diff | Tool::BigO => field_label.to_owned(),
            | _ => title.clone(),
        }
    } else {
        field_label.to_owned()
    };
    let lede = if review {
        "Validate metadata, assess FAIR principles, or analyze readability."
    } else {
        tool.description()
    };
    let limit = if tool == Tool::BigO && !discovered { 256 } else { tool.limit() };
    let skip_choices: &[(&str, &str, &str, &str)] = match tool {
        | Tool::Activity => &ACTIVITY_CHECKS,
        | Tool::Standard if current.standard == "research-activity-data" => &ACTIVITY_CHECKS,
        | Tool::Fair => &FAIR_CHECKS,
        | _ => &[],
    };
    let skipped_checks = skip_choices
        .iter()
        .filter(|(value, _, _, _)| current.skip.iter().any(|item| item == value))
        .count();
    let all_skipped = !skip_choices.is_empty() && skipped_checks == skip_choices.len();
    let input = current.input.clone();
    let snapshot = workspace();
    let selected_file = editor_source_file(&snapshot, editor_source().as_ref());
    let edited_file = selected_file.as_ref().filter(|file| *file.content != *input).cloned();
    let save_allowed = edited_file
        .as_ref()
        .is_some_and(|file| !input.trim().is_empty() && editor_save_allowed(&snapshot, file, &input, limit));
    let discard_file = edited_file.clone();
    let needs_content = input.trim().is_empty() && !(tool == Tool::Diff && current.mode == Mode::Unified);
    let language = match tool {
        | Tool::BigO => if discovered { "text" } else { "expression" }.to_owned(),
        | Tool::Inspect => "identifier".to_owned(),
        | Tool::Standard | Tool::Crosswalk => current.format.clone(),
        | Tool::Activity | Tool::Fair => "json".to_owned(),
        | _ => "auto".to_owned(),
    };
    let diagnostics = result()
        .and_then(Result::ok)
        .map(|value| {
            if tool == Tool::Discover {
                value
                    .get("identifiers")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .flat_map(|identifier| {
                        crate::location::identifier_locations(
                            &input,
                            identifier.get("kind").and_then(Value::as_str).unwrap_or_default(),
                            identifier.get("normalized").and_then(Value::as_str).unwrap_or_default(),
                        )
                        .into_iter()
                        .map(|(line, character, end_line, end_character)| {
                            serde_json::json!({"severity": "discovered", "kind": identifier.get("kind"), "normalized": identifier.get("normalized"), "line": line, "character": character, "endLine": end_line, "endCharacter": end_character})
                        })
                    })
                    .collect()
            } else {
                value.get("diagnostics").and_then(Value::as_array).cloned().unwrap_or_default()
            }
        })
        .unwrap_or_default();
    // Accepting a fix changes the unsaved Review text, which the other tools do not show.
    let fixes = if review {
        sessions.fix_marks(source_path.as_deref(), &input)
    } else {
        Vec::new()
    };
    let annotations = diagnostics.into_iter().chain(fixes).collect::<Vec<_>>();
    let save_visible = review || editor_source().is_some();
    let undo_available = tool == Tool::Format && selected_file.is_some() && format_source().is_some();
    let any_standard = current.standard == ANY_STANDARD;
    let (input_formats, input_format_widths) = crosswalk_format_choices(|format| !any_standard || READABLE_FORMATS.contains(format));
    let (output_formats, output_format_widths) = crosswalk_format_choices(|format| {
        if any_standard {
            WRITABLE_FORMATS.contains(format)
        } else {
            !matches!(format, MimeType::Cff | MimeType::Text)
        }
    });
    let overview = (tool == Tool::Crosswalk)
        .then(|| {
            let resolved = result().and_then(Result::ok);
            conversion_overview(&current, resolved.as_ref())
        })
        .flatten();
    rsx! {
        if !embedded { document::Title { "{title} · {APP_NAME}" } }
        if let Some(file) = edited_file.filter(|_| tool != Tool::Format || result().is_none()) { div { class: "editor-draft", role: "status",
            div { class: "editor-draft-message",
                p { "Edited copy of {file.path}." }
                p { "Changes are kept here until you save or discard them." }
            }
            if input.trim().is_empty() { small { "Add content before saving." } }
            else if !save_allowed { small { "Reduce this input to fit the editor or workspace limit before saving." } }
            button { id: "tool-save", r#type: "button", disabled: !save_allowed, "aria-keyshortcuts": "Control+S Meta+S", onclick: move |_| {
                let content = request().input;
                if let Some((next, file)) = saved_editor_workspace(&workspace(), editor_source().as_ref(), &content, limit) {
                    commit(next, file);
                    script::notify_dashboard("Saved changes to workspace.", "success");
                }
            }, "Save to workspace" }
            button { r#type: "button", onclick: move |_| {
                if let Some(file) = &discard_file {
                    drafts.write().remove(&file.path);
                    share_draft(file);
                    request.set(Request { input: file.content.to_string(), ..request() });
                    result.set(None);
                    script::notify_dashboard("Discarded editor changes.", "info");
                }
            }, "Discard edits" }
            div { class: "editor-draft-progress", "aria-hidden": "true" }
        } }
        section { class: if review { "page tool-page review-page" } else { "page tool-page" }, "data-tool": tool.slug(),
            if !url_error().is_empty() { p { class: "source-feedback", role: "alert", "{url_error()}" } }
            if let Some(content) = pending_code() { div { class: "source-feedback", role: "group", "aria-label": "Replace editor draft",
                p { "This link contains code. Replace the current editor draft?" }
                button { r#type: "button", onclick: move |_| {
                    editor_source.set(None);
                    example_loaded.set(false);
                    url_draft.set(true);
                    request.set(Request { input: content.clone(), ..default_request_for(tool) });
                    result.set(None);
                    pending_code.set(None);
                }, "Replace draft" }
                button { r#type: "button", onclick: move |_| pending_code.set(None), "Keep current draft" }
            } }
            if review && url_draft() {
                div { class: "source-feedback", role: "group", "aria-label": "URL draft project",
                    button { r#type: "button", onclick: move |_| confirm_draft.set(true), "Create project from draft" }
                    if !draft_error().is_empty() { p { role: "alert", "{draft_error()}" } }
                    if confirm_draft() {
                        p { "Create a local RADS project from this editor draft? This replaces the current workspace after validation." }
                        button { r#type: "button", onclick: move |_| async move {
                            let prepared = prepare_url_draft(request.peek().input.clone()).await;
                            match prepared {
                                | Ok(loaded) => {
                                    session.set(loaded.content());
                                    workspace.set(loaded);
                                    editor_source.set(None);
                                    url_draft.set(false);
                                    confirm_draft.set(false);
                                    draft_error.set(String::new());
                                    script::clear_code_link();
                                }
                                | Err(message) => draft_error.set(message),
                            }
                        }, "Confirm create project" }
                        button { r#type: "button", onclick: move |_| confirm_draft.set(false), "Cancel" }
                    }
                }
            }
            if !toolbar_template_error().is_empty() { p { class: "source-feedback", role: "alert", "{toolbar_template_error()}" } }
            if let Some((id, format)) = toolbar_template() { TemplatePrompt { id, initial_format: format, busy: template_loading(), oncancel: move |_| toolbar_template.set(None), oncreate: move |(id, format): (String, MimeType)| async move {
                template_loading.set(true);
                let created = create_project(&id, &format, workspace, session).await;
                template_loading.set(false);
                match created {
                    Ok(()) => {
                        selected_tool.set(Tool::Standard);
                        toolbar_template.set(None);
                        toolbar_template_error.set(String::new());
                        script::clear_template_link();
                    }
                    Err(message) => toolbar_template_error.set(message),
                }
            } } }

            if !embedded {
                h1 { class: "page-title", Icon { name: if review { "filecheck" } else { tool.icon() } } "{title}" }
                p { class: "lede", "{lede}" }
            }
            if review { Tabs { label: "Review type", prefix: "review", class: "review-modes", panels: TabPanels::Shared("review-panel".into()), selected: tool.slug(),
                items: REVIEW_TOOLS.iter().map(|mode| TabItem::new(mode.slug(), mode.to_string(), Some(mode.icon()))).collect::<Vec<_>>(),
                onselect: move |name: String| {
                    if let Some(mode) = REVIEW_TOOLS.into_iter().find(|mode| mode.slug() == name) {
                        selected_tool.set(mode);
                        if sync_review_url {
                            let fragment = review_fragment(mode);
                            view_memory::remember(REVIEW_PAGE, fragment);
                            script::set_review_fragment(fragment);
                        }
                    }
                } } }
            div { class: if is_editor_popout && !results_expanded() { "tool-grid results-collapsed" } else { "tool-grid" }, id: review.then_some("review-panel"), role: review.then_some("tabpanel"), "aria-labelledby": review.then(|| format!("review-tab-{}", tool.slug())),
                div { class: "tool-input-column",
                if !is_editor_popout { LoadedFiles {
                    summary: "Select content".to_owned(),
                    initial_url: url_prefill(),
                    selected_tool: Some(tool),
                    ontemplate: move |template: (String, MimeType)| toolbar_template.set(Some(template)),
                    onload: move |file: SuppliedFile| { workspace.write().selected = None; editor_source.set(None); example_loaded.set(false); request.set(Request { input: file.content.to_string(), ..request() }); result.set(None); },
                    onselect: move |file: SuppliedFile| {
                        let content = drafts.read().get(&file.path).filter(|(source, _)| **source == *file.content).map(|(_, draft)| draft.clone()).unwrap_or_else(|| file.content.to_string());
                        let settings = settings_for_file(Some(file.path.as_str()), tool, request());
                        editor_source.set(Some(file));
                        example_loaded.set(false);
                        request.set(Request { input: content, ..settings });
                        result.set(None);
                    },
                } }
                section { class: "card editor",
                    div { class: "input-heading",
                        h2 { class: "section-heading", "Input" }
                        if let Some((from, to, description)) = overview {
                            span { class: "conversion-overview", title: description.clone(), "aria-label": description,
                                if !from.is_empty() { span { "{from}" } }
                                Icon { name: "shuffle" }
                                if !to.is_empty() { span { "{to}" } }
                            }
                        }
                        button { class: if !example_loaded() || input.trim().is_empty() { "sample-action" } else { "sample-action example-hidden" },
                            disabled: example_loaded() && !input.trim().is_empty(),
                            title: example_title(tool, &current.standard),
                            onclick: move |_| { workspace.write().selected = None; editor_source.set(None); let acre = tool == Tool::Standard && acre_standard(&request.peek().standard); let example = if acre { operations::acre_example_request() } else { operations::example_request(tool) }; let example = if tool == Tool::BigO && request.peek().mode == Mode::Discover { Request { input: "Algorithm A: O(n log n) vs O(n^2). Algorithm B: O(log(n^2)) vs O(n).".into(), after: String::new(), mode: Mode::Discover, ..example } } else { example }; if tool == Tool::Discover { script::sync_popout_input("content", &example.input); } example_loaded.set(true); request.set(example); result.set(None); },
                            Icon { name: "file" } "Use example"
                        }
                    }
                    if tool != Tool::Discover { SettingsSection { settings, class: "tool-settings", changed: settings_changed,
                        badge: rsx! { if skipped_checks > 0 { span { class: "tool-settings-count", "{skipped_checks} skipped" } } },
                        onreset: move |()| { settings.forget(); sessions.reset_settings(tool); },
                        div { class: "options",
                        if tool == Tool::BigO {
                            BigOInputMode { discovered, onchange: move |mode: String| { if let Ok(mode) = mode.parse::<Mode>() { example_loaded.set(false); choose(Request { mode, ..request() }); } } }
                        }
                        if matches!(tool, Tool::Standard | Tool::Fair) { StandardField { label: "Standard", value: current.standard.clone(), include_acre: tool == Tool::Standard, onchange: move |standard: String| { let previous = request(); let format = acre_review_format(&standard, &previous.format); choose(Request { format, standard, ..previous }); } } }
                        if tool == Tool::Format {
                            ChoiceField { label: "Standard", value: current.standard.clone(), choices: vec![("citation-file-format".into(), "CFF".into(), "Citation File Format"), ("datacite".into(), "DCITE".into(), "DataCite Metadata Schema"), ("dublin-core".into(), "DCMI".into(), "Dublin Core"), ("invenio".into(), "INV".into(), "InvenioRDM"), ("application-configuration-research-enablement".into(), "ACRE".into(), "Application Configuration for Research Enablement"), ("research-activity-data".into(), "RAD".into(), "Research Activity Data")], width: 42, widths: Vec::new(), onchange: move |v: String| {
                                let previous = request();
                                let format = if acre_standard(&v) {
                                    acre_review_format(&v, &previous.format)
                                } else if v == "citation-file-format" {
                                    if matches!(previous.format.as_str(), "cff" | "json" | "yaml") { previous.format.clone() } else { "cff".into() }
                                } else if v == "datacite" || v == "invenio" {
                                    if matches!(previous.format.as_str(), "json" | "yaml") { previous.format.clone() } else { "json".into() }
                                } else if v == "dublin-core" {
                                    if matches!(previous.format.as_str(), "json" | "json-ld" | "rdf-xml" | "turtle" | "yaml") { previous.format.clone() } else { "json".into() }
                                } else if matches!(previous.format.as_str(), "json" | "jsonc" | "markdown" | "toml" | "yaml" | "zon") {
                                    previous.format.clone()
                                } else {
                                    "json".into()
                                };
                                choose(Request { standard: v, format, ..previous });
                            } }
                        }
                        if matches!(tool, Tool::Standard | Tool::Format) {
                            ChoiceField { label: "Format", compact: true, value: current.format.clone(), choices: FORMAT_CHOICES.into_iter().filter(|(format, _, _)| metadata_format_choice(tool, &current.standard, format)).map(|(format, abbreviation, title)| (format.metadata_format_key().into(), abbreviation.to_owned(), title)).collect(), width: 42, widths: FORMAT_WIDTHS.to_vec(), onchange: move |v| choose(Request { format: v, ..request() }) }
                            if tool == Tool::Format && current.format == "jsonc" { p { class: "muted small", "JSONC comments are removed when formatting." } }
                        }
                        if tool == Tool::Crosswalk {
                            div { class: "conversion-options",
                                div { class: "conversion-side",
                                    h3 { Icon { name: "input" } "IN" }
                                    ChoiceField { label: "Input standard", caption: "Standard", value: current.standard.clone(), choices: crosswalk_standard_choices(), width: 42, widths: Vec::new(), onchange: move |v| choose(request().with_source_standard(v)) }
                                    ChoiceField { label: "Input format", caption: "Format", value: current.format.clone(), choices: input_formats, width: 48, widths: input_format_widths, onchange: move |v| choose(Request { format: v, ..request() }) }
                                }
                                div { class: "conversion-side",
                                    h3 { Icon { name: "output" } "OUT" }
                                    ChoiceField { label: "Output standard", caption: "Standard", value: current.target.clone(), choices: crosswalk_standard_choices(), width: 42, widths: Vec::new(), onchange: move |v| choose(request().with_target_standard(v)) }
                                    ChoiceField { label: "Output format", caption: "Format", value: current.output_format.clone(), choices: output_formats, width: 48, widths: output_format_widths, onchange: move |v| choose(Request { output_format: v, ..request() }) }
                                }
                            }
                        }
                        if !skip_choices.is_empty() {
                            div { class: "check-settings-row",
                            fieldset { class: "skip-checks", legend { "Skip checks" }
                                div { class: "skip-check-choices", role: "group", "aria-label": "Skip check types",
                                    button { r#type: "button", "aria-pressed": all_skipped, title: if all_skipped { "Run all checks" } else { "Skip all checks" },
                                        onclick: move |_| {
                                            let mut next = request().skip;
                                            next.retain(|item| !skip_choices.iter().any(|(value, _, _, _)| item == value));
                                            if !all_skipped { next.extend(skip_choices.iter().map(|(value, _, _, _)| (*value).to_owned())); }
                                            choose(Request { skip: next, ..request() });
                                        }, Icon { name: "x" } span { "All" } }
                                    for (value, label, icon, compact) in skip_choices.iter().copied() {
                                        button { r#type: "button", "aria-label": label, title: if current.skip.iter().any(|item| item == value) { format!("Run {label} checks") } else { format!("Skip {label} checks") }, "aria-pressed": current.skip.iter().any(|item| item == value),
                                            onclick: move |_| {
                                                let mut next = request().skip;
                                                if next.iter().any(|item| item == value) { next.retain(|item| item != value); }
                                                else { next.push(value.to_owned()); }
                                                choose(Request { skip: next, ..request() });
                                            }, Icon { name: icon } span { class: "skip-check-label", "{compact}" } }
                                    }
                                }
                            }
                            if matches!(tool, Tool::Activity | Tool::Standard) && current.standard == "research-activity-data" && !current.skip.iter().any(|item| item == "readability") {
                                ReadabilityControls { label: "Readability metric", metric: current.activity_metric.clone(), threshold: current.activity_max.clone(),
                                    onmetric: move |v| choose(Request { activity_metric: v, ..request() }),
                                    onthreshold: move |v| choose(Request { activity_max: v, ..request() }) }
                            }
                        }
                        }
                        if tool == Tool::Activity || (tool == Tool::Format && current.standard == "research-activity-data") || (tool == Tool::Standard && current.standard == "research-activity-data") {
                            fieldset { class: "field vocabulary-field", legend { "Vocabulary matching" }
                                SegmentedChoice { label: "Vocabulary matching", legend: true, value: current.fuzzy.clone(), choices: [("off", "Off"), ("relaxed", "Relaxed"), ("strict", "Strict")].into_iter().map(|(value, label)| (value.to_owned(), label.to_owned(), presentation::label(value).to_owned())).collect(), onchange: move |fuzzy: String| choose(Request { fuzzy, ..request() }) }
                            }
                        }
                        if tool == Tool::Readability {
                            ReadabilityControls { label: "Metric", metric: current.metric.clone(), threshold: current.threshold.clone(),
                                onmetric: move |v| choose(Request { metric: v, ..request() }),
                                onthreshold: move |v| choose(Request { threshold: v, ..request() }) }
                        }
                        if tool == Tool::Diff {
                            ChoiceField { label: "Diff format", value: current.mode.to_string(), choices: vec![("unified".into(), "Unified".into(), "Unified diff"), ("json-patch".into(), "JSON Patch".into(), "JSON Patch")], width: 76, widths: Vec::new(), onchange: move |v: String| { if let Ok(mode) = v.parse::<Mode>() { choose(Request { mode, ..request() }); } } }
                        }
                        if tool == Tool::Inspect {
                            ChoiceField { label: "Identifier", value: current.kind.clone(), choices: identifier_choices().into_iter().map(|(kind, abbreviation, title)| (kind, abbreviation.to_owned(), title)).collect(), width: 40, widths: Vec::new(), onchange: move |v| choose(Request { kind: v, ..request() }) }
                        }
                        if tool == Tool::BigO { div { class: "field", span { "Symbol assumptions (JSON)" } CodeEditor { id: "assumptions", label: "Symbol assumptions (JSON)", language: "json", rows: 2, value: current.assumptions.clone(), oninput: move |value| choose(Request { assumptions: value, ..request() }) } } }
                        if tool == Tool::Crosswalk {
                            section { class: "import-seeds", "aria-labelledby": "import-seeds-title",
                                header { class: "import-seeds-heading",
                                    h3 { id: "import-seeds-title", "Import seeds" }
                                    details { class: "import-seeds-help",
                                        summary { "aria-label": "How to use import seeds", title: "How to use import seeds", Icon { name: "info" } }
                                        div { class: "import-seeds-help-panel", role: "note",
                                            p { "Use these fields when converting RAiD or Dublin Core into Research Activity Data (RAD). Leave them empty for other conversions." }
                                            ul {
                                                li { strong { "Contact JSON: " } "Paste a complete RAD contact object with jobTitle, givenName, familyName, email, telephone, url, and organization." }
                                                li { strong { "Local identifier: " } Abbreviated { text: "Enter an ID for the new RAD record. Dublin Core imports always need one. RAiD imports need one when the source has no ACORN alternate identifier." } }
                                            }
                                        }
                                    }
                                    span { class: "import-seeds-note", "When required" }
                                }
                                div { class: "field", span { "Contact JSON" } CodeEditor { id: "contact", label: "Contact JSON", language: "json", rows: 3, value: current.contact.clone(), oninput: move |value| choose(Request { contact: value, ..request() }) } }
                                label { class: "field", "Local identifier" input { value: current.local_identifier.clone(), oninput: move |e| choose(Request { local_identifier: e.value(), ..request() }) } }
                            }
                        }
                        }
                    }
                    }
                    div { class: if tool == Tool::Diff || (tool == Tool::BigO && !discovered) { "editor-pair" } else { "" },
                        div { class: "field",
                            if !is_editor_popout || matches!(tool, Tool::Diff | Tool::BigO) {
                                span { "{field_label}" }
                            }
                            CodeEditor { id: "content", label: editor_label, language: if tool == Tool::Format { current.format.clone() } else { language.clone() }, rows: if tool == Tool::BigO && !discovered { 3 } else { 7 }, value: input.clone(), annotations, fullscreen: true, run_action: true, run_disabled: running(), run_error: if running() { None } else { result().and_then(Result::err) }, save_action: save_visible, save_disabled: !save_allowed, popout_state: window_sync::handoff(tool, signals), title_icon: if is_editor_popout { Some(tool.icon()) } else { None }, oninput: move |value: String| {
                                if value.trim().is_empty() { example_loaded.set(false); }
                                // The editor has one kind of line ending, and the file keeps its own.
                                let value = selected_file.as_ref().map_or_else(|| value.clone(), |file| rewritten(&file.content, value.clone()));
                                if let Some(file) = &selected_file {
                                    if *value == *file.content { drafts.write().remove(&file.path); }
                                    else { drafts.write().insert(file.path.clone(), (file.content.to_string(), value.clone())); }
                                    share_draft(file);
                                }
                                request.set(Request { input: value, ..request() }); result.set(None);
                            } }
                            small { class: if input.len() > limit { "error" } else { "muted" }, "{input.len()} / {limit} UTF-8 bytes" }
                        }
                        if tool == Tool::Diff || (tool == Tool::BigO && !discovered) {
                            div { class: "field", span { if tool == Tool::BigO { "Right expression" } else { "After" } }
                                CodeEditor { id: "after", label: if tool == Tool::BigO { "Right expression" } else { "After" }, language: language.clone(), rows: if tool == Tool::BigO { 3 } else { 7 }, value: current.after.clone(), oninput: move |value| { request.set(Request { after: value, ..request() }); result.set(None); } }
                                small { class: if current.after.len() > limit { "error" } else { "muted" }, "{current.after.len()} / {limit} UTF-8 bytes" }
                            }
                        }
                    }
                    if tool == Tool::Readability { p { class: "small muted", "{input.split_whitespace().count()} words · {input.len()} UTF-8 bytes" } }
                    div { class: "actions run-actions", button { id: "tool-run", class: "primary", disabled: running(), "aria-busy": running(), onclick: move |_| async move {
                        running.set(true);
                        let submitted = request.peek().clone();
                        let output = execute(tool, submitted.clone()).await.map(|mut value| {
                            crate::location::annotate(&mut value, &submitted.input, &submitted.format);
                            value
                        });
                        running.set(false);
                        let record_format = matches!(submitted.format.as_str(), "json" | "jsonc" | "yaml");
                        if tool == Tool::Activity || (tool == Tool::Standard && submitted.standard == "research-activity-data" && record_format) {
                            let current = workspace();
                            let path = editor_source.peek().as_ref().map(|file| file.path.clone()).or_else(|| current.selected.clone());
                            if let (Some(path), Ok(value)) = (path, &output) {
                                let next = current.with_validation(&path, &submitted.input, value.clone());
                                if next != current { workspace.set(next); }
                            }
                        }
                        let celebrate = matches!(tool, Tool::Activity | Tool::Standard) && output.as_ref().is_ok_and(|value| value["valid"] == true);
                        // Edits made while the operation ran supersede its result.
                        if *request.peek() == submitted {
                            if tool == Tool::Format {
                                let formatted = output.as_ref().ok().and_then(|value| value.get("content")).and_then(Value::as_str);
                                if let Some(formatted) = formatted.filter(|formatted| *formatted != submitted.input) {
                                    format_source.set(Some(submitted.input.clone()));
                                    let source = editor_source_file(&workspace(), editor_source().as_ref());
                                    let saved = source
                                        .as_ref()
                                        .filter(|file| {
                                            MimeType::from(file.path.as_str()).format_name().as_deref() == Some(submitted.format.as_str())
                                        })
                                        .and_then(|file| saved_editor_workspace(&workspace(), Some(file), formatted, limit));
                                    match (saved, source) {
                                        | (Some((next, file)), _) => {
                                            commit(next, file);
                                            script::notify_dashboard("Saved formatted content to workspace.", "success");
                                        }
                                        | (None, Some(file)) => { drafts.write().insert(file.path, (file.content.to_string(), formatted.to_owned())); }
                                        | (None, None) => {}
                                    }
                                    let applied = Request { input: formatted.to_owned(), ..submitted.clone() };
                                    last_request.set(applied.clone());
                                    request.set(applied);
                                } else {
                                    format_source.set(None);
                                }
                            }
                            let folder = added_folder().await;
                            let converted = output
                                .as_ref()
                                .ok()
                                .filter(|value| tool == Tool::Crosswalk && value["content"].is_string())
                                .map(|value| {
                                    let content = presentation::text(value, "content").to_owned();
                                    let source = editor_source.peek().as_ref().map(|file| file.path.clone());
                                    let current = workspace.peek();
                                    let path = presentation::converted_path(source.as_deref(), presentation::text(value, "format"), &folder, |path| current.files.iter().any(|file| file.path == path && *file.content != *content));
                                    SuppliedFile { path, content: content.into() }
                                });
                            result.set(Some(output)); window_sync::publish_snapshot(tool, signals); script::show_tool_result(tool.slug(), celebrate); if celebrate { oakley.cheer(); }
                            if let Some(file) = converted.filter(|file| !workspace.peek().files.contains(file)) {
                                let existed = workspace.peek().files.iter().any(|stored| stored.path == file.path);
                                let added = workspace.peek().namespaced().with_file(file.clone());
                                match added {
                                    | Ok(next) => {
                                        workspace.set(next);
                                        script::notify_dashboard(&format!("{} {} in workspace.", if existed { "Updated" } else { "Added" }, file.path), "success");
                                        if file.is_checked_on_load() {
                                            let validated = validate_files(vec![file.clone()]).await;
                                            if workspace.peek().files.contains(&file) {
                                                workspace.write().validations.extend(validated.into_iter().map(|(path, result)| (path, result.unwrap_or_else(|message| serde_json::json!({"valid": false, "error": message})))));
                                            }
                                        }
                                    }
                                    | Err(message) => script::notify_dashboard(&message, "warning"),
                                }
                            }
                        }
                    }, Icon { name: tool.icon() } if running() { "Running…" } else if discovered { "Compare pairs" } else { "{tool.action_label()}" } }
                    if save_visible { button { r#type: "button", class: "save-action", disabled: !save_allowed, "aria-keyshortcuts": "Control+S Meta+S", title: "Save to workspace (Ctrl+S)", onclick: move |_| script::save_editor_tool(), Icon { name: "save" } "Save" } }
                    button { onclick: move |_| { workspace.write().selected = None; editor_source.set(None); example_loaded.set(false); if tool == Tool::Discover { script::sync_popout_input("content", ""); } let cleared = saved_request_for(tool); request.set(if discovered { Request { mode: Mode::Discover, ..cleared } } else { cleared }); result.set(None); }, "Clear" }
                    }
                    p { class: "muted small", if tool == Tool::Inspect { "Runs locally. An identifier leaves this device only if you look it up in the results." } else { "Runs locally. No identifiers are resolved and no content is uploaded." } }
                }
                }
                section { class: "card results", "aria-live": "polite",
                    div { class: "results-header",
                        h2 { id: "result-heading", class: "section-heading", tabindex: "-1", "Results" }
                        if is_editor_popout { button { r#type: "button", class: "collapse results-toggle", "aria-controls": "tool-result-content", "aria-expanded": results_expanded(), "aria-label": if results_expanded() { "Hide results" } else { "Show results" }, title: if results_expanded() { "Hide results" } else { "Show results" }, onclick: move |_| results_expanded.toggle(),
                            span { class: "results-toggle-side", if results_expanded() { Icon { name: "panel-open" } } else { Icon { name: "panel" } } }
                            span { class: "results-toggle-below", if results_expanded() { Icon { name: "chevron-down" } } else { Icon { name: "chevron-up" } } }
                        } }
                    }
                    div { id: "tool-result-content", class: "result-content", hidden: is_editor_popout && !results_expanded(),
                    match result() {
                        None => rsx! { div { class: "empty", Icon { name: tool.icon() } h3 { "Ready when you are" } p { "Add your content, choose options, and select {tool.action_label()}." } } },
                        Some(Err(message)) => rsx! {
                            div { class: "operation-error", role: "alert", "data-tone": if needs_content { "warning" } else { "danger" },
                                div { class: "operation-error-heading",
                                    span { class: "operation-error-icon", Icon { name: "alert" } }
                                    h3 { if needs_content { "Add content to get started" } else { "Could not complete this operation" } }
                                }
                                p { class: "operation-error-message",
                                    if needs_content { "Paste content, open a file, or use an example before running {title}." }
                                    else { "{message}" }
                                }
                                div { class: "operation-error-actions",
                                    button { r#type: "button", onclick: move |_| {
                                        script::focus_content();
                                    }, Icon { name: "code" } "Back to input" }
                                }
                            }
                        },
                        Some(Ok(value)) => rsx! { ResultView { tool, value, source: if tool == Tool::Format { format_source().unwrap_or_else(|| input.clone()) } else { input.clone() }, undo_available, ondiff: move |(before, after): (String, String)| {
                            let mut diff = sessions.diff;
                            diff.seen_session.set(session.peek().clone());
                            diff.editor_source.set(None);
                            diff.example_loaded.set(false);
                            diff.drafts.set(BTreeMap::new());
                            let previous = diff.request.peek().clone();
                            diff.request.set(Request { input: before, after, mode: Mode::Unified, ..previous });
                            diff.result.set(None);
                            nav.push(Route::Page { page: Tool::Diff.slug().into() });
                        }, onundo: move |_| {
                            if let (Some(original), Some(file)) = (format_source(), editor_source_file(&workspace(), editor_source().as_ref())) {
                                let written = *file.content == *request.peek().input;
                                let restored = written.then(|| saved_editor_workspace(&workspace(), Some(&file), &original, limit)).flatten();
                                match restored {
                                    | Some((next, saved)) => {
                                        commit(next, saved);
                                        script::notify_dashboard("Restored the unformatted content in workspace.", "info");
                                    }
                                    | None if *file.content == *original => { drafts.write().remove(&file.path); }
                                    | None => { drafts.write().insert(file.path, (file.content.to_string(), original.clone())); }
                                }
                                request.set(Request { input: original, ..request() });
                                result.set(None);
                                format_source.set(None);
                            }
                        } } },
                    }
                    }
                }
            }
            if tool == Tool::Format && !is_editor_popout && oakley::available() {
                LocalFormats {}
            }
        }
    }
}
#[component]
pub(crate) fn UrlFileInput(
    onload: EventHandler<SuppliedFile>,
    limit: usize,
    #[props(default)] initial_url: String,
    #[props(default)] workspace_file: bool,
    #[props(default)] reset_key: String,
) -> Element {
    let mut url = use_signal(|| initial_url.clone());
    let mut loading = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut generation = use_signal(|| 0_usize);
    use_effect(use_reactive((&reset_key, &initial_url), move |(_, initial_url)| {
        let next = generation.peek().wrapping_add(1);
        generation.set(next);
        url.set(initial_url);
        loading.set(false);
        error.set(String::new());
        script::cancel_remote_file_load();
    }));
    use_drop(move || {
        script::cancel_remote_file_load();
    });
    let (limit, access) = if oakley::available() {
        (
            limit.min(DESKTOP_URL_LIMIT),
            "The link must lead straight to the file, without a redirect.",
        )
    } else {
        (limit, "The server must allow browser access (CORS).")
    };
    let cancelled = error().contains("cancelled");
    let feedback_icon = if cancelled { "info" } else { "alert" };
    rsx! {
        form { class: "url-file-loader", onsubmit: move |event| async move {
            event.prevent_default();
            if loading() { return; }
            loading.set(true); error.set(String::new());
            let started = generation();
            let result = script::load_url_file(&url(), limit, workspace_file).await;
            if started != generation() { return; }
            loading.set(false);
            match result {
                Ok(value) => {
                    if let Some(message) = value.get("error").and_then(Value::as_str) { error.set(message.to_owned()); }
                    else {
                        match serde_json::from_value::<SuppliedFile>(value.get("ok").cloned().unwrap_or(Value::Null)) {
                            Ok(file) => onload.call(file),
                            Err(_) => error.set("The URL returned an invalid file. Current content is unchanged.".into()),
                        }
                    }
                },
                Err(_) => error.set("Could not load this file. Current content is unchanged.".into()),
            }
            if !error.peek().is_empty() { script::restore_url_loader_focus(); }
        },
            div { class: "url-file-controls",
                label { class: "field", "File URL" input { r#type: "url", required: true, disabled: loading(), value: url(), oninput: move |event| url.set(event.value()), placeholder: "https://example.org/file.json", spellcheck: "false" } }
                button { r#type: "submit", class: "source-submit", disabled: loading() || url().trim().is_empty(), "aria-busy": loading(), if loading() { span { class: "source-spinner", "aria-hidden": "true" } "Loading…" } else { Icon { name: "download" } "Load URL" } }
                if loading() { button { r#type: "button", onclick: move |_| { script::cancel_remote_file_load(); }, "Cancel" } }
            }
            p { class: "small muted", "Direct file links · GitHub · GitLab" }
            details { class: "source-tips", summary { Icon { name: "info" } "Link tips" }
                p { "Use a public HTTPS link to a UTF-8 text file, up to {limit} bytes. {access} If a link is blocked, download the file and choose it from your device." }
            }
            if loading() { p { role: "status", class: "small muted", "Downloading file…" } }
            if !error().is_empty() { p { role: if cancelled { "status" } else { "alert" }, class: "source-feedback", "data-tone": if cancelled { "info" } else { "error" }, Icon { name: feedback_icon } "{error}" } }
        }
    }
}
/// Validate Research Activity files, JSON, JSONC or YAML, one at a time through [`execute`].
pub(crate) async fn validate_files(files: Vec<SuppliedFile>) -> Vec<(String, Result<Value, String>)> {
    let mut results = Vec::with_capacity(files.len());
    for file in files {
        let result = match file.activity_json() {
            | Some(input) => {
                let request = Request {
                    input: input.to_string(),
                    ..Request::default()
                };
                execute(Tool::Activity, request).await
            }
            | None => Err("This file is not valid JSONC or YAML.".to_owned()),
        };
        results.push((file.path, result));
    }
    results
}
