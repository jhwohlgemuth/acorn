//! Drawing Markdown nodes, in-drawer links and plan assets.
use super::file;
use super::markdown::{text, Href, Node};
use crate::script;
use crate::slideshow::{FullScreenButton, Slideshow};
use crate::syntax::CodeBlock;
use crate::ui::Icon;
use acorn_core::util::MimeType;
use acorn_export::deck::markdown::{passages, prose, Passage};
use acorn_export::deck::{Language, Style};
use acorn_schema::planning::Plan;
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::planning::SOURCE_PREVIEW_LIMIT;
use alloc::collections::BTreeSet;
use dioxus::prelude::*;

/// Where the links, images and headings of drawn Markdown lead.
pub(crate) trait Destinations {
    /// Name of the drawn text for its diagrams, such as "this document".
    const PLACE: &'static str;
    /// Element identifier of the heading with this anchor, when links can go to it.
    fn heading(&self, anchor: &str) -> Option<String>;
    /// Address of an image that is already loaded.
    fn image(&self, href: &Href) -> Option<String>;
    /// Draw a resolved link; unknown or unsafe targets stay as text.
    fn link(&self, href: &Href, label: Vec<Element>) -> Element;
}
/// A plan document in the details drawer: links open plans and documents inside the drawer.
pub(super) struct PlanLinks<'a, F> {
    /// The document shown, which a link to an adjacent document changes.
    pub(super) document: Signal<String>,
    /// Anchors of the document's headings.
    pub(super) headings: &'a BTreeSet<String>,
    /// Shows another plan.
    pub(super) open_plan: F,
    /// The plan that owns the document.
    pub(super) plan: &'a Plan,
    /// The loaded files.
    pub(super) workspace: &'a Workspace,
}
impl<F: Fn(String) + Copy + 'static> Destinations for PlanLinks<'_, F> {
    const PLACE: &'static str = "this document";
    fn heading(&self, anchor: &str) -> Option<String> {
        Some(format!("plan-anchor-{anchor}"))
    }
    fn image(&self, href: &Href) -> Option<String> {
        match href {
            | Href::Asset(path) => file(self.workspace, self.plan, path).and_then(|stored| self.workspace.image_src(&stored.path)),
            | _ => None,
        }
    }
    fn link(&self, href: &Href, label: Vec<Element>) -> Element {
        let open_plan = self.open_plan;
        let mut document = self.document;
        match href {
            | Href::Anchor(anchor) if self.headings.contains(anchor) => {
                let id = format!("plan-anchor-{anchor}");
                rsx! { button { r#type: "button", class: "plan-markdown-link", title: "Go to this section", onclick: move |_| script::focus_element(&id), {label.into_iter()} } }
            }
            | Href::Anchor(anchor) => {
                rsx! { span { class: "plan-markdown-missing", title: "No section #{anchor} in this document", {label.into_iter()} } }
            }
            | Href::Asset(path) => {
                let index = self.plan.assets.iter().position(|asset| &asset.path == path).unwrap_or_default();
                rsx! { button { r#type: "button", class: "plan-markdown-link", title: "Go to this asset", onclick: move |_| script::focus_element(&format!("plan-asset-{index}")), {label.into_iter()} } }
            }
            | Href::Document(path) => {
                let path = path.clone();
                rsx! { button { r#type: "button", class: "plan-markdown-link", title: "Open {path}", onclick: move |_| { document.set(path.clone()); script::scroll_details_to_top(); }, {label.into_iter()} } }
            }
            | Href::External(url) => {
                rsx! { a { href: "{url}", target: "_blank", rel: "noopener noreferrer", title: "{url}", {label.into_iter()} " ↗" } }
            }
            | Href::Missing(target) => {
                rsx! { span { class: "plan-markdown-missing", title: "{target} is not in the loaded wiki", {label.into_iter()} } }
            }
            | Href::Plan(id) => {
                let id = id.clone();
                rsx! { button { r#type: "button", class: "plan-markdown-link", title: "Open plan details", onclick: move |_| open_plan(id.clone()), {label.into_iter()} } }
            }
            | Href::Project(path) => rsx! { span { class: "plan-markdown-project", title: "{path} is outside the wiki", {label.into_iter()} } },
            | Href::Unsafe(target) => rsx! { span { class: "plan-markdown-missing", title: "Link blocked: {target}", {label.into_iter()} } },
        }
    }
}
/// Icon button that saves the asset at `path` as a file; disabled while the workspace lacks it.
#[component]
pub(super) fn AssetDownload(path: String, kind: MimeType, stored: Option<SuppliedFile>) -> Element {
    let name = path.rsplit('/').next().unwrap_or(&path).to_owned();
    rsx! {
        button { r#type: "button", class: "editor-icon-action plan-detail-asset-action", "aria-label": "Download {name}", title: "Download", disabled: stored.is_none(),
            onclick: move |_| if let Some(stored) = &stored { script::download_file(&stored.content, &name, &download_type(&kind)); },
            Icon { name: "download" }
        }
    }
}
/// One asset: images and Pikchr diagrams inline, PDFs on request, and other text assets as a code block that shows the start
/// of a long file and copies all of it.
pub(super) fn asset_view(
    kind: &MimeType,
    path: &str,
    stored: Option<&SuppliedFile>,
    image: Option<String>,
    mut shown: Signal<BTreeSet<String>>,
) -> Element {
    let key = path.to_owned();
    let open = shown.read().contains(path);
    let preview = stored
        .map(|stored| stored.content.chars().take(SOURCE_PREVIEW_LIMIT).collect::<String>())
        .unwrap_or_default();
    let clipped = stored.is_some_and(|stored| stored.content.chars().count() > SOURCE_PREVIEW_LIMIT);
    rsx! {
        match (kind, stored) {
            (_, None) => rsx! { p { class: "small muted", "Not loaded in this workspace." } },
            (MimeType::Pdf, Some(stored)) => {
                let url = crate::media::asset_url(&stored.content);
                rsx! {
                div { class: "actions",
                    button { r#type: "button", class: "copy-code", "aria-expanded": open, onclick: move |_| { let mut next = shown(); if !next.remove(&key) { next.insert(key.clone()); } shown.set(next); }, Icon { name: "file" } if open { "Hide PDF" } else { "Show PDF" } }
                }
                if open { object { class: "plan-detail-pdf", data: "{url}", r#type: "application/pdf", "aria-label": "PDF {path}", p { class: "small muted", "This browser cannot show the PDF inline; use its download button." } } }
            }},
            (MimeType::Pikchr, Some(stored)) => rsx! { PikchrDiagram { source: stored.content.to_string(), label: path.to_owned() } },
            (_, Some(stored)) if kind.is_text_asset() => rsx! {
                CodeBlock { text: preview, language: asset_language(kind), copied: stored.content.to_string(), scrollable: true }
                if clipped { p { class: "small muted", "Showing the first {SOURCE_PREVIEW_LIMIT} characters." } }
            },
            (_, Some(_)) => match image {
                Some(src) => rsx! { img { class: "plan-detail-image", src, alt: "{path}", loading: "lazy" } },
                None => rsx! { p { class: "small muted", "No preview for this asset type." } },
            },
        }
    }
}
/// Highlighter language of a text asset; a format without a grammar, such as CSV, is shown plain.
pub(crate) fn asset_language(kind: &MimeType) -> &'static str {
    kind.highlight_language().unwrap_or("plain")
}
/// A diagram in either language presentations draw, with a [`FullScreenButton`] once it is drawn, which opens it alone in
/// the shared [`Slideshow`] as large as the window allows. `place` names where it is, such as "this document".
#[component]
pub(crate) fn Diagram(language: Language, source: String, place: String) -> Element {
    static NEXT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    let trigger = use_hook(|| format!("diagram-expand-{}", NEXT.fetch_add(1, core::sync::atomic::Ordering::Relaxed)));
    let mut shown = use_signal(|| None::<usize>);
    let name = match language {
        | Language::Mermaid => "Mermaid diagram",
        | Language::Pikchr => "Pikchr diagram",
    };
    let label = format!("in {place}");
    let drawing = |source: String, label: String| match language {
        | Language::Mermaid => rsx! { MermaidDiagram { source, label } },
        | Language::Pikchr => rsx! { PikchrDiagram { source, label } },
    };
    rsx! {
        div { class: "diagram-frame",
            {drawing(source.clone(), label.clone())}
            FullScreenButton { id: trigger.clone(), label: "{name} {label}", class: "details-images-expand", onclick: move |_| shown.set(Some(0)) }
        }
        if let Some(start) = shown() {
            Slideshow { id: "diagram-slideshow", label: place, item: "diagram", count: 1, start, shown, return_focus: trigger,
                figure { class: "carousel-slide", "data-slide-index": 0,
                    div { class: "slideshow-stage", div { class: "slideshow-diagram diagram-zoom", {drawing(source, label)} } }
                    figcaption { "{name}" }
                }
            }
        }
    }
}
/// MIME type an asset is saved with; extensions without a registered type, such as `.patch`, are plain text.
pub(crate) fn download_type(kind: &MimeType) -> String {
    match kind {
        | MimeType::Unknown(_) | MimeType::Vendor(_) => MimeType::Text.to_string(),
        | _ => kind.to_string(),
    }
}
/// Text with the formulas between its dollar signs typeset by `assets/complexity-math.js`; until then they show their source.
#[component]
fn Formulas(text: String) -> Element {
    rsx! {
        for run in prose(&text) {
            match run.style {
                | Style::Formula => rsx! { span { class: "complexity-math details-formula", "data-latex": "{run.text}", "data-display": "true", "{run.text}" } },
                | Style::Math => rsx! { span { class: "complexity-math details-math", "data-latex": "{run.text}", "{run.text}" } },
                | _ => rsx! { "{run.text}" },
            }
        }
    }
}
/// Highlighter language for a fenced block's info string: its first word, lowercased and mapped onto a bundled Prism
/// grammar (TypeScript reads as JavaScript), or plain text when absent.
pub(crate) fn fence_language(info: &str) -> String {
    let word = info.split([',', ' ', '{', '\t']).next().unwrap_or_default().trim().to_lowercase();
    match word.as_str() {
        | "" => "text".to_owned(),
        | "console" | "sh" | "shell" | "zsh" => "bash".to_owned(),
        | "js" | "jsx" | "ts" | "tsx" | "typescript" => "javascript".to_owned(),
        | "py" | "python3" => "python".to_owned(),
        | "rs" => "rust".to_owned(),
        | "yml" => "yaml".to_owned(),
        | _ => word,
    }
}
/// A Mermaid diagram, drawn in the browser by `assets/mermaid.js` from `source` in Mermaid's strict security level. The
/// source stays one disclosure away, and is shown open when the diagram cannot be drawn.
#[component]
pub(crate) fn MermaidDiagram(source: String, label: String) -> Element {
    rsx! {
        figure { class: "plan-detail-mermaid", "data-mermaid-state": "pending",
            div { class: "plan-detail-mermaid-canvas", role: "img", "aria-label": "Mermaid diagram {label}" }
            p { class: "plan-detail-mermaid-error small", role: "status", "aria-live": "polite" }
            details { class: "plan-detail-mermaid-source",
                summary { "Diagram source" }
                CodeBlock { text: source, language: "mermaid", label: "Copy diagram source", scrollable: true }
            }
        }
    }
}
/// Prose from a record, with the fenced diagrams and code and the formulas a presentation would show drawn in place, and the
/// rest kept as written. Prose is a paragraph of `class`, or plain text without one.
#[component]
pub(crate) fn Passages(text: String, #[props(default)] class: String) -> Element {
    rsx! {
        for passage in passages(&text) {
            match passage {
                | Passage::Diagram(language, source) => rsx! { Diagram { language, source, place: "this section" } },
                | Passage::Code(info, source) => rsx! { CodeBlock { text: source.trim_end().to_owned(), language: fence_language(&info) } },
                | Passage::Text(text) if class.is_empty() => rsx! { span { Formulas { text } } },
                | Passage::Text(text) => rsx! { p { class: "{class}", Formulas { text } } },
            }
        }
    }
}
/// A Pikchr diagram, drawn in the browser by `assets/pikchr.js` from `source`. The source stays one disclosure away,
/// and is shown open when the diagram cannot be drawn.
#[component]
pub(crate) fn PikchrDiagram(source: String, label: String) -> Element {
    rsx! {
        figure { class: "plan-detail-pikchr", "data-pikchr-state": "pending",
            div { class: "plan-detail-pikchr-canvas", role: "img", "aria-label": "Pikchr diagram {label}" }
            p { class: "plan-detail-pikchr-error small", role: "status", "aria-live": "polite" }
            details { class: "plan-detail-pikchr-source",
                summary { "Diagram source" }
                CodeBlock { text: source, language: "pikchr", label: "Copy diagram source", scrollable: true }
            }
        }
    }
}
/// Draw one Markdown node; raw HTML is only ever shown as text.
pub(crate) fn view<D: Destinations>(node: &Node, destinations: &D) -> Element {
    let children = |nodes: &[Node]| nodes.iter().map(|node| view(node, destinations)).collect::<Vec<_>>().into_iter();
    match node {
        | Node::Break => rsx! { br {} },
        | Node::Code(text) => rsx! { code { "{text}" } },
        | Node::CodeBlock(info, text) => match Language::from_info(info) {
            | Some(language) => rsx! { Diagram { language, source: text.clone(), place: D::PLACE } },
            | None => rsx! { CodeBlock { text: text.clone(), language: fence_language(info) } },
        },
        | Node::Emphasis(nodes) => rsx! { em { {children(nodes)} } },
        | Node::Heading(level, anchor, nodes) => {
            let id = destinations.heading(anchor);
            match level {
                | 1 => rsx! { h3 { id, tabindex: "-1", {children(nodes)} } },
                | 2 => rsx! { h4 { id, tabindex: "-1", {children(nodes)} } },
                | 3 => rsx! { h5 { id, tabindex: "-1", {children(nodes)} } },
                | _ => rsx! { h6 { id, tabindex: "-1", {children(nodes)} } },
            }
        }
        | Node::Html(html) => rsx! { code { class: "plan-markdown-html", title: "Raw HTML is shown as text", "{html}" } },
        | Node::Image(href, alt) => {
            let source = destinations.image(href);
            match (source, href) {
                | (Some(src), _) => rsx! { img { class: "plan-detail-image", src, alt: "{alt}", loading: "lazy" } },
                | (None, Href::External(url)) => {
                    rsx! { a { href: "{url}", target: "_blank", rel: "noopener noreferrer", title: "Remote images are not loaded; opens in a new tab", "{alt} ↗" } }
                }
                | (None, _) => rsx! { span { class: "plan-markdown-missing", title: "Image not found in the loaded wiki", "{alt}" } },
            }
        }
        | Node::Item(nodes) => rsx! { li { {children(nodes)} } },
        | Node::Link(href, nodes) => destinations.link(href, children(nodes).collect()),
        | Node::List(Some(start), nodes) => rsx! { ol { start: "{start}", {children(nodes)} } },
        | Node::List(None, nodes) => rsx! { ul { {children(nodes)} } },
        | Node::Paragraph(nodes) => rsx! { p { {children(nodes)} } },
        | Node::Quote(nodes) => rsx! { blockquote { {children(nodes)} } },
        | Node::Rule => rsx! { hr {} },
        | Node::Strike(nodes) => rsx! { s { {children(nodes)} } },
        | Node::Strong(nodes) => rsx! { strong { {children(nodes)} } },
        | Node::Table(head, rows) => {
            // Narrow panels lay each row of these out as a card; more columns need the change sooner.
            let stack = match head.len() {
                | 0..=2 => None,
                | 3 | 4 => Some("narrow"),
                | _ => Some("wide"),
            };
            rsx! {
                div { class: "plan-markdown-table", tabindex: "0",
                    // A table laid out as cards loses the roles it has by itself, so they are named.
                    table { role: "table", "data-stack": stack,
                        thead { role: "rowgroup", tr { role: "row", for cell in head.iter() { th { role: "columnheader", scope: "col", {children(cell)} } } } }
                        tbody { role: "rowgroup",
                            for row in rows.iter() {
                                tr { role: "row",
                                    for (index, cell) in row.iter().enumerate() {
                                        td { role: "cell", "data-label": head.get(index).map(|name| text(name)).unwrap_or_default(), {children(cell)} }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        | Node::Task(checked) => {
            rsx! { input { r#type: "checkbox", checked: *checked, disabled: true, "aria-label": if *checked { "Done" } else { "Not done" } } }
        }
        | Node::Text(text) => rsx! { "{text}" },
    }
}
