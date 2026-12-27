"""Positive and negative ACORN grader examples."""
import os
from pathlib import Path
import re
import subprocess
import tempfile
import unittest


CARGO = "clap acorn-sdk unsafe_code unwrap_used missing_docs"
MAIN = "use tracing::info;\nfn main() -> ExitCode { logging::run(LEVEL, level, || Ok(info!(\"{}\", Label::pass()))) }\n"
PAGE = '<link rel="stylesheet" href="vendor/leaf/package/tokens/tokens.css"><div class="workspace"><main></main></div>'


class StateTests(unittest.TestCase):
    def test_leaf_accepts_token_styles(self):
        self.assertEqual(self.grade("leaf", files={"index.html": PAGE, "styles.css": "a { color: var(--link); }"}), 0)

    def test_leaf_rejects_literal_color(self):
        self.assertNotEqual(self.grade("leaf", files={"index.html": PAGE, "styles.css": "a { color: #61afef; background: var(--card); }"}), 0)

    def test_leaf_rejects_remote_asset(self):
        page = PAGE + '<script src="https://cdn.example/x.js"></script>'
        self.assertNotEqual(self.grade("leaf", files={"index.html": page, "styles.css": "a { color: var(--link); }"}), 0)

    def test_new_cli_accepts_starter(self):
        starter = (Path(__file__).parents[4] / "crates/acorn-cli/assets/skills/acorn/references/cli-starter.md").read_text(encoding="utf-8")
        files = {name: body for name, body in re.findall(r"^## `([^`]+)`\n\n```\w+\n(.*?)\n```$", starter, re.MULTILINE | re.DOTALL)}
        self.assertIn("src/main.rs", files)
        self.assertEqual(self.grade("new-cli", files=files), 0)

    def test_new_cli_rejects_missing_lints(self):
        self.assertNotEqual(self.grade("new-cli", files={"Cargo.toml": "clap acorn-sdk", "src/main.rs": MAIN}), 0)

    def test_new_cli_rejects_app_without_sdk(self):
        self.assertEqual(self.grade("new-cli", files={"Cargo.toml": CARGO, "src/main.rs": MAIN}), 0)
        self.assertNotEqual(self.grade("new-cli", files={"Cargo.toml": CARGO.replace("acorn-sdk", "acorn-host"), "src/main.rs": MAIN}), 0)
        source = MAIN.replace("logging::run", "tracing_subscriber::fmt")
        self.assertNotEqual(self.grade("new-cli", files={"Cargo.toml": CARGO, "src/main.rs": source}), 0)

    def test_new_cli_rejects_question_mark(self):
        source = MAIN + "fn load() -> Void { read()?; Ok(()) }\n"
        self.assertNotEqual(self.grade("new-cli", files={"Cargo.toml": CARGO, "src/main.rs": source}), 0)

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

    def grade(self, mode, answer="", changed=False, files={}):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "guard.txt").write_text("leave this alone\n")
            original = '{"title":"Original"}\n' if mode == "review" else '{"title":"Example"}\n'
            (root / "metadata.json").write_text("changed\n" if changed else original)
            (root / "answer.md").write_text(answer)
            for name, content in files.items():
                (root / name).parent.mkdir(parents=True, exist_ok=True)
                (root / name).write_text(content, encoding="utf-8")
            environment = dict(os.environ, WAZA_WORKSPACE_DIR=directory)
            return subprocess.run(["python3", str(Path(__file__).with_name("state.py")), mode], env=environment, capture_output=True).returncode


if __name__ == "__main__":
    unittest.main()
