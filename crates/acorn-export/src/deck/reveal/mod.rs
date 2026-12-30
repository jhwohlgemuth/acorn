//! One self-contained RevealJS HTML file.
//!
//! Every value from a source passes through the private writer, which escapes text and attributes. Only constants of
//! this crate and the pinned RevealJS files are written as they are.
use super::diagram::Sources;
use super::plugin::{Plugin, Plugins};
use super::template::{TextSize, TitleSize};
use super::{
    markdown, omitted, warning, Area, Block, Chart, ChartKind, Deck, DeckError, Fact, Href, Image, ImageData, Item, Layout, Panel, Part, Profile,
    Reference, Run, Slide, Step, Style,
};
use crate::util::constants::{
    BASE_THEME_CSS, BRAND, BRAND_NAMED, HIGHLIGHT_CSS, MATH_SCRIPT, MAX_DECK_BYTES, ORNL_GREEN, PLUGINS_CSS, PREVIEW_CSS, PREVIEW_POLICY,
    REFERENCES_SCRIPT, REVEAL_VERSION, SPEAKER_WINDOW,
};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::{MimeType, StringExt};
use acorn_core::Diagnostic;
use acorn_schema::standard::rads::aspect::AspectAttribute;
use acorn_sdk::assets::{DOE_LOGO_SMALL, LEAF, ORNL_LOGO};
use alloc::collections::{BTreeMap, BTreeSet};
use core::cmp::Reverse;
use core::iter::{once, repeat};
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
/// A pinned file of RevealJS or one of its plugins.
#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeFile {
    /// Copy buttons on source code.
    #[display("copycode.js")]
    CopycodeScript,
    /// Styles of copycode.
    #[display("copycode.css")]
    CopycodeStyle,
    /// Meanings of terms.
    #[display("glossary.js")]
    GlossaryScript,
    /// Code highlighting.
    #[display("highlight.js")]
    Highlight,
    /// Formula typesetting.
    #[display("katex.js")]
    KatexScript,
    /// Styles and fonts of formulas.
    #[display("katex.css")]
    KatexStyle,
    /// License of RevealJS.
    #[display("LICENSE")]
    License,
    /// Markdown slides.
    #[display("markdown.js")]
    Markdown,
    /// Slide menu.
    #[display("menu.js")]
    MenuScript,
    /// Styles of menu.
    #[display("menu.css")]
    MenuStyle,
    /// Speaker view.
    #[display("notes.js")]
    Notes,
    /// Licenses of the libraries inside plugins.
    #[display("PLUGIN-LICENSES")]
    PluginLicenses,
    /// Laser pointer.
    #[display("pointer.js")]
    PointerScript,
    /// Styles of pointer.
    #[display("pointer.css")]
    PointerStyle,
    /// Style reset.
    #[display("reset.css")]
    Reset,
    /// RevealJS.
    #[display("reveal.js")]
    Script,
    /// Text search.
    #[display("search.js")]
    Search,
    /// Steps of a plan.
    #[display("sequence.js")]
    SequenceScript,
    /// Bar of topics.
    #[display("simplemenu.js")]
    SimplemenuScript,
    /// Styles of simplemenu.
    #[display("simplemenu.css")]
    SimplemenuStyle,
    /// RevealJS styles.
    #[display("reveal.css")]
    Style,
    /// Charts.
    #[display("tablechart.js")]
    TablechartScript,
    /// Styles of tablechart.
    #[display("tablechart.css")]
    TablechartStyle,
    /// Dots for the slides below a topic.
    #[display("verticator.js")]
    VerticatorScript,
    /// Styles of verticator.
    #[display("verticator.css")]
    VerticatorStyle,
    /// Zoom on click.
    #[display("zoom.js")]
    Zoom,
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
/// Pinned RevealJS files a host has loaded.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Runtime<'a>(BTreeMap<RuntimeFile, &'a str>);
/// HTML under construction.
struct Writer<'a> {
    deck: &'a Deck,
    html: String,
    /// Plugins that work on the slides once they are open.
    plugins: Vec<Plugin>,
    /// References that the slides list, by number, each where it is first listed.
    references: Vec<&'a Reference>,
    /// Terms the slide has explained; none while terms are not marked.
    terms: Option<BTreeSet<String>>,
}
impl Deck {
    /// Write the first slide as a still page of 1280 by 720 pixels, for a thumbnail.
    ///
    /// The page has no script or speaker notes and loads nothing, so a host can show it in a sandboxed frame.
    pub fn preview(&self, theme: Theme) -> String {
        let artwork = theme.artwork();
        let mut out = Writer::new(self, 32 * 1024, Vec::new());
        out.raw("<!doctype html>\n");
        out.open("html", &[("lang", &self.language)]);
        out.raw("<head><meta charset=\"utf-8\">");
        out.open("meta", &[("http-equiv", "Content-Security-Policy"), ("content", PREVIEW_POLICY)]);
        out.raw("<title>");
        out.text(&self.title);
        out.raw("</title>");
        out.styles([PREVIEW_CSS, BASE_THEME_CSS, theme.css()].into_iter().chain(artwork.as_deref()));
        out.raw("</head>\n<body>\n<div class=\"reveal\"><div class=\"slides\">\n");
        self.slides
            .iter()
            .take(1)
            .for_each(|slide| out.slide(slide, "h1", &self.labels, theme, Notes::Omit));
        out.raw("</div></div>\n</body>\n</html>\n");
        out.html
    }
    /// Write the deck as one HTML file that presents without a network.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Invalid`] for a deck that breaks a rule, [`DeckError::Runtime`] when the host did not load one
    /// of [`Deck::runtime_files`], or [`DeckError::TooLarge`] over [`MAX_DECK_BYTES`].
    pub fn to_reveal(&self, runtime: &Runtime<'_>, theme: Theme, notes: Notes, plugins: &Plugins) -> Result<Presentation, DeckError> {
        let missing = self.runtime_files(notes, plugins).into_iter().find(|file| !runtime.0.contains_key(file));
        let encoded: usize = self.images().map(|image| image.size().div_ceil(3).saturating_mul(4)).sum();
        let loaded = missing.map_or(Ok(()), |file| Err(DeckError::Runtime(file.to_string())));
        self.validate().and(loaded).and_then(|()| match encoded > MAX_DECK_BYTES {
            | true => Err(self.too_large(encoded)),
            | false => {
                let html = self.html(runtime, theme, notes, plugins);
                match html.len() > MAX_DECK_BYTES {
                    | true => Err(self.too_large(html.len())),
                    | false => {
                        let report = self
                            .report
                            .iter()
                            .cloned()
                            .chain(self.notes_report(notes))
                            .chain(self.plugin_report(plugins))
                            .collect();
                        Ok(Presentation { html, report })
                    }
                }
            }
        })
    }
    /// Files the host must load to write this deck.
    pub fn runtime_files(&self, notes: Notes, plugins: &Plugins) -> Vec<RuntimeFile> {
        let used = plugins.used(self);
        let bundled = used
            .iter()
            .any(|plugin| !matches!(plugin, Plugin::References | Plugin::Search | Plugin::Zoom));
        let base = [RuntimeFile::License, RuntimeFile::Reset, RuntimeFile::Script, RuntimeFile::Style];
        base.into_iter()
            .chain((notes == Notes::Include).then_some(RuntimeFile::Notes))
            .chain((bundled || notes == Notes::Include).then_some(RuntimeFile::PluginLicenses))
            .chain(used.iter().flat_map(|plugin| plugin.files().iter().copied()))
            .collect()
    }
    fn html(&self, runtime: &Runtime<'_>, theme: Theme, notes: Notes, plugins: &Plugins) -> String {
        let used = plugins.used(self);
        let Plugins { extension, .. } = plugins;
        let files = self.runtime_files(notes, plugins);
        let speaker = (notes == Notes::Include).then_some("RevealNotes");
        let builtin: Vec<&str> = speaker.into_iter().chain(used.iter().map(|plugin| plugin.global())).collect();
        let (before, start) = (Plugins::known(&builtin), plugins.start(&builtin));
        let named = |end: &str| files.iter().copied().filter(|file| file.to_string().ends_with(end)).collect::<Vec<_>>();
        let known = named(".js").into_iter().filter(|file| *file != RuntimeFile::Script);
        let added = extension.scripts.iter().map(String::as_str);
        let scripts: Vec<&str> = once(runtime.text(RuntimeFile::Script))
            .chain(known.map(|file| runtime.text(file)))
            .chain(used.contains(&Plugin::Math).then_some(MATH_SCRIPT))
            .chain(used.contains(&Plugin::References).then_some(REFERENCES_SCRIPT))
            .chain((!extension.scripts.is_empty()).then_some(before.as_str()))
            .chain(added)
            .chain([start.as_str()])
            .collect();
        let fonts = used.contains(&Plugin::Math) || !extension.is_empty();
        let policy = policy(&scripts, notes, fonts, used.contains(&Plugin::Menu));
        let mut out = Writer::new(self, 512 * 1024, used.clone());
        out.raw("<!doctype html>\n<!--\nThis file includes reveal.js ");
        out.raw(REVEAL_VERSION);
        out.raw(" (https://revealjs.com).\n\n");
        out.raw(runtime.text(RuntimeFile::License).trim());
        if files.contains(&RuntimeFile::PluginLicenses) {
            out.raw("\n\n");
            out.raw(runtime.text(RuntimeFile::PluginLicenses).trim());
        }
        out.raw("\n-->\n");
        out.open("html", &[("lang", &self.language)]);
        out.raw("<head><meta charset=\"utf-8\">");
        out.open("meta", &[("http-equiv", "Content-Security-Policy"), ("content", &policy)]);
        out.raw("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><meta name=\"generator\" content=\"ACORN\"><title>");
        out.text(&self.title);
        out.raw("</title>");
        let artwork = theme.artwork();
        let base = [runtime.text(RuntimeFile::Reset), runtime.text(RuntimeFile::Style)];
        let styled = [BASE_THEME_CSS, theme.css(), PLUGINS_CSS];
        let vendored = named(".css")
            .into_iter()
            .filter(|file| !matches!(file, RuntimeFile::Reset | RuntimeFile::Style));
        let vendored = vendored.map(|file| runtime.text(file));
        let code = used.contains(&Plugin::Highlight).then_some(HIGHLIGHT_CSS);
        let added = extension.styles.iter().map(String::as_str);
        let styles = base.into_iter().chain(vendored).chain(styled).chain(code).chain(artwork.as_deref());
        out.styles(styles.chain(added));
        out.raw("</head>\n<body>\n<div class=\"reveal\"><div class=\"slides\">\n");
        let mut headings = once("h1").chain(repeat("h2"));
        self.topics().for_each(|slides| {
            // RevealJS shows a section of sections as one column of slides.
            let (open, close) = match slides.len() {
                | 0 | 1 => ("", ""),
                | _ => ("<section class=\"stack\"", "</section>\n"),
            };
            if !open.is_empty() {
                out.raw(open);
                out.name(slides);
                out.raw(">\n");
            }
            slides
                .iter()
                .zip(headings.by_ref())
                .for_each(|(slide, heading)| out.slide(slide, heading, &self.labels, theme, notes));
            out.raw(close);
        });
        out.raw("</div></div>\n");
        scripts.into_iter().for_each(|script| {
            out.raw("<script>");
            out.raw(script);
            out.raw("</script>\n");
        });
        out.raw("</body>\n</html>\n");
        out.html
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
    fn plugin_report(&self, plugins: &Plugins) -> Option<Diagnostic> {
        (!plugins.extension.is_empty()).then(|| {
            let message = format!(
                "Runs code from {}; share it only if you trust these files",
                plugins.extension.names().join(", ")
            );
            warning(&self.title, "added-plugins", "Plugins", message)
        })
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
    /// The vendored files.
    #[cfg(feature = "embed")]
    pub fn embedded() -> Self {
        Self(RuntimeFile::iter().map(|file| (file, file.embedded())).collect())
    }
    /// Accept only pinned files, so a deck never runs a script this crate was not checked with.
    pub fn new(files: impl IntoIterator<Item = (RuntimeFile, &'a str)>) -> Result<Self, DeckError> {
        let files: BTreeMap<RuntimeFile, &'a str> = files.into_iter().collect();
        let changed = files
            .iter()
            .find(|(file, text)| HEXLOWER.encode(Sha256::digest(text.as_bytes()).as_slice()) != file.hash())
            .map(|(file, _)| file.to_string());
        changed.map_or(Ok(Self(files)), |name| Err(DeckError::Runtime(name)))
    }
    fn text(&self, file: RuntimeFile) -> &'a str {
        self.0.get(&file).copied().unwrap_or_default()
    }
}
impl RuntimeFile {
    /// The vendored text.
    #[cfg(any(feature = "embed", test))]
    const fn embedded(self) -> &'static str {
        match self {
            | Self::CopycodeScript => include_str!("../../../assets/vendor/revealjs/copycode.js"),
            | Self::CopycodeStyle => include_str!("../../../assets/vendor/revealjs/copycode.css"),
            | Self::GlossaryScript => include_str!("../../../assets/vendor/revealjs/glossary.js"),
            | Self::Highlight => include_str!("../../../assets/vendor/revealjs/highlight.js"),
            | Self::KatexScript => include_str!("../../../assets/vendor/revealjs/katex.js"),
            | Self::KatexStyle => include_str!("../../../assets/vendor/revealjs/katex.css"),
            | Self::License => include_str!("../../../assets/vendor/revealjs/LICENSE"),
            | Self::Markdown => include_str!("../../../assets/vendor/revealjs/markdown.js"),
            | Self::MenuScript => include_str!("../../../assets/vendor/revealjs/menu.js"),
            | Self::MenuStyle => include_str!("../../../assets/vendor/revealjs/menu.css"),
            | Self::Notes => include_str!("../../../assets/vendor/revealjs/notes.js"),
            | Self::PluginLicenses => include_str!("../../../assets/vendor/revealjs/PLUGIN-LICENSES"),
            | Self::PointerScript => include_str!("../../../assets/vendor/revealjs/pointer.js"),
            | Self::PointerStyle => include_str!("../../../assets/vendor/revealjs/pointer.css"),
            | Self::Reset => include_str!("../../../assets/vendor/revealjs/reset.css"),
            | Self::Script => include_str!("../../../assets/vendor/revealjs/reveal.js"),
            | Self::Search => include_str!("../../../assets/vendor/revealjs/search.js"),
            | Self::SequenceScript => include_str!("../../../assets/vendor/revealjs/sequence.js"),
            | Self::SimplemenuScript => include_str!("../../../assets/vendor/revealjs/simplemenu.js"),
            | Self::SimplemenuStyle => include_str!("../../../assets/vendor/revealjs/simplemenu.css"),
            | Self::Style => include_str!("../../../assets/vendor/revealjs/reveal.css"),
            | Self::TablechartScript => include_str!("../../../assets/vendor/revealjs/tablechart.js"),
            | Self::TablechartStyle => include_str!("../../../assets/vendor/revealjs/tablechart.css"),
            | Self::VerticatorScript => include_str!("../../../assets/vendor/revealjs/verticator.js"),
            | Self::VerticatorStyle => include_str!("../../../assets/vendor/revealjs/verticator.css"),
            | Self::Zoom => include_str!("../../../assets/vendor/revealjs/zoom.js"),
        }
    }
    /// SHA-256 of the pinned text.
    const fn hash(self) -> &'static str {
        match self {
            | Self::CopycodeScript => "f4d6d2f8629c1432bd40b406db9efe40adac621f3fe5aeebf6db78219e1fdeba",
            | Self::CopycodeStyle => "ed8f4f389c1fcbf7cec968b0d963e97e365ccf840359c85fb7ccc62e2ec3739e",
            | Self::GlossaryScript => "7ad7ff3c1ce730d7a1b90ec367770eaaccfd8d98fc5abfeb3536a8b5c55164c1",
            | Self::Highlight => "6c98ab2d30c913516efed604909ad525367ad5d7ba1715f43d3b2f662a31d6a8",
            | Self::KatexScript => "fa140498b8cfc8302cbe5e7cb1bdbc1f952bc38b3fa258ede09e73edbf9a74bc",
            | Self::KatexStyle => "c8154259fb268d0e8d3e32fe2bc86ad3f9b8ffa696623012dedf7363d039f96c",
            | Self::License => "b2883e4b610bfa1b4d8fff84c4d4b825cc7d553cbd9fec4777c04068a2859dc0",
            | Self::Markdown => "7a8991997115b882b5f7813a903ed74bf17ab0bbdb90569d5f4331680af92ad9",
            | Self::MenuScript => "975e1d92515c5b99966abeb0ffd29a5b47d655eadfde662bed6b74fab5f31400",
            | Self::MenuStyle => "d1f53c1ca2da4e38337da57d0a04aa6ec37c8a5037ce8eb32b533aae58142ddf",
            | Self::Notes => "447c42f365876e41853de81453d0c53c580c5b2099132e8f61200de4a0ba2af3",
            | Self::PluginLicenses => "626c53d25b2eb2366960a74f7102e916f01bcd33b97c7d5e85a337675202526c",
            | Self::PointerScript => "f4628f1ffeb0c2ae5edb59b97f12c6a892183ccf5ae5eb7a92069ea5e8be7869",
            | Self::PointerStyle => "5010c41fd84c17e8b254cdada1ffb7937fdbddb0021c27b130d87f8a9900ad2b",
            | Self::Reset => "39413c3490fdcf826427c26ff4c1ee59ea961a0aa8507c18454e0c6dc96c12d8",
            | Self::Script => "aa1bbbf2617b23a623b23612cb3c5bdb63de512e652bf20fcfa832b045d37844",
            | Self::Search => "887591079bebb965a8d07300b323339ed98d9f4504987713379174f2480d2eb0",
            | Self::SequenceScript => "38d5510aeda79ea0603db5c95321c20223013fad5f6a4935936527a7a66c6d41",
            | Self::SimplemenuScript => "198a57872bd690be1adf8598a34d364598a39753bc8eafabef92b6420e62f9f6",
            | Self::SimplemenuStyle => "0057566266fc2350f23ab6218b5f74d58ee14c36d32b4bcbf329ef04495c6201",
            | Self::Style => "615ee850cbbb98a0f688b60ed37b21819a3f54c9f3e6f20e33e63693ab74a0c0",
            | Self::TablechartScript => "2b6e11271f5b257da1dd9ad3fa7e6e42e396ac67faa315e29d31568d7dbec42b",
            | Self::TablechartStyle => "ba8237558df6f06fa6be9b3945b232ef15c04d655e0362fc82a11ebad9d36443",
            | Self::VerticatorScript => "bd4aa3a8628dfa21dc33ca29da3ef11834a45545e5be60285715e26e213ad299",
            | Self::VerticatorStyle => "8eb45308ac16a638b6b91a5c4a05b91fc0b5f79209eb1920491a2dfd52f0c94e",
            | Self::Zoom => "ff65816a86a2c0e2d52250d41e4be296b4198fd7684359b4f92a9be5a29ccea8",
        }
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
            let image = |mime: MimeType, bytes: &[u8]| format!("url(\"data:{mime};base64,{}\")", BASE64.encode(bytes));
            let leaf = image(LEAF.mime(), LEAF.to_svg(ORNL_GREEN, LEAF.alt()).as_bytes());
            let ornl = image(ORNL_LOGO.mime(), ORNL_LOGO.bytes());
            let doe = image(DOE_LOGO_SMALL.mime(), DOE_LOGO_SMALL.bytes());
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
impl<'a> Writer<'a> {
    fn new(deck: &'a Deck, capacity: usize, plugins: Vec<Plugin>) -> Self {
        let blocks = deck.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
        let listed = blocks.filter_map(|block| match block {
            | Block::References(references) => Some(references),
            | _ => None,
        });
        // A work that several slides list has one number.
        let references = listed.flatten().fold(BTreeMap::new(), |mut references, reference| {
            references.entry(reference.number).or_insert(reference);
            references
        });
        Self {
            deck,
            html: String::with_capacity(capacity),
            plugins,
            references: references.into_values().collect(),
            terms: None,
        }
    }
    fn block(&mut self, block: &Block) {
        match block {
            | Block::Chart(chart) if chart.kind == ChartKind::Rose => {
                let label = format!("{}: {}", chart.label, chart.text().replace('\n', ", "));
                self.open("figure", &[("class", "rose"), ("role", "img"), ("aria-label", &label)]);
                self.rose(chart);
                self.raw("</figure>");
            }
            | Block::Chart(chart) => self.chart(chart),
            | Block::Code { language, text } => {
                let class = language.as_ref().map(|language| format!("language-{language}"));
                self.raw("<pre tabindex=\"0\">");
                self.open("code", &[("class", class.as_deref().unwrap_or("nohighlight"))]);
                self.text(text);
                self.raw("</code></pre>");
            }
            | Block::Facts(facts) => {
                self.raw("<dl>");
                facts.iter().for_each(|Fact { label, value }| {
                    self.keyed("div", label, &[]);
                    self.raw("<dt>");
                    self.text(label);
                    self.raw("</dt><dd>");
                    self.runs(value);
                    self.raw("</dd></div>");
                });
                self.raw("</dl>");
            }
            | Block::Image(image) => self.image(image),
            | Block::List(items) => self.list(items),
            | Block::Markdown(text) if self.plugins.contains(&Plugin::Markdown) => {
                let typeset = markdown::typeset(text).filter(|_| self.plugins.contains(&Plugin::Math));
                self.raw("<div data-markdown><textarea data-template>\n");
                self.text(typeset.as_deref().unwrap_or(text));
                self.raw("</textarea></div>");
            }
            | Block::Markdown(text) => {
                let parts = markdown::parse(text, &Sources::default()).parts;
                parts.iter().for_each(|part| match part {
                    | Part::Block(block) => self.block(block),
                    | Part::Diagram(_) => {}
                });
            }
            | Block::Paragraph(runs) => self.wrap("p", runs),
            | Block::Quote(runs) => {
                self.raw("<blockquote>");
                self.wrap("p", runs);
                self.raw("</blockquote>");
            }
            | Block::References(references) => {
                self.raw("<ol class=\"references\">");
                references.iter().for_each(|reference| self.reference(reference));
                self.raw("</ol>");
            }
            | Block::Steps(steps) => {
                // The plugin copies the steps, so terms marked in them would not work.
                let terms = self.terms.take();
                self.raw("<div class=\"sequence\" data-why=\"open\">");
                steps.iter().for_each(|step| self.step(step));
                self.raw("</div>");
                self.terms = terms;
            }
            | Block::Profiles { header, rows } => {
                self.raw("<table class=\"profiles\"><thead><tr>");
                header.iter().for_each(|cell| {
                    self.keyed("th", &Run::text(cell), &[("scope", "col")]);
                    self.runs(cell);
                    self.raw("</th>");
                });
                self.raw("</tr></thead><tbody>");
                // The cells beside a rose say the same in words.
                rows.iter().for_each(|Profile { cells, chart }| {
                    self.raw("<tr><td class=\"rose\" aria-hidden=\"true\">");
                    self.rose(chart);
                    self.raw("</td>");
                    cells.iter().for_each(|cell| self.wrap("td", cell));
                    self.raw("</tr>");
                });
                self.raw("</tbody></table>");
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
    fn chart(&mut self, chart: &Chart) {
        let kind = chart.kind.to_string();
        let attributes = [
            ("class", "chart"),
            ("data-chart", kind.as_str()),
            ("data-chart-fit", "fill"),
            ("aria-label", chart.label.as_str()),
        ];
        self.open("figure", &attributes);
        self.raw("<table><tbody>");
        chart.amounts.iter().for_each(|amount| {
            self.raw("<tr><th scope=\"row\">");
            self.text(&amount.label);
            self.raw("</th>");
            self.open("td", &[("style", &format!("--share: {}%", chart.share(amount)))]);
            self.text(&amount.text());
            self.raw("</td></tr>");
        });
        self.raw("</tbody></table></figure>");
    }
    /// Numbers of references as one link, such as `[1-3, 7]`.
    fn cite(&mut self, cited: &[&Reference]) {
        let mut numbers: Vec<usize> = cited.iter().map(|reference| reference.number).collect();
        numbers.sort_unstable();
        numbers.dedup();
        let spans = numbers.chunk_by(|one, next| one.saturating_add(1) == *next).map(|span| match span {
            | [first, .., last] => format!("{first}\u{2013}{last}"),
            | [only] => only.to_string(),
            | [] => String::new(),
        });
        let text = spans.collect::<Vec<_>>().join(", ");
        let named: Vec<String> = numbers.iter().map(|number| format!("reference-{number}")).collect();
        if let Some(first) = named.first() {
            let label = format!("{} {text}", if numbers.len() > 1 { "References" } else { "Reference" });
            self.raw("<sup class=\"cite\">");
            let target = format!("#/{first}");
            self.open("a", &[("href", &target), ("aria-label", &label), ("data-references", &named.join(" "))]);
            self.text(&format!("[{text}]"));
            self.raw("</a></sup>");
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
    /// Open an element, which names its color when it is about an ASPECT attribute.
    fn keyed(&mut self, tag: &'static str, name: &str, attributes: &[(&'static str, &str)]) {
        let class = format!("aspect-{}", name.to_lowercase());
        let known = AspectAttribute::iter().any(|attribute| attribute.to_string() == name);
        let key = known.then_some(("class", class.as_str()));
        self.open(tag, &attributes.iter().copied().chain(key).collect::<Vec<_>>());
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
    /// The name of a topic, for a bar of topics.
    fn name(&mut self, slides: &[Slide]) {
        if let Some(first) = slides.first().filter(|_| self.plugins.contains(&Plugin::Simplemenu)) {
            self.raw(" data-name=\"");
            self.text(first.steps_title());
            self.raw("\"");
        }
    }
    fn open(&mut self, tag: &'static str, attributes: &[(&'static str, &str)]) {
        self.raw("<");
        self.raw(tag);
        self.attributes(attributes);
        self.raw(">");
    }
    fn attributes(&mut self, attributes: &[(&'static str, &str)]) {
        attributes.iter().for_each(|(name, value)| {
            self.raw(" ");
            self.raw(name);
            self.raw("=\"");
            self.text(value);
            self.raw("\"");
        });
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
        self.html.push_str(html);
    }
    fn reference(&mut self, reference: &Reference) {
        let Reference {
            identifier,
            number,
            projects,
            title,
        } = reference;
        self.raw("<li");
        // Links go to the first of the slides that list a work.
        if self.references.iter().any(|first| core::ptr::eq(*first, reference)) {
            self.attributes(&[("id", &reference.id())]);
        }
        self.attributes(&[("value", &number.to_string())]);
        self.raw(">");
        if let Some(title) = title {
            self.raw("<cite>");
            self.text(title);
            self.raw("</cite>. ");
        }
        // A citation often has the identifier in it, which is then the link's text as well.
        let run = Run {
            href: reference.href(),
            style: Style::Plain,
            text: identifier.value.clone(),
        };
        self.link(&run, |out| out.text(&run.text));
        if self.deck.slides.iter().any(|slide| !slide.cites.is_empty()) {
            self.raw(" <small>");
            self.text(&projects.join(", "));
            self.raw("</small>");
        }
        self.raw("</li>");
    }
    /// Text with its terms explained, once on each slide.
    fn explained(&mut self, text: &str) {
        match self.terms.take() {
            | Some(mut seen) => {
                let deck = self.deck;
                deck.glossary
                    .passages(text, &mut seen)
                    .into_iter()
                    .for_each(|passage| match passage.meaning {
                        | Some(meaning) => {
                            // The plugin reads a meaning as HTML, so it is given one that is escaped once more.
                            self.open("span", &[("class", "term"), ("data-def", &meaning.escape_html())]);
                            self.text(passage.text);
                            self.raw("</span>");
                        }
                        | None => self.text(passage.text),
                    });
                self.terms = Some(seen);
            }
            | None => self.text(text),
        }
    }
    /// Text with a number after each reference it names.
    fn cited(&mut self, text: &str) {
        let named = self
            .references
            .iter()
            .flat_map(|reference| reference.ends_in(text).into_iter().map(|end| (end, *reference)));
        let mut named: Vec<(usize, &Reference)> = named.collect();
        named.sort_by_key(|(end, _)| *end);
        let start = named.into_iter().fold(0, |start, (end, reference)| {
            self.explained(text.get(start..end).unwrap_or_default());
            self.cite(&[reference]);
            end
        });
        self.explained(text.get(start..).unwrap_or_default());
    }
    fn link(&mut self, run: &Run, write: impl FnOnce(&mut Self)) {
        if let Some(href) = &run.href {
            self.open("a", &[("href", href.as_str()), ("target", "_blank"), ("rel", "noopener noreferrer")]);
        }
        write(self);
        if run.href.is_some() {
            self.raw("</a>");
        }
    }
    /// Quarter circles for the levels, on a disc that leaves the same margin around every chart.
    fn rose(&mut self, chart: &Chart) {
        self.open("svg", &[("viewBox", AspectAttribute::VIEW_BOX), ("aria-hidden", "true")]);
        self.raw(&format!("<circle r=\"{}\"/>", AspectAttribute::DISC_RADIUS));
        AspectAttribute::iter().for_each(|attribute| {
            let name = attribute.to_string();
            let amount = chart.amounts.iter().find(|amount| amount.label == name);
            if let Some(path) = amount.and_then(|amount| attribute.quarter(amount.tenths)) {
                self.keyed("path", &name, &[("d", &path)]);
                self.raw("</path>");
            }
        });
        self.raw("</svg>");
    }
    fn runs(&mut self, runs: &[Run]) {
        runs.iter().for_each(|run| {
            let typeset = self.plugins.contains(&Plugin::Math);
            let (open, close) = match run.style {
                | Style::Formula if typeset => ("<span class=\"math display\">", "</span>"),
                | Style::Math if typeset => ("<span class=\"math\">", "</span>"),
                | Style::Code | Style::Formula | Style::Math => ("<code>", "</code>"),
                | Style::Emphasis => ("<em>", "</em>"),
                | Style::Plain => ("", ""),
                | Style::Strike => ("<s>", "</s>"),
                | Style::Strong => ("<strong>", "</strong>"),
            };
            let prose = matches!(run.style, Style::Emphasis | Style::Plain | Style::Strong);
            match (prose, &run.href) {
                | (true, None) => {
                    self.raw(open);
                    self.cited(&run.text);
                    self.raw(close);
                }
                | (_, href) => {
                    let write = |out: &mut Self| {
                        out.raw(open);
                        out.text(&run.text);
                        out.raw(close);
                    };
                    let target = href.as_ref().map(Href::as_str).unwrap_or_default();
                    let named: Vec<&Reference> = self
                        .references
                        .iter()
                        .copied()
                        .filter(|reference| !reference.ends_in(target).is_empty())
                        .collect();
                    self.link(run, write);
                    self.cite(&named);
                }
            }
        });
    }
    /// The title a slide has in menus: slides that show steps one at a time are not numbered.
    fn shown_title<'b>(&self, slide: &'b Slide) -> &'b str {
        match self.plugins.contains(&Plugin::Sequence) && slide.steps().is_some() {
            | true => slide.steps_title(),
            | false => &slide.title,
        }
    }
    fn slide(&mut self, slide: &Slide, heading: &'static str, labels: &[String], theme: Theme, notes: Notes) {
        let text = match TextSize::new(slide) {
            | TextSize::Large => " text-large",
            | TextSize::Medium => " text-medium",
            | TextSize::Normal => "",
            | TextSize::Small => " text-small",
        };
        let class = format!("layout-{}{text}", slide.layout);
        // Slide menus read a title as HTML, so they are given one that is escaped once more.
        let title = self.shown_title(slide).escape_html();
        self.raw("<section");
        self.attributes(&[("class", &class), ("data-menu-title", &title)]);
        let earlier = self.deck.slides.iter().take_while(|other| !core::ptr::eq(*other, slide)).last();
        if earlier.is_some_and(|earlier| slide.continues_steps(earlier)) {
            self.raw(" data-more-steps");
        } else if slide.flows {
            self.raw(" data-more");
        }
        if self.deck.topics().any(|topic| matches!(topic, [only] if core::ptr::eq(only, slide))) {
            self.name(core::slice::from_ref(slide));
        }
        self.raw(">");
        self.open("header", &[("class", TitleSize::new(slide.layout, &slide.title).class())]);
        self.open(heading, &[]);
        self.text(&slide.title);
        let own: Vec<&Reference> = self
            .references
            .iter()
            .copied()
            .filter(|reference| slide.cites.contains(&reference.key()))
            .collect();
        self.cite(&own);
        self.raw("</");
        self.raw(heading);
        self.raw(">");
        self.terms = self.plugins.contains(&Plugin::Glossary).then(BTreeSet::new);
        if let Some(subtitle) = &slide.subtitle {
            self.raw("<p class=\"subtitle\">");
            self.text(subtitle);
            self.raw("</p>");
        }
        self.raw("</header>");
        let areas: Vec<Area> = slide.panels.iter().map(|panel| panel.area).collect();
        let side = |panel: &&Panel| slide.layout.is_beside(panel.area, &areas);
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
        self.terms = None;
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
    fn step(&mut self, step: &Step) {
        let Step {
            detail,
            needs,
            number,
            state,
            title,
        } = step;
        // `start.js` makes the step that is shown the title of the slide, at this size.
        let size = TitleSize::new(Layout::List, title).class();
        self.open("div", &[("class", "step"), ("data-number", &number.to_string()), ("data-size", size)]);
        self.raw("<div class=\"t\">");
        self.text(title);
        self.raw(" <span class=\"state\">");
        self.text(state);
        self.raw("</span></div><div class=\"d\">");
        self.runs(detail);
        self.raw("</div>");
        if !needs.is_empty() {
            self.raw("<div class=\"w\"><strong>Needs:</strong> ");
            self.runs(needs);
            self.raw("</div>");
        }
        self.raw("</div>");
    }
    /// Write style sheets of this crate or a pinned file.
    fn styles<'b>(&mut self, sheets: impl Iterator<Item = &'b str>) {
        sheets.for_each(|css| {
            self.raw("<style>\n");
            self.raw(css);
            self.raw("</style>\n");
        });
    }
    /// Write text or an attribute value, escaped.
    fn text(&mut self, text: &str) {
        self.html.push_str(&text.escape_html());
    }
    fn wrap(&mut self, tag: &'static str, runs: &[Run]) {
        self.open(tag, &[]);
        self.runs(runs);
        self.raw("</");
        self.raw(tag);
        self.raw(">");
    }
}
/// Content security policy that runs only the given scripts and loads nothing from a network.
fn policy(scripts: &[&str], notes: Notes, fonts: bool, menu: bool) -> String {
    let hash = |script: &&str| format!("'sha256-{}'", BASE64.encode(Sha256::digest(script.as_bytes()).as_slice()));
    let speaker = (notes == Notes::Include).then(|| format!("'{SPEAKER_WINDOW}'"));
    let scripts = scripts.iter().map(hash).chain(speaker).collect::<Vec<_>>().join(" ");
    let frames = if notes == Notes::Include { " frame-src 'self' file:;" } else { "" };
    let fonts = if fonts { " font-src data:;" } else { "" };
    // The menu waits for a style sheet, and is given an empty one as a data URL.
    let styles = if menu { " data:" } else { "" };
    format!("default-src 'none'; script-src {scripts}; style-src 'unsafe-inline'{styles}; img-src data:;{fonts}{frames} base-uri 'none'; form-action 'none'")
}

#[cfg(test)]
mod tests;
