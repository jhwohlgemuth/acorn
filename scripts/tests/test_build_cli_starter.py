"""The starter guide shows the compiled app, file for file."""
import importlib.util
from pathlib import Path
import re
import tempfile
import unittest

ROOT = Path(__file__).parents[2]
SPEC = importlib.util.spec_from_file_location("build_cli_starter", ROOT / "scripts/build-cli-starter.py")
STARTER = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(STARTER)


class StarterTests(unittest.TestCase):
    def app(self, **changes):
        """Copy the app to a temporary repository, with some files changed."""
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        root = Path(folder.name)
        for name, content in {**STARTER.read(ROOT), **changes}.items():
            path = root / STARTER.APP / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8", newline="\n")
        return root

    def test_guide_gives_back_every_file(self):
        files = STARTER.read(ROOT)
        shown = dict(re.findall(r"^## `([^`]+)`\n\n```\w+\n(.*?)^```$", STARTER.guide(files), re.MULTILINE | re.DOTALL))
        self.assertEqual(shown, files)

    def test_guide_refuses_a_code_fence(self):
        with self.assertRaisesRegex(ValueError, "code fence"):
            STARTER.guide({"src/main.rs": "/// ```\n"})

    def test_published_guide_matches_the_app(self):
        self.assertEqual((ROOT / STARTER.GUIDE).read_text(encoding="utf-8"), STARTER.guide(STARTER.read(ROOT)))

    def test_read_refuses_a_file_that_the_guide_leaves_out(self):
        with self.assertRaisesRegex(ValueError, "src/extra.rs"):
            STARTER.read(self.app(**{"src/extra.rs": "//! Extra.\n"}))

    def test_versions_follow_the_workspace(self):
        manifest = 'acorn-core = "0.1.0"\nacorn-sdk = { version = "0.1.0", features = ["args"] }\nclap = "0.1.0"\n'
        expected = 'acorn-core = "9.8.7"\nacorn-sdk = { version = "9.8.7", features = ["args"] }\nclap = "0.1.0"\n'
        self.assertEqual(STARTER.pinned(manifest, "9.8.7"), expected)
        self.assertRegex(STARTER.workspace_version(ROOT), r"^\d+\.\d+\.\d+")


if __name__ == "__main__":
    unittest.main()
