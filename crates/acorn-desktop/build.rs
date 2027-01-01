//! Stage native configuration and assets while pinning the companion digest.
use std::{env, fs, io, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    stage_skill().and_then(|()| prepare_native())
}
fn prepare_native() -> Result<(), Box<dyn core::error::Error>> {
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
        "ask_service",
        "cancel_ask",
        "cancel_fetch",
        "companion_status",
        "control_daemon_service",
        "discard_report",
        "fetch_file",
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
        "notify_person",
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
        "save_draft",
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
fn stage_skill() -> Result<(), Box<dyn core::error::Error>> {
    println!("cargo:rerun-if-changed=../../scripts/package-acorn-skill.py");
    println!("cargo:rerun-if-changed=../../scripts/package-skills.py");
    println!("cargo:rerun-if-changed=../acorn-cli/assets/skills/acorn");
    println!("cargo:rerun-if-changed=../../.agents/skills/planning");
    println!("cargo:rerun-if-changed=../../.agents/skills/praxis");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    for name in ["HEAD", "refs", "packed-refs", "index"] {
        if let Ok(output) = Command::new("git").args(["rev-parse", "--git-path", name]).output() {
            if output.status.success() {
                println!("cargo:rerun-if-changed={}", String::from_utf8_lossy(&output.stdout).trim());
            }
        }
    }
    Command::new("python3")
        .arg("../../scripts/package-skills.py")
        .status()
        .and_then(|status| {
            status
                .success()
                .then_some(())
                .ok_or_else(|| io::Error::other("could not prepare the bundled skill catalog"))
        })
        .and_then(|()| {
            env::var_os("OUT_DIR")
                .map(PathBuf::from)
                .ok_or_else(|| io::Error::other("Cargo did not provide OUT_DIR"))
        })
        .and_then(|output| {
            let catalog = output.join("skills");
            ["acorn", "diagrams", "planning", "praxis"]
                .into_iter()
                .try_for_each(|skill| {
                    fs::create_dir_all(catalog.join(skill)).and_then(|()| {
                        [format!("{skill}/{skill}-skill.zip"), format!("{skill}/manifest.json")]
                            .into_iter()
                            .try_for_each(|file| fs::copy(format!("../../target/skills/{file}"), catalog.join(&file)).map(|_| ()))
                    })
                })
                .and_then(|()| fs::copy("../../target/skills/catalog.json", catalog.join("catalog.json")).map(|_| ()))
        })
        .map_err(|why| Box::new(why) as Box<dyn core::error::Error>)
}
