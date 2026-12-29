//! Page view choices kept in browser local storage: each tabbed page's last tab, the Portfolio view settings, the folder
//! loader's skip list and raw values such as Planning bookmarks.
use crate::script;
use acorn_schema::browser_storage;
use acorn_schema::util::constants::workspace::keys::{LAYOUT_TABS, SETTINGS_LOADER, SETTINGS_PORTFOLIO};
use acorn_schema::util::constants::workspace::storage::{LOADER_LIMIT, TEXT_LIMIT};
use js_sys::{Array, Function, Object, Reflect, JSON};
use wasm_bindgen::{JsCast, JsValue};

/// Remove the value saved under `key`; false when browser storage is unavailable or refuses.
pub(crate) fn forget(key: &str) -> bool {
    storage()
        .and_then(|storage| method(&storage, "removeItem").map(|remove| (storage, remove)))
        .is_some_and(|(storage, remove)| remove.call1(&storage, &key.into()).is_ok())
}
/// Every key in local storage.
fn keys() -> Vec<String> {
    let keys = storage().map(|storage| Object::keys(storage.unchecked_ref::<Object>()));
    keys.iter().flat_map(Array::iter).filter_map(|key| key.as_string()).collect()
}
fn method(storage: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(storage, &name.into())
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok())
}
/// Save `tab` as the last selected tab on `page`; storage failures are ignored.
pub(crate) fn remember(page: &str, tab: &str) {
    store(LAYOUT_TABS, page, &tab.into());
}
/// Save a Portfolio view `setting`; storage failures are ignored.
pub(crate) fn remember_portfolio(setting: &str, value: &str) {
    store(SETTINGS_PORTFOLIO, setting, &value.into());
}
/// Save `value` under `key` as is; storage failures are ignored.
pub(crate) fn remember_raw(key: &str, value: &str) {
    let target = storage().and_then(|storage| method(&storage, "setItem").map(|set| (storage, set)));
    if let Some((storage, set)) = target {
        let _ = set.call2(&storage, &key.into(), &value.into());
    }
}
/// Save the folder names skipped when loading folders; storage failures are ignored.
pub(crate) fn remember_skipped_folders(names: &[String]) {
    store(SETTINGS_LOADER, "skippedFolders", &names.join(", ").into());
}
/// Tab last selected on `page`, if one was saved.
pub(crate) fn remembered(page: &str) -> Option<String> {
    Reflect::get(&saved(LAYOUT_TABS), &page.into()).ok().and_then(|value| value.as_string())
}
/// Saved Portfolio view `setting` when it is one of `choices`, otherwise `fallback`.
pub(crate) fn remembered_portfolio(setting: &str, choices: &[&'static str], fallback: &'static str) -> &'static str {
    let saved = Reflect::get(&saved(SETTINGS_PORTFOLIO), &setting.into())
        .ok()
        .and_then(|value| value.as_string());
    choices
        .iter()
        .copied()
        .find(|choice| saved.as_deref() == Some(*choice))
        .unwrap_or(fallback)
}
/// Raw value saved under `key` when it is no longer than `limit` bytes.
pub(crate) fn remembered_raw(key: &str, limit: usize) -> Option<String> {
    storage()
        .and_then(|storage| method(&storage, "getItem").and_then(|get| get.call1(&storage, &key.into()).ok()))
        .and_then(|raw| raw.as_string())
        .filter(|raw| raw.len() <= limit)
}
/// Saved skip list, or the defaults when none was saved.
pub(crate) fn remembered_skipped_folders() -> Vec<String> {
    let saved = Reflect::get(&saved(SETTINGS_LOADER), &"skippedFolders".into())
        .ok()
        .and_then(|value| value.as_string());
    crate::workspace::skipped_folder_names(saved.as_deref().unwrap_or(acorn_web::util::constants::DEFAULT_SKIPPED_FOLDERS))
}
/// Note in the debug log each stored value that ACORN cannot use. Nothing is changed or removed.
pub(crate) fn report_problems() {
    let problems = browser_storage::problems(keys().into_iter(), |key| remembered_raw(key, usize::MAX));
    problems
        .into_iter()
        .for_each(|(key, problem)| script::debug_note(&format!("saved value {key} {problem}")));
}
fn saved(key: &str) -> Object {
    let limit = if key == SETTINGS_LOADER { LOADER_LIMIT } else { TEXT_LIMIT };
    remembered_raw(key, limit)
        .and_then(|raw| JSON::parse(&raw).ok())
        .filter(|value| value.is_object() && !Array::is_array(value))
        .and_then(|value| value.dyn_into::<Object>().ok())
        .unwrap_or_default()
}
/// Browser local storage; there is none where unit tests run.
fn storage() -> Option<JsValue> {
    cfg!(target_arch = "wasm32")
        .then(|| Reflect::get(&js_sys::global(), &"localStorage".into()).ok())
        .flatten()
        .filter(JsValue::is_object)
}
fn store(key: &str, name: &str, value: &JsValue) {
    let values = saved(key);
    let json = Reflect::set(&values, &name.into(), value)
        .ok()
        .and_then(|_| JSON::stringify(&values).ok());
    if let Some(json) = json.and_then(|json| json.as_string()) {
        remember_raw(key, &json);
    }
}
