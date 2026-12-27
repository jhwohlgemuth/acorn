"""The shared images have one source, and a check finds every other copy."""
import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).parents[2]
SPEC = importlib.util.spec_from_file_location("sync_brand_images", ROOT / "scripts/sync-brand-images.py")
SYNC = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SYNC)


class SyncTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.images = SYNC.sources(ROOT)
        subprocess.run(["git", "init", "--quiet", str(self.root)], check=True)
        for name, content in self.images.items():
            self.put(f"{SYNC.SOURCE}/{name}", content)
        for copy, name in SYNC.COPIES.items():
            self.put(copy, self.images[name])

    def put(self, name, content):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)

    def test_check_accepts_images_that_contain_an_sdk_image(self):
        icon = self.images["acorn.svg"].replace(b'<g id="acorn"', b'<rect width="430" height="589"/><g id="acorn"')
        self.assertNotEqual(icon, self.images["acorn.svg"])
        self.put("docs/app-icon.svg", icon)
        self.put("docs/other.svg", b'<svg xmlns="http://www.w3.org/2000/svg"><path d="M0,0l4,4z"/></svg>')
        self.assertEqual(SYNC.problems(self.root), [])

    def test_check_fails_on_a_changed_or_missing_copy(self):
        self.put("docs/src/_assets/leaf.svg", self.images["leaf.svg"].replace(b"#80350e", b"#000000"))
        (self.root / "docs/src/_assets/acorn.svg").unlink()
        found = SYNC.problems(self.root)
        self.assertEqual(len(found), 2)
        self.assertTrue(found[0].startswith("docs/src/_assets/acorn.svg differs"))
        self.assertTrue(found[1].startswith("docs/src/_assets/leaf.svg differs"))

    def test_check_fails_on_every_image_put_back(self):
        for name, content in self.images.items():
            with self.subTest(name):
                copy = f"crates/other/assets/{name}"
                self.put(copy, content)
                self.assertEqual(SYNC.problems(self.root), [f"{copy} is a copy of {SYNC.SOURCE}/{name}; use the image from acorn-sdk"])
                (self.root / copy).unlink()

    def test_check_finds_a_drawing_in_another_color_label_and_position(self):
        # The green ORNL logo was exported with another offset and one curve split in two.
        changed = self.images["ornl.svg"].replace(b"#FFFFFF", b"#007833").replace(b"Oak Ridge National Laboratory", b"ORNL")
        changed = changed.replace(b"M666.3,2378.1", b"M666.3,3269.1").replace(b"c0-1.2,0.7-1.8,2-1.8", b"c0-0.6,0.3-0.9,1-0.9c0.3,0,0.7,0,1,0", 1)
        self.assertNotIn(b"M666.3,2378.1", changed)
        self.put("crates/other/logo.svg", changed)
        self.assertEqual(len(SYNC.problems(self.root)), 1)

    def test_write_restores_copies_byte_for_byte(self):
        self.put("docs/src/_assets/leaf.svg", b"changed")
        self.assertEqual(SYNC.write(self.root), ["docs/src/_assets/leaf.svg"])
        self.assertEqual((self.root / "docs/src/_assets/leaf.svg").read_bytes(), self.images["leaf.svg"])
        self.assertEqual(SYNC.write(self.root), [])


if __name__ == "__main__":
    unittest.main()
