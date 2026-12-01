"""Generate or publish the verified manual preview cask in the existing ACORN tap."""
import argparse
import base64
import json
from pathlib import Path
import re
import subprocess
import tempfile

from build import digest

PROJECT = "projects/research-enablement%2Fhomebrew-acorn"
FILE = "Casks/acorn-desktop-preview.rb"


def generate(directory, publish=False):
    evidence = json.loads((directory / "build-evidence.json").read_text())
    receipt = json.loads((directory / "publication.json").read_text())
    name = evidence["archive"]
    identity = re.fullmatch(r"(\d+\.\d+\.\d+)-unsigned-release-\d{8}T\d{6}Z", directory.name)
    if not identity:
        raise ValueError("A published optimized manual package is required")
    if name != f"acorn-desktop-{identity[1]}-macos-aarch64-unsigned-release.zip" or digest(directory / name) != evidence["archive_sha256"]:
        raise ValueError("Archive changed since publication")
    url = f"https://code.ornl.gov/api/v4/projects/research-enablement%2Facorn/packages/generic/acorn-desktop-manual/{directory.name}/{name}"
    if receipt.get("verification") != "authenticated and anonymous download SHA-256" or url not in receipt.get("urls", []):
        raise ValueError("Public download verification is required before cask generation")
    content = f'''cask "acorn-desktop-preview" do
  version "{directory.name}"
  sha256 "{evidence['archive_sha256']}"

  url "{url}"
  name "ACORN Desktop Preview"
  desc "Research activity workspace"
  homepage "https://www.jasonwohlgemuth.com/acorn"

  depends_on arch: :arm64

  app "ACORN.app"

  caveats <<~EOS
    This preview is ad-hoc signed without Developer ID or Apple notarization.
    macOS may require explicit approval before opening it. Acceptance is pending.
    The separately installed ACORN CLI and user-managed Skills are unchanged.
  EOS
end
'''
    cask = directory / "acorn-desktop-preview.rb"
    cask.write_text(content)
    subprocess.run(["ruby", "-c", str(cask)], check=True)
    if publish:
        command = ["glab", "api", "--hostname", "code.ornl.gov"]
        existing = subprocess.run([*command, f"{PROJECT}/repository/files/Casks%2Facorn-desktop-preview.rb?ref=main"], capture_output=True, text=True, timeout=60)
        current = json.loads(existing.stdout) if existing.returncode == 0 else None
        if current is None and "404" not in existing.stderr:
            raise ValueError("Cannot inspect the existing cask; check tap access")
        if current is None or base64.b64decode(current["content"]).decode() != content:
            action = {"action": "create" if current is None else "update", "file_path": FILE, "content": content}
            if current is not None:
                action["last_commit_id"] = current["last_commit_id"]
            body = {"branch": "main", "commit_message": f"Publish ACORN desktop preview {directory.name}", "actions": [action]}
            with tempfile.TemporaryDirectory(prefix="acorn-cask-") as temporary:
                request = Path(temporary) / "commit.json"
                request.write_text(json.dumps(body))
                result = subprocess.run([*command, "--method", "POST", f"{PROJECT}/repository/commits", "--input", str(request)], capture_output=True, text=True, timeout=60)
                if result.returncode != 0:
                    raise ValueError("Tap commit failed; existing CLI formula was not included in this change")
                print(json.loads(result.stdout)["web_url"])
        verified = subprocess.run([*command, f"{PROJECT}/repository/files/Casks%2Facorn-desktop-preview.rb?ref=main"], capture_output=True, text=True, check=True, timeout=60)
        if base64.b64decode(json.loads(verified.stdout)["content"]).decode() != content:
            raise ValueError("Published cask differs from the generated content")
    print(f"Cask: {cask}")
    print("brew tap research-enablement/acorn https://code.ornl.gov/research-enablement/homebrew-acorn.git")
    print("brew install --cask research-enablement/acorn/acorn-desktop-preview")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--publish", action="store_true")
    arguments = parser.parse_args()
    try:
        generate(arguments.directory.resolve(), arguments.publish)
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        raise SystemExit(str(error)) from error
