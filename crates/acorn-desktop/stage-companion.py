"""Stage only the checkout-built, version-matched ACORN executable."""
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

root = Path(__file__).resolve().parents[2]
version = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]["version"]
name = "acorn.exe" if os.name == "nt" else "acorn"
source = root / "target" / "debug" / name
if sys.platform == "linux":
    # linuxdeploy must see its final RPATH before the executable digest is pinned.
    subprocess.run([os.environ.get("PATCHELF", "patchelf"), "--set-rpath", "$ORIGIN", source], check=True)
    library_source = Path(subprocess.check_output(["pkg-config", "--variable=libdir", "openssl"], text=True).strip())
    library_destination = root / "target" / "desktop-libraries"
    library_destination.mkdir(parents=True, exist_ok=True)
    for library in ["libcrypto.so.3", "libssl.so.3"]:
        shutil.copy2(library_source / library, library_destination / library)
actual = subprocess.check_output([source, "--version"], text=True).strip().split()
if version not in actual:
    raise SystemExit("Companion version does not match workspace")
destination = root / "target" / "desktop-companion"
destination.mkdir(parents=True, exist_ok=True)
shutil.copy2(source, destination / name)
digest = hashlib.sha256()
with (destination / name).open("rb") as companion:
    for chunk in iter(lambda: companion.read(1024 * 1024), b""):
        digest.update(chunk)
(destination / "acorn.sha256").write_text(digest.hexdigest() + "\n")

# Direct cargo runs resolve resource files beside the native executable.
runtime = root / "target" / "debug" / "companion"
runtime.mkdir(parents=True, exist_ok=True)
shutil.copy2(destination / name, runtime / name)
