//! Images associated with loaded research activities.
use crate::session::{self, SuppliedFile, Workspace};
use crate::util::constants::media::{CAPTION_LIMIT, RENDER_PREFIX, RENDER_VIEWS};
use acorn_core::util::MimeType;
use acorn_schema::standard::rads::ResearchActivity;
use core::iter::once;
use data_encoding::BASE64;
use dioxus::prelude::*;
use jsonc_parser::cst::{CstInputValue, CstRootNode};
use jsonc_parser::ParseOptions;
use serde::Deserialize;
use serde_json::{json, Value};

/// One staged catalog drone and its renders, as the map's `runtime.json` lists it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct DroneModel {
    /// Catalog ID such as `drone/dji-matrice-350-rtk`.
    pub id: String,
    /// Display name from the catalog.
    pub label: String,
    /// Staged renders, smallest first.
    pub images: Vec<DroneRender>,
}
/// One staged render of a catalog drone.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct DroneRender {
    /// Render view: `front`, `top`, or their thumbnails `small` and `small-top`.
    pub view: String,
    /// Path relative to `runtime.json`, ending `.png.bin` so the release bundler copies the PNG bytes unchanged.
    pub path: String,
    /// Lowercase hex SHA-256 of the PNG bytes.
    pub sha256: String,
    /// Pixel width.
    pub width: u64,
    /// Pixel height.
    pub height: u64,
}
/// The drone renders a project image picker offers, read from the staged model manifest.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DroneRenders {
    /// Drones in manifest (catalog ID) order, each with every view the picker needs.
    pub models: Vec<DroneModel>,
}
/// One carousel image or an explicit missing-image placeholder.
#[derive(Clone, PartialEq)]
pub struct Slide {
    pub(crate) src: String,
    pub(crate) caption: String,
    pub(crate) alt: String,
}
impl DroneModel {
    /// The render for `view`, when staged.
    pub fn image(&self, view: &str) -> Option<&DroneRender> {
        self.images.iter().find(|image| image.view == view)
    }
    /// The small picker image for `view`, when staged.
    pub fn thumbnail(&self, view: &str) -> Option<&DroneRender> {
        self.image(if view == "top" { "small-top" } else { "small" })
    }
    /// File name a chosen render gets beside the record, such as `acorn-render-dji-matrice-350-rtk-front.png`.
    pub fn file_name(&self, view: &str) -> String {
        let name = self.id.rsplit('/').next().unwrap_or(&self.id);
        format!("{RENDER_PREFIX}{name}-{view}.png")
    }
    /// `meta.media` caption for a chosen render: names the model and says it is an illustrative render.
    pub fn caption(&self, view: &str) -> String {
        let caption = format!("Illustrative render of the {}, {view} view", self.label);
        caption.chars().take(CAPTION_LIMIT).collect()
    }
}
impl DroneRender {
    /// Whether the entry is a safe relative `.png.bin` path with a SHA-256 and pixel size.
    fn valid(&self) -> bool {
        let segments = self.path.split('/').all(|segment| {
            !segment.is_empty()
                && segment != ".."
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'.'))
        });
        let hash = self.sha256.len() == 64 && self.sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        segments && hash && self.path.ends_with(".png.bin") && self.width > 0 && self.height > 0
    }
}
impl DroneRenders {
    /// Read the staged manifest; drones missing a [`RENDER_VIEWS`] render or its thumbnail, or with an unsafe path, are left out.
    pub fn from_manifest(manifest: &Value) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Manifest {
            version: u8,
            models: Vec<DroneModel>,
        }
        let parsed = serde_json::from_value::<Manifest>(manifest.clone())
            .ok()
            .filter(|parsed| parsed.version == 1);
        let complete = |model: &DroneModel| {
            let named = crate::geospatial::model_reference(&format!("acorn:{}", model.id));
            let views = RENDER_VIEWS
                .iter()
                .all(|view| model.image(view).is_some() && model.thumbnail(view).is_some());
            named && views && model.images.iter().all(DroneRender::valid)
        };
        let models = parsed.map(|parsed| parsed.models.into_iter().filter(complete).collect());
        match models {
            | Some(models) => Ok(Self { models }),
            | None => Err("The drone render list is malformed.".into()),
        }
    }
    /// Drones in picker order: `own` (the record's aircraft, in its order) lead, the rest keep manifest order.
    pub fn ordered(&self, own: &[String]) -> Vec<&DroneModel> {
        let leading = own.iter().filter_map(|id| self.models.iter().find(|model| model.id == *id));
        leading.chain(self.models.iter().filter(|model| !own.contains(&model.id))).collect()
    }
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
impl SuppliedFile {
    /// `meta.media` of a JSON, JSONC or YAML record, null when it has none; nothing for any other content.
    fn media(&self) -> Option<Value> {
        let record = match MimeType::from(self.path.as_str()) {
            | MimeType::Json | MimeType::Jsonc => {
                let root = CstRootNode::parse(&self.content, &ParseOptions::default()).ok();
                let object = root.and_then(|root| root.object_value());
                object.and_then(|object| object.to_serde_value())
            }
            | MimeType::Yaml => session::document(&self.path, &self.content),
            | _ => None,
        };
        let media = |record: Value| record.pointer("/meta/media").cloned().unwrap_or(Value::Null);
        record.filter(Value::is_object).map(media)
    }
    /// Content of this JSON or JSONC record with the field `name` set to `value` and the rest of its text kept.
    pub fn with_field(&self, name: &str, value: &Value) -> Option<String> {
        let kind = MimeType::from(self.path.as_str());
        let root = matches!(kind, MimeType::Json | MimeType::Jsonc)
            .then(|| CstRootNode::parse(&self.content, &ParseOptions::default()).ok())
            .flatten();
        let object = root.as_ref().and_then(CstRootNode::object_value);
        let is_set = object.map(|object| match object.get(name) {
            | Some(field) => field.set_value(cst_input(value)),
            | None => {
                object.append(name, cst_input(value));
            }
        });
        root.zip(is_set).map(|(root, ())| root.to_string())
    }
    /// Content of this JSON, JSONC or YAML record with `meta.media` replaced and the rest of its text kept.
    fn with_media(&self, media: &[Value]) -> Option<String> {
        match MimeType::from(self.path.as_str()) {
            | MimeType::Json | MimeType::Jsonc => {
                let root = CstRootNode::parse(&self.content, &ParseOptions::default()).ok();
                if let Some(object) = root.as_ref().and_then(CstRootNode::object_value) {
                    let meta = object.object_value_or_set("meta");
                    let media = CstInputValue::Array(media.iter().map(cst_input).collect());
                    match meta.get("media") {
                        | Some(prop) => prop.set_value(media),
                        | None => {
                            meta.append("media", media);
                        }
                    }
                }
                root.map(|root| root.to_string())
            }
            | MimeType::Yaml => {
                let record = session::document(&self.path, &self.content).filter(Value::is_object);
                record.and_then(|record| yaml_with_media(&self.content, record, media))
            }
            | _ => None,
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
    /// Catalog IDs of a validated JSON, JSONC or YAML record's aircraft (its `ACORN model` keywords), such as `drone/dji-matrice-350-rtk`, each once.
    ///
    /// Only records with at least one, the drone projects, offer a project image picker.
    pub fn drone_models(&self, record_path: &str) -> Vec<String> {
        let editable = matches!(MimeType::from(record_path), MimeType::Json | MimeType::Jsonc | MimeType::Yaml);
        self.validations
            .get(record_path)
            .filter(|result| result.get("valid") == Some(&Value::Bool(true)) && editable)
            .and_then(|result| result.pointer("/value/meta/keywords"))
            .map(session::many)
            .unwrap_or_default()
            .into_iter()
            .filter(|subject| subject.get("subjectScheme").and_then(Value::as_str) == Some("ACORN model"))
            .filter_map(|subject| subject.get("valueUri").and_then(Value::as_str))
            .filter(|reference| crate::geospatial::model_reference(reference))
            .filter_map(|reference| reference.strip_prefix("acorn:"))
            .fold(Vec::new(), |mut models, id| {
                if !models.iter().any(|known| known == id) {
                    models.push(id.to_owned());
                }
                models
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
    /// Content of an image a record refers to, as [`Workspace::image_file`] gives it, from the same loaded source.
    pub fn record_image(&self, record_path: &str, reference: &str) -> Option<String> {
        let folder = record_path.rsplit_once('/').map_or("", |(folder, _)| folder);
        self.media_path(folder, reference).and_then(|path| self.image_file(&path))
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
    /// Use catalog renders in `view` as a record's project images: store each drone's PNG data URL beside the record and put
    /// captioned `meta.media` items for them first, in the given order, so Portfolio and the details drawer show them.
    ///
    /// Previously chosen renders are replaced, and each file removed unless another file in the folder still names it. When the record referenced no captioned image, the
    /// folder images it showed are listed after the renders so they stay visible. Only `meta.media` is rewritten; the rest
    /// of the record keeps its formatting. The record's validation is cleared, so validate it again before relying on it.
    pub fn with_drone_renders(&self, record_path: &str, view: &str, renders: &[(DroneModel, String)]) -> Result<Self, String> {
        let folder = record_path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let prefix = if folder.is_empty() { String::new() } else { format!("{folder}/") };
        let names = renders.iter().map(|(model, _)| model.file_name(view)).collect::<Vec<_>>();
        let record = self.files.iter().find(|file| file.path == record_path);
        let missing = renders
            .iter()
            .find(|(model, _)| model.image(view).is_none())
            .map(|(model, _)| &model.label);
        let png = renders.iter().all(|(_, data_url)| data_url.starts_with("data:image/png;base64,"));
        let current = record.and_then(|file| file.media().map(|media| (file, media)));
        match (current, missing, png) {
            | (Some(_), None, _) if renders.is_empty() => Err("Choose at least one drone. Nothing was changed.".into()),
            | (Some((file, current)), None, true) => {
                let existing = session::many(&current);
                let earlier = existing
                    .iter()
                    .filter_map(|item| item.get("contentUrl").and_then(Value::as_str))
                    .filter(|url| {
                        url.starts_with(RENDER_PREFIX) && !names.iter().any(|name| name == url) && !self.names_render(&prefix, url, record_path)
                    })
                    .map(|url| format!("{prefix}{url}"))
                    .collect::<Vec<_>>();
                let kept = existing
                    .into_iter()
                    .filter(|item| {
                        !item
                            .get("contentUrl")
                            .and_then(Value::as_str)
                            .is_some_and(|url| url.starts_with(RENDER_PREFIX))
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                let referenced = kept.iter().any(|item| {
                    item.get("contentUrl")
                        .and_then(Value::as_str)
                        .is_some_and(|url| is_image_reference(item, url))
                });
                let shown = self
                    .files
                    .iter()
                    .filter(|_| !referenced)
                    .filter_map(|file| file.path.strip_prefix(&prefix).filter(|rest| !rest.contains('/')))
                    .filter(|rest| !rest.starts_with(RENDER_PREFIX) && MimeType::from(*rest).is_image())
                    .map(|rest| json!({"caption": rest, "contentUrl": rest}));
                let chosen = renders.iter().filter_map(|(model, _)| {
                    model.image(view).map(|render| {
                        json!({"caption": model.caption(view), "contentUrl": model.file_name(view), "width": render.width, "height": render.height})
                    })
                });
                let media = chosen.chain(kept).chain(shown).collect::<Vec<_>>();
                let content = file.with_media(&media);
                let images = renders.iter().map(|(model, data_url)| SuppliedFile {
                    path: format!("{prefix}{}", model.file_name(view)),
                    content: data_url.as_str().into(),
                });
                let updated = content.map(|content| SuppliedFile {
                    path: record_path.to_owned(),
                    content: content.into(),
                });
                let stored = updated
                    .ok_or_else(|| format!("The images of {record_path} could not be updated. Nothing was changed."))
                    .and_then(|updated| images.chain(once(updated)).try_fold(self.clone(), |next, file| next.with_file(file)));
                stored.map(|next| Self {
                    files: next.files.iter().filter(|file| !earlier.contains(&file.path)).cloned().collect(),
                    ..next
                })
            }
            | (None, _, _) => Err(format!("{record_path} is not a loaded JSON or YAML record. Nothing was changed.")),
            | (_, Some(label), _) => Err(format!("The {view} render of {label} is not staged. Nothing was changed.")),
            | (_, _, false) => Err("A render is not a PNG image. Nothing was changed.".into()),
        }
    }
    /// Whether a loaded text file under `prefix`, other than `except`, mentions the render file `name`.
    fn names_render(&self, prefix: &str, name: &str, except: &str) -> bool {
        self.files
            .iter()
            .filter(|file| file.path != except && file.path.starts_with(prefix) && !MimeType::from(file.path.as_str()).is_media())
            .any(|file| file.content.contains(name))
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
/// Order-preserving CST input for a JSON value, so an edited record keeps its key order.
fn cst_input(value: &Value) -> CstInputValue {
    match value {
        | Value::Null => CstInputValue::Null,
        | Value::Bool(value) => CstInputValue::Bool(*value),
        | Value::Number(value) => CstInputValue::Number(value.to_string()),
        | Value::String(value) => CstInputValue::String(value.clone()),
        | Value::Array(values) => CstInputValue::Array(values.iter().map(cst_input).collect()),
        | Value::Object(values) => CstInputValue::Object(values.iter().map(|(key, value)| (key.clone(), cst_input(value))).collect()),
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
/// `content`, whose value is `record`, with only the lines of its `meta.media` replaced.
///
/// When the lines cannot be replaced without changing anything else, as in flow style, the whole record is written again.
fn yaml_with_media(content: &str, mut record: Value, media: &[Value]) -> Option<String> {
    if let Some(fields) = record.as_object_mut() {
        let earlier = fields.get("meta").and_then(Value::as_object).cloned().unwrap_or_default();
        let listed = once(("media".to_owned(), Value::Array(media.to_vec())));
        fields.insert("meta".into(), earlier.into_iter().chain(listed).collect());
    }
    let lines = content.split_inclusive('\n').collect::<Vec<_>>();
    let indent = |line: &str| line.len().saturating_sub(line.trim_start_matches(' ').len());
    let blank = |line: &str| line.trim().is_empty() || line.trim_start().starts_with('#');
    let meta = lines.iter().position(|line| line.trim_end() == "meta:");
    let start = meta.map_or(lines.len(), |index| index.saturating_add(1));
    let nested = lines.iter().skip(start).find(|line| !blank(line)).map_or(0, |line| indent(line));
    let inside = lines.iter().skip(start).take_while(|line| blank(line) || indent(line) >= nested).count();
    let listed = lines
        .iter()
        .skip(start)
        .take(inside)
        .position(|line| indent(line) == nested && line.trim_start().starts_with("media:"));
    // Items of a list may stand at the same depth as its key.
    let item = |line: &str| indent(line) == nested && line.trim_start().starts_with('-');
    let from = start.saturating_add(listed.unwrap_or_default());
    let old = listed.map_or(0, |_| {
        let rest = lines.iter().skip(from.saturating_add(1));
        rest.take_while(|line| !line.trim().is_empty() && (indent(line) > nested || item(line)))
            .count()
            .saturating_add(1)
    });
    let ending = if content.contains("\r\n") { "\r\n" } else { "\n" };
    let block = serde_norway::to_string(&json!({ "media": media })).ok().map(|block| {
        let pad = " ".repeat(nested);
        block.lines().map(|line| format!("{pad}{line}{ending}")).collect::<String>()
    });
    let spliced = block.filter(|_| nested > 0).map(|block| {
        let before = lines.iter().take(from).copied().collect::<String>();
        let after = lines.iter().skip(from.saturating_add(old)).copied().collect::<String>();
        format!("{before}{block}{after}")
    });
    let exact = |text: &String| serde_norway::from_str::<Value>(text).is_ok_and(|value| value == record);
    spliced.filter(exact).or_else(|| serde_norway::to_string(&record).ok())
}
