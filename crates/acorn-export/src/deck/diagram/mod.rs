//! Diagram requests, checked drawings and the files they are saved in.
//!
//! A deck never holds diagram source. A projection returns one [`Request`] for each diagram, the host draws it, and
//! [`Request::accept`] checks the drawing before [`Content::finish`](super::Content::finish) places it.
use super::markdown::{fences, Fence};
use super::{Block, Image, ImageData, Run};
use crate::deck::warning;
use crate::util::constants::{DRAWING_MARKER, MAX_CAPTION_CHARACTERS, MAX_DRAWING_BYTES, REFUSED_ELEMENTS};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::util::MimeType;
use acorn_core::Diagnostic;
use acorn_schema::planning::Plan;
use acorn_schema::ImageObject;
use core::iter::once;
use data_encoding::HEXLOWER;
use derive_more::Display;
use jsonc_parser::cst::{CstInputValue, CstRootNode};
use jsonc_parser::ParseOptions;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::Reader;
use sha2::{Digest, Sha256};

/// Scripts that draw diagrams in a browser page, in the order they run: Mermaid, the Pikchr loader and ACORN's drawing step.
///
/// The last one defines `diagramRenderer({ pikchr })`, which takes the bytes of [`PIKCHR_MODULE`] and returns a function
/// that draws one source.
#[cfg(any(feature = "embed", test))]
pub const DRAWING_SCRIPTS: [&str; 3] = [
    include_str!("../../../assets/vendor/mermaid/mermaid.min.js"),
    include_str!("../../../assets/vendor/pikchr/pikchr.js"),
    include_str!("../../../assets/diagram.js"),
];
/// Pikchr as a WebAssembly module.
#[cfg(any(feature = "embed", test))]
pub const PIKCHR_MODULE: &[u8] = include_bytes!("../../../assets/vendor/pikchr/pikchr.wasm");
/// Diagram language.
#[derive(Clone, Copy, Debug, Display, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Language {
    /// Mermaid.
    #[display("mermaid")]
    Mermaid,
    /// Pikchr.
    #[display("pikchr")]
    Pikchr,
}
/// The project or plan that holds a diagram's source and receives its drawing.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Owner {
    /// A plan or Epic, by bucket-relative `.wiki` root and wiki-relative path.
    Plan {
        /// Bucket-relative wiki root.
        root: String,
        /// Wiki-relative entrypoint.
        path: String,
    },
    /// A research activity, by the path of its record.
    Project(String),
}
/// Where a drawing comes from or goes to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SavedFile {
    /// A current saved drawing; nothing is written.
    Current(Drawing),
    /// Draw the diagram and add this file.
    New(String),
    /// Draw the diagram again and replace this out-of-date drawing.
    Stale(String),
}
/// A drawing that passed [`Request::accept`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Drawing {
    hash: String,
    svg: String,
    target: String,
}
/// One diagram to draw.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Request {
    /// Caption and alternative text.
    pub caption: String,
    /// Hash of the source, the renderer version and its settings.
    pub hash: String,
    /// Language of the source.
    pub language: Language,
    /// Project or plan that holds the source.
    pub owner: Owner,
    /// Diagram source.
    pub source: String,
    /// Preferred path of the saved drawing, relative to the bucket.
    pub target: String,
}
/// Named diagrams of one document.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sources(Vec<Request>);
impl Drawing {
    /// Hash the drawing was made from.
    pub fn hash(&self) -> &str {
        &self.hash
    }
    /// Checked SVG, carrying its [`DRAWING_MARKER`].
    pub fn svg(&self) -> &str {
        &self.svg
    }
    /// Path the drawing is saved at.
    pub fn target(&self) -> &str {
        &self.target
    }
}
impl Language {
    /// Diagram language of a fence's info string.
    pub fn from_info(info: &str) -> Option<Self> {
        match info.split([' ', ',', '{']).next().map(str::to_ascii_lowercase).as_deref() {
            | Some("mermaid") => Some(Self::Mermaid),
            | Some("pikchr") => Some(Self::Pikchr),
            | _ => None,
        }
    }
    /// Renderer release and settings; changing either makes every saved drawing out of date.
    pub const fn renderer(self) -> &'static str {
        match self {
            | Self::Mermaid => "mermaid 11.6.0; settings 1",
            | Self::Pikchr => "pikchr 60ea982af992; settings 1",
        }
    }
}
impl Owner {
    /// Folder that receives the owner's drawings, and the prefix of their names.
    ///
    /// Records may share a folder, so every record but `index.json` adds its own name. A double hyphen ends it, which no
    /// heading can contain.
    fn place(&self) -> (String, String) {
        match self {
            | Self::Plan { root, path } => {
                let folder = match path.strip_suffix("/index.md") {
                    | Some(folder) => format!("{root}/{folder}/_assets/diagrams/"),
                    | None => format!("{root}/_assets/diagrams/{}/", path.strip_suffix(".md").unwrap_or(path)),
                };
                (folder, String::new())
            }
            | Self::Project(record) => {
                let (folder, file) = record.rsplit_once('/').unwrap_or(("", record));
                let folder = Some(folder).filter(|folder| !folder.is_empty()).map(|folder| format!("{folder}/"));
                let stem = slug(file.strip_suffix(".json").unwrap_or(file));
                let name = match file {
                    | "index.json" => String::new(),
                    | _ if format!("{stem}.json") == file => format!("{stem}--"),
                    | _ => format!("{stem}-{}--", short_digest(file)),
                };
                (folder.unwrap_or_default(), format!("{}{name}", ImageObject::DRAWING_PREFIX))
            }
        }
    }
    /// Path of a drawing with a given name.
    pub fn target(&self, name: &str) -> String {
        let (folder, prefix) = self.place();
        format!("{folder}{prefix}{name}.svg")
    }
}
impl From<&Plan> for Owner {
    fn from(plan: &Plan) -> Self {
        Self::Plan {
            root: plan.root.clone(),
            path: plan.path.clone(),
        }
    }
}
impl Request {
    /// Check a host's drawing and mark it with the source hash.
    ///
    /// # Errors
    ///
    /// Returns the reason when the SVG is malformed, too large, unsized, or can run or load anything.
    pub fn accept(&self, svg: &str, target: &str) -> Result<Drawing, String> {
        let body = svg.find("<svg").and_then(|start| svg.get(start..)).unwrap_or_default().trim_end();
        let marked = match marker(body).is_some() {
            | true => body.to_string(),
            | false => body.replacen("<svg", &format!("<svg {DRAWING_MARKER}=\"{}\"", self.hash), 1),
        };
        check(&marked).and_then(|()| match marker(&marked) == Some(self.hash.as_str()) {
            | true => {
                let (hash, target) = (self.hash.clone(), target.to_string());
                Ok(Drawing { hash, svg: marked, target })
            }
            | false => Err("the drawing belongs to a different diagram".to_string()),
        })
    }
    /// Slide content: the drawing, or a note that it is missing.
    pub(super) fn block(self, drawings: &[Drawing]) -> Block {
        let found = drawings.iter().find(|drawing| drawing.hash == self.hash);
        match found {
            | Some(drawing) => {
                let image = Image {
                    alt: format!("Diagram: {}", self.caption),
                    caption: Some(self.caption),
                    data: ImageData::Drawing(drawing.svg.clone()),
                };
                Block::Image(image)
            }
            | None => Block::Paragraph(Run::plain(format!("The diagram \u{201c}{}\u{201d} could not be drawn.", self.caption))),
        }
    }
    /// Report entry when no drawing answers this request.
    pub(super) fn failure(&self, drawings: &[Drawing]) -> Option<Diagnostic> {
        let missing = !drawings.iter().any(|drawing| drawing.hash == self.hash);
        let message = format!("The {} diagram \u{201c}{}\u{201d} was not drawn", self.language, self.caption);
        missing.then(|| warning(&self.target, "diagram-not-drawn", self.caption.clone(), message))
    }
    /// The JSON record text with a saved drawing appended to `meta.media`, or none when it is already listed.
    ///
    /// Everything else in the record stays as written, and the drawing goes last so the lead image does not change.
    ///
    /// # Errors
    ///
    /// Returns the reason when the record is not JSON or its media cannot be extended.
    pub fn list_in(&self, record: &str, drawing: &Drawing) -> Result<Option<String>, String> {
        let name = drawing.target.rsplit('/').next().unwrap_or_default().to_string();
        let entry = CstInputValue::Object(vec![
            ("caption".to_string(), CstInputValue::String(self.caption.clone())),
            ("contentUrl".to_string(), CstInputValue::String(name.clone())),
        ]);
        let options = ParseOptions::default();
        let meta = CstRootNode::parse(record, &options)
            .map_err(|error| format!("the record is not valid JSON: {error}"))
            .and_then(|root| {
                let meta = root.object_value().and_then(|object| object.object_value("meta"));
                meta.map(|meta| (root, meta)).ok_or_else(|| "the record has no `meta` object".to_string())
            });
        meta.and_then(|(root, meta)| {
            let media = meta.get("media").or_else(|| meta.get("graphics")).and_then(|property| property.value());
            let listed = media.as_ref().is_some_and(|media| media.to_string().contains(&format!("\"{name}\"")));
            let array = media.as_ref().and_then(|media| media.as_array());
            match (media, array) {
                | _ if listed => Ok(None),
                | (Some(_), Some(array)) => {
                    array.append(entry);
                    Ok(Some(root.to_string()))
                }
                | (Some(_), None) => Err("`meta.media` is not a list".to_string()),
                | (None, _) => {
                    meta.append("media", CstInputValue::Array(vec![entry]));
                    Ok(Some(root.to_string()))
                }
            }
        })
    }
    /// Build a request for a named diagram.
    pub fn new(language: Language, source: &str, caption: &str, name: &str, owner: Owner) -> Self {
        let caption = caption.trim();
        Self {
            caption: caption.chars().take(MAX_CAPTION_CHARACTERS).collect(),
            hash: digest(language, source),
            language,
            target: owner.target(name),
            owner,
            source: source.to_string(),
        }
    }
    /// Decide whether a saved drawing can be reused, replaced or needs another name; `read` returns a file's text.
    ///
    /// Only a file that carries the [`DRAWING_MARKER`] is replaced. Any other file belongs to someone else and is kept.
    pub fn resolve(&self, read: impl Fn(&str) -> Option<String>) -> SavedFile {
        let stem = self.target.strip_suffix(".svg").unwrap_or(&self.target);
        let names = once(self.target.clone()).chain((2_u32..).map(|number| format!("{stem}-{number}.svg")));
        let mut open = names.map(|path| {
            let text = read(&path);
            let found = text.as_deref().map(|text| marker(text).map(ToString::to_string));
            let drawing = text.and_then(|text| self.accept(&text, &path).ok());
            match (found, drawing) {
                | (None, _) => Some(SavedFile::New(path)),
                | (Some(Some(_)), Some(drawing)) => Some(SavedFile::Current(drawing)),
                | (Some(Some(_)), None) => Some(SavedFile::Stale(path)),
                | (Some(None), _) => None,
            }
        });
        open.find_map(|found| found).unwrap_or_else(|| SavedFile::New(self.target.clone()))
    }
}
impl Sources {
    /// Name every diagram of a document from its nearest heading and position; `sections` are headings and bodies.
    pub fn new<'a>(sections: impl IntoIterator<Item = (&'a str, &'a str)>, owner: &Owner) -> Self {
        let found = sections.into_iter().flat_map(|(heading, body)| fences(body, heading));
        let requests = found.fold(Vec::<Request>::new(), |requests, fence| {
            let Fence {
                heading, language, source, ..
            } = fence;
            let slug = slug(&heading);
            let stem = owner.target(&format!("{slug}-"));
            let stem = stem.strip_suffix(".svg").unwrap_or(&stem);
            let known = requests.iter().any(|request| request.language == language && request.source == source);
            let position = requests
                .iter()
                .filter_map(|request| request.target.strip_prefix(stem).and_then(|rest| rest.strip_suffix(".svg")))
                .filter_map(|rest| rest.parse::<usize>().ok())
                .max()
                .unwrap_or_default()
                .saturating_add(1);
            let request = Request::new(language, &source, &heading, &format!("{slug}-{position}"), owner.clone());
            requests.into_iter().chain((!known).then_some(request)).collect()
        });
        Self(requests)
    }
    /// The request for a fence of this document.
    pub fn request(&self, language: Language, source: &str) -> Option<Request> {
        self.0
            .iter()
            .find(|request| request.language == language && request.source == source)
            .cloned()
    }
}
/// Refuse an SVG that is malformed, too large, unsized, or able to run or load anything.
fn check(svg: &str) -> Result<(), String> {
    let mut reader = Reader::from_str(svg);
    let events = core::iter::from_fn(|| match reader.read_event() {
        | Ok(Event::Eof) => None,
        | Ok(event) => Some(Ok(event.into_owned())),
        | Err(error) => Some(Err(format!("the drawing is not valid XML: {error}"))),
    });
    // Comments and references split the text of a style, so it is joined and checked where the element ends.
    let state = (0_usize, None::<String>, false);
    let walked = events.take(MAX_DRAWING_BYTES).try_fold(state, |(depth, style, rooted), event| {
        event.and_then(|event| match (event, style) {
            | (Event::Start(_) | Event::Empty(_), Some(_)) => Err("the drawing has an element inside a style".to_string()),
            | (Event::Start(element), None) => {
                let style = element.local_name().as_ref().eq_ignore_ascii_case(b"style").then(String::new);
                check_element(&element, !rooted).map(|()| (depth.saturating_add(1), style, true))
            }
            | (Event::Empty(element), None) => check_element(&element, !rooted).map(|()| (depth, None, true)),
            | (Event::End(_), style) => check_css(&style.unwrap_or_default()).map(|()| (depth.saturating_sub(1), None, rooted)),
            | (Event::Text(text), Some(style)) => Ok((depth, Some([style.as_str(), &String::from_utf8_lossy(&text)].concat()), rooted)),
            | (Event::CData(text), Some(style)) => Ok((depth, Some([style.as_str(), &String::from_utf8_lossy(&text)].concat()), rooted)),
            | (Event::GeneralRef(reference), Some(style)) => resolve(&reference).map(|text| (depth, Some([style, text].concat()), rooted)),
            | (Event::DocType(_) | Event::PI(_), _) => Err("the drawing has a document type or processing instruction".to_string()),
            | (_, style) => Ok((depth, style, rooted)),
        })
    });
    let oversized = svg.len() > MAX_DRAWING_BYTES;
    match walked {
        | _ if oversized => Err(format!("the drawing is over {MAX_DRAWING_BYTES} bytes")),
        | Ok((0, _, true)) => Ok(()),
        | Ok(_) => Err("the drawing is not a complete SVG".to_string()),
        | Err(message) => Err(message),
    }
}
fn check_attribute(name: &str, value: &str) -> Result<(), String> {
    let local = name.rsplit(':').next().unwrap_or(name);
    let lower = local.to_ascii_lowercase();
    let namespace = name == "xmlns" || name.starts_with("xmlns:");
    let reference = ["action", "from", "href", "src", "to", "values"].contains(&lower.as_str());
    match lower.as_str() {
        | _ if namespace => Ok(()),
        | _ if lower.starts_with("on") => Err(format!("the drawing has an event handler `{name}`")),
        | "href" | "src" if !value.trim().starts_with('#') => Err(format!("the drawing refers to `{value}`")),
        | _ if reference && value.contains(':') => Err(format!("the drawing refers to `{value}`")),
        | _ => check_css(value),
    }
}
/// Refuse styles that can load something; every `url()` must name an element of the same drawing.
fn check_css(text: &str) -> Result<(), String> {
    let lower = text.to_ascii_lowercase();
    let external = lower
        .split("url(")
        .skip(1)
        .any(|rest| !rest.trim_start_matches([' ', '"', '\'', '\t', '\n']).starts_with('#'));
    let refused = external || lower.contains("@import") || lower.contains("image-set(") || lower.contains('\\');
    match refused {
        | true => Err("the drawing's styles refer to something outside it".to_string()),
        | false => Ok(()),
    }
}
fn check_element(element: &BytesStart<'_>, root: bool) -> Result<(), String> {
    let name = String::from_utf8_lossy(element.local_name().as_ref()).to_ascii_lowercase();
    let attributes = element.attributes().map(|attribute| {
        attribute
            .map_err(|error| format!("the drawing has an invalid attribute: {error}"))
            .and_then(|attribute| {
                let key = String::from_utf8_lossy(attribute.key.as_ref()).to_string();
                let value = String::from_utf8_lossy(&attribute.value).to_string();
                let decoded = quick_xml::escape::unescape(&value).map(|value| value.to_string());
                decoded.map_err(|error| error.to_string()).map(|value| (key, value))
            })
    });
    let collected: Result<Vec<(String, String)>, String> = attributes.collect();
    collected.and_then(|attributes| {
        let size = |name: &str| attributes.iter().any(|(key, value)| key == name && is_length(value));
        match (root, name.as_str()) {
            | (true, "svg") if !(size("width") && size("height")) => Err("the drawing has no explicit size".to_string()),
            | (true, "svg") => attributes.iter().try_for_each(|(key, value)| check_attribute(key, value)),
            | (true, _) => Err("the drawing is not an SVG".to_string()),
            | (false, "image") => {
                let mut outside = attributes.iter().filter(|(key, value)| !is_embedded_raster(key, value));
                outside.try_for_each(|(key, value)| check_attribute(key, value))
            }
            | (false, name) if REFUSED_ELEMENTS.contains(&name) => Err(format!("the drawing has a `{name}` element")),
            | (false, _) => attributes.iter().try_for_each(|(key, value)| check_attribute(key, value)),
        }
    })
}
fn digest(language: Language, source: &str) -> String {
    let hash = Sha256::digest(format!("{language}\n{}\n{source}", language.renderer()).as_bytes());
    HEXLOWER.encode(hash.as_slice())
}
/// Whether an attribute holds a PNG, JPEG or WebP image inside the drawing itself, which loads nothing.
fn is_embedded_raster(name: &str, value: &str) -> bool {
    let reference = name.rsplit(':').next() == Some("href");
    let raster = |kind: &str| {
        [MimeType::Jpeg, MimeType::Png, MimeType::Webp]
            .iter()
            .any(|allowed| allowed.to_string() == kind)
    };
    let encoded = value
        .strip_prefix("data:")
        .and_then(|data| data.split_once(";base64,"))
        .filter(|(kind, _)| raster(kind));
    let plain = |data: &str| {
        data.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte) || byte.is_ascii_whitespace())
    };
    reference && encoded.is_some_and(|(_, data)| plain(data))
}
/// Whether an attribute is a size in pixels, the only unit a slide can use as it is.
fn is_length(value: &str) -> bool {
    value.trim_end_matches("px").parse::<f64>().is_ok_and(|value| value > 0.0)
}
/// Source hash recorded in a generated drawing.
fn marker(svg: &str) -> Option<&str> {
    let root = svg
        .find("<svg")
        .and_then(|start| svg.get(start..))
        .and_then(|rest| rest.split('>').next());
    root.and_then(|root| root.split_once(DRAWING_MARKER))
        .and_then(|(_, rest)| rest.strip_prefix("=\""))
        .and_then(|rest| rest.split('"').next())
}
/// Check an authored SVG image, giving it the size of its `viewBox` when it states none in pixels.
pub(super) fn picture(svg: &str) -> Result<String, String> {
    let body = svg.find("<svg").and_then(|start| svg.get(start..)).unwrap_or_default().trim_end();
    let mut reader = Reader::from_str(body);
    let root = match reader.read_event() {
        | Ok(Event::Start(element)) => Some(element.into_owned()),
        | _ => None,
    };
    let attribute = |name: &str| {
        let found = root.as_ref().and_then(|root| root.try_get_attribute(name).ok().flatten());
        found.map(|found| String::from_utf8_lossy(&found.value).to_string())
    };
    let sized = ["width", "height"]
        .into_iter()
        .all(|name| attribute(name).is_some_and(|value| is_length(&value)));
    let view = attribute("viewBox").filter(|_| !sized).unwrap_or_default();
    let apart = |letter: char| letter.is_whitespace() || letter == ',';
    let numbers: Vec<f64> = view.split(apart).filter_map(|part| part.parse().ok()).collect();
    let rest = usize::try_from(reader.buffer_position()).ok().and_then(|end| body.get(end..));
    let picture = match (numbers.as_slice(), &root, rest) {
        | ([_, _, width, height], Some(root), Some(rest)) => resized(root, *width, *height).map(|root| format!("{root}{rest}")),
        | _ => None,
    };
    let picture = picture.unwrap_or_else(|| body.to_string());
    check(&picture).map(|()| picture)
}
/// The start tag with this size in place of its own, or none when an attribute cannot be read.
fn resized(root: &BytesStart<'_>, width: f64, height: f64) -> Option<String> {
    let name = String::from_utf8_lossy(root.name().as_ref()).to_string();
    let attributes: Result<Vec<_>, _> = root.attributes().collect();
    attributes.ok().map(|attributes| {
        let kept = attributes
            .iter()
            .filter(|attribute| !matches!(attribute.key.as_ref(), b"width" | b"height"));
        let kept = kept.map(|attribute| {
            let value = String::from_utf8_lossy(&attribute.value).replace('"', "&quot;");
            format!(" {}=\"{value}\"", String::from_utf8_lossy(attribute.key.as_ref()))
        });
        format!("<{name} width=\"{width}\" height=\"{height}\"{}>", kept.collect::<String>())
    })
}
/// Text of a character or predefined entity reference.
fn resolve(reference: &BytesRef<'_>) -> Result<String, String> {
    let name = String::from_utf8_lossy(reference).to_string();
    let known = match reference.resolve_char_ref() {
        | Ok(Some(letter)) => Some(letter.to_string()),
        | Ok(None) => resolve_predefined_entity(&name).map(ToString::to_string),
        | Err(_) => None,
    };
    known.ok_or_else(|| format!("the drawing's styles have an unknown reference `&{name};`"))
}
/// A few hash characters that keep names apart when [`slug`] makes them the same.
pub(super) fn short_digest(text: &str) -> String {
    HEXLOWER.encode(Sha256::digest(text.as_bytes()).as_slice()).chars().take(8).collect()
}
/// File name part made from a heading.
pub(super) fn slug(heading: &str) -> String {
    let words: Vec<String> = heading
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    let joined: String = words.join("-").chars().take(60).collect();
    let trimmed = joined.trim_end_matches('-');
    if trimmed.is_empty() {
        "diagram".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests;
