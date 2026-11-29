//! Generate the native configuration and pin the staged companion digest.
fn main() -> Result<(), Box<dyn core::error::Error>> {
    println!("cargo:rerun-if-changed=../../target/desktop-companion/acorn.sha256");
    if let Ok(digest) = std::fs::read_to_string("../../target/desktop-companion/acorn.sha256") {
        println!("cargo:rustc-env=ACORN_COMPANION_SHA256={}", digest.trim());
    }
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(tauri_build::AppManifest::new().commands(&[
        "ask",
        "cancel_ask",
        "companion_status",
        "credential_status",
        "delete_credential",
        "discard_export",
        "open_folder",
        "open_text",
        "prepare_export",
        "renderer_status",
        "run_local",
        "run_mcp",
        "save_credential",
        "save_export",
        "save_text",
        "select_mcp_configuration",
    ])))
    .map_err(Into::into)
}
