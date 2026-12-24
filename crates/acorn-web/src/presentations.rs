//! The dialog that turns projects, a plan or an Epic into a presentation, and the button that opens it.
use crate::script;
use crate::ui::{read_local_file, Icon};
use acorn_core::Severity;
use acorn_export::deck::{
    Content, DeckError, Draft, Drawing, Notes, Owner, Presentation, Request, Runtime, RuntimeFiles, SavedFile, Template, Theme,
};
use acorn_export::util::constants::MAX_TEMPLATE_BYTES;
use acorn_web::deck::{DeckImages, DeckSelection};
use acorn_web::session::Workspace;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;
use strum::IntoEnumIterator;

/// Presentation being created, if the dialog is open.
static PROMPT: GlobalSignal<Option<Prompt>> = Signal::global(|| None);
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
/// What the dialog shows about the current choices.
#[derive(Clone, Debug, Default, PartialEq)]
struct Outline {
    /// Diagram files to be added or replaced.
    drawings: Vec<String>,
    slides: Vec<String>,
    /// Theme the template starts with.
    theme: Theme,
    warnings: Vec<String>,
}
/// A selection, what people call it, and the button that opened the dialog.
#[derive(Clone, Debug, PartialEq)]
struct Prompt {
    label: String,
    selection: DeckSelection,
    trigger: String,
}
impl Choices {
    /// Draw what is missing, render, download, and save the new drawings; returns what to tell the person.
    async fn create(self, mut workspace: Signal<Workspace>) -> Result<Vec<String>, String> {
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
                let files = script::load_deck_runtime(&asset!("/assets/generated/reveal").to_string()).await;
                let rendered = files.and_then(|files| {
                    let content = content.clone().finish(&drawings);
                    render(&files, &template, &content, self.theme, self.notes)
                });
                match rendered {
                    | Ok(Presentation { html, report }) => {
                        let name = snapshot.deck_name(&self.selection);
                        script::download_result(&html, &name, "text/html;charset=utf-8");
                        messages.extend(
                            report
                                .into_iter()
                                .filter(|entry| entry.code != "diagram-not-drawn")
                                .map(|entry| entry.message),
                        );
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
                        messages.insert(0, format!("Created {name}."));
                        Ok(messages)
                    }
                    | Err(error) => Err(error),
                }
            }
            | Err(error) => Err(error),
        }
    }
    /// Slide titles, new drawings and warnings, without drawing or loading anything.
    fn outline(&self, workspace: &Workspace) -> Result<Outline, String> {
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
            let theme = template.theme;
            template
                .arrange(&content.finish(&[]))
                .map_err(|error| error.to_string())
                .map(|deck| Outline {
                    drawings,
                    slides: deck.slides.iter().map(|slide| slide.title.clone()).collect(),
                    theme,
                    warnings: deck
                        .report
                        .into_iter()
                        // Neither images nor diagrams are loaded for the outline.
                        .filter(|entry| !["diagram-not-drawn", "image-missing"].contains(&entry.code.as_str()))
                        .map(|entry| match entry.severity {
                            | Severity::Info => format!("Left out: {}", entry.message),
                            | _ => entry.message,
                        })
                        .collect(),
                })
        })
    }
    /// The slide template with the content it uses.
    fn select(&self, workspace: &Workspace, images: &DeckImages) -> Result<(Template, Draft), String> {
        let content = workspace.deck_content(&self.selection, images);
        content.and_then(|content| {
            let custom = self.custom.iter().filter(|template| template.accepts(content.kind)).cloned();
            let offered = Template::for_source(content.kind).into_iter().chain(custom);
            let chosen = offered.into_iter().find(|template| template.id == self.template);
            chosen
                .or_else(|| Template::default_for(content.kind))
                .ok_or_else(|| "No slide template accepts this selection".to_string())
                .map(|template| {
                    let content = template.select(content);
                    (template, content)
                })
        })
    }
}
/// A button that opens the presentation dialog; `id` receives focus when the dialog closes.
#[component]
pub(crate) fn PresentationButton(
    id: String,
    label: String,
    selection: DeckSelection,
    #[props(default)] disabled: bool,
    #[props(default)] class: String,
) -> Element {
    let trigger = id.clone();
    rsx! {
        button { id, r#type: "button", class, disabled, "aria-haspopup": "dialog",
            onclick: move |_| *PROMPT.write() = Some(Prompt { label: label.clone(), selection: selection.clone(), trigger: trigger.clone() }),
            Icon { name: "docs" } "Create presentation"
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
    let mut order = use_signal(|| offered.clone());
    let mut included = use_signal(|| offered.iter().cloned().collect::<BTreeSet<_>>());
    let mut template = use_signal(String::new);
    let mut custom = use_signal(|| None::<Template>);
    let mut template_error = use_signal(String::new);
    let mut theme = use_signal(|| None::<Theme>);
    let mut notes = use_signal(|| true);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(String::new);
    let mut done = use_signal(Vec::<String>::new);
    let chosen = prompt.selection.clone();
    let choices = use_memo(move || {
        let selection = match &chosen {
            | DeckSelection::Plan(id) => DeckSelection::Plan(id.clone()),
            | DeckSelection::Projects(_) => {
                DeckSelection::Projects(order.read().iter().filter(|path| included.read().contains(*path)).cloned().collect())
            }
        };
        Choices {
            custom: custom(),
            notes: if notes() { Notes::Include } else { Notes::Omit },
            selection,
            template: template(),
            theme: theme(),
        }
    });
    let outline = use_memo(move || choices.read().outline(&workspace.read()));
    let templates = use_memo(move || {
        let content = workspace.read().deck_content(&choices.read().selection, &DeckImages::new());
        content
            .map(|content| {
                let custom = custom
                    .read()
                    .iter()
                    .filter(|template| template.accepts(content.kind))
                    .cloned()
                    .collect::<Vec<_>>();
                Template::for_source(content.kind).into_iter().chain(custom).collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });
    let trigger = prompt.trigger.clone();
    let close = use_callback(move |()| {
        script::close_presentation(&trigger);
        *PROMPT.write() = None;
    });
    let mut shift = move |index: usize, next: usize| {
        order.with_mut(|order| {
            if index < order.len() && next < order.len() {
                order.swap(index, next);
            }
        });
    };
    let supply = move |event: FormEvent| async move {
        if let Some(file) = event.files().into_iter().next() {
            let text = read_local_file(file, MAX_TEMPLATE_BYTES).await;
            script::clear_template_file();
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
    let create = move |event: FormEvent| {
        event.prevent_default();
        if !*busy.peek() {
            busy.set(true);
            error.set(String::new());
            done.set(Vec::new());
            let choices = choices.peek().clone();
            spawn(async move {
                match choices.create(workspace).await {
                    | Ok(messages) => done.set(messages),
                    | Err(message) => error.set(message),
                }
                busy.set(false);
            });
        }
    };
    let shown = outline.read().clone();
    let picked = templates
        .read()
        .iter()
        .find(|item| item.id == template())
        .or(templates.read().first())
        .cloned();
    let current = theme().unwrap_or(shown.as_ref().map(|outline| outline.theme).unwrap_or_default());
    rsx! {
        dialog { id: "presentation-dialog", class: "presentation-dialog", "aria-labelledby": "presentation-title",
            onmounted: move |_| script::open_presentation(),
            onkeydown: move |event| { if event.key() == Key::Escape { event.prevent_default(); event.stop_propagation(); close.call(()); } },
            form { onsubmit: create,
                h2 { id: "presentation-title", "Create a presentation of {prompt.label}" }
                p { class: "small muted", "One HTML file that presents in a browser without a network. Nothing leaves this browser." }
                if several {
                    fieldset { class: "presentation-sources",
                        legend { "Projects, in slide order" }
                        ol {
                            for (index, path) in order().into_iter().enumerate() {
                                li { key: "{path}",
                                    label {
                                        input { r#type: "checkbox", name: "presentation-source", checked: included.read().contains(&path), onchange: { let path = path.clone(); move |event: FormEvent| included.with_mut(|included| { if event.checked() { included.insert(path.clone()); } else { included.remove(&path); } }) } }
                                        span { "{path}" }
                                    }
                                    button { r#type: "button", "aria-label": "Move {path} up", title: "Move up", disabled: index == 0, onclick: move |_| shift(index, index.wrapping_sub(1)), Icon { name: "chevron-up" } }
                                    button { r#type: "button", "aria-label": "Move {path} down", title: "Move down", disabled: index.saturating_add(1) == offered.len(), onclick: move |_| shift(index, index.saturating_add(1)), Icon { name: "chevron-down" } }
                                }
                            }
                        }
                    }
                }
                div { class: "presentation-options",
                    label { class: "field", "Slide template"
                        select { id: "presentation-template", value: picked.as_ref().map(|item| item.id.clone()).unwrap_or_default(), onchange: move |event| { template.set(event.value()); theme.set(None); },
                            for item in templates() { option { key: "{item.id}", value: "{item.id}", selected: picked.as_ref().is_some_and(|picked| picked.id == item.id), "{item.title}" } }
                        }
                    }
                    label { class: "field", "Theme"
                        select { id: "presentation-theme", value: "{current}", onchange: move |event| theme.set(Theme::iter().find(|item| item.to_string() == event.value())),
                            for item in Theme::iter() { option { key: "{item}", value: "{item}", selected: item == current, "{item.title()}" } }
                        }
                    }
                }
                if let Some(picked) = &picked { p { class: "small muted", "{picked.description}" } }
                label { class: "field presentation-file", "Use your own slide template (JSON)"
                    input { id: "presentation-file", r#type: "file", accept: ".json,application/json", "aria-describedby": "presentation-file-error", onchange: supply }
                }
                p { id: "presentation-file-error", class: "error", role: "alert", hidden: template_error().is_empty(), "{template_error}" }
                label { class: "presentation-notes",
                    input { id: "presentation-notes", r#type: "checkbox", checked: notes(), "aria-describedby": "presentation-notes-help", onchange: move |event| notes.set(event.checked()) }
                    "Include speaker notes"
                }
                p { id: "presentation-notes-help", class: "small muted", "Anyone with the file can read its speaker notes and source paths." }
                match &shown {
                    | Ok(outline) => rsx! {
                        details { class: "presentation-outline", open: true,
                            summary { if outline.slides.len() == 1 { "1 slide" } else { "{outline.slides.len()} slides" } }
                            ol { for (index, title) in outline.slides.iter().enumerate() { li { key: "{index}", "{title}" } } }
                        }
                        if !outline.drawings.is_empty() {
                            details { class: "presentation-outline",
                                summary { "Diagram files to save in the workspace: {outline.drawings.len()}" }
                                ul { for line in &outline.drawings { li { key: "{line}", "{line}" } } }
                            }
                        }
                        if !outline.warnings.is_empty() {
                            details { class: "presentation-outline",
                                summary { "Not shown on slides: {outline.warnings.len()}" }
                                ul { for (index, line) in outline.warnings.iter().enumerate() { li { key: "{index}", "{line}" } } }
                            }
                        }
                    },
                    | Err(message) => rsx! { p { role: "status", class: "error", "{message}" } },
                }
                p { class: "error", role: "alert", hidden: error().is_empty(), "{error}" }
                div { class: "presentation-result", role: "status",
                    if !done.read().is_empty() { ul { for (index, line) in done().into_iter().enumerate() { li { key: "{index}", "{line}" } } } }
                }
                div { class: "actions presentation-actions",
                    button { r#type: "button", onclick: move |_| close.call(()), if done.read().is_empty() { "Cancel" } else { "Close" } }
                    button { r#type: "submit", class: "primary", disabled: shown.is_err(), "aria-busy": busy(), "aria-disabled": busy(), if busy() { "Creating…" } else { "Download presentation" } }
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
/// Write the deck with the RevealJS files the browser fetched: license, notes, reset, script and style.
fn render(files: &[String; 5], template: &Template, content: &Content, theme: Option<Theme>, notes: Notes) -> Result<Presentation, String> {
    let [license, notes_script, reset, script, style] = files;
    let runtime = Runtime::try_from(RuntimeFiles {
        license,
        notes: notes_script,
        reset,
        script,
        style,
    });
    let rendered: Result<Presentation, DeckError> = runtime.and_then(|runtime| {
        template
            .arrange(content)
            .and_then(|deck| deck.to_reveal(&runtime, theme.unwrap_or(deck.theme), notes))
    });
    rendered.map_err(|error| error.to_string())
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
