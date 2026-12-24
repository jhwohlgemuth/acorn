//! Format-neutral slide decks: typed content, slides and the report of what was left out.
//!
//! A source is projected into a [`Draft`], its diagrams are drawn by the host, a [`Template`] arranges the finished
//! [`Content`] into a [`Deck`], and [`Deck::to_reveal`] writes one HTML file.
pub mod activity;
pub mod diagram;
pub mod markdown;
pub mod planning;
pub mod reveal;
pub mod template;
use crate::util::constants::{MAX_DECK_BYTES, MAX_SLIDES, SAFE_SCHEMES};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::{Diagnostic, Severity};
use core::iter::once;
use derive_more::Display;
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use activity::ActivitySource;
pub use diagram::{Drawing, Language, Owner, Request, SavedFile};
pub use planning::PlanSource;
pub use reveal::{Notes, Presentation, Runtime, RuntimeFiles, Theme};
pub use template::Template;

/// Where a panel sits on its slide.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Area {
    /// Supporting facts, shown apart from the main text.
    #[display("details")]
    Details,
    /// Main reading column.
    #[display("main")]
    Main,
    /// Images.
    #[display("media")]
    Media,
}
/// One piece of slide content; text is always data and never markup.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Block {
    /// Preformatted text.
    Code(String),
    /// Labelled values.
    Facts(Vec<Fact>),
    /// An image or its labelled placeholder.
    Image(Image),
    /// List items in reading order; nesting is given by [`Item::depth`].
    List(Vec<Item>),
    /// A paragraph.
    Paragraph(Vec<Run>),
    /// A quotation.
    Quote(Vec<Run>),
    /// A heading inside a panel.
    Subheading(Vec<Run>),
    /// A table with a header row.
    Table {
        /// Header cells.
        header: Vec<Vec<Run>>,
        /// Body rows.
        rows: Vec<Vec<Vec<Run>>>,
    },
}
/// Why a deck could not be made.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum DeckError {
    /// The deck breaks a rule of the model.
    #[error("The deck is not valid: {0}")]
    Invalid(String),
    /// The rendered deck is over [`MAX_DECK_BYTES`].
    #[error("The presentation is {size} bytes, over the {MAX_DECK_BYTES}-byte limit. Largest images: {images}")]
    TooLarge {
        /// Names and sizes of the largest images.
        images: String,
        /// Rendered size in bytes.
        size: usize,
    },
    /// The RevealJS files are not the pinned release.
    #[error("The RevealJS file {0} is not the pinned release")]
    Runtime(String),
    /// The selection cannot become a presentation.
    #[error("{0}")]
    Source(String),
    /// The slide template is unknown, malformed or does not accept the source.
    #[error("{0}")]
    Template(String),
}
/// Image data, or the reason there is none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImageData {
    /// A checked diagram drawing.
    Drawing(String),
    /// No usable image; the text says why.
    Missing(String),
    /// Checked PNG, JPEG or WebP bytes.
    Raster(Raster),
}
/// Named content a slide template can place.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Key {
    /// Acceptance criteria of a plan.
    #[display("acceptance")]
    Acceptance,
    /// Achievements of a project.
    #[display("achievements")]
    Achievements,
    /// Approach of a project.
    #[display("approach")]
    Approach,
    /// Blocked phases or child plans.
    #[display("blockers")]
    Blockers,
    /// Capabilities of a project.
    #[display("capabilities")]
    Capabilities,
    /// Challenge of a project.
    #[display("challenge")]
    Challenge,
    /// Next phase of every child plan.
    #[display("child-next")]
    ChildNext,
    /// Child plans of an Epic with status and hours.
    #[display("children")]
    Children,
    /// Contact details.
    #[display("contact")]
    Contact,
    /// Titles of the combined sources.
    #[display("contents")]
    Contents,
    /// Coordination notes of an Epic.
    #[display("coordination")]
    Coordination,
    /// Leads, collaborators, programs and publications of a project highlight.
    #[display("credits")]
    Credits,
    /// Diagram files owned by a plan.
    #[display("diagrams")]
    Diagrams,
    /// Status and other facts for a title slide.
    #[display("identity")]
    Identity,
    /// Lead image.
    #[display("image")]
    Image,
    /// Impact of a project.
    #[display("impact")]
    Impact,
    /// Mission of a project.
    #[display("mission")]
    Mission,
    /// Next phase of a plan.
    #[display("next-phase")]
    NextPhase,
    /// Partners and funders.
    #[display("organizations")]
    Organizations,
    /// Outcome of a plan or Epic.
    #[display("outcome")]
    Outcome,
    /// Remaining phases by status.
    #[display("phases")]
    Phases,
    /// Research focus and areas.
    #[display("research")]
    Research,
    /// Risks of a plan.
    #[display("risks")]
    Risks,
    /// Mission and impact together, for one-slide summaries.
    #[display("summary")]
    Summary,
    /// Recent logbook updates.
    #[display("updates")]
    Updates,
}
/// Arrangement of panels on a slide.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    /// Closing slide.
    #[display("closing")]
    Closing,
    /// Labelled values.
    #[display("facts")]
    Facts,
    /// One dense slide: stacked sections beside an image and a credits panel, over a footer band.
    #[display("highlight")]
    Highlight,
    /// Text beside an image.
    #[display("image-text")]
    ImageText,
    /// A list.
    #[display("list")]
    List,
    /// Start of a section.
    #[display("section")]
    Section,
    /// One statement in large type.
    #[display("statement")]
    Statement,
    /// A table.
    #[display("table")]
    Table,
    /// Opening slide.
    #[display("title")]
    Title,
    /// Two columns of text.
    #[display("two-columns")]
    TwoColumns,
}
/// Projected content before its diagrams are drawn.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Part {
    /// Content ready for a slide.
    Block(Block),
    /// A diagram the host must draw first.
    Diagram(Request),
}
/// What a deck is made from.
#[derive(Clone, Copy, Debug, Deserialize, Display, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceKind {
    /// An Epic and its child plans.
    #[display("epic")]
    Epic,
    /// One plan.
    #[display("plan")]
    Plan,
    /// One research activity.
    #[display("project")]
    Project,
    /// Several research activities.
    #[display("projects")]
    Projects,
}
/// Text emphasis.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Style {
    /// Inline code.
    Code,
    /// Emphasized text.
    Emphasis,
    /// Unstyled text.
    #[default]
    Plain,
    /// Struck-through text.
    Strike,
    /// Strong text.
    Strong,
}
/// Typed content ready for a [`Template`]; `P` is [`Part`] until the diagrams are drawn.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Content<P = Block> {
    /// What the content came from.
    pub kind: SourceKind,
    /// Labels shown on every slide, such as `DRAFT`.
    pub labels: Vec<String>,
    /// Separate groups, one for each combined project or summarized child plan.
    pub members: Vec<Group<P>>,
    /// The source itself, or the collection of several.
    pub overview: Group<P>,
    /// What was left out so far, and why.
    pub report: Vec<Diagnostic>,
}
/// Ordered slides of one presentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Deck {
    /// Labels shown on every slide.
    pub labels: Vec<String>,
    /// Language of the deck text, as a BCP 47 tag.
    pub language: String,
    /// What was left out and why, plus warnings.
    pub report: Vec<Diagnostic>,
    /// Slides in order.
    pub slides: Vec<Slide>,
    /// Theme the slide template prefers.
    pub theme: Theme,
    /// Deck title.
    pub title: String,
}
/// A labelled value.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fact {
    /// Label.
    pub label: String,
    /// Value.
    pub value: Vec<Run>,
}
/// Text at both ends of a slide's footer band.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Footer {
    /// Text at the end of the band.
    #[serde(default)]
    pub end: String,
    /// Text at the start of the band.
    #[serde(default)]
    pub start: String,
}
/// Content of one project, plan or Epic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Group<P = Block> {
    /// Text for the speaker, authored with the source.
    pub notes: Vec<String>,
    /// Where the source came from, such as a path; shown only in speaker notes.
    pub origin: String,
    /// Content by key, in source order.
    pub sections: Vec<Section<P>>,
    /// Second line of the title.
    pub subtitle: Option<String>,
    /// Title.
    pub title: String,
}
/// A link destination that is safe to follow from a slide.
#[derive(Clone, Debug, Display, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[display("{_0}")]
pub struct Href(String);
/// An image with the text that replaces it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Image {
    /// Alternative text.
    pub alt: String,
    /// Visible caption.
    pub caption: Option<String>,
    /// Image data.
    pub data: ImageData,
}
/// One list item.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Item {
    /// Nesting level, from zero.
    pub depth: u8,
    /// Number of an ordered item; none for a bullet.
    pub number: Option<u64>,
    /// Item text.
    pub text: Vec<Run>,
}
/// A titled region of a slide.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Panel {
    /// Where the panel sits.
    pub area: Area,
    /// Panel content.
    pub blocks: Vec<Block>,
    /// Heading, when the slide title does not already say it.
    pub heading: Option<String>,
}
/// Choices that change what a source is projected into.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ProjectionOptions {
    /// Summarize each child plan of an Epic.
    pub children: Detail,
    /// Include recent logbook updates of a project.
    pub updates: Detail,
}
/// Checked raster image bytes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Raster {
    bytes: Vec<u8>,
    media_type: &'static str,
}
/// Text with one style and an optional link.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Run {
    /// Link destination.
    pub href: Option<Href>,
    /// Emphasis.
    pub style: Style,
    /// Text.
    pub text: String,
}
/// Content for one [`Key`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Section<P = Block> {
    /// Heading.
    pub heading: String,
    /// Which content this is.
    pub key: Key,
    /// Content in order.
    pub parts: Vec<P>,
}
/// One slide.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Slide {
    /// Footer band text.
    pub footer: Option<Footer>,
    /// Arrangement.
    pub layout: Layout,
    /// Text for the speaker.
    pub notes: Vec<String>,
    /// Regions in reading order.
    pub panels: Vec<Panel>,
    /// Second line of the title.
    pub subtitle: Option<String>,
    /// Title; the slide's only level-two heading.
    pub title: String,
}
/// Whether optional content is projected.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Detail {
    /// Leave the content out and say so in the report.
    #[default]
    Omit,
    /// Include the content.
    Include,
}
/// Projected content whose diagrams still have to be drawn.
pub type Draft = Content<Part>;
impl Block {
    /// Every run of text in the block, in reading order.
    pub fn runs(&self) -> Vec<&Run> {
        match self {
            | Self::Code(_) | Self::Image(_) => Vec::new(),
            | Self::Facts(facts) => facts.iter().flat_map(|fact| &fact.value).collect(),
            | Self::List(items) => items.iter().flat_map(|item| &item.text).collect(),
            | Self::Paragraph(runs) | Self::Quote(runs) | Self::Subheading(runs) => runs.iter().collect(),
            | Self::Table { header, rows } => header.iter().chain(rows.iter().flatten()).flatten().collect(),
        }
    }
    /// Plain text of the block, with labels, alternative text and captions.
    pub fn text(&self) -> String {
        match self {
            | Self::Code(text) => text.clone(),
            | Self::Facts(facts) => {
                let lines: Vec<String> = facts.iter().map(|fact| format!("{}: {}", fact.label, Run::text(&fact.value))).collect();
                lines.join("\n")
            }
            | Self::Image(image) => image.caption.clone().unwrap_or_else(|| image.alt.clone()),
            | Self::List(items) => items.iter().map(|item| Run::text(&item.text)).collect::<Vec<_>>().join("\n"),
            | Self::Paragraph(runs) | Self::Quote(runs) | Self::Subheading(runs) => Run::text(runs),
            | Self::Table { header, rows } => {
                let line = |cells: &Vec<Vec<Run>>| cells.iter().map(|cell| Run::text(cell)).collect::<Vec<_>>().join(" | ");
                once(header).chain(rows).map(line).collect::<Vec<_>>().join("\n")
            }
        }
    }
}
impl Content<Part> {
    /// Put finished drawings in place of their requests; a diagram without one becomes a labelled note and a warning.
    pub fn finish(self, drawings: &[Drawing]) -> Content {
        let undrawn = self
            .requests()
            .into_iter()
            .filter_map(|request| request.failure(drawings))
            .collect::<Vec<_>>();
        let finish = |group: Group<Part>| Group {
            notes: group.notes,
            origin: group.origin,
            sections: group.sections.into_iter().map(|section| section.finish(drawings)).collect(),
            subtitle: group.subtitle,
            title: group.title,
        };
        Content {
            kind: self.kind,
            labels: self.labels,
            members: self.members.into_iter().map(finish).collect(),
            overview: finish(self.overview),
            report: self.report.into_iter().chain(undrawn).collect(),
        }
    }
    /// Diagrams the host must draw, once each, in reading order.
    pub fn requests(&self) -> Vec<&Request> {
        once(&self.overview)
            .chain(&self.members)
            .flat_map(|group| &group.sections)
            .flat_map(|section| &section.parts)
            .filter_map(|part| match part {
                | Part::Diagram(request) => Some(request),
                | Part::Block(_) => None,
            })
            .fold(Vec::new(), |found: Vec<&Request>, request| {
                let repeated = found
                    .iter()
                    .any(|earlier| earlier.target == request.target && earlier.hash == request.hash);
                found.into_iter().chain((!repeated).then_some(request)).collect()
            })
    }
}
impl Deck {
    /// Check the rules every renderer relies on.
    pub fn validate(&self) -> Result<(), DeckError> {
        let untitled = self.slides.iter().position(|slide| slide.title.trim().is_empty());
        let unlabelled = self.images().any(|image| image.alt.trim().is_empty());
        let problem = match (self.slides.len(), untitled) {
            | (0, _) => Some("it has no slides".to_string()),
            | (count, _) if count > MAX_SLIDES => Some(format!("it has {count} slides, over the limit of {MAX_SLIDES}")),
            | (_, Some(index)) => Some(format!("slide {} has no title", index.saturating_add(1))),
            | _ if self.title.trim().is_empty() => Some("it has no title".to_string()),
            | _ if unlabelled => Some("an image has no alternative text".to_string()),
            | _ => None,
        };
        problem.map_or(Ok(()), |message| Err(DeckError::Invalid(message)))
    }
    /// Images in slide order.
    pub fn images(&self) -> impl Iterator<Item = &Image> {
        let blocks = self.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
        blocks.filter_map(|block| match block {
            | Block::Image(image) => Some(image),
            | _ => None,
        })
    }
}
impl Fact {
    /// Label a plain value.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: Run::plain(value),
        }
    }
}
impl<P> Group<P> {
    /// Content for a key, when the source has any.
    pub fn section(&self, key: Key) -> Option<&Section<P>> {
        self.sections.iter().find(|section| section.key == key)
    }
}
impl Href {
    /// Destination text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Accept an absolute `http`, `https` or `mailto` address without whitespace or control characters.
    /// ### Example
    /// ```rust
    /// use acorn_export::deck::Href;
    ///
    /// assert!(Href::parse("https://acorn.ornl.gov").is_some());
    /// assert!(Href::parse("javascript:alert(1)").is_none());
    /// ```
    pub fn parse(value: &str) -> Option<Self> {
        let trimmed = value.trim();
        let clean = !trimmed.chars().any(|letter| letter.is_whitespace() || letter.is_control());
        trimmed
            .split_once(':')
            .filter(|(scheme, rest)| clean && !rest.is_empty() && SAFE_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()))
            .map(|_| Self(trimmed.to_string()))
    }
}
impl Image {
    /// Size of the image data in bytes.
    pub fn size(&self) -> usize {
        match &self.data {
            | ImageData::Drawing(svg) => svg.len(),
            | ImageData::Missing(_) => 0,
            | ImageData::Raster(raster) => raster.bytes.len(),
        }
    }
}
impl Item {
    /// A top-level bullet with plain text.
    pub fn bullet(text: impl Into<String>) -> Self {
        Self {
            text: Run::plain(text),
            ..Self::default()
        }
    }
}
impl From<Block> for Part {
    fn from(value: Block) -> Self {
        Self::Block(value)
    }
}
impl Raster {
    /// Image bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    /// Media type found in the bytes.
    pub fn media_type(&self) -> &'static str {
        self.media_type
    }
    /// Accept PNG, JPEG or WebP bytes, by signature and never by name.
    pub fn new(bytes: Vec<u8>) -> Option<Self> {
        let webp = bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice());
        let media_type = match &bytes {
            | _ if bytes.starts_with(b"\x89PNG\r\n\x1a\n") => Some("image/png"),
            | _ if bytes.starts_with(b"\xff\xd8\xff") => Some("image/jpeg"),
            | _ if webp => Some("image/webp"),
            | _ => None,
        };
        media_type.map(|media_type| Self { bytes, media_type })
    }
}
impl Run {
    /// One unstyled run, or none for blank text.
    pub fn plain(text: impl Into<String>) -> Vec<Self> {
        let text: String = text.into();
        let run = Self { text, ..Self::default() };
        Some(run).filter(|run| !run.text.trim().is_empty()).into_iter().collect()
    }
    /// Joined text of several runs.
    pub fn text(runs: &[Self]) -> String {
        runs.iter().map(|run| run.text.as_str()).collect()
    }
}
impl Section<Part> {
    fn finish(self, drawings: &[Drawing]) -> Section {
        let parts = self.parts.into_iter().map(|part| match part {
            | Part::Block(block) => block,
            | Part::Diagram(request) => request.block(drawings),
        });
        Section {
            heading: self.heading,
            key: self.key,
            parts: parts.collect(),
        }
    }
    /// Content under a heading, or nothing when there are no parts.
    pub(crate) fn new(key: Key, heading: impl Into<String>, parts: Vec<Part>) -> Option<Self> {
        let section = Self {
            heading: heading.into(),
            key,
            parts,
        };
        Some(section).filter(|section| !section.parts.is_empty())
    }
}
/// A report entry for content that is not on any slide.
pub(crate) fn omitted(source: &str, field: impl Into<String>, reason: impl Into<String>) -> Diagnostic {
    Diagnostic::init()
        .code("omitted")
        .message(reason)
        .path(field)
        .severity(Severity::Info)
        .source(source)
        .build()
}
/// A report entry for something the person should look at before presenting.
pub(crate) fn warning(source: &str, code: &str, field: impl Into<String>, message: impl Into<String>) -> Diagnostic {
    Diagnostic::init()
        .code(code)
        .message(message)
        .path(field)
        .severity(Severity::Warning)
        .source(source)
        .build()
}

#[cfg(test)]
mod tests;
