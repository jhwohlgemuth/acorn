//! Deterministic display of checked assistant replies: grounding labels, finding cards and explanation-only proposal cards.
//!
//! Text that the model wrote is [`Untrusted`]: it is shown through `terminal()` and never parsed as markup other than Markdown. Finding cards are drawn from the browser's own
//! copy of the diagnostics it sent, never from reply text.
use super::capability::{Action, Refusal, RefusalReason};
use super::SharedSource;
use acorn_analysis::CheckDiagnostic;
use acorn_core::Untrusted;
use acorn_web::util::constants::assistant::{
    ACTION_LIMIT, ANSWER_STARTS, CARD_LIMIT, EDIT_LIMIT, EDIT_TEXT, REFERENCE_LIMIT, REPLY_KEYS, REPLY_LIMIT, SUMMARY_LIMIT,
};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

enum Card {
    Finding(FindingView),
    Proposal(ProposalView),
}
/// What a reply is based on.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) enum Grounding {
    /// Anything but the numbered findings.
    #[default]
    General,
    /// About the findings that were sent; at least one reference.
    Diagnostic,
    /// A request Oakley does not handle.
    Unsupported,
}
/// The answer of an agent or endpoint that ACORN Desktop asked directly, written by the model itself.
#[derive(Debug, Default)]
struct AgentAnswer {
    actions: Vec<Action>,
    grounding: Grounding,
    refused: Vec<Refusal>,
    text: Option<Untrusted>,
}
/// One proposed text replacement.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct EditView {
    /// Text that must occur in the source.
    pub expected: String,
    /// Proposed replacement.
    pub replacement: String,
}
/// A diagnostic the browser sent, with its index in the request.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct FindingView {
    /// The browser's own copy.
    pub diagnostic: CheckDiagnostic,
    /// Index in `source.validation.diagnostics`.
    pub index: usize,
}
/// A proposal card; it can never dispatch an effect.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct ProposalView {
    /// Whether it was made against the exact source that was sent, in a format that allows fixes.
    pub current: bool,
    /// The finding it addresses.
    pub finding: Option<FindingView>,
    /// Proposed replacements.
    pub edits: Vec<EditView>,
    /// Fingerprint of the source it was made against.
    pub fingerprint: String,
    /// Reply-unique identifier.
    pub id: String,
    /// Name of the source that was sent.
    pub label: String,
    /// What the change is for.
    pub summary: Untrusted,
}
/// A checked reply, ready to render.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub(crate) struct ReplyView {
    /// Actions to run before Oakley can finish its answer.
    pub actions: Vec<Action>,
    /// Finding cards, in reply order.
    pub findings: Vec<FindingView>,
    /// Grounding label.
    pub grounding: Grounding,
    /// Proposal cards, in reply order.
    pub proposals: Vec<ProposalView>,
    /// Referenced findings, in reply order.
    pub references: Vec<FindingView>,
    /// Actions that Oakley asked for but that cannot run.
    pub refused: Vec<Refusal>,
    /// Answer in Markdown.
    pub text: Untrusted,
}
impl AgentAnswer {
    /// The answer that `text` holds as JSON, with or without other text or a code fence around it.
    fn parse(text: &str) -> Option<Self> {
        let is_said = |text: &Untrusted| text.satisfies(|text| !text.is_empty());
        let trimmed = text.trim();
        let fenced = trimmed.strip_prefix("```json").or_else(|| trimmed.strip_prefix("```"));
        let bare = fenced.and_then(|rest| rest.strip_suffix("```")).unwrap_or(trimmed);
        let whole = serde_json::from_str::<Value>(bare).ok().filter(Value::is_object);
        let parsed = whole.or_else(|| embedded_answer(text)).map(|value| Self::from(&value));
        parsed.filter(|given| given.text.as_ref().is_some_and(is_said) || !given.actions.is_empty() || !given.refused.is_empty())
    }
}
impl From<&Value> for AgentAnswer {
    /// Reads what is usable, so one malformed action does not cost the answer and the others.
    fn from(value: &Value) -> Self {
        let requested = value.get("actions").and_then(Value::as_array);
        let (actions, refused) = requested
            .into_iter()
            .flatten()
            .fold((Vec::new(), Vec::new()), |(mut usable, mut rest), item| {
                let name = item.get("name").and_then(Value::as_str).filter(|given| !given.is_empty());
                let input = item.get("input").and_then(Value::as_object);
                match (name, input) {
                    | (Some(name), Some(_)) if usable.len() == ACTION_LIMIT => rest.push(Refusal::new(name, RefusalReason::TooMany)),
                    | (Some(name), Some(input)) => {
                        let (input, name) = (input.clone(), name.to_owned());
                        usable.push(Action { input, name });
                    }
                    | (name, _) => rest.push(Refusal::new(name.unwrap_or("unnamed"), RefusalReason::Malformed)),
                }
                (usable, rest)
            });
        Self {
            actions,
            grounding: Grounding::parse(value.get("grounding")).unwrap_or_default(),
            refused: refused.into_iter().take(ACTION_LIMIT).collect(),
            text: value.get("text").and_then(Value::as_str).map(Untrusted::new),
        }
    }
}
impl Card {
    fn parse(value: &Value, source: Option<&SharedSource>, finding: &dyn Fn(Option<&Value>) -> Option<FindingView>) -> Option<Self> {
        let object = value.as_object();
        let kind = object.and_then(|object| object.get("kind")).and_then(Value::as_str);
        match (kind, object) {
            | (Some("finding"), Some(object)) if only(object, &["kind", "diagnostic"], &["kind", "diagnostic"]) => {
                finding(object.get("diagnostic")).map(Self::Finding)
            }
            | (Some("proposal"), Some(object)) => Self::proposal(object, source, finding),
            | _ => None,
        }
    }
    fn proposal(object: &Map<String, Value>, source: Option<&SharedSource>, finding: &dyn Fn(Option<&Value>) -> Option<FindingView>) -> Option<Self> {
        let keys = only(
            object,
            &["kind", "id", "summary", "fingerprint", "diagnostic", "edits"],
            &["kind", "id", "summary", "fingerprint", "edits"],
        );
        let text = |name: &str| object.get(name).and_then(Value::as_str);
        let id = text("id").filter(|id| within(id, 1, 64) && id.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'));
        let summary = text("summary").filter(|summary| within(summary, 1, SUMMARY_LIMIT));
        let fingerprint = text("fingerprint").filter(|value| {
            value.len() == 71
                && value.starts_with("sha256:")
                && value.bytes().skip(7).all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        });
        let linked = object.get("diagnostic").map(|value| finding(Some(value)));
        let edits = object
            .get("edits")
            .and_then(Value::as_array)
            .filter(|edits| (1..=EDIT_LIMIT).contains(&edits.len()))
            .and_then(|edits| {
                edits
                    .iter()
                    .map(|edit| {
                        let edit = edit
                            .as_object()
                            .filter(|edit| only(edit, &["expected", "replacement"], &["expected", "replacement"]));
                        let field = |name: &str, min: usize| {
                            edit.and_then(|edit| edit.get(name))
                                .and_then(Value::as_str)
                                .filter(|value| within(value, min, EDIT_TEXT))
                                .map(str::to_owned)
                        };
                        field("expected", 1)
                            .zip(field("replacement", 0))
                            .map(|(expected, replacement)| EditView { expected, replacement })
                    })
                    .collect::<Option<Vec<_>>>()
            });
        let fits = |source: &SharedSource| {
            edits
                .as_ref()
                .and_then(|edits| apply_edits(&source.content, edits))
                .is_some_and(|applied| applied != source.content)
        };
        let current = source.is_some_and(|source| Some(source.fingerprint.as_str()) == fingerprint && source.format != "other" && fits(source));
        let linked_ok = linked.as_ref().is_none_or(Option::is_some);
        match (keys && linked_ok, fingerprint, id, summary, edits) {
            | (true, Some(fingerprint), Some(id), Some(summary), Some(edits)) => {
                let view = ProposalView {
                    current,
                    finding: linked.flatten(),
                    edits,
                    fingerprint: fingerprint.to_owned(),
                    id: id.to_owned(),
                    label: source.map(|source| source.label.clone()).unwrap_or_default(),
                    summary: Untrusted::new(summary),
                };
                Some(Self::Proposal(view))
            }
            | _ => None,
        }
    }
    fn proposal_id(&self) -> Option<&str> {
        match self {
            | Self::Proposal(view) => Some(view.id.as_str()),
            | Self::Finding(_) => None,
        }
    }
}
impl Grounding {
    fn parse(value: Option<&Value>) -> Option<Self> {
        match value.and_then(Value::as_str) {
            | Some("diagnostic") => Some(Self::Diagnostic),
            | Some("general") => Some(Self::General),
            | Some("unsupported") => Some(Self::Unsupported),
            | _ => None,
        }
    }
}
impl ProposalView {
    /// Names the proposal in the decisions about the conversation, where `turn` is the place of its message.
    pub(crate) fn key(&self, turn: usize) -> String {
        format!("{turn}:{}", self.id)
    }
    /// Names the proposal and its message for accessible labels, as in `change fix-1 in message 3`, so repeated proposals stay distinct.
    pub(crate) fn subject(&self, turn: usize) -> String {
        format!("change {} in message {}", self.id, turn.saturating_add(1))
    }
}
impl ReplyView {
    /// Whether Oakley asked for actions, also when none of them can run.
    pub(crate) fn wants_actions(&self) -> bool {
        !(self.actions.is_empty() && self.refused.is_empty())
    }
    /// Checks a `200` reply body against what was sent; any unknown, oversized or out-of-range field rejects the whole reply.
    pub(crate) fn from_body(body: &Value, source: Option<&SharedSource>) -> Result<Self, String> {
        let sent = source
            .and_then(|source| source.validation.as_ref())
            .map(|validation| validation.diagnostics.as_slice())
            .unwrap_or_default();
        let finding = |value: Option<&Value>| {
            let index = value.and_then(Value::as_u64).and_then(|index| usize::try_from(index).ok());
            index.and_then(|index| {
                sent.get(index).map(|diagnostic| FindingView {
                    diagnostic: diagnostic.clone(),
                    index,
                })
            })
        };
        let allowed: Vec<&str> = REPLY_KEYS.into_iter().chain(["actions", "refused"]).collect();
        let object = body.as_object().filter(|fields| only(fields, &allowed, &REPLY_KEYS));
        let requested = object.and_then(|fields| fields.get("actions"));
        let actions = requested.map_or_else(
            || Some(Vec::new()),
            |value| {
                let parsed = serde_json::from_value::<Vec<Action>>(value.clone()).ok();
                parsed.filter(|listed| (1..=ACTION_LIMIT).contains(&listed.len()))
            },
        );
        let refused = object.and_then(|fields| fields.get("refused")).map_or_else(
            || Some(Vec::new()),
            |value| {
                let parsed = serde_json::from_value::<Vec<Refusal>>(value.clone()).ok();
                parsed.filter(|listed| (1..=ACTION_LIMIT).contains(&listed.len()) && listed.iter().all(Refusal::is_named))
            },
        );
        let has_requests = [actions.as_ref().map(Vec::len), refused.as_ref().map(Vec::len)]
            .into_iter()
            .flatten()
            .any(|count| count > 0);
        let least = usize::from(!has_requests);
        let text = object
            .and_then(|object| object.get("text"))
            .and_then(Value::as_str)
            .filter(|text| within(text, least, REPLY_LIMIT));
        let grounding = Grounding::parse(object.and_then(|object| object.get("grounding")));
        let list = |name: &str, limit: usize| {
            object
                .and_then(|object| object.get(name))
                .and_then(Value::as_array)
                .filter(|items| items.len() <= limit)
        };
        let references = list("references", REFERENCE_LIMIT).and_then(|items| {
            items
                .iter()
                .map(|item| {
                    item.as_object()
                        .filter(|item| only(item, &["diagnostic"], &["diagnostic"]))
                        .and_then(|item| finding(item.get("diagnostic")))
                })
                .collect::<Option<Vec<_>>>()
        });
        let cards =
            list("cards", CARD_LIMIT).and_then(|items| items.iter().map(|card| Card::parse(card, source, &finding)).collect::<Option<Vec<_>>>());
        let ids = cards.iter().flatten().filter_map(Card::proposal_id).collect::<Vec<_>>();
        let unique = ids
            .iter()
            .enumerate()
            .all(|(index, id)| !ids.iter().skip(index.saturating_add(1)).any(|other| other == id));
        match (text, grounding, references, cards, actions.zip(refused)) {
            | (Some(text), Some(grounding), Some(references), Some(cards), Some((actions, refused)))
                if unique && (grounding != Grounding::Diagnostic || !references.is_empty()) =>
            {
                let (findings, proposals) = cards.into_iter().fold((Vec::new(), Vec::new()), |(mut findings, mut proposals), card| {
                    match card {
                        | Card::Finding(view) => findings.push(view),
                        | Card::Proposal(view) => proposals.push(view),
                    }
                    (findings, proposals)
                });
                Ok(Self {
                    actions,
                    findings,
                    grounding,
                    proposals,
                    references,
                    refused,
                    text: Untrusted::new(text),
                })
            }
            | _ => Err("Oakley's reply did not match what was sent, so it was discarded.".into()),
        }
    }
    /// The answer in `reply` from an agent or endpoint that ACORN Desktop asked directly. A reply in another form is the answer itself.
    pub(crate) fn from_agent(reply: Untrusted) -> Self {
        let parsed = reply.clone().verify(|text| AgentAnswer::parse(&text).ok_or(()));
        let AgentAnswer {
            actions,
            grounding,
            refused,
            text,
        } = parsed.unwrap_or_else(|()| AgentAnswer {
            text: Some(reply.map(|text| text.trim().to_owned())),
            ..AgentAnswer::default()
        });
        Self {
            actions,
            findings: Vec::new(),
            grounding,
            proposals: Vec::new(),
            references: Vec::new(),
            refused,
            text: text
                .unwrap_or_else(|| Untrusted::new(""))
                .map(|text| text.chars().take(REPLY_LIMIT).collect()),
        }
    }
    /// The visible grounding label.
    pub(crate) fn label(&self) -> String {
        let numbers = self
            .references
            .iter()
            .map(|reference| reference.index.saturating_add(1).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        match self.grounding {
            | Grounding::Diagnostic if self.references.is_empty() => "Based on validation findings".into(),
            | Grounding::Diagnostic => format!("Based on finding {numbers} of the shared file"),
            | Grounding::General => "Not based on validation findings".into(),
            | Grounding::Unsupported => "Oakley does not handle this request".into(),
        }
    }
}
/// Applies edits in order; each `expected` must occur exactly once in the text at that point.
pub(crate) fn apply_edits(content: &str, edits: &[EditView]) -> Option<String> {
    edits.iter().try_fold(content.to_owned(), |text, edit| {
        (text.matches(edit.expected.as_str()).count() == 1).then(|| text.replacen(edit.expected.as_str(), &edit.replacement, 1))
    })
}
/// The JSON answer inside other text: an object with actions, or with the text and grounding that every answer has.
fn embedded_answer(text: &str) -> Option<Value> {
    let is_answer = |value: &Value| {
        let is_text = |name: &str| value.get(name).is_some_and(Value::is_string);
        value.get("actions").is_some_and(Value::is_array) || (is_text("text") && is_text("grounding"))
    };
    let end = text.rfind('}');
    let starts = text.match_indices('{').take(ANSWER_STARTS).map(|(start, _)| start);
    starts
        .filter_map(|start| end.and_then(|end| text.get(start..=end)))
        .filter_map(|object| serde_json::from_str::<Value>(object).ok())
        .find(is_answer)
}
#[component]
fn FindingCard(finding: FindingView) -> Element {
    let number = finding.index.saturating_add(1);
    let diagnostic = finding.diagnostic;
    rsx! {
        article { class: "oakley-card oakley-finding", "data-severity": "{diagnostic.severity}", "aria-label": "Finding {number}, {diagnostic.severity}",
            p { strong { "Finding {number}" } span { class: "oakley-card-meta", " · {diagnostic.severity} · {diagnostic.category}" } }
            if let Some(path) = diagnostic.path.as_ref() { p { code { "{path}" } } }
            p { "{diagnostic.message}" }
        }
    }
}
fn only(object: &Map<String, Value>, allowed: &[&str], required: &[&str]) -> bool {
    object.keys().all(|key| allowed.contains(&key.as_str())) && required.iter().all(|key| object.contains_key(*key))
}
/// Renders a checked reply's grounding label and cards. All text is interpolated, never parsed as markup.
#[component]
pub(crate) fn ReplyCards(
    view: ReplyView,
    turn: usize,
    decisions: Vec<(String, bool)>,
    on_accept: EventHandler<(String, ProposalView)>,
    on_decline: EventHandler<String>,
) -> Element {
    let label = view.label();
    let grounding = match view.grounding {
        | Grounding::Diagnostic => "diagnostic",
        | Grounding::General => "general",
        | Grounding::Unsupported => "unsupported",
    };
    rsx! {
        p { class: "oakley-grounding", "data-grounding": grounding, "{label}" }
        for finding in view.findings.iter() {
            FindingCard { finding: finding.clone() }
        }
        for proposal in view.proposals.iter() {
            article { class: "oakley-card oakley-proposal", "aria-label": format!("Proposed {}", proposal.subject(turn)),
                p { strong { "Proposed change" } }
                p { "{proposal.summary.terminal()}" }
                if let Some(finding) = proposal.finding.as_ref() { p { class: "oakley-card-meta", "For finding {finding.index + 1}: {finding.diagnostic.message}" } }
                for edit in proposal.edits.iter() {
                    div { class: "oakley-edit",
                        span { class: "oakley-card-meta", "Replace" }
                        pre { del { "{edit.expected}" } }
                        span { class: "oakley-card-meta", "With" }
                        pre { ins { "{edit.replacement}" } }
                    }
                }
                {
                    let key = proposal.key(turn);
                    let decision = decisions.iter().find(|(decided, _)| *decided == key).map(|(_, accepted)| *accepted);
                    let accepted = proposal.clone();
                    let declined = key.clone();
                    let subject = proposal.subject(turn);
                    rsx! {
                        match (proposal.current, decision) {
                            (false, _) => rsx! { p { class: "oakley-card-meta", "Explanation only: this proposal does not apply to the shared file as it is now." } },
                            (true, Some(true)) => rsx! { p { class: "oakley-card-meta", role: "status", "Accepted as an unsaved change." } },
                            (true, Some(false)) => rsx! { p { class: "oakley-card-meta", role: "status", "Declined. Nothing changed." } },
                            (true, None) => rsx! {
                                p { class: "oakley-card-meta", "Applies cleanly to the shared file. Nothing changes unless you accept it, and accepting changes only a draft." }
                                div { class: "oakley-chat-actions",
                                    button { r#type: "button", class: "primary", "aria-label": "Accept proposed {subject}", onclick: move |_| on_accept.call((key.clone(), accepted.clone())), "Accept" }
                                    button { r#type: "button", "aria-label": "Decline proposed {subject}", onclick: move |_| on_decline.call(declined.clone()), "Decline" }
                                }
                            },
                        }
                    }
                }
            }
        }
    }
}
fn within(value: &str, min: usize, max: usize) -> bool {
    (min..=max).contains(&value.chars().count())
}
