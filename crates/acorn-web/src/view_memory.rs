//! Page view choices kept in browser local storage: each tabbed page's last tab, the Portfolio view settings and the folder loader's skip list.
use js_sys::{Array, Function, Object, Reflect, JSON};
use wasm_bindgen::{JsCast, JsValue};

/// Local storage key holding folder loader settings, read by `effects.js` whenever a folder loads.
pub(crate) const LOADER_STORAGE: &str = "acorn.loader.v1";
/// Local storage key holding the Portfolio view settings.
pub(crate) const PORTFOLIO_STORAGE: &str = "acorn.portfolio.v1";
/// Largest saved value accepted; anything bigger is treated as corrupt.
const STORAGE_LIMIT: usize = 2048;
/// Local storage key holding the last selected tab of each tabbed page.
pub(crate) const TAB_STORAGE: &str = "acorn.tabs.v1";
fn method(storage: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(storage, &name.into())
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok())
}
/// Save `tab` as the last selected tab on `page`; storage failures are ignored.
pub(crate) fn remember(page: &str, tab: &str) {
    store(TAB_STORAGE, page, &tab.into());
}
/// Save a Portfolio view `setting`; storage failures are ignored.
pub(crate) fn remember_portfolio(setting: &str, value: &str) {
    store(PORTFOLIO_STORAGE, setting, &value.into());
}
/// Save the folder names skipped when loading folders; storage failures are ignored.
pub(crate) fn remember_skipped_folders(names: &[String]) {
    store(LOADER_STORAGE, "skippedFolders", &names.join(", ").into());
}
/// Tab last selected on `page`, if one was saved.
pub(crate) fn remembered(page: &str) -> Option<String> {
    Reflect::get(&saved(TAB_STORAGE), &page.into()).ok().and_then(|value| value.as_string())
}
/// Saved Portfolio view `setting` when it is one of `choices`, otherwise `fallback`.
pub(crate) fn remembered_portfolio(setting: &str, choices: &[&'static str], fallback: &'static str) -> &'static str {
    let saved = Reflect::get(&saved(PORTFOLIO_STORAGE), &setting.into())
        .ok()
        .and_then(|value| value.as_string());
    choices
        .iter()
        .copied()
        .find(|choice| saved.as_deref() == Some(*choice))
        .unwrap_or(fallback)
}
/// Saved skip list, or the defaults when none was saved.
pub(crate) fn remembered_skipped_folders() -> Vec<String> {
    let saved = Reflect::get(&saved(LOADER_STORAGE), &"skippedFolders".into())
        .ok()
        .and_then(|value| value.as_string());
    crate::workspace::skipped_folder_names(saved.as_deref().unwrap_or(acorn_web::util::constants::DEFAULT_SKIPPED_FOLDERS))
}
fn saved(key: &str) -> Object {
    storage()
        .and_then(|storage| method(&storage, "getItem").and_then(|get| get.call1(&storage, &key.into()).ok()))
        .and_then(|raw| raw.as_string())
        .filter(|raw| raw.len() <= STORAGE_LIMIT)
        .and_then(|raw| JSON::parse(&raw).ok())
        .filter(|value| value.is_object() && !Array::is_array(value))
        .and_then(|value| value.dyn_into::<Object>().ok())
        .unwrap_or_default()
}
fn storage() -> Option<JsValue> {
    Reflect::get(&js_sys::global(), &"localStorage".into()).ok().filter(JsValue::is_object)
}
fn store(key: &str, name: &str, value: &JsValue) {
    let values = saved(key);
    let json = Reflect::set(&values, &name.into(), value)
        .ok()
        .and_then(|_| JSON::stringify(&values).ok());
    let target = storage().and_then(|storage| method(&storage, "setItem").map(|set| (storage, set)));
    if let (Some(json), Some((storage, set))) = (json, target) {
        let _ = set.call2(&storage, &key.into(), &json.into());
    }
}
