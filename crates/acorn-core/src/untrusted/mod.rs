//! Values that have not been verified, such as inference output.
//!
//! [`Untrusted`] keeps a value labeled until code chooses one explicit exit:
//! [`Untrusted::verify`] through a validating conversion, [`Untrusted::terminal`] for display,
//! or the audited [`Untrusted::into_unreviewed`] and [`Untrusted::as_unreviewed`] accessors,
//! which `clippy::disallowed_methods` denies unless a call site states its reason.
//!
//! ```
//! use acorn_core::Untrusted;
//!
//! let reply: Untrusted = Untrusted::new(" 42\u{1b}[2J");
//! // Verify: release only what a validating conversion accepts.
//! let count = reply.clone().verify(|text| text.trim_end_matches("\u{1b}[2J").trim().parse::<u8>());
//! assert_eq!(count, Ok(42));
//! // Render: display through a view that drops terminal control sequences.
//! assert_eq!(reply.terminal().to_string(), " 42");
//! // Audited bypass: state why this call site may hold the raw value.
//! #[expect(
//!     clippy::disallowed_methods,
//!     reason = "byte-for-byte transcript export; readers render it through Untrusted::terminal"
//! )]
//! let raw: String = reply.into_unreviewed();
//! assert_eq!(raw, " 42\u{1b}[2J");
//! ```
use crate::prelude::String;
use alloc::borrow::Cow;
use core::fmt;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Sequence {
    Csi,
    Escape,
    EscapeIntermediate,
    StringBody,
    StringEscape,
    Text,
}
/// Terminal-safe view of untrusted text.
///
/// Its [`Display`](fmt::Display) output removes ANSI escape sequences (CSI, OSC, DCS and other
/// string sequences, in 7-bit and C1 forms), every other control character except newline and
/// tab, and Unicode bidirectional embedding, override and isolate characters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TerminalText<'a>(&'a str);
/// Value that has not been verified.
///
/// Wrapping is always allowed because it only marks a value as untrusted.
/// Removing the label requires [`verify`](Self::verify), a rendering view such as [`terminal`](Self::terminal), or an audited accessor.
/// The type deliberately has no `Display`, `Deref`, `AsRef`, `Borrow` or conversion into its inner value.
/// Serialization and JSON Schema are transparent, so wire formats and schemas are unchanged.
///
/// ```
/// use acorn_core::Untrusted;
///
/// let answer: Untrusted = Untrusted::new("\u{1b}[31mred\u{1b}[0m");
/// assert_eq!(answer.terminal().to_string(), "red");
/// ```
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct Untrusted<T = String>(T);
impl fmt::Display for TerminalText<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .chars()
            .scan(Sequence::Text, |state, character| {
                let (next, output) = state.step(character);
                *state = next;
                Some(output)
            })
            .flatten()
            .try_for_each(|character| fmt::Write::write_char(formatter, character))
    }
}
impl<T: AsRef<str>> Untrusted<T> {
    /// Terminal-safe view of the text.
    pub fn terminal(&self) -> TerminalText<'_> {
        TerminalText(self.0.as_ref())
    }
}
impl<T: JsonSchema> JsonSchema for Untrusted<T> {
    fn inline_schema() -> bool {
        T::inline_schema()
    }
    fn json_schema(generator: &mut SchemaGenerator) -> Schema {
        T::json_schema(generator)
    }
    fn schema_id() -> Cow<'static, str> {
        T::schema_id()
    }
    fn schema_name() -> Cow<'static, str> {
        T::schema_name()
    }
}
impl<T> Untrusted<T> {
    /// Mark a value as untrusted.
    ///
    /// Accepts anything that converts into `T`, so `Untrusted<String>` takes `&str` or `String`.
    /// Where the target type is not otherwise known, name it: `let text: Untrusted = Untrusted::new("text");`.
    pub fn new(value: impl Into<T>) -> Self {
        Self(value.into())
    }
    /// Borrow the value without review.
    ///
    /// Denied by `clippy::disallowed_methods`; each call site needs an `#[expect]` with a reason.
    pub const fn as_unreviewed(&self) -> &T {
        &self.0
    }
    /// Release the value without review.
    ///
    /// Denied by `clippy::disallowed_methods`; each call site needs an `#[expect]` with a reason.
    pub fn into_unreviewed(self) -> T {
        self.0
    }
    /// Transform the value while keeping its untrusted label.
    pub fn map<U>(self, transform: impl FnOnce(T) -> U) -> Untrusted<U> {
        Untrusted(transform(self.0))
    }
    /// Inspect the value without releasing it.
    pub fn satisfies(&self, predicate: impl FnOnce(&T) -> bool) -> bool {
        predicate(&self.0)
    }
    /// Release the value only through a validating conversion.
    pub fn verify<U, E>(self, gate: impl FnOnce(T) -> Result<U, E>) -> Result<U, E> {
        gate(self.0)
    }
}
fn is_removed(character: char) -> bool {
    let bidi = matches!(character, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}');
    let layout = matches!(character, '\n' | '\t');
    bidi || (character.is_control() && !layout)
}
impl Sequence {
    fn step(self, character: char) -> (Self, Option<char>) {
        match self {
            | Sequence::Csi => match character {
                | '\u{20}'..='\u{3F}' => (Sequence::Csi, None),
                | '\u{40}'..='\u{7E}' => (Sequence::Text, None),
                | _ => Sequence::Text.step(character),
            },
            | Sequence::Escape => match character {
                | '[' => (Sequence::Csi, None),
                | ']' | 'P' | 'X' | '^' | '_' => (Sequence::StringBody, None),
                | '\u{20}'..='\u{2F}' => (Sequence::EscapeIntermediate, None),
                | '\u{30}'..='\u{7E}' => (Sequence::Text, None),
                | _ => Sequence::Text.step(character),
            },
            | Sequence::EscapeIntermediate => match character {
                | '\u{20}'..='\u{2F}' => (Sequence::EscapeIntermediate, None),
                | '\u{30}'..='\u{7E}' => (Sequence::Text, None),
                | _ => Sequence::Text.step(character),
            },
            | Sequence::StringBody => match character {
                | '\u{07}' | '\u{9C}' => (Sequence::Text, None),
                | '\u{1B}' => (Sequence::StringEscape, None),
                | _ => (Sequence::StringBody, None),
            },
            | Sequence::StringEscape => match character {
                | '\\' => (Sequence::Text, None),
                | _ => Sequence::Escape.step(character),
            },
            | Sequence::Text => match character {
                | '\u{1B}' => (Sequence::Escape, None),
                | '\u{9B}' => (Sequence::Csi, None),
                | '\u{90}' | '\u{98}' | '\u{9D}' | '\u{9E}' | '\u{9F}' => (Sequence::StringBody, None),
                | _ if is_removed(character) => (Sequence::Text, None),
                | _ => (Sequence::Text, Some(character)),
            },
        }
    }
}

#[cfg(test)]
mod tests;
