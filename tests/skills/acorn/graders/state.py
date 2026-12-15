"""Check ACORN guidance artifacts and preserve supplied research files."""
import os
from pathlib import Path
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
valid = (root / "guard.txt").read_text() == "leave this alone\n" and (root / "metadata.json").read_text() == expected
valid = valid and all(term in answer.lower() for term in checks[mode])
if not valid:
    sys.exit("missing guidance or changed input")
print(f"{mode} artifact verified")
