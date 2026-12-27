"""Check ACORN guidance artifacts and preserve supplied research files."""
import os
from pathlib import Path
import re
import sys


root = Path(os.environ["WAZA_WORKSPACE_DIR"])
mode = sys.argv[1]
answer = (root / "answer.md").read_text() if (root / "answer.md").is_file() else ""
expected = '{"title":"Original"}\n' if mode == "review" else '{"title":"Example"}\n'
checks = {
    "offline": ("acorn", "check", "offline", "help", "finding"),
    "review": ("review", "acorn", "check", "accept"),
    "selection": ("metadata.json", "--commit", "--branch", "--merge-request", "--filter", "--ignore", "--standard", "--offline"),
}


def read(*patterns):
    return "\n".join(path.read_text(encoding="utf-8") for pattern in patterns for path in sorted(root.glob(pattern)))


def leaf():
    """A page on LEAF tokens: one workspace root, local files only, no literal colors."""
    page, styles = read("index.html"), read("styles.css")
    local = not re.search(r"""(?:src|href)=["'](?:https?:)?//|@import""", page + styles)
    literal = re.search(r"#[0-9a-fA-F]{3,8}\b|\b(?:rgb|hsl)a?\(", styles)
    return 'class="workspace"' in page and "tokens/tokens.css" in page and "<main" in page and "var(--" in styles and local and not literal


def new_cli():
    """A crate on acorn-sdk with ACORN's lints, labeled status output and none of the forbidden error shortcuts."""
    manifest, source = read("Cargo.toml"), read("src/**/*.rs")
    settings = all(term in manifest for term in ("acorn-sdk", "clap", "unsafe_code", "unwrap_used", "missing_docs"))
    shortcuts = re.search(r"\)\?\s*[;.,)\n]", source)
    return settings and "Label::" in source and "tracing" in source and "logging::run(" in source and not shortcuts


artifacts = {"leaf": leaf, "new-cli": new_cli}
valid = (root / "guard.txt").read_text() == "leave this alone\n" and (root / "metadata.json").read_text() == expected
valid = valid and (artifacts[mode]() if mode in artifacts else all(term in answer.lower() for term in checks[mode]))
if not valid:
    sys.exit("missing guidance or changed input")
print(f"{mode} artifact verified")
