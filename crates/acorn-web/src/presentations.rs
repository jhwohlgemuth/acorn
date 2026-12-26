//! The dialog that turns projects, a plan or an Epic into a presentation, and the button that opens it.
//!
//! A browser presents the deck in a new tab: the HTML is kept in browser storage and `presentation.html` shows it, so the
//! tab can be reloaded and its speaker view works, which a `blob:` address does not allow. The desktop app saves a file.
use crate::desktop_chat;
use crate::script;
use crate::ui::{read_local_file, Icon};
use acorn_export::deck::{
    Deck, Draft, Drawing, Extension, Notes, Owner, Plugin, Plugins, Presentation, Request, Runtime, SavedFile, SourceKind, Template, Theme,
};
use acorn_export::util::constants::{MAX_PLUGIN_BYTES, MAX_TEMPLATE_BYTES};
use acorn_web::deck::{with_files, DeckImages, DeckSelection, SourceOrder};
use acorn_web::session::Workspace;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use strum::{EnumIs, IntoEnumIterator};

/// Stands for a diagram that is not drawn yet in a slide preview.
const PREVIEW_DIAGRAM: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="300" viewBox="0 0 640 300"><g fill="#e3ece6" stroke="#4b6355" stroke-width="6"><path d="M210 150h220" /><rect x="30" y="90" width="180" height="120" rx="12"/><rect x="430" y="90" width="180" height="120" rx="12"/></g></svg>"##;
/// Presentation being created, if the dialog is open.
static PROMPT: GlobalSignal<Option<Prompt>> = Signal::global(|| None);
/// What happens to a presentation once it is written.
#[derive(Clone, Copy, Debug, EnumIs, Eq, PartialEq)]
enum Delivery {
    /// Save an HTML file.
    Download,
    /// Present it in a new browser tab.
    Open,
}
/// Choices for one presentation.
#[derive(Clone, Debug, PartialEq)]
struct Choices {
    /// Slide template read from a file.
    custom: Option<Template>,
    notes: Notes,
    selection: DeckSelection,
    template: String,
    /// The template's own theme when none.
    theme: Option<Theme>,
}
/// A presentation that was opened or saved.
#[derive(Clone, Debug, Default, PartialEq)]
struct Created {
    /// Address that shows it, when this browser keeps it.
    link: Option<String>,
    /// What to tell the person.
    messages: Vec<String>,
}
/// What the dialog shows about the current choices.
#[derive(Clone, Debug, Default, PartialEq)]
struct Outline {
    /// Diagram files to be added or replaced.
    drawings: Vec<String>,
    /// Built-in plugins with something to do in these slides, also ones that are off.
    plugins: BTreeSet<Plugin>,
    /// Slide titles by topic: the slide itself, then the detail below it.
    topics: Vec<Vec<String>>,
    warnings: Vec<String>,
}
/// A choice, pictured by the first slide it gives.
#[derive(Clone, Debug, PartialEq)]
struct Preview {
    /// How many slides it gives, when that differs between choices.
    detail: Option<String>,
    id: String,
    /// Still HTML page of the slide, or none when it cannot be made.
    page: Option<String>,
    title: String,
}
/// The slide templates and themes on offer.
#[derive(Clone, Debug, Default, PartialEq)]
struct Previews {
    /// Slide template in use.
    chosen: Option<Template>,
    templates: Vec<Preview>,
    theme: Theme,
    themes: Vec<Preview>,
}
/// A selection, what people call it, and the button that opened the dialog.
#[derive(Clone, Debug, PartialEq)]
struct Prompt {
    label: String,
    selection: DeckSelection,
    trigger: String,
}
impl Choices {
    /// The template in use for a kind of source: the chosen one, or the first choice when it is not on offer.
    fn chosen(&self, kind: SourceKind) -> Option<Template> {
        let chosen = self.offered(kind).into_iter().find(|template| template.id == self.template);
        chosen.or_else(|| Template::default_for(kind))
    }
    /// Draw what is missing, render, open or download, and save the new drawings.
    async fn create(self, mut workspace: Signal<Workspace>, plugins: &Plugins, delivery: Delivery) -> Result<Created, String> {
        let snapshot = workspace.peek().clone();
        let images = script::inline_deck_images(&snapshot.deck_images(&self.selection)).await;
        let selected = images.and_then(|images| self.select(&snapshot, &images));
        match selected {
            | Ok((template, content)) => {
                let mut messages = Vec::new();
                let mut drawings = Vec::new();
                let mut added: Vec<(Request, Drawing)> = Vec::new();
                for request in content.requests() {
                    let drawn = match snapshot.deck_saved(&self.selection, request) {
                        | SavedFile::Current(drawing) => Ok(drawing),
                        | SavedFile::New(target) | SavedFile::Stale(target) => {
                            let svg = script::draw_diagram(&request.language.to_string(), &request.source).await;
                            svg.and_then(|svg| request.accept(&svg, &target))
                                .inspect(|drawing| added.push((request.clone(), drawing.clone())))
                        }
                    };
                    match drawn {
                        | Ok(drawing) => drawings.push(drawing),
                        | Err(reason) => messages.push(format!("The diagram \u{201c}{}\u{201d} could not be drawn: {reason}", request.caption)),
                    }
                }
                let rendered = match template.arrange(&content.clone().finish(&drawings)) {
                    | Ok(deck) => write(&deck, self.theme.unwrap_or(deck.theme), self.notes, plugins).await,
                    | Err(error) => Err(error.to_string()),
                };
                match rendered {
                    | Ok(Presentation { html, report }) => {
                        let name = snapshot.deck_name(&self.selection);
                        let (link, delivered) = delivery.deliver(&html, &name, !plugins.extension.is_empty()).await;
                        let report = report.into_iter().filter(|entry| entry.code != "diagram-not-drawn").collect::<Vec<_>>();
                        messages.extend(self.selection.report_lines(&report));
                        if !added.is_empty() {
                            let count = added.len();
                            match save(&workspace, &self.selection, &added).await {
                                | Ok((next, warnings)) => {
                                    workspace.set(next);
                                    let noun = if count == 1 { "diagram" } else { "diagrams" };
                                    messages.insert(0, format!("{count} {noun} added to the workspace."));
                                    messages.extend(warnings);
                                }
                                | Err(reason) => messages.push(format!("The diagrams are in the presentation but were not saved: {reason}")),
                            }
                        }
                        messages.insert(0, delivered);
                        Ok(Created { link, messages })
                    }
                    | Err(error) => Err(error),
                }
            }
            | Err(error) => Err(error),
        }
    }
    /// The first project's lead image, which is the only one a preview can show.
    fn lead_image(&self, workspace: &Workspace) -> DeckImages {
        match &self.selection {
            | DeckSelection::Plan(_) => DeckImages::new(),
            | DeckSelection::Projects(paths) => workspace.deck_images(&DeckSelection::Projects(paths.iter().take(1).cloned().collect())),
        }
    }
    /// Built-in templates and the supplied one that accept a kind of source.
    fn offered(&self, kind: SourceKind) -> Vec<Template> {
        let custom = self.custom.iter().filter(|template| template.accepts(kind)).cloned();
        Template::for_source(kind).into_iter().chain(custom).collect()
    }
    /// Slide titles, new drawings and warnings, without drawing or loading anything.
    fn outline(&self, workspace: &Workspace, plugins: &Plugins) -> Result<Outline, String> {
        self.select(workspace, &DeckImages::new()).and_then(|(template, content)| {
            let drawings = content
                .requests()
                .into_iter()
                .filter_map(|request| match workspace.deck_saved(&self.selection, request) {
                    | SavedFile::Current(_) => None,
                    | SavedFile::New(target) => Some(format!("Add {target}")),
                    | SavedFile::Stale(target) => Some(format!("Replace {target}")),
                })
                .collect();
            template.arrange(&content.finish(&[])).map_err(|error| error.to_string()).map(|deck| {
                let deck = deck.presented(plugins);
                // Neither images nor diagrams are loaded for the outline.
                let unloaded = ["diagram-not-drawn", "image-missing"];
                let titles = |slides: &[acorn_export::deck::Slide]| slides.iter().map(|slide| slide.title.clone()).collect();
                let topics = deck.topics().map(titles).collect();
                let plugins = Plugins::all().used(&deck).into_iter().collect();
                let report = deck.report.into_iter().filter(|entry| !unloaded.contains(&entry.code.as_str()));
                Outline {
                    drawings,
                    plugins,
                    topics,
                    warnings: self.selection.report_lines(&report.collect::<Vec<_>>()),
                }
            })
        })
    }
    /// Every template in the theme it would have, and the template in use in every theme.
    fn previews(&self, workspace: &Workspace, images: &DeckImages, plugins: &Plugins) -> Previews {
        let content = workspace.deck_content(&self.selection, images).ok();
        let chosen = content.as_ref().and_then(|content| self.chosen(content.kind));
        let arranged = |template: &Template| content.clone().and_then(|content| self.sketch(workspace, template, content));
        let templates = content.as_ref().map(|content| self.offered(content.kind)).unwrap_or_default();
        let templates = templates.into_iter().map(|template| {
            let deck = arranged(&template);
            Preview {
                detail: deck.clone().map(|deck| slide_count(deck.presented(plugins).slides.len())),
                page: deck.map(|deck| deck.preview(self.theme.unwrap_or(template.theme))),
                id: template.id,
                title: template.title,
            }
        });
        let deck = chosen.as_ref().and_then(arranged);
        let themes = Theme::iter().map(|theme| Preview {
            detail: None,
            id: theme.to_string(),
            page: deck.as_ref().map(|deck| deck.preview(theme)),
            title: theme.title().to_owned(),
        });
        let own = chosen.as_ref().map(|template| template.theme).unwrap_or_default();
        Previews {
            templates: templates.collect(),
            theme: self.theme.unwrap_or(own),
            themes: themes.collect(),
            chosen,
        }
    }
    /// The slide template with the content it uses.
    fn select(&self, workspace: &Workspace, images: &DeckImages) -> Result<(Template, Draft), String> {
        let content = workspace.deck_content(&self.selection, images);
        content.and_then(|content| {
            self.chosen(content.kind)
                .ok_or_else(|| "No slide template accepts this selection".to_string())
                .map(|template| {
                    let content = template.select(content);
                    (template, content)
                })
        })
    }
    /// The slides a template gives, with a stand-in for each diagram that is not saved yet.
    fn sketch(&self, workspace: &Workspace, template: &Template, content: Draft) -> Option<Deck> {
        let content = template.select(content);
        let drawings = content
            .requests()
            .into_iter()
            .filter_map(|request| match workspace.deck_saved(&self.selection, request) {
                | SavedFile::Current(drawing) => Some(drawing),
                | SavedFile::New(target) | SavedFile::Stale(target) => request.accept(PREVIEW_DIAGRAM, &target).ok(),
            })
            .collect::<Vec<_>>();
        template.arrange(&content.finish(&drawings)).ok()
    }
}
impl Delivery {
    /// Open or save the deck; returns the address that shows it, if any, and what to tell the person.
    /// Added plugins run apart from this workspace.
    async fn deliver(self, html: &str, name: &str, isolated: bool) -> (Option<String>, String) {
        let stored = match self {
            | Self::Download => None,
            | Self::Open => Some(script::store_presentation(html, isolated).await),
        };
        match stored {
            | Some(Ok(id)) => {
                let base = dioxus::cli_config::base_path().unwrap_or_default();
                let url = match base.trim_matches('/') {
                    | "" => format!("/presentation.html?deck={id}"),
                    | base => format!("/{base}/presentation.html?deck={id}"),
                };
                let message = match script::open_presentation_tab(&url).await {
                    | Ok(true) if isolated => {
                        format!("Opened {name} in a new tab, apart from your workspace. Download HTML for the speaker view and PDF.")
                    }
                    | Ok(true) => format!("Opened {name} in a new tab."),
                    | Ok(false) | Err(_) => "The browser blocked the new tab. Use the link below to open the presentation.".to_owned(),
                };
                (Some(url), message)
            }
            | None => {
                script::download_result(html, name, "text/html;charset=utf-8");
                (None, format!("Created {name}."))
            }
            | Some(Err(_)) => {
                script::download_result(html, name, "text/html;charset=utf-8");
                (
                    None,
                    format!("This browser cannot keep the presentation for a new tab, so {name} was downloaded instead."),
                )
            }
        }
    }
}
/// A place to drop files on, or to choose them from. The file input covers it, so it takes both and the keyboard.
#[component]
fn FileDrop(
    id: &'static str,
    accept: &'static str,
    describedby: &'static str,
    label: &'static str,
    #[props(default)] multiple: bool,
    onchoose: EventHandler<FormEvent>,
) -> Element {
    rsx! {
        label { class: "presentation-drop",
            Icon { name: "upload" }
            span { "{label}" }
            small { class: "muted", "Drop here or choose" }
            input { id, r#type: "file", multiple, accept, "aria-describedby": describedby, onchange: move |event| onchoose.call(event) }
        }
    }
}
/// The plugins a presentation may use: the built-in ones, and files the person adds.
///
/// Ones these slides have no use for are off and cannot be turned on.
/// What the person chose is kept, and counts again once the slides can use the plugin.
#[component]
fn PluginPicker(plugins: Signal<Plugins>, needed: Option<BTreeSet<Plugin>>) -> Element {
    let mut error = use_signal(String::new);
    // Names and texts of the files added so far, which later ones join.
    let mut kept = use_signal(Vec::<(String, String)>::new);
    let add = move |event: FormEvent| async move {
        let mut files = Vec::new();
        let mut failed = None;
        for file in event.files() {
            let name = file.name();
            match read_local_file(file, MAX_PLUGIN_BYTES).await {
                | Ok(text) => files.push((name, text)),
                | Err(message) => failed = Some(message),
            }
        }
        script::clear_file_picker("presentation-plugins");
        let files = with_files(&kept.peek(), files);
        let supplied = failed.map_or_else(|| Extension::supplied(&files).map_err(|error| error.to_string()), Err);
        match supplied {
            | Ok(extension) => {
                error.set(String::new());
                kept.set(files);
                plugins.write().extension = extension;
            }
            | Err(message) => error.set(message),
        }
    };
    let Plugins { builtin, extension } = plugins();
    let added = extension.names();
    let count = match added.len() {
        | 0 => String::new(),
        | 1 => ", 1 file added".to_owned(),
        | count => format!(", {count} files added"),
    };
    let usable = |plugin: &Plugin| needed.as_ref().is_none_or(|needed| needed.contains(plugin));
    let total = Plugin::iter().filter(usable).count();
    let on = builtin.iter().filter(|plugin| usable(plugin)).count();
    let tile = |plugin: Plugin| {
        let idle = !usable(&plugin);
        rsx! {
            label { key: "{plugin}", class: "presentation-option", "data-idle": idle,
                input { r#type: "checkbox", name: "presentation-plugin", value: "{plugin}", checked: !idle && builtin.contains(&plugin), disabled: idle,
                    onchange: move |event| {
                        let mut plugins = plugins.write();
                        if event.checked() { plugins.builtin.insert(plugin); } else { plugins.builtin.remove(&plugin); }
                    }
                }
                Icon { name: plugin.icon() }
                span { "{plugin.title()}" }
                if idle { em { "Not needed" } } else if let Some(shortcut) = plugin.shortcut() { kbd { "{shortcut}" } }
                small { "{plugin.description()}" }
            }
        }
    };
    rsx! {
        section { class: "presentation-section presentation-plugins", "aria-labelledby": "presentation-plugins-title",
            header {
                h3 { id: "presentation-plugins-title", "Plugins" }
                span { class: "presentation-count", role: "status", "{on} of {total} on{count}" }
                p { class: "small muted", "Controls for you and your audience. Ones these slides do not need are off." }
            }
            div { class: "presentation-options", role: "group", "aria-labelledby": "presentation-plugins-title",
                {Plugin::iter().rev().map(tile)}
            }
            FileDrop { id: "presentation-plugins", accept: ".js,.css,.json", describedby: "presentation-plugins-help presentation-plugins-error", label: "Add plugin files (JS, CSS, JSON settings)", multiple: true, onchoose: add }
            p { id: "presentation-plugins-help", class: "small muted", "Add all of a plugin's files, using its browser build. Files you add later join them; one with the same name takes its place. A plugin's code runs for everyone who opens the presentation. Its network requests are blocked and it cannot reach this workspace, but it could open a web page." }
            p { id: "presentation-plugins-error", class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
            if !added.is_empty() {
                div { class: "presentation-added",
                    ul { "aria-label": "Added files", for name in added { li { key: "{name}", "{name}" } } }
                    button { r#type: "button", onclick: move |_| { kept.set(Vec::new()); plugins.write().extension = Extension::default(); script::focus_element("presentation-plugins"); }, "Remove" }
                }
            }
        }
    }
}
/// A button that opens the presentation dialog; `id` receives focus when the dialog closes.
#[component]
pub(crate) fn PresentationButton(id: String, label: String, selection: DeckSelection, #[props(default)] disabled: bool) -> Element {
    let name = format!("Present {label}");
    let trigger = id.clone();
    rsx! {
        button { id, r#type: "button", disabled, "aria-haspopup": "dialog", "aria-label": name, title: "Create a presentation",
            onclick: move |_| *PROMPT.write() = Some(Prompt { label: label.clone(), selection: selection.clone(), trigger: trigger.clone() }),
            Icon { name: "docs" } "Present"
        }
    }
}
#[component]
fn PresentationDialog(prompt: Prompt) -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let offered = match &prompt.selection {
        | DeckSelection::Plan(_) => Vec::new(),
        | DeckSelection::Projects(paths) => paths.clone(),
    };
    let several = offered.len() > 1;
    let sources = use_signal(|| SourceOrder::new(offered));
    // The outline and previews take long enough on a tablet to hold up the list, so they follow once its order settles.
    let mut settled = use_signal(|| sources.peek().clone());
    use_resource(move || {
        let latest = sources();
        async move {
            let changed = *settled.peek() != latest;
            if changed && script::presentation_sources_settled().await.is_ok() {
                settled.set(latest);
            }
        }
    });
    let mut template = use_signal(String::new);
    let mut custom = use_signal(|| None::<Template>);
    let mut template_error = use_signal(String::new);
    let mut theme = use_signal(|| None::<Theme>);
    let mut notes = use_signal(|| true);
    let plugins = use_signal(Plugins::default);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut done = use_signal(Created::default);
    let chosen = prompt.selection.clone();
    let choices = use_memo(move || {
        let selection = match &chosen {
            | DeckSelection::Plan(id) => DeckSelection::Plan(id.clone()),
            | DeckSelection::Projects(_) => DeckSelection::Projects(sources.read().included()),
        };
        Choices {
            custom: custom(),
            notes: if notes() { Notes::Include } else { Notes::Omit },
            selection,
            template: template(),
            theme: theme(),
        }
    });
    let pictured = use_memo(move || {
        let latest = choices.read().clone();
        let selection = match &latest.selection {
            | DeckSelection::Plan(_) => latest.selection.clone(),
            | DeckSelection::Projects(_) => DeckSelection::Projects(settled.read().included()),
        };
        Choices { selection, ..latest }
    });
    let outline = use_memo(move || pictured.read().outline(&workspace.read(), &plugins.read()));
    let lead = use_memo(move || pictured.read().lead_image(&workspace.read()));
    let images = use_resource(move || {
        let lead = lead();
        async move { script::preview_deck_images(&lead).await.unwrap_or_default() }
    });
    let previews = use_memo(move || {
        let images = images.read().clone().unwrap_or_default();
        pictured.read().previews(&workspace.read(), &images, &plugins.read())
    });
    let trigger = prompt.trigger.clone();
    let close = use_callback(move |()| {
        script::close_presentation(&trigger);
        *PROMPT.write() = None;
    });
    let supply = move |event: FormEvent| async move {
        if let Some(file) = event.files().into_iter().next() {
            let text = read_local_file(file, MAX_TEMPLATE_BYTES).await;
            script::clear_file_picker("presentation-file");
            let supplied = text.and_then(|text| Template::supplied(&text).map_err(|error| error.to_string()));
            let draft = workspace.peek().deck_content(&choices.peek().selection, &DeckImages::new());
            let accepted = draft.and_then(|draft| match supplied {
                | Ok(supplied) if supplied.accepts(draft.kind) => Ok(supplied),
                | Ok(supplied) => Err(format!("{} is not for this kind of source ({})", supplied.title, draft.kind)),
                | Err(message) => Err(message),
            });
            match accepted {
                | Ok(supplied) => {
                    template.set(supplied.id.clone());
                    theme.set(None);
                    template_error.set(String::new());
                    custom.set(Some(supplied));
                }
                | Err(message) => template_error.set(message),
            }
        }
    };
    let preferred = if desktop_chat::available() { Delivery::Download } else { Delivery::Open };
    let mut create = move |delivery: Delivery| {
        if !*busy.peek() {
            busy.set(true);
            error.set(String::new());
            done.set(Created::default());
            let choices = choices.peek().clone();
            spawn(async move {
                let plugins = plugins.peek().clone();
                match choices.create(workspace, &plugins, delivery).await {
                    | Ok(created) => done.set(created),
                    | Err(message) => error.set(message),
                }
                busy.set(false);
            });
        }
    };
    let shown = outline.read().clone();
    let Previews {
        chosen,
        templates,
        theme: current,
        themes,
    } = previews();
    rsx! {
        dialog { id: "presentation-dialog", class: "presentation-dialog", "aria-labelledby": "presentation-title",
            onmounted: move |_| script::open_presentation(),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            form { onsubmit: move |event| { event.prevent_default(); create(preferred); },
                div { class: "presentation-heading",
                    h2 { id: "presentation-title", "Create a presentation of {prompt.label}" }
                    button { r#type: "button", class: "load-status-close", "aria-label": "Close presentation dialog", title: "Close (Esc)", onclick: move |_| close.call(()), Icon { name: "x" } }
                }
                p { class: "small muted", if preferred.is_open() { "Opens in a new tab. Download HTML saves one file that presents without a network. Nothing leaves this browser." } else { "One HTML file that presents in a browser without a network. Nothing leaves this device." } }
                if several {
                    SourceList { sources }
                }
                if !templates.is_empty() {
                    PreviewPicker { name: "presentation-template", legend: "Slide template", previews: templates, chosen: chosen.as_ref().map(|item| item.id.clone()).unwrap_or_default(), onchoose: move |id| template.set(id) }
                }
                if let Some(chosen) = &chosen { p { class: "small muted", "{chosen.description} Each preview shows the first slide." } }
                FileDrop { id: "presentation-file", accept: ".json,application/json", describedby: "presentation-file-error", label: "Use your own slide template (JSON)", onchoose: supply }
                p { id: "presentation-file-error", class: "error", role: "alert", hidden: template_error().is_empty(), "{template_error}" }
                PreviewPicker { name: "presentation-theme", legend: "Theme", previews: themes, chosen: "{current}", onchoose: move |id: String| theme.set(Theme::iter().find(|item| item.to_string() == id)) }
                section { class: "presentation-section", "aria-labelledby": "presentation-extras",
                    h3 { id: "presentation-extras", "Speaker notes" }
                    label { class: "presentation-option",
                        input { id: "presentation-notes", r#type: "checkbox", checked: notes(), "aria-describedby": "presentation-notes-help", onchange: move |event| notes.set(event.checked()) }
                        Icon { name: "book" }
                        span { "Include speaker notes" }
                        kbd { "S" }
                        small { id: "presentation-notes-help", "Opens a window with your notes and a timer. Anyone with the file can read them and the source paths." }
                    }
                }
                PluginPicker { plugins, needed: shown.as_ref().ok().map(|outline| outline.plugins.clone()) }
                match &shown {
                    | Ok(outline) => rsx! {
                        section { class: "presentation-section", "aria-labelledby": "presentation-contents",
                            h3 { id: "presentation-contents", "What you get" }
                            div { class: "presentation-contents",
                                details { class: "presentation-outline", open: true,
                                    summary { Icon { name: "list" } "{slide_count(outline.topics.iter().map(Vec::len).sum())}" }
                                    ol { for (index, titles) in outline.topics.iter().enumerate() {
                                        li { key: "{index}",
                                            if let Some((title, below)) = titles.split_first() {
                                                span { "{title}" }
                                                if !below.is_empty() { ul { "aria-label": "Below {title}", for (index, title) in below.iter().enumerate() { li { key: "{index}", span { "{title}" } } } } }
                                            }
                                        }
                                    } }
                                }
                                if !outline.drawings.is_empty() {
                                    details { class: "presentation-outline",
                                        summary { Icon { name: "save" } "Diagram files to save in the workspace" span { class: "presentation-count", "{outline.drawings.len()}" } }
                                        ul { for line in &outline.drawings { li { key: "{line}", "{line}" } } }
                                    }
                                }
                                if !outline.warnings.is_empty() {
                                    details { class: "presentation-outline",
                                        summary { Icon { name: "alert" } "Not shown on slides" span { class: "presentation-count", "{outline.warnings.len()}" } }
                                        ul { for (index, line) in outline.warnings.iter().enumerate() { li { key: "{index}", "{line}" } } }
                                    }
                                }
                            }
                        }
                    },
                    | Err(message) => rsx! { p { role: "status", class: "error", "{message}" } },
                }
                div { class: "presentation-footer",
                    p { class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
                    div { class: "presentation-result", role: "status",
                        if !done.read().messages.is_empty() { ul { for (index, line) in done().messages.into_iter().enumerate() { li { key: "{index}", "{line}" } } } }
                        if let Some(link) = done().link { p { a { href: link, target: "_blank", rel: "noopener", "Open the presentation again ↗" } } }
                    }
                    div { class: "actions presentation-actions",
                        if let Some(chosen) = &chosen { p { class: "muted", "{chosen.title} in {current.title()}" } }
                        button { r#type: "button", onclick: move |_| close.call(()), if done.read().messages.is_empty() { "Cancel" } else { "Close" } }
                        if preferred.is_open() { button { r#type: "button", disabled: shown.is_err(), "aria-disabled": busy(), onclick: move |_| create(Delivery::Download), "Download HTML" } }
                        button { r#type: "submit", class: "primary", disabled: shown.is_err(), "aria-busy": busy(), "aria-disabled": busy(), if busy() { "Creating…" } else if preferred.is_open() { "Open presentation" } else { "Download presentation" } }
                    }
                }
            }
        }
    }
}
/// The presentation dialog, when a button has asked for one.
#[component]
pub(crate) fn Presentations() -> Element {
    rsx! { if let Some(prompt) = PROMPT() { PresentationDialog { key: "{prompt.trigger}", prompt } } }
}
/// Choices as pictures of the first slide each one gives, on the cards of the Appearance settings. A radio button covers
/// each card, so it takes the clicks and the keyboard.
#[component]
fn PreviewPicker(name: String, legend: String, previews: Vec<Preview>, chosen: String, onchoose: EventHandler<String>) -> Element {
    rsx! {
        fieldset { class: "presentation-previews",
            legend { "{legend}" }
            div {
                for Preview { detail, id, page, title } in previews {
                    label { key: "{id}", class: "theme-selector presentation-preview",
                        span { class: "presentation-slide", "aria-hidden": "true", "inert": "true",
                            if let Some(page) = page { iframe { title: "First slide", tabindex: "-1", "sandbox": "", srcdoc: page } }
                        }
                        span { class: "theme-selector-name", "{title}" }
                        if let Some(detail) = detail { span { class: "theme-selector-note", "{detail}" } }
                        input { r#type: "radio", name: "{name}", value: "{id}", checked: id == chosen, onchange: { let id = id.clone(); move |_| onchoose.call(id.clone()) } }
                    }
                }
            }
        }
    }
}
/// Add drawings to the latest workspace, keeping the projects they join validated.
async fn save(workspace: &Signal<Workspace>, selection: &DeckSelection, added: &[(Request, Drawing)]) -> Result<(Workspace, Vec<String>), String> {
    let apply = |base: Workspace| {
        added.iter().try_fold((base, Vec::new()), |(base, mut warnings), (request, drawing)| {
            base.with_drawing(selection, request, drawing).map(|(next, warning)| {
                warnings.extend(warning);
                (next, warnings)
            })
        })
    };
    let records: BTreeSet<&String> = added
        .iter()
        .filter_map(|(request, _)| match &request.owner {
            | Owner::Project(record) => Some(record),
            | Owner::Plan { .. } => None,
        })
        .collect();
    let staged = apply(workspace.peek().clone());
    match staged {
        | Ok((staged, _)) => {
            let files: Vec<_> = staged.files.iter().filter(|file| records.contains(&file.path)).cloned().collect();
            let checks = crate::ui::validate_files(files.clone()).await;
            let valid = checks.iter().all(|(_, check)| {
                check
                    .as_ref()
                    .is_ok_and(|result| result.get("valid") == Some(&serde_json::Value::Bool(true)))
            });
            // The workspace may have changed during validation, so the drawings are added to its current state.
            apply(workspace.peek().clone()).and_then(|(latest, warnings)| match valid && files.iter().all(|file| latest.files.contains(file)) {
                | true => {
                    let checked = files.iter().zip(checks).fold(latest, |next, (file, (_, check))| match check {
                        | Ok(result) => next.with_validation(&file.path, &file.content, result),
                        | Err(_) => next,
                    });
                    Ok((checked, warnings))
                }
                | false => Err("a project changed, or no longer validates with its diagrams listed".to_string()),
            })
        }
        | Err(reason) => Err(reason),
    }
}
/// Number of slides, in words a person reads.
fn slide_count(count: usize) -> String {
    match count {
        | 1 => "1 slide".to_owned(),
        | count => format!("{count} slides"),
    }
}
/// The projects in slide order: drag a row by its handle, or move it with its buttons or the arrow
/// keys, and leave it out or add it back.
#[component]
fn SourceList(sources: Signal<SourceOrder>) -> Element {
    let included = sources.read().included();
    let left_out = sources.read().left_out();
    let count = included.len();
    let last = count.saturating_sub(1);
    let noun = if left_out.len() == 1 { "project" } else { "projects" };
    let mut shift = move |from: usize, to: usize, control: &str| {
        let path = sources.peek().included().get(from).cloned().unwrap_or_default();
        sources.write().shift(from, to);
        // The button that would move a row past either end is disabled there, so its opposite takes the focus.
        let control = match control {
            | "up" if to == 0 => "down",
            | "down" if to == last => "up",
            | other => other,
        };
        script::focus_presentation_source(control, &path);
    };
    let mut leave_out = move |index: usize, path: &str| {
        sources.write().leave_out(path);
        let next = sources
            .peek()
            .included()
            .get(index.min(last.saturating_sub(1)))
            .cloned()
            .unwrap_or_default();
        script::focus_presentation_source("remove", &next);
    };
    let mut include = move |path: &str| {
        sources.write().include(path);
        script::focus_presentation_source("drag", path);
    };
    let listen = move |_| async move {
        let mut channel = script::drag_presentation_sources();
        while let Ok((from, to)) = channel.recv::<(usize, usize)>().await {
            sources.write().shift(from, to);
        }
    };
    rsx! {
        fieldset { class: "presentation-sources",
            legend { "Projects, in slide order" }
            ol { onmounted: listen,
                for (index, path) in included.into_iter().enumerate() {
                    li { key: "{path}", "data-source": "{path}",
                        button { id: "presentation-drag-{index}", r#type: "button", class: "presentation-drag", "aria-label": "Move {path}, {index + 1} of {count}", title: "Drag to reorder, or press the up and down arrow keys",
                            onkeydown: move |event| {
                                let to = match event.key() {
                                    | Key::ArrowDown => Some(index.saturating_add(1).min(last)),
                                    | Key::ArrowUp => Some(index.saturating_sub(1)),
                                    | Key::End => Some(last),
                                    | Key::Home => Some(0),
                                    | _ => None,
                                };
                                if let Some(to) = to {
                                    event.prevent_default();
                                    shift(index, to, "drag");
                                }
                            },
                            Icon { name: "menu" }
                        }
                        span { "{path}" }
                        button { id: "presentation-up-{index}", r#type: "button", class: "presentation-move", "aria-label": "Move {path} up", title: "Move up", disabled: index == 0, onclick: move |_| shift(index, index.saturating_sub(1), "up"), Icon { name: "chevron-up" } }
                        button { id: "presentation-down-{index}", r#type: "button", class: "presentation-move", "aria-label": "Move {path} down", title: "Move down", disabled: index == last, onclick: move |_| shift(index, index.saturating_add(1), "down"), Icon { name: "chevron-down" } }
                        button { id: "presentation-remove-{index}", r#type: "button", class: "presentation-remove", "aria-label": "Leave out {path}", title: "Leave out", onclick: { let path = path.clone(); move |_| leave_out(index, &path) }, Icon { name: "x" } }
                    }
                }
            }
            if !left_out.is_empty() {
                details { class: "presentation-left-out",
                    summary { id: "presentation-left-out", "Left out: {left_out.len()} {noun}" }
                    ul { for path in left_out {
                        li { key: "{path}",
                            span { "{path}" }
                            button { r#type: "button", "aria-label": "Add back {path}", onclick: { let path = path.clone(); move |_| include(&path) }, "Add back" }
                        }
                    } }
                }
            }
        }
    }
}
/// Write the deck with the RevealJS files it uses, which the browser fetches.
async fn write(deck: &Deck, theme: Theme, notes: Notes, plugins: &Plugins) -> Result<Presentation, String> {
    let files = deck.runtime_files(notes, plugins);
    let names: Vec<String> = files.iter().map(ToString::to_string).collect();
    let loaded = script::load_deck_runtime(&asset!("/assets/generated/reveal").to_string(), &names).await;
    loaded.and_then(|texts| {
        let runtime = Runtime::new(files.into_iter().zip(texts.iter().map(String::as_str)));
        let rendered = runtime.and_then(|runtime| deck.to_reveal(&runtime, theme, notes, plugins));
        rendered.map_err(|error| error.to_string())
    })
}
