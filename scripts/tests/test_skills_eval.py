"""Changed-skill selection follows the package catalog."""
from importlib.machinery import SourceFileLoader
from importlib.util import module_from_spec, spec_from_loader
from pathlib import Path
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
        self.assertEqual(module.selected([".github/workflows/skills.yml"]), sorted(module.SKILLS))
        self.assertEqual(module.selected([".gitlab-ci.yml"]), sorted(module.SKILLS))

    def test_unrelated_change_selects_none(self):
        self.assertEqual(module.selected(["README.md"]), [])


if __name__ == "__main__":
    unittest.main()
