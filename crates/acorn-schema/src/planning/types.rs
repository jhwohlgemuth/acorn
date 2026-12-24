//! Structured planning values.
use super::{Kind, LinkKind, LinkTarget, PhaseIdentifier, PrioritySource, SourceMode, Status};
use crate::agent::FrontMatter;
use crate::bucket::Bucket;
use crate::infrastructure::Platform;
use crate::util::constants::app::UNTITLED_PLAN;
use crate::validation::Validate;
use acorn_core::prelude::alloc::{format, String, Vec};
use acorn_core::time::Hours;
use acorn_core::util::MimeType;
use acorn_core::Diagnostic;
use alloc::collections::BTreeSet;
use derive_more::Display;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

/// A viewable asset owned by a folder plan.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    /// Asset format; [`MimeType::is_viewable_asset`] holds for every asset.
    pub kind: MimeType,
    /// Wiki-relative path.
    pub path: String,
}
/// A directed Plan Network edge.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    /// Relationship kind.
    pub kind: LinkKind,
    /// Source plan.
    pub source: Id,
    /// Target plan.
    pub target: Id,
}
/// Plan Network edges ordered by source, target, and kind.
#[derive(Clone, Debug, Default, Deserialize, Eq, Hash, JsonSchema, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Edges(pub(super) Vec<Edge>);
/// Remaining active work estimate.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Estimate {
    /// Epics counted (no phase estimate applies).
    pub epics: usize,
    /// Phases with a usable estimate.
    pub estimated: usize,
    /// Sum of estimated active hours.
    pub hours: Hours,
    /// Phases without any estimate; never counted as zero hours.
    pub unknown: usize,
}
/// Stable plan identifier: `<bucket>:<wiki root>/<wiki-relative path>`, or `<wiki root>/<path>` without a bucket.
/// ### Example
/// ```rust
/// use acorn_schema::bucket::Bucket;
/// use acorn_schema::planning::Id;
///
/// assert_eq!(Id::new(Some(&Bucket::from("repo")), "project/.wiki", "beta/index.md").as_str(), "repo:project/.wiki/beta/index.md");
/// assert_eq!(Id::new(None, ".wiki", "plan.md").as_str(), ".wiki/plan.md");
/// ```
#[derive(Clone, Debug, Deserialize, Display, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[display("{_0}")]
#[serde(transparent)]
pub struct Id(String);
/// A Markdown link found in a plan.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Link {
    /// Link destination as written.
    pub href: String,
    /// [`LinkKind::Dependency`] or [`LinkKind::Reference`], from the enclosing heading.
    pub kind: LinkKind,
    /// One-based line.
    pub line: usize,
    /// Resolved target.
    pub target: LinkTarget,
    /// Link text.
    pub text: String,
}
/// A plan's executable phase.
#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Phase {
    /// Phase body Markdown, excluding its heading.
    pub body: String,
    /// Hours from an explicit `Budget:` field.
    pub budget: Option<Hours>,
    /// Stable identifier such as `PWB-10A` or `Phase 2`.
    pub id: PhaseIdentifier,
    /// One-based line of the phase heading or list item.
    #[validate(range(min = 1))]
    pub line: usize,
    /// Other phase identifiers referenced in the body.
    #[serde(default)]
    pub refs: Vec<PhaseIdentifier>,
    /// Hours from an explicit `Remaining:` field.
    pub remaining: Option<Hours>,
    /// Effective status.
    pub status: Status,
    /// Whether the status came from an explicit `Status:` field rather than the plan default.
    pub status_declared: bool,
    /// Title without the identifier.
    pub title: String,
}
/// A parsed plan or Epic entrypoint.
#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    /// Wiki-relative assets, ordered by path:
    /// everything in a folder plan's folder, or a single-file plan's saved drawings in `_assets/diagrams/<plan path without .md>/`.
    #[serde(default)]
    pub assets: Vec<Asset>,
    /// Bucket that supplied the plan, when the input named one.
    pub bucket: Option<Bucket>,
    /// Wiki-relative adjacent Markdown documents owned by a folder plan.
    #[serde(default)]
    pub documents: Vec<String>,
    /// Status derived from phases when declared in-progress metadata is stale.
    pub effective_status: Option<Status>,
    /// Remaining work estimate.
    pub estimate: Estimate,
    /// Front matter; recognized planning fields are typed and checked.
    pub frontmatter: FrontMatter,
    /// Stable identifier.
    pub id: Id,
    /// Plan or Epic.
    pub kind: Kind,
    /// Markdown links outside fenced code.
    #[serde(default)]
    pub links: Vec<Link>,
    /// Wiki-relative entrypoint path.
    #[validate(nonempty)]
    pub path: String,
    /// Unique phase-like identifiers referenced anywhere outside fenced code.
    #[serde(default)]
    pub phase_refs: Vec<PhaseIdentifier>,
    /// Executable phases in source order; always empty for an Epic.
    #[serde(default)]
    #[validate(nested)]
    pub phases: Vec<Phase>,
    /// Operating-system platforms derived from `os:` and platform tags.
    #[serde(default)]
    pub platforms: Vec<Platform>,
    /// Bucket-relative `.wiki` root path.
    #[validate(nonempty)]
    pub root: String,
    /// Lowercased search haystack.
    pub search_text: String,
    /// Level-one Markdown sections.
    #[serde(default)]
    pub sections: Vec<Section>,
}
/// Parsed portfolio across every supplied bucket.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Portfolio {
    /// Diagnostics ordered by source, path, line, code, and message.
    #[serde(default)]
    pub diagnostics: Vec<Diagnostic>,
    /// Plan Network edges in deterministic order.
    #[serde(default)]
    pub edges: Edges,
    /// Plans ordered by bucket, root, and path.
    #[serde(default)]
    pub plans: Vec<Plan>,
    /// Authoritative per-root ranking, independent of UI sorting.
    #[serde(default)]
    pub ranking: Vec<RankedPlan>,
    /// Loaded sources and their modes.
    #[serde(default)]
    pub sources: Vec<Source>,
}
/// Dashboard read model derived from a [`Portfolio`].
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioSummary {
    /// Coordination Epics.
    pub epics: usize,
    /// Error diagnostics.
    pub errors: usize,
    /// Remaining work across executable plans; proposed plans contribute none.
    pub estimate: Estimate,
    /// Phases of executable plans by status, in status order; proposed plans' phases are left out.
    #[serde(default)]
    pub phases: Vec<StatusCount>,
    /// Plans and Epics by effective status, in status order.
    #[serde(default)]
    pub plan_statuses: Vec<StatusCount>,
    /// Executable plans, excluding proposed plans.
    pub plans: usize,
    /// Proposed plans, which are not yet executable.
    #[serde(default)]
    pub proposed: usize,
    /// Warning diagnostics.
    pub warnings: usize,
}
/// A plan's authoritative position within its wiki root.
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RankedPlan {
    /// Ranked plan.
    pub plan: Id,
    /// One-based rank within the root.
    pub rank: usize,
    /// Rank origin.
    pub source: PrioritySource,
}
/// A level-one Markdown section.
#[derive(Clone, Debug, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    /// Body Markdown excluding the heading.
    pub body: String,
    /// Heading text; empty for leading text before the first heading.
    pub heading: String,
    /// One-based heading line.
    pub line: usize,
}
/// One loaded planning or research source and its project boundary.
#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Bucket that supplied the source, when the input named one.
    pub bucket: Option<Bucket>,
    /// Source mode.
    pub mode: SourceMode,
    /// Bucket-relative project root; empty for the bucket root.
    pub project: String,
    /// Bucket-relative `.wiki` root, when present.
    pub wiki: Option<String>,
}
/// Number of plans or phases with one status.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StatusCount {
    /// Count.
    pub count: usize,
    /// Status.
    pub status: Status,
}
/// Bucket name and wiki-relative root that identify one loaded wiki.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WikiKey {
    /// Bucket that supplied the wiki, if any.
    pub bucket: Option<String>,
    /// Wiki-relative root.
    pub root: String,
}
/// One workspace file offered to the parser.
#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, Eq, Hash, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceFile {
    /// Bucket that supplied the file; files without one share a single unnamed bucket.
    pub bucket: Option<Bucket>,
    /// Bucket-relative path using `/` or `\` separators.
    pub path: String,
    /// Byte length.
    pub size: u64,
    /// UTF-8 text for Markdown files; `None` for assets and unread files.
    pub text: Option<String>,
}
impl Id {
    /// Return the identifier text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
    /// Build a stable identifier from an optional bucket, a wiki root, and a wiki-relative path.
    pub fn new(bucket: Option<&Bucket>, root: &str, path: &str) -> Self {
        match bucket {
            | Some(bucket) => Self(format!("{}:{root}/{path}", bucket.name)),
            | None => Self(format!("{root}/{path}")),
        }
    }
}
impl Plan {
    /// Short ID shown beside the title: an Epic's declared `code`, such as `E-PAI`, or a plan's [phase prefixes](Plan::phase_code).
    pub fn code(&self) -> Option<String> {
        match self.kind {
            | Kind::Epic => self.frontmatter.code.clone(),
            | Kind::Plan => self.phase_code(),
        }
    }
    /// Whether the plan counts as executable work: a phased plan that is not [proposed](Plan::is_proposed).
    pub fn is_executable(&self) -> bool {
        self.kind == Kind::Plan && !self.is_proposed()
    }
    /// Whether the plan declares [`Status::Proposed`]; it is then excluded from counts, totals, the top 10 and the phase tracker.
    pub fn is_proposed(&self) -> bool {
        self.kind == Kind::Plan && self.frontmatter.status == Some(Status::Proposed)
    }
    /// Whether the plan is a likely quick win: [executable](Plan::is_executable), with one remaining phase that is not
    /// blocked.
    ///
    /// Completed phases are pruned from plans rather than marked done, so every listed phase is still to do.
    pub fn is_quick_win(&self) -> bool {
        let one_left = matches!(self.phases.as_slice(), [phase] if phase.status != Status::Blocked);
        self.is_executable() && one_left
    }
    /// Most urgent remaining phase, earliest in source order among equals.
    pub fn next_phase(&self) -> Option<&Phase> {
        self.phases.iter().min_by_key(|phase| u8::from(phase.status))
    }
    /// Letter prefixes of the phase identifiers, such as `LUN` for `LUN-01`, joined with `/` when phases use several.
    pub fn phase_code(&self) -> Option<String> {
        let prefixes = self
            .phases
            .iter()
            .filter_map(|phase| phase.id.as_str().split_once('-').map(|(prefix, _)| prefix))
            .filter(|prefix| !prefix.is_empty() && prefix.chars().all(|letter| letter.is_ascii_alphabetic()))
            .fold(Vec::<&str>::new(), |mut found, prefix| {
                if !found.contains(&prefix) {
                    found.push(prefix);
                }
                found
            });
        (!prefixes.is_empty()).then(|| prefixes.join("/"))
    }
    /// Front matter tags; empty when the plan declares none.
    pub fn tags(&self) -> BTreeSet<&str> {
        self.frontmatter.tags.iter().flatten().map(String::as_str).collect()
    }
    /// Front matter title, or [`UNTITLED_PLAN`] when none is usable.
    pub fn title(&self) -> &str {
        self.frontmatter.title.as_deref().unwrap_or(UNTITLED_PLAN)
    }
    /// Palette slot for the plan's wiki among `wikis`, cycling through `palette` colours; none when fewer than two wikis
    /// are loaded, so a single wiki stays neutral.
    pub fn wiki_color(&self, wikis: &[WikiKey], palette: usize) -> Option<usize> {
        let key = self.wiki_key();
        let colored = wikis.len() > 1;
        wikis
            .iter()
            .position(|wiki| *wiki == key)
            .filter(|_| colored)
            .and_then(|index| index.checked_rem(palette))
    }
    /// Bucket name and wiki root that identify the wiki the plan belongs to.
    pub fn wiki_key(&self) -> WikiKey {
        WikiKey {
            bucket: self.bucket.as_ref().map(|bucket| bucket.name.clone()),
            root: self.root.clone(),
        }
    }
}
impl WikiKey {
    /// Visible wiki name: its root, prefixed by the bucket when there is one.
    pub fn label(&self) -> String {
        match &self.bucket {
            | Some(name) => format!("{name}: {}", self.root),
            | None => self.root.clone(),
        }
    }
}
