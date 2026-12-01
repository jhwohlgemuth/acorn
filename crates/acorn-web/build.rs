//! Stage canonical assets before Cargo expands the browser's asset macros.
use std::{fs, io, process::Command};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-env-changed=ACORN_MAP_DEV_URL");
    if let Ok(url) = std::env::var("ACORN_MAP_DEV_URL") {
        if url == "http://127.0.0.1:8083" {
            println!("cargo:rustc-env=ACORN_MAP_DEV_URL={url}");
        }
    }
    println!("cargo:rerun-if-changed=../../scripts/package-acorn-skill.py");
    println!("cargo:rerun-if-changed=../acorn-cli/assets/skills/acorn");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    println!("cargo:rerun-if-changed=assets/generated/editor");
    for name in ["HEAD", "refs", "packed-refs", "index"] {
        if let Ok(output) = Command::new("git").args(["rev-parse", "--git-path", name]).output() {
            if output.status.success() {
                println!("cargo:rerun-if-changed={}", String::from_utf8_lossy(&output.stdout).trim());
            }
        }
    }
    println!("cargo:rerun-if-changed=themes");
    println!("cargo:rerun-if-changed=assets/app.template.css");
    println!("cargo:rerun-if-changed=index.template.html");
    println!("cargo:rerun-if-changed=scripts/build-themes.py");
    let status = Command::new("python3").arg("scripts/build-themes.py").status().and_then(|status| {
        if status.success() {
            Command::new("python3").arg("../../scripts/package-acorn-skill.py").status()
        } else {
            Err(io::Error::other("could not generate theme packages"))
        }
    });
    if !status.is_ok_and(|status| status.success()) {
        return Err(io::Error::other("could not prepare the bundled ACORN skill"));
    }
    let assets = [
        ("../../docs/src/_assets/acorn.svg", "assets/generated/acorn.svg"),
        ("../../docs/src/_assets/dark/app-icon.png", "assets/generated/dark/app-icon.png"),
        ("../../docs/src/_assets/dark/app-icon.svg", "assets/generated/dark/app-icon.svg"),
        ("../../docs/src/_assets/dark/banner.png", "assets/generated/dark/banner.png"),
        (
            "../../docs/src/_assets/grid/app-icon-clu-v2.svg",
            "assets/generated/grid/app-icon-clu.svg",
        ),
        (
            "../../docs/src/_assets/grid/app-icon-neon-v2.svg",
            "assets/generated/grid/app-icon-neon.svg",
        ),
        (
            "../../docs/src/_assets/grid/app-icon-quorra-v2.svg",
            "assets/generated/grid/app-icon-quorra.svg",
        ),
        (
            "../../docs/src/_assets/grid/app-icon-rinzler-v2.svg",
            "assets/generated/grid/app-icon-rinzler.svg",
        ),
        ("../../docs/src/_assets/grid/app-icon-v2.png", "assets/generated/grid/app-icon.png"),
        ("../../docs/src/_assets/grid/app-icon-v2.svg", "assets/generated/grid/app-icon.svg"),
        ("../../docs/src/_assets/grid/banner-v13.png", "assets/generated/grid/banner.png"),
        ("../../docs/src/_assets/light/app-icon.png", "assets/generated/light/app-icon.png"),
        ("../../docs/src/_assets/light/app-icon.svg", "assets/generated/light/app-icon.svg"),
        ("../../docs/src/_assets/light/banner.png", "assets/generated/light/banner.png"),
        ("../../docs/src/_assets/schema-logos/github.svg", "assets/generated/github.svg"),
        ("../../docs/src/_assets/schema-logos/gitlab.svg", "assets/generated/gitlab.svg"),
        ("../../docs/src/_assets/uswds/app-icon.png", "assets/generated/uswds/app-icon.png"),
        ("../../docs/src/_assets/uswds/app-icon.svg", "assets/generated/uswds/app-icon.svg"),
        ("../../docs/src/_assets/uswds/banner.png", "assets/generated/uswds/banner.png"),
        ("../acorn-wasm/web/webmcp.js", "assets/generated/webmcp.js"),
    ];
    fs::create_dir_all("assets/generated/dark")
        .and_then(|()| fs::create_dir_all("assets/generated/editor"))
        .and_then(|()| fs::create_dir_all("assets/generated/geospatial"))
        .and_then(|()| fs::create_dir_all("assets/generated/grid"))
        .and_then(|()| fs::create_dir_all("assets/generated/light"))
        .and_then(|()| fs::create_dir_all("assets/generated/skill"))
        .and_then(|()| fs::create_dir_all("assets/generated/uswds"))
        .and_then(|()| {
            ["manifest.json", "SKILL.md", "acorn-skill.zip"].into_iter().try_for_each(|file| {
                let source = format!("../../target/acorn-skill/{file}");
                let destination = format!("assets/generated/skill/{file}");
                println!("cargo:rerun-if-changed={destination}");
                fs::read(source).and_then(|bytes| {
                    if fs::read(&destination).ok().as_ref() == Some(&bytes) {
                        Ok(())
                    } else {
                        fs::write(destination, bytes)
                    }
                })
            })
        })
        .and_then(|()| {
            assets.into_iter().try_for_each(|(source, destination)| {
                println!("cargo:rerun-if-changed={source}");
                println!("cargo:rerun-if-changed={destination}");
                fs::read(source).and_then(|content| {
                    if fs::read(destination).is_ok_and(|existing| existing == content) {
                        Ok(())
                    } else {
                        fs::write(destination, content)
                    }
                })
            })
        })
}
