//! Level-one sections, executable phases, and work estimates.
use super::document::{split_headings, text, Line};
use super::{Estimate, Kind, Phase, PhaseIdentifier, Section, Status};
use crate::util::constants::app::PLANNING_REMAINING_FIELDS;
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::time::Hours;
use acorn_core::util::stable_deduplicate;

/// A phase status written in the plan that no [`Status`] matches: line and message.
pub(super) type InvalidStatus = (usize, String);
/// Sections, their phases in source order, and unrecognized phase statuses.
pub(super) type Parsed = (Vec<Section>, Vec<Phase>, Vec<InvalidStatus>);

impl Estimate {
    /// Remaining work: one Epic, or each phase's remaining, budget, or default plan budget hours.
    pub fn new(kind: Kind, phases: &[Phase], fallback: Option<Hours>) -> Self {
        match kind {
            | Kind::Epic => Self { epics: 1, ..Self::default() },
            | Kind::Plan => phases.iter().fold(Self::default(), |total, phase| {
                let hours = phase.remaining.or(phase.budget).or(fallback.filter(|hours| hours.is_positive()));
                match hours {
                    | Some(hours) => Self {
                        estimated: total.estimated.saturating_add(1),
                        hours: [total.hours, hours].into_iter().sum(),
                        ..total
                    },
                    | None => Self {
                        unknown: total.unknown.saturating_add(1),
                        ..total
                    },
                }
            }),
        }
    }
}
impl Phase {
    /// Build a phase from its lines; `default` applies when no `Status:` field is recognized.
    pub(super) fn new(
        id: PhaseIdentifier,
        title: String,
        line: usize,
        lines: &[&str],
        body: String,
        default: Status,
    ) -> (Self, Option<InvalidStatus>) {
        let declared = lines
            .iter()
            .find_map(|text| field(text).filter(|(key, _)| key == "status").map(|(_, value)| value));
        let parsed = declared
            .as_deref()
            .map(|value| Status::from_label(value).filter(|status| status.is_phase()));
        let invalid = match (&declared, parsed) {
            | (Some(value), Some(None)) => Some((line, format!("Phase {id} status `{value}` is not recognized; using `{default}`"))),
            | _ => None,
        };
        let status = parsed.flatten();
        let refs = stable_deduplicate(
            lines
                .iter()
                .flat_map(|text| PhaseIdentifier::scan(text))
                .filter(|reference| *reference != id),
        );
        let value = Self {
            body,
            budget: field_hours(lines, &["budget"]),
            id,
            line,
            refs,
            remaining: field_hours(lines, &PLANNING_REMAINING_FIELDS),
            status: status.unwrap_or(default),
            status_declared: status.is_some(),
            title,
        };
        (value, invalid)
    }
}
fn field(line: &str) -> Option<(String, String)> {
    let cleaned: String = line.chars().filter(|character| *character != '*' && *character != '`').collect();
    let stripped = cleaned.trim_start_matches([' ', '\t', '-', '+', '>']).trim();
    stripped
        .split_once(':')
        .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_string()))
}
fn field_hours(lines: &[&str], keys: &[&str]) -> Option<Hours> {
    let found = lines.iter().find_map(|line| field(line).filter(|(key, _)| keys.contains(&key.as_str())));
    found.and_then(|(key, value)| {
        let bare = !value.is_empty() && value.chars().all(|character| character.is_ascii_digit() || character == '.');
        match key.ends_with("hours") && bare {
            | true => Hours::parse(&format!("{value} hours")),
            | false => Hours::parse(&value),
        }
    })
}
fn headed_phases(body: &[Line<'_>], default: Status) -> (Vec<Phase>, Vec<InvalidStatus>) {
    split_headings(body, "## ")
        .into_iter()
        .filter_map(|(subheading, chunk)| subheading.map(|line| (line, chunk)))
        .map(|(line, chunk)| {
            let heading = line.text.strip_prefix("## ").unwrap_or_default().trim();
            let unfenced: Vec<&str> = chunk
                .iter()
                .filter(|candidate| !candidate.fenced)
                .map(|candidate| candidate.text)
                .collect();
            match PhaseIdentifier::heading(heading) {
                | Some((id, rest)) => {
                    let (value, invalid) = Phase::new(id, phase_title(rest), line.number, &unfenced, text(chunk), default);
                    (vec![value], invalid.into_iter().collect())
                }
                | None if mentions_phases(heading) => list_phases(chunk, default),
                | None => (Vec::new(), Vec::new()),
            }
        })
        .fold((Vec::new(), Vec::new()), |(phases, invalid), (more, more_invalid)| {
            (
                phases.into_iter().chain(more).collect(),
                invalid.into_iter().chain(more_invalid).collect(),
            )
        })
}
fn list_item(text: &str) -> Option<(&str, &str)> {
    let trimmed = text.trim_start();
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let number = trimmed.get(..digits).unwrap_or_default();
    let rest = trimmed.get(digits..).unwrap_or_default();
    let item = rest
        .strip_prefix(['.', ')'])
        .filter(|item| item.starts_with([' ', '\t']))
        .map(str::trim)
        .filter(|item| !item.is_empty());
    item.filter(|_| digits > 0).map(|item| (number, item))
}
fn list_phases(lines: &[Line<'_>], default: Status) -> (Vec<Phase>, Vec<InvalidStatus>) {
    let items: Vec<(&str, usize, Vec<&str>)> = lines
        .iter()
        .filter(|line| !line.fenced)
        .fold((Vec::new(), false), |(mut items, open), line| match list_item(line.text) {
            | Some((number, text)) => {
                items.push((number, line.number, vec![text]));
                (items, true)
            }
            | None if open && line.text.starts_with([' ', '\t']) && !line.text.trim().is_empty() => {
                if let Some((_, _, parts)) = items.last_mut() {
                    parts.push(line.text);
                }
                (items, true)
            }
            | None => (items, false),
        })
        .0;
    let phases: Vec<(Phase, Option<InvalidStatus>)> = items
        .into_iter()
        .filter_map(|(number, line, parts)| {
            let body = parts.join("\n");
            let title = sentence(body.trim());
            PhaseIdentifier::numbered(number).map(|id| Phase::new(id, title, line, &parts, body, default))
        })
        .collect();
    let invalid = phases.iter().filter_map(|(_, invalid)| invalid.clone()).collect();
    (phases.into_iter().map(|(phase, _)| phase).collect(), invalid)
}
fn mentions_phases(heading: &str) -> bool {
    heading
        .split(|character: char| !character.is_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case("phase") || word.eq_ignore_ascii_case("phases"))
}
fn phase_title(rest: &str) -> String {
    let trimmed = rest.trim();
    trimmed
        .strip_prefix(['-', ':', '.', '\u{2013}', '\u{2014}'])
        .map(str::trim_start)
        .unwrap_or(trimmed)
        .to_string()
}
/// Level-one sections and the executable phases under them.
pub(super) fn sections(lines: &[Line<'_>], default: Status) -> Parsed {
    let parsed: Vec<(Section, Vec<Phase>, Vec<InvalidStatus>)> = split_headings(lines, "# ")
        .into_iter()
        .filter(|(heading, body)| heading.is_some() || !text(body).trim().is_empty())
        .map(|(heading, body)| {
            let title = heading.and_then(|line| line.text.strip_prefix("# ")).map(str::trim).unwrap_or_default();
            let (headed, headed_invalid) = headed_phases(body, default);
            let (phases, invalid) = match headed.is_empty() && heading.is_some() && mentions_phases(title) {
                | true => list_phases(body, default),
                | false => (headed, headed_invalid),
            };
            let line = heading
                .map(|line| line.number)
                .or_else(|| body.first().map(|line| line.number))
                .unwrap_or(1);
            let section = Section {
                body: text(body),
                heading: title.to_string(),
                line,
            };
            (section, phases, invalid)
        })
        .collect();
    parsed.into_iter().fold(
        (Vec::new(), Vec::new(), Vec::new()),
        |(sections, phases, invalid), (section, more, more_invalid)| {
            (
                sections.into_iter().chain([section]).collect(),
                phases.into_iter().chain(more).collect(),
                invalid.into_iter().chain(more_invalid).collect(),
            )
        },
    )
}
fn sentence(text: &str) -> String {
    let end = text
        .char_indices()
        .find(|(index, character)| {
            ".;:".contains(*character)
                && text
                    .get(index.saturating_add(character.len_utf8())..)
                    .is_some_and(|rest| rest.starts_with(char::is_whitespace))
        })
        .map(|(index, _)| index)
        .unwrap_or(text.len());
    let first = text.get(..end).unwrap_or(text).lines().next().unwrap_or_default();
    first.trim().trim_end_matches(['.', ';', ':']).to_string()
}
