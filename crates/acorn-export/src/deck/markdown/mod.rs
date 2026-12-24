//! Markdown as typed slide content, without raw HTML, unsafe links or image requests.
use super::diagram::{Language, Sources};
use super::{Block, Fact, Href, Item, Part, Run, Style};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use core::mem;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd};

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
            | Event::DisplayMath(text) | Event::InlineMath(text) | Event::Text(text) => self.text(&text, None),
        }
    }
    fn fence(&mut self, sources: &Sources) {
        if let Some((info, text)) = self.code.take() {
            self.flush_list();
            let request = Language::from_info(&info).and_then(|language| sources.request(language, &text));
            self.parts
                .push(request.map_or_else(|| Part::Block(Block::Code(text.trim_end().to_string())), Part::Diagram));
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
/// Parse Markdown into slide content; `sources` names the diagrams of the document it belongs to.
pub fn parse(markdown: &str, sources: &Sources) -> Parsed {
    let options = Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS;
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
/// Inline content of one line of Markdown.
pub fn runs(markdown: &str) -> Vec<Run> {
    let Parsed { comments, parts, .. } = parse(markdown, &Sources::default());
    match parts.as_slice() {
        | [Part::Block(Block::Paragraph(runs))] => runs.clone(),
        | _ if comments > 0 => Run::plain(uncommented(markdown).0.trim()),
        | _ => Run::plain(markdown.trim()),
    }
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
/// HTML without its comments, and how many there were; one that never closes runs to the end.
fn uncommented(html: &str) -> (String, usize) {
    let mut pieces = html.split("<!--");
    let before = pieces.next().unwrap_or_default().to_string();
    pieces.fold((before, 0), |(shown, count), piece| {
        let after = piece.split_once("-->").map(|(_, after)| after).unwrap_or_default();
        (shown + after, count.saturating_add(1))
    })
}
/// Fenced diagram sources in reading order, each with its nearest heading.
pub(crate) fn fences(markdown: &str, heading: &str) -> Vec<(Language, String, String)> {
    let parser = Parser::new_ext(markdown, Options::ENABLE_TABLES);
    let start = (vec![], heading.to_string(), None::<(String, String)>, None::<String>);
    let (found, ..) = parser.fold(start, |(mut found, mut heading, mut code, mut open), event| {
        match event {
            | Event::Start(Tag::Heading { .. }) => open = Some(String::new()),
            | Event::End(TagEnd::Heading(_)) => heading = open.take().unwrap_or(heading.clone()),
            | Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => code = Some((info.to_string(), String::new())),
            | Event::End(TagEnd::CodeBlock) => {
                let fence = code
                    .take()
                    .and_then(|(info, text)| Language::from_info(&info).map(|language| (language, text)));
                found.extend(fence.map(|(language, text)| (language, text, heading.clone())));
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

#[cfg(test)]
mod tests;
