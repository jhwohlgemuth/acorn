"""Release invariants for the multi-skill catalog."""
import importlib.util
import io
import json
from pathlib import Path
import re
import subprocess
import tempfile
import unittest
import zipfile

ROOT = Path(__file__).parents[2]
SPEC = importlib.util.spec_from_file_location("package_skills", ROOT / "scripts" / "package-skills.py")
SKILLS = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SKILLS)
LEGACY_SPEC = importlib.util.spec_from_file_location("package_acorn_skill", ROOT / "scripts" / "package-acorn-skill.py")
LEGACY = importlib.util.module_from_spec(LEGACY_SPEC)
LEGACY_SPEC.loader.exec_module(LEGACY)


def definition(name, body=b""):
    return b"---\nname: " + name.encode() + b"\ndescription: |\n  Test skill.\n  Second line.\n---\n" + body


def bundle(name, files):
    return (name, SKILLS.package(name, "skills/" + name, files, "1.2.3", "a" * 40, False))


class CatalogTests(unittest.TestCase):
    def test_acorn_archive_matches_legacy_alias(self):
        files = {"SKILL.md": definition("acorn")}
        artifacts = SKILLS.catalog([bundle("acorn", files)], "1.2.3", "a" * 40, False)
        self.assertEqual(artifacts["acorn/acorn-skill.zip"], LEGACY.package(files, "1.2.3", "a" * 40, False)["acorn-skill.zip"])
    def test_block_scalar_description_is_read(self):
        manifest = bundle("planning", {"SKILL.md": definition("planning")})[1]["manifest"]
        self.assertEqual(manifest["description"], "Test skill.\nSecond line.")
    def test_catalog_is_reproducible_and_hashes_match(self):
        files = {"SKILL.md": definition("praxis", b"[r](references/r.md)"), "references/r.md": b"r", "rubric/x.yml": b"id: x\nlanguage: rust\nseverity: error\nmessage: Avoid x.\nnote: PRX-ERR-01\n"}
        first = SKILLS.catalog([bundle("praxis", files)], "1.2.3", "a" * 40, False)
        second = SKILLS.catalog([bundle("praxis", dict(reversed(list(files.items()))))], "1.2.3", "a" * 40, False)
        self.assertEqual(first, second)
        entry = json.loads(first["catalog.json"])["skills"][0]
        self.assertEqual(entry["archive"]["sha256"], SKILLS.digest(first[entry["archive"]["file"]]))
        self.assertEqual(entry["definition"]["sha256"], SKILLS.digest(first[entry["definition"]["file"]]))
        self.assertEqual(entry["manifest"]["sha256"], SKILLS.digest(first[entry["manifest"]["file"]]))
        with zipfile.ZipFile(io.BytesIO(first["praxis/praxis-skill.zip"])) as archive:
            self.assertEqual(archive.namelist(), ["praxis/SKILL.md", "praxis/references/r.md", "praxis/rubric/x.yml"])
        rubric = json.loads(first["praxis/manifest.json"])["rubric"]
        self.assertEqual(rubric["rules"], [{"enforcer": "ast-grep", "id": "x", "language": "rust", "message": "Avoid x.", "rule": "PRX-ERR-01", "severity": "error"}])
    def test_duplicate_skill_fails(self):
        files = {"SKILL.md": definition("acorn")}
        with self.assertRaises(ValueError):
            SKILLS.catalog([bundle("acorn", files), bundle("acorn", files)], "1.2.3", "a" * 40, False)
    def test_fenced_links_are_ignored_and_broken_links_fail(self):
        SKILLS.package("planning", "p", {"SKILL.md": definition("planning", b"```markdown\n[x](./absent.md)\n```\n")}, "1", "a", False)
        with self.assertRaises(ValueError):
            SKILLS.package("planning", "p", {"SKILL.md": definition("planning", b"[x](./absent.md)")}, "1", "a", False)
    def test_name_must_match_declared_skill(self):
        for files in [{"SKILL.md": definition("other")}, {"SKILL.md": b"no front matter"}]:
            with self.subTest(files=files), self.assertRaises(ValueError):
                SKILLS.package("praxis", "p", files, "1", "a", False)
    def test_stale_and_extra_catalog_staging_fails(self):
        artifacts = SKILLS.catalog([bundle("acorn", {"SKILL.md": definition("acorn")})], "1.2.3", "a" * 40, False)
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "skills"
            SKILLS.stage(output, artifacts)
            SKILLS.stage(output, artifacts, check=True)
            (output / "extra" / "SKILL.md").parent.mkdir()
            (output / "extra" / "SKILL.md").write_bytes(b"x")
            with self.assertRaises(ValueError):
                SKILLS.stage(output, artifacts, check=True)
            (output / "extra" / "SKILL.md").unlink()
            (output / "acorn" / "acorn-skill.zip").write_bytes(b"corrupt")
            with self.assertRaises(ValueError):
                SKILLS.stage(output, artifacts, check=True)
    def test_missing_and_symlinked_sources_fail(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            subprocess.run(["git", "init", "-q", str(root)], check=True)
            with self.assertRaises(ValueError):
                SKILLS.read_source(root, "absent")
            (root / "real").mkdir()
            try:
                (root / "linked").symlink_to(root / "real", target_is_directory=True)
            except OSError:
                self.skipTest("symlinks unavailable")
            with self.assertRaises(ValueError):
                SKILLS.read_source(root, "linked")
    def test_repository_skills_package(self):
        artifacts, files, acorn = SKILLS.build(ROOT)
        catalog = json.loads(artifacts["catalog.json"])
        self.assertEqual([entry["id"] for entry in catalog["skills"]], ["acorn", "diagrams", "planning", "praxis"])
        self.assertEqual(catalog["aliases"]["acorn-skill"], {"archive": "acorn-skill.zip", "skill": "acorn"})
        self.assertEqual(SKILLS.legacy(acorn, files)["acorn-skill.zip"], artifacts["acorn/acorn-skill.zip"])
        self.assertFalse(any(name.startswith(".agents/") for name in artifacts))
    def test_repository_planning_rubric_lists_every_catalog_rule(self):
        artifacts, _, _ = SKILLS.build(ROOT)
        rubric = json.loads(artifacts["planning/manifest.json"])["rubric"]
        catalog = (ROOT / ".agents/skills/planning/references/rubric.md").read_text(encoding="utf-8")
        rows = dict(re.findall(r"^\| (PLN-[A-Z]+-\d{2}) \|.*?\| `(ast-grep|python)", catalog, re.MULTILINE))
        self.assertEqual(sorted((rule["rule"], rule["enforcer"]) for rule in rubric["rules"]), sorted(rows.items()))
        self.assertEqual(rubric["version"], re.search(r"^Rubric version: \*\*(\d+)", catalog, re.MULTILINE)[1])
        self.assertTrue(all(rule["message"] and rule["message"][0] != '"' and rule["severity"] in {"error", "warning"} for rule in rubric["rules"]))


if __name__ == "__main__":
    unittest.main()
