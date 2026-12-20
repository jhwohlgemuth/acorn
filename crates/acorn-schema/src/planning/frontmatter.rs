//! Lenient, per-field decoding of plan front matter into [`FrontMatter`].
use super::document::Document;
use super::{DiagnosticCode, Difficulty, Execution, Impact, Priority, Status};
use crate::agent::FrontMatter;
use crate::util::constants::app::PLANNING_FIELDS;
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::time::Hours;
use acorn_core::{Diagnostic, Severity};
use core::str::FromStr;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use serde_json::{Map, Value};

/// Field reader that reports invalid values at their front matter line.
#[derive(Clone, Copy)]
struct Decoder<'a> {
    document: &'a Document,
    fields: &'a Map<String, Value>,
}
impl Decoder<'_> {
    fn date(&self, key: &str) -> (Option<String>, Vec<Diagnostic>) {
        match self.fields.get(key) {
            | Some(Value::String(value)) if FrontMatter::is_valid_date(value) => (Some(value.clone()), Vec::new()),
            | Some(_) => (
                None,
                vec![self.invalid(key, "must be a YYYY-MM-DD date or RFC 3339 timestamp with a time zone")],
            ),
            | None => (None, Vec::new()),
        }
    }
    fn invalid(&self, key: &str, message: &str) -> Diagnostic {
        Diagnostic::invalid_field(key, message).with_line(self.document.key_line(key))
    }
    fn list(&self, key: &str) -> (Option<Vec<String>>, Vec<Diagnostic>) {
        match self.fields.get(key) {
            | Some(Value::String(value)) => (
                Some(
                    value
                        .split(|character: char| character == ',' || character.is_whitespace())
                        .filter(|item| !item.is_empty())
                        .map(ToString::to_string)
                        .collect(),
                ),
                Vec::new(),
            ),
            | Some(Value::Array(items)) if items.iter().all(Value::is_string) => (
                Some(
                    items
                        .iter()
                        .filter_map(|item| item.as_str().map(str::trim))
                        .filter(|item| !item.is_empty())
                        .map(ToString::to_string)
                        .collect(),
                ),
                Vec::new(),
            ),
            | Some(_) => (None, vec![self.invalid(key, "must be a list of strings")]),
            | None => (None, Vec::new()),
        }
    }
    fn text(&self, key: &str) -> (Option<String>, Vec<Diagnostic>) {
        match self.fields.get(key) {
            | Some(Value::String(value)) => (Some(value.clone()), Vec::new()),
            | Some(_) => (None, vec![self.invalid(key, "must be text")]),
            | None => (None, Vec::new()),
        }
    }
    fn value<T: FromStr>(&self, key: &str, allowed: &[impl ToString]) -> (Option<T>, Vec<Diagnostic>) {
        let parsed = self.fields.get(key).map(|value| value.as_str().and_then(|text| T::from_str(text).ok()));
        let names = allowed.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
        match parsed {
            | Some(Some(value)) => (Some(value), Vec::new()),
            | Some(None) => (None, vec![self.invalid(key, &format!("must be one of: {names}"))]),
            | None => (None, Vec::new()),
        }
    }
}
impl FrontMatter {
    /// Instant a front matter date names, for ordering: a zoned RFC 3339 timestamp as written, a `YYYY-MM-DD` date at
    /// midnight UTC; nothing when [`FrontMatter::is_valid_date`] rejects it.
    /// ### Example
    /// ```rust
    /// use acorn_schema::agent::FrontMatter;
    ///
    /// let day = FrontMatter::instant("2026-12-10").unwrap();
    /// let morning = FrontMatter::instant("2026-12-10T08:30:00-05:00").unwrap();
    /// assert!(day < morning);
    /// assert!(FrontMatter::instant("2026-12-10T08:30:00").is_none());
    /// ```
    pub fn instant(value: &str) -> Option<Timestamp> {
        let date_only = value.len() == 10;
        if date_only {
            value
                .parse::<Date>()
                .ok()
                .and_then(|date| TimeZone::UTC.to_timestamp(date.to_datetime(Time::midnight())).ok())
        } else if value.contains('T') {
            value.parse::<Timestamp>().ok()
        } else {
            None
        }
    }
    /// Whether `value` is a well-formed Epic ID: `E-` and two to six uppercase ASCII letters.
    /// ### Example
    /// ```rust
    /// use acorn_schema::agent::FrontMatter;
    ///
    /// assert!(FrontMatter::is_epic_code("E-PAI"));
    /// assert!(!FrontMatter::is_epic_code("PAI"));
    /// assert!(!FrontMatter::is_epic_code("E-pai"));
    /// assert!(!FrontMatter::is_epic_code("E-A"));
    /// ```
    pub fn is_epic_code(value: &str) -> bool {
        let letters = value.strip_prefix("E-").unwrap_or_default();
        (2..=6).contains(&letters.len()) && letters.chars().all(|letter| letter.is_ascii_uppercase())
    }
    /// Whether a front matter date is a real `YYYY-MM-DD` date or a zoned RFC 3339 timestamp.
    /// ### Example
    /// ```rust
    /// use acorn_schema::agent::FrontMatter;
    ///
    /// assert!(FrontMatter::is_valid_date("2026-12-10"));
    /// assert!(FrontMatter::is_valid_date("2026-12-10T08:30:00-05:00"));
    /// assert!(!FrontMatter::is_valid_date("2026-02-30"));
    /// assert!(!FrontMatter::is_valid_date("2026-12-10T08:30:00"));
    /// ```
    pub fn is_valid_date(value: &str) -> bool {
        Self::instant(value).is_some()
    }
    /// Decode plan front matter one field at a time so an invalid value is dropped with a diagnostic instead of rejecting the plan.
    ///
    /// Diagnostics carry a line and field but no path; the caller locates them.
    pub(super) fn plan(document: &Document) -> (Self, Vec<Diagnostic>) {
        let empty = Map::new();
        let fields = document.frontmatter.as_ref().unwrap_or(&empty);
        let decoder = Decoder { document, fields };
        let unknown = fields.keys().filter(|key| !PLANNING_FIELDS.contains(&key.as_str())).map(|key| {
            DiagnosticCode::UnknownField
                .diagnostic(Severity::Warning, format!("Unknown front matter field `{key}`"))
                .with_line(document.key_line(key))
        });
        let (title, title_diagnostics) = decoder.text("title");
        let (description, description_diagnostics) = decoder.text("description");
        let (kind, kind_diagnostics) = decoder.text("type");
        let (okf_version, version_diagnostics) = match fields.get("okf_version") {
            | Some(Value::Number(number)) => (Some(number.to_string()), Vec::new()),
            | _ => decoder.text("okf_version"),
        };
        let (created, created_diagnostics) = decoder.date("created");
        let (updated, updated_diagnostics) = decoder.date("updated");
        let (tags, tags_diagnostics) = decoder.list("tags");
        let (package, package_diagnostics) = decoder.list("package");
        let (status, status_diagnostics) = decoder.value::<Status>("status", &Status::values());
        let (priority, priority_diagnostics) = decoder.value::<Priority>("priority", &Priority::values());
        let (impact, impact_diagnostics) = decoder.value::<Impact>("impact", &Impact::values());
        let (difficulty, difficulty_diagnostics) = decoder.value::<Difficulty>("difficulty", &Difficulty::values());
        let (execution, execution_diagnostics) = decoder.value::<Execution>("execution", &[Execution::Coordination, Execution::Phased]);
        let budget = fields
            .get("phase_budget_hours")
            .map(|value| value.as_f64().and_then(Hours::new).filter(|hours| hours.is_positive()));
        let (phase_budget, budget_diagnostics) = match budget {
            | Some(Some(hours)) => (Some(hours), Vec::new()),
            | Some(None) => (None, vec![decoder.invalid("phase_budget_hours", "must be a positive number")]),
            | None => (None, Vec::new()),
        };
        let (declared_code, code_text_diagnostics) = decoder.text("code");
        let malformed = declared_code.as_deref().is_some_and(|value| !Self::is_epic_code(value));
        let well_formed = declared_code.filter(|value| Self::is_epic_code(value));
        let phased = execution == Some(Execution::Phased);
        let code_diagnostics = code_text_diagnostics
            .into_iter()
            .chain(malformed.then(|| decoder.invalid("code", "must be `E-` followed by two to six uppercase letters, such as `E-PAI`")))
            .chain(
                (phased && well_formed.is_some())
                    .then(|| decoder.invalid("code", "is for Epics only; an executable plan's ID comes from its phase prefixes")),
            )
            .collect::<Vec<_>>();
        let code = well_formed.filter(|_| !phased);
        let named = title.filter(|value| !value.trim().is_empty());
        let missing_title = named.is_none().then(|| {
            DiagnosticCode::MissingTitle
                .diagnostic(Severity::Error, "Plan has no title")
                .with_line(Some(1))
        });
        let diagnostics = unknown
            .chain(title_diagnostics)
            .chain(description_diagnostics)
            .chain(kind_diagnostics)
            .chain(version_diagnostics)
            .chain(created_diagnostics)
            .chain(updated_diagnostics)
            .chain(tags_diagnostics)
            .chain(package_diagnostics)
            .chain(status_diagnostics)
            .chain(priority_diagnostics)
            .chain(impact_diagnostics)
            .chain(difficulty_diagnostics)
            .chain(execution_diagnostics)
            .chain(budget_diagnostics)
            .chain(code_diagnostics)
            .chain(missing_title)
            .collect();
        let value = Self::init()
            .description(description.unwrap_or_default())
            .maybe_code(code)
            .maybe_created(created)
            .maybe_difficulty(difficulty)
            .maybe_execution(execution)
            .maybe_impact(impact)
            .maybe_okf_version(okf_version)
            .maybe_package(package)
            .maybe_phase_budget(phase_budget)
            .maybe_priority(priority)
            .maybe_status(status)
            .maybe_tags(tags)
            .maybe_title(named)
            .maybe_type(kind)
            .maybe_updated(updated)
            .build();
        (value, diagnostics)
    }
}
