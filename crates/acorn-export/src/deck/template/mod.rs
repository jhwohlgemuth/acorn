//! Slide templates: which content becomes which slides, in what order and layout.
//!
//! A template is JSON data. It holds no HTML, CSS, scripts, expressions or paths.
use super::diagram::Sources;
use super::reveal::Theme;
use super::{
    markdown, omitted, warning, Area, Block, Content, Deck, DeckError, Fact, Footer, Glossary, Group, Item, Key, Layout, Panel, Part, Piece,
    Reference, Run, Section, Slide, SourceKind, Style,
};
use crate::util::constants::{
    BUILTIN_TEMPLATES, CHART_ROOM, FORMULA_ROOM, ITEM_GAP, MAX_SLIDES, MAX_TEMPLATE_BYTES, MAX_TEMPLATE_RULES, MAX_TERMS, MEDIA_ROOM, PANEL_GAP,
    PANEL_HEADING, PROFILE_ROOM, PROFILE_WIDTH, TABLE_HEADER, TEMPLATE_VERSION, TITLE_SUFFIX,
};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::Diagnostic;
use alloc::collections::{BTreeMap, BTreeSet};
use core::iter::once;
use serde::{Deserialize, Serialize};

/// Which way a presenter moves to reach a slide.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    /// Right, as the next topic.
    #[default]
    Across,
    /// Down, as detail under the topic before it.
    Down,
}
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
/// How much of a slide's width a region has.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Span {
    /// The whole width.
    Full,
    /// One of two columns.
    Half,
}
/// Type size of slide text, chosen so that content fills its slide.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TextSize {
    /// For content that would leave most of the slide empty.
    Large,
    /// For content that leaves some of the slide empty.
    Medium,
    /// The size capacities are measured at.
    Normal,
    /// For content that would otherwise run over by a few lines.
    Small,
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
/// A piece of content that stays together.
#[derive(Clone, Debug)]
struct Atom {
    block: Block,
    /// Whether the piece continues the one before it.
    continues: bool,
    weight: usize,
}
/// Room in one region: tenths of a line, columns on a line and items on a slide.
#[derive(Clone, Copy, Debug)]
struct Capacity {
    /// Space after an item.
    gap: usize,
    items: usize,
    room: usize,
    width: usize,
}
/// Size of a slide's frame, which decides the room below its title.
#[derive(Clone, Copy, Debug)]
struct Frame<'a> {
    layout: Layout,
    subtitle: Option<&'a str>,
    title: &'a str,
    /// Whether the template words the title, so every region names itself.
    worded: bool,
}
/// One slide of a rule, before its title is numbered.
#[derive(Clone, Debug)]
struct Page {
    /// Whether it only goes on with the items of the page before it.
    flows: bool,
    /// Headings of its content, whether shown or not.
    headings: Vec<String>,
    layout: Layout,
    panels: Vec<Panel>,
    title: String,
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
    /// Most items, rows or paragraphs on one slide, a block of code being one; the layout's size applies as well.
    #[serde(default)]
    pub limit: Option<usize>,
}
/// Content waiting for a slide.
#[derive(Clone, Debug)]
struct Placed {
    area: Area,
    blocks: Vec<Block>,
    heading: String,
    /// Whether the template, rather than the source, words the heading.
    given: bool,
    limit: usize,
}
/// Content of one region as its slide shows it.
#[derive(Clone, Copy, Debug)]
struct Region<'a> {
    area: Area,
    blocks: &'a [Block],
    limit: usize,
    /// Whether a heading takes room above the content.
    named: bool,
}
/// Rule that makes slides.
#[derive(Clone, Debug, Eq, PartialEq, eserde::Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SlideRule {
    /// Where the rule's first slide goes; slides that continue it always go below it.
    #[eserde(compat)]
    #[serde(default)]
    pub direction: Direction,
    /// Slide title in place of the content's own headings.
    #[serde(default)]
    pub heading: Option<String>,
    /// Arrangement.
    #[eserde(compat)]
    pub layout: Layout,
    /// Markdown of one slide under `heading`, in place of panels.
    #[serde(default)]
    pub markdown: Option<String>,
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
    /// Terms and what they mean, for the glossary; these come before the meanings ACORN finds itself.
    #[eserde(compat)]
    #[serde(default)]
    pub glossary: BTreeMap<String, String>,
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
impl Atom {
    /// Room for a table's header row, which a table repeats on each slide.
    fn header(&self, before: Option<&Self>) -> usize {
        let table = |atom: &Self| matches!(atom.block, Block::Profiles { .. } | Block::Table { .. });
        match table(self) && !before.is_some_and(table) {
            | true => TABLE_HEADER,
            | false => 0,
        }
    }
    /// How many items a slide shows; pieces that continue an item do not count again.
    fn items(page: &[Self]) -> usize {
        let more = page.iter().skip(1).filter(|atom| !atom.continues).count();
        more.saturating_add(usize::from(!page.is_empty()))
    }
    /// Put neighbouring pieces of the same kind together again.
    fn join(atoms: impl IntoIterator<Item = Self>) -> Vec<Block> {
        atoms.into_iter().fold(Vec::new(), |mut blocks: Vec<Block>, atom| {
            let left = match blocks.last_mut() {
                | Some(last) => last.join(atom.block, atom.continues),
                | None => Some(atom.block),
            };
            blocks.extend(left);
            blocks
        })
    }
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
        let lines = |text: &str, width: usize| wrapped(text, width).saturating_mul(10);
        let height = |runs: &[Run], width: usize| lines(&Run::text(runs), width).saturating_add(formulas(runs).saturating_mul(FORMULA_ROOM));
        // Lines end between words, so a piece that fills the region holds fewer columns than the region.
        let tallest = capacity.room.saturating_div(10).saturating_sub(1).max(1);
        let most = capacity.width.saturating_mul(tallest).saturating_mul(5).saturating_div(6).max(1);
        let texts = |runs: Vec<Run>, make: fn(Vec<Run>) -> Block| {
            let pieces = split(runs, most).into_iter().enumerate();
            pieces.map(move |(index, runs)| Atom {
                weight: height(&runs, capacity.width).saturating_add(capacity.gap),
                block: make(runs),
                continues: index > 0,
            })
        };
        match self {
            | Self::Chart(chart) => vec![Atom::new(Self::Chart(chart), CHART_ROOM.min(capacity.room))],
            | Self::Code { language, text } => {
                let rows = text.split('\n').flat_map(|line| chunks(line, most));
                let rows: Vec<(usize, String)> = rows.map(|line| (lines(&line, capacity.width), line)).collect();
                // Code stays whole unless it is taller than the region, and then its parts are of about the same height.
                let whole = rows.iter().map(|(tall, _)| *tall).fold(0, usize::saturating_add);
                let even = whole.div_ceil(whole.div_ceil(capacity.room.max(1)).max(1));
                let parts = rows.into_iter().fold(Vec::<(usize, String)>::new(), |mut parts, (tall, line)| {
                    match parts.last_mut() {
                        | Some((used, part)) if *used < even && used.saturating_add(tall) <= capacity.room => {
                            *used = used.saturating_add(tall);
                            part.push('\n');
                            part.push_str(&line);
                        }
                        | _ => parts.push((tall, line)),
                    }
                    parts
                });
                let parts = parts.into_iter().enumerate();
                parts
                    .map(|(index, (weight, text))| Atom {
                        block: Self::Code {
                            language: language.clone(),
                            text,
                        },
                        continues: index > 0,
                        weight,
                    })
                    .collect()
            }
            | Self::Facts(facts) => {
                let atoms = facts.into_iter().flat_map(|Fact { label, value }| {
                    let used = columns(&label).saturating_add(2);
                    let values = split(value, most.saturating_sub(used).max(1)).into_iter().enumerate();
                    values.map(move |(index, value)| Atom {
                        weight: height(&value, capacity.width.saturating_sub(used).max(10)).saturating_add(capacity.gap),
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
                        weight: height(&text, width).saturating_add(capacity.gap),
                        block: Self::List(vec![Item { depth, number, text }]),
                        continues: index > 0,
                    })
                });
                atoms.collect()
            }
            | Self::Markdown(text) => {
                let parts = markdown::parse(&text, &Sources::default()).parts.into_iter();
                let blocks = parts.filter_map(|part| match part {
                    | Part::Block(block) => Some(block),
                    | Part::Diagram(_) => None,
                });
                let weight = capacity.weight(&blocks.collect::<Vec<_>>());
                vec![Atom::new(Self::Markdown(text), weight)]
            }
            | Self::Paragraph(runs) => texts(runs, Self::Paragraph).collect(),
            | Self::Quote(runs) => texts(runs, Self::Quote).collect(),
            | Self::References(references) => {
                let atoms = references.into_iter().map(|reference| {
                    let text = format!("{} ({})", reference.text(), reference.projects.join(", "));
                    let weight = lines(&text, capacity.width.saturating_sub(4).max(10)).saturating_add(capacity.gap);
                    Atom::new(Self::References(vec![reference]), weight)
                });
                atoms.collect()
            }
            | Self::Steps(steps) => {
                let atoms = steps.into_iter().map(|step| {
                    let width = capacity.width.saturating_sub(5).max(10);
                    let title = lines(&format!("{} {}", step.title, step.state), width);
                    let told = [&step.detail, &step.needs].into_iter().filter(|runs| !runs.is_empty());
                    let weight = told.map(|runs| height(runs, width)).fold(title, usize::saturating_add);
                    Atom::new(Self::Steps(vec![step]), weight.saturating_add(capacity.gap.saturating_mul(2)))
                });
                atoms.collect()
            }
            | Self::Profiles { header, rows } => {
                let columns = header.len().saturating_sub(1).max(1);
                // The table's type is four fifths of the usual size, so more letters fit a line and its lines are lower.
                let letters = capacity.width.saturating_mul(5).saturating_div(4);
                let width = letters.saturating_sub(PROFILE_WIDTH).div_euclid(columns).max(8);
                let atoms = rows.into_iter().map(|row| {
                    let text = row.cells.iter().map(|cell| height(cell, width)).max().unwrap_or(10);
                    let tall = text.saturating_mul(4).div_ceil(5).max(PROFILE_ROOM);
                    let header = header.clone();
                    Atom::new(Self::Profiles { header, rows: vec![row] }, tall.saturating_add(capacity.gap))
                });
                atoms.collect()
            }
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
                    let tall = row.iter().map(|cell| height(cell, width)).max().unwrap_or(10);
                    let block = Self::Table {
                        header: header.clone(),
                        rows: vec![row],
                    };
                    Atom::new(block, tall.saturating_add(capacity.gap.saturating_mul(2)))
                })
                .collect()
            }
        }
    }
    /// How many items the block has that can each move to another slide; none when they depend on their neighbours.
    fn items(&self) -> usize {
        match self {
            | Self::List(items) => {
                let numbered = items.iter().any(|item| item.number.is_some());
                if items.iter().all(|item| item.depth == 0 && item.number.is_some() == numbered) {
                    items.len()
                } else {
                    0
                }
            }
            | Self::Profiles { rows, .. } => rows.len(),
            | Self::References(references) => references.len(),
            | Self::Steps(steps) => steps.len(),
            | Self::Table { rows, .. } => rows.len(),
            | _ => 0,
        }
    }
    /// Add an adjacent piece of the same kind, or give it back.
    fn join(&mut self, next: Self, continues: bool) -> Option<Self> {
        match (self, next) {
            | (Self::Code { text, .. }, Self::Code { text: more, .. }) if continues => {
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
            | (Self::References(references), Self::References(more)) => {
                references.extend(more);
                None
            }
            | (Self::Steps(steps), Self::Steps(more)) => {
                steps.extend(more);
                None
            }
            | (Self::Profiles { header, rows }, Self::Profiles { header: other, rows: more }) if *header == other => {
                rows.extend(more);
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
        let count = lines(title, size.width(layout));
        let used = match size {
            | TitleSize::Full if layout.is_opening() => count.saturating_sub(1).saturating_mul(17),
            | TitleSize::Full => count.saturating_sub(1).saturating_mul(12),
            | TitleSize::Long => count.saturating_mul(10).saturating_sub(9),
            | TitleSize::Longer => count.saturating_mul(8).saturating_sub(2),
        };
        let more = subtitle.map_or(0, |text| lines(text, 95).saturating_mul(10));
        // The second title line and the first subtitle line of an opening slide are already part of its capacity.
        let spare = if layout.is_opening() { 27 } else { 0 };
        Self {
            room: self.room.saturating_sub(used.saturating_add(more).saturating_sub(spare)).max(40),
            ..self
        }
    }
    /// Room measured from the slide styles in `assets/themes/base.css`; the browser checks fail when text overflows it.
    const fn new(layout: Layout, area: Area, span: Span) -> Self {
        let (room, width) = match (layout, area, span) {
            | (Layout::Highlight, Area::Main, Span::Full) => (252, 129),
            | (Layout::Highlight, Area::Main, Span::Half) => (252, 74),
            | (Layout::Highlight, _, _) => (266, 57),
            | (Layout::Title | Layout::Section, _, Span::Full) => (132, 96),
            | (Layout::Title | Layout::Section, _, Span::Half) => (132, 40),
            | (Layout::Statement, _, _) => (100, 57),
            | (Layout::TwoColumns, _, Span::Half) => (162, 44),
            | (_, _, Span::Half) => (162, 40),
            | (_, _, Span::Full) => (162, 96),
        };
        Self {
            gap: if matches!(layout, Layout::Highlight) { 2 } else { ITEM_GAP },
            items: usize::MAX,
            room,
            width,
        }
    }
    /// Pieces of the content on each slide, in order.
    fn paged(self, blocks: Vec<Block>) -> Vec<Vec<Atom>> {
        let atoms = blocks.into_iter().flat_map(|block| block.atoms(self));
        let (pages, _) = atoms.fold((Vec::<Vec<Atom>>::new(), 0_usize), |(mut pages, used), atom| {
            // A heading moves to the next slide with the text it introduces.
            let reserve = if matches!(atom.block, Block::Subheading(_)) { 40 } else { 0 };
            let (count, header) = pages.last().map_or((0, 0), |page| (Atom::items(page), atom.header(page.last())));
            let needed = used.saturating_add(atom.weight).saturating_add(header).saturating_add(reserve);
            let full = needed > self.room || (count >= self.items && !atom.continues);
            match pages.last_mut() {
                | Some(page) if !full || count == 0 => {
                    let used = used.saturating_add(atom.weight).saturating_add(header);
                    page.push(atom);
                    (pages, used)
                }
                | _ => {
                    let used = atom.weight.saturating_add(atom.header(None));
                    pages.push(vec![atom]);
                    (pages, used)
                }
            }
        });
        pages
    }
    /// Fill slides in order.
    fn pages(self, blocks: Vec<Block>) -> Vec<Vec<Block>> {
        self.paged(blocks).into_iter().map(Atom::join).collect()
    }
    /// The same region at another type size: larger type leaves fewer lines and columns.
    const fn sized(self, size: TextSize) -> Self {
        Self {
            room: size.scale(self.room),
            width: size.scale(self.width),
            ..self
        }
    }
    /// What fits on one slide, and the rest.
    fn take(self, blocks: Vec<Block>) -> (Vec<Block>, Vec<Block>) {
        let mut pages = self.paged(blocks).into_iter();
        let first = pages.next().unwrap_or_default();
        (Atom::join(first), Atom::join(pages.flatten()))
    }
    /// Room the first `items` items of the content take.
    fn weight(self, blocks: &[Block]) -> usize {
        let counted = blocks.iter().cloned().flat_map(|block| block.atoms(self)).scan(0_usize, |count, atom| {
            *count = count.saturating_add(usize::from(!atom.continues));
            Some((*count, atom))
        });
        let atoms: Vec<Atom> = counted.take_while(|(count, _)| *count <= self.items).map(|(_, atom)| atom).collect();
        let earlier = once(None).chain(atoms.iter().map(Some));
        atoms
            .iter()
            .zip(earlier)
            .map(|(atom, before)| atom.weight.saturating_add(atom.header(before)))
            .fold(0, usize::saturating_add)
    }
}
impl Frame<'_> {
    /// Room for one region, below its heading.
    fn capacity(&self, region: &Region<'_>, span: Span, size: TextSize) -> Capacity {
        let heading = if region.named { PANEL_HEADING } else { 0 };
        let whole = Capacity::new(self.layout, region.area, span).below(self.layout, self.title, self.subtitle);
        let Capacity { gap, room, width, .. } = whole.sized(size);
        Capacity {
            gap,
            items: region.limit,
            room: room.saturating_sub(heading),
            width,
        }
    }
    /// Whether stacked regions fit one column.
    fn column_fits(&self, column: &[&Region<'_>], span: Span, size: TextSize) -> bool {
        let rooms = column.iter().map(|region| {
            let capacity = self.capacity(region, span, size);
            let used = match region.area {
                | Area::Media => MEDIA_ROOM.min(capacity.room),
                | Area::Details | Area::Main => capacity.weight(region.blocks),
            };
            let heading = if region.named { PANEL_HEADING } else { 0 };
            (capacity.room.saturating_add(heading), used.saturating_add(heading))
        });
        let gaps = PANEL_GAP.saturating_mul(column.len().saturating_sub(1));
        let (room, used) = rooms.fold((usize::MAX, gaps), |(room, used), (most, more)| {
            (room.min(most), used.saturating_add(more))
        });
        used <= room
    }
    /// Show as much of each region as fits, and return the rest.
    fn cut(&self, placed: Vec<Placed>, size: TextSize) -> (Vec<Placed>, Vec<Placed>) {
        let areas: Vec<Area> = placed.iter().map(|placed| placed.area).collect();
        let span = self.layout.span(&areas);
        let parts = placed.into_iter().map(|placed| {
            let capacity = self.capacity(&self.region(&placed, &areas), span, size);
            let (first, rest) = capacity.take(placed.blocks.clone());
            (placed.with(first), placed.with(rest))
        });
        let (shown, rest): (Vec<Placed>, Vec<Placed>) = parts.unzip();
        (shown, rest.into_iter().filter(|placed| !placed.blocks.is_empty()).collect())
    }
    /// Fill one slide: everything if it fits, else whole regions in order, else as much of each column's first as fits.
    fn fill(&self, open: Vec<Placed>) -> (Vec<Placed>, Vec<Placed>) {
        match self.size(&open) {
            | Some(size) => self.cut(open, size),
            | None if self.layout.is_opening() => self.fill_opening(open),
            | None => {
                let areas: Vec<Area> = open.iter().map(|placed| placed.area).collect();
                let span = self.layout.span(&areas);
                let start = (Vec::<Placed>::new(), Vec::<Placed>::new());
                let (shown, later) = open.into_iter().fold(start, |(mut shown, mut later), placed| {
                    let beside = self.layout.is_beside(placed.area, &areas);
                    let same = |other: &&Placed| self.layout.is_beside(other.area, &areas) == beside;
                    let column: Vec<Region<'_>> = shown
                        .iter()
                        .filter(same)
                        .chain([&placed])
                        .map(|placed| self.region(placed, &areas))
                        .collect();
                    let column: Vec<&Region<'_>> = column.iter().collect();
                    let fits = self.layout.sizes().iter().any(|size| self.column_fits(&column, span, *size));
                    let blocked = later.iter().any(|other| same(&other));
                    match column.len() == 1 || (fits && !blocked) {
                        | true => shown.push(placed),
                        | false => later.push(placed),
                    }
                    (shown, later)
                });
                let size = self.size(&shown).unwrap_or(TextSize::Normal);
                let (shown, rest) = self.cut(shown, size);
                (shown, rest.into_iter().chain(later).collect())
            }
        }
    }
    /// Fill an opening slide, where main text that does not fit moves on whole.
    fn fill_opening(&self, open: Vec<Placed>) -> (Vec<Placed>, Vec<Placed>) {
        let (main, facts): (Vec<Placed>, Vec<Placed>) = open.into_iter().partition(|placed| placed.area == Area::Main);
        let (text, images): (Vec<Placed>, Vec<Placed>) = main.iter().cloned().map(Placed::before_image).unzip();
        let filled = |placed: &Placed| !placed.blocks.is_empty();
        let shorter: Vec<Placed> = text.into_iter().filter(filled).chain(facts.clone()).collect();
        let (placed, size, left) = match self.size(&shorter) {
            | Some(size) => (shorter, size, images),
            | None => (facts, TextSize::Normal, main),
        };
        let (shown, rest) = self.cut(placed, size);
        (shown, left.into_iter().filter(filled).chain(rest).collect())
    }
    /// Whether every region fits its column at this type size.
    fn fits(&self, regions: &[Region<'_>], size: TextSize) -> bool {
        let areas: Vec<Area> = regions.iter().map(|region| region.area).collect();
        let span = self.layout.span(&areas);
        let (beside, main): (Vec<&Region<'_>>, Vec<&Region<'_>>) = regions.iter().partition(|region| self.layout.is_beside(region.area, &areas));
        [main, beside].iter().all(|column| self.column_fits(column, span, size))
    }
    /// Every slide that one region takes on its own, in smaller type where that saves a slide with only a few lines.
    fn pages(&self, single: &Placed) -> Vec<Vec<Placed>> {
        let region = self.region(single, &[single.area]);
        let whole = single.limit == usize::MAX && self.size(core::slice::from_ref(single)).is_some();
        let paged = |size: TextSize| self.capacity(&region, Span::Full, size).pages(single.blocks.clone());
        let normal = self.capacity(&region, Span::Full, TextSize::Normal);
        let short = |page: &Vec<Block>| normal.weight(page).saturating_mul(4) < normal.room;
        let pages = match whole {
            | true => vec![single.blocks.clone()],
            | false => {
                let usual = paged(TextSize::Normal);
                let fewer = self
                    .layout
                    .sizes()
                    .iter()
                    .map(|size| paged(*size))
                    .find(|pages| pages.len() < usual.len());
                match fewer {
                    | Some(fewer) if usual.iter().any(short) => fewer,
                    | _ => usual,
                }
            }
        };
        pages.into_iter().map(|blocks| vec![single.with(blocks)]).collect()
    }
    fn panels(&self, shown: Vec<Placed>) -> Vec<Panel> {
        let areas: Vec<Area> = shown.iter().map(|placed| placed.area).collect();
        let panels = shown.into_iter().map(|placed| {
            let named = self.region(&placed, &areas).named;
            Panel {
                area: placed.area,
                blocks: placed.blocks,
                heading: named.then_some(placed.heading),
            }
        });
        panels.collect()
    }
    /// The content as one region of a slide that shows `areas`.
    fn region<'b>(&self, placed: &'b Placed, areas: &[Area]) -> Region<'b> {
        let named = |area: &&Area| **area == Area::Main || (**area == Area::Details && self.layout == Layout::TwoColumns);
        let several = areas.iter().filter(named).count() > 1;
        let worded = placed.given || self.worded || several || (self.layout.is_opening() && placed.area == Area::Main);
        Region {
            area: placed.area,
            blocks: &placed.blocks,
            limit: placed.limit,
            named: named(&&placed.area) && worded,
        }
    }
    /// Type size at which everything fits one slide.
    fn size(&self, placed: &[Placed]) -> Option<TextSize> {
        let areas: Vec<Area> = placed.iter().map(|placed| placed.area).collect();
        let regions: Vec<Region<'_>> = placed.iter().map(|placed| self.region(placed, &areas)).collect();
        self.layout.sizes().iter().copied().find(|size| self.fits(&regions, *size))
    }
}
impl Key {
    /// Other content this one repeats.
    const fn covers(self) -> &'static [Self] {
        match self {
            | Self::Progression => &[Self::NextPhase, Self::Phases],
            | Self::Summary => &[Self::Mission, Self::Impact, Self::NextPhase, Self::Outcome],
            | _ => &[],
        }
    }
    /// Whether the content only presents other content in another way, so a slide template may leave it out unreported.
    /// Keywords are only in their chart.
    const fn is_derived(self) -> bool {
        let charts = matches!(self, Self::FundersChart | Self::HoursChart | Self::MaturityChart | Self::StatusChart);
        let aspect = matches!(self, Self::AspectChart | Self::AspectProjects | Self::AspectSummary);
        aspect || charts || matches!(self, Self::Identity | Self::Progression | Self::Summary)
    }
}
impl Layout {
    /// Whether a region sits in the second column, given every region on the slide.
    pub(super) fn is_beside(self, area: Area, areas: &[Area]) -> bool {
        match (self, area) {
            | (_, Area::Media) | (Self::Highlight | Self::TwoColumns, Area::Details) => true,
            | (Self::Section | Self::Title, Area::Details) => !areas.contains(&Area::Media) && areas.contains(&Area::Main),
            | _ => false,
        }
    }
    /// Whether the layout introduces what follows, so its title is always the source's.
    const fn is_opening(self) -> bool {
        matches!(self, Self::Section | Self::Title)
    }
    /// Whether text may grow to fill the slide.
    const fn is_scaled(self) -> bool {
        !matches!(self, Self::Highlight | Self::Statement)
    }
    /// Type sizes the layout may show its content at, in order of preference.
    const fn sizes(self) -> &'static [TextSize] {
        match self.is_scaled() {
            | true => &[TextSize::Normal, TextSize::Small],
            | false => &[TextSize::Normal],
        }
    }
    /// Width of each column, given every region on the slide.
    fn span(self, areas: &[Area]) -> Span {
        let beside = areas.iter().filter(|area| self.is_beside(**area, areas)).count();
        match beside > 0 && beside < areas.len() {
            | true => Span::Half,
            | false => Span::Full,
        }
    }
}
impl Page {
    /// Title of one page: numbered when several share it, or marked when it only continues earlier content.
    fn numbered(pages: &[Self], index: usize) -> String {
        let (before, from) = pages.split_at_checked(index).unwrap_or((pages, &[]));
        let title = from.first().map(|page| page.title.clone()).unwrap_or_default();
        let earlier = before.iter().filter(|page| page.title == title).count();
        let count = from.iter().filter(|page| page.title == title).count().saturating_add(earlier);
        let first = from.first().and_then(|page| page.headings.first());
        let continues = first.is_some_and(|heading| before.iter().any(|page| page.headings.contains(heading)));
        match (count, continues) {
            | (0 | 1, true) => format!("{title} (continued)"),
            | (0 | 1, false) => title,
            | _ => format!("{title} ({} of {count})", earlier.saturating_add(1)),
        }
    }
}
impl PanelRule {
    const fn main() -> Area {
        Area::Main
    }
    /// The rule's content, when the source has any.
    fn placed(&self, group: &Group) -> Option<Placed> {
        group.section(self.content).map(|section| Placed {
            area: self.area,
            blocks: section.parts.clone(),
            given: self.heading.is_some(),
            heading: self.heading.clone().unwrap_or_else(|| section.heading.clone()),
            limit: self.limit.unwrap_or(usize::MAX),
        })
    }
}
impl Placed {
    /// Share one column's content over both columns when the other column has none.
    fn balanced(layout: Layout, open: Vec<Self>) -> Vec<Self> {
        let second = open.iter().filter(|placed| placed.area == Area::Details).count();
        let text = open.iter().all(|placed| placed.area != Area::Media);
        let uneven = layout == Layout::TwoColumns && text && open.len() > 1 && (second == 0 || second == open.len());
        let half = open.len().div_ceil(2);
        let area = |index: usize| if index < half { Area::Main } else { Area::Details };
        let shared = open.into_iter().enumerate().map(|(index, placed)| {
            let area = if uneven { area(index) } else { placed.area };
            Self { area, ..placed }
        });
        shared.collect()
    }
    /// Split off the first image and what follows it, which take a slide of their own.
    fn before_image(self) -> (Self, Self) {
        let (area, given, limit) = (self.area, self.given, self.limit);
        let Self { mut blocks, heading, .. } = self;
        let cut = blocks.iter().position(|block| matches!(block, Block::Image(_))).unwrap_or(blocks.len());
        let rest = blocks.split_off(cut);
        let with = |blocks: Vec<Block>, heading: String| Self {
            area,
            blocks,
            given,
            heading,
            limit,
        };
        (with(blocks, heading.clone()), with(rest, heading))
    }
    /// Whether these pages show one list or table with every item whole, so that items can move between them.
    fn flows(&self, pages: &[Vec<Self>]) -> bool {
        let shown = pages.iter().flatten().flat_map(|placed| &placed.blocks).map(Block::items).sum::<usize>();
        match self.blocks.as_slice() {
            | [only] => self.limit == usize::MAX && shown > 0 && shown == only.items(),
            | _ => false,
        }
    }
    /// Title of a slide that shows these headings; an image names the slide only when nothing else does.
    fn title(placed: &[Self]) -> String {
        let (media, named): (Vec<&Self>, Vec<&Self>) = placed.iter().partition(|placed| placed.area == Area::Media);
        let shown = if named.is_empty() { media } else { named };
        let words = shown.iter().enumerate().map(|(index, placed)| placed.worded(index));
        joined(&words.collect::<Vec<_>>())
    }
    fn with(&self, blocks: Vec<Block>) -> Self {
        Self {
            area: self.area,
            blocks,
            given: self.given,
            heading: self.heading.clone(),
            limit: self.limit,
        }
    }
    /// The heading at this place in a title. After the first, one from the source starts in lower case, unless its first
    /// word is an acronym or a name such as `DOE` or `pH`; one that the template words stays as written.
    fn worded(&self, index: usize) -> String {
        let mut letters = self.heading.chars();
        let first = letters.next().map(|letter| letter.to_lowercase().collect::<String>()).unwrap_or_default();
        let rest = letters.as_str();
        let word = rest.split(' ').next().unwrap_or_default();
        let common = word.starts_with(char::is_lowercase) && !word.contains(char::is_uppercase);
        match index > 0 && common && !self.given {
            | true => format!("{first}{rest}"),
            | false => self.heading.clone(),
        }
    }
}
impl Slide {
    /// Report Markdown that runs off its slide, which cannot be divided over several.
    fn overflow(&self, template: &str) -> Option<Diagnostic> {
        let mut blocks = self.panels.iter().flat_map(|panel| &panel.blocks);
        let written = blocks.any(|block| matches!(block, Block::Markdown(_)));
        let message = "This Markdown may not fit its slide; divide it over several slides";
        (written && TextSize::fitting(self).is_none()).then(|| warning(template, "slide-too-long", self.title.clone(), message))
    }
}
impl SlideRule {
    /// Slides of several rules for one source; detail whose topic has no slide takes the topic's place.
    fn arranged(rules: &[Self], group: &Group, footer: Option<&Footer>) -> Vec<Slide> {
        let start = (Vec::<Slide>::new(), false);
        let (slides, _) = rules.iter().fold(start, |(mut slides, open), rule| {
            let open = open || rule.direction == Direction::Across;
            let mut made = rule.slides(group, footer);
            if let Some(first) = made.first_mut() {
                first.below = !open;
            }
            let open = open && made.is_empty();
            slides.extend(made);
            (slides, open)
        });
        slides
    }
    fn filled<'a>(&'a self, group: &'a Group, footer: Option<&'a Footer>) -> Vec<Slide> {
        let opening = self.layout.is_opening();
        let sourced = opening || self.layout == Layout::Highlight || self.title == Titled::Source;
        // Detail below a project or child plan names it, because its own title does not.
        let named = self.direction == Direction::Down && self.repeat == Repeat::Each;
        let subtitle = match (sourced, named) {
            | (true, _) => group.subtitle.as_deref(),
            | (false, true) => Some(group.title.as_str()),
            | (false, false) => None,
        };
        let titled = |placed: &[Placed]| {
            let title = Some(Placed::title(placed)).filter(|title| !title.trim().is_empty());
            title.unwrap_or_else(|| group.title.clone())
        };
        let mut open: Vec<Placed> = self.panels.iter().filter_map(|rule| rule.placed(group)).collect();
        let mut pages: Vec<Page> = Vec::new();
        while (!open.is_empty() && pages.len() <= MAX_SLIDES) || (pages.is_empty() && opening) {
            // Content an opening slide has no room for continues on plain slides, under its own headings.
            let continued = opening && !pages.is_empty();
            let layout = if continued { Layout::List } else { self.layout };
            open = Placed::balanced(layout, open);
            let fixed = match (continued, sourced) {
                | (true, _) => None,
                | (false, true) => Some(group.title.clone()),
                | (false, false) => self.heading.clone().filter(|_| open.len() > 1 && pages.is_empty()),
            };
            let title = fixed.clone().unwrap_or_else(|| titled(&open));
            let measured = format!("{title}{TITLE_SUFFIX}");
            let alone = Frame {
                layout,
                subtitle: subtitle.filter(|_| pages.is_empty()),
                title: &title,
                worded: self.heading.is_some() && fixed.is_some(),
            };
            // Only a slide that others continue has a number after its title.
            let single = pages.is_empty() && (opening || alone.size(&open).is_some());
            let title = if single { &title } else { &measured };
            let frame = Frame { title, ..alone };
            let (made, rest, flows) = match open.as_slice() {
                | [single] if self.overflow == Overflow::Continue && !layout.is_opening() => {
                    let made = frame.pages(single);
                    let flows = layout.is_scaled() && single.flows(&made);
                    (made, Vec::new(), flows)
                }
                | _ => {
                    let (shown, rest) = frame.fill(open);
                    (vec![shown], rest, false)
                }
            };
            open = rest;
            pages.extend(made.into_iter().enumerate().map(|(index, shown)| Page {
                flows: flows && index > 0,
                headings: shown.iter().map(|placed| placed.heading.clone()).collect(),
                layout,
                title: fixed.clone().unwrap_or_else(|| titled(&shown)),
                panels: frame.panels(shown),
            }));
            if self.overflow == Overflow::Notes {
                break;
            }
        }
        let left = |placed: &Placed| {
            let heading = placed.heading.clone();
            let texts = placed.blocks.iter().map(move |block| format!("{heading}: {}", block.text()));
            texts.collect::<Vec<_>>()
        };
        let rest: Vec<String> = open.iter().flat_map(left).collect();
        let titles: Vec<String> = (0..pages.len()).map(|index| Page::numbered(&pages, index)).collect();
        let numbered = pages.into_iter().zip(titles).enumerate();
        numbered
            .map(|(index, (Page { flows, layout, panels, .. }, title))| Slide {
                below: index > 0,
                cites: Vec::new(),
                flows,
                footer: footer.filter(|_| layout == Layout::Highlight).cloned(),
                layout,
                notes: if index == 0 { rest.clone() } else { Vec::new() },
                panels,
                subtitle: subtitle.filter(|_| index == 0).map(ToString::to_string),
                title,
            })
            .collect()
    }
    /// Slides for one source; none when it has nothing to show.
    fn slides<'a>(&'a self, group: &'a Group, footer: Option<&'a Footer>) -> Vec<Slide> {
        match &self.markdown {
            | Some(text) => vec![self.written(text)],
            | None => self.filled(group, footer),
        }
    }
    /// The one slide of a rule that brings its own Markdown.
    fn written(&self, text: &str) -> Slide {
        Slide {
            below: false,
            cites: Vec::new(),
            flows: false,
            footer: None,
            layout: self.layout,
            notes: Vec::new(),
            panels: vec![Panel {
                area: Area::Main,
                blocks: vec![Block::Markdown(text.to_string())],
                heading: None,
            }],
            subtitle: None,
            title: self.heading.clone().unwrap_or_default(),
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
        let source: Vec<String> = once(&content.overview).chain(&content.members).flat_map(Group::texts).collect();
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
                let notes = group.notes.iter().cloned().chain(once(format!("Source: {}", group.origin)));
                let mut slides = SlideRule::arranged(rules, group, self.footer.as_ref());
                if let Some(first) = slides.first_mut() {
                    first.notes = notes.chain(first.notes.clone()).collect();
                    // The slides of one of several projects point to the references that are its own.
                    if kind == SourceKind::Projects {
                        first.cites = group.cites.clone();
                    }
                }
                slides
            })
        });
        let mut slides: Vec<Slide> = made.collect();
        Reference::number(slides.iter_mut().flat_map(|slide| &mut slide.panels).flat_map(|panel| &mut panel.blocks));
        let blocks = slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
        let shown: Vec<String> = blocks
            .flat_map(Block::runs)
            .filter(|run| run.href.is_none())
            .map(|run| run.text.clone())
            .collect();
        let overflows = slides.iter().filter_map(|slide| slide.overflow(&self.id));
        let deck = Deck {
            glossary: Glossary::new(&self.glossary, &source, &shown),
            labels: content.labels.clone(),
            language: "en".to_string(),
            report: content.report.iter().cloned().chain(overflows).collect(),
            slides,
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
            .any(|rule| rule.panels.is_empty() && rule.markdown.is_none() && !matches!(rule.layout, Layout::Section | Layout::Title));
        let written = self.slides.iter().filter_map(|rule| rule.markdown.as_ref().map(|text| (rule, text)));
        let markdown = written.clone().find_map(|(_, text)| markdown::check(text).err());
        let placed = written.clone().any(|(rule, _)| {
            let titled = rule.heading.as_ref().is_some_and(|heading| !heading.trim().is_empty());
            !titled || !rule.panels.is_empty() || rule.layout != Layout::List || rule.repeat != Repeat::Once
        });
        let explained = |(term, meaning): (&String, &String)| {
            let short = !term.trim().is_empty() && term.chars().count() <= 60;
            short && !meaning.trim().is_empty() && meaning.chars().count() <= 400
        };
        let terms = self.glossary.len() <= MAX_TERMS && self.glossary.iter().all(explained);
        let rules = [
            (
                !terms,
                "`glossary` must hold up to 200 terms of up to 60 characters, with meanings of up to 400",
            ),
            (!named, "`id` must use lower-case letters, digits and hyphens"),
            (self.title.trim().is_empty(), "`title` must not be empty"),
            (self.sources.is_empty(), "`sources` must name at least one source"),
            (
                self.slides.is_empty() || self.slides.len() > MAX_TEMPLATE_RULES || panels,
                "`slides` must hold 1 to 50 rules of up to 50 panels",
            ),
            (repeated, "a slide must not place the same content twice"),
            (limits, "`limit` must be at least 1"),
            (
                placed,
                "a slide with `markdown` must have a `heading`, the `list` layout, no panels and no `repeat`",
            ),
            (empty, "only title and section slides may have no panels"),
        ];
        let broken = rules.into_iter().find(|(failed, _)| *failed).map(|(_, message)| message.to_string());
        let broken = broken.or_else(|| markdown.map(|reason| format!("`markdown` {reason}")));
        let problem = match self.version {
            | TEMPLATE_VERSION => broken,
            | version => Some(format!("version {version} is not supported; use {TEMPLATE_VERSION}")),
        };
        problem.map_or(Ok(self), |message| Err(format!("The slide template is not valid: {message}")))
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
    /// Keep only the content the template places, and report the rest, so unused diagrams are never drawn.
    pub fn select<P: Piece>(&self, content: Content<P>) -> Content<P> {
        let keys = |repeat: Option<Repeat>| -> BTreeSet<Key> {
            let rules = self.slides.iter().filter(|rule| repeat.is_none_or(|repeat| rule.repeat == repeat));
            rules.flat_map(|rule| &rule.panels).map(|panel| panel.content).collect()
        };
        let single = content.kind == SourceKind::Project;
        let (once_keys, each_keys) = (keys(if single { None } else { Some(Repeat::Once) }), keys(Some(Repeat::Each)));
        let (overview, first) = retain(content.overview, &once_keys, false);
        // One list has the references of every project.
        let listed = once_keys.contains(&Key::References);
        let (members, more): (Vec<Group<P>>, Vec<Vec<Diagnostic>>) =
            content.members.into_iter().map(|group| retain(group, &each_keys, listed)).unzip();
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
impl TextSize {
    /// The largest type at which the slide's content still fits, if any.
    fn fitting(slide: &Slide) -> Option<Self> {
        let frame = Frame {
            layout: slide.layout,
            subtitle: slide.subtitle.as_deref(),
            title: &slide.title,
            worded: false,
        };
        let regions: Vec<Region<'_>> = slide
            .panels
            .iter()
            .map(|panel| Region {
                area: panel.area,
                blocks: &panel.blocks,
                limit: usize::MAX,
                named: panel.heading.is_some(),
            })
            .collect();
        let larger = [Self::Large, Self::Medium].into_iter().filter(|_| slide.layout.is_scaled());
        let mut sizes = larger.chain(slide.layout.sizes().iter().copied());
        sizes.find(|size| frame.fits(&regions, *size))
    }
    /// The type to show the slide in.
    pub(super) fn new(slide: &Slide) -> Self {
        Self::fitting(slide).unwrap_or(Self::Normal)
    }
    /// Lines or columns that take the same room at this size as `value` of them do at the normal size.
    const fn scale(self, value: usize) -> usize {
        match self {
            | Self::Large => value.saturating_mul(6).saturating_div(7),
            | Self::Medium => value.saturating_mul(12).saturating_div(13),
            | Self::Normal => value,
            | Self::Small => value.saturating_mul(6).saturating_div(5),
        }
    }
}
impl TitleSize {
    /// Name of the size in `assets/themes/base.css`.
    pub(super) const fn class(self) -> &'static str {
        match self {
            | Self::Full => "full",
            | Self::Long => "long",
            | Self::Longer => "longer",
        }
    }
    /// Size of a title on a layout.
    pub(super) fn new(layout: Layout, title: &str) -> Self {
        // Only the large title of an opening slide may take two lines at full size.
        let full = Self::Full.width(layout).saturating_mul(if layout.is_opening() { 2 } else { 1 });
        match columns(title) {
            | count if count <= full => Self::Full,
            | count if count <= Self::Long.width(layout).saturating_mul(3) => Self::Long,
            | _ => Self::Longer,
        }
    }
    /// Columns on one title line.
    const fn width(self, layout: Layout) -> usize {
        match (self, layout) {
            | (Self::Full, Layout::Title | Layout::Section) => 41,
            | (Self::Full, _) => 56,
            | (Self::Long, _) => 70,
            | (Self::Longer, _) => 93,
        }
    }
}
/// Continue `size` columns of text on new lines: the line it ends on, and how far that line is filled.
const fn broken(lines: usize, size: usize, width: usize, space: usize) -> (usize, usize) {
    let more = size.div_ceil(width);
    let before = more.saturating_sub(1).saturating_mul(width);
    (lines.saturating_add(more), size.saturating_sub(before).saturating_add(space))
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
/// How many formulas stand on lines of their own.
fn formulas(runs: &[Run]) -> usize {
    runs.iter().filter(|run| run.style == Style::Formula).count()
}
/// Headings as one title: `Outcome, next phase and risks`.
fn joined(headings: &[String]) -> String {
    let last = headings.len().saturating_sub(1);
    let words = headings.iter().enumerate().map(|(index, heading)| match index {
        | 0 => heading.clone(),
        | _ if index == last => format!(" and {heading}"),
        | _ => format!(", {heading}"),
    });
    words.collect()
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
/// Keep the sections with these keys. `listed` tells that the references of the group are on another slide.
fn retain<P: Piece>(group: Group<P>, keys: &BTreeSet<Key>, listed: bool) -> (Group<P>, Vec<Diagnostic>) {
    let origin = group.origin.clone();
    let kept = || group.sections.iter().filter(|section| keys.contains(&section.key));
    // Only content that the source has can stand in for other content.
    let covered: BTreeSet<Key> = kept().flat_map(|section| section.key.covers()).copied().collect();
    let texts: Vec<String> = kept().flat_map(|section| &section.parts).filter_map(P::block).map(Block::text).collect();
    // References whose identifiers are on the slides anyway are not missing.
    let shown = |reference: &Reference| texts.iter().any(|text| !reference.ends_in(text).is_empty());
    let named = |section: &Section<P>| {
        let mut blocks = section.parts.iter().filter_map(P::block);
        let cited = |block: &Block| matches!(block, Block::References(references) if references.iter().all(shown));
        section.key == Key::References && (listed || blocks.all(cited))
    };
    let (sections, unused): (Vec<_>, Vec<_>) = group.sections.into_iter().partition(|section| keys.contains(&section.key));
    let reported = unused
        .iter()
        .filter(|section| !covered.contains(&section.key) && !section.key.is_derived() && !named(section))
        .map(|section| omitted(&origin, section.heading.clone(), "Not shown by this slide template"))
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
                // Half a formula means nothing, so one stays whole.
                let whole = matches!(style, Style::Formula | Style::Math);
                let texts = if whole { vec![text] } else { chunks(&text, limit) };
                texts.into_iter().map(move |text| Run {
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
/// Lines the text takes: a word moves to the next line whole, and only a word wider than a line is broken.
fn wrapped(text: &str, width: usize) -> usize {
    let width = width.max(1);
    let start = (1_usize, 0_usize);
    let (lines, _) = text.split_inclusive(' ').fold(start, |(lines, used), word| {
        let size = columns(word.trim_end());
        let space = columns(word).saturating_sub(size);
        // Wide letters may end a line anywhere, so they fill the rest of it, as does a word that starts the text. They fill
        // fewer columns of a line, because no line starts with their punctuation.
        let wide = word.chars().any(|letter| letter_columns(letter) > 1);
        let flows = used == 0 || wide;
        let width = if wide { width.saturating_mul(11).div_ceil(12) } else { width };
        let free = width.saturating_sub(used);
        match (size <= free, flows) {
            | (true, _) => (lines, used.saturating_add(size).saturating_add(space)),
            | (false, true) => broken(lines, size.saturating_sub(free), width, space),
            | (false, false) => broken(lines, size, width, space),
        }
    });
    lines
}

#[cfg(test)]
mod tests;
