use super::ZonErrorCode::{self, E001, E002, E003, E004, E101, E102, E103, E104};
use super::{validate_encoded, Limits, ZonError};
use crate::validation::rules;
use alloc::collections::BTreeSet;
use alloc::{string::String, string::ToString, vec::Vec};
use core::cmp::Ordering;
use core::mem;
use serde_json::{Map, Number, Value};

/// How the text of a [`Fragment`] was obtained from its source line.
#[derive(Clone, Copy)]
enum Encoding {
    /// Two source quotes stand for one quote.
    Doubled,
    /// A source backslash and the character after it stand for one character.
    Escaped,
    /// The text is a slice of the source line.
    Verbatim,
}
struct CsvCell {
    quoted: bool,
    start: usize,
    text: String,
}
struct Document<'a> {
    limits: Limits,
    lines: Vec<Line<'a>>,
    /// Bytes of column names in the tables read so far, counting each name once per row.
    table_name_bytes: usize,
}
/// Text to parse, with what is needed to report exact source locations.
#[derive(Clone, Copy)]
struct Fragment<'a> {
    encoding: Encoding,
    line: Line<'a>,
    start: usize,
    text: &'a str,
}
struct InlineParser<'a> {
    fragment: Fragment<'a>,
    limits: Limits,
    position: usize,
}
/// Source line without trailing whitespace, numbered from one as in the original document.
#[derive(Clone, Copy)]
struct Line<'a> {
    number: usize,
    text: &'a str,
}
/// Offsets that decide how a root line is parsed, found in one scan outside quotes.
#[derive(Clone, Copy)]
struct Structure {
    /// First colon, or first opening brace of a line that ends with a closing brace.
    field: Option<usize>,
    /// First table header that follows a colon, unless the line itself starts like a table header.
    table: Option<usize>,
}
struct TableHeader {
    columns: Vec<String>,
    count: usize,
    rows: usize,
}
impl CsvCell {
    fn parse_row(line: Line<'_>, start: usize) -> Result<Vec<Self>, ZonError> {
        let mut cells = Vec::new();
        let mut cell = Self::starting_at(start);
        let mut chars = line.text[start..].char_indices().peekable();
        let mut blank = true;
        let mut quote = None;
        while let Some((index, character)) = chars.next() {
            let offset = start + index;
            match (character, quote, chars.peek()) {
                | ('"', Some(_), Some((_, '"'))) => {
                    cell.text.push('"');
                    blank = false;
                    chars.next();
                }
                | ('"', Some(_), _) => quote = None,
                | ('"', None, _) if blank => {
                    cell = Self {
                        quoted: true,
                        ..Self::starting_at(offset + 1)
                    };
                    quote = Some(offset);
                }
                | (',', None, _) => {
                    cells.push(mem::replace(&mut cell, Self::starting_at(offset + 1)).trim());
                    blank = true;
                }
                | (_, _, _) => {
                    cell.text.push(character);
                    blank &= character.is_whitespace();
                }
            }
        }
        match quote {
            | Some(offset) => Err(line.error(E102, offset)),
            | None => {
                cells.push(cell.trim());
                Ok(cells)
            }
        }
    }
    fn starting_at(start: usize) -> Self {
        Self {
            quoted: false,
            start,
            text: String::new(),
        }
    }
    fn fragment<'a>(&'a self, line: Line<'a>) -> Fragment<'a> {
        Fragment {
            encoding: if self.quoted { Encoding::Doubled } else { Encoding::Verbatim },
            line,
            start: self.start,
            text: &self.text,
        }
    }
    fn key(&self, line: Line<'_>) -> Result<String, ZonError> {
        let fragment = self.fragment(line);
        match self.quoted {
            | true => fragment.unescape(),
            | false => fragment.supported(self.text.clone(), 0),
        }
        .and_then(|key| match key.is_empty() {
            | true => Err(line.error(E004, self.offset())),
            | false => Ok(key),
        })
    }
    /// Offset of the cell in its line, including an opening quote.
    fn offset(&self) -> usize {
        self.start - usize::from(self.quoted)
    }
    fn trim(self) -> Self {
        match self.quoted {
            | true => self,
            | false => {
                let start = self.start + self.text.len() - self.text.trim_start().len();
                let text = self.text.trim().to_string();
                Self { start, text, ..self }
            }
        }
    }
    fn value(&self, line: Line<'_>, depth: usize, limits: Limits) -> Result<Value, ZonError> {
        let fragment = self.fragment(line);
        match self.quoted {
            | true => fragment.unescape().map(Value::String),
            | false if self.text.starts_with('\'') => fragment.value(depth, limits),
            | false => fragment.scalar(&self.text, 0),
        }
    }
}
impl<'a> Document<'a> {
    fn new(source: &'a str, limits: Limits) -> Self {
        let lines = source
            .lines()
            .enumerate()
            .map(|(index, line)| Line {
                number: index + 1,
                text: line.trim_end(),
            })
            .filter(|line| !line.text.is_empty())
            .collect();
        Self {
            limits,
            lines,
            table_name_bytes: 0,
        }
    }
    fn parse(mut self) -> Result<Value, ZonError> {
        match self.lines.first().copied() {
            | None => Ok(Value::Object(Map::new())),
            | Some(first) => match first.structure() {
                | Structure { field: None, .. } if self.lines.len() == 1 => first.fragment(0, first.text.len()).value(0, self.limits),
                | _ if opens_table(first.text.trim_start()) => {
                    let table = self.table(0, 0, 0);
                    table.and_then(|(value, next)| self.lines.get(next).map_or(Ok(value), |line| Err(line.error(E001, 0))))
                }
                | structure => self.fields(structure),
            },
        }
    }
    /// Parse one root field and return it with the index of the line after it.
    fn field(&mut self, index: usize, structure: Structure) -> Result<(String, Value, usize), ZonError> {
        let line = self.lines[index];
        match (structure.table, structure.field) {
            | (Some(marker), _) => {
                let key = line.text[..marker].trim_end_matches(':');
                line.fragment(0, key.len())
                    .key()
                    .and_then(|key| self.table(index, marker, 1).map(|(value, next)| (key, value, next)))
            }
            | (None, Some(split)) => {
                let value = split + usize::from(line.text[split..].starts_with(':'));
                line.fragment(0, split).key().and_then(|key| {
                    line.fragment(value, line.text.len())
                        .value(1, self.limits)
                        .map(|value| (key, value, index + 1))
                })
            }
            | (None, None) => Err(line.error(E103, 0)),
        }
    }
    fn fields(&mut self, first: Structure) -> Result<Value, ZonError> {
        let mut state = Ok((Map::new(), 0));
        while state.as_ref().is_ok_and(|(_, index)| *index < self.lines.len()) {
            state = state.and_then(|(mut fields, index)| {
                let line = self.lines[index];
                let start = line.text.len() - line.text.trim_start().len();
                let structure = if index == 0 { first } else { line.structure() };
                self.limits
                    .check_keys(fields.len() + 1)
                    .map_err(|code| line.error(code, start))
                    .and_then(|()| self.field(index, structure))
                    .and_then(|(key, value, next)| match fields.insert(key, value) {
                        | None => Ok((fields, next)),
                        | Some(_) => Err(line.error(E103, start)),
                    })
            });
        }
        state.map(|(fields, _)| Value::Object(fields))
    }
    /// Parse the table whose header starts at `marker` and return it with the index of the line after it.
    fn table(&mut self, index: usize, marker: usize, depth: usize) -> Result<(Value, usize), ZonError> {
        let line = self.lines[index];
        TableHeader::parse(line, marker, self.limits).and_then(|header| {
            let next = (index + 1).saturating_add(header.rows);
            let deepest = if header.rows == 0 { depth } else { depth + 2 };
            match self.lines.get(index + 1..next) {
                | None => Err(line.error(E001, marker)),
                | Some(rows) => {
                    let items = self.limits.check_items(rows.len()).map_err(|code| line.error(code, header.count));
                    let names = header.columns.iter().map(String::len).sum::<usize>().saturating_mul(rows.len());
                    self.table_name_bytes = self.table_name_bytes.saturating_add(names);
                    items
                        .and_then(|()| self.limits.check_depth(deepest).map_err(|code| line.error(code, marker)))
                        .and_then(|()| {
                            self.limits
                                .check_table_names(self.table_name_bytes)
                                .map_err(|code| line.error(code, marker))
                        })
                        .and_then(|()| rows.iter().map(|row| header.row(*row, deepest, self.limits)).collect())
                        .map(|rows| (Value::Array(rows), next))
                }
            }
        })
    }
}
impl Fragment<'_> {
    fn error(&self, code: ZonErrorCode, offset: usize) -> ZonError {
        let source = self.line.text.as_bytes();
        let paired = |raw: usize| match self.encoding {
            | Encoding::Doubled => source.get(raw) == Some(&b'"'),
            | Encoding::Escaped => source.get(raw) == Some(&b'\\'),
            | Encoding::Verbatim => false,
        };
        let offset = (0..offset).fold(self.start, |raw, _| raw + 1 + usize::from(paired(raw)));
        self.line.error(code, offset)
    }
    fn key(&self) -> Result<String, ZonError> {
        let fragment = self.trim();
        match fragment.text.starts_with(['"', '\'']) {
            | true => fragment.unquote(),
            | false => fragment.supported(fragment.text.to_string(), 0),
        }
        .and_then(|key| match key.is_empty() {
            | true => Err(fragment.error(E104, 0)),
            | false => Ok(key),
        })
    }
    /// Resolve unquoted text that starts at `offset`.
    fn scalar(&self, text: &str, offset: usize) -> Result<Value, ZonError> {
        let is_any = |aliases: &[&str]| aliases.iter().any(|alias| text.eq_ignore_ascii_case(alias));
        match text {
            | _ if is_any(&["t", "true"]) => Ok(Value::Bool(true)),
            | _ if is_any(&["f", "false"]) => Ok(Value::Bool(false)),
            | _ if is_any(&["nil", "none", "null"]) => Ok(Value::Null),
            | _ if rules::numeric(text).is_ok() => text.parse::<Number>().map(Value::Number).map_err(|_| self.error(E103, offset)),
            | _ => self.supported(text.to_string(), offset).map(Value::String),
        }
    }
    /// Accept decoded text that starts at `offset`, unless ZON cannot encode one of its characters.
    fn supported(&self, text: String, offset: usize) -> Result<String, ZonError> {
        match rules::zon(&text) {
            | Ok(()) => Ok(text),
            | Err(_) => {
                let rest = &self.text[offset..];
                let index = rest
                    .char_indices()
                    .find(|(index, character)| rules::zon(&rest[*index..*index + character.len_utf8()]).is_err())
                    .map_or(0, |(index, _)| index);
                Err(self.error(E101, offset + index))
            }
        }
    }
    fn trim(&self) -> Self {
        Self {
            start: self.start + self.text.len() - self.text.trim_start().len(),
            text: self.text.trim(),
            ..*self
        }
    }
    fn unescape(&self) -> Result<String, ZonError> {
        unescape(self.text, None)
            .map_err(|(code, offset)| self.error(code, offset.unwrap_or_default()))
            .and_then(|(text, _)| self.supported(text, 0))
    }
    fn unquote(&self) -> Result<String, ZonError> {
        match quoted_body(self.text) {
            | Some(text) => {
                let start = self.start + 1;
                Self { start, text, ..*self }.unescape()
            }
            | None => Err(self.error(E102, 0)),
        }
    }
    fn value(&self, depth: usize, limits: Limits) -> Result<Value, ZonError> {
        let fragment = self.trim();
        match (limits.check_depth(depth), fragment.text.chars().next()) {
            | (Ok(()), Some('"' | '\'')) => {
                let text = fragment.unquote();
                text.and_then(|text| match looks_like_compound(&text) {
                    | true => {
                        let compound = Fragment {
                            encoding: Encoding::Escaped,
                            line: fragment.line,
                            start: fragment.start + 1,
                            text: &text,
                        };
                        InlineParser::new(compound, limits).parse(depth)
                    }
                    | false => Ok(Value::String(unwrap_literal(text))),
                })
            }
            | (Ok(()), Some('[' | '{')) => InlineParser::new(fragment, limits).parse(depth),
            | (Ok(()), _) => fragment.scalar(fragment.text, 0),
            | (Err(code), _) => Err(fragment.error(code, 0)),
        }
    }
}
impl<'a> InlineParser<'a> {
    fn new(fragment: Fragment<'a>, limits: Limits) -> Self {
        Self {
            fragment,
            limits,
            position: 0,
        }
    }
    fn parse(mut self, depth: usize) -> Result<Value, ZonError> {
        self.value(depth).and_then(|value| {
            self.whitespace();
            match self.peek() {
                | None => Ok(value),
                | Some(_) => Err(self.error(E103)),
            }
        })
    }
    fn array(&mut self, depth: usize) -> Result<Value, ZonError> {
        self.advance();
        let mut values = Ok(Vec::new());
        while self.peek() != Some(']') && values.is_ok() {
            values = values.and_then(|mut values| {
                self.limits
                    .check_items(values.len() + 1)
                    .map_err(|code| self.error(code))
                    .and_then(|()| self.value(depth + 1))
                    .and_then(|value| {
                        values.push(value);
                        self.separator(']').map(|()| values)
                    })
            });
        }
        values.map(|values| {
            self.position += 1;
            Value::Array(values)
        })
    }
    fn object(&mut self, depth: usize) -> Result<Value, ZonError> {
        self.advance();
        let mut fields = Ok(Map::new());
        while self.peek() != Some('}') && fields.is_ok() {
            fields = fields.and_then(|mut fields| {
                let start = self.position;
                self.limits
                    .check_keys(fields.len() + 1)
                    .map_err(|code| self.error(code))
                    .and_then(|()| self.field(depth + 1))
                    .and_then(|(key, value)| match fields.insert(key, value) {
                        | None => self.separator('}').map(|()| fields),
                        | Some(_) => Err(self.fragment.error(E103, start)),
                    })
            });
        }
        fields.map(|fields| {
            self.position += 1;
            Value::Object(fields)
        })
    }
    /// Parse `key:value`, or `key{...}` where the brace already belongs to the value.
    fn field(&mut self, depth: usize) -> Result<(String, Value), ZonError> {
        self.key().and_then(|key| {
            self.whitespace();
            match self.peek() {
                | Some(':') => {
                    self.position += 1;
                    self.value(depth)
                }
                | Some('{') => self.value(depth),
                | _ => Err(self.error(E103)),
            }
            .map(|value| (key, value))
        })
    }
    fn value(&mut self, depth: usize) -> Result<Value, ZonError> {
        self.whitespace();
        match (self.limits.check_depth(depth), self.peek()) {
            | (Ok(()), Some('[')) => self.array(depth),
            | (Ok(()), Some('{')) => self.object(depth),
            | (Ok(()), Some('"' | '\'')) => self.quoted().map(unwrap_literal).map(Value::String),
            | (Ok(()), Some(_)) => {
                let start = self.position;
                let text = self.take_until(&[',', ']', '}']);
                self.fragment.scalar(text, start)
            }
            | (Ok(()), None) => Err(self.error(E103)),
            | (Err(code), _) => Err(self.error(code)),
        }
    }
    fn key(&mut self) -> Result<String, ZonError> {
        let start = self.position;
        match self.peek() {
            | Some('"' | '\'') => self.quoted(),
            | _ => {
                let text = self.take_until(&[':', '{', ',', '}']);
                self.fragment.supported(text.to_string(), start)
            }
        }
        .and_then(|key| match key.is_empty() {
            | true => Err(self.fragment.error(E104, start)),
            | false => Ok(key),
        })
    }
    fn quoted(&mut self) -> Result<String, ZonError> {
        let start = self.position;
        let body = start + 1;
        unescape(&self.fragment.text[body..], self.peek())
            .map_err(|(code, offset)| self.fragment.error(code, offset.map_or(start, |offset| body + offset)))
            .and_then(|(text, consumed)| {
                self.position = body + consumed;
                self.fragment.supported(text, body)
            })
    }
    /// Move past one structural character and any whitespace after it.
    fn advance(&mut self) {
        self.position += 1;
        self.whitespace();
    }
    fn error(&self, code: ZonErrorCode) -> ZonError {
        self.fragment.error(code, self.position)
    }
    fn peek(&self) -> Option<char> {
        self.fragment.text[self.position..].chars().next()
    }
    fn separator(&mut self, close: char) -> Result<(), ZonError> {
        self.whitespace();
        match self.peek() {
            | Some(',') => {
                self.advance();
                Ok(())
            }
            | Some(character) if character == close => Ok(()),
            | _ => Err(self.error(E103)),
        }
    }
    fn take_until(&mut self, stops: &[char]) -> &'a str {
        let rest = &self.fragment.text[self.position..];
        let text = &rest[..rest.find(stops).unwrap_or(rest.len())];
        self.position += text.len();
        text.trim()
    }
    fn whitespace(&mut self) {
        let rest = &self.fragment.text[self.position..];
        self.position += rest.len() - rest.trim_start().len();
    }
}
impl<'a> Line<'a> {
    fn error(&self, code: ZonErrorCode, offset: usize) -> ZonError {
        let column = self.text.get(..offset).unwrap_or(self.text).chars().count() + 1;
        ZonError::at(code, self.number, column, self.text)
    }
    fn fragment(&self, start: usize, end: usize) -> Fragment<'a> {
        Fragment {
            encoding: Encoding::Verbatim,
            line: *self,
            start,
            text: &self.text[start..end],
        }
    }
    fn structure(&self) -> Structure {
        let grouped = self.text.ends_with('}');
        let mut escaped = false;
        let mut field = None;
        let mut quote = None;
        let table = self.text.char_indices().find_map(|(index, character)| {
            let table = quote.is_none() && self.text[..index].ends_with(':') && opens_table(&self.text[index..]);
            match (quote, character) {
                | (Some(_), _) if escaped => escaped = false,
                | (Some(_), '\\') => escaped = true,
                | (Some(mark), _) if mark == character => quote = None,
                | (None, '"' | '\'') => quote = Some(character),
                | (None, ':') => field = field.or(Some(index)),
                | (None, '{') if grouped => field = field.or(Some(index)),
                | _ => {}
            }
            table.then_some(index)
        });
        Structure {
            field,
            table: table.filter(|_| !opens_table(self.text)),
        }
    }
}
impl TableHeader {
    fn parse(line: Line<'_>, marker: usize, limits: Limits) -> Result<Self, ZonError> {
        let source = &line.text[marker..];
        let after_marker = source.strip_prefix('@').unwrap_or(source);
        let (count, close) = after_marker.strip_prefix('(').map_or((after_marker, ":"), |count| (count, "):"));
        let count_offset = line.text.len() - count.len();
        count
            .split_once(close)
            .filter(|_| source.starts_with('@'))
            .and_then(|(count, columns)| count.parse::<usize>().ok().map(|rows| (rows, columns)))
            .ok_or_else(|| line.error(E003, if source.starts_with('@') { count_offset } else { marker }))
            .and_then(|(rows, columns)| {
                CsvCell::parse_row(line, line.text.len() - columns.len())
                    .and_then(|cells| Self::columns(&cells, line, limits))
                    .map(|columns| Self {
                        columns,
                        count: count_offset,
                        rows,
                    })
            })
    }
    fn columns(cells: &[CsvCell], line: Line<'_>, limits: Limits) -> Result<Vec<String>, ZonError> {
        cells
            .iter()
            .enumerate()
            .map(|(index, cell)| {
                limits
                    .check_keys(index + 1)
                    .map_err(|code| line.error(code, cell.offset()))
                    .and_then(|()| cell.key(line))
            })
            .collect::<Result<Vec<_>, _>>()
            .and_then(|columns| {
                let mut seen = BTreeSet::new();
                let duplicate = columns.iter().zip(cells).find(|(column, _)| !seen.insert(column.as_str()));
                match duplicate.map(|(_, cell)| cell.offset()) {
                    | None => Ok(columns),
                    | Some(offset) => Err(line.error(E004, offset)),
                }
            })
    }
    fn row(&self, line: Line<'_>, depth: usize, limits: Limits) -> Result<Value, ZonError> {
        CsvCell::parse_row(line, 0).and_then(|cells| match cells.len().cmp(&self.columns.len()) {
            | Ordering::Equal => {
                let fields = self.columns.iter().zip(cells);
                fields
                    .map(|(column, cell)| cell.value(line, depth, limits).map(|value| (column.clone(), value)))
                    .collect::<Result<Map<_, _>, _>>()
                    .map(Value::Object)
            }
            | Ordering::Greater => Err(line.error(E002, cells[self.columns.len()].offset())),
            | Ordering::Less => Err(line.error(E002, line.text.len())),
        })
    }
}
pub(super) fn decode_value_with_limits(source: &str, limits: Limits) -> Result<Value, ZonError> {
    validate_encoded(source, limits).and_then(|()| Document::new(source, limits).parse())
}
fn looks_like_compound(value: &str) -> bool {
    value.starts_with('[') && value.ends_with(']') || value.starts_with('{') && value.ends_with('}')
}
/// Return whether text starts like a table header, such as `@(2)` or `@2`.
pub(super) fn opens_table(value: &str) -> bool {
    value
        .strip_prefix('@')
        .is_some_and(|rest| rest.starts_with(|character: char| character == '(' || character.is_ascii_digit()))
}
/// Remove one pair of matching quotes. Quotes inside the text stay literal.
fn quoted_body(value: &str) -> Option<&str> {
    ['"', '\'']
        .into_iter()
        .find_map(|quote| value.strip_prefix(quote).and_then(|rest| rest.strip_suffix(quote)))
}
/// Return whether removing layers of quotes from text reaches a compound.
///
/// Unescaping at least halves the backslashes, so the recursion is logarithmic in the length of the text.
/// Without backslashes every layer is a slice, so the cost stays linear for any number of layers.
pub(super) fn resolves_to_compound(value: &str) -> bool {
    match value.contains('\\') {
        | true => looks_like_compound(value) || unquoted_literal(value).is_some_and(|inner| resolves_to_compound(&inner)),
        | false => core::iter::successors(Some(value), |value| quoted_body(value)).any(looks_like_compound),
    }
}
/// Decode backslash escapes up to an unescaped `closing` quote, or to the end of the text without one.
///
/// Returns the decoded text and the length consumed. An error carries the offset of the invalid escape,
/// or none when the closing quote is missing.
fn unescape(source: &str, closing: Option<char>) -> Result<(String, usize), (ZonErrorCode, Option<usize>)> {
    let mut chars = source.char_indices();
    let mut output = String::new();
    loop {
        match chars.next() {
            | Some((index, '\\')) => match chars.next().map(|(_, character)| character) {
                | Some(character @ ('\\' | '"' | '\'')) => output.push(character),
                | Some('n') => output.push('\n'),
                | Some('r') => output.push('\r'),
                | Some('t') => output.push('\t'),
                | Some(_) => break Err((E101, Some(index))),
                | None => break Err((E102, Some(index))),
            },
            | Some((index, character)) if Some(character) == closing => break Ok((output, index + character.len_utf8())),
            | Some((_, character)) => output.push(character),
            | None if closing.is_some() => break Err((E102, None)),
            | None => break Ok((output, source.len())),
        }
    }
}
fn unquoted_literal(value: &str) -> Option<String> {
    quoted_body(value).and_then(|body| unescape(body, None).ok()).map(|(text, _)| text)
}
/// Remove the extra quotes that keep a string from being read as a compound.
fn unwrap_literal(value: String) -> String {
    unquoted_literal(&value).filter(|inner| resolves_to_compound(inner)).unwrap_or(value)
}
