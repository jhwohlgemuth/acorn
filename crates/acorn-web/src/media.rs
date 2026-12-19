//! Images associated with loaded research activities.
use crate::session::{self, Workspace};
use acorn_core::util::MimeType;
use acorn_schema::standard::rads::ResearchActivity;
use data_encoding::BASE64;
use dioxus::prelude::*;
use serde_json::Value;

/// One carousel image or an explicit missing-image placeholder.
#[derive(Clone, PartialEq)]
pub struct Slide {
    pub(crate) src: String,
    pub(crate) caption: String,
    pub(crate) alt: String,
}
impl Slide {
    /// Alternative text for the slide image.
    pub fn alt(&self) -> &str {
        &self.alt
    }
    /// Caption displayed with the slide image.
    pub fn caption(&self) -> &str {
        &self.caption
    }
    /// Whether the slide shows the placeholder image instead of a real one.
    pub fn is_placeholder(&self) -> bool {
        self.src == asset!("/assets/project-placeholder.svg").to_string()
    }
    /// URL or data URL used to display the slide image.
    pub fn src(&self) -> &str {
        &self.src
    }
    /// Build the single fallback slide or a slide for an explicit missing reference.
    pub fn placeholder(caption: &str) -> Self {
        Self {
            src: asset!("/assets/project-placeholder.svg").to_string(),
            alt: format!("Image unavailable: {caption}"),
            caption: caption.to_owned(),
        }
    }
}
impl Workspace {
    fn activity_slides(&self, record_path: &str, value: &Value) -> Vec<Slide> {
        let folder = record_path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let media = value.pointer("/meta/media").map(session::many).unwrap_or_default();
        let referenced = media
            .into_iter()
            .filter_map(|item| {
                item.get("contentUrl")
                    .and_then(Value::as_str)
                    .filter(|url| is_image_reference(item, url))
                    .map(|url| (url, item))
            })
            .map(|(url, item)| {
                let caption = item.get("caption").and_then(Value::as_str).unwrap_or(url);
                self.media_path(folder, url).and_then(|path| self.image_src(&path)).map_or_else(
                    || Slide::placeholder(caption),
                    |src| Slide {
                        src,
                        alt: caption.to_owned(),
                        caption: caption.to_owned(),
                    },
                )
            })
            .collect::<Vec<_>>();
        if referenced.is_empty() {
            let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
            self.files
                .iter()
                .filter(|file| file.path.strip_prefix(&prefix).is_some_and(|suffix| !suffix.contains('/')))
                .filter_map(|file| {
                    self.image_src(&file.path).map(|src| Slide {
                        src,
                        caption: file.path.rsplit('/').next().unwrap_or(&file.path).to_owned(),
                        alt: format!("Illustration for {record_path}"),
                    })
                })
                .collect()
        } else {
            referenced
        }
    }
    /// Resolve a document's authored image from the same loaded source, without fetching it.
    pub fn document_image(&self, record_path: &str, value: &Value) -> Result<Option<(String, String)>, String> {
        serde_json::from_value::<ResearchActivity>(value.clone())
            .map_err(|_| "Validate the selected research activity before including document images".to_string())
            .and_then(|activity| {
                activity
                    .authored_image_url()
                    .map(|reference| {
                        let folder = record_path.rsplit_once('/').map_or("", |(folder, _)| folder);
                        self.media_path(folder, &reference)
                            .filter(|path| matches!(MimeType::from(path.as_str()), MimeType::Jpeg | MimeType::Png | MimeType::Webp))
                            .and_then(|path| self.image_file(&path))
                            .map(|data| (reference, data))
                            .ok_or_else(|| {
                                format!(
                                    "Load the authored PNG, JPEG or WebP image for {record_path} from the same source before preparing this document"
                                )
                            })
                    })
                    .transpose()
            })
    }
    /// Content of a loaded raster image (an asset reference or data URL), or a data URL for an SVG image.
    ///
    /// Use [`Workspace::image_src`] to display it; this form is what crosses export and snapshot boundaries.
    pub fn image_file(&self, path: &str) -> Option<String> {
        self.files.iter().find(|file| file.path == path).and_then(|file| {
            let mime = MimeType::from(path);
            if mime.is_raster_image() {
                Some(file.content.to_string())
            } else if mime.is_svg() {
                Some(format!("data:{mime};base64,{}", BASE64.encode(file.content.as_bytes())))
            } else {
                None
            }
        })
    }
    /// Displayable URL for a loaded raster or SVG image: an object URL for an asset reference, else a data URL.
    pub fn image_src(&self, path: &str) -> Option<String> {
        self.image_file(path).map(|content| asset_url(&content))
    }
    fn media_path(&self, folder: &str, url: &str) -> Option<String> {
        let reference = url.split(['?', '#']).next().unwrap_or(url);
        if reference.starts_with("https://") || reference.starts_with("http://") {
            let owner_path = format!("{folder}/index.json");
            let owner = self.source_for(&owner_path).map(|(source, _)| source);
            self.files
                .iter()
                .find(|file| {
                    let candidate = self.source_for(&file.path);
                    let relative = candidate.map_or(file.path.as_str(), |(_, path)| path);
                    candidate.map(|(source, _)| source) == owner
                        && reference.ends_with(&format!("/{relative}"))
                        && MimeType::from(file.path.as_str()).is_image()
                })
                .map(|file| file.path.clone())
        } else {
            let path = if folder.is_empty() {
                reference.to_owned()
            } else {
                format!("{folder}/{reference}")
            };
            (!reference.starts_with('/') && !reference.contains("..") && session::valid_path(&path)).then_some(path)
        }
    }
    /// Aggregate project images, retaining explicit missing references and one empty fallback.
    pub fn project_slides(&self, paths: &[String]) -> Vec<Slide> {
        let images = paths
            .iter()
            .flat_map(|path| {
                self.validations
                    .get(path)
                    .and_then(|result| result.get("value"))
                    .map(|value| self.activity_slides(path, value))
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>();
        if images.is_empty() {
            vec![Slide::placeholder("No image available")]
        } else {
            images
        }
    }
    /// Carousel slides for a validated activity, including one fallback if no images exist.
    pub fn slides(&self, record_path: &str, value: &Value) -> Vec<Slide> {
        let images = self.activity_slides(record_path, value);
        if images.is_empty() {
            vec![Slide::placeholder("No image available")]
        } else {
            images
        }
    }
}
/// Browser URL for file content: an object URL for an asset reference ([`ASSET_PREFIX`](crate::util::constants::session::ASSET_PREFIX)), else the content.
///
/// Outside a browser, or when the asset registry no longer holds the bytes, the content is returned unchanged.
pub fn asset_url(content: &str) -> String {
    registered_url(content).unwrap_or_else(|| content.to_owned())
}
/// Accessible carousel frame shared by project images, plan assets and the full-screen slideshow: a swipeable,
/// scroll-snapping track of `children` (each a `figure.carousel-slide`), previous and next buttons and a `1 / count`
/// status that `carousel.js` keeps in step with the track. `item` names one slide in the labels, such as `image` or
/// `asset`; `class` adds to `image-carousel`.
#[component]
pub fn Carousel(label: String, count: usize, item: &'static str, #[props(default)] class: String, children: Element) -> Element {
    let items = plural_title(item);
    rsx! {
        div { class: "image-carousel {class}", "data-carousel": "true", role: "region", "aria-roledescription": "carousel", "aria-label": "{items} for {label}",
            div { class: "carousel-track", {children} }
            if count > 1 { div { class: "carousel-controls",
                button { r#type: "button", "data-carousel-action": "previous", "aria-label": "Previous {item} for {label}", disabled: true,
                    svg { view_box: "0 0 24 24", "aria-hidden": "true", path { d: "m15 18-6-6 6-6" } }
                }
                span { class: "carousel-count", role: "status", "aria-live": "polite", "1 / {count}" }
                button { r#type: "button", "data-carousel-action": "next", "aria-label": "Next {item} for {label}",
                    svg { view_box: "0 0 24 24", "aria-hidden": "true", path { d: "m9 18 6-6-6-6" } }
                }
            } }
        }
    }
}
/// Accessible image carousel for a project or activity.
#[component]
pub fn ImageCarousel(slides: Vec<Slide>, label: String) -> Element {
    rsx! {
        Carousel { label, count: slides.len(), item: "image",
            for (index, slide) in slides.iter().enumerate() {
                figure { class: "carousel-slide", "data-slide-index": index,
                    img { class: "catalog-image", src: "{slide.src}", alt: "{slide.alt}", loading: "lazy" }
                    figcaption { "{slide.caption}" }
                }
            }
        }
    }
}
fn is_image_reference(item: &Value, url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    item.get("caption").and_then(Value::as_str).is_some() && MimeType::from(path).is_image()
}
/// Capitalized plural of a slide noun for labels, such as `Images` for `image`.
pub fn plural_title(item: &str) -> String {
    let mut letters = item.chars();
    letters
        .next()
        .map(|first| format!("{}{}s", first.to_uppercase(), letters.as_str()))
        .unwrap_or_default()
}
/// Object URL the browser's asset registry gives for an asset reference it holds.
#[cfg(target_arch = "wasm32")]
fn registered_url(content: &str) -> Option<String> {
    use crate::util::constants::session::ASSET_PREFIX;
    use wasm_bindgen::JsCast;
    content
        .starts_with(ASSET_PREFIX)
        .then(|| js_sys::Reflect::get(&js_sys::global(), &"acornAssets".into()).ok())
        .flatten()
        .and_then(|assets| {
            js_sys::Reflect::get(&assets, &"url".into())
                .ok()
                .and_then(|url| url.dyn_into::<js_sys::Function>().ok())
                .and_then(|url| url.call1(&assets, &content.into()).ok())
        })
        .and_then(|url| url.as_string())
        .filter(|url| !url.is_empty())
}
/// No asset registry exists outside a browser.
#[cfg(not(target_arch = "wasm32"))]
fn registered_url(_content: &str) -> Option<String> {
    None
}
