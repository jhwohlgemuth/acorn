#!/usr/bin/env python3
"""Stage the ACORN skill's frozen acorn-skill/ compatibility layout.

This is the compatibility path for the skill catalog built by package-skills.py:
the archive is the catalog's acorn/acorn-skill.zip, byte for byte, and the
manifest keeps the original schema so existing release hashes and readers stay valid.
"""
import argparse
import importlib.util
from pathlib import Path
import subprocess

SPEC = importlib.util.spec_from_file_location("package_skills", Path(__file__).with_name("package-skills.py"))
SKILLS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SKILLS)
SOURCE = Path(dict(SKILLS.SKILLS)["acorn"])
digest = SKILLS.digest
stage = SKILLS.stage
workspace_version = SKILLS.workspace_version


def package(files, version, revision, dirty):
    """Build the legacy acorn-skill/ artifacts from ACORN skill files."""
    return SKILLS.legacy(SKILLS.package("acorn", SOURCE.as_posix(), files, version, revision, dirty), files)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Reject stale or missing staging")
    parser.add_argument("--output", type=Path, default=Path("target/acorn-skill"))
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = root / args.output
    if not output.resolve().is_relative_to((root / "target").resolve()) or output.name != "acorn-skill":
        parser.error("Output must be an acorn-skill directory beneath target/")
    try:
        files = SKILLS.read_source(root, SOURCE.as_posix())
        dirty = bool(SKILLS.git(root, "status", "--porcelain", "--", str(SOURCE), "Cargo.toml"))
        artifacts = package(files, workspace_version(root), SKILLS.git(root, "rev-parse", "HEAD").decode().strip(), dirty)
        stage(output, artifacts, args.check)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, str(error) + "\n")
    print("Skill bundle verified" if args.check else "Skill bundle staged")


if __name__ == "__main__":
    main()
