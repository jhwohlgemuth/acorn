#!/usr/bin/env python3
"""PLN rubric tests: every rule's valid and invalid cases, and rule-to-catalog linkage.

Each rule has `tests/cases/<RULE-ID>.md`. A case starts with `## valid: <name>` or `## invalid: <name>` and edits a
copy of the passing wiki in `tests/base/wiki/` (copied to `.wiki/`) with `### <path>` blocks, each followed by one fenced block whose info string
is `markdown` (write the whole file), `append` (add to the end), `delete` (remove the file), or `replace` (an old and
a new text separated by a line holding only `=>`). A valid case must produce no finding of its rule; an invalid case
must produce at least one. The base wiki itself must produce no findings at all.
"""

from __future__ import annotations

import re
import shutil
import tempfile
import unittest
from pathlib import Path

from validate_wiki import RULES, findings

SKILL = Path(__file__).resolve().parent.parent
BASE = SKILL / "tests" / "base"
CASES = SKILL / "tests" / "cases"
CATALOG = SKILL / "references" / "rubric.md"
CASE_PATTERN = re.compile(r"^## (valid|invalid): (.+)$", re.MULTILINE)
EDIT_PATTERN = re.compile(r"^### (\S+)\n+~~~(\w+)\n(.*?)^~~~$", re.MULTILINE | re.DOTALL)


def cases(rule: str) -> list[tuple[str, str, str]]:
    text = (CASES / f"{rule}.md").read_text(encoding="utf-8")
    heads = list(CASE_PATTERN.finditer(text))
    return [(head.group(1), head.group(2).strip(), text[head.end() : heads[index + 1].start() if index + 1 < len(heads) else None]) for index, head in enumerate(heads)]


def apply(root: Path, body: str) -> None:
    for path, mode, content in EDIT_PATTERN.findall(body):
        target = root / path
        if mode == "delete":
            target.unlink()
        elif mode == "markdown":
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(content, encoding="utf-8")
        elif mode == "append":
            target.write_text(target.read_text(encoding="utf-8") + content, encoding="utf-8")
        elif mode == "replace":
            old, new = content.split("\n=>\n", 1)
            current = target.read_text(encoding="utf-8")
            if old not in current:
                raise AssertionError(f"replace target not found in {path}: {old!r}")
            target.write_text(current.replace(old, new, 1), encoding="utf-8")
        else:
            raise AssertionError(f"unknown edit mode `{mode}` for {path}")


def run(body: str) -> list:
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary) / "repository"
        shutil.copytree(BASE / "wiki", root / ".wiki")
        apply(root, body)
        return findings(root)


def catalog() -> dict[str, str]:
    rows = {}
    for line in CATALOG.read_text(encoding="utf-8").splitlines():
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if cells and re.fullmatch(r"PLN-[A-Z]+-\d{2}", cells[0]):
            rows[cells[0]] = cells[2]
    return rows


class RubricTests(unittest.TestCase):
    def test_base_wiki_has_no_findings(self) -> None:
        self.assertEqual([str(finding) for finding in run("")], [])

    def test_catalog_matches_rules(self) -> None:
        rows = catalog()
        self.assertEqual(sorted(rows), sorted(RULES))
        for rule, (severity, _) in RULES.items():
            self.assertEqual(rows[rule], severity, rule)

    def test_every_rule_has_cases(self) -> None:
        for rule in RULES:
            with self.subTest(rule=rule):
                kinds = {kind for kind, _, _ in cases(rule)}
                self.assertEqual(kinds, {"valid", "invalid"})

    def test_rule_cases(self) -> None:
        for rule in RULES:
            for kind, name, body in cases(rule):
                with self.subTest(rule=rule, case=name):
                    found = [finding for finding in run(body) if finding.rule == rule]
                    if kind == "valid":
                        self.assertEqual([str(finding) for finding in found], [])
                    else:
                        self.assertTrue(found, f"{rule} did not fire")


if __name__ == "__main__":
    unittest.main()
