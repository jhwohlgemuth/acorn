//! Masking of secret values in rendered synchronization output.
//!
//! Each target names the format of its configuration file. The existing and proposed documents are parsed, the values of
//! settings whose names mark them as secret are collected, and every whole occurrence of those values in the text is
//! replaced with [`REDACTED`] before the text is shown.
use alloc::{
    borrow::Cow,
    format,
    string::{String, ToString},
    vec::Vec,
};
use fancy_regex::{Captures, Regex};
use jsonc_parser::{parse_to_serde_value, ParseOptions};
use serde_json::Value;
use std::sync::LazyLock;

/// Text shown in place of a secret value in rendered synchronization output.
pub(crate) const REDACTED: &str = "[REDACTED]";
/// Name fragments that mark a setting as secret, compared after lowercasing and removing everything but letters and digits.
const SENSITIVE_FRAGMENTS: [&str; 8] = ["apikey", "authorization", "bearer", "credential", "passwd", "password", "secret", "token"];
/// Value prefixes that refer to a secret held elsewhere rather than holding one.
const REFERENCE_PREFIXES: [&str; 3] = ["$", "{env:", "{file:"];
/// A double-quoted string literal, as written in JSON, JSONC and YAML.
static QUOTED_STRING: LazyLock<Option<Regex>> = LazyLock::new(|| Regex::new(r#""(?:[^"\\]|\\.)*""#).ok());
/// File format of a synchronized configuration document.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DocumentFormat {
    /// JSON, such as VS Code's `chatLanguageModels.json` and `mcp.json`.
    Json,
    /// JSON with comments, such as `opencode.jsonc`.
    Jsonc,
    /// YAML, such as the llama-swap and Goose configuration files.
    Yaml,
}
impl DocumentFormat {
    /// Secret values held in any of `texts`, each parsed in this format; text that does not parse contributes nothing.
    pub(crate) fn secrets<'a>(self, texts: impl IntoIterator<Item = &'a str>) -> Vec<String> {
        texts
            .into_iter()
            .filter_map(|text| self.parse(text))
            .flat_map(|document| sensitive_values(&document, false))
            .collect()
    }
    fn parse(self, text: &str) -> Option<Value> {
        match self {
            | Self::Json => serde_json::from_str(text).ok(),
            | Self::Jsonc => parse_to_serde_value::<Value>(text, &ParseOptions::default()).ok(),
            | Self::Yaml => serde_norway::from_str(text).ok(),
        }
    }
}
/// Replace every whole occurrence of each secret in `text` with [`REDACTED`].
///
/// A quoted string whose decoded value is a secret is masked whatever escapes spell it. Elsewhere a secret, raw or
/// JSON-escaped, is masked only where it stands between delimiters such as whitespace, quotes, `=` or `:`, so a short
/// secret does not mask part of a longer word. `secrets` should list longer values first.
pub(crate) fn mask<'a>(text: &'a str, secrets: &[&str]) -> Cow<'a, str> {
    match secrets.is_empty() {
        | true => Cow::Borrowed(text),
        | false => {
            let quoted = mask_quoted(text, secrets);
            let masked = secrets
                .iter()
                .flat_map(|secret| spellings(secret))
                .fold(quoted.into_owned(), |masked, spelling| mask_delimited(&masked, &spelling));
            Cow::Owned(masked)
        }
    }
}
/// Collect the secret values a document holds; `sensitive` marks a value already beneath a secret setting.
///
/// These are the string values of settings whose names mark them secret, every string nested beneath such a setting, and
/// values assigned or passed to such names inside strings, such as `HF_TOKEN=…` or `--api-key …`.
pub(crate) fn sensitive_values(value: &Value, sensitive: bool) -> Vec<String> {
    match value {
        | Value::Object(entries) => {
            let nested = |(name, item): (&String, &Value)| sensitive_values(item, sensitive || is_sensitive_name(name));
            entries.iter().flat_map(nested).collect()
        }
        | Value::Array(items) => items.iter().flat_map(|item| sensitive_values(item, sensitive)).collect(),
        | Value::String(text) => {
            let own = sensitive.then(|| text.clone());
            own.into_iter()
                .chain(embedded_secrets(text))
                .filter(|value| is_secret_value(value))
                .collect()
        }
        | Value::Bool(_) | Value::Null | Value::Number(_) => Vec::new(),
    }
}
/// Values assigned (`NAME=value`, `--name=value`) or passed (`--name value`) to a secret name inside a string.
fn embedded_secrets(text: &str) -> Vec<String> {
    let tokens = shell_tokens(text).collect::<Vec<_>>();
    let assigned = tokens
        .iter()
        .filter_map(|token| token.split_once('='))
        .filter(|(name, _)| is_sensitive_name(name))
        .map(|(_, value)| value);
    let passed = tokens.windows(2).filter_map(|pair| match pair {
        | [flag, value] if is_secret_flag(flag) => Some(*value),
        | _ => None,
    });
    assigned
        .chain(passed)
        .flat_map(|value| {
            let raw = match value.chars().next() {
                | Some(quote @ ('"' | '\'')) => {
                    let inner = value.strip_prefix(quote).unwrap_or(value);
                    inner.strip_suffix(quote).unwrap_or(inner)
                }
                | _ => value,
            };
            [raw.to_string(), shell_unquote(value)]
        })
        .collect()
}
fn is_delimiter(character: Option<char>) -> bool {
    character.is_none_or(|character| character.is_whitespace() || "\"'=:,;()[]{}".contains(character))
}
fn is_secret_flag(token: &str) -> bool {
    token.starts_with('-') && !token.contains('=') && is_sensitive_name(token)
}
fn is_secret_value(value: &str) -> bool {
    !value.is_empty() && value != "none" && !REFERENCE_PREFIXES.iter().any(|prefix| value.starts_with(prefix))
}
fn is_sensitive_name(name: &str) -> bool {
    let normalized = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect::<String>();
    normalized.ends_with("key") || SENSITIVE_FRAGMENTS.iter().any(|fragment| normalized.contains(fragment))
}
/// Mask `spelling` wherever delimiters bound it on both sides.
fn mask_delimited(text: &str, spelling: &str) -> String {
    let (masked, copied) = text
        .match_indices(spelling)
        .fold((String::new(), 0_usize), |(masked, copied), (index, matched)| {
            let end = index.saturating_add(matched.len());
            let previous = text.get(..index).and_then(|head| head.chars().next_back());
            let next = text.get(end..).and_then(|tail| tail.chars().next());
            let escaped_quote = text.get(end..).is_some_and(|tail| tail.starts_with("\\\""));
            let bounded = index >= copied && is_delimiter(previous) && (is_delimiter(next) || escaped_quote);
            match bounded {
                | true => (format!("{masked}{}{REDACTED}", text.get(copied..index).unwrap_or_default()), end),
                | false => (masked, copied),
            }
        });
    format!("{masked}{}", text.get(copied..).unwrap_or_default())
}
/// Mask each double-quoted string whose decoded value is a secret.
///
/// If matching fails, the text is returned unchanged and [`mask`]'s delimiter pass still masks plain and JSON-escaped spellings.
fn mask_quoted<'a>(text: &'a str, secrets: &[&str]) -> Cow<'a, str> {
    QUOTED_STRING.as_ref().map_or(Cow::Borrowed(text), |pattern| {
        let replaced = pattern.try_replacen(text, 0, |captures: &Captures<'_>| {
            let literal = captures.get(0).map_or("", |found| found.as_str());
            match serde_json::from_str::<String>(literal) {
                | Ok(value) if secrets.contains(&value.as_str()) => format!("\"{REDACTED}\""),
                | Ok(_) | Err(_) => literal.to_string(),
            }
        });
        replaced.unwrap_or(Cow::Borrowed(text))
    })
}
/// Split command text without separating quoted or escaped whitespace.
fn shell_tokens(text: &str) -> impl Iterator<Item = &str> {
    let mut quote = None;
    let mut escaped = false;
    text.split(move |character: char| match (quote, escaped, character) {
        | (_, true, _) => {
            escaped = false;
            false
        }
        | (Some('\''), false, '\'') | (Some('"'), false, '"') => {
            quote = None;
            false
        }
        | (Some('\''), false, _) => false,
        | (_, false, '\\') => {
            escaped = true;
            false
        }
        | (None, false, '"' | '\'') => {
            quote = Some(character);
            false
        }
        | (None, false, character) => character.is_whitespace(),
        | _ => false,
    })
    .filter(|token| !token.is_empty())
}
/// Decode shell quoting while retaining backslashes that are literal inside double quotes.
fn shell_unquote(value: &str) -> String {
    let (mut decoded, _, escaped) = value
        .chars()
        .fold((String::new(), None, false), |(mut decoded, quote, escaped), character| {
            match (quote, escaped, character) {
                | (Some('"'), true, character) if !matches!(character, '$' | '`' | '"' | '\\' | '\n') => {
                    decoded.push('\\');
                    decoded.push(character);
                    (decoded, quote, false)
                }
                | (Some('\''), false, '\'') | (Some('"'), false, '"') => (decoded, None, false),
                | (_, false, '\\') if quote != Some('\'') => (decoded, quote, true),
                | (None, false, '"' | '\'') => (decoded, Some(character), false),
                | (_, _, character) => {
                    decoded.push(character);
                    (decoded, quote, false)
                }
            }
        });
    if escaped {
        decoded.push('\\');
    }
    decoded
}
/// The raw secret and, when it differs, the form JSON writes inside a string.
fn spellings(secret: &str) -> Vec<String> {
    let escaped = serde_json::to_string(secret)
        .ok()
        .and_then(|quoted| quoted.strip_prefix('"').and_then(|inner| inner.strip_suffix('"')).map(str::to_string));
    let raw = secret.to_string();
    let escaped = escaped.filter(|escaped| *escaped != raw);
    core::iter::once(raw).chain(escaped).collect()
}
