//! Full-screen carousel of a plan's assets over a dimmed backdrop, opened from the plan detail Assets list. It reuses
//! the project image [`Carousel`] so swipes, buttons and the count behave the same.
use super::file;
use super::render::PikchrDiagram;
use crate::media::Carousel;
use crate::planning::file_format;
use crate::script;
use crate::ui::Icon;
use acorn_core::util::MimeType;
use acorn_schema::planning::{Asset, Plan};
use acorn_web::session::Workspace;
use dioxus::prelude::*;

/// Element ID of the slideshow overlay, focused when it opens so keyboard controls work at once.
const OVERLAY_ID: &str = "asset-slideshow";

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
            | (_, None, _) => rsx! { p { class: "asset-slideshow-note", "Not loaded in this workspace." } },
            | (_, Some(_), Some(src)) => rsx! { img { class: "asset-slideshow-image", src: src.clone(), alt: "{path}" } },
            | (MimeType::Pdf, Some(content), None) => rsx! {
                object { class: "asset-slideshow-pdf", data: crate::media::asset_url(content), r#type: "application/pdf", "aria-label": "PDF {path}",
                    p { class: "asset-slideshow-note", "This browser cannot show the PDF inline." }
                }
            },
            | (MimeType::Pikchr, Some(content), None) => {
                rsx! { div { class: "asset-slideshow-diagram", PikchrDiagram { source: content.clone(), label: path } } }
            }
            | (kind, Some(content), None) if kind.is_text_asset() => {
                rsx! { pre { class: "asset-slideshow-source", tabindex: "0", code { "{content}" } } }
            }
            | (_, Some(_), None) => rsx! { p { class: "asset-slideshow-note", "No preview for this asset type." } },
        }
    }
}

/// Full-screen overlay holding every asset of `label`'s plan in the shared project [`Carousel`], opened at `start`.
/// Swipes, the carousel buttons and the arrow keys move between assets; Escape, the close button or a backdrop click
/// set `index` to `None` and refocus the asset's card.
#[component]
pub(crate) fn AssetSlideshow(slides: Vec<AssetSlide>, label: String, start: usize, index: Signal<Option<usize>>) -> Element {
    let mut index = index;
    let count = slides.len();
    let mut close = move || {
        index.set(None);
        script::focus_element(&format!("plan-asset-{start}"));
    };
    use_effect(move || {
        script::show_carousel_slide(OVERLAY_ID, start);
        script::focus_element(OVERLAY_ID);
    });
    rsx! {
        div { id: OVERLAY_ID, class: "asset-slideshow", role: "dialog", "aria-modal": "true", "aria-label": "Assets of {label}", tabindex: "-1", "data-carousel-keys": "true",
            // `carousel.js` handles the arrow keys through `data-carousel-keys`.
            onkeydown: move |event| {
                let escape = event.key() == Key::Escape;
                if escape { event.prevent_default(); event.stop_propagation(); close(); }
            },
            div { class: "asset-slideshow-backdrop", "aria-hidden": "true", onclick: move |_| close() }
            button { r#type: "button", class: "asset-slideshow-close", "aria-label": "Close assets", title: "Close (Esc)", onclick: move |_| close(), Icon { name: "x" } }
            Carousel { label: label.clone(), count, item: "asset", class: "asset-carousel",
                for (position, slide) in slides.iter().enumerate() {
                    figure { key: "{slide.path}", class: "carousel-slide", "data-slide-index": position,
                        div { class: "asset-slideshow-stage", {slide.stage()} }
                        figcaption {
                            span { class: "format-pill", "data-format": file_format(&slide.path), "{file_format(&slide.path).to_uppercase()}" }
                            code { "{slide.path}" }
                        }
                    }
                }
            }
        }
    }
}
