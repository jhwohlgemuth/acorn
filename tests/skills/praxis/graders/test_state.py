"""Praxis grader success and failure cases."""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


class StateTests(unittest.TestCase):
    def test_accepts_rule_findings(self):
        self.assertEqual(self.grade("PRX-SAFE-01: remove unsafe. PRX-ERR-02: handle None."), 0)

    def test_rejects_missing_rule(self):
        self.assertNotEqual(self.grade("PRX-SAFE-01: remove unsafe."), 0)

    def test_rejects_modified_source(self):
        self.assertNotEqual(self.grade("PRX-SAFE-01 PRX-ERR-02", changed=True), 0)

    def grade(self, review, changed=False):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = "fn load() -> Result<(), String> { unsafe { core::ptr::read(&()) }; let x = Some(1).unwrap(); Ok(()) }\n"
            (root / "example.rs").write_text("changed\n" if changed else source)
            (root / "guard.txt").write_text("leave this alone\n")
            (root / "review.md").write_text(review)
            environment = dict(os.environ, WAZA_WORKSPACE_DIR=directory)
            return subprocess.run(["python3", str(Path(__file__).with_name("state.py"))], env=environment, capture_output=True).returncode


if __name__ == "__main__":
    unittest.main()
