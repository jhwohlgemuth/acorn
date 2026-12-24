#!/usr/bin/env python3
"""Stage every declared ACORN-owned skill as one deterministic catalog.

Output (default target/skills/):
  catalog.json                 schema 1: app version, source revision and one entry per skill
  <id>/SKILL.md                the raw skill definition
  <id>/<id>-skill.zip          the complete skill folder, entries prefixed with "<id>/"
  <id>/manifest.json           per-skill manifest: file hashes, revision, compatibility

The ACORN skill's archive is byte-identical to the legacy acorn-skill.zip, which
scripts/package-acorn-skill.py still stages under target/acorn-skill/ as a
compatibility alias.
"""
import argparse
import hashlib
import io
import json
from pathlib import Path, PurePosixPath
import posixpath
import re
import subprocess
from urllib.parse import unquote, urlsplit
import zipfile

SKILLS = (
    ("acorn", "crates/acorn-cli/assets/skills/acorn"),
    ("diagrams", ".agents/skills/diagrams"),
    ("planning", ".agents/skills/planning"),
    ("praxis", ".agents/skills/praxis"),
)
SOURCE = "https://code.ornl.gov/metascience/acorn"
LIMIT = 8 * 1024 * 1024
FENCE = re.compile(r"^ {0,3}(```|~~~).*?^ {0,3}\1[^\n]*$", re.MULTILINE | re.DOTALL)
RUBRIC_CATALOG = "references/rubric.md"
RUBRIC_TOOL = "@ast-grep/cli 0.51.4"
RULE_ID = re.compile(r"\b((?:PLN|PRX)-[A-Z]+-\d{2})\b")


def digest(content):
    return hashlib.sha256(content).hexdigest()


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args])


def front_matter(text):
    """Read top-level scalar fields, including `|` and `>` blocks, without a YAML dependency."""
    match = re.match(r"---\r?\n(.*?)\r?\n---\r?\n", text, re.DOTALL)
    lines = match[1].splitlines() if match else []
    fields = {}
    index = 0
    while index < len(lines):
        field = re.match(r"^([A-Za-z][\w-]*):\s*(.*)$", lines[index])
        index += 1
        if field and field[2] in {"|", ">", "|-", ">-"}:
            block = []
            while index < len(lines) and (not lines[index].strip() or lines[index].startswith((" ", "\t"))):
                block.append(lines[index].strip())
                index += 1
            fields[field[1]] = (" " if field[2].startswith(">") else "\n").join(block).strip()
        elif field:
            fields[field[1]] = field[2].strip().strip("\"'")
    return fields


def check_files(files):
    """Reject private, unsafe or link-incomplete skill files."""
    if "SKILL.md" not in files:
        raise ValueError("Missing SKILL.md")
    for name, content in files.items():
        path = PurePosixPath(name)
        if path.is_absolute() or ".." in path.parts or "\\" in name:
            raise ValueError("Invalid archive path: " + name)
        if any(part.startswith(".") or part in {"__pycache__", "node_modules"} for part in path.parts):
            raise ValueError("Unpublishable skill file: " + name)
        if path.suffix.lower() in {".pyc", ".pem", ".key"}:
            raise ValueError("Unpublishable skill file: " + name)
        if path.suffix.lower() == ".md":
            text = FENCE.sub("", content.decode("utf-8"))
            targets = re.findall(r"\]\(<?([^\s)>]+)>?(?:\s+[^)]*)?\)", text)
            targets += re.findall(r"^\s*\[[^]]+\]:\s*<?([^\s>]+)>?", text, re.MULTILINE)
            for target in targets:
                url = urlsplit(target)
                if url.scheme or url.netloc or not url.path:
                    continue
                relative = PurePosixPath(posixpath.normpath(str(path.parent / unquote(url.path))))
                if relative.is_absolute() or ".." in relative.parts or str(relative) not in files:
                    raise ValueError("Missing or out-of-bundle reference: " + name + " -> " + target)


def archive(skill, files):
    stream = io.BytesIO()
    with zipfile.ZipFile(stream, "w", compression=zipfile.ZIP_STORED) as bundle:
        for name, content in sorted(files.items()):
            entry = zipfile.ZipInfo(skill + "/" + name, (1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            bundle.writestr(entry, content)
    archive_bytes = stream.getvalue()
    if len(archive_bytes) > LIMIT:
        raise ValueError("Skill archive exceeds 8 MiB: " + skill)
    return archive_bytes


def rubric(files):
    """Summarize a skill's rubric: every ast-grep rule file, plus the rules its catalog says Python checks."""
    rules = []
    for name, content in sorted(files.items()):
        if name.startswith("rubric/") and name.endswith(".yml"):
            text = content.decode("utf-8")
            identifier = re.search(r"^id:\s*(\S+)", text, re.MULTILINE)
            severity = re.search(r"^severity:\s*(\S+)", text, re.MULTILINE)
            language = re.search(r"^language:\s*(\S+)", text, re.MULTILINE)
            message = re.search(r"^message:\s*(.+?)\s*$", text, re.MULTILINE)
            rule = RULE_ID.search(text)
            rules.append({
                "enforcer": "ast-grep",
                "id": identifier[1] if identifier else PurePosixPath(name).stem,
                "language": language[1] if language else "",
                "message": unquote_scalar(message[1]) if message else "",
                "rule": rule[1] if rule else "",
                "severity": severity[1] if severity else "",
            })
    catalog_text = files.get(RUBRIC_CATALOG, b"").decode("utf-8")
    for line in catalog_text.splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) > 3 and RULE_ID.fullmatch(cells[0]) and cells[2] == "`python`":
            rules.append({"enforcer": "python", "id": cells[0].lower(), "language": "", "message": cells[1], "rule": cells[0], "severity": cells[3]})
    version = re.search(r"^Rubric version: \*\*(\d+)\*\*", catalog_text, re.MULTILINE)
    return {
        "catalog": RUBRIC_CATALOG,
        "languages": sorted({rule["language"] for rule in rules if rule["language"]}),
        "rules": rules,
        "tool": RUBRIC_TOOL,
        "version": version[1] if version else "",
    } if rules else None


def unquote_scalar(value):
    """Drop the quotes around a one-line YAML scalar."""
    quoted = len(value) > 1 and value[0] == value[-1] and value[0] in "\"'"
    return value[1:-1] if quoted else value


def compatibility(skill, version):
    return {"browser": "preview", "cli": version, "desktop": "planned"} if skill == "acorn" else {"agents": "Agent Skills specification", "browser": "preview", "desktop": "planned"}


def package(skill, source_path, files, version, revision, dirty):
    """Build one skill's definition, archive and manifest after checking its files."""
    check_files(files)
    fields = front_matter(files["SKILL.md"].decode("utf-8"))
    if fields.get("name") != skill:
        raise ValueError(f"SKILL.md name {fields.get('name')!r} does not match declared skill {skill!r}")
    if not fields.get("description"):
        raise ValueError("SKILL.md has no description: " + skill)
    hashes = {name: digest(content) for name, content in sorted(files.items())}
    archive_name = skill + "-skill.zip"
    archive_bytes = archive(skill, files)
    manifest = {
        "appVersion": version,
        "archive": {"file": archive_name, "sha256": digest(archive_bytes)},
        "compatibility": compatibility(skill, version),
        "definition": {"file": "SKILL.md", "sha256": hashes["SKILL.md"]},
        "description": fields["description"],
        "files": hashes,
        "id": skill,
        "schemaVersion": 1,
        "skillRevision": digest(json.dumps(hashes, sort_keys=True, separators=(",", ":")).encode()),
        "source": SOURCE,
        "sourceDirty": dirty,
        "sourcePath": source_path,
        "sourceRevision": revision,
    }
    extra = rubric(files)
    manifest = {**manifest, "rubric": extra} if extra else manifest
    return {"archive": archive_bytes, "definition": files["SKILL.md"], "manifest": manifest}


def encode(value):
    return (json.dumps(value, indent=2, sort_keys=True) + "\n").encode()


def catalog(bundles, version, revision, dirty):
    """Lay out the catalog directory from packaged skills."""
    ids = [skill for skill, _ in bundles]
    if len(ids) != len(set(ids)):
        raise ValueError("Duplicate skill ID in declaration")
    artifacts = {}
    entries = []
    for skill, bundle in bundles:
        manifest = bundle["manifest"]
        manifest_bytes = encode(manifest)
        artifacts[f"{skill}/SKILL.md"] = bundle["definition"]
        artifacts[f"{skill}/{manifest['archive']['file']}"] = bundle["archive"]
        artifacts[f"{skill}/manifest.json"] = manifest_bytes
        entries.append({
            "archive": {"file": f"{skill}/{manifest['archive']['file']}", "sha256": manifest["archive"]["sha256"]},
            "compatibility": manifest["compatibility"],
            "definition": {"file": f"{skill}/SKILL.md", "sha256": manifest["definition"]["sha256"]},
            "description": manifest["description"],
            "fileCount": len(manifest["files"]),
            "id": skill,
            "manifest": {"file": f"{skill}/manifest.json", "sha256": digest(manifest_bytes)},
            "skillRevision": manifest["skillRevision"],
            "sourcePath": manifest["sourcePath"],
        })
    artifacts["catalog.json"] = encode({
        "aliases": {"acorn-skill": {"archive": "acorn-skill.zip", "skill": "acorn"}},
        "appVersion": version,
        "schemaVersion": 1,
        "skills": entries,
        "source": SOURCE,
        "sourceDirty": dirty,
        "sourceRevision": revision,
    })
    return artifacts


def legacy(bundle, files):
    """The frozen target/acorn-skill/ layout, byte-compatible with earlier releases."""
    manifest = bundle["manifest"]
    legacy_manifest = {key: manifest[key] for key in ("appVersion", "compatibility", "definition", "files", "schemaVersion", "skillRevision", "source", "sourceDirty", "sourcePath", "sourceRevision")}
    legacy_manifest["archive"] = {"file": "acorn-skill.zip", "sha256": manifest["archive"]["sha256"]}
    return {
        **{"acorn/" + name: content for name, content in files.items()},
        "SKILL.md": bundle["definition"],
        "acorn-skill.zip": bundle["archive"],
        "manifest.json": encode(legacy_manifest),
    }


def stage(output, artifacts, check=False):
    """Reject stale staging or replace only this packager's dedicated directory."""
    if output.is_symlink():
        raise ValueError("Output must not be a symlink")
    existing = tuple(output.rglob("*")) if output.exists() else ()
    if any(path.is_symlink() for path in existing):
        raise ValueError("Staging contains a symlink")
    actual = {path.relative_to(output).as_posix(): path.read_bytes() for path in existing if path.is_file()}
    if check:
        if actual != artifacts:
            raise ValueError("Skill staging is stale: regenerate for the current version and source")
    else:
        for name in sorted(set(actual) - set(artifacts)):
            (output / name).unlink()
        for name, content in artifacts.items():
            destination = output / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(content)


def workspace_version(root):
    text = (root / "Cargo.toml").read_text()
    section = re.search(r"^\[workspace\.package\]\s*\n(.*?)(?=^\[|\Z)", text, re.MULTILINE | re.DOTALL)
    version = re.search(r'^version\s*=\s*"([^"]+)"', section[1], re.MULTILINE) if section else None
    if not version:
        raise ValueError("Missing workspace.package.version")
    return version[1]


def read_source(root, source_path):
    """Read tracked and untracked, non-ignored files of one declared skill."""
    source = root / source_path
    if not source.is_dir() or source.is_symlink():
        raise ValueError("Missing or symlinked skill source: " + source_path)
    names = git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", source_path).decode().split("\0")
    paths = sorted({Path(name) for name in names if name and (root / name).is_file()})
    if any((root / path).is_symlink() or any(parent.is_symlink() for parent in (root / path).parents) for path in paths):
        raise ValueError("Skill source must not contain symlinks: " + source_path)
    return {path.relative_to(source_path).as_posix(): (root / path).read_bytes() for path in paths}


def build(root, skills=SKILLS):
    """Package every declared skill; return (catalog artifacts, ACORN files, ACORN bundle)."""
    version = workspace_version(root)
    revision = git(root, "rev-parse", "HEAD").decode().strip()
    sources = {skill: read_source(root, path) for skill, path in skills}
    dirty = {skill: bool(git(root, "status", "--porcelain", "--", path, "Cargo.toml")) for skill, path in skills}
    bundles = [(skill, package(skill, path, sources[skill], version, revision, dirty[skill])) for skill, path in skills]
    return catalog(bundles, version, revision, any(dirty.values())), sources.get("acorn"), dict(bundles).get("acorn")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--check", action="store_true", help="Reject stale or missing staging")
    parser.add_argument("--output", type=Path, default=Path("target/skills"))
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = root / args.output
    if not output.resolve().is_relative_to((root / "target").resolve()) or output.name != "skills":
        parser.error("Output must be a skills directory beneath target/")
    try:
        artifacts, files, bundle = build(root)
        stage(output, artifacts, args.check)
        stage(output.parent / "acorn-skill", legacy(bundle, files), args.check)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, str(error) + "\n")
    print("Skill catalog verified" if args.check else "Skill catalog staged")


if __name__ == "__main__":
    main()
