//! What this browser keeps: the state of the saved workspace, and where each loaded source lives, shown on Home and in Settings.
//!
//! ACORN saves every loaded file in the browser's own storage for this site address. Nothing else holds a project created
//! from a template or an edit made here, so both places say so, and Settings can ask the browser to protect the data from
//! automatic deletion.
use crate::abbreviation::Abbreviated;
use crate::desktop_chat;
use crate::local_source::{self, LocalSource};
use crate::script;
use crate::ui::{storage_size, Icon, Route};
use acorn_web::session::{BucketStorage, Workspace};
use alloc::collections::BTreeMap;
use dioxus::prelude::*;
use serde_json::Value;

/// Whether the reader closed Home's note on saved data.
#[derive(Clone, Copy)]
pub(crate) struct SavedNoteHidden(pub(crate) Signal<bool>);
/// One loaded source with where its files live, as Settings lists it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SavedSource {
    /// Bytes this browser keeps for it.
    pub bytes: u64,
    /// Files loaded from it.
    pub count: usize,
    /// Source key: its top-level workspace folder, or empty for loose files.
    pub key: String,
    /// Visible name.
    pub name: String,
    /// Where the original is and what only this browser holds.
    pub place: String,
}
/// State of the browser storage that holds the workspace.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StorageStatus {
    /// Bytes of the saved workspace.
    pub bytes: usize,
    /// Whether the latest save failed.
    pub failed: bool,
    /// Whether the browser promised not to delete the data by itself; `None` where it cannot say.
    pub persistent: Option<bool>,
    /// Bytes the browser allows this site.
    pub quota: Option<u64>,
    /// Bytes the browser estimates this site uses.
    pub usage: Option<u64>,
}
impl From<&Value> for StorageStatus {
    fn from(value: &Value) -> Self {
        Self {
            bytes: value["bytes"].as_u64().and_then(|bytes| usize::try_from(bytes).ok()).unwrap_or_default(),
            failed: value["failed"] == true,
            persistent: value["persistent"].as_bool(),
            quota: value["quota"].as_u64(),
            usage: value["usage"].as_u64(),
        }
    }
}
impl StorageStatus {
    /// What the browser may do with the saved data, when it says.
    pub(crate) fn protection(self) -> Option<&'static str> {
        self.persistent.map(|persistent| match persistent {
            | true => "Protected: the browser keeps this data until you delete it.",
            | false => "Not protected: the browser may delete this data when disk space runs low or after a long time without a visit.",
        })
    }
}
/// What holds the saved data, as the interface names it.
fn place() -> &'static str {
    if desktop_chat::available() {
        "this app"
    } else {
        "this browser"
    }
}
/// Button that asks the browser not to delete saved data by itself, with the browser's answer; hidden where the browser cannot say or already agreed.
#[component]
pub(crate) fn ProtectData() -> Element {
    let mut status = use_context::<Signal<StorageStatus>>();
    let mut declined = use_signal(|| false);
    rsx! {
        if let Some(protection) = status().protection() { p { class: "small storage-protection", "{protection}" } }
        if status().persistent == Some(false) {
            div { class: "actions",
                button { r#type: "button", onclick: move |_| async move {
                    let granted = script::protect_storage().await.unwrap_or(false);
                    declined.set(!granted);
                    if let Ok(value) = script::refresh_storage_status().await {
                        status.set(StorageStatus::from(&value));
                    }
                }, Icon { name: "shield" } "Protect saved data" }
            }
            if declined() { p { role: "status", class: "status", "The browser declined. Browsers often agree after you bookmark or install this site. Until then, download a copy of anything you need to keep." } }
        }
    }
}
/// Local sources, then repository buckets. `kept` holds the bytes saved for each bucket; local files are always saved whole.
pub(crate) fn saved_sources(workspace: &Workspace, remembered: &[LocalSource], kept: &BTreeMap<String, u64>) -> Vec<SavedSource> {
    let local = local_source::loaded(workspace, remembered).into_iter().map(|source| SavedSource {
        bytes: source.bytes as u64,
        count: source.count,
        key: source.key,
        name: source.name,
        place: source.kind.place().to_owned(),
    });
    let buckets = workspace.bucket_list().into_iter().map(|(prefix, bucket)| {
        let count = workspace
            .files
            .iter()
            .filter(|file| workspace.source_for(&file.path).is_some_and(|(source, _)| source == &bucket.source))
            .count();
        let place = match bucket.storage {
            | BucketStorage::Cached => "Fetched files and your edits are saved here.",
            | BucketStorage::Remote => "Only the file list and your edits are saved here.",
            | BucketStorage::Saved => "A full copy and your edits are saved here.",
        };
        SavedSource {
            bytes: kept.get(&prefix).copied().unwrap_or_default(),
            count,
            name: workspace.source_name(&prefix),
            place: format!("Repository {}/{}. {place}", bucket.source.host, bucket.source.project),
            key: prefix,
        }
    });
    local.chain(buckets).collect()
}
/// Home's note on what is saved and where, which stays closed once closed, and a warning that cannot be closed while the
/// latest save has failed.
#[component]
pub(crate) fn SavedNote() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let mut hidden = use_context::<SavedNoteHidden>().0;
    let mut status = use_context::<Signal<StorageStatus>>();
    use_future(move || async move {
        if let Ok(value) = script::read_storage_status().await {
            status.set(StorageStatus::from(&value));
        }
    });
    let place = place();
    let loaded = saved_sources(&workspace.read(), &[], &BTreeMap::new()).len();
    let sources = match loaded {
        | 1 => "1 source".to_owned(),
        | count => format!("{count} sources"),
    };
    let saved = storage_size(status().bytes as u64);
    let (icon, role, tone) = match status().failed {
        | true => ("alert", "alert", "warning"),
        | false => ("database", "note", "info"),
    };
    rsx! {
        if status().failed || !hidden() { div { class: "saved-note", "data-tone": tone, role, "aria-label": "Saved data",
            Icon { name: icon }
            p {
                if status().failed { strong { "Not saved. " } "Your latest changes are open here but {place} could not save them. Download a copy from Settings." }
                else if loaded == 0 { "Files you open are saved in {place}, on this device only." }
                else { strong { "{sources} · {saved} saved in {place}. " } "Opening local files or a folder replaces what is loaded; buckets, templates and sample data are added to it." }
                " "
                Link { to: Route::Page { page: "settings".into() }, onclick: move |_| script::open_settings_section("browser-storage"), "See what is saved" }
            }
            if !status().failed {
                button { r#type: "button", class: "load-status-close", "aria-label": "Close saved data note", title: "Close", onclick: move |_| {
                    hidden.set(true);
                    script::set_saved_note_hidden(true);
                    script::focus_remote_entry();
                }, Icon { name: "x" } }
            }
        } }
    }
}
/// Every loaded source with where its files live, for Settings.
#[component]
pub(crate) fn SavedSources() -> Element {
    let workspace = use_context::<Signal<Workspace>>();
    let status = use_context::<Signal<StorageStatus>>();
    let kept = use_resource(move || async move {
        // Copied, not borrowed: a borrow held across the await below panics when a save sets the status meanwhile.
        let _saved = status();
        script::stored_bucket_bytes().await.unwrap_or_default()
    });
    let remembered = use_resource(move || async move {
        let _files = workspace.read().files.len();
        script::local_sources().await
    });
    let sources = saved_sources(
        &workspace.read(),
        remembered.read().as_deref().unwrap_or_default(),
        &kept.read().clone().unwrap_or_default(),
    );
    let place = place();
    rsx! {
        p { class: "small", Abbreviated { text: "ACORN saves what you load in {place}, for this site address on this device. Other browsers, profiles, private windows and devices do not see it, and clearing this site's data deletes it." } }
        if sources.is_empty() { p { class: "small muted", "No sources are loaded, so no files are saved." } }
        else {
            div { class: "table-scroll saved-sources",
                table { "aria-label": "Saved sources",
                    thead { tr { th { scope: "col", "Source" } th { scope: "col", "Where it lives" } th { scope: "col", "Files" } th { scope: "col", "Saved here" } } }
                    tbody { for source in sources {
                        tr { key: "{source.key}",
                            th { scope: "row", "{source.name}" }
                            td { Abbreviated { text: source.place } }
                            td { "{source.count}" }
                            td { "{storage_size(source.bytes)}" }
                        }
                    } }
                }
            }
        }
    }
}
