//! One self-contained RevealJS HTML file.
//!
//! Every value from a source passes through the private writer, which escapes text and attributes. Only constants of
//! this crate and the pinned RevealJS files are written as they are.
use super::template::TitleSize;
use super::{omitted, warning, Area, Block, Deck, DeckError, Fact, Image, ImageData, Item, Layout, Panel, Run, Slide, Style};
use crate::util::constants::{
    BASE_THEME_CSS, BRAND, BRAND_NAMED, DOE_LOGO, MAX_DECK_BYTES, ORNL_GREEN, ORNL_LEAF, ORNL_LEAF_FILL, ORNL_LOGO, REVEAL_VERSION, SPEAKER_WINDOW,
    START_SCRIPT, START_SCRIPT_WITH_NOTES,
};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::Diagnostic;
use core::cmp::Reverse;
use core::iter::once;
use data_encoding::{BASE64, HEXLOWER};
use derive_more::Display;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use strum::{EnumIter, IntoEnumIterator};

/// Whether speaker notes are written.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Notes {
    /// Write speaker notes; anyone with the file can read them.
    #[default]
    Include,
    /// Leave out speaker notes, source paths and the speaker view.
    Omit,
}
/// Colours of a deck, apart from its slide template, in picker order.
#[derive(Clone, Copy, Debug, Default, Deserialize, Display, EnumIter, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub enum Theme {
    /// Dark green and slate.
    #[default]
    #[display("acorn-dark")]
    #[serde(rename = "acorn-dark")]
    Dark,
    /// White with dark green.
    #[display("acorn-light")]
    #[serde(rename = "acorn-light")]
    Light,
    /// Oak Ridge National Laboratory colours and logo.
    #[display("ornl")]
    #[serde(rename = "ornl")]
    Ornl,
    /// U.S. Web Design System colours.
    #[display("uswds")]
    #[serde(rename = "uswds")]
    Uswds,
}
/// A rendered presentation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Presentation {
    /// The HTML file.
    pub html: String,
    /// What was left out and why, plus warnings.
    pub report: Vec<Diagnostic>,
}
/// The pinned RevealJS files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Runtime<'a> {
    license: &'a str,
    notes: &'a str,
    reset: &'a str,
    script: &'a str,
    style: &'a str,
}
/// RevealJS files as a host supplies them, before their hashes are checked.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeFiles<'a> {
    /// `LICENSE`.
    pub license: &'a str,
    /// `notes.js`.
    pub notes: &'a str,
    /// `reset.css`.
    pub reset: &'a str,
    /// `reveal.js`.
    pub script: &'a str,
    /// `reveal.css`.
    pub style: &'a str,
}
/// HTML under construction.
struct Writer(String);
impl Deck {
    /// Write the deck as one HTML file that presents without a network.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Invalid`] for a deck that breaks a rule, or [`DeckError::TooLarge`] over [`MAX_DECK_BYTES`].
    pub fn to_reveal(&self, runtime: &Runtime<'_>, theme: Theme, notes: Notes) -> Result<Presentation, DeckError> {
        let encoded: usize = self.images().map(|image| image.size().div_ceil(3).saturating_mul(4)).sum();
        self.validate().and_then(|()| match encoded > MAX_DECK_BYTES {
            | true => Err(self.too_large(encoded)),
            | false => {
                let html = self.html(runtime, theme, notes);
                match html.len() > MAX_DECK_BYTES {
                    | true => Err(self.too_large(html.len())),
                    | false => {
                        let report = self.report.iter().cloned().chain(self.notes_report(notes)).collect();
                        Ok(Presentation { html, report })
                    }
                }
            }
        })
    }
    fn html(&self, runtime: &Runtime<'_>, theme: Theme, notes: Notes) -> String {
        let speaker = notes == Notes::Include;
        let start = if speaker { START_SCRIPT_WITH_NOTES } else { START_SCRIPT };
        let mut out = Writer(String::with_capacity(512 * 1024));
        out.raw("<!doctype html>\n<!--\nThis file includes reveal.js ");
        out.raw(REVEAL_VERSION);
        out.raw(" (https://revealjs.com).\n\n");
        out.raw(runtime.license.trim());
        out.raw("\n-->\n");
        out.open("html", &[("lang", &self.language)]);
        out.raw("<head><meta charset=\"utf-8\">");
        out.open(
            "meta",
            &[("http-equiv", "Content-Security-Policy"), ("content", &runtime.policy(start, notes))],
        );
        out.raw("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"generator\" content=\"ACORN\"><title>");
        out.text(&self.title);
        out.raw("</title>");
        let artwork = theme.artwork();
        let styles = [runtime.reset, runtime.style, BASE_THEME_CSS, theme.css()];
        styles.into_iter().chain(artwork.as_deref()).for_each(|css| {
            out.raw("<style>\n");
            out.raw(css);
            out.raw("</style>\n");
        });
        out.raw("</head>\n<body>\n<div class=\"reveal\"><div class=\"slides\">\n");
        self.slides.iter().enumerate().for_each(|(index, slide)| {
            let heading = if index == 0 { "h1" } else { "h2" };
            out.slide(slide, heading, &self.labels, theme, notes);
        });
        out.raw("</div></div>\n");
        let plugin = speaker.then_some(runtime.notes);
        once(runtime.script).chain(plugin).chain([start]).for_each(|script| {
            out.raw("<script>");
            out.raw(script);
            out.raw("</script>\n");
        });
        out.raw("</body>\n</html>\n");
        out.0
    }
    fn notes_report(&self, notes: Notes) -> Option<Diagnostic> {
        let present = self.slides.iter().any(|slide| !slide.notes.is_empty());
        match (present, notes) {
            | (true, Notes::Include) => {
                let message = "Anyone with this file can read its speaker notes and source paths";
                Some(warning(&self.title, "speaker-notes", "Speaker notes", message))
            }
            | (true, Notes::Omit) => Some(omitted(&self.title, "Speaker notes", "Speaker notes and source paths are left out")),
            | (false, _) => None,
        }
    }
    fn too_large(&self, size: usize) -> DeckError {
        let mut images: Vec<&Image> = self.images().collect();
        images.sort_by_key(|image| Reverse(image.size()));
        let largest = images.iter().take(3).map(|image| format!("{} ({} bytes)", image.alt, image.size()));
        DeckError::TooLarge {
            images: largest.collect::<Vec<_>>().join(", "),
            size,
        }
    }
}
impl<'a> Runtime<'a> {
    /// The vendored RevealJS files.
    #[cfg(feature = "embed")]
    pub const fn embedded() -> Self {
        Self {
            license: include_str!("../../../assets/vendor/revealjs/LICENSE"),
            notes: include_str!("../../../assets/vendor/revealjs/notes.js"),
            reset: include_str!("../../../assets/vendor/revealjs/reset.css"),
            script: include_str!("../../../assets/vendor/revealjs/reveal.js"),
            style: include_str!("../../../assets/vendor/revealjs/reveal.css"),
        }
    }
    fn policy(&self, start: &str, notes: Notes) -> String {
        let hash = |script: &str| format!("'sha256-{}'", BASE64.encode(Sha256::digest(script.as_bytes()).as_slice()));
        let (scripts, frames) = match notes {
            | Notes::Include => {
                let scripts = format!("{} {} {} '{SPEAKER_WINDOW}'", hash(self.script), hash(self.notes), hash(start));
                (scripts, " frame-src 'self' file:;")
            }
            | Notes::Omit => (format!("{} {}", hash(self.script), hash(start)), ""),
        };
        format!("default-src 'none'; script-src {scripts}; style-src 'unsafe-inline'; img-src data:;{frames} base-uri 'none'; form-action 'none'")
    }
}
impl<'a> TryFrom<RuntimeFiles<'a>> for Runtime<'a> {
    type Error = DeckError;
    /// Accept only the pinned release, so a deck never runs a script this crate was not checked with.
    fn try_from(files: RuntimeFiles<'a>) -> Result<Self, DeckError> {
        let pinned = [
            (
                "LICENSE",
                files.license,
                "b2883e4b610bfa1b4d8fff84c4d4b825cc7d553cbd9fec4777c04068a2859dc0",
            ),
            (
                "notes.js",
                files.notes,
                "447c42f365876e41853de81453d0c53c580c5b2099132e8f61200de4a0ba2af3",
            ),
            (
                "reset.css",
                files.reset,
                "39413c3490fdcf826427c26ff4c1ee59ea961a0aa8507c18454e0c6dc96c12d8",
            ),
            (
                "reveal.js",
                files.script,
                "aa1bbbf2617b23a623b23612cb3c5bdb63de512e652bf20fcfa832b045d37844",
            ),
            (
                "reveal.css",
                files.style,
                "615ee850cbbb98a0f688b60ed37b21819a3f54c9f3e6f20e33e63693ab74a0c0",
            ),
        ];
        let changed = pinned
            .into_iter()
            .find(|(_, text, hash)| HEXLOWER.encode(Sha256::digest(text.as_bytes()).as_slice()) != *hash);
        changed.map_or(
            Ok(Self {
                license: files.license,
                notes: files.notes,
                reset: files.reset,
                script: files.script,
                style: files.style,
            }),
            |(name, ..)| Err(DeckError::Runtime(name.to_string())),
        )
    }
}
impl Theme {
    const fn css(self) -> &'static str {
        match self {
            | Self::Dark => include_str!("../../../assets/themes/dark.css"),
            | Self::Light => include_str!("../../../assets/themes/light.css"),
            | Self::Ornl => include_str!("../../../assets/themes/ornl.css"),
            | Self::Uswds => include_str!("../../../assets/themes/uswds.css"),
        }
    }
    /// Whether each slide carries the logos of ORNL and the Department of Energy.
    const fn is_branded(self) -> bool {
        matches!(self, Self::Ornl)
    }
    /// Brand artwork as CSS variables, for a branded theme.
    fn artwork(self) -> Option<String> {
        self.is_branded().then(|| {
            let image = |kind: &str, bytes: &[u8]| format!("url(\"data:image/{kind};base64,{}\")", BASE64.encode(bytes));
            let leaf = image("svg+xml", ORNL_LEAF.replace(ORNL_LEAF_FILL, ORNL_GREEN).as_bytes());
            let ornl = image("svg+xml", ORNL_LOGO.as_bytes());
            let doe = image("png", DOE_LOGO);
            format!(":root {{ --deck-leaf: {leaf}; --deck-logo-ornl: {ornl}; --deck-logo-doe: {doe}; }}\n")
        })
    }
    /// Name shown in pickers.
    pub const fn title(self) -> &'static str {
        match self {
            | Self::Dark => "ACORN Dark",
            | Self::Light => "ACORN Light",
            | Self::Ornl => "ORNL",
            | Self::Uswds => "USWDS",
        }
    }
}
impl core::str::FromStr for Theme {
    type Err = DeckError;
    fn from_str(value: &str) -> Result<Self, DeckError> {
        let valid = Self::iter().map(|theme| theme.to_string()).collect::<Vec<_>>().join(", ");
        let found = Self::iter().find(|theme| theme.to_string() == value);
        found.ok_or_else(|| DeckError::Template(format!("Unknown theme `{value}`; use one of: {valid}")))
    }
}
impl Writer {
    fn block(&mut self, block: &Block) {
        match block {
            | Block::Code(text) => {
                self.raw("<pre tabindex=\"0\"><code>");
                self.text(text);
                self.raw("</code></pre>");
            }
            | Block::Facts(facts) => {
                self.raw("<dl>");
                facts.iter().for_each(|Fact { label, value }| {
                    self.raw("<div><dt>");
                    self.text(label);
                    self.raw("</dt><dd>");
                    self.runs(value);
                    self.raw("</dd></div>");
                });
                self.raw("</dl>");
            }
            | Block::Image(image) => self.image(image),
            | Block::List(items) => self.list(items),
            | Block::Paragraph(runs) => self.wrap("p", runs),
            | Block::Quote(runs) => {
                self.raw("<blockquote>");
                self.wrap("p", runs);
                self.raw("</blockquote>");
            }
            | Block::Subheading(runs) => self.wrap("h4", runs),
            | Block::Table { header, rows } => {
                self.raw("<table><thead><tr>");
                header.iter().for_each(|cell| {
                    self.raw("<th scope=\"col\">");
                    self.runs(cell);
                    self.raw("</th>");
                });
                self.raw("</tr></thead><tbody>");
                rows.iter().for_each(|row| {
                    self.raw("<tr>");
                    row.iter().for_each(|cell| self.wrap("td", cell));
                    self.raw("</tr>");
                });
                self.raw("</tbody></table>");
            }
        }
    }
    fn image(&mut self, image: &Image) {
        self.raw("<figure>");
        let (class, source) = match &image.data {
            | ImageData::Drawing(svg) => ("drawing", Some(("image/svg+xml", svg.as_bytes()))),
            | ImageData::Missing(_) => ("missing", None),
            | ImageData::Raster(raster) => ("photo", Some((raster.media_type(), raster.bytes()))),
        };
        match source {
            | Some((media_type, bytes)) => {
                let url = format!("data:{media_type};base64,{}", BASE64.encode(bytes));
                self.open("img", &[("class", class), ("alt", &image.alt), ("src", &url)]);
            }
            | None => {
                self.open("p", &[("class", class)]);
                self.text(&format!("Image not available: {}", image.alt));
                self.raw("</p>");
            }
        }
        if let Some(caption) = &image.caption {
            self.wrap("figcaption", &Run::plain(caption.clone()));
        }
        self.raw("</figure>");
    }
    /// Nested lists from item depths; a deeper item opens a list inside the item before it.
    fn list(&mut self, items: &[Item]) {
        let open: Vec<(u8, bool)> = items.iter().fold(Vec::new(), |mut open: Vec<(u8, bool)>, item| {
            let ordered = item.number.is_some();
            while open.len() > 1 && open.last().is_some_and(|(depth, _)| *depth > item.depth) {
                self.raw("</li>");
                self.close_list(open.pop());
            }
            match open.last_mut() {
                | Some(last) if last.0 >= item.depth && last.1 == ordered => {
                    // A list continued from the slide before can start deeper than the items that follow.
                    last.0 = item.depth;
                    self.raw("</li>");
                }
                | Some(last) if last.0 >= item.depth => {
                    self.raw("</li>");
                    self.close_list(Some(*last));
                    self.open_list(item.number);
                    *last = (item.depth, ordered);
                }
                | _ => {
                    self.open_list(item.number);
                    open.push((item.depth, ordered));
                }
            }
            self.raw("<li>");
            self.runs(&item.text);
            open
        });
        open.into_iter().rev().for_each(|list| {
            self.raw("</li>");
            self.close_list(Some(list));
        });
    }
    fn close_list(&mut self, list: Option<(u8, bool)>) {
        self.raw(if list.is_some_and(|(_, ordered)| ordered) { "</ol>" } else { "</ul>" });
    }
    fn open(&mut self, tag: &'static str, attributes: &[(&'static str, &str)]) {
        self.raw("<");
        self.raw(tag);
        attributes.iter().for_each(|(name, value)| {
            self.raw(" ");
            self.raw(name);
            self.raw("=\"");
            self.text(value);
            self.raw("\"");
        });
        self.raw(">");
    }
    fn open_list(&mut self, number: Option<u64>) {
        match number {
            | Some(number) => self.open("ol", &[("start", &number.to_string())]),
            | None => self.raw("<ul>"),
        }
    }
    fn panel(&mut self, panel: &Panel) {
        self.open("div", &[("class", &format!("panel panel-{}", panel.area))]);
        if let Some(heading) = &panel.heading {
            self.wrap("h3", &Run::plain(heading.clone()));
        }
        panel.blocks.iter().for_each(|block| self.block(block));
        self.raw("</div>");
    }
    /// Write a constant of this crate or a pinned file; never a value from a source.
    fn raw(&mut self, html: &str) {
        self.0.push_str(html);
    }
    fn runs(&mut self, runs: &[Run]) {
        runs.iter().for_each(|run| {
            if let Some(href) = &run.href {
                self.open("a", &[("href", href.as_str()), ("target", "_blank"), ("rel", "noopener noreferrer")]);
            }
            let (open, close) = match run.style {
                | Style::Code => ("<code>", "</code>"),
                | Style::Emphasis => ("<em>", "</em>"),
                | Style::Plain => ("", ""),
                | Style::Strike => ("<s>", "</s>"),
                | Style::Strong => ("<strong>", "</strong>"),
            };
            self.raw(open);
            self.text(&run.text);
            self.raw(close);
            if run.href.is_some() {
                self.raw("</a>");
            }
        });
    }
    fn slide(&mut self, slide: &Slide, heading: &'static str, labels: &[String], theme: Theme, notes: Notes) {
        self.open("section", &[("class", &format!("layout-{}", slide.layout))]);
        let class = match TitleSize::new(slide.layout, &slide.title) {
            | TitleSize::Full => "full",
            | TitleSize::Long => "long",
            | TitleSize::Longer => "longer",
        };
        self.open("header", &[("class", class)]);
        self.wrap(heading, &Run::plain(slide.title.clone()));
        if let Some(subtitle) = &slide.subtitle {
            self.raw("<p class=\"subtitle\">");
            self.text(subtitle);
            self.raw("</p>");
        }
        self.raw("</header>");
        let side = |panel: &&Panel| panel.area == Area::Media || (slide.layout == Layout::Highlight && panel.area == Area::Details);
        let (beside, main): (Vec<&Panel>, Vec<&Panel>) = slide.panels.iter().partition(side);
        let shape = match (main.is_empty(), beside.is_empty()) {
            | (false, false) => "panels split",
            | _ => "panels",
        };
        self.open("div", &[("class", shape)]);
        [main, beside].iter().filter(|column| !column.is_empty()).for_each(|column| {
            self.raw("<div class=\"column\">");
            column.iter().for_each(|panel| self.panel(panel));
            self.raw("</div>");
        });
        self.raw("</div>");
        if let Some(footer) = &slide.footer {
            self.raw("<footer><span>");
            self.text(&footer.start);
            self.raw("</span><span>");
            self.text(&footer.end);
            self.raw("</span></footer>");
        }
        if theme.is_branded() {
            self.raw(match slide.layout {
                | Layout::Title => BRAND_NAMED,
                | _ => BRAND,
            });
        }
        if !labels.is_empty() {
            self.raw("<p class=\"labels\">");
            self.text(&labels.join(" | "));
            self.raw("</p>");
        }
        if notes == Notes::Include && !slide.notes.is_empty() {
            self.raw("<aside class=\"notes\">");
            slide.notes.iter().for_each(|note| self.wrap("p", &Run::plain(note.clone())));
            self.raw("</aside>");
        }
        self.raw("</section>\n");
    }
    /// Write text or an attribute value, escaped.
    fn text(&mut self, text: &str) {
        text.chars().for_each(|letter| match letter {
            | '&' => self.0.push_str("&amp;"),
            | '<' => self.0.push_str("&lt;"),
            | '>' => self.0.push_str("&gt;"),
            | '"' => self.0.push_str("&quot;"),
            | '\'' => self.0.push_str("&#39;"),
            | '\n' | '\t' => self.0.push(letter),
            | _ if letter.is_control() => self.0.push('\u{fffd}'),
            | _ => self.0.push(letter),
        });
    }
    fn wrap(&mut self, tag: &'static str, runs: &[Run]) {
        self.open(tag, &[]);
        self.runs(runs);
        self.raw("</");
        self.raw(tag);
        self.raw(">");
    }
}

#[cfg(test)]
mod tests;
