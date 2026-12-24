//! Slide templates: which content becomes which slides, in what order and layout.
//!
//! A template is JSON data. It holds no HTML, CSS, scripts, expressions or paths.
use super::reveal::Theme;
use super::{omitted, Area, Block, Content, Deck, DeckError, Fact, Footer, Group, Item, Key, Layout, Panel, Run, Slide, SourceKind};
use crate::util::constants::{BUILTIN_TEMPLATES, ITEM_GAP, MAX_TEMPLATE_BYTES, MAX_TEMPLATE_RULES, TEMPLATE_VERSION};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::Diagnostic;
use alloc::collections::BTreeSet;
use core::iter::once;
use serde::{Deserialize, Serialize};

/// What happens to content that does not fit its slide.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Overflow {
    /// Continue on another slide.
    #[default]
    Continue,
    /// Move the rest to the speaker notes.
    Notes,
}
/// How often a slide rule applies.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Repeat {
    /// For each combined project or summarized child plan.
    Each,
    /// Once, for the source as a whole.
    #[default]
    Once,
}
/// Type size of a slide title, chosen by its length.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TitleSize {
    /// Up to two lines at full size.
    Full,
    /// Smaller type.
    Long,
    /// Smallest type.
    Longer,
}
/// Where a slide title comes from.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Titled {
    /// The heading of the first content on the slide.
    #[default]
    Content,
    /// The title of the project, plan or Epic.
    Source,
}
/// Content placed in one region of a slide.
#[derive(Clone, Debug, Eq, PartialEq, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PanelRule {
    /// Region.
    #[eserde(compat)]
    #[serde(default = "PanelRule::main")]
    pub area: Area,
    /// Content to place.
    #[eserde(compat)]
    pub content: Key,
    /// Heading in place of the content's own.
    #[serde(default)]
    pub heading: Option<String>,
    /// Most items, rows or paragraphs on one slide; the layout's size applies as well.
    #[serde(default)]
    pub limit: Option<usize>,
}
/// Rule that makes slides.
#[derive(Clone, Debug, Eq, PartialEq, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SlideRule {
    /// Arrangement.
    #[eserde(compat)]
    pub layout: Layout,
    /// What to do with content that does not fit.
    #[eserde(compat)]
    #[serde(default)]
    pub overflow: Overflow,
    /// Regions in reading order.
    #[serde(default)]
    pub panels: Vec<PanelRule>,
    /// How often the rule applies.
    #[eserde(compat)]
    #[serde(default)]
    pub repeat: Repeat,
    /// Where the title comes from.
    #[eserde(compat)]
    #[serde(default)]
    pub title: Titled,
}
/// A slide template.
/// ### Example
/// ```rust
/// use acorn_export::deck::{SourceKind, Template};
///
/// let template = Template::builtin("plan-review").expect("a built-in template");
/// assert!(template.accepts(SourceKind::Plan));
/// ```
#[derive(Clone, Debug, Eq, PartialEq, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Template {
    /// Sources this template is the first choice for.
    #[eserde(compat)]
    #[serde(default)]
    pub default_for: Vec<SourceKind>,
    /// One sentence on when to use the template.
    pub description: String,
    /// Footer band text for the highlight layout.
    #[eserde(compat)]
    #[serde(default)]
    pub footer: Option<Footer>,
    /// Identifier, in lower kebab case.
    pub id: String,
    /// Slide rules in order.
    pub slides: Vec<SlideRule>,
    /// Sources the template accepts.
    #[eserde(compat)]
    pub sources: Vec<SourceKind>,
    /// Theme to start with.
    #[eserde(compat)]
    #[serde(default)]
    pub theme: Theme,
    /// Name shown in pickers.
    pub title: String,
    /// File format version.
    pub version: u32,
}
/// A piece of content that stays together.
#[derive(Clone, Debug)]
struct Atom {
    block: Block,
    /// Whether the piece continues the one before it.
    continues: bool,
    weight: usize,
}
/// Room in one region: tenths of a line, columns on a line and items.
#[derive(Clone, Copy, Debug)]
struct Capacity {
    items: usize,
    room: usize,
    width: usize,
}
impl Atom {
    fn new(block: Block, weight: usize) -> Self {
        Self {
            block,
            continues: false,
            weight,
        }
    }
}
impl Block {
    /// Split into pieces no larger than a slide region.
    fn atoms(self, capacity: Capacity) -> Vec<Atom> {
        let lines = |text: &str, width: usize| columns(text).div_ceil(width.max(1)).max(1).saturating_mul(10);
        let most = capacity.width.saturating_mul(capacity.room.saturating_div(10).saturating_sub(1).max(1));
        let texts = |runs: Vec<Run>, make: fn(Vec<Run>) -> Block| {
            let pieces = split(runs, most).into_iter().enumerate();
            pieces.map(move |(index, runs)| Atom {
                weight: lines(&Run::text(&runs), capacity.width).saturating_add(ITEM_GAP),
                block: make(runs),
                continues: index > 0,
            })
        };
        match self {
            | Self::Code(text) => {
                let rows = text.split('\n').flat_map(|line| chunks(line, most)).enumerate();
                rows.map(|(index, line)| Atom {
                    weight: lines(&line, capacity.width),
                    block: Self::Code(line),
                    continues: index > 0,
                })
                .collect()
            }
            | Self::Facts(facts) => {
                let atoms = facts.into_iter().flat_map(|Fact { label, value }| {
                    let used = columns(&label).saturating_add(2);
                    let values = split(value, most.saturating_sub(used).max(1)).into_iter().enumerate();
                    values.map(move |(index, value)| Atom {
                        weight: lines(&Run::text(&value), capacity.width.saturating_sub(used).max(10)).saturating_add(ITEM_GAP),
                        block: Self::Facts(vec![Fact { label: label.clone(), value }]),
                        continues: index > 0,
                    })
                });
                atoms.collect()
            }
            | Self::Image(image) => vec![Atom::new(Self::Image(image), capacity.room)],
            | Self::List(items) => {
                let atoms = items.into_iter().flat_map(|Item { depth, number, text }| {
                    let width = capacity.width.saturating_sub(usize::from(depth).saturating_mul(3)).max(10);
                    split(text, most).into_iter().enumerate().map(move |(index, text)| Atom {
                        weight: lines(&Run::text(&text), width).saturating_add(ITEM_GAP),
                        block: Self::List(vec![Item { depth, number, text }]),
                        continues: index > 0,
                    })
                });
                atoms.collect()
            }
            | Self::Paragraph(runs) => texts(runs, Self::Paragraph).collect(),
            | Self::Quote(runs) => texts(runs, Self::Quote).collect(),
            | Self::Subheading(runs) => texts(runs, Self::Subheading).collect(),
            | Self::Table { header, rows } => {
                let width = capacity.width.checked_div(header.len()).unwrap_or(capacity.width).max(8);
                let tallest = width.saturating_mul(capacity.room.saturating_div(10).saturating_sub(4).max(1));
                let rows = rows.into_iter().flat_map(move |row| {
                    let cells: Vec<Vec<Vec<Run>>> = row.into_iter().map(|cell| split(cell, tallest)).collect();
                    let height = cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
                    let row = move |index: usize| cells.iter().map(|cell| cell.get(index).cloned().unwrap_or_default()).collect::<Vec<_>>();
                    (0..height).map(row).collect::<Vec<_>>()
                });
                rows.map(|row| {
                    let height = row.iter().map(|cell| lines(&Run::text(cell), width)).max().unwrap_or(10);
                    let block = Self::Table {
                        header: header.clone(),
                        rows: vec![row],
                    };
                    Atom::new(block, height.saturating_add(ITEM_GAP).saturating_add(ITEM_GAP))
                })
                .collect()
            }
        }
    }
    /// Add an adjacent piece of the same kind, or give it back.
    fn join(&mut self, next: Self, continues: bool) -> Option<Self> {
        match (self, next) {
            | (Self::Code(text), Self::Code(more)) if continues => {
                text.push('\n');
                text.push_str(&more);
                None
            }
            | (Self::Facts(facts), Self::Facts(more)) => {
                match facts.last_mut() {
                    | Some(last) if continues => last.value.extend(more.into_iter().flat_map(|fact| fact.value)),
                    | _ => facts.extend(more),
                }
                None
            }
            | (Self::List(items), Self::List(more)) => {
                match items.last_mut() {
                    | Some(last) if continues => last.text.extend(more.into_iter().flat_map(|item| item.text)),
                    | _ => items.extend(more),
                }
                None
            }
            | (Self::Paragraph(runs), Self::Paragraph(more)) | (Self::Quote(runs), Self::Quote(more)) if continues => {
                runs.extend(more);
                None
            }
            | (Self::Table { header, rows }, Self::Table { header: other, rows: more }) if *header == other => {
                rows.extend(more);
                None
            }
            | (_, next) => Some(next),
        }
    }
}
impl Capacity {
    /// Give up the room a long title or subtitle takes from the content.
    fn below(self, layout: Layout, title: &str, subtitle: Option<&str>) -> Self {
        let lines = |text: &str, width: usize| columns(text).div_ceil(width);
        let size = TitleSize::new(layout, title);
        let used = match size {
            | TitleSize::Full => lines(title, size.width(layout)).saturating_sub(1).saturating_mul(14),
            | TitleSize::Long => lines(title, size.width(layout)).saturating_mul(11).saturating_sub(12),
            | TitleSize::Longer => lines(title, size.width(layout)).saturating_mul(8).saturating_sub(12),
        };
        let more = subtitle.map_or(0, |text| lines(text, 80).saturating_sub(1).saturating_mul(10));
        // The first line of an opening slide's large title is already part of its capacity.
        let spare = if matches!(layout, Layout::Title | Layout::Section | Layout::Closing) {
            20
        } else {
            0
        };
        Self {
            room: self.room.saturating_sub(used.saturating_add(more).saturating_sub(spare)).max(40),
            ..self
        }
    }
    /// Room measured from the slide styles in `assets/themes/base.css`; the browser checks fail when text overflows it.
    const fn new(layout: Layout, area: Area) -> Self {
        let (room, width) = match (layout, area) {
            | (Layout::Highlight, Area::Main) => (74, 74),
            | (Layout::Highlight, Area::Details) => (90, 56),
            | (Layout::Highlight, Area::Media) | (Layout::ImageText | Layout::Title, Area::Media) => (100, 40),
            | (Layout::Title | Layout::Closing, _) => (90, 60),
            | (Layout::Statement, _) => (90, 52),
            | (Layout::ImageText | Layout::TwoColumns, _) => (120, 42),
            | (_, _) => (130, 84),
        };
        Self {
            items: usize::MAX,
            room,
            width,
        }
    }
    /// Fill slides in order.
    fn pages(self, blocks: Vec<Block>) -> Vec<Vec<Block>> {
        let atoms = blocks.into_iter().flat_map(|block| block.atoms(self));
        let (pages, ..) = atoms.fold((Vec::<Vec<Block>>::new(), 0_usize, 0_usize), |(mut pages, used, count), atom| {
            let heading = if matches!(atom.block, Block::Table { .. }) && count == 0 {
                20
            } else {
                0
            };
            // A heading moves to the next slide with the text it introduces.
            let reserve = if matches!(atom.block, Block::Subheading(_)) { 40 } else { 0 };
            let needed = used.saturating_add(atom.weight).saturating_add(reserve);
            let full = needed > self.room || count >= self.items;
            match pages.last_mut() {
                | Some(page) if !full || count == 0 => {
                    let left = match page.last_mut() {
                        | Some(last) => last.join(atom.block, atom.continues),
                        | None => Some(atom.block),
                    };
                    page.extend(left);
                    (pages, used.saturating_add(atom.weight).saturating_add(heading), count.saturating_add(1))
                }
                | _ => {
                    pages.push(vec![atom.block]);
                    (pages, atom.weight.saturating_add(heading), 1)
                }
            }
        });
        pages
    }
}
impl Key {
    /// Other content this one repeats.
    const fn covers(self) -> &'static [Self] {
        match self {
            | Self::Summary => &[Self::Mission, Self::Impact, Self::NextPhase, Self::Outcome],
            | _ => &[],
        }
    }
}
impl PanelRule {
    const fn main() -> Area {
        Area::Main
    }
}
impl SlideRule {
    /// Slides for one source; none when it has nothing to show.
    fn slides<'a>(&'a self, group: &'a Group, footer: Option<&'a Footer>) -> Vec<Slide> {
        let titled = matches!(self.layout, Layout::Highlight | Layout::Section | Layout::Title) || self.title == Titled::Source;
        let placed = || {
            self.panels
                .iter()
                .filter_map(|rule| group.section(rule.content).map(|section| (rule, section)))
        };
        let first = placed().next().map(|(rule, section)| rule.heading.as_deref().unwrap_or(&section.heading));
        let title = first.filter(|_| !titled).unwrap_or(&group.title);
        let subtitle = group.subtitle.as_deref().filter(|_| titled);
        let found: Vec<(&PanelRule, &str, Vec<Vec<Block>>)> = placed()
            .map(|(rule, section)| {
                let capacity = Capacity::new(self.layout, rule.area).below(self.layout, title, subtitle);
                let limited = Capacity {
                    items: rule.limit.unwrap_or(usize::MAX),
                    ..capacity
                };
                let heading = rule.heading.as_deref().unwrap_or(&section.heading);
                (rule, heading, limited.pages(section.parts.clone()))
            })
            .collect();
        let several = found.iter().filter(|(rule, ..)| rule.area != Area::Media).count() > 1;
        let opening = matches!(self.layout, Layout::Section | Layout::Title);
        let total = found.iter().map(|(.., pages)| pages.len()).max().unwrap_or(usize::from(opening));
        let count = if self.overflow == Overflow::Notes { total.min(1) } else { total };
        let page = |index: usize| {
            let panels = found.iter().filter_map(|(rule, heading, pages)| {
                let named = rule.heading.is_some() || (several && !opening);
                pages.get(index).map(|blocks| Panel {
                    area: rule.area,
                    blocks: blocks.clone(),
                    heading: named.then(|| (*heading).to_string()).filter(|_| rule.area == Area::Main),
                })
            });
            panels.collect::<Vec<_>>()
        };
        let rest: Vec<String> = found
            .iter()
            .flat_map(|(_, heading, pages)| {
                pages
                    .iter()
                    .skip(count)
                    .flatten()
                    .map(move |block| format!("{heading}: {}", block.text()))
            })
            .collect();
        (0..count)
            .map(|index| Slide {
                footer: footer.filter(|_| self.layout == Layout::Highlight).cloned(),
                layout: self.layout,
                notes: if index == 0 { rest.clone() } else { Vec::new() },
                panels: page(index),
                subtitle: subtitle.filter(|_| index == 0).map(ToString::to_string),
                title: match count {
                    | 1 => title.to_string(),
                    | _ => format!("{title} ({} of {count})", index.saturating_add(1)),
                },
            })
            .collect()
    }
}
impl TitleSize {
    /// Size of a title on a layout.
    pub(super) fn new(layout: Layout, title: &str) -> Self {
        let full = Self::Full.width(layout).saturating_mul(2);
        match columns(title) {
            | count if count <= full => Self::Full,
            | count if count <= Self::Long.width(layout).saturating_mul(3) => Self::Long,
            | _ => Self::Longer,
        }
    }
    /// Columns on one title line.
    const fn width(self, layout: Layout) -> usize {
        match (self, layout) {
            | (Self::Full, Layout::Title | Layout::Section) => 36,
            | (Self::Full, _) => 50,
            | (Self::Long, _) => 68,
            | (Self::Longer, _) => 96,
        }
    }
}
impl Template {
    /// Whether the template can present this kind of source.
    pub fn accepts(&self, kind: SourceKind) -> bool {
        self.sources.contains(&kind)
    }
    /// Arrange content into slides.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Template`] when the template does not accept the source, or [`DeckError::Invalid`] when the
    /// result breaks a deck rule.
    pub fn arrange(&self, content: &Content) -> Result<Deck, DeckError> {
        let kind = content.kind;
        let content = self.select(content.clone());
        let single = once(&content.overview).collect::<Vec<_>>();
        // A single project is its own only member, so a template for several also works for one.
        let members = if kind == SourceKind::Project {
            single
        } else {
            content.members.iter().collect()
        };
        let runs = self.slides.chunk_by(|left, right| left.repeat == right.repeat);
        let made = runs.flat_map(|rules| {
            let groups = match rules.first().map(|rule| rule.repeat) {
                | Some(Repeat::Each) => members.clone(),
                | _ => vec![&content.overview],
            };
            groups.into_iter().flat_map(move |group| {
                let slides = rules.iter().flat_map(|rule| rule.slides(group, self.footer.as_ref()));
                let notes = group.notes.iter().cloned().chain(once(format!("Source: {}", group.origin)));
                let mut slides: Vec<Slide> = slides.collect();
                if let Some(first) = slides.first_mut() {
                    first.notes = notes.chain(first.notes.clone()).collect();
                }
                slides
            })
        });
        let deck = Deck {
            labels: content.labels.clone(),
            language: "en".to_string(),
            slides: made.collect(),
            report: content.report.clone(),
            theme: self.theme,
            title: content.overview.title.clone(),
        };
        match self.accepts(kind) {
            | true => deck.validate().map(|()| deck),
            | false => {
                let valid = Self::for_source(kind)
                    .iter()
                    .map(|template| template.id.clone())
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(DeckError::Template(format!(
                    "The template {} does not accept this source ({kind}); use one of: {valid}",
                    self.id
                )))
            }
        }
    }
    /// A built-in template by identifier.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Template`] naming the valid identifiers.
    pub fn builtin(id: &str) -> Result<Self, DeckError> {
        let all = Self::builtins();
        let valid = all.iter().map(|template| template.id.clone()).collect::<Vec<_>>().join(", ");
        all.into_iter()
            .find(|template| template.id == id)
            .ok_or_else(|| DeckError::Template(format!("Unknown slide template `{id}`; use one of: {valid}")))
    }
    /// Every built-in template, in picker order.
    pub fn builtins() -> Vec<Self> {
        BUILTIN_TEMPLATES.iter().filter_map(|text| Self::parse(text).ok()).collect()
    }
    /// The first choice for a kind of source.
    pub fn default_for(kind: SourceKind) -> Option<Self> {
        Self::builtins().into_iter().find(|template| template.default_for.contains(&kind))
    }
    /// Built-in templates that accept a kind of source, its default first.
    pub fn for_source(kind: SourceKind) -> Vec<Self> {
        let accepted = Self::builtins().into_iter().filter(|template| template.accepts(kind));
        let (first, rest): (Vec<Self>, Vec<Self>) = accepted.partition(|template| template.default_for.contains(&kind));
        first.into_iter().chain(rest).collect()
    }
    /// Read a template file.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Template`] listing every problem found.
    pub fn parse(text: &str) -> Result<Self, DeckError> {
        let read = || {
            eserde::json::from_str::<Self>(text).map_err(|errors| {
                let messages = errors.iter().map(|error| match error.path() {
                    | Some(path) => format!("{path}: {}", error.message()),
                    | None => error.message().to_string(),
                });
                format!("The slide template is not valid: {}", messages.collect::<Vec<_>>().join("; "))
            })
        };
        let parsed = match text.len() > MAX_TEMPLATE_BYTES {
            | true => Err(format!("The slide template is over {MAX_TEMPLATE_BYTES} bytes")),
            | false => read(),
        };
        parsed.and_then(|template| template.checked()).map_err(DeckError::Template)
    }
    fn checked(self) -> Result<Self, String> {
        let kebab = |letter: char| letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-';
        let named = !self.id.is_empty() && self.id.len() <= 64 && self.id.chars().all(kebab) && !self.id.starts_with('-');
        let repeated = self.slides.iter().any(|rule| {
            let keys: BTreeSet<Key> = rule.panels.iter().map(|panel| panel.content).collect();
            keys.len() != rule.panels.len()
        });
        let limits = self
            .slides
            .iter()
            .flat_map(|rule| &rule.panels)
            .filter_map(|panel| panel.limit)
            .any(|limit| limit == 0);
        let panels = self.slides.iter().any(|rule| rule.panels.len() > MAX_TEMPLATE_RULES);
        let empty = self
            .slides
            .iter()
            .any(|rule| rule.panels.is_empty() && !matches!(rule.layout, Layout::Section | Layout::Title));
        let rules = [
            (!named, "`id` must use lower-case letters, digits and hyphens"),
            (self.title.trim().is_empty(), "`title` must not be empty"),
            (self.sources.is_empty(), "`sources` must name at least one source"),
            (
                self.slides.is_empty() || self.slides.len() > MAX_TEMPLATE_RULES || panels,
                "`slides` must hold 1 to 50 rules of up to 50 panels",
            ),
            (repeated, "a slide must not place the same content twice"),
            (limits, "`limit` must be at least 1"),
            (empty, "only title and section slides may have no panels"),
        ];
        let broken = rules.into_iter().find(|(failed, _)| *failed).map(|(_, message)| message.to_string());
        let problem = match self.version {
            | TEMPLATE_VERSION => broken,
            | version => Some(format!("version {version} is not supported; use {TEMPLATE_VERSION}")),
        };
        problem.map_or(Ok(self), |message| Err(format!("The slide template is not valid: {message}")))
    }
    /// Keep only the content the template places, and report the rest, so unused diagrams are never drawn.
    pub fn select<P: Clone>(&self, content: Content<P>) -> Content<P> {
        let keys = |repeat: Option<Repeat>| -> BTreeSet<Key> {
            let rules = self.slides.iter().filter(|rule| repeat.is_none_or(|repeat| rule.repeat == repeat));
            rules.flat_map(|rule| &rule.panels).map(|panel| panel.content).collect()
        };
        let single = content.kind == SourceKind::Project;
        let (once_keys, each_keys) = (keys(if single { None } else { Some(Repeat::Once) }), keys(Some(Repeat::Each)));
        let (overview, first) = retain(content.overview, &once_keys);
        let (members, more): (Vec<Group<P>>, Vec<Vec<Diagnostic>>) = content.members.into_iter().map(|group| retain(group, &each_keys)).unzip();
        Content {
            members,
            overview,
            report: content.report.into_iter().chain(first).chain(more.into_iter().flatten()).collect(),
            ..content
        }
    }
    /// Read a template that a person supplied, which may not take a built-in template's identifier.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Template`] listing what is wrong with the file.
    pub fn supplied(text: &str) -> Result<Self, DeckError> {
        Self::parse(text).and_then(|template| match Self::builtin(&template.id) {
            | Ok(_) => {
                let message = format!("`{}` is a built-in slide template; give yours another `id`", template.id);
                Err(DeckError::Template(message))
            }
            | Err(_) => Ok(template),
        })
    }
}
/// Split text into lengths of at most `most` columns, at spaces where there are any.
fn chunks(text: &str, most: usize) -> Vec<String> {
    let start = (Vec::new(), String::new(), 0_usize);
    let (mut found, rest, _) = text.chars().fold(start, |(mut found, mut open, used), letter| {
        let width = letter_columns(letter);
        let full = used.saturating_add(width) > most;
        if full && !open.is_empty() {
            let cut = open.rfind(' ').map_or(open.len(), |index| index.saturating_add(1));
            let mut tail = open.split_off(cut);
            tail.push(letter);
            found.push(open);
            let used = columns(&tail);
            (found, tail, used)
        } else {
            open.push(letter);
            (found, open, used.saturating_add(width))
        }
    });
    if !rest.is_empty() || found.is_empty() {
        found.push(rest);
    }
    found
}
/// Width of text on a slide, in columns of one Latin letter.
fn columns(text: &str) -> usize {
    text.chars().map(letter_columns).sum()
}
/// Chinese, Japanese and Korean letters, full-width forms and emoji take the room of two Latin letters.
const fn letter_columns(letter: char) -> usize {
    match letter {
        | '\u{1100}'..='\u{115f}'
        | '\u{2e80}'..='\u{303e}'
        | '\u{3041}'..='\u{a4cf}'
        | '\u{a960}'..='\u{a97f}'
        | '\u{ac00}'..='\u{d7a3}'
        | '\u{f900}'..='\u{faff}'
        | '\u{fe30}'..='\u{fe6f}'
        | '\u{ff00}'..='\u{ff60}'
        | '\u{ffe0}'..='\u{ffe6}'
        | '\u{1f300}'..='\u{1faff}'
        | '\u{20000}'..='\u{3fffd}' => 2,
        | _ => 1,
    }
}
fn retain<P>(group: Group<P>, keys: &BTreeSet<Key>) -> (Group<P>, Vec<Diagnostic>) {
    let covered: BTreeSet<Key> = keys.iter().flat_map(|key| key.covers()).chain(keys).copied().collect();
    let origin = group.origin.clone();
    let (sections, unused): (Vec<_>, Vec<_>) = group.sections.into_iter().partition(|section| keys.contains(&section.key));
    let reported = unused
        .iter()
        .filter(|section| !covered.contains(&section.key) && !matches!(section.key, Key::Identity | Key::Summary))
        .map(|section| omitted(&origin, section.heading.clone(), "This slide template does not show it"))
        .collect();
    (Group { sections, ..group }, reported)
}
/// Split runs into pieces of at most `most` columns, keeping styles and every character.
fn split(runs: Vec<Run>, most: usize) -> Vec<Vec<Run>> {
    let limit = most.max(1);
    let total = columns(&Run::text(&runs));
    match total <= limit {
        | true => vec![runs],
        | false => {
            let pieces = runs.into_iter().flat_map(|run| {
                let Run { href, style, text } = run;
                chunks(&text, limit).into_iter().map(move |text| Run {
                    href: href.clone(),
                    style,
                    text,
                })
            });
            let (pages, _) = pieces.fold((Vec::<Vec<Run>>::new(), 0_usize), |(mut pages, used), run| {
                let size = columns(&run.text);
                match pages.last_mut() {
                    | Some(page) if used.saturating_add(size) <= limit => {
                        page.push(run);
                        (pages, used.saturating_add(size))
                    }
                    | _ => {
                        pages.push(vec![run]);
                        (pages, size)
                    }
                }
            });
            pages
        }
    }
}

#[cfg(test)]
mod tests;
