//! Enumerated planning values.
use super::Id;
use crate::util::constants::app::PLANNING_DEPENDENCY_HEADINGS;
use acorn_core::prelude::alloc::{format, String, ToString, Vec};
use acorn_core::util::StringConversion;
use acorn_core::Diagnostic;
use acorn_core::Severity;
use core::str::FromStr;
use derive_more::Display;
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::{Deserialize, Serialize};
use serde_with::{DeserializeFromStr, SerializeDisplay};
use strum::{EnumIter, EnumString, IntoEnumIterator};

/// Machine-readable planning diagnostic code, rendered in kebab case as [`Diagnostic::code`].
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum DiagnosticCode {
    /// A Markdown document exceeds [`MAX_PLANNING_DOCUMENT_BYTES`](crate::util::constants::app::MAX_PLANNING_DOCUMENT_BYTES).
    #[display("document-too-large")]
    DocumentTooLarge,
    /// Two phases in one plan share an identifier.
    #[display("duplicate-phase")]
    DuplicatePhase,
    /// The supplied files exceed a portfolio input bound.
    #[display("input-limit")]
    InputLimit,
    /// A front matter or phase field has an invalid value.
    #[display("invalid-field")]
    InvalidField,
    /// A supplied path is empty, absolute, or contains traversal.
    #[display("invalid-path")]
    InvalidPath,
    /// Front matter cannot be parsed.
    #[display("invalid-yaml")]
    InvalidYaml,
    /// A plan links to a wiki asset that was not supplied.
    #[display("missing-asset")]
    MissingAsset,
    /// A plan has no title.
    #[display("missing-title")]
    MissingTitle,
    /// No usable root index priority table exists; fallback order is active.
    #[display("priority-fallback")]
    PriorityFallback,
    /// A declared in-progress plan has no in-progress phase.
    #[display("status-mismatch")]
    StatusMismatch,
    /// Front matter contains an unrecognized field.
    #[display("unknown-field")]
    UnknownField,
    /// A wiki-relative Markdown link targets no supplied file.
    #[display("unresolved-link")]
    UnresolvedLink,
    /// A root index priority entry targets no parsed plan.
    #[display("unresolved-priority")]
    UnresolvedPriority,
    /// A link escapes its bucket.
    #[display("unsafe-link")]
    UnsafeLink,
}
/// Plan difficulty: a shared [`Level`] or a difficulty-only assessment.
#[derive(Clone, Copy, Debug, DeserializeFromStr, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, SerializeDisplay)]
#[schemars(schema_with = "Difficulty::schema")]
pub enum Difficulty {
    /// Low, medium, or high; `easy` and `hard` are accepted as aliases.
    #[display("{_0}")]
    Level(Level),
    /// Phases differ materially in difficulty.
    #[display("mixed")]
    Mixed,
    /// Difficulty has not been assessed.
    #[display("not-assessed")]
    NotAssessed,
}
/// Plan execution model.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(ascii_case_insensitive, serialize_all = "kebab-case")]
pub enum Execution {
    /// Coordination record (Epic) without executable phases.
    #[display("coordination")]
    Coordination,
    /// Executable plan with bounded phases.
    #[display("phased")]
    Phased,
}
/// Plan impact: a shared [`Level`], or critical, or not assessed.
#[derive(Clone, Copy, Debug, DeserializeFromStr, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, SerializeDisplay)]
#[schemars(schema_with = "Impact::schema")]
pub enum Impact {
    /// Low, medium, or high impact.
    #[display("{_0}")]
    Level(Level),
    /// Critical impact.
    #[display("critical")]
    Critical,
    /// Impact has not been assessed.
    #[display("not-assessed")]
    NotAssessed,
}
/// Whether a plan is executable or a coordination Epic.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum Kind {
    /// Coordination record, or a legacy plan with no parsed phases.
    #[display("epic")]
    Epic,
    /// Executable phased plan.
    #[display("plan")]
    Plan,
}
/// Shared low-to-high scale reused by [`Difficulty`], [`Impact`], and [`Priority`].
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(ascii_case_insensitive, serialize_all = "kebab-case")]
pub enum Level {
    /// Low.
    #[display("low")]
    Low,
    /// Medium.
    #[display("medium")]
    Medium,
    /// High.
    #[display("high")]
    High,
}
/// Kind of relationship between two plans in the Plan Network.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum LinkKind {
    /// Link under a Dependencies, Prerequisites, or Blocked-by heading.
    #[display("dependency")]
    Dependency,
    /// Link from a coordination Epic to an executable plan.
    #[display("epic-child")]
    EpicChild,
    /// Reference to a phase uniquely owned by another plan.
    #[display("phase-reference")]
    PhaseReference,
    /// Ordinary internal plan link.
    #[display("reference")]
    Reference,
}
/// Resolved target of a Markdown link in a plan.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum LinkTarget {
    /// A wiki asset, by wiki-relative path.
    Asset {
        /// Wiki-relative asset path.
        path: String,
    },
    /// A non-plan Markdown document, by wiki-relative path.
    Document {
        /// Wiki-relative document path.
        path: String,
    },
    /// A coordination Epic, with an optional fragment.
    Epic {
        /// Target Epic identifier.
        id: Id,
        /// Fragment without the leading `#`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
    },
    /// An absolute URL with a scheme; never resolved as a plan.
    External {
        /// URL as written.
        url: String,
    },
    /// An executable plan, with an optional fragment.
    Plan {
        /// Target plan identifier.
        id: Id,
        /// Fragment without the leading `#`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anchor: Option<String>,
    },
    /// A file outside the wiki but inside the same bucket.
    Project {
        /// Bucket-relative path.
        path: String,
    },
    /// A wiki-relative target that was not supplied.
    Unresolved,
    /// A target that escapes the bucket.
    Unsafe,
}
/// Explicit plan priority: next in line, or a shared [`Level`].
#[derive(Clone, Copy, Debug, DeserializeFromStr, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, SerializeDisplay)]
#[schemars(schema_with = "Priority::schema")]
pub enum Priority {
    /// Next in line.
    #[display("next")]
    Next,
    /// Low, medium, or high priority.
    #[display("{_0}")]
    Level(Level),
}
/// Where a ranked position comes from.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum PrioritySource {
    /// Documented deterministic fallback order.
    #[display("fallback")]
    Fallback,
    /// The root `index.md` `Order | Plan` table.
    #[display("index")]
    Index,
    /// A [`Status::Proposed`] plan, ranked after every executable plan whatever its table row.
    #[display("proposed")]
    Proposed,
}
/// How a loaded source relates planning to research content.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum SourceMode {
    /// A project folder with an adjacent `.wiki`; plans relate only to files under that project.
    #[display("project-with-wiki")]
    ProjectWithWiki,
    /// Research or project files with no `.wiki`; no plans.
    #[display("project-without-wiki")]
    ProjectWithoutWiki,
    /// A `.wiki` with no adjacent project content; no research association.
    #[display("standalone-wiki")]
    StandaloneWiki,
}
/// Plan or phase status, in urgency order apart from the plan-only [`Status::Proposed`].
///
/// A plan's status is derived: the most urgent status any of its phases holds (see [`Status::derive`]). `Proposed` is
/// the one status a plan declares itself, and never a phase status.
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(ascii_case_insensitive, serialize_all = "kebab-case")]
pub enum Status {
    /// Work is defined but not ready.
    #[display("planned")]
    Planned,
    /// Prerequisites hold; work can start.
    #[display("ready")]
    Ready,
    /// Work is actively executing.
    #[display("in-progress")]
    InProgress,
    /// Implementation exists; external acceptance is pending.
    #[display("waiting-on-validation")]
    WaitingOnValidation,
    /// A named prerequisite is missing.
    #[display("blocked")]
    Blocked,
    /// Plan only: an idea that is not yet executable. Its phases are optional, never ready, and it blocks nothing.
    #[display("proposed")]
    Proposed,
}
impl DiagnosticCode {
    /// Create a diagnostic with this code.
    pub fn diagnostic(self, severity: Severity, message: impl Into<String>) -> Diagnostic {
        Diagnostic::init().code(self.to_string()).message(message).severity(severity).build()
    }
}
impl Difficulty {
    /// Every value, in order.
    pub fn values() -> Vec<Self> {
        Level::iter().map(Self::Level).chain([Self::Mixed, Self::NotAssessed]).collect()
    }
    fn schema(_: &mut SchemaGenerator) -> Schema {
        string_schema(&Self::values())
    }
}
impl FromStr for Difficulty {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.sluggify().as_str() {
            | "easy" => Ok(Self::Level(Level::Low)),
            | "hard" => Ok(Self::Level(Level::High)),
            | "mixed" => Ok(Self::Mixed),
            | "not-assessed" => Ok(Self::NotAssessed),
            | other => Level::from_str(other).map(Self::Level).map_err(|_| unknown(value, &Self::values())),
        }
    }
}
impl From<Level> for Difficulty {
    fn from(level: Level) -> Self {
        Self::Level(level)
    }
}
impl Impact {
    /// Every value, in order.
    pub fn values() -> Vec<Self> {
        Level::iter().map(Self::Level).chain([Self::Critical, Self::NotAssessed]).collect()
    }
    fn schema(_: &mut SchemaGenerator) -> Schema {
        string_schema(&Self::values())
    }
}
impl FromStr for Impact {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.sluggify().as_str() {
            | "critical" => Ok(Self::Critical),
            | "not-assessed" => Ok(Self::NotAssessed),
            | other => Level::from_str(other).map(Self::Level).map_err(|_| unknown(value, &Self::values())),
        }
    }
}
impl From<Level> for Impact {
    fn from(level: Level) -> Self {
        Self::Level(level)
    }
}
impl From<Impact> for u8 {
    /// Ranking position, most impactful first: critical, high, medium, low, then not assessed.
    fn from(impact: Impact) -> Self {
        match impact {
            | Impact::Critical => 0,
            | Impact::Level(Level::High) => 1,
            | Impact::Level(Level::Medium) => 2,
            | Impact::Level(Level::Low) => 3,
            | Impact::NotAssessed => 4,
        }
    }
}
impl LinkKind {
    /// Classify links beneath a heading: dependency headings yield [`LinkKind::Dependency`], others [`LinkKind::Reference`].
    pub fn new(heading: &str) -> Self {
        let lowered = heading.to_lowercase();
        match PLANNING_DEPENDENCY_HEADINGS.iter().any(|word| lowered.contains(word)) {
            | true => Self::Dependency,
            | false => Self::Reference,
        }
    }
}
impl LinkTarget {
    /// Target plan or Epic identifier, when the link resolves to one.
    pub fn id(&self) -> Option<&Id> {
        match self {
            | Self::Epic { id, .. } | Self::Plan { id, .. } => Some(id),
            | Self::Asset { .. } | Self::Document { .. } | Self::External { .. } | Self::Project { .. } | Self::Unresolved | Self::Unsafe => None,
        }
    }
}
impl Priority {
    /// Every value, in order.
    pub fn values() -> Vec<Self> {
        [Self::Next].into_iter().chain(Level::iter().rev().map(Self::Level)).collect()
    }
    fn schema(_: &mut SchemaGenerator) -> Schema {
        string_schema(&Self::values())
    }
}
impl FromStr for Priority {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.sluggify().as_str() {
            | "next" => Ok(Self::Next),
            | other => Level::from_str(other).map(Self::Level).map_err(|_| unknown(value, &Self::values())),
        }
    }
}
impl From<Level> for Priority {
    fn from(level: Level) -> Self {
        Self::Level(level)
    }
}
impl From<Priority> for u8 {
    /// Ranking position, most urgent first: next, high, medium, then low.
    fn from(priority: Priority) -> Self {
        match priority {
            | Priority::Next => 0,
            | Priority::Level(Level::High) => 1,
            | Priority::Level(Level::Medium) => 2,
            | Priority::Level(Level::Low) => 3,
        }
    }
}
impl Status {
    /// Most urgent status among `statuses` (in progress, ready, blocked, waiting on validation, then planned); `None` when empty.
    ///
    /// [`Status::Proposed`] is a plan status and is ignored here.
    /// ### Example
    /// ```rust
    /// use acorn_schema::planning::Status;
    ///
    /// assert_eq!(Status::derive([Status::Planned, Status::Blocked, Status::Ready]), Some(Status::Ready));
    /// assert_eq!(Status::derive([Status::WaitingOnValidation, Status::Blocked]), Some(Status::Blocked));
    /// assert_eq!(Status::derive([]), None);
    /// ```
    pub fn derive(statuses: impl IntoIterator<Item = Self>) -> Option<Self> {
        statuses
            .into_iter()
            .filter(|status| status.is_phase())
            .min_by_key(|status| u8::from(*status))
    }
    /// Effective plan status: `proposed` as declared; otherwise the [derived](Status::derive) status of an executable
    /// plan's phases, falling back to the declaration when there are none. Epics keep their declaration here; the
    /// portfolio derives them from their children.
    pub fn effective(declared: Option<Self>, coordination: bool, phases: &[Self]) -> Option<Self> {
        match declared {
            | Some(Self::Proposed) => declared,
            | _ if coordination => declared,
            | _ => Self::derive(phases.iter().copied()).or(declared),
        }
    }
    /// Whether a phase may hold this status; [`Status::Proposed`] is a plan status only.
    pub fn is_phase(self) -> bool {
        self != Self::Proposed
    }
    /// Whether a phase with this status is executable work, which a proposed plan may not hold.
    pub fn is_work(self) -> bool {
        matches!(self, Self::InProgress | Self::Ready | Self::WaitingOnValidation)
    }
    /// Parse a status label that may continue with prose, such as `blocked by PWB-04`.
    ///
    /// Spaces may replace hyphens and case is ignored; the label must end at a non-alphanumeric boundary.
    /// ### Example
    /// ```rust
    /// use acorn_schema::planning::Status;
    ///
    /// assert_eq!(Status::from_label("In Progress"), Some(Status::InProgress));
    /// assert_eq!(Status::from_label("blocked by PWB-04"), Some(Status::Blocked));
    /// assert_eq!(Status::from_label("done"), None);
    /// ```
    pub fn from_label(label: &str) -> Option<Self> {
        let normalized = label.trim().to_ascii_lowercase().replace([' ', '\t'], "-");
        Self::iter().find(|status| {
            normalized
                .strip_prefix(status.to_string().as_str())
                .is_some_and(|rest| !rest.starts_with(|character: char| character.is_ascii_alphanumeric()))
        })
    }
    /// Every value joined for diagnostics.
    pub fn values() -> Vec<Self> {
        Self::iter().collect()
    }
}
impl From<Status> for u8 {
    /// Urgency position, most urgent first: in progress, ready, blocked, waiting on validation, planned, then proposed.
    fn from(status: Status) -> Self {
        match status {
            | Status::InProgress => 0,
            | Status::Ready => 1,
            | Status::Blocked => 2,
            | Status::WaitingOnValidation => 3,
            | Status::Planned => 4,
            | Status::Proposed => 5,
        }
    }
}
fn string_schema<T: ToString>(values: &[T]) -> Schema {
    let names: Vec<String> = values.iter().map(ToString::to_string).collect();
    Schema::try_from(serde_json::json!({"type": "string", "enum": names})).unwrap_or_default()
}
fn unknown<T: ToString>(value: &str, values: &[T]) -> String {
    let allowed = values.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ");
    format!("`{value}` must be one of: {allowed}")
}
