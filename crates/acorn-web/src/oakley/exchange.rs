//! One question to Oakley: messages to the model and the actions it asks for, one after the other, until it answers.
use super::notice::Occasion;
use super::{available, keep_running, OakleyState, Reaction};
use crate::assistant::capability::{clipped, edit, offers, Action, Card, Offer, Step, Workbench};
use crate::assistant::display::ReplyView;
use crate::assistant::{chat_body, recent_turns, transport_error, ChatOutcome, Service, SharedSource};
use crate::script;
use acorn_core::Untrusted;
use acorn_schema::agent::CapabilityName;
use acorn_web::session::SuppliedFile;
use acorn_web::util::constants::assistant::CONTEXT_LIMIT;
use acorn_web::util::constants::oakley::{
    AGENT_LIMIT, AGENT_REQUEST_LIMIT, AGENT_STEPS_LIMIT, CANCELLED, CHECK_QUESTION, NOT_CHECKED, NO_MISTAKES, REASON_LIMIT, ROUND_LIMIT,
    SHARED_WORDS, SLOT_MS, SPEAKING_MS, STEPS_LIMIT, STEP_LIMIT,
};
use alloc::collections::{BTreeSet, VecDeque};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// One entry of the conversation.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Entry {
    /// What Oakley said before it ran actions.
    Aside(Untrusted),
    /// The request to check the last answer.
    Check,
    /// An answer, with what a directly asked agent says about its origin.
    Oakley {
        /// Whether Oakley had to answer because it could ask for no more actions.
        is_cut: bool,
        provenance: Option<Value>,
        view: ReplyView,
    },
    /// An action that ran.
    Step {
        card: Option<Card>,
        output: String,
        ok: bool,
        summary: String,
    },
    /// A message from the person.
    User(String),
}
/// Why there is no reply.
enum Failure {
    /// The session is over.
    Expired,
    /// The service takes no more requests for this many seconds.
    Limited(u64),
    /// The service now uses another provider or model.
    ServiceChanged,
    /// The reply said why, or could not be used.
    Told(String),
    /// The message did not arrive.
    Unsent(String),
}
/// What Oakley read for its last answer, so that it can check the answer against it.
///
/// The results can hold loaded content, so they stay in memory and in this window.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Evidence {
    /// What the person had allowed. The results go to nobody else.
    allowed: String,
    /// Paths that were loaded. A result can hold content of any of them.
    files: BTreeSet<String>,
    steps: Vec<Step>,
}
/// A question on its way to an answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Exchange {
    /// Whether the person allowed the next action.
    approved: bool,
    conversation: u64,
    /// Earlier messages and answers.
    history: Vec<Value>,
    /// Whether Oakley checks its last answer, for which it may not ask for actions.
    pub(super) is_check: bool,
    message: String,
    /// Names of the actions that the model could choose from.
    offered: BTreeSet<CapabilityName>,
    /// Actions that still have to run.
    queue: VecDeque<Action>,
    rounds: usize,
    run: u64,
    steps: Vec<Step>,
}
/// An action that waits for the person.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Question {
    exchange: Exchange,
    /// Tells it from every other question, so an answer given elsewhere counts for this one only.
    pub(super) id: String,
    /// What to ask.
    pub(super) text: String,
}
impl Entry {
    /// Whether `reply` checks the last answer in `entries`: it says that it found no mistakes, or it repeats a part of the answer.
    ///
    /// A small model may only say that it is checking. That must not stand as a check.
    pub(super) fn is_checked_by(entries: &[Self], reply: &Untrusted) -> bool {
        let answer = entries.iter().rev().find_map(|entry| match entry {
            | Self::Oakley { view, .. } => Some(&view.text),
            | _ => None,
        });
        let checks = |reply: &String| {
            let is_about = |answer: &String| shares_statement(reply, answer);
            shares_run(&words(reply), &words(NO_MISTAKES), usize::MAX) || answer.is_some_and(|answer| answer.satisfies(is_about))
        };
        reply.satisfies(checks)
    }
    /// What the action did, for a question that goes on where this one stopped.
    fn done(&self) -> Option<String> {
        match self {
            | Self::Step { ok: true, summary, .. } => Some(format!("- {summary}: done")),
            | Self::Step { output, summary, .. } => Some(format!("- {summary}: failed. {}", clipped(output, REASON_LIMIT))),
            | Self::Aside(_) | Self::Check | Self::Oakley { .. } | Self::User(_) => None,
        }
    }
    /// The conversation as earlier turns for the model.
    ///
    /// Actions are part of it only where Oakley stopped before it finished, so that it can go on without doing them again.
    /// Their results stay out: they can hold content that is no longer shared.
    pub(super) fn turns(entries: &[Self]) -> Vec<Value> {
        let record = |done: &[String]| {
            let note = "[Note from the workspace: I stopped before I finished. These actions already ran, so do not run them again.]";
            (!done.is_empty()).then(|| format!("{note}\n{}", done.join("\n")))
        };
        let oakley = |text: String| json!({"role": "Oakley", "text": text});
        let user = |text: &str| json!({"role": "user", "text": text});
        let (turns, done) = entries.iter().fold((Vec::new(), Vec::new()), |(mut turns, mut done), entry| {
            match entry {
                | Self::Aside(_) | Self::Step { .. } => done.extend(entry.done()),
                | Self::Check => turns.push(user(CHECK_QUESTION)),
                | Self::Oakley { is_cut, view, .. } => {
                    let said = json!(view.text).as_str().unwrap_or_default().to_owned();
                    let before = record(&done).filter(|_| *is_cut);
                    turns.push(oakley(before.map_or_else(|| said.clone(), |before| format!("{before}\n\n{said}"))));
                    done.clear();
                }
                | Self::User(text) => {
                    turns.extend(record(&done).map(oakley));
                    turns.push(user(text));
                    done.clear();
                }
            }
            (turns, done)
        });
        turns.into_iter().chain(record(&done).map(oakley)).collect()
    }
}
impl Evidence {
    /// Whether the results may still be sent: the person allows the same as before, and removed none of the files.
    pub(super) fn is_current(&self, allowed: &str, files: &[SuppliedFile]) -> bool {
        let loaded = files.iter().map(|file| file.path.as_str()).collect::<BTreeSet<_>>();
        self.allowed == allowed && self.files.iter().all(|path| loaded.contains(path.as_str()))
    }
    /// What `exchange` read while the person had `allowed` sharing, or nothing after a check, which is not checked again.
    pub(super) fn of(exchange: Exchange, allowed: Option<String>, files: &[SuppliedFile]) -> Option<Self> {
        let Exchange { is_check, steps, .. } = exchange;
        allowed.filter(|_| !is_check).map(|allowed| Self {
            allowed,
            files: files.iter().map(|file| file.path.clone()).collect(),
            steps,
        })
    }
}
impl OakleyState {
    /// Run the next action of `exchange`, or put its question to the person and wait.
    async fn act(self, bench: Workbench, exchange: Exchange) -> Option<Exchange> {
        let Self {
            conversation,
            mut news,
            mut pending,
            mut running,
            mut turns,
            ..
        } = self;
        let mut next = exchange;
        match next.queue.pop_front() {
            | Some(action) if next.steps.len() < STEP_LIMIT => {
                let prepared = if action.capability().is_some_and(|name| next.offered.contains(&name)) {
                    action.prepare()
                } else {
                    Err(format!("The action {} is not available.", action.name))
                };
                let question = prepared.as_ref().ok().and_then(|ready| ready.question(&bench));
                match question.filter(|_| !next.approved) {
                    | Some(text) => {
                        next.queue.push_front(action);
                        // Every answer adds a step, so no two questions of a run have the same number of them.
                        let id = format!("{}:{}", next.run, next.steps.len());
                        pending.set(Some(Question { exchange: next, id, text }));
                        news.set(!self.is_seen());
                        self.notify(Occasion::Question);
                        None
                    }
                    | None => {
                        let summary = prepared.as_ref().map_or_else(|_| format!("Use {}", action.name), |ready| ready.summary());
                        running.set(Some(summary.clone()));
                        let result = match prepared {
                            | Ok(ready) => ready.run(bench).await,
                            | Err(why) => Err(why),
                        };
                        if self.is_current(&next) {
                            running.set(None);
                        }
                        let step = Step::of(action, &result);
                        let entry = Entry::Step {
                            card: result.ok().and_then(|outcome| outcome.card),
                            ok: step.ok,
                            output: step.output.clone(),
                            summary,
                        };
                        // An action that was running when the person cancelled still did its work, so the chat shows it.
                        if *conversation.peek() == next.conversation {
                            turns.write().push(entry);
                        }
                        next.approved = false;
                        next.steps.push(step);
                        Some(next)
                    }
                }
            }
            | _ => {
                next.queue.clear();
                Some(next)
            }
        }
    }
    /// Go on with the action that waited, or without it. An answer to another question than `id` changes nothing.
    pub(super) fn answer(self, bench: Workbench, id: &str, is_allowed: bool) {
        let Self { mut pending, mut turns, .. } = self;
        let is_asked = pending.peek().as_ref().is_some_and(|question| question.id == id);
        if let Some(Question { exchange, .. }) = is_asked.then(|| pending.take()).flatten() {
            let mut next = exchange;
            if is_allowed {
                next.approved = true;
            } else if let Some(action) = next.queue.pop_front() {
                let summary = action.prepare().map_or_else(|_| action.name.clone(), |ready| ready.summary());
                let step = Step::of(action, &Err("The person declined this action. Do not ask for it again.".into()));
                turns.write().push(Entry::Step {
                    card: None,
                    ok: false,
                    output: "You declined this.".into(),
                    summary,
                });
                next.steps.push(step);
                // Later actions may have counted on this one.
                next.queue.clear();
            }
            keep_running(self.carry_on(bench, next));
        }
    }
    /// Send `exchange` to the model, then queue the actions it asks for or show its answer.
    async fn ask(self, bench: Workbench, exchange: Exchange) -> Option<Exchange> {
        let Self {
            asking,
            mut browser_consent,
            mut error,
            mut evidence,
            mut message,
            mut running,
            mut service,
            transport,
            mut turns,
            ..
        } = self;
        let shares = self.view(available()).shares;
        let is_needle = *transport.peek() == "needle";
        let is_cut = !exchange.is_check && (exchange.rounds >= ROUND_LIMIT || exchange.steps.len() >= STEP_LIMIT);
        let is_last = is_cut || exchange.is_check;
        let offers = if is_last || is_needle { Vec::new() } else { offers(shares).await };
        // A cancelled request keeps its place until it has ended, and there is only one.
        while *asking.peek() && self.is_current(&exchange) {
            script::wait(SLOT_MS).await.unwrap_or_default();
        }
        let view = self.view(available());
        let allowed = view.shares.then(|| view.asked());
        let connected = service.peek().clone().filter(|_| view.is_service);
        let reply = match connected {
            | _ if !self.is_current(&exchange) => Err(Failure::Told(CANCELLED.into())),
            | _ if !view.confirmed => Err(Failure::Told("Oakley no longer has your permission to receive messages.".into())),
            | service => self.request(&bench, service.as_ref(), &exchange, &offers).await,
        };
        match reply {
            | _ if !self.is_current(&exchange) => None,
            | Ok((view, _)) if view.wants_actions() && !is_last => {
                if !is_blank(&view.text) {
                    turns.write().push(Entry::Aside(view.text));
                }
                // The model hears why these cannot run, so that it can try another way.
                let refused = view.refused.iter().map(Step::from).collect::<Vec<_>>();
                turns.write().extend(refused.iter().map(|step| Entry::Step {
                    card: None,
                    ok: false,
                    output: step.output.clone(),
                    summary: format!("Use {}", step.name),
                }));
                Some(Exchange {
                    offered: offers.into_iter().map(|offer| offer.name).collect(),
                    queue: view.actions.into(),
                    rounds: exchange.rounds.saturating_add(1),
                    steps: exchange.steps.into_iter().chain(refused).take(STEP_LIMIT).collect(),
                    ..exchange
                })
            }
            | Ok((view, _)) if is_blank(&view.text) => {
                self.withdraw_check();
                self.settle();
                let advice = if exchange.is_check { "Try again." } else { "Ask it to go on." };
                error.set(format!("Oakley stopped before it finished. {advice}"));
                self.notify(Occasion::Problem);
                None
            }
            | Ok((view, _)) if exchange.is_check && !Entry::is_checked_by(&turns.peek(), &view.text) => {
                self.withdraw_check();
                self.settle();
                error.set(NOT_CHECKED.into());
                self.notify(Occasion::Problem);
                None
            }
            | Ok((view, provenance)) => {
                turns.write().push(Entry::Oakley { is_cut, provenance, view });
                evidence.set(Evidence::of(exchange, allowed, &bench.workspace.peek().files));
                self.settle();
                self.announce();
                self.notify(Occasion::Answer);
                None
            }
            | Err(Failure::Limited(seconds)) if exchange.rounds > 0 => {
                // Actions already ran for this question, so it goes on once the service takes requests again.
                running.set(Some(format!("Waiting {seconds} seconds for the assistant service")));
                script::wait(u32::try_from(seconds.saturating_mul(1_000)).unwrap_or(u32::MAX))
                    .await
                    .unwrap_or_default();
                if self.is_current(&exchange) {
                    running.set(None);
                }
                Some(exchange)
            }
            | Err(failure) => {
                self.withdraw_check();
                self.settle();
                match failure {
                    | Failure::Expired => {
                        service.set(None);
                        browser_consent.set(None);
                        error.set("The session expired. Connect again in Settings.".into());
                    }
                    | Failure::Limited(seconds) => error.set(format!("Too many messages. Try again in {seconds} seconds.")),
                    | Failure::ServiceChanged => {
                        browser_consent.set(None);
                        evidence.set(None);
                        error.set("The service changed its provider or model, so the reply was discarded. Review and allow again.".into());
                    }
                    | Failure::Told(why) => error.set(why),
                    | Failure::Unsent(why) => {
                        // Nothing was answered or done yet, so the message can go back to where it was written.
                        if exchange.rounds == 0 && !exchange.is_check {
                            turns.write().pop();
                            message.set(exchange.message);
                        }
                        error.set(why);
                    }
                }
                self.notify(Occasion::Problem);
                None
            }
        }
    }
    /// Ask an installed agent, an endpoint or the route preview of ACORN Desktop.
    async fn ask_agent(self, bench: &Workbench, exchange: &Exchange, offers: &[Offer]) -> Result<(ReplyView, Option<Value>), Failure> {
        let is_needle = *self.transport.peek() == "needle";
        let view = self.view(true);
        let steps = Step::fitted(&exchange.steps, AGENT_STEPS_LIMIT);
        let packed = |scene: &str| json!({"context": scene, "capabilities": offers, "steps": steps}).to_string();
        let room = AGENT_LIMIT.saturating_sub(packed("").len());
        let turns = if is_needle { Vec::new() } else { recent_turns(&exchange.history) };
        // As ACORN Desktop writes the question for the agent, where the context is escaped once more.
        let whole = |context: &str| json!({"message": exchange.message, "findings": context, "turns": turns, "target": null, "omitted": false});
        let fits = |context: &String| context.len() <= AGENT_LIMIT && whole(context).to_string().len() <= AGENT_REQUEST_LIMIT;
        // Quotes and line breaks take two bytes each inside JSON, so the first size that fits is found by trying.
        let sizes = [room, room.saturating_sub(room / 4), room / 2, room / 4, 0];
        let context = sizes
            .into_iter()
            .map(|limit| {
                packed(&if view.shares && limit > 0 {
                    bench.describe(None, limit)
                } else {
                    String::new()
                })
            })
            .find(fits)
            .unwrap_or_else(|| packed(""));
        let request = json!({
            "agent": self.agent.peek().clone(),
            "endpoint": view.endpoint,
            "needle": is_needle,
            "offline": *self.offline.peek(),
            "consent": true,
            "message": exchange.message,
            "context": if is_needle { String::new() } else { context },
            "turns": turns,
        });
        let reply = script::ask_desktop(&request).await;
        reply
            .map(|reply| {
                let text = reply.get("text").and_then(Value::as_str).unwrap_or("No reply text");
                (ReplyView::from_agent(Untrusted::new(text)), reply.get("provenance").cloned())
            })
            .map_err(Failure::Unsent)
    }
    /// Ask the connected assistant service.
    async fn ask_service(
        self,
        bench: &Workbench,
        service: &Service,
        exchange: &Exchange,
        offers: &[Offer],
    ) -> Result<(ReplyView, Option<Value>), Failure> {
        let native = available();
        let shares = *self.share.peek();
        let source = shares.then(|| self.shared_file(&bench.workspace.peek())).flatten();
        let selected = bench.workspace.peek().selected.clone().filter(|_| source.is_some());
        let context = shares
            .then(|| bench.describe(selected.as_deref(), CONTEXT_LIMIT))
            .filter(|described| !described.is_empty());
        let steps = Step::fitted(&exchange.steps, STEPS_LIMIT);
        let added = [
            context.map(|described| ("context", json!(described))),
            Some(("capabilities", json!(offers))),
            Some(("steps", json!(steps))),
        ];
        let body = match chat_body(&exchange.message, &exchange.history, source.as_ref()) {
            | Value::Object(fields) => {
                let more = added.into_iter().flatten().map(|(name, value)| (name.to_owned(), value));
                Value::Object(fields.into_iter().chain(more).collect())
            }
            | other => other,
        };
        let request = json!({"origin": service.origin, "path": "/v1/chat", "bearer": service.session, "offline": *self.offline.peek(), "body": body});
        let reply = super::ask_service(native, &request).await;
        let outcome = reply.map(|answer| {
            let status = answer.get("status").and_then(Value::as_u64).and_then(|code| u16::try_from(code).ok());
            let body = answer.get("body").unwrap_or(&Value::Null);
            ChatOutcome::from_reply(status.unwrap_or_default(), body, source.as_ref(), service)
        });
        match outcome {
            | Ok(ChatOutcome::Expired) => Err(Failure::Expired),
            | Ok(ChatOutcome::Failed(why)) => Err(Failure::Told(why)),
            | Ok(ChatOutcome::Limited(seconds)) => Err(Failure::Limited(seconds)),
            | Ok(ChatOutcome::Reply(view)) => Ok((view, None)),
            | Ok(ChatOutcome::ServiceChanged) => Err(Failure::ServiceChanged),
            | Err(why) => Err(Failure::Unsent(transport_error(&why))),
        }
    }
    /// Let the avatar say that an answer came.
    fn announce(self) {
        let Self {
            mut news,
            open,
            run,
            mut speaking,
            ..
        } = self;
        let answered = *run.peek();
        news.set(!self.is_seen());
        speaking.set(true);
        keep_running(async move {
            script::wait(SPEAKING_MS).await.unwrap_or_default();
            // A newer message, a cancelled one and a new conversation have ended it already.
            if *run.peek() == answered {
                speaking.set(false);
                if *open.peek() {
                    self.react(Reaction::DoubleBlink);
                }
            }
        });
    }
    /// Show `entry` and answer it.
    fn begin(self, bench: Workbench, entry: Entry, asked: Exchange) {
        let Self {
            mut busy,
            conversation,
            mut error,
            mut run,
            mut speaking,
            mut turns,
            ..
        } = self;
        let history = Entry::turns(&turns.peek());
        run.with_mut(|run| *run = run.wrapping_add(1));
        let exchange = Exchange {
            conversation: *conversation.peek(),
            history,
            run: *run.peek(),
            ..asked
        };
        turns.write().push(entry);
        error.set(String::new());
        busy.set(true);
        speaking.set(false);
        script::follow_chat(true);
        self.react(Reaction::Nod);
        keep_running(self.carry_on(bench, exchange));
    }
    /// Alternate between the model and its actions until there is an answer, a question or a failure.
    async fn carry_on(self, bench: Workbench, exchange: Exchange) {
        let mut next = Some(exchange);
        while let Some(current) = next.take().filter(|current| self.is_current(current)) {
            next = if current.queue.is_empty() {
                self.ask(bench.clone(), current).await
            } else {
                self.act(bench.clone(), current).await
            };
        }
    }
    /// Have Oakley compare its last answer with what it read for it, in one more request.
    pub(super) fn check(self, bench: Workbench) {
        let Self { evidence, .. } = self;
        let kept = evidence.peek().clone();
        if let Some(Evidence { steps, .. }) = kept {
            let exchange = Exchange {
                is_check: true,
                message: CHECK_QUESTION.to_owned(),
                steps,
                ..Exchange::default()
            };
            self.begin(bench, Entry::Check, exchange);
        }
    }
    /// Start a new conversation and drop the review draft, once everything in this browser was deleted.
    pub(crate) fn forget(self) {
        let Self { mut draft, .. } = self;
        self.start_over();
        draft.set(None);
        edit::forget_written();
    }
    /// Whether `exchange` was neither cancelled nor replaced.
    fn is_current(self, exchange: &Exchange) -> bool {
        *self.run.peek() == exchange.run
    }
    /// Ask the assistant service, or an agent or endpoint when there is none.
    async fn request(
        self,
        bench: &Workbench,
        service: Option<&Service>,
        exchange: &Exchange,
        offers: &[Offer],
    ) -> Result<(ReplyView, Option<Value>), Failure> {
        let Self { mut asking, .. } = self;
        asking.set(true);
        let reply = match service {
            | Some(service) => self.ask_service(bench, service, exchange, offers).await,
            | None => self.ask_agent(bench, exchange, offers).await,
        };
        asking.set(false);
        reply
    }
    /// Send the message in the composer.
    pub(super) fn send(self, bench: Workbench) {
        let Self {
            mut evidence, mut message, ..
        } = self;
        let text = message.peek().clone();
        let exchange = Exchange {
            message: text.clone(),
            ..Exchange::default()
        };
        evidence.set(None);
        message.set(String::new());
        self.begin(bench, Entry::User(text), exchange);
    }
    fn settle(self) {
        let Self { mut busy, mut running, .. } = self;
        // Before it is done: Oakley was at work, not asleep, so it does not stretch.
        self.wake();
        busy.set(false);
        running.set(None);
    }
    /// The selected file with its validation, when it is not too large to send.
    pub(super) fn shared_file(&self, workspace: &acorn_web::session::Workspace) -> Option<SharedSource> {
        workspace.selected_file().and_then(|file| self.project(file, workspace).ok())
    }
    /// Start a new conversation. Oakley's notes and what it changed in the workspace stay.
    pub(super) fn start_over(self) {
        let Self {
            mut conversation,
            mut error,
            mut message,
            mut turns,
            ..
        } = self;
        self.stop();
        conversation.with_mut(|count| *count = count.wrapping_add(1));
        turns.set(Vec::new());
        message.set(String::new());
        error.set(String::new());
    }
    /// Stop answering. A message that got no answer and led to no action goes back to the composer.
    pub(super) fn stop(self) {
        let Self {
            busy,
            mut error,
            mut message,
            mut pending,
            mut run,
            running,
            mut speaking,
            mut turns,
            ..
        } = self;
        let is_acting = running.peek().is_some();
        let was_busy = *busy.peek();
        run.with_mut(|run| *run = run.wrapping_add(1));
        pending.set(None);
        speaking.set(false);
        self.settle();
        if was_busy {
            self.withdraw_check();
            let unanswered = match turns.peek().last() {
                // An action that is running still does its work, so its question stays above it.
                | Some(Entry::User(text)) if !is_acting => Some(text.clone()),
                | _ => None,
            };
            if let Some(text) = unanswered {
                turns.write().pop();
                message.set(text);
            }
            error.set(CANCELLED.into());
            if available() {
                script::cancel_desktop_ask();
            } else {
                script::cancel_service_ask();
            }
        }
    }
    /// Take a check that got no reply out of the chat. What Oakley read stays, so that the person can try again.
    fn withdraw_check(self) {
        let Self { mut turns, .. } = self;
        let is_open = matches!(turns.peek().last(), Some(Entry::Check));
        if is_open {
            turns.write().pop();
        }
    }
}
impl Question {
    /// The question as the chat's own window shows it. The exchange it belongs to stays in ACORN's window.
    pub(super) fn shown(id: String, text: String) -> Self {
        Self {
            exchange: Exchange::default(),
            id,
            text,
        }
    }
}
/// Whether `text` says nothing.
fn is_blank(text: &Untrusted) -> bool {
    text.satisfies(|text| text.trim().is_empty())
}
/// Whether `part` has `length` words in a row that are also in `whole`, or all words of `whole` when it has fewer.
fn shares_run(part: &[String], whole: &[String], length: usize) -> bool {
    let size = length.min(whole.len());
    size > 0 && whole.windows(size).any(|run| part.windows(size).any(|other| other == run))
}
/// Whether `reply` repeats a part of `answer`: [`SHARED_WORDS`] words in a row, or a quote of at least two.
fn shares_statement(reply: &str, answer: &str) -> bool {
    let said = words(answer);
    let mut quotes = reply.split(['"', '\u{201C}', '\u{201D}', '`', '*', '|', '\n']).map(words);
    shares_run(&words(reply), &said, SHARED_WORDS) || quotes.any(|quote| quote.len() > 1 && shares_run(&said, &quote, usize::MAX))
}
/// The words of `text` in lower case, without the punctuation and Markdown marks around them.
fn words(text: &str) -> Vec<String> {
    let plain = text.replace('\u{2019}', "'").to_lowercase();
    let bare = |word: &str| word.trim_matches(|mark: char| !mark.is_alphanumeric()).to_owned();
    plain.split_whitespace().map(bare).filter(|word| !word.is_empty()).collect()
}
