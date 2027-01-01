//! Where Oakley's fixes are in the text of a file, so that the editor can mark them and step through them as it does with issues.
//!
//! A proposed fix marks the text that it would replace. A fix that Oakley already made as an unsaved change marks the new text.
use super::display::{apply_edits, ProposalView};
use super::fingerprint;
use crate::location::position;
use acorn_core::Untrusted;
use acorn_diff::UnifiedDiffOptions;
use acorn_web::util::constants::assistant::FIX_TEXT;
use core::ops::Range;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use similar::{DiffTag, TextDiff};

/// Oakley's fixes in one exact text of a file. Their positions mean nothing in any other text.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct FileFixes {
    /// Fingerprint of the marked text.
    fingerprint: String,
    /// Marks for the editor, in source order.
    marks: Vec<Value>,
    /// Workspace path of the file.
    path: String,
}
/// One changed place, as byte ranges of the texts before and after the change.
struct Hunk {
    after: Range<usize>,
    before: Range<usize>,
}
impl FileFixes {
    /// The changes that Oakley already made to `before`, marked in the unsaved text `after`.
    pub(crate) fn changed(path: &str, before: &str, after: &str) -> Self {
        let marks = Hunk::between(before, after).into_iter().filter_map(|hunk| {
            let (old, new) = (shown(before, &hunk.before), shown(after, &hunk.after));
            let message = match (excerpt(&old), excerpt(&new)) {
                | (Some(old), Some(_)) => format!("Replaced {old}"),
                | (Some(old), None) => format!("Removed {old}"),
                | (None, _) => "Added this".to_owned(),
            };
            let (old, new) = hunk.compared(before, after);
            let details = json!({"severity": "changed", "message": message, "before": old, "after": new});
            mark(details, after, hunk.after)
        });
        Self {
            fingerprint: fingerprint(after),
            marks: marks.collect(),
            path: path.to_owned(),
        }
    }
    /// The marks for the file at `path` while it holds exactly `text`.
    pub(crate) fn marks_in(all: &[Self], path: Option<&str>, text: &str) -> Vec<Value> {
        let named = all.iter().filter(|fixes| Some(fixes.path.as_str()) == path).collect::<Vec<_>>();
        let current = (!named.is_empty()).then(|| fingerprint(text));
        let matching = named.into_iter().filter(|fixes| Some(&fixes.fingerprint) == current.as_ref());
        matching.flat_map(|fixes| fixes.marks.iter().cloned()).collect()
    }
    /// What `proposal`, which decisions call `key`, would change, marked in `text`, or nothing when it does not apply there.
    pub(crate) fn proposed(path: &str, text: &str, key: &str, proposal: &ProposalView) -> Option<Self> {
        let edited = apply_edits(text, &proposal.edits).filter(|new| new != text);
        let summary = proposal.summary.terminal().to_string();
        edited.map(|applied| {
            let marks = Hunk::between(text, &applied).into_iter().filter_map(|hunk| {
                let (old, new) = (shown(text, &hunk.before), shown(&applied, &hunk.after));
                let action = match (excerpt(&old), excerpt(&new)) {
                    | (Some(_), Some(new)) => format!("Replace with {new}"),
                    | (Some(old), None) => format!("Remove {old}"),
                    | (None, new) => format!("Add {}", new.unwrap_or_else(|| "space".to_owned())),
                };
                let message = format!("{action}: {summary}");
                let (old, new) = hunk.compared(text, &applied);
                let details = json!({"severity": "proposed", "message": message, "before": old, "after": new, "reason": summary, "fix": key});
                mark(details, text, hunk.before)
            });
            Self {
                fingerprint: fingerprint(text),
                marks: marks.collect(),
                path: path.to_owned(),
            }
        })
    }
}
impl Hunk {
    /// The places where `after` differs from `before`, or none when the texts are too long to compare.
    fn between(before: &str, after: &str) -> Vec<Self> {
        let limits = UnifiedDiffOptions::new();
        let fits = |text: &str| text.len() <= limits.max_input_bytes() && text.lines().count() <= limits.max_lines();
        if fits(before) && fits(after) {
            let diff = TextDiff::from_lines(before, after);
            let (old, new) = (offsets(diff.iter_old_slices()), offsets(diff.iter_new_slices()));
            let bytes = |offsets: &[usize], lines: Range<usize>| {
                let at = |line: usize| offsets.get(line).copied().unwrap_or_default();
                at(lines.start)..at(lines.end)
            };
            let changed = diff.ops().iter().filter(|op| op.tag() != DiffTag::Equal);
            // Lines that changed one for one are separate places, so that fixes on neighboring lines stay apart.
            let places = changed.flat_map(|op| {
                let (was, is) = (op.old_range(), op.new_range());
                if was.len() == is.len() {
                    let pairs = was.zip(is).map(|(was, is)| (was..was.saturating_add(1), is..is.saturating_add(1)));
                    pairs.collect::<Vec<_>>()
                } else {
                    vec![(was, is)]
                }
            });
            let hunks = places.map(|(was, is)| Self {
                after: bytes(&new, is),
                before: bytes(&old, was),
            });
            hunks.map(|hunk| hunk.narrowed(before, after)).collect()
        } else {
            Vec::new()
        }
    }
    /// The texts to compare before and after. An addition or a removal inside a line says little on its own, so it comes with its line.
    fn compared(&self, before: &str, after: &str) -> (String, String) {
        let (old, new) = (shown(before, &self.before), shown(after, &self.after));
        let in_line = !old.contains('\n') && !new.contains('\n');
        let one_sided = old.trim().is_empty() || new.trim().is_empty();
        if in_line && one_sided {
            let line = |text: &str, at: usize| {
                let (head, rest) = text.split_at_checked(at).unwrap_or_default();
                let start = head.rsplit('\n').next().unwrap_or_default();
                let end = rest.lines().next().unwrap_or_default();
                shown(&format!("{start}{end}"), &(0..start.len().saturating_add(end.len())))
                    .trim()
                    .to_owned()
            };
            (line(before, self.before.start), line(after, self.after.start))
        } else {
            (old, new)
        }
    }
    /// The hunk without the text that both sides start and end with, but with whole words.
    fn narrowed(self, before: &str, after: &str) -> Self {
        let old = before.get(self.before.clone()).unwrap_or_default();
        let new = after.get(self.after.clone()).unwrap_or_default();
        let alike = old.chars().zip(new.chars()).take_while(|(left, right)| left == right);
        let same = alike.map(|(character, _)| character).collect::<String>();
        let (old_rest, new_rest) = (old.get(same.len()..).unwrap_or_default(), new.get(same.len()..).unwrap_or_default());
        let ends = old_rest
            .chars()
            .rev()
            .zip(new_rest.chars().rev())
            .take_while(|(left, right)| left == right);
        let end = ends.map(|(character, _)| character).collect::<Vec<_>>();
        let ended = end.iter().map(|character| character.len_utf8()).sum::<usize>();
        let changed = |rest: &str| rest.get(..rest.len().saturating_sub(ended)).unwrap_or_default().to_owned();
        let (old_changed, new_changed) = (changed(old_rest), changed(new_rest));
        let starts_in_word = old_changed.starts_with(is_word) || new_changed.starts_with(is_word);
        let ends_in_word = old_changed.ends_with(is_word) || new_changed.ends_with(is_word);
        let word =
            |characters: &mut dyn Iterator<Item = char>| characters.take_while(|character| is_word(*character)).map(char::len_utf8).sum::<usize>();
        let lead = if starts_in_word { word(&mut same.chars().rev()) } else { 0 };
        let tail = if ends_in_word { word(&mut end.iter().rev().copied()) } else { 0 };
        let range = |start: usize, changed: &str| {
            let from = start.saturating_add(same.len());
            from.saturating_sub(lead)..from.saturating_add(changed.len()).saturating_add(tail)
        };
        Self {
            after: range(self.after.start, &new_changed),
            before: range(self.before.start, &old_changed),
        }
    }
}
/// `text` on one line and in quotes, cut when it is long, or nothing when there is only space and separators.
fn excerpt(text: &str) -> Option<String> {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = line.trim_matches(is_separator);
    let cut = trimmed.chars().take(FIX_TEXT).collect::<String>();
    let more = if cut.len() < trimmed.len() { "…" } else { "" };
    (!trimmed.is_empty()).then(|| format!("“{cut}{more}”"))
}
fn is_separator(character: char) -> bool {
    character.is_whitespace() || character == ','
}
fn is_word(character: char) -> bool {
    !(character.is_whitespace() || r#"",:;{}[]()<>"#.contains(character))
}
/// A mark for the editor: `details` with the place of `range` in `text`. Where nothing is left to mark, it covers the line, so that it can still be seen.
fn mark(details: Value, text: &str, range: Range<usize>) -> Option<Value> {
    let inside = text.get(range.clone()).unwrap_or_default();
    let line_start = text
        .get(..range.start)
        .and_then(|head| head.rfind('\n'))
        .map_or(0, |at| at.saturating_add(1));
    let line = text.get(line_start..).and_then(|rest| rest.lines().next()).unwrap_or_default();
    let (start, covered) = if inside.trim_matches(is_separator).is_empty() {
        (line_start, line)
    } else {
        (range.start, inside)
    };
    let kept = covered.trim_matches(is_separator);
    let skipped = covered.len().saturating_sub(covered.trim_start_matches(is_separator).len());
    let from = start.saturating_add(if kept.is_empty() { 0 } else { skipped });
    let end = position(text, from.saturating_add(kept.len())).filter(|_| !kept.is_empty());
    position(text, from).map(|(line, character)| {
        let (end_line, end_character) = end.unzip();
        let place = json!({"line": line, "character": character, "endLine": end_line, "endCharacter": end_character});
        let fields = [details, place].into_iter().filter_map(|part| part.as_object().cloned()).flatten();
        Value::Object(fields.collect())
    })
}
/// Byte offset of each line, and of the end.
fn offsets<'a>(lines: impl Iterator<Item = &'a str>) -> Vec<usize> {
    lines.fold(vec![0], |mut offsets, line| {
        offsets.push(offsets.last().copied().unwrap_or_default().saturating_add(line.len()));
        offsets
    })
}
/// The text in `range`, without control characters.
fn shown(text: &str, range: &Range<usize>) -> String {
    let raw = text.get(range.clone()).unwrap_or_default();
    Untrusted::<String>::new(raw).terminal().to_string()
}

#[cfg(test)]
mod tests;
