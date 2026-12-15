"""Build native release candidates; never publish or activate an Install channel."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
try:
    import tomllib
except ModuleNotFoundError:
    import tomli as tomllib

REGISTRY = "https://code.ornl.gov/api/v4/projects/metascience%2Facorn/packages/generic/acorn-desktop"
ROOT = Path(__file__).resolve().parents[3]

def run(*arguments, cwd=ROOT, capture=False):
    result = subprocess.run([str(argument) for argument in arguments], cwd=cwd, check=True,
                            text=True, stdout=subprocess.PIPE if capture else None)
    return result.stdout.strip() if capture else None

def digest(path, allow_empty=False):
    if path.is_symlink() or not path.is_file() or not int(not allow_empty) <= path.stat().st_size <= 2 * 1024**3:
        raise ValueError(f"Expected a nonempty regular file of at most 2 GiB: {path.name}")
    value = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()

def frontend_evidence(directory, skill, catalog=None):
    if any(path.is_symlink() for path in directory.rglob("*")):
        raise ValueError("Frontend must not contain symbolic links")
    if not (directory / "index.html").is_file():
        raise ValueError("Frontend index is missing")
    files = [{"path": path.relative_to(directory).as_posix(), "sha256": digest(path, allow_empty=True)}
             for path in sorted(directory.rglob("*")) if path.is_file()]
    if digest(directory / "acorn-skill/acorn-skill.zip") != digest(skill):
        raise ValueError("Frontend and canonical Skill archives differ")
    if catalog is not None and digest(directory / "skills/catalog.json") != digest(catalog):
        raise ValueError("Frontend and canonical skill catalogs differ")
    content = (json.dumps(files, sort_keys=True, separators=(",", ":")) + "\n").encode()
    return content, hashlib.sha256(content).hexdigest()

def native_target(system, machine):
    architecture = {"arm64": "aarch64", "aarch64": "aarch64", "x86_64": "x86_64"}.get(machine)
    if (system, architecture) not in [("Darwin", "aarch64"), ("Linux", "aarch64"), ("Linux", "x86_64")]:
        raise ValueError("Only native macOS ARM64 and Linux ARM64/x86_64 releases are enabled")
    return ("macos" if system == "Darwin" else "linux"), architecture

def provenance(root, version):
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        raise ValueError("Release requires a stable workspace version")
    if run("git", "status", "--porcelain", "--untracked-files=normal", cwd=root, capture=True):
        raise ValueError("Release requires a clean committed checkout")
    revision = run("git", "rev-parse", "HEAD", cwd=root, capture=True)
    tagged = run("git", "rev-parse", f"refs/tags/v{version}^{{commit}}", cwd=root, capture=True)
    if not re.fullmatch(r"[0-9a-f]{40}", revision) or tagged != revision:
        raise ValueError("Workspace version tag must point at the release commit")
    if os.environ.get("CI_COMMIT_TAG", f"v{version}") != f"v{version}":
        raise ValueError("CI tag does not match the workspace version")
    return revision

def verify_companions(directory, staged, executable):
    digest(executable)
    pins = set()
    for name in ["acorn", "acornd"]:
        expected = (staged / f"{name}.sha256").read_text().strip()
        if not re.fullmatch(r"[0-9a-f]{64}", expected):
            raise ValueError("Invalid pinned companion digest")
        if digest(directory / name) != expected or digest(staged / name) != expected:
            raise ValueError(f"Bundling changed pinned {name} bytes")
        if (directory / f"{name}.sha256").read_text().strip() != expected:
            raise ValueError(f"Bundle has the wrong {name} pin")
        pins.add(expected.encode())
    tail = b""
    with executable.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            window = tail + chunk
            pins = {pin for pin in pins if pin not in window}
            tail = window[-63:]
    if pins:
        raise ValueError("Desktop does not contain the staged companion pins")

def notarize(source, staple, profile, evidence):
    try:
        receipt = run("xcrun", "notarytool", "submit", source, "--keychain-profile", profile,
                      "--wait", "--output-format", "json", capture=True)
    except subprocess.CalledProcessError as error:
        evidence.write_text(error.stdout or "Notarization command failed without a receipt\n")
        raise
    result = json.loads(receipt)
    evidence.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n")
    if result.get("status") != "Accepted" or not result.get("id"):
        raise ValueError("Apple notarization was not accepted; inspect the submission receipt")
    run("xcrun", "notarytool", "log", result["id"], "--keychain-profile", profile, evidence.with_suffix(".log.json"))
    run("xcrun", "stapler", "staple", staple)
    run("xcrun", "stapler", "validate", staple)

def macos_artifact(root, temporary, output, version, architecture, identity, profile):
    app = root / "target/release/bundle/macos/ACORN.app"
    companions = app / "Contents/Resources/companion"
    staged = root / "target/desktop-companion"
    executable = app / "Contents/MacOS/acorn-desktop"
    verify_companions(companions, staged, executable)
    for name in ["acorn", "acornd"]:
        run("codesign", "--verify", "--strict", companions / name)
    # Seal the outer application without --deep: helpers were signed before pinning.
    run("codesign", "--force", "--options", "runtime", "--timestamp", "--sign", identity, app)
    run("codesign", "--verify", "--deep", "--strict", app)
    archive = temporary / "ACORN.zip"
    run("ditto", "-c", "-k", "--keepParent", app, archive)
    notarize(archive, app, profile, output / "app-notarization.json")
    run("spctl", "--assess", "--type", "execute", "--verbose", app)
    verify_companions(companions, staged, executable)
    image_root = temporary / "image"
    image_root.mkdir()
    run("ditto", app, image_root / "ACORN.app")
    (image_root / "Applications").symlink_to("/Applications")
    artifact = output / f"acorn-desktop-{version}-macos-{architecture}.dmg"
    run("hdiutil", "create", "-volname", "ACORN", "-srcfolder", image_root, "-format", "UDZO", artifact)
    run("codesign", "--force", "--timestamp", "--sign", identity, artifact)
    notarize(artifact, artifact, profile, output / "dmg-notarization.json")
    run("hdiutil", "verify", artifact)
    run("codesign", "--verify", "--strict", artifact)
    mounted = temporary / "mounted"
    mounted.mkdir()
    run("hdiutil", "attach", "-readonly", "-nobrowse", "-mountpoint", mounted, artifact)
    try:
        packaged = mounted / "ACORN.app"
        verify_companions(packaged / "Contents/Resources/companion", staged, packaged / "Contents/MacOS/acorn-desktop")
        if digest(packaged / "Contents/MacOS/acorn-desktop") != digest(executable):
            raise ValueError("DMG application differs from the signed application")
        run("codesign", "--verify", "--deep", "--strict", packaged)
        run("xcrun", "stapler", "validate", packaged)
    finally:
        run("hdiutil", "detach", mounted)
    return [("homebrew", artifact)]

def linux_artifacts(root, temporary, output, version, architecture):
    artifacts = []
    for channel, folder, suffix in [("debian", "deb", "deb"), ("appimage", "appimage", "AppImage")]:
        matches = list((root / "target/release/bundle" / folder).glob(f"*.{suffix}"))
        if len(matches) != 1:
            raise ValueError(f"Expected exactly one native {suffix} bundle")
        source = matches[0]
        digest(source)
        extracted = temporary / folder
        if channel == "debian":
            expected_arch = {"aarch64": "arm64", "x86_64": "amd64"}[architecture]
            if run("dpkg-deb", "--field", source, "Architecture", capture=True) != expected_arch:
                raise ValueError("Debian architecture does not match the native host")
            if run("dpkg-deb", "--field", source, "Version", capture=True) != version:
                raise ValueError("Debian version does not match the workspace")
            run("dpkg-deb", "--extract", source, extracted)
        else:
            extracted.mkdir()
            run(source, "--appimage-extract", cwd=extracted, capture=True)
            extracted = extracted / "squashfs-root"
        verify_companions(extracted / "usr/lib/ACORN/companion", root / "target/desktop-companion", extracted / "usr/bin/acorn-desktop")
        artifact = output / f"acorn-desktop-{version}-linux-{architecture}.{suffix}"
        shutil.copy2(source, artifact)
        artifacts.append((channel, artifact))
    return artifacts

def build(root):
    system, architecture = native_target(platform.system(), platform.machine())
    version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    revision = provenance(root, version)
    if Path(os.environ.get("CARGO_TARGET_DIR", root / "target")).resolve() != root / "target" or os.environ.get("CARGO_BUILD_TARGET"):
        raise ValueError("Release requires the checkout's native target directory without cross-compilation")
    identity = os.environ.get("ACORN_DESKTOP_SIGNING_IDENTITY", "")
    profile = os.environ.get("ACORN_DESKTOP_NOTARY_PROFILE", "")
    if system == "macos" and (not identity.startswith("Developer ID Application: ") or not profile):
        raise ValueError("macOS release requires an installed Developer ID identity and a notarytool Keychain profile")
    if system == "linux":
        os.environ.update({"APPIMAGE_EXTRACT_AND_RUN": "1", "NO_STRIP": "1", "PATCHELF": "/usr/bin/patchelf"})
    output = root / "bin/desktop-release" / f"{system}-{architecture}"
    output.mkdir(parents=True, exist_ok=False)
    rust = [sys.executable, root / "crates/acorn-web/scripts/rust.py"]
    # Select the toolchain's native compiler; frontend setup owns its WASM target.
    run("make", "web-build", "WEB_BASE_PATH=/", cwd=root)
    for package, binary in [("acorn-cli", "acorn"), ("acorn-daemon", "acornd")]:
        features = ["--features", "exec"] if binary == "acorn" else []
        run(*rust, "cargo", "build", "--release", "--locked", "-p", package, "--bin", binary, *features, cwd=root)
    signing = ["--signing-identity", identity] if system == "macos" else []
    run(sys.executable, root / "crates/acorn-desktop/stage-companion.py", "--profile", "release", *signing, cwd=root)
    frontend = root / "target/dx/acorn-web/release/web/public"
    skill = root / "target/acorn-skill/acorn-skill.zip"
    catalog = root / "target/skills/catalog.json"
    inventory, frontend_hash = frontend_evidence(frontend, skill, catalog)
    # Direct Cargo build avoids Tauri's development companion staging hook.
    run(*rust, "cargo", "build", "--release", "--locked", "-p", "acorn-desktop", "--features", "custom-protocol", cwd=root)
    run(*rust, "cargo", "tauri", "bundle", "--bundles", "app" if system == "macos" else "deb,appimage",
        "--config", "tauri.bundle.conf.json", "--features", "custom-protocol", "--ci", "--no-sign", cwd=root / "crates/acorn-desktop")
    with tempfile.TemporaryDirectory(prefix="acorn-desktop-release-") as temporary:
        if system == "macos":
            artifacts = macos_artifact(root, Path(temporary), output, version, architecture, identity, profile)
        else:
            artifacts = linux_artifacts(root, Path(temporary), output, version, architecture)
    after, _ = frontend_evidence(frontend, skill, catalog)
    if after != inventory or provenance(root, version) != revision:
        raise ValueError("Release inputs changed during the build")
    rows = [{"channel": channel, "artifact": {
        "architecture": architecture,
        "companion_sha256": digest(root / "target/desktop-companion/acorn"),
        "daemon_sha256": digest(root / "target/desktop-companion/acornd"),
        "frontend_sha256": frontend_hash,
        "revision": revision,
        "sha256": digest(path),
        "signed_and_notarized": system == "macos",
        "skill_sha256": digest(skill),
        "skills_sha256": digest(catalog),
        "url": f"{REGISTRY}/{version}/{path.name}",
        "version": version,
    }} for channel, path in artifacts]
    for _, path in artifacts:
        (output / f"{path.name}.sha256").write_text(f"{digest(path)}  {path.name}\n")
    (output / "frontend-files.json").write_bytes(inventory)
    (output / "build-evidence.json").write_text(json.dumps({
        "artifacts": rows, "schema_version": 1, "state": "awaiting_acceptance",
    }, indent=2, sort_keys=True) + "\n")
    print(f"Candidate bundles and build evidence: {output}. Installation acceptance and publication remain required.")

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    try:
        build(ROOT)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error)) from error
