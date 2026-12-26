//! RevealJS plugins of a presentation: the built-in ones, and files a person adds.
use super::reveal::RuntimeFile;
use super::{markdown, Block, ChartKind, Deck, DeckError, Style};
use crate::util::constants::{FIXED_SETTINGS, JAVASCRIPT_WORDS, KNOWN_GLOBALS_SCRIPT, MAX_PLUGIN_BYTES, PLUGIN_SETTINGS, START_SCRIPT};
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use alloc::collections::BTreeSet;
use derive_more::Display;
use serde_json::{Map, Value};
use strum::{EnumIter, IntoEnumIterator};

/// A plugin that ships with ACORN, in the order they start: Markdown first, because others work on what it makes.
///
/// Read backwards, the ones an audience sees come first, which is the order pickers use.
#[derive(Clone, Copy, Debug, Display, EnumIter, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Plugin {
    /// Shows the Markdown slides of a slide template, with fragments.
    #[display("markdown")]
    Markdown,
    /// Colours source code by its language.
    #[display("highlight")]
    Highlight,
    /// Typesets formulas.
    #[display("math")]
    Math,
    /// Draws charts from their tables.
    #[display("tablechart")]
    Tablechart,
    /// Walks through the phases of a plan.
    #[display("sequence")]
    Sequence,
    /// Shows a reference where a slide names it.
    #[display("references")]
    References,
    /// Explains abbreviations and terms.
    #[display("glossary")]
    Glossary,
    /// Copies source code to the clipboard.
    #[display("copycode")]
    Copycode,
    /// Magnifies the part of a slide that is clicked.
    #[display("zoom")]
    Zoom,
    /// Turns the mouse pointer into a red dot.
    #[display("pointer")]
    Pointer,
    /// Finds text in the slides.
    #[display("search")]
    Search,
    /// Shows a dot for each slide below a topic.
    #[display("verticator")]
    Verticator,
    /// Names the topics in a bar above the slides.
    #[display("simplemenu")]
    Simplemenu,
    /// Lists the slides.
    #[display("menu")]
    Menu,
}
/// What a place in a script is part of.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Syntax {
    /// A set of letters in a pattern, where a slash does not end it.
    Class,
    Code,
    /// A comment to the end of its line.
    Line,
    /// A comment between marks.
    Note,
    /// A regular expression.
    Pattern,
    /// A string, by the mark that ends it.
    Text(char),
}
/// Plugins from files a person adds, with their styles and settings.
///
/// The scripts run in the presentation. Its content security policy keeps them, as it keeps every script, from fetching
/// or sending anything.
/// ### Example
/// ```rust
/// use acorn_export::deck::Extension;
///
/// let script = "window.RevealClock = { id: 'clock', init: () => {} };";
/// assert!(Extension::supplied(&[("clock.js", script)]).is_ok());
/// assert!(Extension::supplied(&[("clock.txt", script)]).is_err());
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Extension {
    /// Global names of the plugins, when a settings file gives them.
    globals: Vec<String>,
    names: Vec<String>,
    pub(super) scripts: Vec<String>,
    settings: Map<String, Value>,
    pub(super) styles: Vec<String>,
}
/// The plugins a presentation may use.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Plugins {
    /// Built-in plugins, each written only when the deck has something for it.
    pub builtin: BTreeSet<Plugin>,
    /// Added files.
    pub extension: Extension,
}
impl Extension {
    /// Whether no file was added.
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
    /// Names of the added files.
    pub fn names(&self) -> &[String] {
        &self.names
    }
    /// Read plugin files by name and text: scripts, style sheets, and JSON settings for RevealJS.
    ///
    /// Scripts run in the given order.
    /// A settings file is an object merged into the RevealJS configuration;
    /// its `plugins` may list the global names of the plugins when they cannot be told from the scripts.
    pub fn supplied<N: AsRef<str>, T: AsRef<str>>(files: &[(N, T)]) -> Result<Self, DeckError> {
        let size: usize = files.iter().map(|(_, text)| text.as_ref().len()).sum();
        let read = match size > MAX_PLUGIN_BYTES {
            | true => Err(format!("The plugin files are {size} bytes, over the {MAX_PLUGIN_BYTES}-byte limit")),
            | false => {
                let mut files = files.iter();
                files.try_fold(Self::default(), |extension, (name, text)| extension.with(name.as_ref(), text.as_ref()))
            }
        };
        read.map_err(DeckError::Plugin)
    }
    fn with(mut self, name: &str, text: &str) -> Result<Self, String> {
        let kind = name.rsplit_once('.').map(|(_, kind)| kind.to_ascii_lowercase()).unwrap_or_default();
        // A browser reads line ends as one letter, and compares a script's hash after that.
        let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
        let text = text.as_str();
        let module = || {
            Err(format!(
                "{name} is an ES module; add the plugin's browser build instead, often called UMD"
            ))
        };
        let added = match kind.as_str() {
            | "css" => {
                self.styles.push(text.replace("</", "<\\/"));
                Ok(())
            }
            | "js" if is_module(text) => module(),
            | "js" => {
                // Inside a script element these would end it early or change where it ends.
                self.scripts.push(inert(text));
                Ok(())
            }
            | "json" => self.configure(name, text),
            | "mjs" => module(),
            | _ => Err(format!("{name} is not a plugin file; add .js, .css or .json files")),
        };
        added.map(|()| {
            self.names.push(name.to_string());
            self
        })
    }
    fn configure(&mut self, name: &str, text: &str) -> Result<(), String> {
        let read = serde_json::from_str::<Map<String, Value>>(text).map_err(|error| format!("{name} is not a JSON object of settings: {error}"));
        read.and_then(|mut settings| {
            let listed = settings.remove("plugins").unwrap_or_else(|| Value::Array(Vec::new()));
            let globals = serde_json::from_value::<Vec<String>>(listed).ok();
            let globals = globals.filter(|names| names.iter().all(|name| is_identifier(name)));
            let fixed = settings.keys().find(|key| FIXED_SETTINGS.contains(&key.as_str())).cloned();
            match (globals, fixed) {
                | (Some(globals), None) => {
                    self.globals.extend(globals);
                    self.settings.extend(settings);
                    Ok(())
                }
                | (_, Some(key)) => Err(format!("{name}: ACORN sets `{key}` itself, so remove it")),
                | (None, None) => {
                    let example = r#"["RevealMenu"]"#;
                    Err(format!("{name}: `plugins` must list the global names of plugins, such as {example}"))
                }
            }
        })
    }
}
impl core::str::FromStr for Plugin {
    type Err = DeckError;
    fn from_str(value: &str) -> Result<Self, DeckError> {
        let valid = Self::iter().map(|plugin| plugin.to_string()).collect::<Vec<_>>().join(", ");
        let found = Self::iter().find(|plugin| plugin.to_string() == value);
        found.ok_or_else(|| DeckError::Plugin(format!("Unknown plugin `{value}`; use one or more of: {valid}")))
    }
}
impl Plugin {
    /// What the plugin does, for a picker.
    pub const fn description(self) -> &'static str {
        match self {
            | Self::Copycode => "A button that copies source code.",
            | Self::Glossary => "Explains abbreviations you point at.",
            | Self::Highlight => "Colors source code that names its language.",
            | Self::Markdown => "Slides you write in your own template, with steps.",
            | Self::Math => "Typesets formulas between dollar signs.",
            | Self::Menu => "A list of slides to jump to.",
            | Self::Pointer => "A red dot in place of the mouse pointer.",
            | Self::References => "Shows a publication where a slide cites it.",
            | Self::Search => "Finds text in the slides.",
            | Self::Sequence => "Walks through the phases of a plan.",
            | Self::Simplemenu => "A bar of 3 to 10 topics above the slides.",
            | Self::Tablechart => "Draws charts from portfolio numbers.",
            | Self::Verticator => "Shows how many slides are below a topic.",
            | Self::Zoom => "Magnifies where you click. On Linux, hold Ctrl instead.",
        }
    }
    /// Files the plugin is made of.
    pub(super) const fn files(self) -> &'static [RuntimeFile] {
        match self {
            | Self::Copycode => &[RuntimeFile::CopycodeScript, RuntimeFile::CopycodeStyle],
            | Self::Glossary => &[RuntimeFile::GlossaryScript],
            | Self::Highlight => &[RuntimeFile::Highlight],
            | Self::Markdown => &[RuntimeFile::Markdown],
            | Self::Math => &[RuntimeFile::KatexScript, RuntimeFile::KatexStyle],
            | Self::Menu => &[RuntimeFile::MenuScript, RuntimeFile::MenuStyle],
            | Self::Pointer => &[RuntimeFile::PointerScript, RuntimeFile::PointerStyle],
            | Self::References => &[],
            | Self::Search => &[RuntimeFile::Search],
            | Self::Sequence => &[RuntimeFile::SequenceScript],
            | Self::Simplemenu => &[RuntimeFile::SimplemenuScript, RuntimeFile::SimplemenuStyle],
            | Self::Tablechart => &[RuntimeFile::TablechartScript, RuntimeFile::TablechartStyle],
            | Self::Verticator => &[RuntimeFile::VerticatorScript, RuntimeFile::VerticatorStyle],
            | Self::Zoom => &[RuntimeFile::Zoom],
        }
    }
    /// Global name the plugin's file defines.
    pub(super) const fn global(self) -> &'static str {
        match self {
            | Self::Copycode => "CopyCode",
            | Self::Glossary => "RevealGlossary",
            | Self::Highlight => "RevealHighlight",
            | Self::Markdown => "RevealMarkdown",
            | Self::Math => "RevealKatex",
            | Self::Menu => "RevealMenu",
            | Self::Pointer => "RevealPointer",
            | Self::References => "RevealReferences",
            | Self::Search => "RevealSearch",
            | Self::Sequence => "RevealSequence",
            | Self::Simplemenu => "Simplemenu",
            | Self::Tablechart => "Tablechart",
            | Self::Verticator => "Verticator",
            | Self::Zoom => "RevealZoom",
        }
    }
    /// Whether the deck has something for the plugin to do.
    fn is_used(self, deck: &Deck) -> bool {
        let formulas = |block: &Block| match block {
            | Block::Markdown(text) => markdown::typeset(text).is_some(),
            | _ => block.runs().iter().any(|run| matches!(run.style, Style::Formula | Style::Math)),
        };
        let mut blocks = deck.slides.iter().flat_map(|slide| &slide.panels).flat_map(|panel| &panel.blocks);
        match self {
            | Self::Copycode => blocks.any(|block| matches!(block, Block::Code { .. } | Block::Markdown(_))),
            | Self::Glossary => !deck.glossary.is_empty(),
            | Self::Highlight => blocks.any(|block| matches!(block, Block::Code { language: Some(_), .. } | Block::Markdown(_))),
            | Self::Markdown => blocks.any(|block| matches!(block, Block::Markdown(_))),
            | Self::Math => blocks.any(formulas),
            | Self::References => blocks.any(|block| matches!(block, Block::References(_))),
            | Self::Sequence => blocks.any(|block| matches!(block, Block::Steps(steps) if steps.len() > 1)),
            | Self::Simplemenu => (3..=10).contains(&deck.topics().count()),
            | Self::Tablechart => blocks.any(|block| matches!(block, Block::Chart(chart) if chart.kind != ChartKind::Rose)),
            | Self::Verticator => deck.topics().any(|topic| topic.len() > 1),
            | Self::Menu => deck.slides.len() > 1,
            | Self::Pointer | Self::Search | Self::Zoom => true,
        }
    }
    /// Name of the plugin's icon in pickers.
    pub const fn icon(self) -> &'static str {
        match self {
            | Self::Copycode => "copy",
            | Self::Glossary => "book",
            | Self::Highlight => "code",
            | Self::Markdown => "markdown",
            | Self::Math => "formula",
            | Self::Menu => "list",
            | Self::Pointer => "pointer",
            | Self::References => "bookmark",
            | Self::Search => "search",
            | Self::Sequence => "flag",
            | Self::Simplemenu => "columns",
            | Self::Tablechart => "chart",
            | Self::Verticator => "dots",
            | Self::Zoom => "zoom-in",
        }
    }
    /// The key, or click with a key held, that uses the plugin.
    pub const fn shortcut(self) -> Option<&'static str> {
        match self {
            | Self::Menu => Some("M"),
            | Self::Pointer => Some("Q"),
            | Self::Search => Some("Ctrl+Shift+F"),
            | Self::Zoom => Some("Alt+click"),
            | _ => None,
        }
    }
    /// Name shown in pickers.
    pub const fn title(self) -> &'static str {
        match self {
            | Self::Copycode => "Copy code",
            | Self::Glossary => "Glossary",
            | Self::Highlight => "Code highlighting",
            | Self::Markdown => "Markdown",
            | Self::Math => "Math",
            | Self::Menu => "Slide menu",
            | Self::Pointer => "Laser pointer",
            | Self::References => "References",
            | Self::Search => "Search",
            | Self::Sequence => "Phase steps",
            | Self::Simplemenu => "Topic bar",
            | Self::Tablechart => "Charts",
            | Self::Verticator => "Detail dots",
            | Self::Zoom => "Zoom",
        }
    }
}
impl Default for Plugins {
    /// Every built-in plugin but the topic bar, which takes room from the slides, and no added files.
    fn default() -> Self {
        Self {
            builtin: Plugin::iter().filter(|plugin| *plugin != Plugin::Simplemenu).collect(),
            extension: Extension::default(),
        }
    }
}
impl Plugins {
    /// Every built-in plugin, also the topic bar, and no added files.
    pub fn all() -> Self {
        Self {
            builtin: Plugin::iter().collect(),
            extension: Extension::default(),
        }
    }
    /// The script that notes what is there before added scripts run, given the global names of the built-in plugins.
    pub(super) fn known(builtin: &[&str]) -> String {
        format!("{KNOWN_GLOBALS_SCRIPT}\nwindow.deckBuiltin = new Map([{}]);", pairs(builtin))
    }
    /// No plugins.
    pub fn none() -> Self {
        Self {
            builtin: BTreeSet::new(),
            extension: Extension::default(),
        }
    }
    /// The script that starts the presentation, given the global names of the built-in plugins it uses.
    pub(super) fn start(&self, builtin: &[&str]) -> String {
        let named = self
            .extension
            .globals
            .iter()
            .map(|name| format!("[\"{name}\",typeof {name}===\"undefined\"?undefined:{name}]"));
        let mut settings = self.extension.settings.clone();
        let read = |text: &str| serde_json::from_str::<Map<String, Value>>(text).unwrap_or_default();
        read(PLUGIN_SETTINGS).into_iter().for_each(|(key, value)| {
            let changed = settings.entry(key).or_insert_with(|| value.clone());
            // A person who changes one setting of a built-in plugin keeps the others.
            if let (Value::Object(changed), Value::Object(defaults)) = (changed, value) {
                defaults.into_iter().for_each(|(name, value)| {
                    changed.entry(name).or_insert(value);
                });
            }
        });
        let own = serde_json::json!({
            "center": false, "display": "flex", "height": 720, "margin": 0, "width": 1280,
        });
        settings.extend(own.as_object().cloned().unwrap_or_default());
        let settings = Value::Object(settings).to_string().replace('<', "\\u003c");
        format!(
            "{}({settings}, [{}], [{}]);",
            START_SCRIPT.trim_end(),
            pairs(builtin),
            named.collect::<Vec<_>>().join(",")
        )
    }
    /// Built-in plugins that are allowed and have something to do in the deck.
    pub fn used(&self, deck: &Deck) -> Vec<Plugin> {
        self.builtin.iter().copied().filter(|plugin| plugin.is_used(deck)).collect()
    }
}
/// Script text that cannot end the element it is written in; inside strings and patterns the added backslash is ignored.
fn inert(script: &str) -> String {
    let mut out = String::with_capacity(script.len());
    let mut rest = script;
    while let Some(index) = rest.find('<') {
        let (before, after) = rest.split_at(index);
        out.push_str(before);
        let tail = after.strip_prefix('<').unwrap_or_default();
        let starts = |name: &str| tail.get(..name.len()).is_some_and(|start| start.eq_ignore_ascii_case(name));
        out.push('<');
        if starts("/script") || starts("!--") {
            out.push('\\');
        }
        rest = tail;
    }
    out.push_str(rest);
    out
}
/// Whether text is a plain JavaScript name that something can have.
fn is_identifier(name: &str) -> bool {
    let start = |letter: char| letter.is_ascii_alphabetic() || letter == '_' || letter == '$';
    let plain = name.starts_with(start) && name.chars().all(|letter| start(letter) || letter.is_ascii_digit());
    plain && !JAVASCRIPT_WORDS.contains(&name)
}
/// Whether a script has a top-level `import` or `export`, which a classic script cannot run.
fn is_module(script: &str) -> bool {
    let exports = ["export default", "export {", "export{", "export const ", "export function "];
    let exported = |statement: &str| exports.iter().any(|start| statement.starts_with(start));
    let imported = |statement: &str| {
        let rest = statement.strip_prefix("import");
        rest.is_some_and(|rest| rest.starts_with([' ', '{', '*', '"', '\'']) && rest.contains(['"', '\'']))
    };
    let script = statements(script);
    // A minifier may leave no line end before an export.
    script.split(['\n', ';', '}']).map(str::trim_start).any(exported) || script.split(['\n', ';']).map(str::trim_start).any(imported)
}
/// Global names with what they stand for, as JavaScript entries.
fn pairs(globals: &[&str]) -> String {
    globals.iter().map(|name| format!("[\"{name}\",{name}]")).collect::<Vec<_>>().join(",")
}
/// Whether a slash after this code starts a regular expression, and does not divide.
fn starts_pattern(code: &str) -> bool {
    let code = code.trim_end();
    let mut words = code.rsplit(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_' && letter != '$');
    let word = words.next().unwrap_or_default();
    let keyword = [
        "case",
        "delete",
        "do",
        "else",
        "in",
        "instanceof",
        "new",
        "of",
        "return",
        "throw",
        "typeof",
        "void",
    ]
    .contains(&word);
    code.is_empty()
        || keyword
        || code.ends_with([
            '(', ',', '=', ':', '[', '!', '&', '|', '?', '{', ';', '+', '-', '*', '%', '~', '^', '<', '>',
        ])
}
/// The code of a script, without its comments and what its strings and patterns say.
fn statements(script: &str) -> String {
    let mut code = String::with_capacity(script.len());
    // Open braces in each value that a template string has open.
    let mut values: Vec<usize> = Vec::new();
    let mut place = Syntax::Code;
    let mut letters = script.chars().peekable();
    while let Some(letter) = letters.next() {
        let next = letters.peek().copied();
        let (now, kept, skipped) = match (place, letter, next) {
            | (Syntax::Code, '/', Some('/')) => (Syntax::Line, false, false),
            | (Syntax::Code, '/', Some('*')) => (Syntax::Note, false, true),
            | (Syntax::Code, '/', _) if starts_pattern(&code) => (Syntax::Pattern, true, false),
            | (Syntax::Code, '"' | '\'' | '`', _) => (Syntax::Text(letter), true, false),
            | (Syntax::Code, '{', _) => {
                if let Some(open) = values.last_mut() {
                    *open = open.saturating_add(1);
                }
                (Syntax::Code, true, false)
            }
            | (Syntax::Code, '}', _) if values.last() == Some(&0) => {
                values.pop();
                (Syntax::Text('`'), false, false)
            }
            | (Syntax::Code, '}', _) => {
                if let Some(open) = values.last_mut() {
                    *open = open.saturating_sub(1);
                }
                (Syntax::Code, true, false)
            }
            | (Syntax::Note, '*', Some('/')) => (Syntax::Code, false, true),
            | (Syntax::Text(_) | Syntax::Pattern | Syntax::Class, '\\', _) => (place, false, true),
            | (Syntax::Text('`'), '$', Some('{')) => {
                values.push(0);
                (Syntax::Code, false, true)
            }
            | (Syntax::Text(mark), _, _) if letter == mark => (Syntax::Code, true, false),
            | (Syntax::Text('`'), _, _) => (place, false, false),
            | (Syntax::Pattern, '[', _) => (Syntax::Class, false, false),
            | (Syntax::Class, ']', _) => (Syntax::Pattern, false, false),
            // Only comments between marks and template strings go on after a line end.
            | (Syntax::Pattern, '/', _) | (Syntax::Class | Syntax::Line | Syntax::Pattern | Syntax::Text(_), '\n', _) => (Syntax::Code, true, false),
            | _ => (place, place == Syntax::Code, false),
        };
        place = now;
        if kept {
            code.push(letter);
        }
        if skipped {
            letters.next();
        }
    }
    code
}

#[cfg(test)]
mod tests;
