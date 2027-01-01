//! Markdown parsing into a typed node tree, heading anchors and link resolution.
use acorn_schema::planning::{LinkTarget, Plan, Portfolio};
use acorn_web::util::constants::SAFE_SCHEMES;
use alloc::collections::{BTreeMap, BTreeSet};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

/// What to do with a block between `---` lines, which holds metadata in a plan document and ordinary text in a message.
#[derive(Clone, Copy)]
pub(crate) enum FrontMatter {
    /// Draw it as Markdown.
    Shown,
    /// Leave it out.
    Skipped,
}
/// Where a Markdown link or image points once resolved against its document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Href {
    /// A heading in the shown document, by anchor.
    Anchor(String),
    /// A wiki asset owned by the plan, by wiki-relative path.
    Asset(String),
    /// An adjacent Markdown document owned by the plan, by wiki-relative path.
    Document(String),
    /// An `http`, `https` or `mailto` URL.
    External(String),
    /// A relative target that is not in the loaded wiki.
    Missing(String),
    /// Another plan or Epic, by identifier.
    Plan(String),
    /// A file outside the wiki but inside the same bucket, by bucket-relative path.
    Project(String),
    /// A target that escapes the bucket or uses another URL scheme.
    Unsafe(String),
}
/// One node of rendered Markdown; text is always drawn as text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Node {
    /// Line break inside a paragraph.
    Break,
    /// Fenced or indented code with its info string.
    CodeBlock(String, String),
    /// Inline code.
    Code(String),
    /// Emphasized children.
    Emphasis(Vec<Node>),
    /// Heading level, unique anchor and children.
    Heading(u8, String, Vec<Node>),
    /// Raw HTML, kept as literal text.
    Html(String),
    /// Image target and alternative text.
    Image(Href, String),
    /// List item children.
    Item(Vec<Node>),
    /// Link target and children.
    Link(Href, Vec<Node>),
    /// Ordered list start, or `None` for a bulleted list, and its items.
    List(Option<u64>, Vec<Node>),
    /// Paragraph children.
    Paragraph(Vec<Node>),
    /// Block quote children.
    Quote(Vec<Node>),
    /// Thematic break.
    Rule,
    /// Struck-through children.
    Strike(Vec<Node>),
    /// Strong children.
    Strong(Vec<Node>),
    /// Table header cells and body rows of cells.
    Table(Vec<Vec<Node>>, Vec<Vec<Vec<Node>>>),
    /// Task list marker; `true` when checked.
    Task(bool),
    /// Plain text.
    Text(String),
}
/// Element kinds that collect children until their end event.
enum Pending {
    CodeBlock(String),
    Emphasis,
    Heading(u8),
    Image(Href),
    Item,
    Link(Href),
    List(Option<u64>),
    Other,
    Paragraph,
    Quote,
    Root,
    Strike,
    Strong,
    Table,
    TableCell,
    TableHead,
    TableRow,
}
/// Markdown under construction: an open element and the children collected so far.
struct Open {
    children: Vec<Node>,
    tag: Pending,
}
/// Where a destination that needs no document to resolve points, or `None` for a relative path.
pub(crate) fn absolute(href: &str) -> Option<Href> {
    let trimmed = href.trim();
    let scheme = trimmed.split_once(':').map(|(name, _)| name).filter(|name| {
        !name.is_empty() && !name.contains('/') && name.chars().all(|letter| letter.is_ascii_alphanumeric() || "+.-".contains(letter))
    });
    let unsafe_text = trimmed.is_empty() || trimmed.starts_with("//") || trimmed.chars().any(char::is_control);
    match (unsafe_text, scheme, trimmed.strip_prefix('#')) {
        | (true, _, _) => Some(Href::Unsafe(trimmed.to_owned())),
        | (_, Some(scheme), _) if SAFE_SCHEMES.contains(&scheme.to_ascii_lowercase().as_str()) => Some(Href::External(trimmed.to_owned())),
        | (_, Some(_), _) => Some(Href::Unsafe(trimmed.to_owned())),
        | (_, _, Some(anchor)) => Some(Href::Anchor(anchor.to_owned())),
        | _ => None,
    }
}
/// Anchors of every heading in rendered Markdown.
pub(crate) fn anchors(nodes: &[Node]) -> BTreeSet<String> {
    nodes
        .iter()
        .flat_map(|node| match node {
            | Node::Heading(_, anchor, _) => vec![anchor.clone()],
            | Node::Item(children) | Node::List(_, children) | Node::Quote(children) => anchors(children).into_iter().collect(),
            | _ => Vec::new(),
        })
        .collect()
}
/// Cell contents of a closed table row or header.
fn cells(children: Vec<Node>) -> Vec<Vec<Node>> {
    children
        .into_iter()
        .map(|cell| match cell {
            | Node::Paragraph(content) => content,
            | other => vec![other],
        })
        .collect()
}
/// Close an element into the node it becomes; table parts merge into their table.
fn close(open: Open, seen: &mut BTreeMap<String, usize>) -> Vec<Node> {
    let Open { children, tag } = open;
    match tag {
        | Pending::CodeBlock(language) => vec![Node::CodeBlock(language, text(&children))],
        | Pending::Emphasis => vec![Node::Emphasis(children)],
        | Pending::Heading(level) => {
            let anchor = slug(&text(&children), seen);
            vec![Node::Heading(level, anchor, children)]
        }
        | Pending::Image(href) => vec![Node::Image(href, text(&children))],
        | Pending::Item => vec![Node::Item(children)],
        | Pending::Link(href) => vec![Node::Link(href, children)],
        | Pending::List(start) => vec![Node::List(start, children)],
        | Pending::Paragraph | Pending::TableCell => vec![Node::Paragraph(children)],
        | Pending::Quote => vec![Node::Quote(children)],
        | Pending::Strike => vec![Node::Strike(children)],
        | Pending::Strong => vec![Node::Strong(children)],
        | Pending::Table => {
            let (head, rows) = children.into_iter().fold((Vec::new(), Vec::new()), |(head, mut rows), node| match node {
                | Node::Table(cells, _) if head.is_empty() => (cells, rows),
                | Node::Table(_, mut body) => {
                    rows.append(&mut body);
                    (head, rows)
                }
                | _ => (head, rows),
            });
            vec![Node::Table(head, rows)]
        }
        | Pending::TableHead => vec![Node::Table(cells(children), Vec::new())],
        | Pending::TableRow => vec![Node::Table(Vec::new(), vec![cells(children)])],
        | Pending::Other | Pending::Root => children,
    }
}
fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        | HeadingLevel::H1 => 1,
        | HeadingLevel::H2 => 2,
        | HeadingLevel::H3 => 3,
        | HeadingLevel::H4 => 4,
        | HeadingLevel::H5 => 5,
        | HeadingLevel::H6 => 6,
    }
}
/// Join `relative` onto the `/`-separated `base` directory; `None` when `..` climbs above it.
fn join(base: &str, relative: &str) -> Option<String> {
    base.split('/')
        .chain(relative.split('/'))
        .filter(|component| !component.is_empty() && *component != ".")
        .try_fold(Vec::new(), |components: Vec<&str>, component| match component {
            | ".." => components.split_last().map(|(_, rest)| rest.to_vec()),
            | _ => Some(components.into_iter().chain(core::iter::once(component)).collect()),
        })
        .map(|components| components.join("/"))
}
/// Render a plan document into typed nodes, skipping front matter; links and images resolve against `document`.
pub(crate) fn markdown(text: &str, document: &str, plan: &Plan, portfolio: &Portfolio) -> Vec<Node> {
    parse(text, FrontMatter::Skipped, |href| resolve(href, document, plan, portfolio))
}
/// Render Markdown into typed nodes; `resolve` says where each link and image points.
pub(crate) fn parse(text: &str, front_matter: FrontMatter, resolve: impl Fn(&str) -> Href) -> Vec<Node> {
    let common = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let options = match front_matter {
        | FrontMatter::Shown => common,
        | FrontMatter::Skipped => common | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS,
    };
    let mut stack = vec![Open {
        children: Vec::new(),
        tag: Pending::Root,
    }];
    let mut seen = BTreeMap::<String, usize>::new();
    let mut metadata = false;
    for event in Parser::new_ext(text, options) {
        match event {
            | Event::Start(Tag::MetadataBlock(_)) => metadata = true,
            | Event::End(TagEnd::MetadataBlock(_)) => metadata = false,
            | Event::Start(tag) => {
                let pending = match tag {
                    | Tag::BlockQuote(_) => Pending::Quote,
                    | Tag::CodeBlock(CodeBlockKind::Fenced(info)) => {
                        Pending::CodeBlock(info.split_whitespace().next().unwrap_or_default().to_owned())
                    }
                    | Tag::CodeBlock(CodeBlockKind::Indented) => Pending::CodeBlock(String::new()),
                    | Tag::Emphasis => Pending::Emphasis,
                    | Tag::Heading { level, .. } => Pending::Heading(heading_level(level)),
                    | Tag::Image { dest_url, .. } => Pending::Image(resolve(&dest_url)),
                    | Tag::Item => Pending::Item,
                    | Tag::Link { dest_url, .. } => Pending::Link(resolve(&dest_url)),
                    | Tag::List(start) => Pending::List(start),
                    | Tag::Paragraph => Pending::Paragraph,
                    | Tag::Strikethrough => Pending::Strike,
                    | Tag::Strong => Pending::Strong,
                    | Tag::Table(_) => Pending::Table,
                    | Tag::TableCell => Pending::TableCell,
                    | Tag::TableHead => Pending::TableHead,
                    | Tag::TableRow => Pending::TableRow,
                    | _ => Pending::Other,
                };
                stack.push(Open {
                    children: Vec::new(),
                    tag: pending,
                });
            }
            | Event::End(_) => {
                let closed = stack.pop();
                let node = closed.map(|open| close(open, &mut seen));
                let parent = stack.last_mut();
                if let (Some(parent), Some(nodes)) = (parent, node) {
                    parent.children.extend(nodes);
                }
            }
            | Event::Code(code) => push(&mut stack, Node::Code(code.into_string())),
            | Event::HardBreak => push(&mut stack, Node::Break),
            | Event::Html(html) | Event::InlineHtml(html) => push(&mut stack, Node::Html(html.into_string())),
            | Event::Rule => push(&mut stack, Node::Rule),
            | Event::SoftBreak => push(&mut stack, Node::Text(" ".into())),
            | Event::TaskListMarker(checked) => push(&mut stack, Node::Task(checked)),
            | Event::Text(text) if !metadata => push(&mut stack, Node::Text(text.into_string())),
            | _ => {}
        }
    }
    stack.into_iter().next().map(|root| root.children).unwrap_or_default()
}
fn push(stack: &mut [Open], node: Node) {
    if let Some(open) = stack.last_mut() {
        open.children.push(node);
    }
}
/// Resolve a relative destination against the document's folder inside the plan's wiki root.
fn relative(href: &str, document: &str, plan: &Plan, portfolio: &Portfolio) -> Href {
    let path = href.split_once('#').map_or(href, |(path, _)| path);
    let folder = document.rsplit_once('/').map(|(folder, _)| folder).unwrap_or_default();
    let joined = join(&format!("{}/{folder}", plan.root), path);
    let inside = joined
        .as_deref()
        .and_then(|joined| joined.strip_prefix(&format!("{}/", plan.root)))
        .map(str::to_owned);
    let same_wiki = |other: &&Plan| other.root == plan.root && other.bucket == plan.bucket;
    let owner = inside.as_deref().and_then(|inside| {
        let index = format!("{inside}/index.md");
        portfolio
            .plans
            .iter()
            .filter(same_wiki)
            .find(|other| other.path == inside || other.path == index)
    });
    match (joined, inside, owner) {
        | (None, _, _) => Href::Unsafe(href.to_owned()),
        | (_, _, Some(owner)) => Href::Plan(owner.id.to_string()),
        | (_, Some(inside), None) if plan.documents.contains(&inside) => Href::Document(inside),
        | (_, Some(inside), None) if plan.assets.iter().any(|asset| asset.path == inside) => Href::Asset(inside),
        | (_, Some(_), None) => Href::Missing(href.to_owned()),
        | (Some(outside), None, None) => Href::Project(outside),
    }
}
/// Resolve a Markdown destination written in `document`, a wiki-relative path of `plan`'s wiki.
pub(crate) fn resolve(href: &str, document: &str, plan: &Plan, portfolio: &Portfolio) -> Href {
    let entry = (document == plan.path)
        .then(|| plan.links.iter().find(|link| link.href == href))
        .flatten();
    absolute(href).unwrap_or_else(|| {
        let trimmed = href.trim();
        entry.map_or_else(|| relative(trimmed, document, plan, portfolio), |link| target(&link.target, trimmed))
    })
}
/// Unique heading anchor in the GitHub style: lowercase letters, digits, `-` and `_`, spaces as `-`.
pub(crate) fn slug(text: &str, seen: &mut BTreeMap<String, usize>) -> String {
    let base = text
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|letter| match letter {
            | ' ' => Some('-'),
            | '-' | '_' => Some(letter),
            | _ if letter.is_alphanumeric() => Some(letter),
            | _ => None,
        })
        .collect::<String>();
    let count = seen.entry(base.clone()).or_insert(0);
    let anchor = if *count == 0 { base.clone() } else { format!("{base}-{count}") };
    *count = count.saturating_add(1);
    anchor
}
/// The resolved target the parser recorded for an entrypoint link.
fn target(target: &LinkTarget, href: &str) -> Href {
    match target {
        | LinkTarget::Asset { path } => Href::Asset(path.clone()),
        | LinkTarget::Document { path } => Href::Document(path.clone()),
        | LinkTarget::Epic { id, .. } | LinkTarget::Plan { id, .. } => Href::Plan(id.to_string()),
        | LinkTarget::Project { path } => Href::Project(path.clone()),
        | LinkTarget::Unresolved => Href::Missing(href.to_owned()),
        | LinkTarget::External { .. } | LinkTarget::Unsafe => Href::Unsafe(href.to_owned()),
    }
}
/// Text content of nodes, for anchors and alternative text.
pub(crate) fn text(nodes: &[Node]) -> String {
    nodes
        .iter()
        .map(|node| match node {
            | Node::Code(text) | Node::Text(text) => text.clone(),
            | Node::Emphasis(children)
            | Node::Heading(_, _, children)
            | Node::Link(_, children)
            | Node::Paragraph(children)
            | Node::Strike(children)
            | Node::Strong(children) => text(children),
            | Node::Image(_, alt) => alt.clone(),
            | _ => String::new(),
        })
        .collect()
}
