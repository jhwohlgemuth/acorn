//! Native presentation shell embedding the shared ACORN browser application.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(all(feature = "visual-fixtures", not(debug_assertions)))]
compile_error!("Visual fixture control is restricted to debug builds");

extern crate alloc;
use tauri::Manager;

mod commands;
mod credentials;
#[cfg(all(feature = "visual-fixtures", target_os = "macos"))]
mod visual_fixtures;

fn main() -> color_eyre::Result<()> {
    let builder = tauri::Builder::default()
        .manage(commands::ChatState::default())
        .manage(commands::credentials::CredentialState::default())
        .manage(commands::export::ExportState::default())
        .manage(commands::extension::AutomationState::default())
        .manage(commands::extension::effects::EffectsState::default())
        .manage(commands::gather::FetchState::default())
        .manage(commands::intake::IntakeState::default())
        .manage(commands::intake::capture::CaptureState::default())
        .manage(commands::intake::candidate::CandidateState::default())
        .manage(commands::intake::delivery::DeliveryState::default())
        .manage(commands::intake::graduation::GraduationState::default())
        .manage(commands::mcp::ConfigurationState::default())
        .manage(commands::model::MetadataState::default())
        .manage(commands::model::setup::SetupState::default())
        .manage(commands::provision::bot::BotSetupState::default())
        .manage(commands::report::ReportState::default())
        .manage(commands::server::ServerState::default())
        .manage(commands::bot::BotState::default())
        .manage(commands::transfer::TransferState::default())
        .on_window_event(|window, event| {
            // Popouts, such as an editor or Oakley's chat, are windows too; only closing the main window ends its work and its popouts.
            if matches!(event, tauri::WindowEvent::Destroyed) && window.label() == "main" {
                let _ = commands::cancel_ask(window.state());
                let _ = window.state::<commands::server::ServerState>().stop();
                let _ = window.state::<commands::bot::BotState>().stop();
                window.app_handle().webview_windows().values().for_each(|popout| {
                    let _ = popout.close();
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::ask,
            commands::ask_service,
            commands::cancel_ask,
            commands::companion_status,
            commands::credentials::credential_status,
            commands::credentials::delete_credential,
            commands::credentials::generate_credential,
            commands::credentials::save_credential,
            commands::daemon::control_daemon_service,
            commands::export::discard_export,
            commands::export::prepare_bag_export,
            commands::export::prepare_export,
            commands::export::renderer_status,
            commands::export::save_export,
            commands::extension::run_automation,
            commands::extension::effects::reviewed_hook,
            commands::extension::select_automation,
            commands::gather::cancel_fetch,
            commands::gather::fetch_file,
            commands::gather::gather_remote,
            commands::intake::apply_intake,
            commands::intake::capture::reviewed_intake,
            commands::intake::candidate::review_candidate,
            commands::intake::delivery::preview_delivery,
            commands::intake::delivery::send_delivery,
            commands::intake::graduation::apply_graduation,
            commands::intake::graduation::inspect_graduation,
            commands::intake::graduation::review_graduation,
            commands::intake::inspect_intake,
            commands::intake::stage_intake,
            commands::intake::stage_remote_intake,
            commands::intake::export_intake_review,
            commands::mcp::run_mcp,
            commands::mcp::select_mcp_configuration,
            commands::model::model_metadata,
            commands::model::prepare_model_config,
            commands::model::setup::review_model_config,
            commands::notice::notify_person,
            commands::open_extension,
            commands::open_folder,
            commands::open_text,
            commands::provision::bot::provision_bot,
            commands::provision::provision_runner,
            commands::provision::save_mcp_bundle,
            commands::report::discard_report,
            commands::report::list_reports,
            commands::fixes::suggest_fixes,
            commands::report::prepare_report,
            commands::report::publish_report,
            commands::report::save_report,
            commands::repository::save_snapshot,
            commands::run_local,
            commands::server::control_server,
            commands::bot::control_bot,
            commands::transfer::reviewed_transfer,
            commands::save_draft,
            commands::save_skill_archive,
            commands::save_text
        ]);
    #[cfg(all(feature = "visual-fixtures", target_os = "macos"))]
    let result = visual_fixtures::run(builder, tauri::generate_context!());
    #[cfg(not(all(feature = "visual-fixtures", target_os = "macos")))]
    let result = builder.run(tauri::generate_context!()).map_err(Into::into);
    result
}
