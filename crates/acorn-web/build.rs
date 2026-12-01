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
    println!("cargo:rerun-if-changed=../../scripts/package-skills.py");
    println!("cargo:rerun-if-changed=../acorn-cli/assets/skills/acorn");
    println!("cargo:rerun-if-changed=../../.agents/skills/planning");
    println!("cargo:rerun-if-changed=../../.agents/skills/praxis");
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
    let themes = Command::new("python3").arg("scripts/build-themes.py").status();
    let prepared = if themes.is_ok_and(|status| status.success()) {
        let skills = Command::new("python3").arg("../../scripts/package-skills.py").status();
        if skills.is_ok_and(|status| status.success()) {
            Ok(())
        } else {
            Err(io::Error::other("could not prepare the bundled skill catalog"))
        }
    } else {
        Err(io::Error::other("could not generate theme packages"))
    };
    let assets = [
        ("../../docs/src/_assets/acorn-pixel.svg", "assets/generated/acorn-pixel.svg"),
        ("../../docs/src/_assets/acorn.svg", "assets/generated/acorn.svg"),
        ("../../docs/src/_assets/banner.svg", "assets/generated/banner.svg"),
        ("../../docs/src/_assets/leaf.svg", "assets/generated/leaf.svg"),
        ("../../docs/src/_assets/logos/adobe.svg", "assets/generated/logos/adobe.svg"),
        ("../../docs/src/_assets/logos/archive.svg", "assets/generated/logos/archive.svg"),
        ("../../docs/src/_assets/logos/github.svg", "assets/generated/github.svg"),
        ("../../docs/src/_assets/logos/gitlab.svg", "assets/generated/gitlab.svg"),
        ("../../docs/src/_assets/logos/hugging-face.svg", "assets/generated/logos/hugging-face.svg"),
        ("../../docs/src/_assets/logos/json-ld.svg", "assets/generated/logos/json-ld.svg"),
        ("../../docs/src/_assets/logos/json.svg", "assets/generated/logos/json.svg"),
        ("../../docs/src/_assets/logos/lean.svg", "assets/generated/logos/lean.svg"),
        ("../../docs/src/_assets/logos/markdown.svg", "assets/generated/logos/markdown.svg"),
        ("../../docs/src/_assets/logos/pytorch.svg", "assets/generated/logos/pytorch.svg"),
        ("../../docs/src/_assets/logos/rust.svg", "assets/generated/logos/rust.svg"),
        ("../../docs/src/_assets/logos/svg.svg", "assets/generated/logos/svg.svg"),
        ("../../docs/src/_assets/logos/toml.svg", "assets/generated/logos/toml.svg"),
        ("../../docs/src/_assets/logos/yaml.svg", "assets/generated/logos/yaml.svg"),
        ("../../docs/src/_assets/logos/zig.svg", "assets/generated/logos/zig.svg"),
        (
            "../../docs/src/_assets/themes/dark/app-icon.svg",
            "assets/generated/themes/dark/app-icon.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon-clu.svg",
            "assets/generated/themes/grid/app-icon-clu.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon-neon.svg",
            "assets/generated/themes/grid/app-icon-neon.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon-quorra.svg",
            "assets/generated/themes/grid/app-icon-quorra.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon-rinzler.svg",
            "assets/generated/themes/grid/app-icon-rinzler.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon.png",
            "assets/generated/themes/grid/app-icon.png",
        ),
        (
            "../../docs/src/_assets/themes/grid/app-icon.svg",
            "assets/generated/themes/grid/app-icon.svg",
        ),
        (
            "../../docs/src/_assets/themes/grid/banner-still.svg",
            "assets/generated/themes/grid/banner-still.svg",
        ),
        ("../../docs/src/_assets/themes/grid/banner.svg", "assets/generated/themes/grid/banner.svg"),
        (
            "../../docs/src/_assets/themes/light/app-icon.svg",
            "assets/generated/themes/light/app-icon.svg",
        ),
        (
            "../../docs/src/_assets/themes/retro/app-icon.svg",
            "assets/generated/themes/retro/app-icon.svg",
        ),
        (
            "../../docs/src/_assets/themes/uswds/app-icon.svg",
            "assets/generated/themes/uswds/app-icon.svg",
        ),
        ("../../docs/src/_assets/themes/uswds/flag.svg", "assets/generated/themes/uswds/flag.svg"),
        ("../acorn-export/assets/diagram.js", "assets/generated/diagram.js"),
        ("../acorn-export/assets/vendor/mermaid/LICENSE", "assets/generated/mermaid/LICENSE"),
        (
            "../acorn-export/assets/vendor/mermaid/mermaid.min.js",
            "assets/generated/mermaid/mermaid.min.js",
        ),
        ("../acorn-export/assets/vendor/pikchr/LICENSE", "assets/generated/pikchr/LICENSE"),
        ("../acorn-export/assets/vendor/pikchr/pikchr.js", "assets/generated/pikchr/pikchr.js"),
        ("../acorn-export/assets/vendor/pikchr/pikchr.wasm", "assets/generated/pikchr/pikchr.wasm"),
        ("../acorn-export/assets/vendor/revealjs/katex.js", "assets/generated/katex.min.js"),
        ("../acorn-wasm/web/webmcp.js", "assets/generated/webmcp.js"),
    ];
    prepared
        .and_then(|()| fs::create_dir_all("assets/generated/themes/dark"))
        .and_then(|()| fs::create_dir_all("assets/generated/editor"))
        .and_then(|()| fs::create_dir_all("assets/generated/geospatial"))
        .and_then(|()| fs::create_dir_all("assets/generated/logos"))
        .and_then(|()| fs::create_dir_all("assets/generated/mermaid"))
        .and_then(|()| fs::create_dir_all("assets/generated/pikchr"))
        .and_then(|()| fs::create_dir_all("assets/generated/reveal"))
        .and_then(|()| fs::create_dir_all("assets/generated/themes/grid"))
        .and_then(|()| fs::create_dir_all("assets/generated/themes/light"))
        .and_then(|()| fs::create_dir_all("assets/generated/themes/retro"))
        .and_then(|()| {
            ["acorn", "diagrams", "planning", "praxis"]
                .into_iter()
                .try_for_each(|skill| fs::create_dir_all(format!("assets/generated/skills/{skill}")))
        })
        .and_then(|()| fs::create_dir_all("assets/generated/themes/uswds"))
        .and_then(|()| {
            [
                "catalog.json",
                "acorn/SKILL.md",
                "acorn/acorn-skill.zip",
                "acorn/manifest.json",
                "diagrams/SKILL.md",
                "diagrams/diagrams-skill.zip",
                "diagrams/manifest.json",
                "planning/SKILL.md",
                "planning/planning-skill.zip",
                "planning/manifest.json",
                "praxis/SKILL.md",
                "praxis/praxis-skill.zip",
                "praxis/manifest.json",
            ]
            .into_iter()
            .try_for_each(|file| {
                let destination = format!("assets/generated/skills/{file}");
                println!("cargo:rerun-if-changed={destination}");
                fs::read(format!("../../target/skills/{file}")).and_then(|bytes| {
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
