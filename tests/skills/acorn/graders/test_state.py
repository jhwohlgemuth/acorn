"""Positive and negative ACORN grader examples."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class StateTests(unittest.TestCase):
    def test_offline_accepts_guidance_and_preserved_input(self):
        self.assertEqual(self.grade("offline", "Run acorn check --offline; inspect help and findings."), 0)

    def test_offline_rejects_missing_guidance(self):
        self.assertNotEqual(self.grade("offline", "Run the tool."), 0)

    def test_review_accepts_reviewed_copy_guidance(self):
        self.assertEqual(self.grade("review", "Review the suggestion, accept a copy, then acorn check it."), 0)

    def test_review_rejects_changed_input(self):
        self.assertNotEqual(self.grade("review", "Review, accept, acorn check.", changed=True), 0)

    def test_selection_accepts_explicit_options(self):
        self.assertEqual(self.grade("selection", "metadata.json --commit --branch --merge-request --filter --ignore --standard --offline"), 0)

    def grade(self, mode, answer, changed=False):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "guard.txt").write_text("leave this alone\n")
            original = '{"title":"Original"}\n' if mode == "review" else '{"title":"Example"}\n'
            (root / "metadata.json").write_text("changed\n" if changed else original)
            (root / "answer.md").write_text(answer)
            environment = dict(os.environ, WAZA_WORKSPACE_DIR=directory)
            return subprocess.run(["python3", str(Path(__file__).with_name("state.py")), mode], env=environment, capture_output=True).returncode


if __name__ == "__main__":
    unittest.main()
