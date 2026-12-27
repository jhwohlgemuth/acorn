#!/usr/bin/env python3
"""Write the ACORN skill's CLI starter guide from the app in tests/cli-starter/.

The app is compiled and tested, so the guide cannot show code that does not build. With --check this script writes
nothing, and fails when the guide or the version of an acorn-* dependency is out of date.
"""
import argparse
from pathlib import Path
import re

APP = "tests/cli-starter"
# In reading order: settings, then the program from the outside in.
FILES = (
    "Cargo.toml",
    "clippy.toml",
    "rustfmt.toml",
    "src/main.rs",
    "src/cli.rs",
    "src/commands/mod.rs",
    "src/commands/check/mod.rs",
    "src/commands/check/tests.rs",
    "tests/check.rs",
)
GUIDE = "crates/acorn-cli/assets/skills/acorn/references/cli-starter.md"
INTRODUCTION = """# CLI starter

A small complete app, `sprout`, that follows the decisions in [New CLI apps](./new-cli.md). It builds as written, and its lints and tests pass. Copy each file to the path in its heading, rename `sprout` and `SPROUT_`, and replace the `check` command.
"""
PIN = re.compile(r'^(acorn-[a-z]+ = (?:\{ version = )?")([^"]+)(")', re.MULTILINE)
# Files that only this repository needs.
REPOSITORY = {".cargo/config.toml", ".gitignore", "Cargo.lock", "README.md"}


def guide(files):
    """Show each file under its path."""
    sections = []
    for name, content in files.items():
        if "```" in content:
            raise ValueError(f"{APP}/{name} holds a code fence, which would end its block in the guide")
        language = {".rs": "rust", ".toml": "toml"}[Path(name).suffix]
        sections.append(f"\n## `{name}`\n\n```{language}\n{content.rstrip()}\n```\n")
    return INTRODUCTION + "".join(sections)


def pinned(manifest, version):
    """Set the version of each acorn-* dependency, because ACORN's crates are released together."""
    return PIN.sub(lambda match: match[1] + version + match[3], manifest)


def read(root):
    """Read the app's files in reading order, and refuse files that the guide would leave out."""
    app = root / APP
    names = {path.relative_to(app).as_posix() for path in app.rglob("*") if path.is_file() and path.relative_to(app).parts[0] != "target"}
    unknown = sorted(names - set(FILES) - REPOSITORY)
    if unknown:
        raise ValueError(f"Add {', '.join(unknown)} to FILES in scripts/build-cli-starter.py, so the guide shows it")
    return {name: (app / name).read_text(encoding="utf-8") for name in FILES}


def workspace_version(root):
    """Read the version that every ACORN crate shares."""
    manifest = (root / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^\[workspace\.package\][^\[]*?^version = "([^"]+)"', manifest, re.MULTILINE | re.DOTALL)[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="Fail when the guide is out of date, and write nothing")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    try:
        files = read(root)
        current = {f"{APP}/Cargo.toml": files["Cargo.toml"], GUIDE: (root / GUIDE).read_text(encoding="utf-8")}
        files["Cargo.toml"] = pinned(files["Cargo.toml"], workspace_version(root))
        wanted = {f"{APP}/Cargo.toml": files["Cargo.toml"], GUIDE: guide(files)}
    except (OSError, ValueError) as error:
        parser.exit(1, f"{error}\n")
    stale = [name for name, content in wanted.items() if content != current[name]]
    if args.check and stale:
        parser.exit(1, f"{', '.join(stale)} out of date; run make cli-starter\n")
    for name in stale:
        (root / name).write_text(wanted[name], encoding="utf-8", newline="\n")
    print("\n".join(f"Wrote {name}" for name in stale) or "The CLI starter guide matches the app")


if __name__ == "__main__":
    main()
