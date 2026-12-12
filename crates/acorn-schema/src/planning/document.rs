//! Markdown documents, lines, and diagnostic origins inside one wiki root.
use super::DiagnosticCode;
use crate::bucket::Bucket;
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::util::frontmatter_and_body;
use acorn_core::{Diagnostic, Severity};
use core::iter::once;
use serde_json::{Map, Value};

/// Parsed Markdown document inside a wiki root, with CRLF and a leading byte order mark normalized away.
pub(super) struct Document {
    /// Markdown after the front matter.
    pub body: String,
    /// One-based line where [`Document::body`] starts.
    pub body_line: usize,
    /// Front matter decoding diagnostics.
    pub diagnostics: Vec<Diagnostic>,
    /// Decoded front matter, when present and a mapping.
    pub frontmatter: Option<Map<String, Value>>,
    /// Wiki-relative path.
    pub path: String,
    /// Normalized full text.
    pub text: String,
}
/// One Markdown line and whether it is inside a fenced code block.
#[derive(Clone, Copy)]
pub(super) struct Line<'a> {
    /// Whether the line is a fence or inside a fenced block.
    pub fenced: bool,
    /// One-based line number.
    pub number: usize,
    /// Line text without its newline.
    pub text: &'a str,
}
/// Bucket and bucket-relative path that locate diagnostics.
#[derive(Clone, Copy)]
pub(super) struct Origin<'a> {
    /// Bucket that supplied the file.
    pub bucket: Option<&'a Bucket>,
    /// Bucket-relative path.
    pub path: &'a str,
}
impl Document {
    /// Lines of [`Document::body`] with fenced code marked.
    pub fn body_lines(&self) -> Vec<Line<'_>> {
        self.body
            .split('\n')
            .enumerate()
            .scan(None::<(char, usize)>, |fence, (index, text)| {
                let marker = fence_marker(text);
                let (fenced, next) = match (*fence, marker) {
                    | (None, Some((character, length, _))) => (true, Some((character, length))),
                    | (Some((open, minimum)), Some((character, length, true))) if character == open && length >= minimum => (true, None),
                    | (Some(open), _) => (true, Some(open)),
                    | (None, None) => (false, None),
                };
                *fence = next;
                Some(Line {
                    fenced,
                    number: self.body_line.saturating_add(index),
                    text,
                })
            })
            .collect()
    }
    /// Whether the front matter declares a plan: `type: Plan`, or a usable title and no type.
    pub fn is_plan(&self) -> bool {
        self.frontmatter.as_ref().is_some_and(|fields| match fields.get("type") {
            | Some(Value::String(kind)) => kind.eq_ignore_ascii_case("plan"),
            | Some(_) => false,
            | None => matches!(fields.get("title"), Some(Value::String(title)) if !title.trim().is_empty()),
        })
    }
    /// One-based line of a front matter key, when present.
    pub fn key_line(&self, key: &str) -> Option<usize> {
        let yaml = format!("{key}:");
        let toml = format!("{key} =");
        self.text
            .split('\n')
            .take(self.body_line.saturating_sub(1))
            .position(|line| line.starts_with(&yaml) || line.starts_with(&toml))
            .map(|index| index.saturating_add(1))
    }
    /// Split YAML (`---`) or TOML (`+++`) front matter from Markdown and decode it.
    pub fn new(origin: Origin<'_>, path: String, raw: &str) -> Self {
        let text = raw.strip_prefix('\u{feff}').unwrap_or(raw).replace("\r\n", "\n");
        let (split, body) = frontmatter_and_body(&text);
        let decoded = split.as_ref().map(|(format, header)| format.decode_frontmatter(header));
        let (frontmatter, diagnostics) = match decoded {
            | Some(Ok(Value::Object(fields))) => (Some(fields), Vec::new()),
            | Some(Ok(_)) => (None, vec![origin.invalid_yaml("Front matter must be a mapping".to_string())]),
            | Some(Err(error)) => (None, vec![origin.invalid_yaml(format!("Front matter parse error: {error}"))]),
            | None => (None, Vec::new()),
        };
        let (body, body_line) = match split {
            | Some(_) => {
                let offset = text.len().saturating_sub(body.len());
                let line = text.get(..offset).unwrap_or_default().matches('\n').count().saturating_add(1);
                (body, line)
            }
            | None => (text.clone(), 1),
        };
        Self {
            body,
            body_line,
            diagnostics,
            frontmatter,
            path,
            text,
        }
    }
}
impl Origin<'_> {
    fn invalid_yaml(&self, message: String) -> Diagnostic {
        self.report(DiagnosticCode::InvalidYaml, Severity::Error, Some(1), message)
    }
    /// Attach this origin's bucket and path to a diagnostic.
    pub fn locate(&self, diagnostic: Diagnostic) -> Diagnostic {
        diagnostic
            .with_source(self.bucket.map(|bucket| bucket.name.clone()))
            .with_path(Some(self.path.to_string()))
    }
    /// Create a located diagnostic.
    pub fn report(&self, code: DiagnosticCode, severity: Severity, line: Option<usize>, message: String) -> Diagnostic {
        self.locate(code.diagnostic(severity, message).with_line(line))
    }
}
fn fence_marker(text: &str) -> Option<(char, usize, bool)> {
    let trimmed = text.trim_start();
    trimmed
        .chars()
        .next()
        .filter(|character| *character == '`' || *character == '~')
        .and_then(|character| {
            let length = trimmed.chars().take_while(|candidate| *candidate == character).count();
            let rest = trimmed.get(length..).unwrap_or_default();
            (length >= 3).then_some((character, length, rest.trim().is_empty()))
        })
}

/// Split lines at unfenced headings that start with `marker`; the first entry holds lines before any heading.
pub(super) fn split_headings<'s, 'a>(lines: &'s [Line<'a>], marker: &str) -> Vec<(Option<&'s Line<'a>>, &'s [Line<'a>])> {
    let starts: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, line)| !line.fenced && line.text.starts_with(marker))
        .map(|(index, _)| index)
        .collect();
    let first = starts.first().copied().unwrap_or(lines.len());
    let lead = (None, lines.get(..first).unwrap_or_default());
    let headed = starts.iter().enumerate().map(|(position, start)| {
        let end = starts.get(position.saturating_add(1)).copied().unwrap_or(lines.len());
        (lines.get(*start), lines.get(start.saturating_add(1)..end).unwrap_or_default())
    });
    once(lead).chain(headed).collect()
}
/// Join lines back into Markdown.
pub(super) fn text(lines: &[Line<'_>]) -> String {
    lines.iter().map(|line| line.text).collect::<Vec<_>>().join("\n")
}
