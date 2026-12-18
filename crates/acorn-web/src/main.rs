//! ACORN's Dioxus browser composition root
extern crate alloc;
pub(crate) use acorn_web::media;
use acorn_web::session::{FileSet, StorageBaseline, StoredChanges};
pub(crate) use acorn_web::url_intent;
use dioxus::prelude::*;

mod assistant;
mod bot;
mod dashboard;
mod desktop_chat;
mod details;
mod geospatial_page;
mod graph_view;
mod host;
mod icon;
mod label;
mod local_source;
mod location;
mod planning;
mod research_graph;
mod results;
mod sample;
mod script;
mod skill;
mod snapshot;
mod software;
mod syntax;
mod tabs;
mod ui;
mod view_memory;
mod window_sync;
mod workspace;

#[derive(Clone, Copy)]
struct RecoveryTimedOut(Signal<bool>);
fn app() -> Element {
    let mut session = use_context_provider(|| Signal::new(String::new()));
    let mut url_entry = use_context_provider(|| Signal::new(None::<url_intent::UrlEntry>));
    use_context_provider(ui::ToolSessions::new);
    let initially_collapsed = js_sys::Reflect::get(&js_sys::global(), &"acornInitialSidebarCollapsed".into())
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    use_context_provider(|| Signal::new(initially_collapsed));
    let saved_oakley_hidden = js_sys::Reflect::get(&js_sys::global(), &"acornInitialOakleyHidden".into())
        .ok()
        .and_then(|value| value.as_bool());
    let initially_oakley_hidden = desktop_chat::initially_hidden(saved_oakley_hidden, desktop_chat::available());
    use_context_provider(|| desktop_chat::OakleyHidden(Signal::new(initially_oakley_hidden)));
    let mut workspace = use_context_provider(|| Signal::new(acorn_web::session::Workspace::default()));
    // Views derived from files alone read this memo, so selection and validation changes do not rebuild them.
    let file_set = use_memo(move || FileSet::from(&*workspace.read()));
    use_context_provider(|| file_set);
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
    let mut storage_status = use_context_provider(|| Signal::new((0_usize, false, None::<u64>, None::<u64>)));
    let mut restored = use_signal(|| false);
    let mut skip_save = use_signal(|| false);
    // What storage last persisted, so each save sends only what changed and skips saves that would persist nothing.
    let mut persisted = use_signal(StorageBaseline::default);
    let mut recovery_timed_out = use_context_provider(|| RecoveryTimedOut(Signal::new(false))).0;
    use_future(move || async move {
        let mut channel = script::url_entry_channel();
        while let Ok(entry) = channel.recv::<url_intent::UrlEntry>().await {
            url_entry.set(Some(entry));
        }
    });
    use_future(move || async move {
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
            session.set(checked.content());
            persisted.set(stored);
            workspace.set(checked);
        }
        restored.set(true);
    });
    use_effect(move || {
        if restored() {
            let current = workspace.read();
            if *skip_save.peek() {
                skip_save.set(false);
            } else if let Some(update) = current.storage_update(&persisted.peek()) {
                // Other windows reload from storage after the change notice, so no full snapshot is broadcast.
                let evaluator = script::save_workspace(&update);
                let baseline = StorageBaseline::from(&*current);
                spawn(async move {
                    let first = evaluator.await;
                    let incomplete = first
                        .as_ref()
                        .is_ok_and(|status| status.get("incomplete") == Some(&serde_json::Value::Bool(true)));
                    // Storage lacks a baseline for this update, so the workspace is sent again in full.
                    let (result, baseline) = if incomplete {
                        let latest = workspace.peek();
                        let full = latest.storage_update(&StorageBaseline::default()).unwrap_or_default();
                        let latest_baseline = StorageBaseline::from(&*latest);
                        drop(latest);
                        (script::save_workspace(&full).await, latest_baseline)
                    } else {
                        (first, baseline)
                    };
                    if let Ok(status) = result {
                        storage_status.set(ui::parse_storage_status(&status));
                        if status.get("newFailure") == Some(&serde_json::Value::Bool(true)) {
                            persisted.set(StorageBaseline::default());
                            script::notify_workspace_save_failure("Workspace saving stopped. Browser storage may be full, unavailable, or changed in another tab. Your current session remains open.");
                        } else {
                            persisted.set(baseline);
                            script::notify_workspace_changed();
                        }
                    }
                });
            }
        }
    });
    use_future(move || async move {
        let mut channel = window_sync::subscribe("acorn.workspace.live.v1");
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
                    skip_save.set(true);
                    workspace.set(next);
                }
            }
        }
    });
    use_future(move || async move {
        let mut changes = window_sync::subscribe_storage("acorn.workspace.changed.v1");
        while let Ok(notice) = changes.recv::<serde_json::Value>().await {
            // Storage answers with only the records another window wrote when this window holds the revision it replaced, and otherwise with a full snapshot (`null` once storage is cleared).
            let restored = script::restore_workspace_changes(notice.as_str().unwrap_or_default()).await;
            let mut answer = match restored {
                | Ok(serde_json::Value::Object(object)) => object,
                | _ => serde_json::Map::new(),
            };
            let full = answer.remove("full");
            let delta = serde_json::from_value::<StoredChanges>(serde_json::Value::Object(answer)).ok();
            // Changes apply on top of this window's workspace only while it holds nothing unsaved; otherwise local edits would count as stored.
            let unsaved = workspace.peek().storage_update(&persisted.peek()).is_some();
            let applied = delta
                .filter(|_| !unsaved)
                .and_then(|changes| workspace.peek().with_stored_changes(changes));
            let saved = match (&applied, full) {
                | (Some(_), _) => Ok(serde_json::Value::Bool(true)),
                | (None, Some(full)) => Ok(full),
                | (None, None) => script::restore_saved_workspace().await,
            };
            let next = applied.or_else(|| {
                saved
                    .as_ref()
                    .ok()
                    .and_then(|value| serde_json::from_value::<acorn_web::session::Workspace>(value.clone()).ok())
                    .and_then(acorn_web::session::Workspace::restored)
            });
            if let Some(next) = next {
                if next.selected.is_some() || next.files.is_empty() {
                    let content = next.content();
                    if *session.peek() != content {
                        session.set(content);
                    }
                }
                persisted.set(StorageBaseline::from(&next));
                if *workspace.peek() != next {
                    skip_save.set(true);
                    workspace.set(next);
                }
            } else if matches!(saved, Ok(serde_json::Value::Null)) {
                persisted.set(StorageBaseline::default());
                session.set(String::new());
                let empty = acorn_web::session::Workspace::default();
                if *workspace.peek() != empty {
                    skip_save.set(true);
                    workspace.set(empty);
                }
            }
        }
    });
    use_context_provider(|| Signal::new(None::<details::Detail>));
    use_context_provider(|| Signal::new(geospatial_page::MapPins::default()));
    use_context_provider(|| Signal::new(geospatial_page::LocationIndexCache::default()));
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
        document::Link { rel: "license", title: "Pikchr license", href: asset!("/assets/vendor/pikchr/LICENSE") }
        document::Link { id: "app-stylesheet", rel: "stylesheet", href: asset!("/assets/app.css") }
        document::Script { src: asset!("/assets/url-state.js") }
        document::Script { r#type: "module", src: asset!("/assets/window-sync.js") }
        document::Script { src: asset!("/assets/effects.js"), "data-worker": asset!("/assets/worker.js") }
        document::Script { src: asset!("/assets/details.js") }
        document::Script { src: asset!("/assets/carousel.js") }
        document::Script { src: asset!("/assets/remote.js") }
        document::Script { src: asset!("/assets/workspace-storage.js") }
        document::Script { src: asset!("/assets/dashboard-layout.js") }
        document::Script { src: asset!("/assets/graph.js"), "data-layout": asset!("/assets/graph-force.js") }
        document::Script { src: asset!("/assets/syntax.js"), "data-prism": asset!("/assets/vendor/prism.js") }
        document::Script { src: asset!("/assets/complexity-math.js"), "data-katex": asset!("/assets/vendor/katex.min.js") }
        document::Script { src: asset!("/assets/pikchr.js"), "data-pikchr": asset!("/assets/vendor/pikchr") }
        if restored() {
            if recovery_timed_out() {
                div { class: "startup-recovery-warning error", role: "alert",
                    p { "Browser storage did not finish loading. Your saved data was left untouched, and this session cannot save changes. See Browser storage in Settings." }
                }
            }
            Router::<ui::Route> {}
        } else {
            main { class: "page", role: "status", "Restoring saved workspace…" }
        }
    }
}
fn main() {
    // The operation worker loads this same payload; only a document hosts the interface.
    if js_sys::Reflect::has(&js_sys::global(), &"document".into()).unwrap_or(false) {
        dioxus::launch(app);
    }
}

#[cfg(test)]
mod tests;
