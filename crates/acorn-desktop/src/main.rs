//! Native presentation shell embedding the shared ACORN browser application.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

extern crate alloc;
use tauri::Manager;

mod commands;
mod credentials;

fn main() -> color_eyre::Result<()> {
    tauri::Builder::default()
        .manage(commands::ChatState::default())
        .manage(commands::credentials::CredentialState::default())
        .manage(commands::export::ExportState::default())
        .manage(commands::mcp::ConfigurationState::default())
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                let _ = commands::cancel_ask(window.state());
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::ask,
            commands::cancel_ask,
            commands::companion_status,
            commands::credentials::credential_status,
            commands::credentials::delete_credential,
            commands::credentials::save_credential,
            commands::export::discard_export,
            commands::export::prepare_export,
            commands::export::renderer_status,
            commands::export::save_export,
            commands::open_folder,
            commands::mcp::run_mcp,
            commands::mcp::select_mcp_configuration,
            commands::open_text,
            commands::run_local,
            commands::save_text
        ])
        .run(tauri::generate_context!())
        .map_err(Into::into)
}
