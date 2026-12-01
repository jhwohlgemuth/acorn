//! Named credential operations; secrets never appear in responses or errors.
use crate::credentials::{self, NativeStore, SaveRequest, Scope, Status};
use alloc::sync::Arc;
use std::sync::Mutex;
use tauri::State;

#[derive(Clone, Default)]
pub(crate) struct CredentialState(Arc<Mutex<()>>);
#[tauri::command]
pub(crate) async fn credential_status(state: State<'_, CredentialState>, scope: Scope) -> Result<Status, String> {
    run(state.inner().clone(), move || credentials::status(&NativeStore, scope)).await
}
#[tauri::command]
pub(crate) async fn delete_credential(state: State<'_, CredentialState>, scope: Scope) -> Result<Status, String> {
    run(state.inner().clone(), move || credentials::delete(&NativeStore, scope)).await
}
#[tauri::command]
pub(crate) async fn generate_credential(state: State<'_, CredentialState>, scope: Scope, consent: bool) -> Result<Status, String> {
    run(state.inner().clone(), move || credentials::generate(&NativeStore, scope, consent)).await
}
async fn run(state: CredentialState, operation: impl FnOnce() -> Result<Status, String> + Send + 'static) -> Result<Status, String> {
    tauri::async_runtime::spawn_blocking(move || {
        state
            .0
            .try_lock()
            .map_err(|_| "Another credential operation is active".to_string())
            .and_then(|_guard| operation())
    })
    .await
    .map_err(|_| "Credential worker stopped".to_string())
    .and_then(core::convert::identity)
}
#[tauri::command]
pub(crate) async fn save_credential(state: State<'_, CredentialState>, request: SaveRequest) -> Result<Status, String> {
    run(state.inner().clone(), move || credentials::save(&NativeStore, request)).await
}
