use crate::{DiffError, Limit, MissingNewlineHint, UnifiedDiffOptions};
use alloc::{
    borrow::Cow,
    string::{String, ToString},
};
use core::fmt::{self, Write as _};
use similar::TextDiff;

/// Forwards text to a sink until the next segment would pass `maximum` bytes.
struct BoundedWriter<'sink, W: ?Sized> {
    exceeded: bool,
    maximum: usize,
    sink: &'sink mut W,
    written: usize,
}
/// Displays a label with every backslash and control character replaced by a printable escape.
struct EscapedLabel<'label>(&'label str);
impl<W: fmt::Write + ?Sized> fmt::Write for BoundedWriter<'_, W> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let written = self.written.saturating_add(text.len());
        self.exceeded = written > self.maximum;
        match self.exceeded {
            | true => Err(fmt::Error),
            | false => {
                self.written = written;
                self.sink.write_str(text)
            }
        }
    }
}
impl fmt::Display for EscapedLabel<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.chars().try_for_each(|character| match character {
            | '\\' => formatter.write_str("\\\\"),
            | '\t' => formatter.write_str("\\t"),
            | '\n' => formatter.write_str("\\n"),
            | '\r' => formatter.write_str("\\r"),
            | '\0'..='\u{1f}' | '\u{7f}' => write!(formatter, "\\x{:02x}", u32::from(character)),
            | '\u{80}'..='\u{9f}' => write!(formatter, "\\u{{{:02x}}}", u32::from(character)),
            | _ => formatter.write_char(character),
        })
    }
}
impl UnifiedDiffOptions {
    /// Renders a unified line diff of `before` and `after` into a new string within these limits.
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::LimitExceeded`] when an input or the rendered text exceeds a configured ceiling. No partial
    /// output is returned.
    ///
    /// ```
    /// use acorn_diff::{DiffError, Limit, UnifiedDiffOptions};
    ///
    /// let options = UnifiedDiffOptions::new().with_context_radius(0);
    /// let output = options.diff("a\nb\n", "a\nc\n", "a/file", "b/file").expect("small inputs fit");
    /// assert_eq!(output, "--- a/file\n+++ b/file\n@@ -2 +2 @@\n-b\n+c\n");
    /// let error = options.with_max_lines(1).diff("a\nb\n", "a\nc\n", "a/file", "b/file").expect_err("two lines");
    /// assert_eq!(error, DiffError::LimitExceeded { limit: Limit::Lines, maximum: 1 });
    /// ```
    pub fn diff(&self, before: &str, after: &str, before_label: &str, after_label: &str) -> Result<String, DiffError> {
        let mut output = String::new();
        self.write(before, after, before_label, after_label, &mut output).map(|()| output)
    }
    /// Streams a unified line diff of `before` and `after` into `sink` within these limits.
    ///
    /// Labels are escaped onto one physical line: backslash becomes `\\`, tab, line feed and carriage return become
    /// `\t`, `\n` and `\r`, other C0 controls and DEL become `\xHH`, and C1 controls become `\u{HH}`. Other Unicode
    /// is kept. Changed content is written byte for byte, so the output is a valid patch but is not safe to print to a
    /// terminal without escaping.
    ///
    /// Both inputs are checked against the byte and then the line ceiling before alignment starts. Output is counted
    /// before each segment reaches `sink`, so `sink` never receives more than [`UnifiedDiffOptions::max_output_bytes`]
    /// bytes, although it may hold a truncated prefix when the output limit is exceeded.
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::LimitExceeded`] when an input or the rendered text exceeds a configured ceiling, and
    /// [`DiffError::Sink`] when `sink` fails.
    pub fn write<W: fmt::Write + ?Sized>(
        &self,
        before: &str,
        after: &str,
        before_label: &str,
        after_label: &str,
        sink: &mut W,
    ) -> Result<(), DiffError> {
        self.admit(before)
            .and_then(|()| self.admit(after))
            .and_then(|()| self.render(before, after, before_label, after_label, sink))
    }
    fn admit(&self, text: &str) -> Result<(), DiffError> {
        let lines = text.split_inclusive('\n').count();
        match (text.len() > self.max_input_bytes, lines > self.max_lines) {
            | (true, _) => Err(Limit::InputBytes.exceeded(self.max_input_bytes)),
            | (_, true) => Err(Limit::Lines.exceeded(self.max_lines)),
            | _ => Ok(()),
        }
    }
    fn render<W: fmt::Write + ?Sized>(
        &self,
        before: &str,
        after: &str,
        before_label: &str,
        after_label: &str,
        sink: &mut W,
    ) -> Result<(), DiffError> {
        let text = TextDiff::from_lines(before, after);
        let before_label = escape_label(before_label);
        let after_label = escape_label(after_label);
        let hint = self.missing_newline_hint == MissingNewlineHint::Show;
        let mut writer = BoundedWriter {
            exceeded: false,
            maximum: self.max_output_bytes,
            sink,
            written: 0,
        };
        let written = fmt::write(
            &mut writer,
            format_args!(
                "{}",
                text.unified_diff()
                    .context_radius(self.context_radius)
                    .missing_newline_hint(hint)
                    .header(&before_label, &after_label)
            ),
        );
        match (written, writer.exceeded) {
            | (Ok(()), _) => Ok(()),
            | (Err(_), true) => Err(Limit::OutputBytes.exceeded(self.max_output_bytes)),
            | (Err(_), false) => Err(DiffError::Sink),
        }
    }
}
/// Creates a unified line diff with three lines of context.
///
/// Labels are escaped as [`UnifiedDiffOptions::write`] describes. This compatibility wrapper applies no input or output limits; use [`UnifiedDiffOptions::diff`] for untrusted input.
#[must_use]
pub fn unified_diff(before: &str, after: &str, before_label: &str, after_label: &str) -> String {
    UnifiedDiffOptions::new()
        .with_max_input_bytes(usize::MAX)
        .with_max_lines(usize::MAX)
        .with_max_output_bytes(usize::MAX)
        .diff(before, after, before_label, after_label)
        .unwrap_or_default()
}
/// Escapes header-forging and terminal-control characters in a unified-diff label.
fn escape_label(label: &str) -> Cow<'_, str> {
    let needs_escape = label.chars().any(|character| character == '\\' || character.is_control());
    match needs_escape {
        | true => Cow::Owned(EscapedLabel(label).to_string()),
        | false => Cow::Borrowed(label),
    }
}

#[cfg(test)]
mod tests;
