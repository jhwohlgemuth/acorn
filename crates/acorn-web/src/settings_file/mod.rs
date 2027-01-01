//! Settings file: what people chose in this browser, exported to one file and imported in another.
//!
//! [`acorn_schema::browser_storage`] decides what the file holds and which values are valid. Files, bookmarks, searches, graph
//! views and tokens are never in it.
use crate::script;
use crate::ui::{read_local_file, Icon};
use crate::view_memory;
use acorn_schema::browser_storage::{SettingsFile, StoredValue};
use acorn_schema::util::constants::workspace::storage::SETTINGS_FILE_LIMIT;
use acorn_schema::validation::Validate;
use acorn_web::util::constants::ui::SETTINGS_FILE_NAME;
use alloc::collections::BTreeMap;
use dioxus::prelude::*;

/// Buttons that save the settings of this browser to a file and replace them with those in one.
#[component]
pub(crate) fn SettingsTransfer() -> Element {
    let mut error = use_signal(String::new);
    let mut imported = use_signal(|| None::<usize>);
    let mut import = move |result: Result<String, String>| {
        let applied = result.and_then(|text| imported_settings(&text)).and_then(|file| {
            let kept = replace_settings(&file.values()).then_some(file.unknown().len());
            kept.ok_or_else(|| "This browser could not save the settings, so they are unchanged. Check browser storage and retry.".into())
        });
        imported.set(applied.as_ref().ok().copied());
        error.set(applied.err().unwrap_or_default());
    };
    let left_out = match imported() {
        | None | Some(0) => String::new(),
        | Some(1) => " One value that this version does not know was left out.".into(),
        | Some(count) => format!(" {count} values that this version does not know were left out."),
    };
    rsx! {
        div { class: "settings-reset", role: "group", "aria-labelledby": "settings-transfer-title",
            div { class: "settings-reset-note", id: "settings-transfer-note",
                h3 { id: "settings-transfer-title", "Use these settings somewhere else" }
                p { "Export saves your theme, code colors, dashboard layout, selected tabs and what you chose in each page's Settings to a file. Import replaces those settings in this browser with the ones in a file." }
                p { class: "settings-reset-kept", Icon { name: "check" } "Your files, bookmarks, searches and repository tokens are never in the file." }
            }
            div { class: "actions",
                button { r#type: "button", "aria-describedby": "settings-transfer-note", onclick: move |_| {
                    script::download_result(&saved_settings().to_text(), SETTINGS_FILE_NAME, "application/json;charset=utf-8");
                }, "Export settings" }
                button { r#type: "button", "aria-describedby": "settings-transfer-note", onclick: move |_| script::choose_settings_file(), "Import settings" }
            }
            input { id: "settings-file", r#type: "file", hidden: true, accept: ".json,application/json", "aria-label": "Choose a settings file", onchange: move |event: FormEvent| async move {
                if let Some(file) = event.files().into_iter().next() {
                    import(read_local_file(file, SETTINGS_FILE_LIMIT).await);
                }
            } }
            if imported().is_some() {
                div { class: "settings-transfer-done",
                    p { role: "status", class: "status", "Settings imported. Reload the page to use them.{left_out}" }
                    button { r#type: "button", onclick: move |_| script::reload_page(), "Reload page" }
                }
            }
            if !error().is_empty() { p { role: "alert", class: "error", "{error}" } }
        }
    }
}
/// Settings in the text of a file, or why none of them can be imported.
fn imported_settings(text: &str) -> Result<SettingsFile, String> {
    let file = SettingsFile::read(text);
    match file.validate() {
        | Ok(()) => Ok(file),
        | Err(report) => {
            let problem = report.iter().next().map(|issue| issue.error.to_string());
            Err(format!("{} Your settings are unchanged.", problem.unwrap_or_default()))
        }
    }
}
/// Replace the settings in this browser with `values`; false when the browser refuses, which leaves its settings as they were.
fn replace_settings(values: &BTreeMap<&'static str, String>) -> bool {
    let stored = StoredValue::choices().filter_map(|stored| {
        let raw = view_memory::remembered_raw(stored.key, usize::MAX);
        raw.map(|raw| (stored.key, raw))
    });
    let before = stored.collect::<BTreeMap<_, _>>();
    let is_replaced = store(values);
    if !is_replaced {
        store(&before);
    }
    is_replaced
}
/// Settings saved in this browser. A value that could not be imported again is left out.
fn saved_settings() -> SettingsFile {
    let values = StoredValue::choices().filter_map(|stored| {
        let raw = view_memory::remembered_raw(stored.key, SETTINGS_FILE_LIMIT);
        let kept = raw.and_then(|raw| stored.accept(&stored.value(&raw)).ok());
        kept.map(|raw| (stored.key, raw))
    });
    SettingsFile::new(&values.collect())
}
/// Store exactly `values` and say whether the browser kept them all.
fn store(values: &BTreeMap<&'static str, String>) -> bool {
    // Everything is removed first, so the old and new values never have to fit together.
    let refused = StoredValue::choices().filter(|stored| !view_memory::forget(stored.key)).count();
    values.iter().for_each(|(key, raw)| view_memory::remember_raw(key, raw));
    let is_kept = |(key, raw): (&&str, &String)| view_memory::remembered_raw(key, usize::MAX).as_ref() == Some(raw);
    refused == 0 && values.iter().all(is_kept)
}
#[cfg(test)]
mod tests;
