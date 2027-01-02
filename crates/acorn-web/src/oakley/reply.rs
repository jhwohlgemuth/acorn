//! Drawing the conversation.
//! Text from the model is Markdown whose HTML shows as text, whose images are not loaded, and whose links only open when the person follows them.
use super::exchange::Entry;
use super::fixes::FixDecision;
use super::window::Order;
use super::OakleyState;
use crate::assistant::capability::{Card, Workbench};
use crate::assistant::display::{ProposalView, ReplyCards};
use crate::assistant::review::Draft;
use crate::assistant::reviewed_file;
use crate::details::AspectProfile;
use crate::planning::detail::markdown::{absolute, parse, FrontMatter, Href};
use crate::planning::detail::render::{view, Destinations};
use crate::syntax::DiffReview;
use crate::ui::Icon;
use acorn_core::{util::MimeType, Untrusted};
use acorn_web::session::{SuppliedFile, Workspace};
use acorn_web::util::constants::oakley::CHECK_QUESTION;
use dioxus::prelude::*;
use serde_json::Value;

/// Where links in a reply lead: loaded files open in the details drawer, and other pages in a new tab.
struct ReplyLinks {
    bench: Workbench,
    oakley: OakleyState,
}
impl Destinations for ReplyLinks {
    const PLACE: &'static str = "this reply";
    fn heading(&self, _anchor: &str) -> Option<String> {
        None
    }
    fn image(&self, _href: &Href) -> Option<String> {
        None
    }
    fn link(&self, href: &Href, label: Vec<Element>) -> Element {
        let (bench, oakley, workspace) = (self.bench.clone(), self.oakley, self.bench.workspace);
        let is_loaded = |path: &str| workspace.read().files.iter().any(|file| file.path == path);
        match href {
            | Href::External(url) => {
                rsx! { a { href: "{url}", target: "_blank", rel: "noopener noreferrer", title: "{url}", {label.into_iter()} " ↗" } }
            }
            | Href::Project(path) if is_loaded(path) => {
                let path = path.clone();
                rsx! {
                    button { r#type: "button", class: "plan-markdown-link", title: "Open {path}", onclick: move |_| oakley.order(bench.clone(), Order::OpenFile { path: path.clone() }), {label.into_iter()} }
                }
            }
            | _ => rsx! { span { class: "plan-markdown-missing", title: "This link leads nowhere in the workspace", {label.into_iter()} } },
        }
    }
}
/// An ASPECT assessment of one project, which the person can add to the project's file.
#[component]
fn AspectCard(aspect: Value, path: String) -> Element {
    let bench = Workbench::use_current();
    let mut failure = use_signal(String::new);
    let drafts = bench.sessions.drafts();
    let current = drafts.get(&path).map(|(_, text)| text.clone()).or_else(|| {
        bench
            .workspace
            .read()
            .files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.content.to_string())
    });
    let stated = current
        .and_then(|text| acorn_web::session::document(&path, &text))
        .and_then(|value| value.get("aspect").cloned());
    let is_added = stated.as_ref() == Some(&aspect);
    let state = match (is_added, drafts.contains_key(&path)) {
        | (true, true) => "Added as an unsaved change.",
        | (true, false) => "The project has this assessment.",
        | (false, _) => "Oakley's assessment. The project is unchanged.",
    };
    let added = (path.clone(), aspect.clone());
    rsx! {
        section { class: "oakley-card oakley-aspect", role: "region", "aria-label": "ASPECT assessment of {path}",
            p { strong { "ASPECT assessment" } span { class: "oakley-card-meta", " · {path}" } }
            AspectProfile { aspect }
            p { class: "oakley-card-meta", role: "status", "{state}" }
            if !is_added {
                div { class: "oakley-chat-actions",
                    button { r#type: "button", onclick: move |_| failure.set(bench.add_aspect(&added.0, &added.1).err().unwrap_or_default()), Icon { name: "plus" } "Add to the project" }
                }
            }
            if !failure().is_empty() { p { role: "alert", "{failure}" } }
        }
    }
}
/// A change Oakley made to one file. It is the same unsaved text that the Review editor holds, so it is saved or discarded once.
#[component]
fn ChangeCard(after: String, base: Option<String>, before: String, path: String) -> Element {
    let Workbench {
        session,
        sessions,
        workspace,
        ..
    } = Workbench::use_current();
    let mut failure = use_signal(String::new);
    let pending = sessions.drafts().get(&path).map(|(_, text)| text.clone());
    let saved = workspace
        .read()
        .files
        .iter()
        .find(|file| file.path == path)
        .map(|file| file.content.to_string());
    let is_pending = pending.as_ref() == Some(&after);
    let is_undone = base.is_some() && pending == base;
    let state = match (is_pending, pending.is_some(), saved.as_ref() == Some(&after)) {
        | (true, _, _) if base.is_some() => "Not saved yet. Your own unsaved changes are part of it, and Discard keeps them.",
        | (true, _, _) => "Not saved yet.",
        | _ if is_undone => "Discarded. Your own unsaved changes are still there.",
        | (false, _, true) => "Saved.",
        | (false, true, false) => "Changed again since.",
        | (false, false, false) => "Not in the file: it was discarded or replaced.",
    };
    let language = MimeType::from(path.as_str()).highlight_language().unwrap_or("text").to_owned();
    let kept = path.clone();
    let dropped = SuppliedFile {
        path: path.clone(),
        content: before.as_str().into(),
    };
    rsx! {
        section { class: "oakley-card oakley-change", role: "region", "aria-label": "Change to {path}",
            p { strong { "Change" } span { class: "oakley-card-meta", " · {path}" } }
            details { open: is_pending, summary { "Show the change" }
                DiffReview { before, after, before_label: "saved", after_label: "changed", language, label: "Copy the change" }
            }
            p { class: "oakley-card-meta", role: "status", "{state}" }
            if is_pending {
                div { class: "oakley-chat-actions",
                    button { r#type: "button", class: "primary", "aria-label": "Save the change to {path}", onclick: move |_| failure.set(sessions.save_draft(&kept, workspace, session).err().unwrap_or_default()), Icon { name: "save" } "Save" }
                    button { r#type: "button", "aria-label": "Discard the change to {path}", onclick: move |_| match base.as_deref() {
                        | Some(own) => sessions.write_draft(&dropped, own),
                        | None => { sessions.discard_draft(&dropped.path); }
                    }, Icon { name: "x" } "Discard" }
                }
            }
            if !failure().is_empty() { p { role: "alert", "{failure}" } }
        }
    }
}
/// One entry of the conversation.
#[component]
pub(super) fn EntryView(entry: Entry, index: usize) -> Element {
    let OakleyState {
        mut decisions,
        mut draft,
        mut error,
        ..
    } = use_context::<OakleyState>();
    let state = use_context::<OakleyState>();
    let workspace = use_context::<Signal<Workspace>>();
    let bench = Workbench::use_current();
    match entry {
        | Entry::Aside(text) => rsx! { p { class: "oakley-aside", "{text.terminal()}" } },
        | Entry::Check => rsx! { Turn { is_user: true, span { class: "oakley-turn-text", "{CHECK_QUESTION}" } } },
        | Entry::Oakley { provenance, view, .. } => {
            let origin = provenance.filter(|value| !value.is_null());
            rsx! {
                Turn { is_user: false, ReplyText { text: view.text.clone() } }
                if let Some(provenance) = origin { details { summary { "Agent provenance" } pre { "{provenance}" } } }
                ReplyCards { view, turn: index, decisions: decisions(),
                    on_accept: move |(key, proposal): (String, ProposalView)| {
                        let current = workspace.peek().clone();
                        let file = reviewed_file(&current, &proposal.label, &proposal.fingerprint);
                        // A file has one set of changes, so a fix joins those that wait in the Review editor.
                        let is_unsaved = file.is_some_and(|file| bench.sessions.draft(&file.path).is_some());
                        let source = file.map(|file| state.project(file, &current));
                        let result = source.unwrap_or_else(|| Err("The file changed since, so this proposal no longer applies.".to_owned())).and_then(|source| Draft::accept(draft.peek().as_ref(), &source, &key, &proposal));
                        match result {
                            | _ if is_unsaved => state.order(bench.clone(), Order::Decide(FixDecision { accepted: true, fix: key })),
                            | Ok(next) => { draft.set(Some(next)); decisions.write().push((key, true)); error.set(String::new()); }
                            | Err(why) => error.set(why),
                        }
                    },
                    on_decline: move |key: String| decisions.write().push((key, false)),
                }
            }
        }
        | Entry::Step { card, ok, output, summary } => {
            let icon = if ok { "check" } else { "alert" };
            rsx! {
            details { class: "oakley-step", "data-ok": ok,
                summary { Icon { name: icon } span { "{summary}" } if !ok { span { class: "oakley-spoken", " (failed)" } } }
                pre { tabindex: "0", "{output}" }
            }
            match card {
                | Some(Card::Aspect { aspect, path }) => rsx! { AspectCard { aspect, path } },
                | Some(Card::Change { after, base, before, path }) => rsx! { ChangeCard { after, base, before, path } },
                | None => rsx! {},
            }
            }
        }
        | Entry::User(text) => rsx! { Turn { is_user: true, span { class: "oakley-turn-text", "{text}" } } },
    }
}
/// Markdown of a reply with highlighted code and drawn diagrams.
#[component]
pub(super) fn ReplyText(text: Untrusted) -> Element {
    let links = ReplyLinks {
        bench: Workbench::use_current(),
        oakley: use_context(),
    };
    let resolve = |href: &str| absolute(href).unwrap_or_else(|| Href::Project(href.trim_start_matches("./").to_owned()));
    let nodes = parse(&text.terminal().to_string(), FrontMatter::Shown, resolve);
    let drawn = nodes.iter().map(|node| view(node, &links)).collect::<Vec<_>>();
    rsx! { div { class: "oakley-turn-text plan-markdown oakley-markdown", {drawn.into_iter()} } }
}
/// One message, aligned by who sent it. The sender is said to screen readers only.
#[component]
pub(super) fn Turn(is_user: bool, children: Element) -> Element {
    let speaker = if is_user { "user" } else { "oakley" };
    let name = if is_user { "You" } else { "Oakley" };
    rsx! {
        div { class: "oakley-turn", "data-speaker": speaker,
            div { class: "oakley-turn-bubble", span { class: "oakley-spoken", "{name}: " } {children} }
        }
    }
}
