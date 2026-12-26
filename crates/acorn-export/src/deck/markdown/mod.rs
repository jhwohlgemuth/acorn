//! Markdown as typed slide content, without raw HTML, unsafe links or image requests.
use super::diagram::{Language, Sources};
use super::{Block, Fact, Href, Item, Part, Run, Style};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::util::StringExt;
use core::mem;
use core::ops::Range;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

/// One stretch of a document: a fenced block, or the text around it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Passage {
    /// Fenced code, after the info string that names its language.
    Code(String, String),
    /// Fenced diagram source and its language.
    Diagram(Language, String),
    /// Text as written, without surrounding blank space.
    Text(String),
}
/// Content under construction.
#[derive(Default)]
struct Builder {
    code: Option<(String, String)>,
    comments: usize,
    dropped: Vec<String>,
    href: Option<Href>,
    html: Option<String>,
    items: Vec<Item>,
    lists: Vec<Option<u64>>,
    number: Option<u64>,
    parts: Vec<Part>,
    quotes: usize,
    runs: Vec<Run>,
    styles: Vec<Style>,
    table: Option<Table>,
}
/// A fenced diagram and where it was found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Fence {
    /// Nearest heading above the fence.
    pub(crate) heading: String,
    /// Language of the source.
    pub(crate) language: Language,
    /// Bytes of the document the whole block takes.
    pub(crate) range: Range<usize>,
    /// Diagram source.
    pub(crate) source: String,
}
/// Parsed Markdown and the destinations a slide cannot use.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Parsed {
    /// How many HTML comments were left out.
    pub comments: usize,
    /// Link and image destinations that were left out; their text is kept.
    pub dropped: Vec<String>,
    /// Content in order.
    pub parts: Vec<Part>,
}
#[derive(Default)]
struct Table {
    header: Vec<Vec<Run>>,
    row: Vec<Vec<Run>>,
    rows: Vec<Vec<Vec<Run>>>,
}
impl Builder {
    fn end(&mut self, tag: &TagEnd, sources: &Sources) {
        match tag {
            | TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_sub(1);
            }
            | TagEnd::CodeBlock => self.fence(sources),
            | TagEnd::Emphasis | TagEnd::Strikethrough | TagEnd::Strong => {
                self.styles.pop();
            }
            | TagEnd::Heading(_) => {
                let runs = mem::take(&mut self.runs);
                self.push(Block::Subheading(runs));
            }
            | TagEnd::HtmlBlock => {
                let html = self.html.take().unwrap_or_default();
                self.html(&html);
                self.flush();
            }
            | TagEnd::Item | TagEnd::Paragraph => self.flush(),
            | TagEnd::Link => self.href = None,
            | TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.flush_list();
                }
            }
            | TagEnd::Table => {
                if let Some(Table { header, rows, .. }) = self.table.take() {
                    self.push(Block::Table { header, rows });
                }
            }
            | TagEnd::TableCell => {
                let cell = mem::take(&mut self.runs);
                if let Some(table) = self.table.as_mut() {
                    table.row.push(cell);
                }
            }
            | TagEnd::TableHead => {
                if let Some(table) = self.table.as_mut() {
                    table.header = mem::take(&mut table.row);
                }
            }
            | TagEnd::TableRow => {
                if let Some(table) = self.table.as_mut() {
                    let row = mem::take(&mut table.row);
                    table.rows.push(row);
                }
            }
            | _ => {}
        }
    }
    fn event(&mut self, event: Event<'_>, sources: &Sources) {
        match event {
            | Event::Code(text) => self.text(&text, Some(Style::Code)),
            | Event::End(tag) => self.end(&tag, sources),
            | Event::FootnoteReference(label) => self.text(&format!("[{label}]"), None),
            | Event::HardBreak | Event::SoftBreak => self.text(" ", None),
            | Event::Rule => {}
            | Event::Start(tag) => self.start(tag),
            | Event::TaskListMarker(checked) => self.text(if checked { "[x] " } else { "[ ] " }, None),
            // A comment may span several lines of a block, each its own event.
            | Event::Html(text) => match self.html.as_mut() {
                | Some(html) => html.push_str(&text),
                | None => self.html(&text),
            },
            | Event::InlineHtml(text) => self.html(&text),
            | Event::DisplayMath(text) => self.text(text.trim(), Some(Style::Formula)),
            | Event::InlineMath(text) if text.is_price() => self.text(&format!("${text}$"), None),
            | Event::InlineMath(text) => self.text(&text, Some(Style::Math)),
            | Event::Text(text) => self.text(&text, None),
        }
    }
    fn fence(&mut self, sources: &Sources) {
        if let Some((info, text)) = self.code.take() {
            self.flush_list();
            let request = Language::from_info(&info).and_then(|language| sources.request(language, &text));
            self.parts.push(request.map_or_else(
                || {
                    Part::Block(Block::Code {
                        language: language(&info),
                        text: text.trim_end().to_string(),
                    })
                },
                Part::Diagram,
            ));
        }
    }
    /// Close the open text as a list item, quotation or paragraph.
    fn flush(&mut self) {
        let runs = mem::take(&mut self.runs);
        let blank = Run::text(&runs).trim().is_empty();
        match (blank, self.lists.len()) {
            | (true, _) => {}
            | (false, 0) if self.quotes > 0 => self.push(Block::Quote(runs)),
            | (false, 0) => self.push(Block::Paragraph(runs)),
            | (false, depth) => {
                let (depth, number) = (u8::try_from(depth.saturating_sub(1)).unwrap_or(u8::MAX), self.number.take());
                self.items.push(Item { depth, number, text: runs });
            }
        }
    }
    fn flush_list(&mut self) {
        self.flush();
        let items = mem::take(&mut self.items);
        if !items.is_empty() {
            self.parts.push(Part::Block(Block::List(items)));
        }
    }
    /// Add HTML as text, without its comments.
    fn html(&mut self, html: &str) {
        let (shown, comments) = uncommented(html);
        self.comments = self.comments.saturating_add(comments);
        if !shown.is_empty() {
            self.text(&shown, None);
        }
    }
    fn push(&mut self, block: Block) {
        self.flush_list();
        self.parts.push(Part::Block(block));
    }
    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            | Tag::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_add(1);
            }
            | Tag::CodeBlock(kind) => {
                self.flush();
                let info = match kind {
                    | CodeBlockKind::Fenced(info) => info.to_string(),
                    | CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((info, String::new()));
            }
            | Tag::Emphasis => self.styles.push(Style::Emphasis),
            | Tag::Heading { .. } | Tag::Paragraph => self.flush(),
            | Tag::HtmlBlock => {
                self.flush();
                self.html = Some(String::new());
            }
            | Tag::Image { dest_url, .. } => self.dropped.push(dest_url.to_string()),
            | Tag::Item => {
                self.flush();
                self.number = self.lists.last().copied().flatten();
                if let Some(Some(next)) = self.lists.last_mut() {
                    *next = next.saturating_add(1);
                }
            }
            | Tag::Link { dest_url, .. } => {
                self.href = Href::parse(&dest_url);
                if self.href.is_none() {
                    self.dropped.push(dest_url.to_string());
                }
            }
            | Tag::List(start) => {
                self.flush();
                self.lists.push(start);
            }
            | Tag::Strikethrough => self.styles.push(Style::Strike),
            | Tag::Strong => self.styles.push(Style::Strong),
            | Tag::Table(_) => {
                self.flush();
                self.table = Some(Table::default());
            }
            | _ => {}
        }
    }
    /// Add text to the open code block or run, joining runs that look the same.
    fn text(&mut self, text: &str, style: Option<Style>) {
        let style = style.or_else(|| self.styles.last().copied()).unwrap_or_default();
        match (self.code.as_mut(), self.runs.last_mut()) {
            | (Some((_, code)), _) => code.push_str(text),
            | (None, Some(last)) if last.style == style && last.href == self.href => last.text.push_str(text),
            | (None, _) => {
                let (href, text) = (self.href.clone(), text.to_string());
                self.runs.push(Run { href, style, text });
            }
        }
    }
}
/// Say why Markdown for a slide cannot be used: it holds HTML other than comments, an image, or an unsafe link.
pub fn check(markdown: &str) -> Result<(), String> {
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
    let problem = Parser::new_ext(markdown, options).find_map(|event| match event {
        | Event::Start(Tag::Image { .. }) => Some("must not have images".to_string()),
        | Event::Start(Tag::Link { dest_url, .. }) if Href::parse(&dest_url).is_none() => Some(format!("has a link that is not safe: {dest_url}")),
        | Event::Html(text) | Event::InlineHtml(text) if !uncommented(&text).0.trim().is_empty() => {
            Some("must not have HTML other than comments".to_string())
        }
        | _ => None,
    });
    problem.map_or(Ok(()), Err)
}
/// Fenced blocks in reading order, each with its nearest heading, its info string, its place and its text.
fn blocks(markdown: &str, heading: &str) -> Vec<(String, String, Range<usize>, String)> {
    let parser = Parser::new_ext(markdown, Options::ENABLE_TABLES).into_offset_iter();
    let start = (vec![], heading.to_string(), None::<(String, String)>, None::<String>);
    let (found, ..) = parser.fold(start, |(mut found, mut heading, mut code, mut open), (event, range)| {
        match event {
            | Event::Start(Tag::Heading { .. }) => open = Some(String::new()),
            | Event::End(TagEnd::Heading(_)) => heading = open.take().unwrap_or(heading.clone()),
            | Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => code = Some((info.to_string(), String::new())),
            | Event::End(TagEnd::CodeBlock) => {
                found.extend(code.take().map(|(info, source)| (heading.clone(), info, range, source)));
            }
            | Event::Code(text) | Event::Text(text) => match (code.as_mut(), open.as_mut()) {
                | (Some((_, code)), _) => code.push_str(&text),
                | (None, Some(open)) => open.push_str(&text),
                | (None, None) => {}
            },
            | _ => {}
        }
        (found, heading, code, open)
    });
    found
}
/// Fenced diagrams in reading order, each with its nearest heading.
pub(crate) fn fences(markdown: &str, heading: &str) -> Vec<Fence> {
    let found = blocks(markdown, heading).into_iter().filter_map(|(heading, info, range, source)| {
        Language::from_info(&info).map(|language| Fence {
            heading,
            language,
            range,
            source,
        })
    });
    found.collect()
}
/// `Name: value` lines of a phase body, as facts, for the given names.
pub fn fields(markdown: &str, names: &[&str]) -> Vec<Fact> {
    let lines: Vec<(String, String)> = markdown.lines().fold(Vec::new(), |mut found, line| {
        let item = line.strip_prefix("- ").or_else(|| line.strip_prefix("* "));
        let field = item.and_then(|text| text.split_once(':'));
        match (field, found.last_mut()) {
            | (Some((name, value)), _) => found.push((name.replace('*', "").trim().to_string(), value.trim_start_matches('*').trim().to_string())),
            | (None, Some((_, value))) if line.starts_with(' ') && !line.trim().is_empty() => {
                value.push(' ');
                value.push_str(line.trim());
            }
            | _ => {}
        }
        found
    });
    names
        .iter()
        .filter_map(|name| lines.iter().find(|(label, _)| label.eq_ignore_ascii_case(name)))
        .filter(|(_, value)| !value.is_empty())
        .map(|(label, value)| Fact {
            label: label.clone(),
            value: runs(value),
        })
        .collect()
}
/// Language named by a code fence, when it is a plain name.
fn language(info: &str) -> Option<String> {
    let name = info.split([' ', ',', '{']).next().unwrap_or_default().to_ascii_lowercase();
    let plain = |letter: char| letter.is_ascii_alphanumeric() || matches!(letter, '+' | '#' | '-' | '_' | '.');
    Some(name).filter(|name| !name.is_empty() && name.chars().all(plain))
}
/// Parse Markdown into slide content; `sources` names the diagrams of the document it belongs to.
pub fn parse(markdown: &str, sources: &Sources) -> Parsed {
    let options = Options::ENABLE_MATH | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
    let mut builder = Parser::new_ext(markdown, options).fold(Builder::default(), |mut builder, event| {
        builder.event(event, sources);
        builder
    });
    builder.flush_list();
    Parsed {
        comments: builder.comments,
        dropped: builder.dropped,
        parts: builder.parts,
    }
}
/// Divide a document into its diagrams, its fenced code and the text around them, in reading order.
pub fn passages(markdown: &str) -> Vec<Passage> {
    let between = |start: usize, end: usize| {
        let text = markdown.get(start..end).unwrap_or_default().trim();
        (!text.is_empty()).then(|| Passage::Text(text.to_string()))
    };
    let (found, shown) = blocks(markdown, "")
        .into_iter()
        .fold((vec![], 0), |(mut found, shown), (_, info, range, source)| {
            found.extend(between(shown, range.start));
            found.push(match Language::from_info(&info) {
                | Some(language) => Passage::Diagram(language, source),
                | None => Passage::Code(info, source),
            });
            (found, range.end)
        });
    found.into_iter().chain(between(shown, markdown.len())).collect()
}
/// Plain prose with the formulas between its dollar signs marked, and everything else as written.
pub fn prose(text: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(index) = rest.find('$') {
        let (before, after) = rest.split_at(index);
        let (mark, style) = if after.starts_with("$$") {
            ("$$", Style::Formula)
        } else {
            ("$", Style::Math)
        };
        let inner = after.get(mark.len()..).unwrap_or_default();
        let closed = inner.split_once(mark).filter(|(tex, next)| {
            let tight = !tex.is_empty() && (style == Style::Formula || tex.trim() == *tex);
            tight && !tex.is_price() && !next.starts_with(|letter: char| letter.is_ascii_digit())
        });
        plain.push_str(before);
        rest = match closed {
            | Some((tex, next)) => {
                runs.extend(Run::plain(mem::take(&mut plain)));
                runs.push(Run {
                    href: None,
                    style,
                    text: tex.trim().to_string(),
                });
                next
            }
            | None => {
                plain.push_str(mark);
                inner
            }
        };
    }
    plain.push_str(rest);
    runs.extend(Run::plain(plain));
    runs
}
/// Inline content of one line of Markdown.
pub fn runs(markdown: &str) -> Vec<Run> {
    let Parsed { comments, parts, .. } = parse(markdown, &Sources::default());
    match parts.as_slice() {
        | [Part::Block(Block::Paragraph(runs))] => runs.clone(),
        | _ if comments > 0 => Run::plain(uncommented(markdown).0.trim()),
        | _ => Run::plain(markdown.trim()),
    }
}
/// Markdown with its formulas in the elements that the Math plugin typesets, or none when it has no formulas.
pub(super) fn typeset(markdown: &str) -> Option<String> {
    let options = Options::ENABLE_MATH | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
    let found = Parser::new_ext(markdown, options)
        .into_offset_iter()
        .filter_map(|(event, range)| match event {
            | Event::DisplayMath(tex) => Some((range, "math display", tex)),
            | Event::InlineMath(tex) if !tex.is_price() => Some((range, "math", tex)),
            | _ => None,
        });
    let (text, end) = found.fold((String::new(), 0), |(mut text, end), (range, class, tex)| {
        text.push_str(markdown.get(end..range.start).unwrap_or_default());
        text.push_str(&format!("<span class=\"{class}\">"));
        // Written as references, no sign of the formula means anything to Markdown or HTML.
        tex.trim().chars().for_each(|letter| match letter.is_ascii_alphanumeric() {
            | true => text.push(letter),
            | false => text.push_str(&format!("&#{};", u32::from(letter))),
        });
        text.push_str("</span>");
        (text, range.end)
    });
    (end > 0).then(|| format!("{text}{}", markdown.get(end..).unwrap_or_default()))
}
/// HTML without its comments, and how many there were; one that never closes runs to the end.
fn uncommented(html: &str) -> (String, usize) {
    let mut pieces = html.split("<!--");
    let before = pieces.next().unwrap_or_default().to_string();
    pieces.fold((before, 0), |(mut shown, count), piece| {
        shown.push_str(piece.split_once("-->").map(|(_, after)| after).unwrap_or_default());
        (shown, count.saturating_add(1))
    })
}

#[cfg(test)]
mod tests;
