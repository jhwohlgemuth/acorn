//! Browser messaging and cross-window state synchronization.
use crate::{oakley, script};
use acorn_schema::util::constants::workspace::keys::{MESSAGE_DRAFTS, MESSAGE_TOOL};
use acorn_web::operations::{Request, Tool};
use acorn_web::session::SuppliedFile;
use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What windows tell each other about unsaved Review text, whatever page each of them shows.
#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(crate) enum DraftMessage {
    /// The file at `path` holds `content` and has the unsaved `text`, or none.
    Changed {
        content: String,
        path: String,
        text: Option<String>,
        /// Review tool that the sending window shows. Windows with the same tool already share all of its state.
        tool: Option<Tool>,
    },
    /// All unsaved text of a window, each after the text it was made from.
    Held { drafts: BTreeMap<String, (String, String)> },
    /// The file at `from` has a new path, or was deleted.
    Moved { from: String, to: Option<String> },
    /// A new window asks for the unsaved text of the others.
    Request,
}
#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ToolMessage {
    Request,
    Refresh { after: u64 },
    State { revision: u64, snapshot: Box<ToolSnapshot> },
}
#[derive(Clone, Copy)]
pub(crate) struct ToolSignals {
    pub(crate) drafts: Signal<BTreeMap<String, (String, String)>>,
    pub(crate) editor_source: Signal<Option<SuppliedFile>>,
    pub(crate) example_loaded: Signal<bool>,
    pub(crate) format_source: Signal<Option<String>>,
    pub(crate) last_request: Signal<Request>,
    pub(crate) request: Signal<Request>,
    pub(crate) result: Signal<Option<Result<Value, String>>>,
    pub(crate) running: Signal<bool>,
    pub(crate) seen_session: Signal<String>,
}
#[derive(Clone, Deserialize, PartialEq, Serialize)]
struct ToolSnapshot {
    drafts: BTreeMap<String, (String, String)>,
    editor_source: Option<SuppliedFile>,
    #[serde(default)]
    example_loaded: bool,
    #[serde(default)]
    format_source: Option<String>,
    request: Request,
    result: Option<Result<Value, String>>,
}
impl DraftMessage {
    /// Send the message to every other window.
    pub(crate) fn publish(&self) {
        if let Ok(payload) = serde_json::to_string(self) {
            publish_json(MESSAGE_DRAFTS, &payload);
        }
    }
}
impl ToolSignals {
    pub(crate) fn new(
        request: Signal<Request>,
        last_request: Signal<Request>,
        seen_session: Signal<String>,
        drafts: Signal<BTreeMap<String, (String, String)>>,
        editor_source: Signal<Option<SuppliedFile>>,
        example_loaded: Signal<bool>,
    ) -> Self {
        Self {
            drafts,
            editor_source,
            example_loaded,
            format_source: Signal::new(None),
            last_request,
            request,
            result: Signal::new(None),
            running: Signal::new(false),
            seen_session,
        }
    }
    pub(crate) fn isolated_with_request(initial: Request) -> Self {
        Self::new(
            Signal::new(initial.clone()),
            Signal::new(initial),
            Signal::new(String::new()),
            Signal::new(BTreeMap::new()),
            Signal::new(None),
            Signal::new(false),
        )
    }
    fn snapshot(self) -> ToolSnapshot {
        ToolSnapshot {
            drafts: self.drafts.peek().clone(),
            editor_source: self.editor_source.peek().clone(),
            example_loaded: *self.example_loaded.peek(),
            format_source: self.format_source.peek().clone(),
            request: self.request.peek().clone(),
            result: self.result.peek().clone(),
        }
    }
}
impl ToolSnapshot {
    fn is_pristine(&self, session: &str) -> bool {
        self.drafts.is_empty()
            && self.result.is_none()
            && self.editor_source.as_ref().is_none_or(|source| *source.content == *session)
            && !self.example_loaded
            && self.format_source.is_none()
            && self.request
                == Request {
                    input: session.to_owned(),
                    ..self.request.without_content()
                }
    }
}
pub(crate) fn fragments() -> document::Eval {
    script::review_fragments_channel()
}
pub(crate) fn handoff(tool: Tool, signals: ToolSignals) -> Option<String> {
    let millis = u64::try_from(js_sys::Date::now() as i64).unwrap_or_default();
    let message = ToolMessage::State {
        revision: millis.saturating_mul(1000).saturating_add(1),
        snapshot: Box::new(signals.snapshot()),
    };
    serde_json::to_string(&(format!("{MESSAGE_TOOL}.{}", tool.slug()), message)).ok()
}
pub(crate) fn notify_storage(key: &str) {
    script::notify_storage(key);
}
/// What a popout is called: a window in ACORN Desktop, and a tab in a browser.
pub(crate) fn popout_noun() -> &'static str {
    if oakley::available() {
        "window"
    } else {
        "tab"
    }
}
fn publish(tool: Tool, message: &ToolMessage) {
    if let Ok(payload) = serde_json::to_string(message) {
        publish_json(&format!("{MESSAGE_TOOL}.{}", tool.slug()), &payload);
    }
}
pub(crate) fn publish_json(topic: &str, payload: &str) {
    script::publish_json(topic, payload);
}
pub(crate) fn publish_snapshot(tool: Tool, signals: ToolSignals) {
    let millis = u64::try_from(js_sys::Date::now() as i64).unwrap_or_default();
    publish(
        tool,
        &ToolMessage::State {
            revision: millis.saturating_mul(1000).saturating_add(1),
            snapshot: Box::new(signals.snapshot()),
        },
    );
}
pub(crate) fn subscribe(topic: &str) -> document::Eval {
    script::subscribe_window_sync_channel(topic)
}
pub(crate) fn subscribe_storage(key: &str) -> document::Eval {
    script::subscribe_storage_channel(key)
}
pub(crate) fn use_tool_sync(tool: Tool, mut signals: ToolSignals, session: Signal<String>, editor_popout: bool) {
    let mut ready_for = use_signal(|| None::<Tool>);
    let mut received = use_signal(|| None::<(Tool, ToolSnapshot)>);
    let mut baseline = use_signal(|| None::<(Tool, ToolSnapshot)>);
    let mut pending = use_signal(|| None::<(Tool, u64, ToolSnapshot)>);
    let mut revision = use_signal(|| 0_u64);
    use_future(use_reactive((&tool,), move |(tool,)| async move {
        ready_for.set(None);
        received.set(None);
        baseline.set(None);
        pending.set(None);
        revision.set(0);
        let topic = format!("{MESSAGE_TOOL}.{}", tool.slug());
        let mut channel = subscribe(&topic);
        while let Ok(value) = channel.recv::<Value>().await {
            let Ok(message) = serde_json::from_value::<ToolMessage>(value) else {
                continue;
            };
            match message {
                | ToolMessage::Refresh { after } => {
                    // The opener's current snapshot wins over the popup's click-time handoff, even when it is pristine.
                    let snapshot = signals.snapshot();
                    let next = revision.peek().saturating_add(1).max(after.saturating_add(1));
                    revision.set(next);
                    baseline.set(Some((tool, snapshot.clone())));
                    ready_for.set(Some(tool));
                    publish(
                        tool,
                        &ToolMessage::State {
                            revision: next,
                            snapshot: Box::new(snapshot),
                        },
                    );
                }
                | ToolMessage::Request if *ready_for.peek() == Some(tool) => {
                    let snapshot = signals.snapshot();
                    if !snapshot.is_pristine(&session.peek()) || *revision.peek() > 0 {
                        publish(
                            tool,
                            &ToolMessage::State {
                                revision: *revision.peek(),
                                snapshot: Box::new(snapshot),
                            },
                        );
                    }
                }
                | ToolMessage::State {
                    revision: incoming,
                    snapshot,
                } if incoming > *revision.peek() || (received.peek().is_none() && *revision.peek() == 0) => {
                    if pending.peek().as_ref().is_none_or(|(_, queued, _)| incoming >= *queued) {
                        pending.set(Some((tool, incoming, *snapshot)));
                    }
                }
                | _ => {}
            }
        }
    }));
    use_effect(move || {
        if let Some((tracked, incoming, snapshot)) = pending() {
            if tracked == tool && (incoming > *revision.peek() || (received.peek().is_none() && *revision.peek() == 0)) {
                let first_state = received.peek().is_none();
                revision.set(incoming);
                received.set(Some((tool, snapshot.clone())));
                baseline.set(Some((tool, snapshot.clone())));
                signals.last_request.set(snapshot.request.clone());
                signals.drafts.set(snapshot.drafts);
                signals.editor_source.set(snapshot.editor_source);
                signals.example_loaded.set(snapshot.example_loaded);
                signals.format_source.set(snapshot.format_source);
                signals.request.set(snapshot.request);
                signals.result.set(snapshot.result);
                signals.seen_session.set(session.peek().clone());
                ready_for.set(Some(tool));
                if first_state && editor_popout {
                    // Updates sent while the popup loaded may have arrived before it subscribed.
                    script::request_editor_state(&format!("{MESSAGE_TOOL}.{}", tool.slug()), incoming);
                }
            }
            pending.set(None);
        } else if (signals.seen_session)() == session() {
            let snapshot = ToolSnapshot {
                drafts: (signals.drafts)(),
                editor_source: (signals.editor_source)(),
                example_loaded: (signals.example_loaded)(),
                format_source: (signals.format_source)(),
                request: (signals.request)(),
                result: (signals.result)(),
            };
            let observed_baseline = baseline();
            if observed_baseline.as_ref().is_none_or(|(tracked, _)| *tracked != tool) {
                baseline.set(Some((tool, snapshot)));
                ready_for.set(Some(tool));
                publish(tool, &ToolMessage::Request);
            } else if observed_baseline != Some((tool, snapshot.clone())) {
                let millis = u64::try_from(js_sys::Date::now() as i64).unwrap_or_default();
                let next = millis.saturating_mul(1000).max(revision.peek().saturating_add(1));
                revision.set(next);
                baseline.set(Some((tool, snapshot.clone())));
                publish(
                    tool,
                    &ToolMessage::State {
                        revision: next,
                        snapshot: Box::new(snapshot),
                    },
                );
            }
        }
    });
}
