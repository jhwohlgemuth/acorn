"""Positive and negative diagrams grader examples, anchored on the skill's reference assets."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ASSETS = Path(__file__).resolve().parents[4] / ".agents" / "skills" / "diagrams" / "assets"
PIKCHR = (ASSETS / "workflow-map.pikchr").read_text(encoding="utf-8")
MERMAID = (ASSETS / "workflow-map.mmd").read_text(encoding="utf-8")
BRAND = ASSETS / "brands" / "ornl"
REVISION = (Path(__file__).resolve().parents[1] / "tasks" / "revise-source.yaml").read_text(encoding="utf-8")
INIT = '%%{init: {"theme": "base", "fontFamily": "Arial, Helvetica, sans-serif", "themeVariables": {"primaryTextColor": "#183C43", "lineColor": "#00662C", "fontFamily": "Arial, Helvetica, sans-serif"}}}%%'
SEQUENCE = INIT + "\nsequenceDiagram\n    participant R as Researcher\n    participant B as Browser\n    participant A as API\n    R->>B: Submit highlight\n    B->>A: POST highlight\n    A->>A: Store\n    A-->>B: Receipt\n    B->>R: Show receipt\n"
PUBLISH = '\nP: box "Publish" bold "Release" same fill 0xF3F0FF at A+(2in,0)\narrow from A.e to P.w thick color 0x00662C\nbox "DEVELOPER" bold small wid 1.25in ht 0.24in rad 0.06in fill 0x62408A color 0xFFFFFF thickness 0 at P.n\n'


def original():
    """The revise task's starting diagram.pikchr, decoded from its YAML string."""
    line = next(line for line in REVISION.splitlines() if line.strip().startswith("content: \"color"))
    return line.split("content: ", 1)[1].strip()[1:-1].encode().decode("unicode_escape")


class BrandTests(unittest.TestCase):
    def test_reference_maps_use_the_ornl_brand(self):
        header = [line for line in (BRAND / "style.pikchr").read_text(encoding="utf-8").splitlines() if line and not line.startswith("//")]
        self.assertEqual([line for line in PIKCHR.splitlines() if line in header], header)
        drawing = [line for line in PIKCHR.splitlines() if line not in header and not line.startswith("//")]
        self.assertEqual([line for line in drawing if "0x" in line], [])
        init = MERMAID.splitlines()[0]
        self.assertEqual(json.loads(init[len("%%{init: "):-len("}%%")]), json.loads((BRAND / "mermaid.config.json").read_text(encoding="utf-8")))
        roles = [line for line in (BRAND / "roles.mmd").read_text(encoding="utf-8").splitlines() if line.startswith("classDef")]
        self.assertEqual([line.strip() for line in MERMAID.splitlines() if line.strip().startswith("classDef")], roles)


class StateTests(unittest.TestCase):
    def test_choose_accepts_reference_mermaid_fence(self):
        self.assertEqual(self.grade("choose", {"README.md": "# Highlights\n\n## Workflow\n\n```mermaid\n" + MERMAID + "```\n"}), 0)
    def test_choose_rejects_image_file(self):
        self.assertNotEqual(self.grade("choose", {"README.md": "# Highlights\n\n## Workflow\n\n```mermaid\n" + MERMAID + "```\n", "workflow.svg": "<svg/>"}), 0)
    def test_choose_rejects_missing_role_class(self):
        self.assertNotEqual(self.grade("choose", {"README.md": "# Highlights\n\n## Workflow\n\n```mermaid\n" + MERMAID.replace("classDef developer", "classDef dev") + "```\n"}), 0)
    def test_choose_rejects_pikchr_fence(self):
        self.assertNotEqual(self.grade("choose", {"README.md": "# Highlights\n\n## Workflow\n\n```pikchr\n" + PIKCHR + "```\n"}), 0)
    def test_create_accepts_reference_workflow_map(self):
        self.assertEqual(self.grade("create", {"diagram.pikchr": PIKCHR}), 0)
    def test_create_rejects_bare_thickness(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR.replace("thickness 0.012in", "thickness 1.5")}), 0)
    def test_create_rejects_changed_guard(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR}, guard="changed\n"), 0)
    def test_create_rejects_detached_arrow(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR + "arrow from (1in,1in) right 1in color 0x00662C\n"}), 0)
    def test_create_rejects_missing_badge(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR.replace('box "AUTOMATED"', 'box "AUTO"')}), 0)
    def test_create_rejects_misplaced_new_ellipse(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR.replace("thickness 0.012in at S.nw", "thickness 0.012in at S.nw+(0.4in,0)")}), 0)
    def test_create_rejects_missing_new_ellipse(self):
        self.assertNotEqual(self.grade("create", {"diagram.pikchr": PIKCHR.replace('ellipse "NEW"', 'ellipse "LATEST"')}), 0)
    def test_revise_accepts_added_publish_step(self):
        self.assertEqual(self.grade("revise", {"diagram.pikchr": original() + PUBLISH}), 0)
    def test_revise_rejects_dropped_original_block(self):
        self.assertNotEqual(self.grade("revise", {"diagram.pikchr": original().replace('R: box "Stage', 'S: box "Stage').replace("R.", "S.") + PUBLISH}), 0)
    def test_revise_rejects_unchanged_source(self):
        self.assertNotEqual(self.grade("revise", {"diagram.pikchr": original()}), 0)
    def test_sequence_accepts_styled_sequence(self):
        self.assertEqual(self.grade("sequence", {"sequence.mmd": SEQUENCE}), 0)
    def test_sequence_rejects_flowchart(self):
        self.assertNotEqual(self.grade("sequence", {"sequence.mmd": SEQUENCE.replace("sequenceDiagram", "flowchart LR")}), 0)
    def test_sequence_rejects_missing_init(self):
        self.assertNotEqual(self.grade("sequence", {"sequence.mmd": SEQUENCE.split("\n", 1)[1]}), 0)

    def grade(self, mode, files, guard="leave this alone\n"):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "guard.txt").write_text(guard, encoding="utf-8")
            for name, content in files.items():
                (root / name).write_text(content, encoding="utf-8")
            environment = dict(os.environ, WAZA_WORKSPACE_DIR=directory)
            return subprocess.run([sys.executable, str(Path(__file__).with_name("state.py")), mode], env=environment, capture_output=True).returncode


if __name__ == "__main__":
    unittest.main()
