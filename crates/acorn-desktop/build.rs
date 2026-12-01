//! Generate the native configuration and pin the staged companion digest.
fn main() -> Result<(), Box<dyn core::error::Error>> {
    println!("cargo:rerun-if-changed=../../target/desktop-companion/acorn.sha256");
    if let Ok(digest) = std::fs::read_to_string("../../target/desktop-companion/acorn.sha256") {
        println!("cargo:rustc-env=ACORN_COMPANION_SHA256={}", digest.trim());
    }
    println!("cargo:rerun-if-changed=../../target/desktop-companion/acornd.sha256");
    if let Ok(digest) = std::fs::read_to_string("../../target/desktop-companion/acornd.sha256") {
        println!("cargo:rustc-env=ACORN_DAEMON_SHA256={}", digest.trim());
    }
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
        "ask",
        "cancel_ask",
        "companion_status",
        "control_daemon_service",
        "discard_report",
        "list_reports",
        "suggest_fixes",
        "prepare_report",
        "publish_report",
        "save_report",
        "control_server",
        "control_bot",
        "reviewed_transfer",
        "credential_status",
        "delete_credential",
        "discard_export",
        "generate_credential",
        "gather_remote",
        "model_metadata",
        "inspect_intake",
        "reviewed_intake",
        "preview_delivery",
        "send_delivery",
        "stage_intake",
        "stage_remote_intake",
        "export_intake_review",
        "apply_intake",
        "apply_graduation",
        "inspect_graduation",
        "review_graduation",
        "review_candidate",
        "open_extension",
        "open_folder",
        "open_text",
        "prepare_bag_export",
        "prepare_export",
        "prepare_model_config",
        "review_model_config",
        "provision_bot",
        "provision_runner",
        "renderer_status",
        "run_automation",
        "reviewed_hook",
        "run_local",
        "run_mcp",
        "save_credential",
        "save_export",
        "save_mcp_bundle",
        "save_skill_archive",
        "save_snapshot",
        "save_text",
        "select_automation",
        "select_mcp_configuration",
    ])))
    .map_err(Into::into)
}
