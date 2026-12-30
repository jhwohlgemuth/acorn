//! Plan assets as slides of the shared full-screen [`Slideshow`](crate::slideshow::Slideshow), opened from the plan
//! detail Assets list.
use super::file;
use super::render::{asset_language, PikchrDiagram};
use crate::planning::file_format;
use crate::syntax::CodeBlock;
use acorn_core::util::MimeType;
use acorn_schema::planning::{Asset, Plan};
use acorn_web::session::Workspace;
use dioxus::prelude::*;

/// The asset a slideshow shows, with its loaded text or data URL and any image source.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AssetSlide {
    /// Loaded file content: text, or a data URL for binary assets; `None` when the workspace lacks the file.
    content: Option<String>,
    /// Image source for raster and SVG assets.
    image: Option<String>,
    /// Asset format.
    kind: MimeType,
    /// Wiki-relative path.
    path: String,
}
impl AssetSlide {
    /// The slide at `position`: the asset drawn as large as the stage allows, captioned with its format and path.
    pub(crate) fn figure(&self, position: usize) -> Element {
        let format = file_format(&self.path);
        rsx! {
            figure { key: "{self.path}", class: "carousel-slide", "data-slide-index": position,
                div { class: "slideshow-stage", {self.stage()} }
                figcaption {
                    span { class: "format-pill", "data-format": format, "{format.to_uppercase()}" }
                    code { "{self.path}" }
                }
            }
        }
    }
    /// Slide for `asset` of `plan`, reading its content from `workspace`.
    pub(crate) fn new(asset: &Asset, plan: &Plan, workspace: &Workspace) -> Self {
        let stored = file(workspace, plan, &asset.path);
        Self {
            content: stored.map(|stored| stored.content.to_string()),
            image: stored.and_then(|stored| workspace.image_src(&stored.path)),
            kind: asset.kind.clone(),
            path: asset.path.clone(),
        }
    }
    /// The asset drawn as large as the stage allows.
    fn stage(&self) -> Element {
        let path = self.path.clone();
        match (&self.kind, &self.content, &self.image) {
            | (_, None, _) => rsx! { p { class: "slideshow-note", "Not loaded in this workspace." } },
            | (_, Some(_), Some(src)) => rsx! { img { class: "slideshow-image", src: src.clone(), alt: "{path}" } },
            | (MimeType::Pdf, Some(content), None) => rsx! {
                object { class: "slideshow-pdf", data: crate::media::asset_url(content), r#type: "application/pdf", "aria-label": "PDF {path}",
                    p { class: "slideshow-note", "This browser cannot show the PDF inline." }
                }
            },
            | (MimeType::Pikchr, Some(content), None) => {
                rsx! { div { class: "slideshow-diagram", PikchrDiagram { source: content.clone(), label: path } } }
            }
            | (kind, Some(content), None) if kind.is_text_asset() => {
                rsx! { div { class: "slideshow-source", CodeBlock { text: content.clone(), language: asset_language(kind), scrollable: true } } }
            }
            | (_, Some(_), None) => rsx! { p { class: "slideshow-note", "No preview for this asset type." } },
        }
    }
}
