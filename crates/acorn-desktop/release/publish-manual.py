"""Publish a manual package to the fixed ACORN GitLab preview namespace."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile

from build import digest

PROJECT = "projects/research-enablement%2Facorn"
HOST = "code.ornl.gov"


def api(method, endpoint, destination=None, source=None):
    command = ["glab", "api", "--hostname", HOST, "--method", method, endpoint]
    if source is not None:
        command.extend(["--header", "Content-Type: application/octet-stream", "--input", str(source)])
    if destination is None:
        result = subprocess.run(command, capture_output=True, timeout=600)
    else:
        with destination.open("wb") as output:
            result = subprocess.run(command, stdout=output, stderr=subprocess.PIPE, timeout=600)
    return result


def public_download(url, destination):
    subprocess.run(["curl", "--fail", "--silent", "--show-error", "--proto", "=https", "--max-time", "600",
                    "--max-filesize", str(2 * 1024**3), "--output", str(destination), url], check=True, timeout=610)


def publish(directory):
    evidence = json.loads((directory / "build-evidence.json").read_text())
    name = evidence["archive"]
    if Path(name).name != name or not name.endswith(".zip"):
        raise ValueError("Invalid archive filename")
    if evidence.get("signature") != "ad-hoc" or evidence.get("signed_and_notarized") is not False:
        raise ValueError("Use the accepted-release publisher for signed/notarized artifacts")
    version = directory.name
    if not re.fullmatch(r"\d+\.\d+\.\d+-unsigned-(debug|release)-\d{8}T\d{6}Z", version):
        raise ValueError("Expected the immutable manual-package output directory")
    if digest(directory / name) != evidence["archive_sha256"]:
        raise ValueError("Archive no longer matches its build evidence")
    filenames = [name, name + ".sha256", "INSTALL.txt", "frontend-files.json", "build-evidence.json"]
    hashes = {filename: digest(directory / filename) for filename in filenames}
    urls = []
    with tempfile.TemporaryDirectory(prefix="acorn-manual-publish-") as temporary:
        downloaded = Path(temporary) / "artifact"
        for filename in filenames:
            endpoint = f"{PROJECT}/packages/generic/acorn-desktop-manual/{version}/{filename}"
            existing = api("GET", endpoint, downloaded)
            if existing.returncode == 0:
                if digest(downloaded) != hashes[filename]:
                    raise ValueError("Refusing to overwrite different published bytes: " + filename)
            elif b"404" in existing.stderr:
                if digest(directory / filename) != hashes[filename]:
                    raise ValueError("Local artifact changed before upload")
                uploaded = api("PUT", endpoint, source=directory / filename)
                if uploaded.returncode != 0:
                    raise ValueError("Upload failed; earlier files may persist. Check GitLab authentication and retry the same directory.")
            else:
                raise ValueError("Cannot inspect existing package; check GitLab authentication/reachability")
            verified = api("GET", endpoint, downloaded)
            if verified.returncode != 0 or digest(downloaded) != hashes[filename]:
                raise ValueError("Published-byte verification failed: " + filename)
            url = "https://" + HOST + "/api/v4/" + endpoint
            public_download(url, downloaded)
            if digest(downloaded) != hashes[filename]:
                raise ValueError("Anonymous download hash mismatch: " + filename)
            urls.append(url)
    (directory / "publication.json").write_text(json.dumps({"channel": "manual-preview", "urls": urls,
        "verification": "authenticated and anonymous download SHA-256", "signed_and_notarized": False}, indent=2) + "\n")
    print("Published manual preview; Install/Homebrew availability remains unchanged.")
    print("\n".join(urls))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    arguments = parser.parse_args()
    try:
        publish(arguments.directory.resolve())
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
