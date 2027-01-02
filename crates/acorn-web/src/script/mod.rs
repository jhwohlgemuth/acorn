//! Audited JavaScript execution for the browser document.
//!
//! Every page-origin `document::eval` call belongs here. Other Rust modules call
//! a named function with a declared fire, query, or channel result shape.
//! Short JavaScript bodies use `js!`, which serializes placeholders as JSON
//! values and rejects placeholders in strings, templates, comments, regexes,
//! and identifier fragments. Bodies over 240 UTF-8 bytes use `js_file!` and
//! live in `assets/scripts/`, taking one `__acornArgs` JSON value.
//!
//! The default-off `js-lint` feature parses both macro forms with OxC at
//! compile time. A host test also checks the catalog and `window.acorn*` names
//! against their defining assets. Parsing and name checks do not type-check
//! browser APIs or prove that they are available at runtime.
// This module is the sole owner of browser evaluation; all callers use named scripts.
#![allow(clippy::disallowed_methods)]
use crate::assistant::fixes::FileFixes;
use crate::identifier_lookup::{Lookup, Replies};
use crate::local_source::{LocalSource, RefreshedFolder};
use crate::workspace::BucketHistory;
use acorn_macros::{js, js_file};
use acorn_schema::util::constants::workspace::keys::{
    APPEARANCE_OAKLEY, APPEARANCE_OAKLEY_DOCK, STATE_OAKLEY_HIDDEN, STATE_OAKLEY_NOTICES, STATE_SAVED_NOTE_HIDDEN, STATE_SIDEBAR_CLOSED,
    WORKSPACE_CHANGED,
};
use acorn_web::deck::DeckImages;
use acorn_web::geospatial::LocationIndex;
use acorn_web::session::{BucketEntries, SuppliedFile, Workspace};
use acorn_web::util::constants::presentation::PREVIEW_IMAGE_WIDTH;
use alloc::collections::{BTreeMap, BTreeSet};
use core::convert::identity;
use core::future::Future;
use dioxus::prelude::{document, spawn};
use serde::de::DeserializeOwned;

#[cfg(all(test, feature = "js-lint", not(target_arch = "wasm32")))]
mod lint;

/// Diagnostic name for a browser script event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct EventName(String);
impl AsRef<str> for EventName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
impl EventName {
    /// Run the named browser script and log failures against this event.
    pub(crate) fn fire(self, source: Result<String, serde_json::Error>) {
        fire(self, source);
    }
}
impl<const N: usize> From<[&str; N]> for EventName {
    fn from(parts: [&str; N]) -> Self {
        Self(parts.join("_"))
    }
}
/// Record bodies fetched for `remote` buckets at `paths` as already stored, so saving does not hash or write them again.
///
/// Returns the paths storage adopted: those of `remote` buckets whose verified body it holds.
pub(crate) async fn adopt_workspace_files(paths: &[&str]) -> Result<Vec<String>, String> {
    query("adopt_workspace_files", js!("return await window.acornWorkspaceStorage.adopt({paths})")).await
}
pub(crate) async fn ask_desktop(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "ask_desktop",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('ask', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
/// Sends one request to the user-configured assistant service through ACORN Desktop; `Ok` holds `{status, body}`.
pub(crate) async fn ask_desktop_service(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("ask_desktop_service", js_file!("assistant-desktop.js", ()));
    native_reply(eval, request).await
}
/// Sends one request to the user-configured assistant service; `Ok` holds `{status, body}`.
pub(crate) async fn ask_service(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("ask_service", js_file!("assistant-fetch.js", ()));
    native_reply(eval, request).await
}
pub(crate) async fn bot_status() -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value,String>>("bot_status", js!("await new Promise(resolve => setTimeout(resolve, 1000)); try { return {Ok: await window.acornBot.control({kind:'status'})}; } catch { return {Err:'Bot status unavailable'}; }")).await.and_then(identity)
}
fn bound_channel(name: &'static str, source: Result<String, serde_json::Error>) -> document::Eval {
    match source {
        | Ok(source) => document::eval(&source),
        | Err(error) => {
            tracing::warn!(script = name, %error, "Browser channel serialization failed");
            document::eval("throw new Error('Browser channel serialization failed')")
        }
    }
}
pub(crate) fn cancel_desktop_ask() {
    EventName::from(["cancel", "desktop", "ask"]).fire(js!("window.__TAURI__.core.invoke('cancel_ask')"));
}
pub(crate) fn cancel_remote_file_load() {
    EventName::from(["cancel", "remote", "file", "load"]).fire(js!("window.acornRemote?.file.cancel()"));
}
pub(crate) fn cancel_remote_load() {
    EventName::from(["cancel", "remote", "load"]).fire(js!("window.acornRemote?.cancel()"));
}
pub(crate) fn cancel_service_ask() {
    EventName::from(["cancel", "service", "ask"]).fire(js!("window.acornOakley?.abort()"));
}
/// Index of the slide the carousel inside element `id` shows; 0 when there is none.
pub(crate) async fn carousel_index(id: &str) -> Result<usize, String> {
    query("carousel_index", js!("return window.acornCarousel?.index({id}) ?? 0;")).await
}
pub(crate) fn change_editor_font_size(id: &'static str, change: i8) {
    EventName::from(["change", "editor", "font", "size"]).fire(js!("window.acornEditors?.changeFontSize({id}, {change})"));
}
pub(crate) fn choose_grid_accent(accent: &str) {
    EventName::from(["choose", "grid", "accent"]).fire(js!("window.acornChrome?.theme.chooseAccent({accent})"));
}
/// Let the reader choose a settings file, also the one chosen last.
pub(crate) fn choose_settings_file() {
    EventName::from(["choose", "settings", "file"]).fire(js!(
        "const picker = document.getElementById('settings-file'); if (picker) { picker.value = ''; picker.click(); }"
    ));
}
pub(crate) fn choose_syntax_theme(theme: &str) {
    EventName::from(["choose", "syntax", "theme"]).fire(js!("window.acornChrome?.theme.chooseSyntax({theme})"));
}
pub(crate) fn choose_theme(mode: &str) {
    EventName::from(["choose", "theme"]).fire(js!("window.acornChrome?.theme.choose({mode})"));
}
/// Delete the reader's data and say whether the workspace, what was loaded from repositories, and traces of the files are gone.
pub(crate) async fn clear_app_data() -> Result<(bool, bool, bool), String> {
    query("clear_app_data", js_file!("clear-app-data.js", ())).await
}
pub(crate) async fn clear_appearance() -> Result<bool, String> {
    query("clear_appearance", js_file!("clear-appearance.js", ())).await
}
pub(crate) fn clear_code_link() {
    EventName::from(["clear", "code", "link"]).fire(js!("window.acornUrl.setParameters('code', null)"));
}
pub(crate) async fn clear_credential() -> Result<bool, String> {
    query("clear_credential", js!("return window.acornRemote?.clearCredential() ?? false")).await
}
/// Forget the files chosen in a file control, so choosing the same ones again reads them again.
pub(crate) fn clear_file_picker(id: &str) {
    EventName::from(["clear", "file", "picker"]).fire(js!("const picker = document.getElementById({id}); if (picker) picker.value = '';"));
}
pub(crate) fn clear_remote_history() {
    EventName::from(["clear", "remote", "history"]).fire(js!("window.acornRemote?.history.clear()"));
}
pub(crate) async fn clear_remote_history_counts() -> Result<(usize, usize), String> {
    query("clear_remote_history_counts", js!("window.acornRemote?.history.clear(); const history = window.acornRemote?.history.read(); return [history?.repositories.length ?? 0, history?.refs.length ?? 0];")).await
}
pub(crate) fn clear_template_link() {
    EventName::from(["clear", "template", "link"]).fire(js!("window.acornUrl.setParameters('template', null)"));
}
pub(crate) async fn clear_workspace_credential(url: &str) -> Result<bool, String> {
    query("clear_workspace_credential", js!("const removed = window.acornRemote?.clearCredential({url}) ?? false; const field = document.getElementById('repository-token'); if (field) field.value = ''; return removed;")).await
}
/// Close the list of dashboard tiles and return focus to the button that opened it.
pub(crate) fn close_dashboard_catalog() {
    EventName::from(["close", "dashboard", "catalog"]).fire(js!(
        "document.getElementById('dashboard-catalog')?.close(); ['.dashboard-empty-add','.dashboard-add','.dashboard-settings>summary'].map(name => document.querySelector(name)).find(control => control?.checkVisibility())?.focus()"
    ));
}
pub(crate) fn close_details(restore_focus: bool) {
    EventName::from(["close", "details"]).fire(js!("window.acornDetails?.close({restore_focus})"));
}
pub(crate) fn close_details_default() {
    EventName::from(["close", "details", "default"]).fire(js!("window.acornDetails?.close()"));
}
/// Close the drone image picker and return focus to the button that opened it.
pub(crate) fn close_drone_image(trigger: &str) {
    EventName::from(["close", "drone", "image"]).fire(js!(
        "document.getElementById('drone-image-dialog')?.close(); document.getElementById({trigger})?.focus()"
    ));
}
/// Close the window that holds only Oakley's chat.
pub(crate) fn close_oakley_window() {
    EventName::from(["close", "oakley", "window"]).fire(js!("window.acornOakleyWindow?.close()"));
}
/// Close the source-name dialog and return focus to the element `trigger`.
/// Close the presentation dialog, then return focus: nothing behind an open modal dialog can take it.
pub(crate) fn close_presentation(trigger: &str) {
    EventName::from(["close", "presentation"]).fire(js!(
        "document.getElementById('presentation-dialog')?.close(); document.getElementById({trigger})?.focus()"
    ));
}
/// Close the dialog that asks before a source is deleted, and return focus to the element `trigger`.
/// Close the file dialog, then two frames later, when the page is redrawn, focus `trigger` or else the file list.
pub(crate) fn close_file_dialog(trigger: &str) {
    EventName::from(["close", "file", "dialog"]).fire(js!(
        "document.getElementById('file-dialog')?.close(); const id = {trigger}; requestAnimationFrame(() => requestAnimationFrame(() => (document.getElementById(id) ?? document.querySelector('.loaded-tree > summary'))?.focus()))"
    ));
}
pub(crate) fn close_remove_source(trigger: &str) {
    EventName::from(["close", "remove", "source"]).fire(js!(
        "document.getElementById('remove-source-dialog')?.close(); document.getElementById({trigger})?.focus()"
    ));
}
pub(crate) fn close_source_name(trigger: &str) {
    EventName::from(["close", "source", "name"]).fire(js!(
        "document.getElementById('source-name-dialog')?.close(); document.getElementById({trigger})?.focus()"
    ));
}
pub(crate) async fn control_bot(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "control_bot",
        js!("try { return {Ok: await window.acornBot.control({request})}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) fn copy_text(text: &str) {
    EventName::from(["copy", "text"]).fire(js!("window.acornCopy({text})"));
}
pub(crate) async fn credential_status() -> Result<String, String> {
    query("credential_status", js!("if (!window.acornRemote) await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, {once:true})); return window.acornRemote.credentialStatus();")).await
}
/// Whether the debug log panel is showing; false until its script has loaded.
pub(crate) async fn debug_log_shown() -> Result<bool, String> {
    query("debug_log_shown", js!("return window.acornDebugLog?.shown() ?? false;")).await
}
/// Add `message` to the debug log, which shows it when turned on in Settings.
pub(crate) fn debug_note(message: &str) {
    EventName::from(["debug", "note"]).fire(js!(
        "if (!window.acornDebugLog) await new Promise(resolve => window.addEventListener('acorn-debug-log-ready', resolve, {once:true}));
    window.acornDebugLog.record('app', {message});"
    ));
}
/// Accept or decline the suggested fix that the editor's navigation bar shows.
pub(crate) fn decide_editor_fix(id: &'static str, accepted: bool) {
    EventName::from(["decide", "editor", "fix"]).fire(js!("window.acornEditors?.decideFix({id}, {accepted})"));
}
pub(crate) async fn delete_desktop_credential(scope: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("delete_desktop_credential", js_file!("desktop-credential-delete.js", ()));
    native_reply(eval, scope).await
}
pub(crate) async fn desktop_apply_graduation(id: u64) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_apply_graduation", js!("try { return {Ok: await window.__TAURI__.core.invoke('apply_graduation', { id: {id}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_apply_intake(id: u64, sha256: &str) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_apply_intake", js!("try { return {Ok: await window.__TAURI__.core.invoke('apply_intake', { id: {id}, sha256: {sha256}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_companion_status() -> Result<String, String> {
    query::<Result<String, String>>(
        "desktop_companion_status",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('companion_status')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn desktop_credential_status(scope: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("desktop_credential_status", js_file!("desktop-credential-status.js", ()));
    native_reply(eval, scope).await
}
pub(crate) async fn desktop_daemon_service(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_daemon_service", js!("try { return {Ok: await window.__TAURI__.core.invoke('control_daemon_service', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_discard_report(id: u64) -> Result<(), String> {
    query::<Result<(), String>>(
        "desktop_discard_report",
        js!(
            "try { return {Ok: await window.__TAURI__.core.invoke('discard_report', { id: {id} })}; } catch (error) { return {Err: String(error)}; }"
        ),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn desktop_export_intake_review(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_export_intake_review", js!("try { return {Ok: await window.__TAURI__.core.invoke('export_intake_review', { request: {request}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_gather_remote(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_gather_remote", js!("try { return {Ok: await window.__TAURI__.core.invoke('gather_remote', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_inspect_graduation() -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>(
        "desktop_inspect_graduation",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('inspect_graduation')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn desktop_inspect_intake(batch_id: &str) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_inspect_intake", js!("try { return {Ok: await window.__TAURI__.core.invoke('inspect_intake', { batchId: {batch_id} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_list_reports() -> Result<Vec<serde_json::Value>, String> {
    query::<Result<Vec<serde_json::Value>, String>>(
        "desktop_list_reports",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('list_reports')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn desktop_mcp(operation: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("desktop_mcp", js_file!("desktop-mcp.js", ()));
    native_reply(eval, operation).await
}
pub(crate) async fn desktop_mcp_bundle() -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_mcp_bundle", js!("try { return {Ok: await window.__TAURI__.core.invoke('save_mcp_bundle', { consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_model_config(target: &str) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_model_config", js!("try { return {Ok: await window.__TAURI__.core.invoke('prepare_model_config', { target: {target} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_model_metadata(request: &serde_json::Value, import: bool) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_model_metadata", js!("try { return {Ok: await window.__TAURI__.core.invoke('model_metadata', { request: {request}, import: {import}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_prepare_report(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_prepare_report", js!("try { return {Ok: await window.__TAURI__.core.invoke('prepare_report', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_preview_delivery(scope: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_preview_delivery", js!("try { return {Ok: await window.__TAURI__.core.invoke('preview_delivery', { credentialScope: {scope} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_provision_bot(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_provision_bot", js!("try { return {Ok: await window.__TAURI__.core.invoke('provision_bot', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_provision_runner(request: &serde_json::Value, preview: bool) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_provision_runner", js!("try { return {Ok: await window.__TAURI__.core.invoke('provision_runner', { request: {request}, preview: {preview} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_publish_report(id: u64, sha256: &str) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_publish_report", js!("try { return {Ok: await window.__TAURI__.core.invoke('publish_report', { id: {id}, sha256: {sha256}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_renderer_status() -> Result<bool, String> {
    query(
        "desktop_renderer_status",
        js!("return await window.__TAURI__.core.invoke('renderer_status')"),
    )
    .await
}
pub(crate) async fn desktop_review_graduation(id: u64, accepted: &[String]) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_review_graduation", js!("try { return {Ok: await window.__TAURI__.core.invoke('review_graduation', { id: {id}, accepted: {accepted} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_review_model_config(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_review_model_config", js!("try { return {Ok: await window.__TAURI__.core.invoke('review_model_config', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_reviewed_intake(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_reviewed_intake", js!("try { return {Ok: await window.__TAURI__.core.invoke('reviewed_intake', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_save_report(id: u64) -> Result<bool, String> {
    query::<Result<bool, String>>(
        "desktop_save_report",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('save_report', { id: {id} })}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn desktop_send_delivery(id: u64, ids: &[String]) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_send_delivery", js!("try { return {Ok: await window.__TAURI__.core.invoke('send_delivery', { id: {id}, callbackIds: {ids}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_server(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_server", js!("try { return {Ok: await window.__TAURI__.core.invoke('control_server', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_stage_intake() -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_stage_intake", js!("try { return {Ok: await window.__TAURI__.core.invoke('stage_intake', { consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_stage_remote_intake(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("desktop_stage_remote_intake", js!("try { return {Ok: await window.__TAURI__.core.invoke('stage_remote_intake', { request: {request}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_suggest_fixes(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_suggest_fixes", js!("try { return {Ok: await window.__TAURI__.core.invoke('suggest_fixes', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn desktop_transfer(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("desktop_transfer", js!("try { return {Ok: await window.__TAURI__.core.invoke('reviewed_transfer', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) fn details_channel() -> document::Eval {
    bound_channel("details_channel", js!("if (!window.acornDetails) await new Promise(resolve => window.addEventListener('acorn-details-ready', resolve, {once:true})); window.acornDetails.connect(count => dioxus.send(count)); await dioxus.recv();"))
}
/// How many times the details drawer has been asked to open.
pub(crate) async fn details_requests() -> Result<u64, String> {
    query("details_requests", js!("return window.acornDetails?.requests() ?? 0;")).await
}
pub(crate) fn discard_desktop_export(id: u64) {
    EventName::from(["discard", "desktop", "export"]).fire(js!("window.__TAURI__.core.invoke('discard_export', {id: {id}})"));
}
pub(crate) fn disconnect_bot() {
    EventName::from(["disconnect", "bot"]).fire(js!("window.acornBot?.control({kind:'disconnect'}).catch(() => {})"));
}
pub(crate) fn disconnect_map() {
    EventName::from(["disconnect", "map"]).fire(js!("window.acornMap?.disconnect()"));
}
/// Save a workspace file under its own name; an image or PDF is saved as its bytes, whichever form `content` holds them in.
pub(crate) fn download_file(content: &str, filename: &str, mime: &str) {
    let args = (content, filename, mime);
    EventName::from(["download", "file"]).fire(js!(
        "const [content, filename, mime] = {args}; window.acornDownloadFile(content, filename, mime)"
    ));
}
pub(crate) fn download_project(files: &[SuppliedFile]) {
    EventName::from(["download", "project"]).fire(js_file!("download-project.js", files));
}
pub(crate) fn download_result(content: &str, filename: &str, mime: &str) {
    let args = (content, filename, mime);
    EventName::from(["download", "result"]).fire(js!(
        "const [content, filename, mime] = {args}; window.acornDownload(content, filename, mime)"
    ));
}
pub(crate) fn download_skill_definition(content: &str) {
    EventName::from(["download", "skill", "definition"]).fire(js!("window.acornDownload({content}, 'SKILL.md', 'text/plain;charset=utf-8')"));
}
pub(crate) fn download_skill_folder(base: &str, version: &str, id: &str) {
    let args = (base, version, id);
    EventName::from(["download", "skill", "folder"]).fire(js!("const [base, version, id] = {args}; window.acornSkill.download(base, version, id)"));
}
pub(crate) fn download_workflow_prompt(prompt: &str, filename: &str) {
    let args = (prompt, filename, "text/plain;charset=utf-8");
    EventName::from(["download", "workflow", "prompt"]).fire(
        js!("const [prompt, filename, mime] = {args}; window.acornDownload(prompt, filename, mime); document.querySelectorAll('.workflow-menu[open]').forEach(menu => menu.removeAttribute('open'))"),
    );
}
/// Download the open workspace as JSON, with image and PDF asset references written out as `data:` URLs.
pub(crate) fn download_workspace(workspace: &Workspace) {
    EventName::from(["download", "workspace"]).fire(js!(
        "const value = {workspace}; window.acornDownload(JSON.stringify(await (window.acornAssets?.inline(value) ?? value)), 'acorn-workspace.json')"
    ));
}
/// Positions a reader drags projects between in the presentation dialog, as `(from, to)`; it also animates every change to
/// the list.
pub(crate) fn drag_presentation_sources() -> document::Eval {
    bound_channel("drag_presentation_sources", js_file!("drag-presentation-sources.js", ()))
}
/// Draw a Pikchr or Mermaid source as a standalone SVG.
pub(crate) async fn draw_diagram(language: &str, source: &str) -> Result<String, String> {
    let args = (language, source);
    query::<Result<String, String>>("draw_diagram", js_file!("draw-diagram.js", args))
        .await
        .and_then(identity)
}
/// What people do to the dashboard's tiles while they edit, sent as [`EditEvent`](crate::dashboard::EditEvent).
pub(crate) fn edit_dashboard_tiles() -> document::Eval {
    bound_channel("edit_dashboard_tiles", js_file!("edit-dashboard-tiles.js", ()))
}
/// Saved workspace paths of repository buckets that differ from their upstream body or have none (edits and local additions).
pub(crate) async fn edited_workspace_paths() -> Result<BTreeSet<String>, String> {
    query("edited_workspace_paths", js!("if (!window.acornWorkspaceStorage) await new Promise(resolve => window.addEventListener('acorn-workspace-storage-ready', resolve, {once:true})); return await window.acornWorkspaceStorage.edited()")).await
}
/// What people decide about fixes in the editors, for as long as it listens.
pub(crate) fn editor_fix_channel() -> document::Eval {
    bound_channel("editor_fix_channel", js_file!("editor-fix-channel.js", ()))
}
/// Oakley's fixes from the window that opened this editor, for as long as it listens.
pub(crate) fn editor_fixes_channel() -> document::Eval {
    bound_channel("editor_fixes_channel", js_file!("editor-fixes-channel.js", ()))
}
pub(crate) fn expand_editor(id: &'static str) {
    EventName::from(["expand", "editor"]).fire(js!("window.acornEditors?.expand({id})"));
}
/// Commit or discard the browser's staged folder handle after checking the combined workspace.
pub(crate) async fn finish_local_refresh(root: &str, accepted: bool) -> Result<(), String> {
    query::<Result<(), String>>(
        "finish_local_refresh",
        js!("return await window.acornWorkspace.finishLocalRefresh({root}, {accepted});"),
    )
    .await
    .and_then(identity)
}
pub(crate) fn fire(name: EventName, source: Result<String, serde_json::Error>) {
    match source {
        | Ok(source) => {
            let observed = format!("{source};\nreturn null;");
            let eval = document::eval(&observed);
            spawn(async move {
                if let Err(error) = eval.join::<serde_json::Value>().await {
                    tracing::warn!(script = name.as_ref(), %error, "Browser script failed");
                }
            });
        }
        | Err(error) => tracing::warn!(script = name.as_ref(), %error, "Browser script serialization failed"),
    }
}
pub(crate) fn focus_content() {
    EventName::from(["focus", "content"]).fire(js!(
        "(document.getElementById('content-editor') || document.getElementById('content'))?.focus()"
    ));
}
pub(crate) fn focus_content_editor() {
    EventName::from(["focus", "content", "editor"]).fire(js!("requestAnimationFrame(() => document.getElementById('content-editor')?.focus())"));
}
pub(crate) fn focus_content_next_frame() {
    EventName::from(["focus", "content", "next", "frame"]).fire(js!(
        "requestAnimationFrame(() => (document.getElementById('content-editor') || document.getElementById('content'))?.focus())"
    ));
}
/// Focus the remove button of the dashboard tile with ID `tile`, or the button that adds tiles when none is left.
pub(crate) fn focus_dashboard_tile(tile: Option<&str>) {
    EventName::from(["focus", "dashboard", "tile"]).fire(js!("requestAnimationFrame(() => (document.querySelector('[data-tile-id=\"' + {tile} + '\"] .dashboard-tile-remove') ?? document.querySelector('.dashboard-empty-add'))?.focus())"));
}
pub(crate) fn focus_element(id: &str) {
    EventName::from(["focus", "element"]).fire(js!("document.getElementById({id})?.focus()"));
}
pub(crate) fn focus_home_source_trigger() {
    EventName::from(["focus", "home", "source", "trigger"]).fire(js!("document.getElementById('home-source-trigger')?.focus()"));
}
pub(crate) fn focus_main_heading() {
    EventName::from(["focus", "main", "heading"]).fire(js!("requestAnimationFrame(() => document.querySelector('#content-main h1')?.focus())"));
}
pub(crate) fn focus_nav_link() {
    EventName::from(["focus", "nav", "link"]).fire(js!(
        "requestAnimationFrame(() => document.querySelector('#workspace-navigation a')?.focus())"
    ));
}
pub(crate) fn focus_nav_toggle() {
    EventName::from(["focus", "nav", "toggle"]).fire(js!("document.getElementById('nav-toggle')?.focus()"));
}
pub(crate) fn focus_oakley(open: bool) {
    EventName::from(["focus", "oakley"]).fire(js!(
        "requestAnimationFrame(() => document.getElementById({open} ? 'oakley-message' : 'oakley-launcher')?.focus())"
    ));
}
/// Focus the conversation in Oakley's chat and leave its scroll position alone, because following new replies depends on it.
pub(crate) fn focus_oakley_transcript() {
    EventName::from(["focus", "oakley", "transcript"]).fire(js!("document.getElementById('oakley-transcript')?.focus({preventScroll: true})"));
}
/// Bring the other window to the front: the one with Oakley's chat from ACORN's window, and ACORN's from the chat's. A browser can refuse.
pub(crate) fn focus_oakley_window() {
    EventName::from(["focus", "oakley", "window"]).fire(js!("window.acornOakleyWindow?.focus()"));
}
/// Once the plan drawer opens, show its Plan tab, scroll the phase `id` section to the top and focus its heading; `line`
/// is the phase heading's line in the plan source, revealed if the Source tab is opened next.
pub(crate) fn focus_plan_phase(id: &str, line: usize) {
    EventName::from(["focus", "plan", "phase"]).fire(js!("window.acornDetails?.focusPhase({id}, {line})"));
}
/// Focus the `control` (`drag`, `up`, `down` or `remove`) of the project `path` in the presentation dialog once the changed
/// list is on the page, or the summary of what is left out when there is no such project.
pub(crate) fn focus_presentation_source(control: &str, path: &str) {
    EventName::from(["focus", "presentation", "source"]).fire(js_file!("focus-presentation-source.js", (control, path)));
}
/// Focus the control that follows Home's saved-data note, once the note is gone.
pub(crate) fn focus_remote_entry() {
    EventName::from(["focus", "remote", "entry"]).fire(js!(
        "requestAnimationFrame(() => document.querySelector('.home .remote-entry > summary')?.focus())"
    ));
}
pub(crate) fn focus_template_create() {
    EventName::from(["focus", "template", "create"]).fire(js!(
        "requestAnimationFrame(() => document.querySelector('.template-prompt .template-create')?.focus())"
    ));
}
pub(crate) fn focus_template_trigger(id: &str) {
    EventName::from(["focus", "template", "trigger"]).fire(
        js!("requestAnimationFrame(() => { const card = [...document.querySelectorAll('[data-template-id]')].find(node => node.dataset.templateId === {id}); (card || document.querySelector('[data-template-trigger]'))?.focus(); })"),
    );
}
pub(crate) fn focus_url_file_input() {
    EventName::from(["focus", "url", "file", "input"]).fire(js!(
        "requestAnimationFrame(() => { const input = document.querySelector('.file-picker .url-file-loader input'); if (input) input.focus(); })"
    ));
}
pub(crate) fn focus_url_loader() {
    EventName::from(["focus", "url", "loader"]).fire(js!(
        "requestAnimationFrame(() => document.querySelector('.url-file-loader input')?.focus())"
    ));
}
pub(crate) fn fold_editor(id: &'static str) {
    EventName::from(["fold", "editor"]).fire(js!("window.acornEditors?.fold({id})"));
}
/// Scroll the chat so that its newest entry shows, unless the person scrolled up. With `is_forced`, scroll in any case.
pub(crate) fn follow_chat(is_forced: bool) {
    EventName::from(["follow", "chat"]).fire(js_file!("follow-chat.js", (is_forced,)));
}
/// Let Oakley look around the open chat, or stop when it closes.
pub(crate) fn follow_oakley_gaze(is_open: bool) {
    EventName::from(["follow", "oakley", "gaze"]).fire(js!("if (!window.acornOakleyGaze) await new Promise(resolve => window.addEventListener('acorn-oakley-gaze-ready', resolve, {once:true})); window.acornOakleyGaze.follow({is_open})"));
}
/// Stop remembering local folder `root` after it is removed from the workspace; the folder itself is untouched.
pub(crate) fn forget_local_source(root: &str) {
    EventName::from(["forget", "local", "source"]).fire(js!("await window.acornWorkspace?.forgetLocal({root})"));
}
pub(crate) async fn generate_desktop_credential(scope: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("generate_desktop_credential", js!("try { return {Ok: await window.__TAURI__.core.invoke('generate_credential', { scope: {scope}, consent: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn graph_url_state() -> Result<[String; 4], String> {
    query(
        "graph_url_state",
        js!("return ['gkind','gedge','gsel','gsig'].map(k=>window.acornUrl.getParameters(k)[0]??'')"),
    )
    .await
}
pub(crate) async fn highlight(text: &str, language: &str) -> Result<String, String> {
    let args = (text, language);
    query("highlight", js!("if (!window.acornSyntax) await new Promise(resolve => window.addEventListener('acorn-syntax-ready', resolve, {once:true})); const [text, language] = {args}; return window.acornSyntax.highlight(text, language);")).await
}
/// Fetch the bodies of `pending` from its pinned commit, reporting `{ completed, total }` progress.
///
/// Answers `{ files, unavailable }`: files with paths relative to the bucket, and `{ path, reason }` for each body that could not be read.
///
/// A bucket that `keep`s its bodies (`cached` or `saved`) has them written to storage in batches as they arrive.
pub(crate) async fn hydrate_bucket(
    pending: &BucketEntries,
    keep: bool,
    mut progress: impl FnMut(serde_json::Value),
) -> Result<serde_json::Value, String> {
    let args = (&pending.source, &pending.entries, &pending.prefix, keep);
    let mut channel = bound_channel("hydrate_bucket", js_file!("hydrate-remote-bucket.js", args));
    loop {
        match channel.recv::<serde_json::Value>().await {
            | Ok(value) => {
                if let Some(update) = value.get("progress") {
                    progress(update.clone());
                } else {
                    break Ok(value);
                }
            }
            | Err(_) => break Err("Repository fetch failed".into()),
        }
    }
}
/// Replace stored image references with the `data:` URLs a presentation embeds.
pub(crate) async fn inline_deck_images(images: &DeckImages) -> Result<DeckImages, String> {
    query(
        "inline_deck_images",
        js!("const images = {images}; return await (window.acornAssets?.inline(images) ?? images)"),
    )
    .await
}
/// Whether someone works in the window that holds only Oakley's chat.
pub(crate) fn is_oakley_window_in_front() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"acornOakleyWindow".into())
        .and_then(|windows| js_sys::Reflect::get(&windows, &"isInFront".into()))
        .ok()
        .and_then(|is_in_front| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(is_in_front).ok())
        .is_some_and(|is_in_front| is_in_front.call0(&wasm_bindgen::JsValue::NULL).is_ok_and(|value| value.is_truthy()))
}
/// Whether nobody can see the page, such as behind another tab. A browser that does not say counts as visible.
pub(crate) fn is_page_hidden() -> bool {
    js_sys::Reflect::get(&js_sys::global(), &"document".into())
        .and_then(|document| js_sys::Reflect::get(&document, &"visibilityState".into()))
        .is_ok_and(|state| state == "hidden")
}
/// Whether someone works in this window: it shows and has the keyboard focus. A browser that does not say counts as in front.
pub(crate) fn is_page_in_front() -> bool {
    let has_focus = js_sys::Reflect::get(&js_sys::global(), &"document".into()).and_then(|document| {
        js_sys::Reflect::get(&document, &"hasFocus".into())
            .and_then(wasm_bindgen::JsCast::dyn_into::<js_sys::Function>)
            .and_then(|read| read.call0(&document))
    });
    !is_page_hidden() && has_focus.ok().and_then(|value| value.as_bool()).unwrap_or(true)
}
/// Close this window, which holds only Oakley's chat, and bring ACORN's to the front.
pub(crate) fn leave_oakley_window() {
    EventName::from(["leave", "oakley", "window"]).fire(js!("window.acornOakleyWindow?.focus(); window.close()"));
}
/// Fetch staged RevealJS files by name, in the order given.
pub(crate) async fn load_deck_runtime(base: &str, names: &[String]) -> Result<Vec<String>, String> {
    let args = (base, names);
    query::<Result<Vec<String>, String>>("load_deck_runtime", js_file!("load-deck-runtime.js", args))
        .await
        .and_then(identity)
}
/// Fetch a staged drone render and return it as a PNG data URL once its bytes match `sha256`.
pub(crate) async fn load_drone_render(url: &str, sha256: &str) -> Result<String, String> {
    let args = (url, sha256);
    query::<Result<String, String>>("load_drone_render", js_file!("load-drone-render.js", args))
        .await
        .and_then(identity)
}
/// Fetch the staged model manifest that lists the drone renders.
pub(crate) async fn load_drone_renders(url: &str) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "load_drone_renders",
        js!("try { const response = await fetch({url}); if (!response.ok) throw new Error('HTTP ' + response.status); return {Ok: await response.json()}; } catch (error) { return {Err: String(error.message ?? error)}; }"),
    )
    .await
    .and_then(identity)
}
/// Load the repository bucket at `url`, reporting progress;
/// `held` lists `{ source, entries }` per loaded bucket whose bodies the workspace holds, so a refresh fetches only files whose blob id changed and answers the rest as `reused`.
pub(crate) async fn load_remote_bucket(
    url: &str,
    reference: &str,
    scope: &str,
    held: &serde_json::Value,
    mut progress: impl FnMut(serde_json::Value),
) -> Result<serde_json::Value, String> {
    let args = (url, reference, scope, held);
    let mut channel = bound_channel("load_remote_bucket", js_file!("load-remote-bucket.js", args));
    loop {
        match channel.recv::<serde_json::Value>().await {
            | Ok(value) => {
                if let Some(update) = value.get("progress") {
                    progress(update.clone());
                } else {
                    break Ok(value);
                }
            }
            | Err(_) => break Err("Repository loading failed".into()),
        }
    }
}
pub(crate) async fn load_ror_index(url: &str, worker: &str, identifiers: &BTreeSet<String>) -> Result<LocationIndex, String> {
    query("load_ror_index", js_file!("load-ror-index.js", (url, worker, identifiers))).await
}
pub(crate) async fn load_skill(base: &str, version: &str, id: &str) -> Result<serde_json::Value, String> {
    let args = (base, version, id);
    query("load_skill", js_file!("load-skill.js", args)).await
}
pub(crate) async fn load_url_file(url: &str, limit: usize, workspace_file: bool) -> Result<serde_json::Value, String> {
    let args = (url, limit, workspace_file);
    query("load_url_file", js_file!("load-url-file.js", args)).await
}
/// Folders loaded from this device that the browser remembers, for Home's refresh controls.
pub(crate) async fn local_sources() -> Vec<LocalSource> {
    query::<Vec<LocalSource>>("local_sources", js!("if (!window.acornWorkspace) await new Promise(resolve => window.addEventListener('acorn-effects-ready', resolve, {once:true})); return await window.acornWorkspace.localSources();"))
        .await
        .unwrap_or_default()
}
/// Ask the resolver at `resolver` where `value` leads, and CiteAs how to cite `cite`, leaving out whichever is `None`.
pub(crate) async fn look_up_identifier(resolver: Option<&str>, value: &str, cite: Option<&str>) -> Result<Lookup, String> {
    query::<Replies>("look_up_identifier", js_file!("look-up-identifier.js", (resolver, value, cite)))
        .await
        .map(Lookup::from)
}
pub(crate) fn map_channel(module: &str, css: &str) -> document::Eval {
    let args = (module, css);
    bound_channel("map_channel", js_file!("map-channel.js", args))
}
async fn native_reply(eval: document::Eval, payload: &serde_json::Value) -> Result<serde_json::Value, String> {
    match eval.send(payload) {
        | Ok(()) => eval
            .join::<Result<serde_json::Value, String>>()
            .await
            .map_err(|_| "Native operation failed".to_string())
            .and_then(identity),
        | Err(_) => Err("Cannot send native request".into()),
    }
}
/// Go to the previous (-1) or next (1) annotation of one `kind`, `issue` or `fix`.
pub(crate) fn navigate_editor_annotation(id: &'static str, kind: &str, direction: i8) {
    EventName::from(["navigate", "editor", "annotation"]).fire(js!("window.acornEditors?.navigateAnnotation({id}, {kind}, {direction})"));
}
/// Resolve after the next animation frame and the task that follows it, so DOM changes made before it are painted.
pub(crate) async fn next_frame() {
    let _ = query::<bool>(
        "next_frame",
        js!("await new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, 0))); return true;"),
    )
    .await;
}
pub(crate) fn notify_dashboard(message: &str, kind: &'static str) {
    EventName::from(["notify", "dashboard"]).fire(js!("window.acornChrome?.notifications.notify({message}, {kind})"));
}
pub(crate) fn notify_sample_loaded() {
    EventName::from(["notify", "sample", "loaded"]).fire(js!(
        "window.acornChrome?.notifications.notify('Sample data loaded as a local source. Remove it from Home at any time.', 'success')"
    ));
}
pub(crate) fn notify_storage(key: &str) {
    EventName::from(["notify", "storage"]).fire(js!("(window.acornWindowSync ?? await window.acornWindowSyncReady).notifyStorage({key});"));
}
/// Tell other windows what the last workspace save wrote, so each reads only those records from storage.
pub(crate) fn notify_workspace_changed() {
    EventName::from(["notify", "workspace", "changed"]).fire(js!("(window.acornWindowSync ?? await window.acornWindowSyncReady).notifyStorage({WORKSPACE_CHANGED}, window.acornWorkspaceStorage.changeNotice());"));
}
pub(crate) fn notify_workspace_deleted() {
    EventName::from(["notify", "workspace", "deleted"]).fire(js!("window.acornChrome?.notifications.notify('Workspace data deleted.', 'success')"));
}
pub(crate) fn notify_workspace_save_failure(message: &str) {
    EventName::from(["notify", "workspace", "save", "failure"]).fire(js!("window.acornChrome?.notifications.notify({message}, 'warning')"));
}
/// Shows `text` as a system notification from Oakley with its smooth or its pixel picture, as `avatar` says, and sends each [`Outcome`](crate::oakley::notice::Outcome).
/// With `asks`, the browser first asks the person to allow it.
pub(crate) fn oakley_notice(text: &str, pictures: &[String; 2], avatar: &str, native: bool, asks: bool) -> document::Eval {
    let args = (text, pictures, avatar, native, asks);
    bound_channel("oakley_notice", js_file!("oakley-notice.js", args))
}
/// What the other window says, for as long as this one listens.
pub(crate) fn oakley_window_channel() -> document::Eval {
    bound_channel("oakley_window_channel", js_file!("oakley-window-channel.js", ()))
}
/// Read bounded Rhai source through a native-owned file picker.
pub(crate) async fn open_desktop_extension() -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>(
        "open_desktop_extension",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('open_extension')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
/// Show the list of dashboard tiles as a modal dialog.
pub(crate) fn open_dashboard_catalog() {
    EventName::from(["open", "dashboard", "catalog"]).fire(js!(
        "const dialog = document.getElementById('dashboard-catalog'); if (dialog && !dialog.open) dialog.showModal()"
    ));
}
/// Open the details drawer once its script is ready; the script waits until the drawer's content is drawn.
pub(crate) fn open_details() {
    EventName::from(["open", "details"]).fire( js!("if (!window.acornDetails) await new Promise(resolve => window.addEventListener('acorn-details-ready', resolve, {once:true})); window.acornDetails.request()"));
}
/// Show the drone image picker as a modal dialog.
pub(crate) fn open_drone_image() {
    EventName::from(["open", "drone", "image"]).fire(js!(
        "const dialog = document.getElementById('drone-image-dialog'); if (dialog && !dialog.open) dialog.showModal()"
    ));
}
pub(crate) fn open_editor_in_new_tab(id: &'static str, state: Option<String>) {
    EventName::from(["open", "editor", "in", "new", "tab"]).fire(js!("window.acornEditors?.openInNewTab({id}, {state})"));
}
pub(crate) fn open_file_picker(slug: &'static str) {
    EventName::from(["open", "file", "picker"]).fire(js!(
        "const picker = document.getElementById('source-file-' + {slug}); if (picker) { picker.value = ''; picker.click(); }"
    ));
}
/// Open Oakley's chat in a tab, or a window in ACORN Desktop. It is false when the browser refuses.
pub(crate) async fn open_oakley_window() -> Result<bool, String> {
    query("open_oakley_window", js!("return window.acornOakleyWindow?.open() ?? false")).await
}
/// Show the presentation dialog as a modal dialog.
pub(crate) fn open_presentation() {
    EventName::from(["open", "presentation"]).fire(js_file!("open-presentation.js", ()));
}
/// Open a presentation's address in a new tab that cannot reach this one; false when the browser blocked it.
pub(crate) async fn open_presentation_tab(url: &str) -> Result<bool, String> {
    query(
        "open_presentation_tab",
        js!("const tab = window.open({url}, '_blank'); if (tab) tab.opener = null; return Boolean(tab);"),
    )
    .await
}
/// Show the dialog that asks before a source is deleted, on its safe choice.
/// Show the dialog `id` and focus its element `focus`; however the browser closes it, the app hears Escape.
pub(crate) fn open_prompt_dialog(id: &str, focus: &str) {
    EventName::from(["open", "prompt", "dialog"]).fire(js_file!("open-prompt-dialog.js", (id, focus)));
}
/// Expand the Settings section `id` once the page renders, then focus and scroll to its heading, again for two frames so the router's scroll to the top does not undo it.
pub(crate) fn open_settings_section(id: &'static str) {
    EventName::from(["open", "settings", "section"]).fire(js!(
        "const id = {id}; const show = (settings) => { settings.open = true; settings.querySelector('summary')?.focus({preventScroll:true}); settings.scrollIntoView({block:'start'}); }; const reveal = (frames) => { const settings = document.getElementById(id); if (settings) { show(settings); requestAnimationFrame(() => { show(settings); requestAnimationFrame(() => show(settings)); }); } else if (frames > 0) { requestAnimationFrame(() => reveal(frames - 1)); } }; reveal(120);"
    ));
}
/// Show the source-name dialog and select its text field.
pub(crate) fn operation_channel() -> document::Eval {
    bound_channel("operation_channel", js!("const message = await dioxus.recv(); return await (window.acornOperations?.run(message) ?? { unavailable: 'The operation client is unavailable.' });"))
}
/// Sends a message each time the page is hidden, such as behind another tab.
pub(crate) fn page_hidden_channel() -> document::Eval {
    bound_channel("page_hidden_channel", js_file!("page-hidden-channel.js", ()))
}
/// Window scroll offset, read synchronously so it survives a following route push.
pub(crate) fn page_scroll() -> (f64, f64) {
    let read = |name: &str| {
        js_sys::Reflect::get(&js_sys::global(), &name.into())
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or_default()
    };
    (read("scrollX"), read("scrollY"))
}
pub(crate) fn pick_workspace_file() {
    EventName::from(["pick", "workspace", "file"]).fire(js!("window.acornWorkspace.pick('file')"));
}
pub(crate) fn pick_workspace_folder() {
    EventName::from(["pick", "workspace", "folder"]).fire(js!("window.acornWorkspace.pick('folder')"));
}
/// Pick a folder and keep only its `.wiki` files; a folder without one is loaded as a standalone wiki.
pub(crate) fn pick_workspace_wiki() {
    EventName::from(["pick", "workspace", "wiki"]).fire(js!("window.acornWorkspace.pick('wiki')"));
}
/// Keep the popups of dashboard tiles beside the marks they explain.
pub(crate) fn place_tile_popups() {
    EventName::from(["place", "tile", "popups"]).fire(js_file!("place-tile-popups.js", ()));
}
/// Send `message` to the other window.
pub(crate) fn post_to_oakley_window(message: &impl serde::Serialize) {
    EventName::from(["post", "to", "oakley", "window"]).fire(js!("window.acornOakleyWindow?.post({message})"));
}
pub(crate) async fn prepare_desktop_bag_export() -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "prepare_desktop_bag_export",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('prepare_bag_export')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn prepare_desktop_export(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("prepare_desktop_export", js!("const value = {request}; try { return {Ok: await window.__TAURI__.core.invoke('prepare_export', { request: await (window.acornAssets?.inline(value) ?? value) })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
/// Resolve once the presentation dialog's project list has rested and no project is being dragged.
pub(crate) async fn presentation_sources_settled() -> Result<bool, String> {
    query("presentation_sources_settled", js_file!("presentation-sources-settled.js", ())).await
}
/// Stored image references as small `data:` URLs for slide previews.
pub(crate) async fn preview_deck_images(images: &DeckImages) -> Result<DeckImages, String> {
    query("preview_deck_images", js_file!("preview-deck-images.js", (images, PREVIEW_IMAGE_WIDTH))).await
}
/// Ask the browser not to delete saved data by itself, and return whether it agreed.
pub(crate) async fn protect_storage() -> Result<bool, String> {
    query("protect_storage", js!("return await window.acornWorkspaceStorage.protect()")).await
}
pub(crate) fn publish_json(topic: &str, payload: &str) {
    let source = serde_json::from_str::<serde_json::Value>(payload)
        .and_then(|payload| js!("(window.acornWindowSync ?? await window.acornWindowSyncReady).publish({topic}, {payload});"));
    EventName::from(["publish", "json"]).fire(source);
}
pub(crate) fn query<T: DeserializeOwned>(name: &'static str, source: Result<String, serde_json::Error>) -> impl Future<Output = Result<T, String>> {
    let eval = source.map(|source| document::eval(&source)).map_err(|error| format!("{name}: {error}"));
    async move {
        match eval {
            | Ok(eval) => eval.join::<T>().await.map_err(|error| format!("{name}: {error}")),
            | Err(error) => Err(error),
        }
    }
}
/// Read the dashboard layout text saved in this browser, waiting for the script that guards it.
pub(crate) async fn read_dashboard_layout() -> Result<Option<String>, String> {
    query("read_dashboard_layout", js!("if (!window.acornDashboardLayout) await new Promise(resolve => window.addEventListener('acorn-dashboard-layout-ready', resolve, {once:true})); return window.acornDashboardLayout.read()")).await
}
pub(crate) async fn read_remote_history() -> Result<BucketHistory, String> {
    query("read_remote_history", js!("if (!window.acornRemote) await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, {once:true})); return window.acornRemote.history.read();")).await
}
pub(crate) async fn read_remote_history_counts() -> Result<(usize, usize), String> {
    query("read_remote_history_counts", js!("if (!window.acornRemote) await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, {once:true})); const history = window.acornRemote.history.read(); return [history.repositories.length, history.refs.length];")).await
}
/// Text of one file of a bundled skill, after the skill's integrity check.
pub(crate) async fn read_skill(base: &str, version: &str, id: &str, file: &str) -> Result<String, String> {
    let args = (base, version, id, file);
    query::<Result<String, String>>("read_skill", js_file!("read-skill.js", args))
        .await
        .and_then(identity)
}
pub(crate) async fn read_storage_status() -> Result<serde_json::Value, String> {
    query("read_storage_status", js!("if (!window.acornWorkspaceStorage) await new Promise(resolve => window.addEventListener('acorn-workspace-storage-ready', resolve, {once:true})); return await window.acornWorkspaceStorage.status()")).await
}
/// Read a remembered local folder again; the browser may ask for read permission or for the folder to be chosen again.
pub(crate) async fn refresh_local_source(root: &str) -> Result<RefreshedFolder, String> {
    query::<Result<RefreshedFolder, String>>("refresh_local_source", js!("return await window.acornWorkspace.refreshLocal({root});"))
        .await
        .and_then(identity)
}
pub(crate) async fn refresh_storage_status() -> Result<serde_json::Value, String> {
    query("refresh_storage_status", js!("return await window.acornWorkspaceStorage.status()")).await
}
pub(crate) fn reload_page() {
    EventName::from(["reload", "page"]).fire(js!("window.location.reload()"));
}
pub(crate) fn remember_details_focus() {
    EventName::from(["remember", "details", "focus"]).fire(js!("window.acornDetails?.rememberFocus()"));
}
/// Remember the folders of the files last opened, once those files are accepted, so that Home can refresh them.
pub(crate) async fn remember_opened_folders() {
    let remembered = query::<serde_json::Value>(
        "remember_opened_folders",
        js!("await window.acornWorkspace?.rememberOpened(); return null"),
    )
    .await;
    if let Err(error) = remembered {
        tracing::warn!(%error, "Opened folders were not remembered");
    }
}
/// Send every Rust panic to the debug log and the console before the release build aborts, since a release payload
/// otherwise stops with no message.
pub(crate) fn report_panics() {
    std::panic::set_hook(Box::new(|info| {
        let message = js_sys::JsString::from(info.to_string());
        let global = js_sys::global();
        let call = |owner: &str, method: &str, args: &js_sys::Array| {
            let target = js_sys::Reflect::get(&global, &owner.into()).ok().filter(|value| !value.is_undefined());
            let function = target
                .as_ref()
                .and_then(|target| js_sys::Reflect::get(target, &method.into()).ok())
                .and_then(|value| wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(value).ok());
            if let (Some(target), Some(function)) = (target, function) {
                let _ = function.apply(&target, args);
            }
        };
        call("acornDebugLog", "record", &js_sys::Array::of2(&"panic".into(), &message));
        call("console", "error", &js_sys::Array::of1(&message));
    }));
}
pub(crate) async fn repository_credential_context(url: &str) -> Result<serde_json::Value, String> {
    query("repository_credential_context", js!("if (!window.acornRemote) await new Promise(resolve => window.addEventListener('acorn-remote-ready', resolve, {once:true})); return window.acornRemote.credentialContext({url});")).await
}
pub(crate) fn request_editor_state(topic: &str, after: u64) {
    EventName::from(["request", "editor", "state"]).fire(js!(
        "(window.acornWindowSync ?? await window.acornWindowSyncReady).postToOpener({type: 'acorn-editor-state-refresh', topic: {topic}, after: {after}})"
    ));
}
pub(crate) async fn reset_dashboard_layout() -> Result<bool, String> {
    query("reset_dashboard_layout", js!("return window.acornDashboardLayout?.reset() ?? false")).await
}
/// Turn what was the window of Oakley's chat into an ordinary one.
pub(crate) fn restart_oakley_window() {
    EventName::from(["restart", "oakley", "window"]).fire(js!("window.acornOakleyWindow?.restart()"));
}
pub(crate) async fn restore_saved_workspace() -> Result<serde_json::Value, String> {
    query("restore_saved_workspace", js!("return await window.acornWorkspaceStorage.restore()")).await
}
/// Return the window to `(x, y)` after the router's navigation scroll to the top.
///
/// A later call supersedes this one's pending frames, so quick navigations never return to an older place.
pub(crate) fn restore_scroll(x: f64, y: f64) {
    EventName::from(["restore", "scroll"]).fire(js!(
        "const id = (window.acornScrollKeep = (window.acornScrollKeep ?? 0) + 1); const keep = () => { if (window.acornScrollKeep === id) window.scrollTo({x}, {y}); }; keep(); requestAnimationFrame(() => { keep(); requestAnimationFrame(keep); });"
    ));
}
/// Return focus to the URL field after a failed load, which disabled it, unless the user has moved on.
pub(crate) fn restore_url_loader_focus() {
    EventName::from(["restore", "url", "loader", "focus"]).fire(js!(
        "requestAnimationFrame(() => { if (document.activeElement === document.body) document.querySelector('.url-file-loader input')?.focus(); })"
    ));
}
/// Apply another window's change `notice`: `{workspace, changed, removed}` with only its records, or `{full}` with a snapshot.
pub(crate) async fn restore_workspace_changes(notice: &str) -> Result<serde_json::Value, String> {
    query(
        "restore_workspace_changes",
        js!("return await window.acornWorkspaceStorage.restoreChanges({notice})"),
    )
    .await
}
pub(crate) async fn restore_workspace_snapshot() -> Result<serde_json::Value, String> {
    query("restore_workspace_snapshot", js_file!("restore-workspace-snapshot.js", ())).await
}
pub(crate) fn reveal_diagnostic(line: u64, character: u64, end_line: u64, end_character: u64) {
    EventName::from(["reveal", "diagnostic"]).fire(js_file!("reveal-diagnostic.js", (line, character, end_line, end_character)));
}
/// Select the line of the phase last navigated to in the plan source editor `id`, when it shows the plan's own file.
pub(crate) fn reveal_plan_phase_source(id: &str) {
    EventName::from(["reveal", "plan", "phase", "source"]).fire(js!("window.acornDetails?.revealPhaseSource({id})"));
}
/// Open the Skills tab holding the section the URL fragment names and scroll to it, now and on later fragment changes.
pub(crate) fn reveal_skills_fragment() {
    EventName::from(["reveal", "skills", "fragment"]).fire(js_file!("reveal-skills-fragment.js", ()));
}
pub(crate) async fn review_desktop_candidate(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "review_desktop_candidate",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('review_candidate', {request})}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn review_desktop_hook(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>(
        "review_desktop_hook",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('reviewed_hook', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) fn review_fragments_channel() -> document::Eval {
    bound_channel("review_fragments_channel", js_file!("review-fragments-channel.js", ()))
}
pub(crate) async fn run_desktop_automation(request: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("run_desktop_automation", js!("try { return {Ok: await window.__TAURI__.core.invoke('run_automation', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn run_desktop_folder_checks(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("run_desktop_folder_checks", js!("try { return {Ok: await window.__TAURI__.core.invoke('run_local', { request: {request}, folder: true })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn run_desktop_local(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("run_desktop_local", js!("try { return {Ok: await window.__TAURI__.core.invoke('run_local', { request: {request} })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) async fn run_desktop_repository_checks(request: &serde_json::Value, repository: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("run_desktop_repository_checks", js!("try { return {Ok: await window.__TAURI__.core.invoke('run_local', { request: {request}, repository: {repository} })}; } catch (error) { return {Err: String(error)}; }"))
        .await
        .and_then(identity)
}
pub(crate) async fn run_desktop_snapshot_checks(request: &serde_json::Value, snapshot: &serde_json::Value) -> Result<serde_json::Value, String> {
    query::<Result<serde_json::Value, String>>("run_desktop_snapshot_checks", js!("const value = {snapshot}; try { return {Ok: await window.__TAURI__.core.invoke('run_local', { request: {request}, snapshot: await (window.acornAssets?.inline(value) ?? value) })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) fn run_editor_tool() {
    EventName::from(["run", "editor", "tool"]).fire(js!("document.getElementById('tool-run')?.click()"));
}
pub(crate) async fn save_desktop_credential(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    let eval = bound_channel("save_desktop_credential", js_file!("desktop-credential-save.js", ()));
    native_reply(eval, request).await
}
/// Saves an approved draft where the user chooses. `Ok` holds whether that replaced a file, or nothing when the user cancelled.
pub(crate) async fn save_desktop_draft(content: &str, filename: &str, original: &str) -> Result<Option<bool>, String> {
    let request = serde_json::json!({ "content": content, "filename": filename, "original": original });
    query::<Result<Option<bool>, String>>(
        "save_desktop_draft",
        js!("try { return {Ok: await window.acornNativeHost().core.invoke('save_draft', {request})}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn save_desktop_export(id: u64) -> Result<bool, String> {
    query::<Result<bool, String>>(
        "save_desktop_export",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('save_export', {id: {id}})}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) async fn save_desktop_snapshot(files: &serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>("save_desktop_snapshot", js!("const value = {files}; try { return {Ok: await window.__TAURI__.core.invoke('save_snapshot', { files: await (window.acornAssets?.inline(value) ?? value) })}; } catch (error) { return {Err: String(error)}; }"))
        .await.and_then(identity)
}
pub(crate) fn save_editor_tool() {
    EventName::from(["save", "editor", "tool"]).fire(js!("document.getElementById('tool-save')?.click()"));
}
/// Persist a [`Workspace::storage_update`](acorn_web::session::Workspace::storage_update); `incomplete` asks for a full resend, and `conflict` means another window saved first.
pub(crate) fn save_workspace(update: &serde_json::Value) -> impl Future<Output = Result<serde_json::Value, String>> {
    let source = js!("const storage = window.acornWorkspaceStorage; const result = await storage.saveChanges({update}); return {...await storage.status(), saved: result === 'saved', conflict: result === 'conflict', incomplete: result === 'incomplete'}");
    query("save_workspace", source)
}
pub(crate) fn schedule_draft_banner() {
    EventName::from(["schedule", "draft", "banner"]).fire(js_file!("schedule-draft-banner.js", ()));
}
pub(crate) fn scroll_choice(label: &'static str, direction: i32) {
    EventName::from(["scroll", "choice"]).fire(js_file!("scroll-choice.js", (label, direction)));
}
pub(crate) fn scroll_choice_into_view(label: &'static str) {
    EventName::from(["scroll", "choice", "into", "view"]).fire(js_file!("scroll-choice-into-view.js", label));
}
pub(crate) fn scroll_details_to_top() {
    EventName::from(["scroll", "details", "to", "top"]).fire( js!("requestAnimationFrame(() => { const panel = document.getElementById('details-drawer'); if (panel?.open) { panel.querySelector('.details-body')?.scrollTo(0, 0); panel.querySelector('.details-close')?.focus({preventScroll:true}); } })"));
}
pub(crate) async fn select_desktop_automation() -> Result<Option<serde_json::Value>, String> {
    query::<Result<Option<serde_json::Value>, String>>(
        "select_desktop_automation",
        js!("try { return {Ok: await window.__TAURI__.core.invoke('select_automation')}; } catch (error) { return {Err: String(error)}; }"),
    )
    .await
    .and_then(identity)
}
pub(crate) fn set_graph_url(kind: &str, edge: &str, selection: &str, signature: &str) {
    let args = (kind, edge, selection, signature);
    EventName::from(["set", "graph", "url"]).fire(js!("const [kind,edge,selection,signature]={args}; for (const [key,value] of [['gkind',kind],['gedge',edge],['gsel',selection],['gsig',signature]]) window.acornUrl.setParameters(key,value || null,true)"));
}
pub(crate) fn set_oakley_avatar(style: &str) {
    EventName::from(["set", "oakley", "avatar"]).fire(js!("try { localStorage.setItem({APPEARANCE_OAKLEY}, {style}); } catch {}"));
}
pub(crate) fn set_oakley_dock(edge: &str) {
    EventName::from(["set", "oakley", "dock"]).fire(js!("try { localStorage.setItem({APPEARANCE_OAKLEY_DOCK}, {edge}); } catch {}"));
}
pub(crate) fn set_oakley_hidden(hidden: bool) {
    EventName::from(["set", "oakley", "hidden"]).fire(js!("try { localStorage.setItem({STATE_OAKLEY_HIDDEN}, String({hidden})); } catch {}"));
}
pub(crate) fn set_oakley_notices(notices: bool) {
    EventName::from(["set", "oakley", "notices"]).fire(js!("try { localStorage.setItem({STATE_OAKLEY_NOTICES}, String({notices})); } catch {}"));
}
pub(crate) fn set_review_fragment(fragment: &'static str) {
    EventName::from(["set", "review", "fragment"]).fire( js!("if (!window.acornUrl) await new Promise(resolve => window.addEventListener('acorn-url-ready', resolve, {once:true})); window.acornInitialReviewFragment = ''; window.acornUrl.setFragment({fragment})"));
}
/// Remember that the reader closed Home's saved-data note.
pub(crate) fn set_saved_note_hidden(hidden: bool) {
    EventName::from(["set", "saved", "note", "hidden"])
        .fire(js!("try { localStorage.setItem({STATE_SAVED_NOTE_HIDDEN}, String({hidden})); } catch {}"));
}
pub(crate) fn set_sidebar_collapsed(collapsed: bool) {
    EventName::from(["set", "sidebar", "collapsed"]).fire(js!("try { localStorage.setItem({STATE_SIDEBAR_CLOSED}, String({collapsed})); } catch {}"));
}
/// Point the address bar at a Skills tab, unless it already names a section inside that tab.
pub(crate) fn set_skills_fragment(id: &str) {
    EventName::from(["set", "skills", "fragment"]).fire(js!("const id = {id}; const hash = location.hash.slice(1); if (hash !== id && !hash.startsWith(id + '-')) history.replaceState(history.state, '', '#' + id)"));
}
pub(crate) async fn set_workspace_credential(url: &str) -> Result<serde_json::Value, String> {
    query("set_workspace_credential", js!("try { const field = document.getElementById('repository-token'); const status = window.acornRemote.setCredential({url}, field.value); field.value = ''; return {status: status}; } catch(error) { return {error: error.message}; }")).await
}
/// Tell the asset registry which references the open workspace holds, so it releases Blobs no view or save still needs.
pub(crate) fn settle_assets(references: &[&str]) {
    EventName::from(["settle", "assets"]).fire(js!("window.acornAssets?.settle(new Set({references}))"));
}
/// Give Oakley's fixes to the editors that this window opened, now and when one opens later.
pub(crate) fn share_editor_fixes(fixes: &[FileFixes]) {
    EventName::from(["share", "editor", "fixes"]).fire(js!("window.acornEditorFixes = {fixes}; window.acornEditors?.shareFixes()"));
}
pub(crate) fn share_template_link(id: &str) {
    EventName::from(["share", "template", "link"]).fire(js!(
        "window.acornUrl.setParameters('template', {id}); window.acornCopy(window.acornUrl.getHref())"
    ));
}
/// Scroll the carousel inside element `id` to slide `index` without animation, as when it first opens.
pub(crate) fn show_carousel_slide(id: &str, index: usize) {
    EventName::from(["show", "carousel", "slide"]).fire(js!("window.acornCarousel?.show({id}, {index})"));
}
/// Show or hide the debug log panel, saving the choice in this browser.
pub(crate) fn show_debug_log(shown: bool) {
    EventName::from(["show", "debug", "log"]).fire(js!("window.acornDebugLog?.show({shown})"));
}
pub(crate) fn show_software_url(fragment: &'static str) {
    EventName::from(["show", "software", "url"]).fire(js!("const hash = {fragment}; const url = new URL(location.href); if (url.pathname.endsWith('/big-o')) url.pathname = url.pathname.slice(0, -6) + '/software'; url.hash = hash ? '#' + hash : ''; window.acornInitialSoftwareFragment = ''; history.replaceState(history.state, '', url.href)"));
}
pub(crate) fn show_tool_result(slug: &'static str, celebrate: bool) {
    EventName::from(["show", "tool", "result"]).fire(js_file!("show-tool-result.js", (slug, celebrate)));
}
/// URL fragment naming a Skills tab or section, captured before routing or read from the address bar.
pub(crate) fn skills_fragment() -> String {
    let global = js_sys::global();
    let read = |target: &wasm_bindgen::JsValue, key: &str| js_sys::Reflect::get(target, &key.into()).ok().and_then(|value| value.as_string());
    let captured = read(&global, "acornInitialSkillsFragment").filter(|fragment| !fragment.is_empty());
    let current = js_sys::Reflect::get(&global, &"location".into())
        .ok()
        .and_then(|location| read(&location, "hash"));
    captured.or(current).unwrap_or_default().trim_start_matches('#').to_owned()
}
pub(crate) fn start_tour() {
    EventName::from(["start", "tour"]).fire(js!("window.acornChrome?.tour.start()"));
}
/// Keep a presentation's HTML in browser storage for a new tab to read, and return its identifier. An isolated one is shown
/// where its scripts cannot reach what this browser stores.
pub(crate) async fn store_presentation(html: &str, isolated: bool) -> Result<String, String> {
    query::<Result<String, String>>("store_presentation", js_file!("store-presentation.js", (html, isolated)))
        .await
        .and_then(identity)
}
/// Bytes each repository bucket keeps in browser storage, keyed by bucket; unchanged `remote` files count nothing.
pub(crate) async fn stored_bucket_bytes() -> Result<BTreeMap<String, u64>, String> {
    query("stored_bucket_bytes", js!("if (!window.acornWorkspaceStorage) await new Promise(resolve => window.addEventListener('acorn-workspace-storage-ready', resolve, {once:true})); return await window.acornWorkspaceStorage.bucketBytes()")).await
}
pub(crate) fn subscribe_storage_channel(key: &str) -> document::Eval {
    bound_channel("subscribe_storage_channel", js_file!("subscribe-storage-channel.js", key))
}
pub(crate) fn subscribe_window_sync_channel(topic: &str) -> document::Eval {
    bound_channel("subscribe_window_sync_channel", js_file!("subscribe-window-sync-channel.js", topic))
}
pub(crate) fn sync_editor(
    id: &'static str,
    replacement: Option<String>,
    language: String,
    label: String,
    diagnostics: Vec<serde_json::Value>,
    source: String,
) {
    let args = (id, replacement, language, label, diagnostics, source);
    EventName::from(["sync", "editor"]).fire(js_file!("sync-editor.js", args));
}
pub(crate) fn sync_page_navigation() {
    EventName::from(["sync", "page", "navigation"]).fire(js_file!("sync-page-navigation.js", ()));
}
pub(crate) fn sync_popout_input(id: &'static str, value: &str) {
    EventName::from(["sync", "popout", "input"]).fire(js!("window.acornEditors?.syncPopoutInput({id}, {value})"));
}
pub(crate) fn toggle_editor_find(id: &'static str) {
    EventName::from(["toggle", "editor", "find"]).fire(js!("window.acornEditors?.toggleFind({id})"));
}
pub(crate) fn toggle_editor_fullscreen(id: &'static str) {
    EventName::from(["toggle", "editor", "fullscreen"]).fire(js!("window.acornEditors?.toggleFullscreen({id})"));
}
pub(crate) fn toggle_editor_wrap(id: &'static str) {
    EventName::from(["toggle", "editor", "wrap"]).fire(js!("window.acornEditors?.toggleWrap({id})"));
}
pub(crate) fn toggle_theme() {
    EventName::from(["toggle", "theme"]).fire(js!("window.acornChrome?.theme.toggle()"));
}
pub(crate) fn update_map(payload: &serde_json::Value) {
    EventName::from(["update", "map"]).fire(js!("window.acornMap?.update({payload})"));
}
pub(crate) fn url_entry_channel() -> document::Eval {
    bound_channel("url_entry_channel", js_file!("url-entry-channel.js", ()))
}
/// Resolve after `milliseconds`, so a restarted resource can drop its future before doing work.
pub(crate) async fn wait(milliseconds: u32) -> Result<serde_json::Value, String> {
    query(
        "wait",
        js!("await new Promise(resolve => setTimeout(resolve, {milliseconds})); return null"),
    )
    .await
}
pub(crate) fn warm_operations() {
    EventName::from(["warm", "operations"]).fire(js!("window.acornOperations?.warm()"));
}
/// Run a WebMCP tool of the page and get its result as JSON text.
pub(crate) async fn webmcp_call(name: &str, input: &serde_json::Value) -> Result<String, String> {
    query::<Result<serde_json::Value, String>>("webmcp_call", js_file!("webmcp-call.js", (name, input)))
        .await
        .and_then(identity)
        .map(|value| value.to_string())
}
/// How adding the WebMCP tools to the browser went, once it is known: `installed`, `unsupported`, `disposed` or `failed`.
pub(crate) async fn webmcp_state() -> Result<String, String> {
    let source = js!("if (!window.acornWebMcpState) await new Promise(resolve => window.addEventListener('acorn-webmcp-state', resolve, {once:true})); return window.acornWebMcpState;");
    query("webmcp_state", source).await
}
/// Names, titles, descriptions and input schemas of the page's WebMCP tools.
pub(crate) async fn webmcp_tools() -> Result<Vec<serde_json::Value>, String> {
    query("webmcp_tools", js_file!("webmcp-tools.js", ())).await
}
pub(crate) fn workspace_picker_channel() -> document::Eval {
    bound_channel("workspace_picker_channel", js!("if (!window.acornWorkspace) await new Promise(resolve => window.addEventListener('acorn-effects-ready', resolve, {once:true})); window.acornWorkspace.connect(batch => dioxus.send(batch)); await dioxus.recv();"))
}
/// Save the dashboard layout text; `false` when it is too long, a newer version saved the current one, or storage is refused.
pub(crate) async fn write_dashboard_layout(text: &str) -> Result<bool, String> {
    query(
        "write_dashboard_layout",
        js!("return window.acornDashboardLayout?.write({text}) ?? false"),
    )
    .await
}
pub(crate) async fn yield_main_thread() -> Result<serde_json::Value, String> {
    query(
        "yield_main_thread",
        js!("await new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve))); return null"),
    )
    .await
}
