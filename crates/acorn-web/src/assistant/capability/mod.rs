//! What Oakley can do in the workspace.
//!
//! Each action is a type whose fields are its input: the doc comments become the JSON Schema that the model reads, and
//! [`Capability::run`] does the work with the same code that the page's own controls use.
//! To add an action, write its type in the module it belongs to and add it to that module's `CAPABILITIES`.
use crate::assistant::notes::{Notes, OakleyNotes};
use crate::details::{self, Detail};
use crate::oakley::{DockEdge, OakleyDock};
use crate::planning::bookmarks::{ActivityBookmark, ActivityBookmarks};
use crate::script;
use crate::ui::{Route, ToolSessions};
use acorn_schema::agent::CapabilityName;
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::assistant::{ACTION_LIMIT, BRIEF_INPUT, BRIEF_VALUE, CUT_NOTE, OUTPUT_LIMIT, STEP_NAME_LIMIT};
use core::future::Future;
use core::pin::Pin;
use core::str::FromStr;
use dioxus::prelude::*;
use dioxus::router::RouterContext;
use schemars::{JsonSchema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use webmcp::WebMcpTool;

mod aspect;
pub(crate) mod edit;
mod files;
mod graph;
mod navigate;
mod notes;
mod prompts;
mod settings;
mod skills;
mod webmcp;

/// An action that is running.
type Running = Pin<Box<dyn Future<Output = Result<Outcome, String>>>>;
/// One thing Oakley can do. The type's fields are the input.
pub(super) trait Capability: DeserializeOwned + JsonSchema + 'static {
    /// What it does and when to use it, for the model.
    const DESCRIPTION: &'static str;
    /// Name an action uses.
    const NAME: CapabilityName;
    /// Whether its result can hold workspace content, so that it needs content sharing to be on.
    const READS: bool = true;
    /// The question to put to the person first, for an action that cannot be undone or that was not Oakley's own to undo.
    fn question(&self, _bench: &Workbench) -> Option<String> {
        None
    }
    /// Do it.
    fn run(self, bench: Workbench) -> impl Future<Output = Result<Outcome, String>>;
    /// What it does with this input, in a few words for the person.
    fn summary(&self) -> String;
}
/// An action whose input has been checked.
pub(crate) trait Prepared {
    /// See [`Capability::question`].
    fn question(&self, bench: &Workbench) -> Option<String>;
    /// See [`Capability::run`].
    fn run(self: Box<Self>, bench: Workbench) -> Running;
    /// See [`Capability::summary`].
    fn summary(&self) -> String;
}
/// Something an action shows in the chat besides its result.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Card {
    /// An ASPECT assessment of the file at `path`.
    Aspect { aspect: Value, path: String },
    /// Unsaved changes to the file at `path`.
    Change {
        /// The text with the change.
        after: String,
        /// Unsaved text of the person that the change was made to.
        base: Option<String>,
        /// The saved text.
        before: String,
        path: String,
    },
}
/// Why an action that the model asked for cannot run.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RefusalReason {
    /// It has no name or its input is not an object.
    Malformed,
    /// The model did not have it to choose from.
    NotOffered,
    /// It is larger than the assistant service passes on.
    TooLarge,
    /// The reply asks for too many actions.
    TooMany,
}
/// Unsaved text of a loaded file.
#[derive(Debug, PartialEq)]
pub(super) enum Unsaved {
    /// There is none.
    Absent,
    /// Text made from what the file holds now.
    Current(String),
    /// Text made from an earlier version of the file.
    Outdated,
}
/// An action the model asks for.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Action {
    /// Untrusted input.
    pub(crate) input: Map<String, Value>,
    /// Untrusted name; only a [`CapabilityName`] that was offered can run.
    pub(crate) name: String,
}
/// One entry of a module's `CAPABILITIES`.
pub(super) struct Listing {
    description: &'static str,
    name: CapabilityName,
    prepare: fn(Value) -> Result<Box<dyn Prepared>, String>,
    reads: bool,
    schema: fn() -> Value,
}
/// How a capability is offered to the model.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct Offer {
    /// What it does.
    pub(crate) description: String,
    /// JSON Schema of its input.
    pub(crate) input: Value,
    /// Name an action uses.
    pub(crate) name: CapabilityName,
}
/// What an action did.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Outcome {
    /// Shown in the chat.
    pub(crate) card: Option<Card>,
    /// Result for the model.
    pub(crate) output: String,
}
/// An action that the model asked for but that cannot run.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Refusal {
    /// Untrusted name.
    pub(crate) name: String,
    /// Why it cannot run.
    reason: RefusalReason,
}
/// An action that ran or was refused, as the model is told.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct Step {
    /// Input it ran with.
    pub(crate) input: Map<String, Value>,
    /// Capability that ran.
    pub(crate) name: String,
    /// Whether it succeeded.
    pub(crate) ok: bool,
    /// Its result, or why it failed.
    pub(crate) output: String,
}
/// The parts of the page that capabilities work on.
#[derive(Clone)]
pub(crate) struct Workbench {
    /// Bookmarked activities.
    pub(super) bookmarks: Signal<ActivityBookmarks>,
    /// Whether the sidebar shows only its icons.
    pub(super) compact_sidebar: Signal<bool>,
    /// Edge of the screen that holds Oakley.
    pub(super) dock: Signal<DockEdge>,
    /// Entry in the details drawer.
    pub(crate) drawer: Signal<Option<Detail>>,
    /// What Oakley noted for later chats.
    pub(crate) notes: Signal<Notes>,
    /// Moves between pages.
    pub(super) router: RouterContext,
    /// Content of the selected file.
    pub(crate) session: Signal<String>,
    /// Editor contents and unsaved changes.
    pub(crate) sessions: ToolSessions,
    /// Loaded files.
    pub(crate) workspace: Signal<Workspace>,
}
impl Action {
    /// The capability it names, if there is one.
    pub(crate) fn capability(&self) -> Option<CapabilityName> {
        CapabilityName::from_str(&self.name).ok()
    }
    /// Check the name and input, or say what is wrong with them so that the model can correct itself.
    pub(crate) fn prepare(&self) -> Result<Box<dyn Prepared>, String> {
        let input = Value::Object(self.input.clone());
        let known = self.capability().map(|name| (name, listings().find(|listing| listing.name == name)));
        match known {
            | Some((_, Some(listing))) => (listing.prepare)(input),
            | Some((name, None)) => Ok(Box::new(WebMcpTool { input, name })),
            | None => Err(format!("There is no action named {}.", self.name)),
        }
    }
}
impl<C: Capability> Prepared for C {
    fn question(&self, bench: &Workbench) -> Option<String> {
        Capability::question(self, bench)
    }
    fn run(self: Box<Self>, bench: Workbench) -> Running {
        Box::pin(Capability::run(*self, bench))
    }
    fn summary(&self) -> String {
        Capability::summary(self)
    }
}
impl Listing {
    /// The entry for `C`.
    const fn of<C: Capability>() -> Self {
        Self {
            description: C::DESCRIPTION,
            name: C::NAME,
            prepare: |input| {
                serde_json::from_value::<C>(input)
                    .map(|ready| Box::new(ready) as Box<dyn Prepared>)
                    .map_err(|why| format!("The input is not valid: {why}."))
            },
            reads: C::READS,
            schema: schema::<C>,
        }
    }
}
impl From<&Listing> for Offer {
    fn from(listing: &Listing) -> Self {
        Self {
            description: listing.description.to_owned(),
            input: (listing.schema)(),
            name: listing.name,
        }
    }
}
impl From<&str> for Outcome {
    fn from(output: &str) -> Self {
        Self::from(output.to_owned())
    }
}
impl From<String> for Outcome {
    fn from(output: String) -> Self {
        Self { card: None, output }
    }
}
impl From<Value> for Outcome {
    fn from(value: Value) -> Self {
        Self::from(value.to_string())
    }
}
impl Refusal {
    /// Whether its name fits a step.
    pub(crate) fn is_named(&self) -> bool {
        (1..=STEP_NAME_LIMIT).contains(&self.name.chars().count())
    }
    /// Refuse the action called `name`.
    pub(crate) fn new(name: &str, reason: RefusalReason) -> Self {
        Self {
            name: name.chars().take(STEP_NAME_LIMIT).collect(),
            reason,
        }
    }
}
impl From<&Refusal> for Step {
    fn from(refusal: &Refusal) -> Self {
        let name = &refusal.name;
        Self {
            input: Map::new(),
            name: name.clone(),
            ok: false,
            output: match refusal.reason {
                | RefusalReason::Malformed => "Not run: an action needs a name and an input object.".into(),
                | RefusalReason::NotOffered => format!("The action {name} is not available."),
                | RefusalReason::TooLarge => {
                    "Not run: the action is larger than 32 KiB. Make the change in smaller parts, such as with edit_file.".into()
                }
                | RefusalReason::TooMany => format!("Not run: one reply can ask for {ACTION_LIMIT} actions. Ask again if it is still needed."),
            },
        }
    }
}
impl Step {
    /// The step without its long input values and, if it is longer than the note that says so, without its output.
    fn brief(&self) -> Self {
        let note = "[Left out to save space. Run the action again if you need this.]";
        Self {
            input: self.brief_input(),
            output: if self.output.len() > note.len() {
                note.into()
            } else {
                self.output.clone()
            },
            ..self.clone()
        }
    }
    /// The input with a note in place of each long value, such as the text of a file.
    fn brief_input(&self) -> Map<String, Value> {
        let shortened: Map<String, Value> = self
            .input
            .iter()
            .map(|(name, value)| {
                let size = value.to_string().len();
                let note = json!(format!("[{size} bytes left out to save space]"));
                (name.clone(), if size > BRIEF_VALUE { note } else { value.clone() })
            })
            .collect();
        let fits = json!(shortened).to_string().len() <= BRIEF_INPUT;
        if fits {
            shortened
        } else {
            Map::new()
        }
    }
    /// `steps` within `limit` bytes. The oldest give way first: their long inputs, then their outputs, so the model still knows what it did.
    /// The newest output is cut rather than left out, because running its action again would not make it any shorter.
    pub(crate) fn fitted(steps: &[Self], limit: usize) -> Vec<Self> {
        let least: usize = steps.iter().map(|step| step.brief().size()).sum();
        let kept: Vec<Self> = steps
            .iter()
            .rev()
            .enumerate()
            .scan(limit.saturating_sub(least), |room, (age, step)| {
                let brief = step.brief();
                let most = brief.size().saturating_add(*room);
                let answered = Self {
                    input: brief.input.clone(),
                    ..step.clone()
                };
                let whole = [step.clone(), answered].into_iter().find(|candidate| candidate.size() <= most);
                let fitting = whole.unwrap_or_else(|| if age == 0 { step.cut(*room) } else { brief });
                *room = most.saturating_sub(fitting.size());
                Some(fitting)
            })
            .collect();
        kept.into_iter().rev().collect()
    }
    /// The step with a brief input and as much of its output as adds at most `room` bytes to the brief step.
    fn cut(&self, room: usize) -> Self {
        let brief = self.brief();
        let kept = clipped_json(&self.output, room.saturating_add(brief.output.len()).saturating_sub(CUT_NOTE));
        Self {
            output: format!("{kept}\n[Cut to save space: {} of {} bytes shown]", kept.len(), self.output.len()),
            ..brief
        }
    }
    /// Bytes that the step takes in a list.
    fn size(&self) -> usize {
        json!(self).to_string().len().saturating_add(1)
    }
    /// The result of `action`, with a long output cut to what one step may hold.
    pub(crate) fn of(action: Action, result: &Result<Outcome, String>) -> Self {
        let output = result.as_ref().map_or_else(String::as_str, |outcome| outcome.output.as_str());
        let kept = clipped(output, OUTPUT_LIMIT);
        let is_cut = kept.len() < output.len();
        Self {
            input: action.input,
            name: action.name,
            ok: result.is_ok(),
            output: if is_cut {
                format!("{kept}\n[Cut: {} of {} bytes shown]", kept.len(), output.len())
            } else {
                kept.to_owned()
            },
        }
    }
}
impl Unsaved {
    /// What `draft`, an original and its changed text, is to a file that holds `content`.
    fn of(draft: Option<(String, String)>, content: &str) -> Self {
        match draft {
            | Some((original, text)) if original == content => Self::Current(text),
            | Some(_) => Self::Outdated,
            | None => Self::Absent,
        }
    }
    /// The unsaved text, or `content` when none was made from it.
    pub(super) fn or(self, content: &str) -> String {
        match self {
            | Self::Current(text) => text,
            | Self::Absent | Self::Outdated => content.to_owned(),
        }
    }
}
impl Workbench {
    /// Delete a loaded file with everything that refers to it by path: its unsaved text, its bookmark and the open drawer.
    pub(crate) fn delete_file(&self, path: &str) {
        let (mut drawer, mut session, mut workspace) = (self.drawer, self.session, self.workspace);
        let is_selected = workspace.peek().selected.as_deref() == Some(path);
        let next = workspace.peek().without_file(path);
        self.sessions.move_file(path, None);
        self.move_bookmark(path, None);
        if self.is_shown(path) {
            script::close_details(false);
            drawer.set(None);
        }
        if is_selected {
            session.set(next.content());
        }
        workspace.set(next);
    }
    /// The text of `file` that a change starts from: its unsaved text, or else what is loaded.
    pub(crate) fn editable(&self, file: &SuppliedFile) -> Result<String, String> {
        match self.unsaved(file) {
            | Unsaved::Outdated => {
                let advice = "Tell the person, and use discard_changes only when they agree.";
                Err(format!(
                    "{} has unsaved changes that were made from an earlier version of the file. {advice}",
                    file.path
                ))
            }
            | unsaved => Ok(unsaved.or(&file.content)),
        }
    }
    /// The loaded file at `path`, or what to tell the model when there is none.
    pub(super) fn file(&self, path: &str) -> Result<SuppliedFile, String> {
        let workspace = self.workspace.peek();
        workspace
            .files
            .iter()
            .find(|file| file.path == path)
            .cloned()
            .ok_or_else(|| format!("No loaded file has the path {path}. Use search_files or list_files to find it."))
    }
    /// Move to a page.
    pub(crate) fn go(&self, route: Route) {
        self.router.push(route);
        script::sync_page_navigation();
    }
    /// Whether the details drawer shows the file at `path`.
    fn is_shown(&self, path: &str) -> bool {
        self.drawer.peek().as_ref().is_some_and(|detail| detail.path() == Some(path))
    }
    /// Slug of the page.
    pub(crate) fn page(&self) -> String {
        self.router.current::<Route>().slug()
    }
    /// Point the bookmark of the activity at `from` to `to`, or drop it.
    fn move_bookmark(&self, from: &str, to: Option<&str>) {
        let mut bookmarks = self.bookmarks;
        let next = bookmarks
            .peek()
            .replaced(&ActivityBookmark::new(from), to.map(ActivityBookmark::new).as_ref());
        let is_changed = *bookmarks.peek() != next;
        if is_changed {
            next.save();
            bookmarks.set(next);
        }
    }
    /// Give a loaded file another name in its folder, and get its new path. Its unsaved text, bookmark and open drawer follow it.
    pub(crate) fn rename_file(&self, path: &str, name: &str) -> Result<String, String> {
        let (mut drawer, mut workspace) = (self.drawer, self.workspace);
        let renamed = workspace.peek().with_renamed_file(path, name);
        renamed.map(|(next, moved)| {
            if moved != path {
                self.sessions.move_file(path, Some(&moved));
                self.move_bookmark(path, Some(&moved));
                let detail = next.files.iter().find(|file| file.path == moved).map(|file| Detail::file(file, &next));
                if self.is_shown(path) {
                    drawer.set(detail);
                }
                workspace.set(next);
            }
            moved
        })
    }
    /// Select a file, as clicking it in a list does.
    pub(super) fn select(&self, file: &SuppliedFile) {
        let (mut session, mut workspace) = (self.session, self.workspace);
        workspace.write().selected = Some(file.path.clone());
        session.set(file.content.to_string());
    }
    /// Open an entry in the details drawer.
    pub(super) fn show(&self, detail: Detail) {
        details::open(self.drawer, detail);
    }
    /// The unsaved text of `file`.
    pub(super) fn unsaved(&self, file: &SuppliedFile) -> Unsaved {
        Unsaved::of(self.sessions.drafts().remove(&file.path), &file.content)
    }
    /// The parts of the page around the component that calls this hook.
    pub(crate) fn use_current() -> Self {
        Self {
            bookmarks: use_context(),
            compact_sidebar: use_context(),
            dock: use_context::<OakleyDock>().0,
            drawer: use_context(),
            notes: use_context::<OakleyNotes>().0,
            router: router(),
            session: use_context(),
            sessions: use_context(),
            workspace: use_context(),
        }
    }
}
/// The start of `text` that fits `limit` bytes, ending between characters.
pub(crate) fn clipped(text: &str, limit: usize) -> &str {
    let end = (0..=limit.min(text.len()))
        .rev()
        .find(|index| text.is_char_boundary(*index))
        .unwrap_or_default();
    text.get(..end).unwrap_or_default()
}
/// About `width` bytes of `line` around the first place that holds `query`, which is in lower case.
fn clipped_around(line: &str, query: &str, width: usize) -> String {
    let found = line.to_lowercase().find(query).unwrap_or_default();
    // Lower case can take another number of bytes, so the place is found again in the line itself.
    let lowered = line.char_indices().scan(0_usize, |size, (index, letter)| {
        let before = *size;
        *size = size.saturating_add(letter.to_lowercase().map(char::len_utf8).sum());
        Some((index, before))
    });
    let place = lowered.take_while(|(_, before)| *before <= found).last().map_or(0, |(index, _)| index);
    let lead = width.saturating_sub(query.len()) / 2;
    let latest = place.saturating_sub(lead).min(line.len().saturating_sub(width));
    let start = (latest..=line.len()).find(|index| line.is_char_boundary(*index)).unwrap_or_default();
    let rest = line.get(start..).unwrap_or_default();
    let kept = clipped(rest, width);
    let (before, after) = (if start > 0 { "…" } else { "" }, if kept.len() < rest.len() { "…" } else { "" });
    format!("{before}{kept}{after}")
}
/// The start of `text` that takes at most `limit` bytes as part of a JSON string.
fn clipped_json(text: &str, limit: usize) -> &str {
    let ends = text.char_indices().scan(0_usize, |size, (index, letter)| {
        *size = size.saturating_add(json_size(letter));
        Some((index.saturating_add(letter.len_utf8()), *size))
    });
    let end = ends.take_while(|(_, size)| *size <= limit).last().map_or(0, |(last, _)| last);
    text.get(..end).unwrap_or_default()
}
/// Bytes that `letter` takes in a JSON string.
fn json_size(letter: char) -> usize {
    match letter {
        | '"' | '\\' | '\n' | '\r' | '\t' | '\u{8}' | '\u{c}' => 2,
        | '\0'..='\u{1f}' => 6,
        | _ => letter.len_utf8(),
    }
}
fn listings() -> impl Iterator<Item = &'static Listing> {
    [
        navigate::CAPABILITIES,
        files::CAPABILITIES,
        edit::CAPABILITIES,
        graph::CAPABILITIES,
        aspect::CAPABILITIES,
        settings::CAPABILITIES,
        skills::CAPABILITIES,
        prompts::CAPABILITIES,
        notes::CAPABILITIES,
    ]
    .into_iter()
    .flatten()
}
/// Everything Oakley can do now: the workspace's own actions, then the WebMCP tools. Without `share`, only those whose result
/// cannot hold workspace content.
pub(crate) async fn offers(share: bool) -> Vec<Offer> {
    let tools = script::webmcp_tools().await.unwrap_or_default();
    let own = listings().filter(|listing| share || !listing.reads).map(Offer::from);
    let shared = tools.into_iter().filter_map(|tool| Offer::try_from(tool).ok());
    own.chain(shared).collect()
}
/// JSON Schema of a capability's input, without the parts that only name it.
fn schema<C: Capability>() -> Value {
    let schema = SchemaGenerator::default().into_root_schema_for::<C>();
    match serde_json::to_value(schema) {
        | Ok(Value::Object(fields)) => {
            let kept = fields
                .into_iter()
                .filter(|(name, _)| !["$schema", "description", "title"].contains(&name.as_str()));
            Value::Object(kept.collect())
        }
        | _ => json!({"type": "object"}),
    }
}

#[cfg(test)]
mod tests;
