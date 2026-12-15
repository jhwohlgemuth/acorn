//! Phase links, parsed phase facts and the grouping of phase headings with their content.
use super::markdown::{text, Node};
use crate::planning::overview::status_label;
use crate::planning::phases::{field, Details};
use crate::script;
use crate::ui::Icon;
use acorn_schema::planning::{Phase, Plan};
use acorn_web::util::constants::planning::PHASE_FIELDS;
use dioxus::prelude::*;

/// One piece of rendered Markdown: a plain top-level node, or a phase heading with the nodes beneath it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Segment {
    /// A node outside any phase section, by index.
    Node(usize),
    /// Phase `link` (an index into the phase links), from its heading at `start` up to `end`, exclusive.
    Phase {
        /// Index into the phase links.
        link: usize,
        /// Index of the phase heading.
        start: usize,
        /// Index after the last node of the section.
        end: usize,
    },
}
/// One parsed fact shown at the top of a phase section.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PhaseFact {
    /// Whether values are paths or identifiers, shown as code chips.
    pub(crate) code: bool,
    /// Icon name.
    pub(crate) icon: &'static str,
    /// Fact label.
    pub(crate) label: &'static str,
    /// Values, one chip or line each.
    pub(crate) values: Vec<String>,
}
/// A phase heading that the phases section links to.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PhaseLink {
    /// Heading anchor without the `plan-anchor-` prefix.
    pub(crate) anchor: String,
    /// Phase identifier.
    pub(crate) id: String,
    /// Status value, for styling.
    pub(crate) status: String,
    /// Status shown to readers.
    pub(crate) status_label: &'static str,
    /// Phase title.
    pub(crate) title: String,
}
/// Parsed facts of `phase`, in reading order: hours, write set, lock, prerequisites, validation, handoff and the
/// other phases its body names. Each value is one chip or line.
pub(crate) fn phase_facts(phase: &Phase) -> Vec<PhaseFact> {
    let details = Details::new(&phase.body);
    let list = |value: Option<String>| {
        value
            .map(|value| {
                value
                    .split(',')
                    .map(str::trim)
                    .filter(|part| !part.is_empty())
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let line = |value: Option<String>| value.into_iter().collect::<Vec<_>>();
    let refs = phase.refs.iter().map(ToString::to_string).collect::<Vec<_>>();
    [
        PhaseFact {
            code: false,
            icon: "chart",
            label: "Budget",
            values: line(phase.budget.map(|hours| format!("{hours} h"))),
        },
        PhaseFact {
            code: false,
            icon: "play",
            label: "Remaining",
            values: line(phase.remaining.map(|hours| format!("{hours} h"))),
        },
        PhaseFact {
            code: true,
            icon: "file",
            label: "Write set",
            values: list(details.write_set),
        },
        PhaseFact {
            code: false,
            icon: "shield",
            label: "Lock",
            values: line(details.lock),
        },
        PhaseFact {
            code: false,
            icon: "link",
            label: "Prerequisites",
            values: line(details.prerequisites),
        },
        PhaseFact {
            code: false,
            icon: "file-check",
            label: "Validation",
            values: line(details.validation),
        },
        PhaseFact {
            code: false,
            icon: "users",
            label: "Handoff",
            values: line(details.handoff),
        },
        PhaseFact {
            code: true,
            icon: "graph",
            label: "Related phases",
            values: refs,
        },
    ]
    .into_iter()
    .filter(|fact| !fact.values.is_empty())
    .collect()
}
/// Phase identifier, title, status and the anchor of its heading in rendered Markdown, in plan order.
pub(crate) fn phase_links(nodes: &[Node], plan: &Plan) -> Vec<PhaseLink> {
    plan.phases
        .iter()
        .filter_map(|phase| {
            let id = phase.id.as_str();
            let anchor = nodes.iter().find_map(|node| match node {
                | Node::Heading(_, anchor, children)
                    if text(children)
                        .trim()
                        .strip_prefix(id)
                        .is_some_and(|rest| !rest.starts_with(|letter: char| letter.is_alphanumeric())) =>
                {
                    Some(anchor.clone())
                }
                | _ => None,
            });
            anchor.map(|anchor| PhaseLink {
                anchor,
                id: id.to_owned(),
                status: phase.status.to_string(),
                status_label: status_label(phase.status),
                title: phase.title.clone(),
            })
        })
        .collect()
}
/// Links to every phase heading, listed at the top of the phases section.
#[component]
pub(super) fn PhaseLinks(links: Vec<PhaseLink>, plan: String) -> Element {
    rsx! {
        nav { class: "plan-detail-phase-links", "aria-label": "Phases",
            ul { class: "plan-detail-phase-chips",
                for link in links {
                    li { key: "{plan}-{link.id}",
                        button { r#type: "button", class: "plan-detail-phase-chip", "data-status": "{link.status}", title: "{link.id} — {link.title} · {link.status_label}", "aria-label": "Jump to phase {link.id}: {link.title}, {link.status_label}",
                            onclick: { let id = format!("plan-anchor-{}", link.anchor); move |_| script::focus_element(&id) },
                            span { class: "plan-detail-phase-state", "aria-hidden": "true",
                                if let Some(icon) = status_icon(&link.status) { Icon { name: icon } }
                            }
                            span { class: "plan-detail-phase-id", "{link.id}" }
                        }
                    }
                }
            }
        }
    }
}
/// Top-level node index after which the phase links go, and the anchor "Jump to phases" focuses: the heading that
/// introduces the first phase heading, or the first phase heading itself when no shallower heading precedes it.
pub(crate) fn phases_section(nodes: &[Node], links: &[PhaseLink]) -> Option<(usize, String)> {
    let first = links.first().and_then(|link| {
        nodes
            .iter()
            .position(|node| matches!(node, Node::Heading(_, anchor, _) if *anchor == link.anchor))
    });
    let level = first.and_then(|index| match nodes.get(index) {
        | Some(Node::Heading(level, _, _)) => Some(*level),
        | _ => None,
    });
    let parent = first.zip(level).and_then(|(index, level)| {
        nodes.iter().take(index).enumerate().rev().find_map(|(position, node)| match node {
            | Node::Heading(depth, anchor, _) if *depth < level => Some((position, anchor.clone())),
            | _ => None,
        })
    });
    let own = first.and_then(|index| match nodes.get(index) {
        | Some(Node::Heading(_, anchor, _)) => Some((index.saturating_sub(1), anchor.clone())),
        | _ => None,
    });
    parent.or(own)
}
/// Phase body nodes without the `Key: value` field lines that [`phase_facts`] already shows.
pub(crate) fn prose(nodes: &[Node]) -> Vec<Node> {
    let known = |children: &[Node]| field(&text(children)).is_some_and(|(key, _)| PHASE_FIELDS.contains(&key.as_str()));
    nodes
        .iter()
        .filter_map(|node| match node {
            | Node::List(start, items) => {
                let kept = items
                    .iter()
                    .filter(|item| !matches!(item, Node::Item(children) if known(children)))
                    .cloned()
                    .collect::<Vec<_>>();
                (!kept.is_empty()).then_some(Node::List(*start, kept))
            }
            | Node::Paragraph(children) if known(children) => None,
            | other => Some(other.clone()),
        })
        .collect()
}
/// Top-level Markdown nodes in order, with each phase heading and the nodes under it (up to the next heading at its
/// level or above) gathered into one phase section.
pub(crate) fn segments(nodes: &[Node], links: &[PhaseLink]) -> Vec<Segment> {
    let level_of = |index: usize| match nodes.get(index) {
        | Some(Node::Heading(level, _, _)) => Some(*level),
        | _ => None,
    };
    let phase_at = |index: usize| match nodes.get(index) {
        | Some(Node::Heading(_, anchor, _)) => links.iter().position(|link| link.anchor == *anchor),
        | _ => None,
    };
    let starts = (0..nodes.len())
        .filter_map(|index| phase_at(index).map(|link| (index, link)))
        .collect::<Vec<_>>();
    let ends = starts
        .iter()
        .map(|(start, _)| {
            let level = level_of(*start).unwrap_or(1);
            (start.saturating_add(1)..nodes.len())
                .find(|index| level_of(*index).is_some_and(|depth| depth <= level))
                .unwrap_or(nodes.len())
        })
        .collect::<Vec<_>>();
    let owner = |index: usize| starts.iter().zip(&ends).position(|((start, _), end)| (*start..*end).contains(&index));
    (0..nodes.len())
        .filter_map(|index| match owner(index) {
            | Some(position) => starts
                .get(position)
                .zip(ends.get(position))
                .filter(|((start, _), _)| *start == index)
                .map(|((start, link), end)| Segment::Phase {
                    link: *link,
                    start: *start,
                    end: *end,
                }),
            | None => Some(Segment::Node(index)),
        })
        .collect()
}
/// Icon marking a phase status beside its colour, so status does not rest on colour alone; planned phases draw a ring.
pub(crate) fn status_icon(status: &str) -> Option<&'static str> {
    match status {
        | "blocked" => Some("alert"),
        | "in-progress" => Some("play"),
        | "ready" => Some("check"),
        | "waiting-on-validation" => Some("pause"),
        | _ => None,
    }
}
