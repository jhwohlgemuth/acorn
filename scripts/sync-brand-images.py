#!/usr/bin/env python3
"""Keep one source for each shared ACORN image: crates/acorn-sdk/assets/.

Banners in the documentation load acorn.svg and leaf.svg by relative path, so those two files must exist there. This
script writes them from the SDK. With --check it writes nothing, and fails when such a copy was changed or when any other
file in the repository holds an SDK image, also in another color, position or label.
"""
import argparse
from collections import Counter
import hashlib
from pathlib import Path
import re
import subprocess

COMMAND = re.compile(r"([A-Za-z])([^A-Za-z]*)")
# Written from docs/src/_assets/ by crates/acorn-web/design-system/build.mjs and checked by `make design-check`.
CONTROLLED = {"crates/acorn-web/design-system/assets/acorn.svg", "crates/acorn-web/design-system/assets/leaf.svg"}
COPIES = {"docs/src/_assets/acorn.svg": "acorn.svg", "docs/src/_assets/leaf.svg": "leaf.svg"}
IMAGES = (".gif", ".ico", ".jpeg", ".jpg", ".png", ".svg", ".webp")
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")
# Elements beside paths mean that a file composes an image into another one, such as an app icon.
OTHER_SHAPES = re.compile(r"<(?:circle|ellipse|image|line|polygon|polyline|rect|text|use)\b")
PATH = re.compile(r"""\sd=(["'])(.*?)\1""", re.DOTALL)
# Two exports of one drawing can split a curve differently, so a copy need not match in every segment.
SIMILARITY = 0.9
SOURCE = "crates/acorn-sdk/assets"


def segments(content):
    """Count the path segments of an SVG by command and relative size, which a color, label or offset does not change."""
    text = content.decode("utf-8", errors="replace")
    if OTHER_SHAPES.search(text):
        return Counter()
    parts = (part for _, path in PATH.findall(text) for part in COMMAND.findall(path))
    size = lambda command, values: tuple(float(value) for value in NUMBER.findall(values)) if command.islower() else ()
    return Counter((command, size(command, values)) for command, values in parts)


def is_copy(name, content, original, source):
    """Whether an image file shows the same drawing or pixels as an SDK image."""
    if hashlib.sha256(content).digest() == hashlib.sha256(source).digest():
        return True
    if not (name.lower().endswith(".svg") and original.endswith(".svg")):
        return False
    found, expected = segments(content), segments(source)
    most = max(found.total(), expected.total())
    return most > 0 and (found & expected).total() / most >= SIMILARITY


def sources(root):
    """Read the SDK images by file name."""
    images = {path.name: path.read_bytes() for path in sorted((root / SOURCE).iterdir()) if path.suffix in IMAGES}
    missing = sorted(set(COPIES.values()) - images.keys())
    if missing:
        raise ValueError(f"{SOURCE} has no {', '.join(missing)}")
    return images


def candidates(root):
    """List tracked and new image files outside the SDK, leaving out ignored ones."""
    command = ["git", "-C", str(root), "ls-files", "-z", "--cached", "--others", "--exclude-standard"]
    names = subprocess.run(command, check=True, capture_output=True).stdout.decode().split("\0")
    known = CONTROLLED | COPIES.keys()
    return sorted({name for name in names if name.lower().endswith(IMAGES) and name not in known and not name.startswith(SOURCE + "/")})


def problems(root):
    """Describe each changed copy and each duplicate."""
    images = sources(root)
    current = lambda copy: (root / copy).read_bytes() if (root / copy).is_file() else None
    changed = [f"{copy} differs from {SOURCE}/{name}; run make brand-images" for copy, name in sorted(COPIES.items()) if current(copy) != images[name]]
    files = [name for name in candidates(root) if (root / name).is_file()]
    duplicates = [
        f"{name} is a copy of {SOURCE}/{original}; use the image from acorn-sdk"
        for name in files
        for content in [(root / name).read_bytes()]
        for original, source in images.items()
        if is_copy(name, content, original, source)
    ]
    return changed + duplicates


def write(root):
    """Write the copies that must exist and return the ones that changed."""
    images = sources(root)
    stale = [copy for copy, name in sorted(COPIES.items()) if not (root / copy).is_file() or (root / copy).read_bytes() != images[name]]
    for copy in stale:
        (root / copy).write_bytes(images[COPIES[copy]])
    return stale


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="Fail on a changed copy or a new duplicate, and write nothing")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    try:
        if args.check:
            found = problems(root)
            if found:
                parser.exit(1, "\n".join(found) + "\n")
            print("Shared images have one source")
        else:
            written = write(root)
            print("\n".join(f"Wrote {name}" for name in written) or "Copies are up to date")
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
