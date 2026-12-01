//! ACORN's Dioxus browser composition root
extern crate alloc;
use acorn_schema::pid::{Identifier, PID};
use acorn_schema::util::constants::workspace::keys;
pub(crate) use acorn_web::media;
use acorn_web::research_index::ResearchIndex;
use acorn_web::session::{BodyState, BucketStorage, FileSet, StorageBaseline, SuppliedFile, Workspace};
pub(crate) use acorn_web::url_intent;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::rc::Rc;
use alloc::sync::Arc;
use core::cell::RefCell;
use dioxus::prelude::*;
use saved_data::{SavedNoteHidden, StorageStatus};
use storage_sync::{StorageEvent, StorageSync};
use strum::IntoEnumIterator;

mod abbreviation;
mod assistant;
mod bot;
mod dashboard;
mod details;
mod file_picker;
mod geospatial_page;
mod graph_view;
mod host;
mod icon;
mod identifier_lookup;
mod label;
mod local_file;
mod local_source;
mod location;
mod oakley;
mod page_settings;
mod planning;
mod presentations;
mod research_graph;
mod results;
mod sample;
mod saved_data;
mod script;
mod settings_file;
mod skill;
mod slideshow;
mod snapshot;
mod software;
mod source_naming;
mod storage_sync;
mod syntax;
mod tabs;
mod themes_generated;
mod ui;
mod view_memory;
mod webmcp;
mod window_sync;
mod workspace;

/// Progress of fetching one restored bucket's missing bodies, and the files that could not be read with the reason for each.
#[derive(Clone, Debug, Default, PartialEq)]
struct BodyFetch {
    completed: usize,
    total: usize,
    unavailable: Vec<(String, String)>,
}
/// Body fetches of restored or refreshed buckets, keyed by bucket name; drawn by [`FetchStatus`].
#[derive(Clone, Copy)]
struct BodyFetches(Signal<BTreeMap<String, BodyFetch>>);
#[derive(Clone, Copy)]
struct RecoveryTimedOut(Signal<bool>);
/// The research index of [`WorkspaceContent`], shared and built only when a view asks for it, since building it is
/// costly on slow devices and most workspace changes happen where no view needs it.
#[derive(Clone, Default)]
struct SharedResearchIndex(Rc<RefCell<Option<IndexedContent>>>);
/// Workspace content and the research index built from it.
type IndexedContent = (Workspace, Rc<ResearchIndex>);
/// The workspace without its selection, for views that ignore it, so picking an activity does not rerun them.
#[derive(Clone, Copy)]
struct WorkspaceContent(Memo<Workspace>);
impl SharedResearchIndex {
    /// The index of `content`, reused while `content` is unchanged and built again when it is not.
    fn of(&self, content: &Workspace) -> Rc<ResearchIndex> {
        let cached = self
            .0
            .borrow()
            .as_ref()
            .filter(|(seen, _)| seen == content)
            .map(|(_, index)| Rc::clone(index));
        cached.unwrap_or_else(|| {
            let index = Rc::new(ResearchIndex::from(content));
            *self.0.borrow_mut() = Some((content.clone(), Rc::clone(&index)));
            index
        })
    }
}
fn app() -> Element {
    let mut session = use_context_provider(|| Signal::new(String::new()));
    let mut url_entry = use_context_provider(|| Signal::new(None::<url_intent::UrlEntry>));
    use_hook(view_memory::report_problems);
    use_context_provider(page_settings::PageSettings::load);
    use_context_provider(ui::ToolSessions::new).use_shared_drafts();
    let initially_collapsed = js_sys::Reflect::get(&js_sys::global(), &"acornInitialSidebarCollapsed".into())
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    use_context_provider(|| Signal::new(initially_collapsed));
    let saved_oakley_hidden = js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyHidden".into())
        .ok()
        .and_then(|value| value.as_bool());
    let initially_oakley_hidden = oakley::initially_hidden(saved_oakley_hidden, oakley::available());
    use_context_provider(|| oakley::OakleyHidden(Signal::new(initially_oakley_hidden)));
    let saved_oakley_notices = js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyNotices".into())
        .ok()
        .and_then(|value| value.as_bool());
    let initially_oakley_notified = saved_oakley_notices.unwrap_or(oakley::available());
    use_context_provider(|| oakley::OakleyNotices(Signal::new(initially_oakley_notified)));
    let saved_oakley_avatar = js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyAvatar".into())
        .ok()
        .and_then(|value| value.as_string());
    let initial_oakley_avatar = oakley::AvatarStyle::saved(saved_oakley_avatar.as_deref());
    use_context_provider(|| oakley::OakleyAvatar(Signal::new(initial_oakley_avatar)));
    let saved_oakley_dock = js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyDock".into())
        .ok()
        .and_then(|value| value.as_string());
    let initial_oakley_dock = oakley::DockEdge::saved(saved_oakley_dock.as_deref());
    use_context_provider(|| oakley::OakleyDock(Signal::new(initial_oakley_dock)));
    let mut oakley_notes = use_context_provider(|| assistant::notes::OakleyNotes(Signal::new(assistant::notes::Notes::load()))).0;
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage(keys::NOTES_OAKLEY);
        while changes.recv::<serde_json::Value>().await.is_ok() {
            oakley_notes.set(assistant::notes::Notes::load());
        }
    });
    let saved_note_hidden = js_sys::Reflect::get(&js_sys::global(), &"acornInitialSavedNoteHidden".into())
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    use_context_provider(|| SavedNoteHidden(Signal::new(saved_note_hidden)));
    let mut workspace = use_context_provider(|| Signal::new(acorn_web::session::Workspace::default()));
    // Views derived from files alone read this memo, so selection and validation changes do not rebuild them.
    let file_set = use_memo(move || FileSet::from(&*workspace.read()));
    use_context_provider(|| file_set);
    let content = use_memo(move || Workspace {
        selected: None,
        ..workspace.read().clone()
    });
    use_context_provider(|| WorkspaceContent(content));
    use_context_provider(SharedResearchIndex::default);
    use_effect(move || {
        let files = file_set.read();
        let references = files
            .files
            .iter()
            .filter(|file| file.asset().is_some())
            .map(|file| &*file.content)
            .collect::<Vec<_>>();
        script::settle_assets(&references);
    });
    let storage_status = use_context_provider(|| Signal::new(StorageStatus::default()));
    let mut restored = use_signal(|| false);
    // A workspace another window sent live and saves itself.
    let mut received = use_signal(|| None::<Workspace>);
    // What storage last persisted, so each save sends only what changed and skips saves that would persist nothing.
    let mut persisted = use_signal(StorageBaseline::default);
    let mut recovery_timed_out = use_context_provider(|| RecoveryTimedOut(Signal::new(false))).0;
    let body_fetches = use_context_provider(|| BodyFetches(Signal::new(BTreeMap::<String, BodyFetch>::new()))).0;
    use_future(move || async move {
        let mut channel = script::url_entry_channel();
        while let Ok(entry) = channel.recv::<url_intent::UrlEntry>().await {
            url_entry.set(Some(entry));
        }
    });
    // Usually done before a first restore, sample or upload builds the research index; nothing waits for it, so a
    // background tab, which pauses the frames it yields to, delays only this.
    use_future(move || async move {
        warm_identifier_patterns().await;
    });
    let sync = StorageSync {
        fetches: body_fetches,
        persisted,
        received,
        session,
        status: storage_status,
        workspace,
    };
    // Saves and other windows' notices wait here until the saved copy is restored, then run one at a time.
    let storage_events = use_coroutine(move |mut events: UnboundedReceiver<StorageEvent>| async move {
        let saved = script::restore_workspace_snapshot().await;
        recovery_timed_out.set(
            saved
                .as_ref()
                .ok()
                .and_then(|value| value.get("recoveryTimedOut"))
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false),
        );
        let restorable = saved
            .ok()
            .and_then(|value| value.get("workspace").cloned())
            .and_then(|value| serde_json::from_value::<acorn_web::session::Workspace>(value).ok())
            .and_then(acorn_web::session::Workspace::restored);
        if let Some(mut checked) = restorable {
            // The baseline is what storage holds, so the first save persists validation results that changed on revalidation.
            let stored = StorageBaseline::from(&checked);
            checked.validations = ui::validate_files(
                checked
                    .files
                    .iter()
                    .filter(|file| checked.validations.contains_key(&file.path))
                    .cloned()
                    .collect(),
            )
            .await
            .into_iter()
            .map(|(path, result)| {
                (
                    path,
                    result.unwrap_or_else(|message| serde_json::json!({"valid": false, "error": message})),
                )
            })
            .collect();
            persisted.set(stored);
            // A sample or upload loaded while this restore was reading and revalidating stays; the saved copy then
            // serves only as the baseline for its first save.
            let untouched = *workspace.peek() == acorn_web::session::Workspace::default();
            if untouched {
                session.set(checked.content());
                workspace.set(checked);
            }
        }
        restored.set(true);
        // `remote` buckets restore from their manifests alone; their bodies are fetched again from the pinned commits.
        spawn(hydrate(workspace, session, persisted, body_fetches));
        while let Ok(event) = events.recv().await {
            sync.handle(event).await;
        }
    });
    use_effect(move || {
        if restored() {
            drop(workspace.read());
            storage_events.send(StorageEvent::Changed);
        }
    });
    use_future(move || async move {
        let mut channel = window_sync::subscribe(keys::MESSAGE_WORKSPACE);
        while let Ok(value) = channel.recv::<serde_json::Value>().await {
            if !restored() {
                continue;
            }

            let restored_workspace = serde_json::from_value::<acorn_web::session::Workspace>(value)
                .ok()
                .and_then(acorn_web::session::Workspace::restored);
            if let Some(next) = restored_workspace {
                if next.selected.is_some() || next.files.is_empty() {
                    let content = next.content();
                    if *session.peek() != content {
                        session.set(content);
                    }
                }
                if *workspace.peek() != next {
                    received.set(Some(next.clone()));
                    workspace.set(next);
                }
            }
        }
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage(keys::WORKSPACE_CHANGED);
        while let Ok(notice) = changes.recv::<serde_json::Value>().await {
            storage_events.send(StorageEvent::Notice(notice.as_str().unwrap_or_default().to_owned()));
        }
    });
    use_context_provider(|| Signal::new(None::<details::Detail>));
    use_context_provider(|| Signal::new(planning::bookmarks::Bookmarks::load()));
    let mut activity_bookmarks = use_context_provider(|| Signal::new(planning::bookmarks::ActivityBookmarks::load()));
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage(keys::BOOKMARKS_PORTFOLIO);
        while changes.recv::<serde_json::Value>().await.is_ok() {
            activity_bookmarks.set(planning::bookmarks::ActivityBookmarks::load());
        }
    });
    use_context_provider(|| Signal::new(geospatial_page::MapPins::default()));
    use_context_provider(|| Signal::new(geospatial_page::LocationIndexCache::default()));
    // Here rather than in the frame, so that Oakley's timers and answers under way never outlive what they write to.
    oakley::OakleyState::provide();
    // Here too, so that files opened on Home keep loading on every page.
    file_picker::FilePicker::provide(session, workspace);
    rsx! {
        document::Link {
            id: "app-favicon",
            rel: "icon",
            r#type: "image/svg+xml",
            href: asset!("/assets/generated/themes/dark/app-icon.svg"),
            "data-dark-icon": asset!("/assets/generated/themes/dark/app-icon.svg"),
            "data-grid-clu-icon": asset!("/assets/generated/themes/grid/app-icon-clu.svg"),
            "data-grid-neon-icon": asset!("/assets/generated/themes/grid/app-icon-neon.svg"),
            "data-grid-quorra-icon": asset!("/assets/generated/themes/grid/app-icon-quorra.svg"),
            "data-grid-rinzler-icon": asset!("/assets/generated/themes/grid/app-icon-rinzler.svg"),
            "data-grid-tron-icon": asset!("/assets/generated/themes/grid/app-icon.svg"),
            "data-light-icon": asset!("/assets/generated/themes/light/app-icon.svg"),
            "data-retro-icon": asset!("/assets/generated/themes/retro/app-icon.svg"),
            "data-uswds-icon": asset!("/assets/generated/themes/uswds/app-icon.svg"),
        }
        document::Link { rel: "license", title: "USWDS icon license", href: asset!("/assets/vendor/uswds.LICENSE") }
        document::Link { rel: "license", title: "Lucide icon license", href: asset!("/assets/vendor/lucide.LICENSE") }
        document::Link { rel: "license", title: "Devicon icon license", href: asset!("/assets/vendor/devicon.LICENSE") }
        document::Link { rel: "license", title: "Simple Icons license", href: asset!("/assets/vendor/simple-icons.LICENSE") }
        document::Link { rel: "license", title: "KaTeX license", href: asset!("/assets/vendor/katex.LICENSE") }
        document::Link { rel: "license", title: "Pikchr license", href: asset!("/assets/generated/pikchr/LICENSE") }
        document::Link { rel: "license", title: "Mermaid license", href: asset!("/assets/generated/mermaid/LICENSE") }
        document::Link { rel: "license", title: "RevealJS license", href: asset!("/assets/vendor/reveal.LICENSE") }
        document::Link { id: "app-stylesheet", rel: "stylesheet", href: asset!("/assets/app.css") }
        document::Script { src: asset!("/assets/debug-log.js") }
        document::Script { src: asset!("/assets/url-state.js") }
        document::Script { r#type: "module", src: asset!("/assets/window-sync.js") }
        document::Script { src: asset!("/assets/effects.js"), "data-worker": asset!("/assets/worker.js") }
        document::Script { src: asset!("/assets/details.js") }
        document::Script { src: asset!("/assets/carousel.js") }
        document::Script { src: asset!("/assets/remote.js") }
        document::Script { src: asset!("/assets/oakley-gaze.js") }
        document::Script { src: asset!("/assets/oakley-window.js") }
        document::Script { src: asset!("/assets/scroll-top.js") }
        document::Script { src: asset!("/assets/workspace-storage.js") }
        document::Script { src: asset!("/assets/dashboard-layout.js") }
        document::Script { src: asset!("/assets/graph.js"), "data-layout": asset!("/assets/graph-force.js") }
        document::Script { src: asset!("/assets/syntax.js"), "data-prism": asset!("/assets/vendor/prism.js") }
        document::Script { src: asset!("/assets/complexity-math.js"), "data-katex": asset!("/assets/generated/katex.min.js") }
        document::Script { src: asset!("/assets/generated/diagram.js"), "data-mermaid": asset!("/assets/generated/mermaid"), "data-pikchr": asset!("/assets/generated/pikchr") }
        document::Script { src: asset!("/assets/pikchr.js") }
        document::Script { src: asset!("/assets/mermaid.js") }
        if restored() {
            if recovery_timed_out() {
                div { class: "startup-recovery-warning error", role: "alert",
                    p { "Browser storage did not finish loading. Your saved data was left untouched, and this session cannot save changes. See Browser storage in Settings." }
                }
            }
            Router::<ui::FramedRoute> {}
        } else {
            main { class: "page", role: "status", "Restoring saved workspace…" }
        }
    }
}
/// Notification cards for bucket body fetches: progress while files arrive, then any files that stayed unavailable
/// until dismissed. Drawn first in the workspace's notification stack, so it follows the app theme and transient
/// notifications queue below it.
#[component]
fn FetchStatus() -> Element {
    let mut fetches = use_context::<BodyFetches>().0;
    let files = use_context::<Memo<FileSet>>();
    // A removed bucket takes its notice with it; the next bucket may reuse the prefix.
    use_effect(move || {
        let files = files.read();
        let stale = fetches.read().keys().any(|prefix| !files.buckets.contains_key(prefix));
        if stale {
            fetches.write().retain(|prefix, _| files.buckets.contains_key(prefix));
        }
    });
    let shown = fetches
        .read()
        .iter()
        .map(|(prefix, fetch)| (prefix.clone(), files.read().source_name(prefix), fetch.clone()))
        .collect::<Vec<_>>();
    rsx! {
        if !shown.is_empty() {
            div { class: "fetch-notifications", role: "status",
                for (prefix, name, fetch) in shown {
                    if fetch.completed < fetch.total {
                        {
                            let share = fetch.completed as f64 / fetch.total.max(1) as f64;
                            rsx! {
                                div { key: "{prefix}", class: "notification fetch-notification", "data-kind": "info",
                                    span { class: "notification-icon notification-icon-info", ui::Icon { name: "download" } }
                                    span { class: "fetch-notification-body",
                                        strong { "Fetching {name}" }
                                        span { class: "fetch-notification-detail", "{fetch.completed} of {fetch.total} files from its pinned commit" }
                                    }
                                    span { class: "notification-progress fetch-notification-progress", style: "transform:scaleX({share})" }
                                }
                            }
                        }
                    } else {
                        div { key: "{prefix}", class: "notification fetch-notification", "data-kind": "warning",
                            span { class: "notification-icon notification-icon-warning", ui::Icon { name: "alert" } }
                            span { class: "fetch-notification-body",
                                strong { "{fetch.unavailable.len()} files in {name} are unavailable" }
                                span { class: "fetch-notification-detail", "The bucket stays loaded; reload or refresh it to try again." }
                                details { class: "fetch-notification-files",
                                    summary { "Unavailable files" }
                                    ul {
                                        for (path, reason) in fetch.unavailable.clone() {
                                            li { key: "{path}", code { "{path}" } " {reason}" }
                                        }
                                    }
                                }
                            }
                            button { r#type: "button", "aria-label": "Dismiss unavailable files for {name}", onclick: move |_| { fetches.write().remove(&prefix); }, "Dismiss" }
                        }
                    }
                }
            }
        }
    }
}
/// Fetch the bodies restored buckets lack from their pinned commits, one bucket at a time, adding each bucket's bodies when it finishes.
///
/// Bodies of `remote` buckets that storage adopts count as stored, so saving neither hashes nor writes them; any other fetched body (as for
/// a kept bucket whose stored body went missing) is saved as usual. A file that cannot be read stays listed as unavailable, the bucket stays
/// loaded, and an edit made while the fetch ran is kept.
async fn hydrate(
    mut workspace: Signal<Workspace>,
    mut session: Signal<String>,
    mut persisted: Signal<StorageBaseline>,
    mut fetches: Signal<BTreeMap<String, BodyFetch>>,
) {
    let running = |prefix: &str| fetches.peek().get(prefix).is_some_and(|fetch| fetch.completed < fetch.total);
    let pending = workspace
        .peek()
        .bodies(BodyState::Pending)
        .into_iter()
        .filter(|bucket| !running(&bucket.prefix))
        .collect::<Vec<_>>();
    for bucket in pending {
        let prefix = bucket.prefix.clone();
        let scope = format!("{prefix}/");
        let total = bucket.entries.len();
        fetches.write().insert(
            prefix.clone(),
            BodyFetch {
                total,
                ..BodyFetch::default()
            },
        );
        let reported = prefix.clone();
        let keep = workspace
            .peek()
            .buckets
            .get(&prefix)
            .is_some_and(|held| held.storage != BucketStorage::Remote);
        let answer = script::hydrate_bucket(&bucket, keep, move |progress| {
            let completed = progress
                .get("completed")
                .and_then(serde_json::Value::as_u64)
                .and_then(|count| usize::try_from(count).ok())
                .unwrap_or(0);
            if let Some(fetch) = fetches.write().get_mut(&reported) {
                fetch.completed = completed.min(fetch.total.saturating_sub(1));
            }
        })
        .await
        .unwrap_or_default();
        let files = serde_json::from_value::<Vec<SuppliedFile>>(answer.get("files").cloned().unwrap_or_default()).unwrap_or_default();
        let reported_unavailable = answer
            .get("unavailable")
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .map(|item| {
                        let text = |key: &str| item.get(key).and_then(serde_json::Value::as_str).unwrap_or_default().to_owned();
                        (format!("{scope}{}", text("path")), text("reason"))
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        // Restored validation results are checked again against the fetched bodies, as restore does for stored ones.
        let checked = files
            .iter()
            .map(|file| SuppliedFile {
                path: format!("{scope}{}", file.path),
                content: Arc::clone(&file.content),
            })
            .filter(|file| workspace.peek().validations.contains_key(&file.path))
            .collect::<Vec<_>>();
        let contents = checked
            .iter()
            .map(|file| (file.path.clone(), Arc::clone(&file.content)))
            .collect::<BTreeMap<_, _>>();
        let validations = ui::validate_files(checked).await;
        let absent = {
            let current = workspace.peek();
            let present = current.files.iter().map(|file| file.path.as_str()).collect::<BTreeSet<_>>();
            files
                .iter()
                .map(|file| format!("{scope}{}", file.path))
                .filter(|path| !present.contains(path.as_str()))
                .collect::<Vec<_>>()
        };
        let adopted = script::adopt_workspace_files(&absent.iter().map(String::as_str).collect::<Vec<_>>())
            .await
            .unwrap_or_default()
            .into_iter()
            .collect::<BTreeSet<_>>();
        let next = workspace.peek().with_bodies(&bucket, files);
        let unavailable = match next {
            | Some(mut next) => {
                // A result applies only while the file still holds the body it was computed for.
                validations.into_iter().for_each(|(path, result)| {
                    let current = next
                        .files
                        .iter()
                        .any(|file| file.path == path && contents.get(&path).is_some_and(|content| Arc::ptr_eq(content, &file.content)));
                    if current {
                        next.validations.insert(
                            path,
                            result.unwrap_or_else(|message| serde_json::json!({"valid": false, "error": message})),
                        );
                    }
                });
                let baseline = persisted.peek().with_files(next.files.iter().filter(|file| adopted.contains(&file.path)));
                persisted.set(baseline);
                let content = next.content();
                if next.selected_file().is_some() && *session.peek() != content {
                    session.set(content);
                }
                workspace.set(next);
                reported_unavailable
            }
            // A bucket removed or refreshed meanwhile needs nothing; otherwise the bodies would exceed the workspace limits.
            | None => {
                let kept = workspace.peek().buckets.get(&prefix).is_some_and(|kept| kept.source == bucket.source);
                let reason = "Adding this file would exceed the workspace limits.";
                bucket
                    .entries
                    .iter()
                    .filter(|_| kept)
                    .map(|entry| (format!("{scope}{}", entry.path), reason.to_owned()))
                    .collect()
            }
        };
        if unavailable.is_empty() {
            fetches.write().remove(&prefix);
        } else {
            fetches.write().insert(
                prefix,
                BodyFetch {
                    completed: total,
                    total,
                    unavailable,
                },
            );
        }
    }
}
fn main() {
    // The operation worker loads this same payload; only a document hosts the interface.
    if js_sys::Reflect::has(&js_sys::global(), &"document".into()).unwrap_or(false) {
        script::report_panics();
        dioxus::launch(app);
    }
}
/// Compile the identifier patterns one type at a time, yielding between types. The first research index build
/// otherwise compiles them all in one go, which holds the main thread for about a second on slow tablets. An unknown
/// identifier tries every type, so it goes last, once each type's patterns are ready.
async fn warm_identifier_patterns() {
    for kind in PID::iter().filter(|kind| *kind != PID::Unknown).chain([PID::Unknown]) {
        let placeholder = Identifier { kind, value: "0".to_owned() };
        let _ = placeholder.normalized();
        let _ = script::yield_main_thread().await;
    }
}

#[cfg(test)]
mod tests;
