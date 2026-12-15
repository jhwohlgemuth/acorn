"""Package unsigned macOS builds for manual installation, without activating a channel."""
import argparse
from datetime import datetime, timezone
import json
from pathlib import Path
import platform
import subprocess
import sys
import tempfile

from build import ROOT, digest, frontend_evidence, run, tomllib, verify_companions


def package(profile):
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise ValueError("This manual package task currently supports native macOS arm64")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    run("make", "web-build", "WEB_BASE_PATH=/")
    rust = [sys.executable, ROOT / "crates/acorn-web/scripts/rust.py"]
    cargo_profile = ["--release"] if profile == "release" else []
    for package_name, binary in [("acorn-cli", "acorn"), ("acorn-daemon", "acornd")]:
        features = ["--features", "exec"] if binary == "acorn" else []
        run(*rust, "cargo", "build", "--locked", *cargo_profile, "-p", package_name, "--bin", binary, *features)
        run("codesign", "--force", "--sign", "-", ROOT / "target" / profile / binary)
    run(sys.executable, ROOT / "crates/acorn-desktop/stage-companion.py", "--profile", profile)
    run(*rust, "cargo", "build", "--locked", *cargo_profile, "-p", "acorn-desktop", "--features", "custom-protocol")
    bundle_profile = [] if profile == "release" else ["--debug"]
    run(*rust, "cargo", "tauri", "bundle", *bundle_profile, "--bundles", "app", "--config", "tauri.bundle.conf.json",
        "--features", "custom-protocol", "--ci", "--no-sign", cwd=ROOT / "crates/acorn-desktop")
    target = ROOT / "target" / ("release" if profile == "release" else "debug")
    app = target / "bundle/macos/ACORN.app"
    run("codesign", "--force", "--sign", "-", app)
    run("codesign", "--verify", "--strict", app)
    executable = app / "Contents/MacOS/acorn-desktop"
    staged = ROOT / "target/desktop-companion"
    companions = app / "Contents/Resources/companion"
    verify_companions(companions, staged, executable)
    versions = {name: run(companions / name, "--version", capture=True) for name in ["acorn", "acornd"]}
    if any(value.split()[-1] != version for value in versions.values()):
        raise ValueError("Packaged companion version mismatch")
    inventory, frontend_hash = frontend_evidence(ROOT / "target/dx/acorn-web/release/web/public", ROOT / "target/acorn-skill/acorn-skill.zip", ROOT / "target/skills/catalog.json")
    revision = run("git", "rev-parse", "HEAD", capture=True)
    dirty = bool(run("git", "status", "--porcelain", "--untracked-files=normal", capture=True))
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    output = ROOT / "output/desktop" / f"{version}-unsigned-{profile}-{stamp}"
    output.mkdir(parents=True, exist_ok=False)
    archive = output / f"acorn-desktop-{version}-macos-aarch64-unsigned-{profile}.zip"
    run("ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", app, archive)
    with tempfile.TemporaryDirectory(prefix="acorn-manual-verify-") as temporary:
        run("ditto", "-x", "-k", archive, temporary)
        extracted = Path(temporary) / "ACORN.app"
        run("codesign", "--verify", "--strict", extracted)
        verify_companions(extracted / "Contents/Resources/companion", staged, extracted / "Contents/MacOS/acorn-desktop")
        if digest(extracted / "Contents/MacOS/acorn-desktop") != digest(executable):
            raise ValueError("Archive changed the native executable")
    checksum = digest(archive)
    (output / (archive.name + ".sha256")).write_text(f"{checksum}  {archive.name}\n")
    (output / "frontend-files.json").write_bytes(inventory)
    (output / "build-evidence.json").write_text(json.dumps({
        "acceptance": "pending", "app": str(app), "archive": archive.name, "archive_sha256": checksum,
        "base_revision": revision, "companion_sha256": digest(companions / "acorn"),
        "daemon_sha256": digest(companions / "acornd"), "frontend_sha256": frontend_hash,
        "native_sha256": digest(executable), "profile": profile, "signature": "ad-hoc", "signed_and_notarized": False,
        "skill_sha256": digest(ROOT / "target/acorn-skill/acorn-skill.zip"),
        "skills_sha256": digest(ROOT / "target/skills/catalog.json"), "version": version,
        "working_tree_dirty": dirty,
    }, indent=2, sort_keys=True) + "\n")
    (output / "INSTALL.txt").write_text(
        "ACORN manual macOS arm64 package\n\n"
        "Verify the ZIP using shasum -a 256 -c *.sha256, extract it, and copy ACORN.app to Applications.\n"
        "This build is ad-hoc signed, with no Developer ID or notarization; macOS may refuse to launch it.\n"
        "It is not an accepted Homebrew release. Signing and acceptance remain deferred.\n"
        "Existing ACORN CLI installations and user documents are separate.\n"
        "See build-evidence.json for version, build profile, component hashes and dirty-source status.\n")
    print(f"Manual package: {archive}\nBuild evidence: {output / 'build-evidence.json'}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=["debug", "release"], default="release")
    arguments = parser.parse_args()
    try:
        package(arguments.profile)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
