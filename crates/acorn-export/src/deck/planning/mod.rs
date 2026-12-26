//! Plans and Epics as deck content.
use super::activity::facts_part;
use super::diagram::{short_digest, slug, Language, Owner, Request, Sources};
use super::markdown::{fields, parse, runs, Parsed};
use super::{
    omitted, Amount, Block, Chart, ChartKind, Content, DeckError, Detail, Fact, Group, Item, Key, Part, ProjectionOptions, Run, Section, SourceKind,
    Step, Style,
};
use crate::util::constants::{ACCEPTANCE_HEADINGS, BLOCKER_HEADINGS, COORDINATION_HEADINGS, OUTCOME_HEADINGS, RISK_HEADINGS};
use acorn_core::prelude::alloc::{format, vec, String, ToString, Vec};
use acorn_core::time::Hours;
use acorn_core::util::StringExt;
use acorn_core::Diagnostic;
use acorn_schema::planning::{Estimate, Kind, Phase, Plan, Portfolio, Status};
use core::cmp::Reverse;
use core::iter::once;

/// A plan or Epic, the portfolio it belongs to and the diagram files it owns.
#[derive(Clone, Copy, Debug)]
pub struct PlanSource<'a> {
    /// Wiki-relative path and text of each `.pikchr` file the plan owns.
    pub diagrams: &'a [(String, String)],
    /// The plan or Epic.
    pub plan: &'a Plan,
    /// Portfolio with the Epic's child plans.
    pub portfolio: &'a Portfolio,
}
/// Section headings the projection reads, compared in lower case.
pub(crate) struct Headings(pub(crate) &'static [&'static str]);
impl Content<Part> {
    /// Project a plan, or an Epic with its child plans.
    ///
    /// # Errors
    ///
    /// Returns [`DeckError::Source`] when the plan has neither an outcome, a description nor remaining work.
    pub fn planning(source: &PlanSource<'_>, options: &ProjectionOptions) -> Result<Self, DeckError> {
        let plan = source.plan;
        let (overview, report) = source.group();
        let children = source.portfolio.epic_children(plan);
        let epic = plan.kind == Kind::Epic;
        let members = children
            .iter()
            .filter(|_| epic && options.children == Detail::Include)
            .map(|child| child.summary_group());
        let summarized = epic && options.children == Detail::Omit && !children.is_empty();
        let skipped = summarized.then(|| omitted(&plan.path, "Child plans", "Child plan details are not shown"));
        let usable = overview.sections.iter().any(|section| section.key != Key::Identity);
        match usable {
            | true => {
                let content = Self {
                    kind: if epic { SourceKind::Epic } else { SourceKind::Plan },
                    labels: Vec::new(),
                    members: members.collect(),
                    overview,
                    report: report.into_iter().chain(skipped).collect(),
                };
                Ok(content)
            }
            | false => {
                let message = format!("{} has no outcome, description or remaining work to present", plan.path);
                Err(DeckError::Source(message))
            }
        }
    }
}
impl Headings {
    fn matches(&self, heading: &str) -> bool {
        let lower = heading.trim().to_lowercase();
        self.0.iter().any(|name| lower.starts_with(name))
    }
}
impl PlanSource<'_> {
    fn blockers(&self, sources: &Sources) -> Vec<Part> {
        let blocked = |plan: &Plan, prefix: &str| {
            let phases = plan.phases.iter().filter(|phase| phase.status == Status::Blocked);
            let items = phases.map(|phase| {
                let needs = fields(&phase.body, &["Prerequisites", "Prerequisite", "Blocked by", "Blocker"]);
                let reason: Vec<Run> = needs
                    .first()
                    .map(|fact| once(plain(": ")).chain(fact.value.clone()).collect())
                    .unwrap_or_default();
                Item {
                    text: once(strong(format!("{prefix}{} {}", phase.id, phase.title))).chain(reason).collect(),
                    ..Item::default()
                }
            });
            items.collect::<Vec<_>>()
        };
        let children = self.portfolio.epic_children(self.plan);
        let items: Vec<Item> = match self.plan.kind {
            | Kind::Epic => {
                let named = children.iter().map(|child| (child, format!("{}: ", child.title())));
                named.flat_map(|(child, name)| blocked(child, &name)).collect()
            }
            | Kind::Plan => blocked(self.plan, ""),
        };
        let list = (!items.is_empty()).then_some(Part::Block(Block::List(items)));
        list.into_iter().chain(self.written(&BLOCKER_HEADINGS, sources)).collect()
    }
    fn children(&self) -> (Vec<Part>, Vec<Part>) {
        let children = self.portfolio.epic_children(self.plan);
        let status = |plan: &Plan| plan.effective_status.map(label).unwrap_or_else(|| "Not stated".to_string());
        let rows = children.iter().map(|child| {
            let hours = if child.is_proposed() {
                "Not counted".to_string()
            } else {
                child.estimate.label()
            };
            [child.title().to_string(), status(child), hours].map(Run::plain).to_vec()
        });
        let next = children.iter().filter(|child| !child.is_proposed()).filter_map(|child| {
            let phase = child.next_phase();
            phase.map(|phase| {
                [child.title().to_string(), format!("{} {}", phase.id, phase.title), label(phase.status)]
                    .map(Run::plain)
                    .to_vec()
            })
        });
        (
            table(["Plan", "Status", "Remaining hours"], rows.collect()),
            table(["Plan", "Next phase", "Status"], next.collect()),
        )
    }
    /// The plan's own `.pikchr` files, named after their paths below the plan's folder.
    fn files(&self) -> Vec<Part> {
        let owner = Owner::from(self.plan);
        let folder = self
            .plan
            .path
            .rsplit_once('/')
            .map(|(folder, _)| format!("{folder}/"))
            .unwrap_or_default();
        let name = |path: &str| {
            let below = path.strip_prefix(&folder).unwrap_or(path);
            let below = below.strip_prefix("_assets/").unwrap_or(below);
            let parts = below.strip_suffix(".pikchr").unwrap_or(below).split('/').map(slug);
            parts.collect::<Vec<_>>().join("--")
        };
        let requests = self.diagrams.iter().map(|(path, text)| {
            let shared = self.diagrams.iter().any(|(other, _)| other != path && name(other) == name(path));
            let name = match shared {
                | true => format!("{}-{}", name(path), short_digest(path)),
                | false => name(path),
            };
            let file = path.rsplit('/').next().unwrap_or(path);
            let stem = file.strip_suffix(".pikchr").unwrap_or(file);
            let caption = stem.replace(['-', '_'], " ");
            Request::new(Language::Pikchr, text, &caption, &format!("{name}-file"), owner.clone())
        });
        requests.map(Part::Diagram).collect()
    }
    fn group(&self) -> (Group<Part>, Vec<Diagnostic>) {
        let plan = self.plan;
        let owner = Owner::from(plan);
        let sources = Sources::new(
            plan.sections.iter().map(|section| (section.heading.as_str(), section.body.as_str())),
            &owner,
        );
        let description = plan.frontmatter.description.trim();
        let outcome = Some(self.written(&OUTCOME_HEADINGS, &sources))
            .filter(|parts| !parts.is_empty())
            .unwrap_or_else(|| paragraph(runs(description)));
        let (children, next) = self.children();
        let phases = table(["Phase", "Status", "Hours"], plan.phase_rows());
        let sections = [
            Section::new(Key::Identity, "Overview", self.identity()),
            Section::new(Key::Outcome, if plan.kind == Kind::Epic { "Shared outcome" } else { "Outcome" }, outcome),
            Section::new(Key::Children, "Child plans: remaining work", children),
            Section::new(Key::Phases, "Remaining work", phases),
            Section::new(Key::Progression, "Phases", plan.steps()),
            Section::new(Key::HoursChart, "Remaining hours by plan", self.hours_chart()),
            Section::new(Key::NextPhase, "Next phase", plan.next_phase().map(Phase::parts).unwrap_or_default()),
            Section::new(Key::ChildNext, "Next phase of each plan", next),
            Section::new(Key::Blockers, "Blocked work", self.blockers(&sources)),
            Section::new(Key::Risks, "Risks", self.written(&RISK_HEADINGS, &sources)),
            Section::new(Key::Acceptance, "Acceptance criteria", self.written(&ACCEPTANCE_HEADINGS, &sources)),
            Section::new(Key::Coordination, "Coordination", self.written(&COORDINATION_HEADINGS, &sources)),
            Section::new(Key::Diagrams, "Diagrams", self.files()),
        ];
        let group = Group {
            cites: Vec::new(),
            notes: Vec::new(),
            origin: format!("{}/{}", plan.root, plan.path),
            sections: sections.into_iter().flatten().collect(),
            subtitle: Some(if plan.kind == Kind::Epic { "Epic overview" } else { "Plan review" }.to_string()),
            title: plan.title().to_string(),
        };
        (group, self.omissions(&sources))
    }
    /// Remaining hours of the child plans that have an estimate, the largest first.
    fn hours_chart(&self) -> Vec<Part> {
        let children = self.portfolio.epic_children(self.plan);
        let counted = children.iter().filter(|child| !child.is_proposed());
        let mut amounts: Vec<Amount> = counted.map(|child| Amount::hours(child.title(), child.estimate.hours)).collect();
        amounts.sort_by_key(|amount| Reverse(amount.tenths));
        let chart = Chart::new(ChartKind::Bar, "Remaining hours by plan", amounts);
        chart.map(|chart| Part::Block(Block::Chart(chart))).into_iter().collect()
    }
    fn identity(&self) -> Vec<Part> {
        let plan = self.plan;
        let children = self.portfolio.epic_children(plan);
        let estimate = match plan.kind {
            | Kind::Epic => {
                let counted = children.iter().filter(|child| !child.is_proposed());
                counted.fold(Estimate::default(), |total, child| Estimate {
                    epics: 0,
                    estimated: total.estimated.saturating_add(child.estimate.estimated),
                    hours: [total.hours, child.estimate.hours].into_iter().sum(),
                    unknown: total.unknown.saturating_add(child.estimate.unknown),
                })
            }
            | Kind::Plan => plan.estimate,
        };
        let count = match plan.kind {
            | Kind::Epic => Fact::new("Child plans", children.len().to_string()),
            | Kind::Plan => Fact::new("Remaining phases", plan.phases.len().to_string()),
        };
        let impact = plan
            .frontmatter
            .impact
            .map(|impact| impact.to_string().replace('-', " ").capitalized())
            .unwrap_or_default();
        facts_part(vec![
            Fact::new("Status", plan.effective_status.map(label).unwrap_or_default()),
            Fact::new("Impact", impact),
            count,
            Fact::new("Remaining hours", estimate.label()),
            Fact::new("Updated", plan.frontmatter.updated.clone().unwrap_or_default()),
        ])
    }
    fn omissions(&self, sources: &Sources) -> Vec<Diagnostic> {
        let plan = self.plan;
        let used = [
            ACCEPTANCE_HEADINGS,
            BLOCKER_HEADINGS,
            COORDINATION_HEADINGS,
            OUTCOME_HEADINGS,
            RISK_HEADINGS,
        ];
        let phased = |heading: &str| plan.kind == Kind::Plan && heading.to_lowercase().contains("phases");
        let sections = plan.sections.iter().filter(|section| !section.body.trim().is_empty());
        let unused = sections
            .clone()
            .filter(|section| !used.iter().any(|headings| headings.matches(&section.heading)));
        let missing = unused.map(|section| {
            let heading = if section.heading.is_empty() {
                "Introduction"
            } else {
                section.heading.as_str()
            };
            let reason = match phased(heading) {
                | true => "Write sets, locks, validation and handoffs of the phases are not shown",
                | false => "This section is not shown",
            };
            omitted(&plan.path, heading, reason)
        });
        let shown = sections.filter(|section| used.iter().any(|headings| headings.matches(&section.heading)));
        let partial = shown.flat_map(|section| {
            let Parsed { comments, dropped, .. } = parse(&section.body, sources);
            let links = format!("{} links or images point into the wiki; only their text is shown", dropped.len());
            let found = [(dropped.len(), links), (comments, format!("{comments} HTML comments are not shown"))];
            let reasons = found.into_iter().filter(|(count, _)| *count > 0);
            reasons.map(|(_, reason)| omitted(&plan.path, section.heading.as_str(), reason))
        });
        missing.chain(partial).collect()
    }
    /// Content of every section with one of the headings.
    fn written(&self, headings: &Headings, sources: &Sources) -> Vec<Part> {
        let sections = self.plan.sections.iter().filter(|section| headings.matches(&section.heading));
        sections.flat_map(|section| parse(&section.body, sources).parts).collect()
    }
}
/// Slide wording of planning values.
trait Wording {
    /// Text for a slide.
    fn label(&self) -> String;
}
impl Wording for Estimate {
    fn label(&self) -> String {
        match (self.estimated, self.unknown) {
            | (0, 0) => "None".to_string(),
            | (0, unknown) => format!("{unknown} not estimated"),
            | (_, 0) => self.hours.rounded().to_string(),
            | (_, unknown) => format!("{} and {unknown} not estimated", self.hours.rounded()),
        }
    }
}
/// Slide content of a phase.
trait PhaseParts {
    /// Heading, status, outcome and prerequisites.
    fn parts(&self) -> Vec<Part>;
}
impl PhaseParts for Phase {
    fn parts(&self) -> Vec<Part> {
        let facts = once(Fact::new("Status", label(self.status))).chain(fields(&self.body, &["Outcome", "Prerequisites", "Prerequisite"]));
        let heading = Part::Block(Block::Subheading(Run::plain(format!("{} {}", self.id, self.title))));
        once(heading).chain(facts_part(facts.collect())).collect()
    }
}
/// Slide content of a plan.
trait PlanParts {
    /// Hours a phase still takes, to a tenth.
    fn phase_hours(&self, phase: &Phase) -> Option<Hours>;
    /// Phases by urgency, as table rows.
    fn phase_rows(&self) -> Vec<Vec<Vec<Run>>>;
    /// Phases in the order of the plan, when there are several.
    fn steps(&self) -> Vec<Part>;
    /// One child plan of an Epic.
    fn summary_group(&self) -> Group<Part>;
}
impl PlanParts for Plan {
    fn phase_hours(&self, phase: &Phase) -> Option<Hours> {
        phase.remaining.or(phase.budget).or(self.frontmatter.phase_budget).map(Hours::rounded)
    }
    fn phase_rows(&self) -> Vec<Vec<Vec<Run>>> {
        let mut phases: Vec<&Phase> = self.phases.iter().collect();
        phases.sort_by_key(|phase| u8::from(phase.status));
        let rows = phases.into_iter().map(|phase| {
            let hours = self
                .phase_hours(phase)
                .map_or_else(|| "Not estimated".to_string(), |hours| hours.to_string());
            [format!("{} {}", phase.id, phase.title), label(phase.status), hours]
                .map(Run::plain)
                .to_vec()
        });
        rows.collect()
    }
    fn steps(&self) -> Vec<Part> {
        let steps = self.phases.iter().enumerate().map(|(index, phase)| {
            let told = |names: &[&str]| fields(&phase.body, names).into_iter().next().map(|fact| fact.value).unwrap_or_default();
            let hours = self.phase_hours(phase).map(|hours| format!(", {hours} hours")).unwrap_or_default();
            Step {
                detail: told(&["Outcome"]),
                needs: told(&["Prerequisites", "Prerequisite"])
                    .into_iter()
                    .filter(|run| !run.text.trim_end_matches('.').eq_ignore_ascii_case("none"))
                    .collect(),
                number: index.saturating_add(1),
                state: format!("{}{hours}", label(phase.status)),
                title: format!("{} {}", phase.id, phase.title),
            }
        });
        let steps: Vec<Step> = steps.collect();
        (steps.len() > 1).then_some(Part::Block(Block::Steps(steps))).into_iter().collect()
    }
    fn summary_group(&self) -> Group<Part> {
        let source = PlanSource {
            diagrams: &[],
            plan: self,
            portfolio: &Portfolio::default(),
        };
        let (group, _) = source.group();
        let outcome = group.section(Key::Outcome).map(|section| section.parts.clone()).unwrap_or_default();
        let next = self
            .next_phase()
            .map(|phase| Fact::new("Next phase", format!("{} {}", phase.id, phase.title)));
        let facts = [
            Some(Fact::new("Status", self.effective_status.map(label).unwrap_or_default())),
            Some(Fact::new("Remaining hours", self.estimate.label())),
            next,
        ];
        let parts = facts_part(facts.into_iter().flatten().collect()).into_iter().chain(outcome).collect();
        Group {
            sections: Section::new(Key::Summary, "Summary", parts).into_iter().collect(),
            ..group
        }
    }
}
/// `waiting-on-validation` as `Waiting on validation`.
fn label(status: Status) -> String {
    status.to_string().replace('-', " ").capitalized()
}
fn paragraph(runs: Vec<Run>) -> Vec<Part> {
    (!runs.is_empty()).then_some(Part::Block(Block::Paragraph(runs))).into_iter().collect()
}
fn plain(text: &str) -> Run {
    Run {
        text: text.to_string(),
        ..Run::default()
    }
}
fn strong(text: String) -> Run {
    Run {
        style: Style::Strong,
        text,
        ..Run::default()
    }
}
fn table(header: [&str; 3], rows: Vec<Vec<Vec<Run>>>) -> Vec<Part> {
    match rows.is_empty() {
        | true => Vec::new(),
        | false => {
            let header = header.map(Run::plain).to_vec();
            vec![Part::Block(Block::Table { header, rows })]
        }
    }
}

#[cfg(test)]
mod tests;
