"""Changed-skill selection follows the package catalog."""
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path
import tempfile
import unittest


path = Path(__file__).resolve().parents[1] / "skills-eval.py"
loader = SourceFileLoader("skills_eval", str(path))
spec = spec_from_loader(loader.name, loader)
module = module_from_spec(spec)
loader.exec_module(module)


class SelectionTests(unittest.TestCase):
    def test_skill_change_selects_one(self):
        self.assertEqual(module.selected([".agents/skills/praxis/SKILL.md"]), ["praxis"])

    def test_shared_change_selects_all(self):
        self.assertEqual(module.selected([".github/workflows/skills.yml"]), module.evaluated())
        self.assertEqual(module.selected([".gitlab-ci.yml"]), module.evaluated())

    def test_unrelated_change_selects_none(self):
        self.assertEqual(module.selected(["README.md"]), [])

    def test_skill_without_suite_is_not_selected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "praxis").mkdir()
            (root / "praxis" / "eval.yaml").write_text("name: praxis\n")
            self.assertEqual(module.evaluated(root), ["praxis"])
            self.assertEqual(module.selected([".gitlab-ci.yml"], root), ["praxis"])
            self.assertEqual(module.selected([".agents/skills/diagrams/SKILL.md"], root), [])

    def test_every_declared_skill_except_diagrams_has_a_suite(self):
        self.assertEqual(sorted(set(module.SKILLS) - set(module.evaluated())), ["diagrams"])


if __name__ == "__main__":
    unittest.main()
