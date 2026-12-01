"""Stage checkout-built, version-matched ACORN and daemon executables."""
import argparse
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
try:
    import tomllib
except ModuleNotFoundError:
    import tomli as tomllib

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--profile", choices=["debug", "release"], default="debug")
parser.add_argument("--signing-identity", help="Installed macOS Developer ID Application identity")
arguments = parser.parse_args()
if arguments.signing_identity and (sys.platform != "darwin" or not arguments.signing_identity.startswith("Developer ID Application: ")):
    parser.error("Signing requires macOS and an installed Developer ID Application identity")
root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
destination = root / "target" / "desktop-companion"
destination.mkdir(parents=True, exist_ok=True)
# Direct cargo runs resolve resource files beside the native executable.
runtime = root / "target" / arguments.profile / "companion"
runtime.mkdir(parents=True, exist_ok=True)
if sys.platform == "linux":
    library_source = Path(subprocess.check_output(["pkg-config", "--variable=libdir", "openssl"], text=True).strip())
    library_destination = root / "target" / "desktop-libraries"
    library_destination.mkdir(parents=True, exist_ok=True)
    for library in ["libcrypto.so.3", "libssl.so.3"]:
        shutil.copy2(library_source / library, library_destination / library)

for binary, package in [("acorn", "acorn-cli"), ("acornd", "acorn-daemon")]:
    name = binary + (".exe" if os.name == "nt" else "")
    source = root / "target" / arguments.profile / name
    if sys.platform == "linux":
        # linuxdeploy must see its final RPATH before the executable digest is pinned.
        subprocess.run([os.environ.get("PATCHELF", "patchelf"), "--set-rpath", "$ORIGIN", source], check=True)
    actual = subprocess.check_output([source, "--version"], text=True).strip()
    if actual != f"{package} {version}":
        raise SystemExit(f"{binary} version does not match workspace")
    shutil.copy2(source, destination / name)
    if arguments.signing_identity:
        # Pin the signed bytes; later app sealing must not sign these resources again.
        subprocess.run(["codesign", "--force", "--options", "runtime", "--timestamp", "--sign", arguments.signing_identity, destination / name], check=True)
        subprocess.run(["codesign", "--verify", "--strict", destination / name], check=True)
    digest = hashlib.sha256()
    with (destination / name).open("rb") as companion:
        for chunk in iter(lambda: companion.read(1024 * 1024), b""):
            digest.update(chunk)
    (destination / f"{binary}.sha256").write_text(digest.hexdigest() + "\n")
    shutil.copy2(destination / name, runtime / name)
